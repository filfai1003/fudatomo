import { create } from 'zustand';
import * as api from '../api';
import { ApiError, NetworkError } from '../api';
import {
  buildLocalQueue,
  applyLocalReview,
  checkWritingOffline,
  writingForms,
  isVocab,
  comboEligibility,
  cardExtra,
} from '../features/study/engine';
import {
  addToOutbox,
  cacheBootstrap,
  clearCache,
  getLocalSession,
  getOutbox,
  readCachedBootstrap,
  saveLocalSession,
  setLocalFlag,
  setOutbox,
  type LocalSessionState,
} from '../api/offline';
import type { AnswerPayload, CreateSessionPayload } from '../api';
import type {
  AnswerSessionSummary,
  Bootstrap,
  CardProgress,
  QueueItem,
  ResolvedUserSettings,
  ReviewOutcome,
  SessionView,
  SyncOperation,
  UserSettings,
  WritingResult,
} from '../types';

export interface Toast {
  id: number;
  message: string;
  kind: 'info' | 'success' | 'error';
  /** Toast con la stessa chiave si sostituiscono invece di accumularsi. */
  key?: string;
  action?: ToastAction;
}

export interface ToastAction {
  label: string;
  run: () => void;
}

interface AppState {
  ready: boolean;
  boot: Bootstrap | null;
  online: boolean;
  session: SessionView | null;
  sessionIsLocal: boolean;
  /** L'ultima risposta della sessione corrente si può annullare. */
  canUndo: boolean;
  outboxCount: number;
  syncing: boolean;
  lastSyncAt: number | null;
  toasts: Toast[];
  onboardingDone: boolean;

  init: (force?: boolean) => Promise<void>;
  refreshBootstrap: () => Promise<void>;
  completeOnboarding: (payload: api.OnboardingPayload, markDone?: boolean) => Promise<void>;
  markOnboardingDone: () => void;
  updateSettings: (patch: Partial<UserSettings>, silent?: boolean) => Promise<void>;
  startSession: (opts: CreateSessionPayload) => Promise<SessionView>;
  answer: (rating: number, elapsedMs: number, opts?: { writingInput?: string }) => Promise<ReviewOutcome | null>;
  undoAnswer: () => Promise<boolean>;
  pauseSession: () => Promise<void>;
  resumeSession: () => Promise<void>;
  finishSession: () => Promise<void>;
  abandonSession: () => Promise<void>;
  syncNow: (silent?: boolean) => Promise<void>;
  setOnline: (online: boolean) => void;
  toast: (message: string, kind?: Toast['kind'], extra?: { key?: string; action?: ToastAction }) => void;
  dismissToast: (id: number) => void;
  login: (email: string, password: string) => Promise<void>;
  register: (email: string, password: string, name: string) => Promise<void>;
  logout: () => Promise<void>;
  /** Elimina tutti i dati personali (conferma "ELIMINA"); azzera anche la cache locale. */
  wipeAllData: (confirm: string) => Promise<void>;
  checkWriting: (cardId: string, direction: string, input: string) => Promise<WritingResult>;
}

let toastSeq = 1;
let settingsSeq = 0;
let settingsPending = 0;
/** I salvataggi partono uno alla volta: il server riceve le modifiche nell'ordine in cui sono state fatte. */
let settingsQueue: Promise<unknown> = Promise.resolve();

/** Impostazioni da cui dipendono blocco dei mazzi, budget e piano calcolati dal server. */
const PLAN_KEYS = ['skip_prerequisites', 'new_cards_per_day', 'adaptive_enabled', 'vocab_direction_mode', 'vocab_jp_it_share', 'daily_minutes'];

function isOnboarded(boot: Bootstrap): boolean {
  try {
    if (localStorage.getItem(`fudatomo:onboarded:${boot.user.id}`) === '1') return true;
    // Account già avviati su un altro dispositivo: nome personalizzato e livello
    // diverso da quello iniziale. Dopo «Elimina tutti i dati» il livello torna a
    // absolute_beginner, così l'onboarding viene riproposto anche dopo un reload.
    return boot.user.display_name !== 'Studente' && boot.user.onboarding_level !== 'absolute_beginner';
  } catch {
    return false;
  }
}

function localView(st: LocalSessionState): SessionView {
  return {
    id: st.id,
    kind: st.kind,
    deck_ids: st.deck_ids,
    status: st.status,
    plan: st.plan,
    state: {
      queue: st.queue,
      answered: st.answered,
      results: st.results,
      new_used: st.new_used,
      notes: st.notes,
      started_at: st.started_at,
      time_limit_ms: st.time_limit_ms,
      day_mode: 'standard',
    },
    current: st.queue[0] ?? null,
    remaining: st.queue.length,
    answered: st.answered,
    started_at: st.started_at,
    ended_at: st.status === 'completed' ? st.updated_at : null,
    updated_at: st.updated_at,
    version: st.version,
  };
}

function viewToLocal(view: SessionView, originServerId?: string): LocalSessionState {
  // Il backend serializza sempre lo stato completo della sessione: i campi con
  // `#[serde(default)]` sono opzionali solo nello schema di input.
  const state = view.state as Required<SessionView['state']>;
  return {
    id: view.id.startsWith('local-') ? view.id : `local-${view.id}`,
    kind: view.kind,
    deck_ids: (view.deck_ids as string[] | undefined) ?? [],
    deck_slugs: [],
    status: view.status === 'paused' ? 'paused' : 'active',
    queue: state.queue,
    answered: state.answered,
    results: state.results,
    new_used: state.new_used,
    notes: state.notes,
    started_at: view.started_at,
    time_limit_ms: state.time_limit_ms,
    plan: { ...(view.plan as Record<string, unknown>), origin_server_id: originServerId ?? view.id },
    version: view.version,
    updated_at: Date.now(),
  };
}

export const useStore = create<AppState>()((set, get) => ({
  ready: false,
  boot: null,
  online: typeof navigator === 'undefined' ? true : navigator.onLine,
  session: null,
  sessionIsLocal: false,
  canUndo: false,
  outboxCount: 0,
  syncing: false,
  lastSyncAt: null,
  toasts: [],
  onboardingDone: false,

  toast: (message, kind = 'info', extra) => {
    const id = toastSeq++;
    set((s) => {
      // Stessa chiave: si tiene il primo «Annulla», che riporta al valore di partenza.
      const previous = extra?.key ? s.toasts.find((t) => t.key === extra.key) : undefined;
      const rest = s.toasts.filter((t) => t !== previous).slice(-2);
      return { toasts: [...rest, { id, message, kind, key: extra?.key, action: previous?.action ?? extra?.action }] };
    });
    // Errori e toast con un'azione restano più a lungo: serve il tempo di leggere e reagire.
    setTimeout(() => get().dismissToast(id), kind === 'error' || extra?.action ? 9000 : 4200);
  },
  dismissToast: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

  setOnline: (online) => set({ online }),

  init: async (force = false) => {
    if (get().ready && !force) return;
    let token = api.getToken();
    if (!token) {
      try {
        const res = await api.authGuest();
        api.setToken(res.token);
        token = res.token;
        set({ online: true });
      } catch {
        // Nessun account e server irraggiungibile: prova almeno la cache offline.
        const cached = await readCachedBootstrap();
        if (cached) {
          set({ boot: cached, online: false, ready: true });
          return;
        }
        set({ ready: true, online: false });
        return;
      }
    }

    const outbox = await getOutbox();
    set({ outboxCount: outbox.length });

    try {
      const boot = await api.getBootstrap();
      await cacheBootstrap(boot);
      const onboardingDone = isOnboarded(boot);
      let session: SessionView | null = null;
      let sessionIsLocal = false;
      const local = await getLocalSession();
      if (local && local.status !== 'abandoned') {
        session = localView(local);
        sessionIsLocal = true;
      } else if (boot.active_session && boot.active_session.status !== 'abandoned') {
        session = boot.active_session;
      }
      const canUndo = sessionIsLocal ? !!local?.undo : !!session?.state.undo;
      set({ boot, online: true, ready: true, onboardingDone, session, sessionIsLocal, canUndo });
      // Se ci sono operazioni in coda da una sessione offline, inviale.
      if (outbox.length > 0) get().syncNow(true);
    } catch (e) {
      const cached = await readCachedBootstrap();
      // Accesso ospite non più riconosciuto (es. database ricreato): non c'è una
      // password con cui rientrare, quindi si riparte con un nuovo ospite. La coda
      // offline resta intatta; gli account registrati non vengono toccati.
      if (e instanceof ApiError && e.status === 401 && (!cached || cached.user.is_guest)) {
        api.setToken(null);
        await saveLocalSession(null);
        const fresh = await api.authGuest().catch(() => null);
        if (fresh) {
          api.setToken(fresh.token);
          await get().init(true);
          return;
        }
      }
      const local = await getLocalSession();
      set({
        boot: cached,
        online: false,
        ready: true,
        onboardingDone: cached ? isOnboarded(cached) : false,
        session: local && local.status !== 'abandoned' ? localView(local) : cached?.active_session ?? null,
        sessionIsLocal: !!(local && local.status !== 'abandoned'),
        canUndo: !!(local && local.status !== 'abandoned' && local.undo),
      });
    }
  },

  refreshBootstrap: async () => {
    try {
      const seq = settingsSeq;
      const boot = await api.getBootstrap();
      // Una lettura partita prima di un salvataggio non deve riportare indietro le impostazioni.
      const local = get().boot;
      if (local && (seq !== settingsSeq || settingsPending > 0)) boot.settings = local.settings;
      await cacheBootstrap(boot);
      set({ boot, online: true });
      if (!get().session && boot.active_session && boot.active_session.status !== 'abandoned') {
        set({ session: boot.active_session, sessionIsLocal: false, canUndo: !!boot.active_session.state.undo });
      }
    } catch (e) {
      if (e instanceof NetworkError) {
        set({ online: false });
        const cached = await readCachedBootstrap();
        if (cached && !get().boot) set({ boot: cached });
      }
    }
  },

  markOnboardingDone: () => {
    const boot = get().boot;
    if (boot) setLocalFlag(`onboarded:${boot.user.id}`, true);
    set({ onboardingDone: true });
  },

  completeOnboarding: async (payload, markDone = true) => {
    try {
      await api.submitOnboarding(payload);
      if (markDone) get().markOnboardingDone();
      await get().refreshBootstrap();
    } catch (e) {
      if (e instanceof NetworkError) {
        // Offline: applica localmente le impostazioni e salva in coda.
        const boot = get().boot;
        if (boot) {
          const patch: Partial<UserSettings> = {};
          if (payload.mother_tongue) patch.mother_tongue = payload.mother_tongue;
          if (payload.vocab_direction_mode) patch.vocab_direction_mode = payload.vocab_direction_mode;
          if (payload.vocab_jp_it_share != null) patch.vocab_jp_it_share = payload.vocab_jp_it_share;
          if (payload.writing_enabled != null) patch.writing_enabled = payload.writing_enabled;
          if (payload.daily_minutes) patch.daily_minutes = payload.daily_minutes;
          if (payload.skip_prerequisites != null) patch.skip_prerequisites = payload.skip_prerequisites;
          if (payload.new_cards_per_day) patch.new_cards_per_day = payload.new_cards_per_day;
          if (payload.display_name) boot.user.display_name = payload.display_name;
          await get().updateSettings(patch, true);
        }
        if (markDone) get().markOnboardingDone();
      } else {
        throw e;
      }
    }
  },

  updateSettings: async (patch, silent = false) => {
    const boot = get().boot;
    if (!boot) return;
    const next = { ...boot.settings, ...patch } as ResolvedUserSettings;
    const nextBoot = { ...boot, settings: next };
    set({ boot: nextBoot });
    await cacheBootstrap(nextBoot);
    const keys = Object.keys(patch) as (keyof UserSettings)[];
    const before = Object.fromEntries(keys.map((k) => [k, boot.settings[k as keyof ResolvedUserSettings]])) as Partial<UserSettings>;
    const confirmSaved = () => {
      if (silent) return;
      get().toast('Impostazione salvata.', 'success', {
        key: `settings:${keys.join(',')}`,
        action: { label: 'Annulla', run: () => void get().updateSettings(before, true) },
      });
    };
    const seq = ++settingsSeq;
    settingsPending += 1;
    const request = settingsQueue.then(() => api.putSettings(next));
    settingsQueue = request.catch(() => undefined).then(() => void (settingsPending -= 1));
    try {
      const res = await request;
      // Una modifica più recente è già partita: la sua risposta è quella che conta.
      if (seq !== settingsSeq) return confirmSaved();
      const updatedBoot = { ...nextBoot, settings: res.settings as ResolvedUserSettings };
      set({ boot: updatedBoot, online: true });
      await cacheBootstrap(updatedBoot);
      if (keys.some((k) => PLAN_KEYS.includes(k))) await get().refreshBootstrap();
      if (res.conflict) get().toast('Impostazioni aggiornate: erano state modificate da un altro dispositivo.', 'info');
      else confirmSaved();
    } catch (e) {
      if (e instanceof NetworkError) {
        set({ online: false });
        const op: SyncOperation = {
          id: api.newOpId(),
          entity_type: 'settings',
          entity_id: 'me',
          op_type: 'settings.update',
          payload: { settings: next, updated_at: Date.now() },
          client_timestamp: Date.now(),
          device_id: api.deviceId(),
        };
        const ops = await addToOutbox(op);
        set({ outboxCount: ops.length });
        get().toast('Offline: impostazioni salvate e in attesa di sincronizzazione.', 'info');
      } else if (e instanceof ApiError) {
        // Il server ha rifiutato: lo schermo torna a mostrare il valore reale.
        const current = get().boot;
        if (current) set({ boot: { ...current, settings: { ...current.settings, ...before } as ResolvedUserSettings } });
        get().toast(`Impostazione non salvata: ${e.message}`, 'error');
      }
    }
  },

  startSession: async (opts) => {
    const state = get();
    const boot = state.boot;
    if (!boot) throw new Error('Dati non caricati');
    // Sessione locale già attiva?
    if (state.session && state.sessionIsLocal && opts.resume !== false && state.session.status !== 'completed') {
      return state.session;
    }
    if (state.online) {
      try {
        const session = await api.createSession(opts);
        set({ session, sessionIsLocal: false, online: true, canUndo: !!session.state.undo });
        await saveLocalSession(null);
        return session;
      } catch (e) {
        if (!(e instanceof NetworkError)) throw e;
        set({ online: false });
      }
    }
    // Offline: costruisce la sessione localmente dalla cache.
    const queue = buildLocalQueue(boot, {
      deck_slugs: opts.deck_slugs!,
      include_early: opts.include_early,
      free_mode: opts.free_mode,
      new_extra: opts.new_extra,
      time_limit_minutes: opts.time_limit_minutes ?? boot.settings.daily_minutes,
    });
    const now = Date.now();
    const newUsed: Record<string, number> = {};
    for (const item of queue) {
      if (item.is_new) {
        const usedToday = boot.plan.new_used_today[item.deck_slug] ?? 0;
        newUsed[item.deck_slug] = Math.max(newUsed[item.deck_slug] ?? usedToday, usedToday) + 1;
      }
    }
    const local: LocalSessionState = {
      id: `local-${api.newOpId()}`,
      kind: opts.free_mode ? 'free' : opts.deck_slugs!.length > 1 ? 'multi' : 'single',
      deck_ids: boot.decks.filter((d) => opts.deck_slugs!.includes(d.slug)).map((d) => d.id),
      deck_slugs: opts.deck_slugs!,
      status: 'active',
      queue,
      answered: 0,
      results: [],
      new_used: newUsed,
      notes: ['Sessione offline: i progressi verranno sincronizzati automaticamente al ritorno della connessione.'],
      started_at: now,
      time_limit_ms: opts.free_mode ? null : (opts.time_limit_minutes ?? boot.settings.daily_minutes) * 60000,
      plan: {
        offline: true,
        free_mode: !!opts.free_mode,
        include_early: !!opts.include_early,
        capacity: boot.plan.capacity?.capacity ?? boot.plan.capacity,
        day_mode: 'standard',
      },
      version: 1,
      updated_at: now,
    };
    await saveLocalSession(local);
    const view = localView(local);
    set({ session: view, sessionIsLocal: true, canUndo: false });
    return view;
  },

  answer: async (rating, elapsedMs, opts) => {
    const state = get();
    const session = state.session;
    const boot = state.boot;
    if (!session || !boot) return null;
    const current = session.current;
    if (!current) return null;

    const useLocal = state.sessionIsLocal || !state.online || session.id.startsWith('local-');
    if (!useLocal) {
      try {
        const res = await api.answerSession(session.id, {
          op_id: api.newOpId(),
          card_id: current.card_id,
          direction: current.direction === 'default' ? undefined : current.direction,
          rating,
          elapsed_ms: elapsedMs,
          reviewed_at: Date.now(),
          writing_input: opts?.writingInput,
        });
        const st = session.state as Required<SessionView['state']>;
        // La risposta normale di `/answer` è il riepilogo ridotto (l'unione AnswerSession include anche SessionView).
        const resSession = res.session as AnswerSessionSummary;
        const nextResults = [...st.results, resSession.results[resSession.results.length - 1]].filter(Boolean);
        const nextSession: SessionView = {
          ...session,
          status: resSession.status,
          current: res.next,
          remaining: resSession.remaining,
          answered: resSession.answered,
          state: {
            ...st,
            queue: res.next ? [res.next, ...st.queue.slice(1)] : [],
            answered: resSession.answered,
            results: st.results.length < resSession.results.length ? resSession.results : nextResults,
          },
          updated_at: Date.now(),
        };
        // Aggiorna la copia locale dei progressi
        let nextBoot = boot;
        if (res.progress) {
          const existingIdx = boot.progress.findIndex(
            (p) => p.card_id === res.progress!.card_id && p.direction === res.progress!.direction,
          );
          const progress: CardProgress[] =
            existingIdx >= 0
              ? boot.progress.map((p, i) => (i === existingIdx ? res.progress! : p))
              : [...boot.progress, res.progress];
          nextBoot = { ...boot, progress };
        }
        set({ session: nextSession, boot: nextBoot, online: true, canUndo: true });
        await cacheBootstrap(nextBoot);
        if (res.finished) {
          await saveLocalSession(null);
          // Aggiorna statistiche/piano in background senza bloccare la schermata finale.
          setTimeout(() => {
            get().refreshBootstrap();
          }, 50);
        }
        return res.outcome;
      } catch (e) {
        if (!(e instanceof NetworkError)) throw e;
        // Rete caduta a metà sessione: passa alla modalità locale mantenendo la coda.
        set({ online: false });
        const local = viewToLocal(get().session!, session.id);
        await saveLocalSession(local);
        set({ sessionIsLocal: true, session: localView(local), canUndo: false });
        // riprova in locale
        return get().answer(rating, elapsedMs, opts);
      }
    }

    // ---- Esecuzione locale (offline) ----
    const card = boot.cards.find((c) => c.id === current.card_id);
    if (!card) return null;
    let writingResult: WritingResult | null = null;
    if (opts?.writingInput != null) {
      const { forms, script } = writingForms(card, isVocab(current.deck_slug) ? current.direction : 'default');
      writingResult = checkWritingOffline(forms, opts.writingInput, script);
    }
    const bootCopy: Bootstrap = {
      ...boot,
      progress: boot.progress.map((p) => ({ ...p })),
    };
    const localSession = (await getLocalSession()) ?? viewToLocal(session, session.id);
    const prevProgress = bootCopy.progress.find(
      (p) => p.card_id === current.card_id && p.direction === (isVocab(current.deck_slug) ? current.direction : 'default'),
    );
    const { outcome, progress, refund } = applyLocalReview(bootCopy, current, rating, elapsedMs, {
      writingInput: opts?.writingInput,
      writingResult,
      userId: boot.user.id,
    });

    // Coda di sincronizzazione: la revisione verrà applicata dal backend in modo idempotente.
    const op: SyncOperation = {
      id: api.newOpId(),
      entity_type: 'review',
      entity_id: current.card_id,
      op_type: 'review.create',
      client_timestamp: Date.now(),
      base_version: prevProgress?.version ?? 0,
      device_id: api.deviceId(),
      payload: {
        card_id: current.card_id,
        direction: current.direction,
        rating,
        elapsed_ms: elapsedMs,
        reviewed_at: Date.now(),
        was_early: current.was_early,
        free_mode: current.free_mode,
        writing_input: opts?.writingInput ?? null,
        base_version: prevProgress?.version ?? 0,
      },
    };
    const ops = await addToOutbox(op);

    localSession.undo = {
      op_id: op.id,
      card_id: current.card_id,
      direction: isVocab(current.deck_slug) ? current.direction : 'default',
      progress: prevProgress ?? null,
      queue: localSession.queue.slice(),
      new_used: { ...localSession.new_used },
      answered: localSession.answered,
      results: localSession.results.length,
    };

    // Avanza la coda locale
    const queue = localSession.queue.slice();
    queue.shift();
    const inLearning = outcome.state_after === 'learning' || outcome.state_after === 'relearning';
    if (inLearning && !current.free_mode && !current.was_early && current.requeues! < 3) {
      queue.push({ ...current, requeues: current.requeues! + 1 });
    }
    if (refund && localSession.new_used[current.deck_slug] != null) {
      localSession.new_used[current.deck_slug] = Math.max(0, localSession.new_used[current.deck_slug] - 1);
    }
    localSession.queue = queue;
    localSession.answered += 1;
    localSession.results.push({
      card_id: current.card_id,
      direction: current.direction,
      rating: outcome.rating,
      rating_applied: outcome.rating_applied,
      correct: outcome.rating_applied >= 3,
      elapsed_ms: elapsedMs,
      interval_days: outcome.interval_days,
      known_before: outcome.known_word.known_before,
      is_extra: current.is_extra!,
      was_early: current.was_early,
    });
    if (queue.length === 0) localSession.status = 'completed';
    localSession.version += 1;
    localSession.updated_at = Date.now();
    await saveLocalSession(localSession);
    await cacheBootstrap(bootCopy);
    set({
      boot: bootCopy,
      session: localView(localSession),
      sessionIsLocal: true,
      canUndo: true,
      outboxCount: ops.length,
    });
    return outcome;
  },

  undoAnswer: async () => {
    const { session, boot, sessionIsLocal } = get();
    if (!session || !boot || !get().canUndo) return false;

    if (!sessionIsLocal) {
      try {
        const updated = await api.undoSession(session.id);
        set({ session: updated, canUndo: false, online: true });
        await get().refreshBootstrap();
        return true;
      } catch (e) {
        if (e instanceof NetworkError) {
          set({ online: false });
          get().toast('Per annullare questa risposta serve la connessione.', 'error');
          return false;
        }
        set({ canUndo: false });
        get().toast(e instanceof Error ? e.message : 'Impossibile annullare', 'error');
        return false;
      }
    }

    const local = await getLocalSession();
    const snap = local?.undo;
    const ops = await getOutbox();
    if (!local || !snap || !ops.some((o) => o.id === snap.op_id)) {
      set({ canUndo: false });
      get().toast('Risposta già sincronizzata: non si può più annullare.', 'info');
      return false;
    }
    const remaining = ops.filter((o) => o.id !== snap.op_id);
    await setOutbox(remaining);
    const progress = boot.progress.filter((p) => !(p.card_id === snap.card_id && p.direction === snap.direction));
    if (snap.progress) progress.push(snap.progress);
    const nextBoot = { ...boot, progress };
    await cacheBootstrap(nextBoot);
    local.queue = snap.queue;
    local.new_used = snap.new_used;
    local.answered = snap.answered;
    local.results = local.results.slice(0, snap.results);
    local.status = 'active';
    local.version += 1;
    local.updated_at = Date.now();
    delete local.undo;
    await saveLocalSession(local);
    set({ boot: nextBoot, session: localView(local), canUndo: false, outboxCount: remaining.length });
    return true;
  },

  pauseSession: async () => {
    const session = get().session;
    if (!session) return;
    if (get().sessionIsLocal) {
      const local = await getLocalSession();
      if (local) {
        local.status = 'paused';
        local.updated_at = Date.now();
        await saveLocalSession(local);
      }
      set({ session: { ...session, status: 'paused' } });
      return;
    }
    try {
      const updated = await api.pauseSession(session.id);
      set({ session: updated });
    } catch {
      get().toast('Impossibile mettere in pausa la sessione offline. I progressi sono al sicuro.', 'error');
    }
  },

  resumeSession: async () => {
    const session = get().session;
    if (!session) return;
    if (get().sessionIsLocal) {
      const local = await getLocalSession();
      if (local) {
        local.status = 'active';
        local.updated_at = Date.now();
        await saveLocalSession(local);
      }
      set({ session: { ...session, status: 'active' } });
      return;
    }
    try {
      const updated = await api.resumeSession(session.id);
      set({ session: updated });
    } catch {
      get().toast('Impossibile riprendere la sessione. Riprova.', 'error');
    }
  },

  finishSession: async () => {
    const session = get().session;
    if (!session) return;
    if (get().sessionIsLocal) {
      const local = await getLocalSession();
      if (local) {
        local.status = 'completed';
        delete local.undo;
        local.updated_at = Date.now();
        await saveLocalSession(local);
      }
      set({ session: { ...session, status: 'completed' }, canUndo: false });
      get().syncNow(true);
      return;
    }
    try {
      await api.finishSession(session.id);
    } catch {
      /* la sessione resta salvata sul server */
    }
    await saveLocalSession(null);
    set({ session: null, sessionIsLocal: false });
    await get().refreshBootstrap();
  },

  abandonSession: async () => {
    const session = get().session;
    if (!session) return;
    if (get().sessionIsLocal) {
      const originServerId = (session.plan as { origin_server_id?: string })?.origin_server_id;
      if (originServerId) {
        api.abandonSession(originServerId).catch(() => undefined);
      }
      await saveLocalSession(null);
      set({ session: null, sessionIsLocal: false });
      await get().refreshBootstrap();
      return;
    }
    try {
      await api.abandonSession(session.id);
    } catch {
      /* ignore */
    }
    await saveLocalSession(null);
    set({ session: null, sessionIsLocal: false });
    await get().refreshBootstrap();
  },

  syncNow: async (silent = false) => {
    if (get().syncing) return;
    if (typeof navigator !== 'undefined' && !navigator.onLine) {
      set({ online: false });
      return;
    }
    const ops = await getOutbox();
    if (ops.length === 0) {
      if (!silent) await get().refreshBootstrap();
      return;
    }
    set({ syncing: true });
    try {
      const res = await api.pushSync(ops);
      const failed = res.results.filter((r) => r.result && (r.result as { error?: string }).error);
      const failedIds = new Set(failed.map((r) => r.op_id));
      const remaining = ops.filter((o) => failedIds.has(o.id));
      await setOutbox(remaining);
      // Abbandona l'eventuale sessione server originale convertita in locale.
      const session = get().session;
      const originServerId = session ? (session.plan as { origin_server_id?: string })?.origin_server_id : undefined;
      if (originServerId) api.abandonSession(originServerId).catch(() => undefined);
      set({
        syncing: false,
        online: true,
        outboxCount: remaining.length,
        lastSyncAt: res.server_time,
      });
      await get().refreshBootstrap();
      if (!silent) {
        if (res.conflicts > 0) {
          get().toast(`Sincronizzazione completata con ${res.conflicts} conflitto/i risolto/i automaticamente. Le revisioni non sono state duplicate.`, 'info');
        } else {
          get().toast(`Sincronizzato: ${res.applied} operazioni applicate${res.duplicates ? `, ${res.duplicates} già presenti` : ''}.`, 'success');
        }
      }
    } catch (e) {
      set({ syncing: false });
      if (e instanceof NetworkError) {
        set({ online: false });
        if (!silent) get().toast('Ancora offline: le operazioni restano in coda.', 'info');
      } else {
        if (!silent) get().toast(e instanceof Error ? e.message : 'Errore di sincronizzazione', 'error');
      }
    }
  },

  login: async (email, password) => {
    const res = await api.authLogin(email, password);
    api.setToken(res.token);
    await saveLocalSession(null);
    set({ session: null, sessionIsLocal: false });
    await get().init(true);
  },

  register: async (email, password, name) => {
    const res = await api.authRegister(email, password, name);
    api.setToken(res.token);
    await get().init(true);
  },

  logout: async () => {
    try {
      await api.authLogout();
    } catch {
      /* ignore */
    }
    api.setToken(null);
    await saveLocalSession(null);
    set({ session: null, sessionIsLocal: false, boot: null, ready: false });
    await get().init(true);
  },

  wipeAllData: async (confirm) => {
    const boot = get().boot;
    const res = await api.wipeAllData(confirm);
    // Pulizia completa della copia locale (cache, coda offline, sessione locale).
    await saveLocalSession(null);
    await setOutbox([]);
    await clearCache();
    try {
      if (boot) localStorage.removeItem(`fudatomo:onboarded:${boot.user.id}`);
    } catch {
      /* storage non disponibile */
    }
    set({ session: null, sessionIsLocal: false, outboxCount: 0, onboardingDone: false, lastSyncAt: null });
    if (res.account_deleted) {
      // Account ospite eliminato: il token non è più valido, si riparte da un nuovo ospite.
      api.setToken(null);
      set({ boot: null, ready: false });
      await get().init(true);
    } else {
      await get().refreshBootstrap();
    }
  },

  checkWriting: async (cardId, direction, input) => {
    const boot = get().boot;
    const card = boot?.cards.find((c) => c.id === cardId);
    if (!card) throw new Error('Carta non trovata');
    const { forms, script } = writingForms(card, direction);
    if (get().online) {
      try {
        return await api.checkWriting(forms, input, script);
      } catch (e) {
        if (!(e instanceof NetworkError)) throw e;
      }
    }
    return checkWritingOffline(forms, input, script);
  },
}));

// Helper esportati per le pagine
export { comboEligibility, cardExtra };
