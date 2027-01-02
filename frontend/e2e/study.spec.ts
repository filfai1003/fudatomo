import { answered, apiGet, expect, onboard, rate, test } from './helpers';
import type { Page } from '@playwright/test';

const undoButton = (page: Page) => page.getByRole('button', { name: 'Annulla ultima risposta' });
const prompt = (page: Page) => page.locator('.kana-big');

test.beforeEach(async ({ page }) => {
  await onboard(page);
  await page.getByRole('button', { name: /Studia ora/ }).click();
  await expect(answered(page)).toHaveText('0 / 5');
});

test('annulla con il pulsante: carta, contatore e server tornano indietro', async ({ page }) => {
  await expect(undoButton(page)).toHaveCount(0);
  const first = await prompt(page).textContent();
  await rate(page, 'Bene');
  await expect(prompt(page)).not.toHaveText(first!);
  await undoButton(page).click();
  await expect(page.getByText('Ultima risposta annullata.')).toBeVisible();
  await expect(prompt(page)).toHaveText(first!);
  await expect(answered(page)).toHaveText('0 / 5');
  await expect(undoButton(page), 'un solo livello').toHaveCount(0);
  expect((await apiGet(page, '/api/bootstrap')).progress).toHaveLength(0);
});

test('tastiera: Invio scopre, 3 valuta, Z annulla; il campo vuoto accetta Ctrl+Z', async ({ page }) => {
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.keyboard.press('3');
  await expect(answered(page)).toHaveText(/^1 /);
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.keyboard.press('z');
  await expect(answered(page)).toHaveText(/^0 /);

  await rate(page, 'Facile');
  await expect(answered(page)).toHaveText(/^1 /);
  const field = page.getByLabel('Lettura in romaji');
  await field.fill('z');
  await field.press('Control+z');
  await expect(answered(page), 'con del testo è l’annulla del campo').toHaveText(/^1 /);
  await field.fill('');
  await field.press('Control+z');
  await expect(answered(page)).toHaveText(/^0 /);
});

test('lettura in romaji: errore per campo vuoto, verifica giusta e sbagliata', async ({ page }) => {
  await page.getByRole('button', { name: 'Verifica' }).click();
  await expect(page.getByRole('alert')).toContainText('Scrivi la lettura');
  await page.getByLabel('Lettura in romaji').fill('zzz');
  await page.getByLabel('Lettura in romaji').press('Enter');
  await expect(page.locator('.answer-panel .info-banner.warn')).toBeVisible();
  await page.getByRole('button', { name: /^Ancora:/ }).click();
  await expect(answered(page)).toHaveText(/^1 /);
  const roman: Record<string, string> = { あ: 'a', い: 'i', う: 'u', え: 'e', お: 'o' };
  const char = (await prompt(page).textContent())!;
  await page.getByLabel('Lettura in romaji').fill(roman[char] ?? 'a');
  await page.getByRole('button', { name: 'Verifica' }).click();
  await expect(page.locator('.answer-panel .info-banner.sage')).toBeVisible();
});

test('menu: Esc lo chiude; finché è aperto o c’è una finestra i tasti non valutano', async ({ page }) => {
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.keyboard.press('3');
  await expect(answered(page)).toHaveText(/^0 /);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);

  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.getByRole('menuitem', { name: 'Termina sessione' }).click();
  await page.keyboard.press('3');
  await expect(answered(page)).toHaveText(/^0 /);
  await page.getByRole('button', { name: 'Continua a studiare' }).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('Invio su un pulsante fa solo ciò che il pulsante promette', async ({ page }) => {
  await page.getByRole('button', { name: /torna alla Home/ }).focus();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('button', { name: /Riprendi ora/ })).toBeVisible();
});

test('pausa: uscita senza perdere nulla, ripresa, abbandono con conferma', async ({ page }) => {
  await rate(page, 'Bene');
  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.getByRole('menuitem', { name: 'Metti in pausa' }).click();
  await page.getByRole('button', { name: /Torna alla Home/ }).click();
  await page.getByRole('button', { name: /Riprendi ora/ }).click();
  await expect(answered(page)).toHaveText(/^1 /);

  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.getByRole('menuitem', { name: 'Metti in pausa' }).click();
  await page.getByRole('button', { name: 'Riprendi la sessione' }).click();
  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.getByRole('menuitem', { name: 'Metti in pausa' }).click();
  await page.getByRole('button', { name: 'Abbandona sessione' }).click();
  await page.getByRole('button', { name: 'Tienila in pausa' }).click();
  await page.getByRole('button', { name: 'Abbandona sessione' }).click();
  await page.getByRole('button', { name: 'Abbandona', exact: true }).click();
  await expect(page.getByRole('button', { name: /Studia ora/ })).toBeVisible();
  expect((await apiGet(page, '/api/sessions/active')).session).toBeNull();
});

test('dopo un ricaricamento la sessione riprende e si può ancora annullare', async ({ page }) => {
  await rate(page, 'Bene');
  await expect(answered(page)).toHaveText(/^1 /);
  await page.reload();
  await expect(answered(page)).toHaveText(/^1 /);
  await undoButton(page).click();
  await expect(answered(page)).toHaveText(/^0 /);
});

test('riepilogo finale: annullabile, poi definitivo con «Torna alla Home»', async ({ page }) => {
  for (let i = 0; i < 5; i++) {
    await rate(page, 'Bene');
    if (i < 4) await expect(answered(page)).toHaveText(`${i + 1} / 5`);
  }
  await expect(page.getByRole('heading', { name: 'Sessione completata' })).toBeVisible();
  await undoButton(page).click();
  await expect(answered(page)).toHaveText('4 / 5');
  await rate(page, 'Facile');
  await page.getByRole('button', { name: 'Torna alla Home' }).click();
  await expect(page.getByRole('button', { name: /Studia ora/ })).toContainText('Nessuna carta in scadenza');
  expect((await apiGet(page, '/api/stats')).summary.total_reviews).toBe(5);

  // Senza nulla da studiare compare la configurazione, non una schermata vuota.
  await page.getByRole('button', { name: /Studia ora/ }).click();
  await expect(page.getByRole('heading', { name: 'Nuova sessione' })).toBeVisible();
  await page.getByRole('button', { name: 'Tempo limitato' }).click();
  await page.getByRole('button', { name: '10 min' }).click();
  await page.getByRole('button', { name: 'Aumenta: Nuove carte extra' }).click();
  await page.getByRole('button', { name: 'Inizia sessione' }).click();
  await expect(answered(page)).toHaveText(/^0 /);
});

test('terminare in anticipo conferma quante risposte sono salvate', async ({ page }) => {
  await rate(page, 'Difficile');
  await expect(answered(page)).toHaveText(/^1 /);
  await page.getByRole('button', { name: 'Opzioni sessione' }).click();
  await page.getByRole('menuitem', { name: 'Termina sessione' }).click();
  await page.getByRole('button', { name: 'Termina ora' }).click();
  await expect(page.getByText('Sessione terminata: 1 risposta salvata.')).toBeVisible();
});
