import { useId, useState, type ReactNode } from 'react';
import { IconChevronDown } from './Icons';

interface DisclosureProps {
  /** Titolo del pannello (sempre visibile). */
  title: string;
  /** Riga di riepilogo facoltativa sotto il titolo. */
  subtitle?: string;
  /** Aperto di default (usare con parsimonia). */
  defaultOpen?: boolean;
  children: ReactNode;
}

/**
 * Pannello espandibile accessibile (progressive disclosure): pulsante con
 * `aria-expanded`/`aria-controls`, contenuto montato solo quando è aperto.
 * Il contenuto resta raggiungibile da tastiera e screen reader.
 */
export function Disclosure({ title, subtitle, defaultOpen = false, children }: DisclosureProps) {
  const [open, setOpen] = useState(defaultOpen);
  const id = useId();
  return (
    <div className={`disclosure ${open ? 'open' : ''}`}>
      <button
        type="button"
        className="disclosure-btn"
        aria-expanded={open}
        aria-controls={id}
        onClick={() => setOpen((v) => !v)}
      >
        <span className="grow">
          <strong>{title}</strong>
          {subtitle && <span className="sub">{subtitle}</span>}
        </span>
        <IconChevronDown size={18} className="disclosure-chev" aria-hidden="true" />
      </button>
      {open && (
        <div className="disclosure-body" id={id}>
          {children}
        </div>
      )}
    </div>
  );
}
