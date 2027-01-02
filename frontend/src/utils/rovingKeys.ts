import type { KeyboardEvent } from 'react';

const STEP: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

/**
 * Navigazione con le frecce per schede e gruppi di scelta (pattern WAI-ARIA):
 * si entra con Tab sulla voce selezionata, le frecce (e Inizio/Fine) spostano e
 * selezionano. Da collegare al contenitore `tablist` / `radiogroup`.
 */
export function onRovingKey(e: KeyboardEvent<HTMLElement>) {
  const items = Array.from(e.currentTarget.querySelectorAll<HTMLElement>('[role="tab"], [role="radio"]')).filter(
    (el) => !el.hasAttribute('disabled'),
  );
  const index = items.indexOf(e.target as HTMLElement);
  if (index < 0 || e.altKey || e.ctrlKey || e.metaKey) return;
  let next: number;
  if (e.key in STEP) next = (index + STEP[e.key] + items.length) % items.length;
  else if (e.key === 'Home') next = 0;
  else if (e.key === 'End') next = items.length - 1;
  else return;
  e.preventDefault();
  items[next].focus();
  items[next].click();
}
