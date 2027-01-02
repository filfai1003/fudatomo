import { expect, test as base, type Page } from '@playwright/test';

/** Ogni test fallisce se la pagina lancia un errore JavaScript. */
export const test = base.extend<{ pageErrors: void }>({
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('pageerror', (e) => errors.push(e.message));
      await use();
      expect(errors, 'errori JavaScript in pagina').toEqual([]);
    },
    { auto: true },
  ],
});
export { expect };

/** Nuovo ospite che completa l'onboarding dall'interfaccia. */
export async function onboard(page: Page, level = 'Principiante assoluto', opts: { direction?: string; writing?: boolean } = {}) {
  await page.goto('/');
  await page.getByRole('button', { name: 'Iniziamo' }).click();
  await page.getByRole('radio', { name: new RegExp(`^${level}`) }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  if (opts.direction) await page.getByRole('radio', { name: opts.direction }).click();
  if (opts.writing) await page.getByRole('switch', { name: 'Pratica di scrittura' }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  await page.getByRole('button', { name: /Salta il test/ }).click();
  await expect(page.getByRole('button', { name: /Studia ora/ })).toBeVisible();
}

export const answered = (page: Page) => page.locator('.study-title .count');

/** Scopre la carta corrente e la valuta. */
export async function rate(page: Page, label: 'Ancora' | 'Difficile' | 'Bene' | 'Facile') {
  await page.getByRole('button', { name: /^(Mostra risposta|Salta la scrittura)/ }).click();
  await page.getByRole('button', { name: new RegExp(`^${label}:`) }).click();
}

/** Legge dall'API lo stato dell'utente corrente. */
export function apiGet<T = any>(page: Page, path: string): Promise<T> {
  return page.evaluate(async (p) => {
    const res = await fetch(p, { headers: { Authorization: `Bearer ${localStorage.getItem('fudatomo:token')}` } });
    return res.json();
  }, path);
}
