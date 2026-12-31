import { useEffect, useState } from 'react';

interface Props {
  /** Etichetta accessibile del controllo (es. «Nuove carte al giorno per Hiragana»). */
  label: string;
  value: number;
  onChange: (value: number) => void;
  min?: number;
  max?: number;
  step?: number;
  /** Valori rapidi facoltativi per i range ampi (es. 1, 5, 10, 20). */
  presets?: number[];
  /** Nasconde il testo «Valori da … a …» (per griglie compatte). */
  compact?: boolean;
}

/**
 * Stepper numerico accessibile: sostituisce `<input type="number">` e i suoi
 * spinner nativi (che causano modifiche involontarie e non sono coerenti tra
 * browser). Pulsanti − / + larghi 52×52 px, valore sempre digitabile
 * (`inputmode="numeric"`, nessun tasto freccia), limiti espliciti, preset.
 */
export function NumberStepper({ label, value, onChange, min = 0, max = 99, step = 1, presets, compact = false }: Props) {
  const [text, setText] = useState(String(value));

  useEffect(() => {
    setText(String(value));
  }, [value]);

  const clamp = (v: number) => Math.min(max, Math.max(min, Math.round(v)));

  const handleTyping = (raw: string) => {
    const digits = raw.replace(/[^\d]/g, '').slice(0, 4);
    setText(digits);
    if (digits !== '') {
      const n = Number(digits);
      if (Number.isFinite(n)) onChange(clamp(n));
    }
  };

  const handleBlur = () => {
    const n = Number(text);
    if (text === '' || !Number.isFinite(n)) {
      setText(String(value));
      return;
    }
    const c = clamp(n);
    setText(String(c));
    if (c !== value) onChange(c);
  };

  return (
    <div className="stepper-wrap">
      <div className="stepper" role="group" aria-label={label}>
        <button
          type="button"
          className="stepper-btn"
          aria-label={`Diminuisci: ${label}`}
          disabled={value <= min}
          onClick={() => onChange(clamp(value - step))}
        >
          −
        </button>
        <input
          className="stepper-input"
          type="text"
          inputMode="numeric"
          pattern="[0-9]*"
          autoComplete="off"
          spellCheck={false}
          aria-label={label}
          value={text}
          onChange={(e) => handleTyping(e.target.value)}
          onBlur={handleBlur}
          onKeyDown={(e) => {
            if (e.key === 'ArrowUp') {
              e.preventDefault();
              onChange(clamp(value + step));
            } else if (e.key === 'ArrowDown') {
              e.preventDefault();
              onChange(clamp(value - step));
            } else if (e.key === 'Enter') {
              (e.target as HTMLInputElement).blur();
            }
          }}
        />
        <button
          type="button"
          className="stepper-btn"
          aria-label={`Aumenta: ${label}`}
          disabled={value >= max}
          onClick={() => onChange(clamp(value + step))}
        >
          +
        </button>
      </div>
      {presets && presets.length > 0 && (
        <div className="stepper-presets" role="group" aria-label={`Valori rapidi per ${label}`}>
          {presets.map((p) => (
            <button
              key={p}
              type="button"
              className={`stepper-preset ${value === p ? 'active' : ''}`}
              aria-pressed={value === p}
              onClick={() => onChange(clamp(p))}
            >
              {p}
            </button>
          ))}
        </div>
      )}
      {!compact && (
        <span className="tiny">
          Valori da {min} a {max}
        </span>
      )}
    </div>
  );
}
