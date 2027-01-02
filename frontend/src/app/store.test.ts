// @vitest-environment jsdom
import 'fake-indexeddb/auto';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as api from '../api';
import { ApiError, NetworkError } from '../api';
import { useStore } from './store';
import { getOutbox, saveLocalSession, setOutbox } from '../api/offline';
import { makeBoot } from '../test/fixtures';

vi.mock('../api', async (original) => {
  const real = await original<typeof import('../api')>();
  const mocked = Object.fromEntries(Object.entries(real).map(([k, v]) => [k, typeof v === 'function' && !/Error$/.test(k) ? vi.fn() : v]));
  let n = 0;
  return { ...mocked, newOpId: vi.fn(() => `op-${++n}`), deviceId: vi.fn(() => 'dev-test') };
});

const offline = () => new NetworkError('offline');
const state = () => useStore.getState();

beforeEach(async () => {
  await saveLocalSession(null);
  await setOutbox([]);
  vi.mocked(api.getBootstrap).mockReset().mockRejectedValue(offline());
  vi.mocked(api.putSettings).mockReset();
  vi.mocked(api.undoSession).mockReset();
  useStore.setState({ boot: makeBoot(), session: null, sessionIsLocal: false, canUndo: false, online: true, toasts: [], outboxCount: 0, syncing: false });
});

describe('messaggi a comparsa', () => {
  it('con la stessa chiave si sostituiscono e conservano il primo «Annulla»', () => {
    const first = vi.fn();
    state().toast('a', 'success', { key: 'k', action: { label: 'Annulla', run: first } });
    state().toast('b', 'success', { key: 'k', action: { label: 'Annulla', run: vi.fn() } });
    expect(state().toasts).toHaveLength(1);
    state().toasts[0].action!.run();
    expect(first).toHaveBeenCalled();
  });

  it('ne restano al massimo tre', () => {
    for (let i = 0; i < 6; i++) state().toast(`m${i}`);
    expect(state().toasts.map((t) => t.message)).toEqual(['m3', 'm4', 'm5']);
  });
});

describe('impostazioni', () => {
  it('conferma il salvataggio e «Annulla» rimette il valore precedente', async () => {
    vi.mocked(api.putSettings).mockImplementation(async (s) => ({ settings: s, version: 1, conflict: false }));
    await state().updateSettings({ daily_minutes: 30 });
    expect(state().boot!.settings.daily_minutes).toBe(30);
    state().toasts.at(-1)!.action!.run();
    await vi.waitFor(() => expect(state().boot!.settings.daily_minutes).toBe(15));
  });

  it('se il server rifiuta torna il valore reale', async () => {
    vi.mocked(api.putSettings).mockRejectedValue(new ApiError(400, 'no'));
    await state().updateSettings({ daily_minutes: 30 });
    expect(state().boot!.settings.daily_minutes).toBe(15);
    expect(state().toasts.at(-1)!.kind).toBe('error');
  });

  it('offline mette la modifica in coda', async () => {
    vi.mocked(api.putSettings).mockRejectedValue(offline());
    await state().updateSettings({ large_text: true });
    expect(state().online).toBe(false);
    expect((await getOutbox()).map((o) => o.op_type)).toEqual(['settings.update']);
  });
});

describe('sessione offline e «Annulla»', () => {
  async function startOffline() {
    useStore.setState({ online: false });
    await state().startSession({ deck_slugs: ['hiragana'] });
    return state().session!;
  }

  it('annulla toglie la revisione dalla coda e ripristina carta, progressi e conteggi', async () => {
    const started = await startOffline();
    const progressBefore = state().boot!.progress;
    await state().answer(3, 900);
    expect(state().canUndo).toBe(true);
    expect(state().session!.answered).toBe(1);

    expect(await state().undoAnswer()).toBe(true);
    expect(state().session!.answered).toBe(0);
    expect(state().session!.current!.card_id).toBe(started.current!.card_id);
    expect(state().session!.state.results).toEqual([]);
    expect(state().boot!.progress).toEqual(progressBefore);
    expect(await getOutbox()).toEqual([]);
    expect(state().canUndo).toBe(false);
    expect(await state().undoAnswer()).toBe(false);
  });

  it('annullare l’ultima carta riapre la sessione completata', async () => {
    await startOffline();
    while (state().session!.status === 'active') await state().answer(3, 500);
    expect(await state().undoAnswer()).toBe(true);
    expect(state().session!.status).toBe('active');
    expect(state().session!.current).not.toBeNull();
  });

  it('dopo la sincronizzazione non si può più annullare', async () => {
    await startOffline();
    await state().answer(3, 500);
    await setOutbox([]);
    expect(await state().undoAnswer()).toBe(false);
    expect(state().canUndo).toBe(false);
  });

  it('chiudere la sessione rende definitiva l’ultima risposta', async () => {
    await startOffline();
    await state().answer(3, 500);
    await state().finishSession();
    expect(state().canUndo).toBe(false);
  });

  it('pausa e ripresa funzionano senza rete', async () => {
    await startOffline();
    await state().pauseSession();
    expect(state().session!.status).toBe('paused');
    await state().resumeSession();
    expect(state().session!.status).toBe('active');
  });
});

describe('«Annulla» su sessione del server', () => {
  const server = () => ({ id: 's1', status: 'active', state: {}, plan: {}, current: null, answered: 0, remaining: 0 }) as never;

  it('chiama il server e aggiorna la sessione', async () => {
    vi.mocked(api.undoSession).mockResolvedValue(server());
    useStore.setState({ session: server(), canUndo: true });
    expect(await state().undoAnswer()).toBe(true);
    expect(api.undoSession).toHaveBeenCalledWith('s1');
    expect(state().canUndo).toBe(false);
  });

  it('senza rete lo spiega e lascia il pulsante disponibile', async () => {
    vi.mocked(api.undoSession).mockRejectedValue(offline());
    useStore.setState({ session: server(), canUndo: true });
    expect(await state().undoAnswer()).toBe(false);
    expect(state().canUndo).toBe(true);
    expect(state().toasts.at(-1)!.message).toMatch(/connessione/);
  });

  it('se il server rifiuta mostra il motivo', async () => {
    vi.mocked(api.undoSession).mockRejectedValue(new ApiError(409, 'Carta ripassata altrove'));
    useStore.setState({ session: server(), canUndo: true });
    await state().undoAnswer();
    expect(state().canUndo).toBe(false);
    expect(state().toasts.at(-1)!.message).toBe('Carta ripassata altrove');
  });
});

describe('sincronizzazione', () => {
  const op = (id: string) => ({ id, entity_type: 'review', entity_id: 'c', op_type: 'review.create', payload: {}, client_timestamp: 1, device_id: 'd' });

  beforeEach(() => {
    vi.mocked(api.pushSync).mockReset();
  });

  it('tiene in coda solo le operazioni fallite', async () => {
    await setOutbox([op('a'), op('b')]);
    vi.mocked(api.pushSync).mockResolvedValue({
      results: [{ op_id: 'a', result: {} }, { op_id: 'b', result: { error: 'x' } }],
      applied: 1, duplicates: 0, conflicts: 0, server_time: 5,
    } as never);
    await state().syncNow();
    expect((await getOutbox()).map((o) => o.id)).toEqual(['b']);
    expect(state().lastSyncAt).toBe(5);
    expect(state().toasts.at(-1)!.kind).toBe('success');
  });

  it('segnala i conflitti risolti', async () => {
    await setOutbox([op('a')]);
    vi.mocked(api.pushSync).mockResolvedValue({ results: [], applied: 1, duplicates: 0, conflicts: 1, server_time: 5 } as never);
    await state().syncNow();
    expect(state().toasts.at(-1)!.message).toMatch(/conflitto/);
  });

  it('senza rete non perde nulla', async () => {
    await setOutbox([op('a')]);
    vi.mocked(api.pushSync).mockRejectedValue(offline());
    await state().syncNow();
    expect(await getOutbox()).toHaveLength(1);
    expect(state().online).toBe(false);
  });

  it('un errore del server viene mostrato', async () => {
    await setOutbox([op('a')]);
    vi.mocked(api.pushSync).mockRejectedValue(new ApiError(500, 'guasto'));
    await state().syncNow();
    expect(state().toasts.at(-1)!.message).toBe('guasto');
  });
});

describe('account e dati', () => {
  it('accesso e uscita azzerano la sessione e cambiano token', async () => {
    vi.mocked(api.authLogin).mockResolvedValue({ token: 't1' } as never);
    vi.mocked(api.getToken).mockReturnValue('t1');
    vi.mocked(api.getBootstrap).mockResolvedValue(makeBoot());
    useStore.setState({ session: { id: 's' } as never });
    await state().login('a@b.it', 'password1');
    expect(api.setToken).toHaveBeenCalledWith('t1');
    expect(state().session).toBeNull();
    await state().logout();
    expect(api.setToken).toHaveBeenCalledWith(null);
  });

  it('eliminare tutti i dati svuota coda e sessione', async () => {
    await setOutbox([{ id: 'a' } as never]);
    vi.mocked(api.wipeAllData).mockResolvedValue({ account_deleted: false } as never);
    vi.mocked(api.getBootstrap).mockResolvedValue(makeBoot());
    await state().wipeAllData('ELIMINA');
    expect(await getOutbox()).toEqual([]);
    expect(state().outboxCount).toBe(0);
    expect(state().onboardingDone).toBe(false);
  });

  it('avvio senza rete: usa la copia locale se esiste', async () => {
    vi.mocked(api.getToken).mockReturnValue('t');
    vi.mocked(api.getBootstrap).mockResolvedValue(makeBoot());
    await state().init(true);
    vi.mocked(api.getBootstrap).mockRejectedValue(offline());
    useStore.setState({ boot: null });
    await state().init(true);
    expect(state().boot).not.toBeNull();
    expect(state().online).toBe(false);
  });

  it('un ospite non più riconosciuto riparte da un nuovo ospite', async () => {
    let token: string | null = 'vecchio';
    vi.mocked(api.getToken).mockImplementation(() => token);
    vi.mocked(api.setToken).mockImplementation((t) => void (token = t));
    vi.mocked(api.authGuest).mockResolvedValue({ token: 'nuovo' } as never);
    const guest = makeBoot();
    guest.user.is_guest = 1;
    vi.mocked(api.getBootstrap).mockResolvedValueOnce(guest);
    await state().init(true);
    vi.mocked(api.getBootstrap).mockRejectedValueOnce(new ApiError(401, 'no')).mockResolvedValue(guest);
    await state().init(true);
    expect(token).toBe('nuovo');
  });
});

describe('modifiche ravvicinate alle impostazioni', () => {
  it('arrivano al server in ordine e una lettura vecchia non le annulla', async () => {
    const sent: number[] = [];
    const release: (() => void)[] = [];
    vi.mocked(api.putSettings).mockImplementation(
      (s) =>
        new Promise((resolve) => {
          sent.push(s.daily_minutes!);
          release.push(() => resolve({ settings: s, version: 1, conflict: false }));
        }),
    );
    vi.mocked(api.getBootstrap).mockImplementation(async () => makeBoot());
    const a = state().updateSettings({ daily_minutes: 30 });
    const b = state().updateSettings({ daily_minutes: 45 });
    await vi.waitFor(() => expect(sent).toEqual([30]));
    await state().refreshBootstrap();
    expect(state().boot!.settings.daily_minutes).toBe(45);
    release[0]();
    await vi.waitFor(() => expect(sent).toEqual([30, 45]));
    vi.mocked(api.getBootstrap).mockImplementation(async () => ({ ...makeBoot(), settings: { ...makeBoot().settings, daily_minutes: 45 } }));
    release[1]();
    await Promise.all([a, b]);
    expect(state().boot!.settings.daily_minutes).toBe(45);
  });
});
