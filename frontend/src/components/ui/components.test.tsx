// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { NumberStepper } from './NumberStepper';
import { Modal } from './Modal';
import { Disclosure } from './Disclosure';
import { HBar } from './ProgressRing';
import { RatingStamps } from '../../features/study/RatingStamps';
import { ToastStack } from '../../app/Layout';
import { useStore } from '../../app/store';
import { onRovingKey } from '../../utils/rovingKeys';

afterEach(cleanup);

describe('NumberStepper', () => {
  function Host({ spy }: { spy: (v: number) => void }) {
    const [v, set] = useState(5);
    return (
      <NumberStepper label="Nuove" value={v} min={0} max={10} presets={[1, 10]} onChange={(n) => (set(n), spy(n))} />
    );
  }

  it('incrementa, applica i preset e limita il valore digitato', async () => {
    const spy = vi.fn();
    const user = userEvent.setup();
    render(<Host spy={spy} />);
    await user.click(screen.getByRole('button', { name: 'Aumenta: Nuove' }));
    expect(spy).toHaveBeenLastCalledWith(6);
    await user.click(screen.getByRole('button', { name: '10' }));
    expect((screen.getByRole('button', { name: 'Aumenta: Nuove' }) as HTMLButtonElement).disabled).toBe(true);
    const input = screen.getByRole('textbox', { name: 'Nuove' }) as HTMLInputElement;
    await user.clear(input);
    await user.type(input, '999');
    await user.tab();
    expect(input.value).toBe('10');
    await user.clear(input);
    await user.tab();
    expect(input.value).toBe('10');
  });

  it('risponde alle frecce su e giù', async () => {
    const spy = vi.fn();
    const user = userEvent.setup();
    render(<Host spy={spy} />);
    await user.click(screen.getByRole('textbox', { name: 'Nuove' }));
    await user.keyboard('{ArrowDown}');
    expect(spy).toHaveBeenLastCalledWith(4);
    await user.keyboard('{ArrowUp}');
    expect(spy).toHaveBeenLastCalledWith(5);
  });
});

describe('Modal', () => {
  function Host() {
    const [open, setOpen] = useState(false);
    return (
      <>
        <button onClick={() => setOpen(true)}>Apri</button>
        {open && (
          <Modal title="Conferma" onClose={() => setOpen(false)}>
            <button>Primo</button>
            <button>Ultimo</button>
          </Modal>
        )}
      </>
    );
  }

  it('prende il focus, lo trattiene, si chiude con Esc e lo restituisce', async () => {
    const user = userEvent.setup();
    render(<Host />);
    const opener = screen.getByRole('button', { name: 'Apri' });
    await user.click(opener);
    const dialog = screen.getByRole('dialog');
    expect(document.activeElement).toBe(dialog);
    await user.tab({ shift: true });
    expect(document.activeElement?.textContent).toBe('Ultimo');
    await user.tab();
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Chiudi');
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(document.activeElement).toBe(opener);
  });
});

describe('Disclosure, HBar, RatingStamps', () => {
  it('il pannello si apre e dichiara lo stato', async () => {
    render(
      <Disclosure title="Dettagli">
        <p>contenuto</p>
      </Disclosure>,
    );
    const btn = screen.getByRole('button');
    expect(screen.queryByText('contenuto')).toBeNull();
    await userEvent.click(btn);
    expect(btn.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByText('contenuto')).toBeTruthy();
  });

  it('la barra resta tra 0 e 100 anche con massimo nullo', () => {
    render(<HBar label="Voce" value={5} max={0} />);
    expect(screen.getByRole('progressbar').getAttribute('aria-valuenow')).toBe('0');
  });

  it('quattro valutazioni con significato e intervallo leggibili', async () => {
    const onRate = vi.fn();
    render(<RatingStamps onRate={onRate} disabled={false} preview={(r) => `${r} g`} />);
    expect(screen.getAllByRole('button')).toHaveLength(4);
    await userEvent.click(screen.getByRole('button', { name: /^Bene: Ricordato\. Prossimo ripasso: 3 g/ }));
    expect(onRate).toHaveBeenCalledWith(3);
  });
});

describe('ToastStack', () => {
  it('esegue l’azione e chiude il messaggio', async () => {
    const run = vi.fn();
    render(<ToastStack />);
    const { act } = await import('@testing-library/react');
    act(() => useStore.getState().toast('Salvata', 'success', { action: { label: 'Annulla', run } }));
    await userEvent.click(screen.getByRole('button', { name: 'Annulla' }));
    expect(run).toHaveBeenCalled();
    expect(screen.queryByText('Salvata')).toBeNull();
  });
});

describe('frecce su schede e gruppi di scelta', () => {
  function Tabs() {
    const [v, set] = useState('a');
    return (
      <div role="tablist" onKeyDown={onRovingKey}>
        {['a', 'b', 'c'].map((k) => (
          <button key={k} role="tab" aria-selected={v === k} tabIndex={v === k ? 0 : -1} onClick={() => set(k)}>
            {k}
          </button>
        ))}
      </div>
    );
  }

  it('Destra/Sinistra ciclano, Inizio/Fine saltano agli estremi, Tab entra sulla selezionata', async () => {
    const user = userEvent.setup();
    render(<Tabs />);
    const selected = () => screen.getByRole('tab', { selected: true }).textContent;
    await user.tab();
    expect(document.activeElement?.textContent).toBe('a');
    await user.keyboard('{ArrowLeft}');
    expect(selected()).toBe('c');
    await user.keyboard('{ArrowRight}');
    expect(selected()).toBe('a');
    await user.keyboard('{End}');
    expect(selected()).toBe('c');
    await user.keyboard('{Home}');
    expect(selected()).toBe('a');
    await user.keyboard('x');
    expect(selected()).toBe('a');
  });
});
