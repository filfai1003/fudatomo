import { apiGet, expect, onboard, test } from './helpers';
import { readFileSync } from 'node:fs';

test.beforeEach(async ({ page }) => {
  await onboard(page);
});

const settings = async (page: Parameters<typeof apiGet>[0]) => (await apiGet(page, '/api/bootstrap')).settings;

test('aspetto: ogni interruttore salva, si può annullare e resta dopo il ricaricamento', async ({ page }) => {
  await page.goto('/impostazioni/aspetto');
  for (const name of ['Testo grande', 'Riduci animazioni', 'Mostra lettura']) {
    const sw = page.getByRole('switch', { name });
    const before = await sw.getAttribute('aria-checked');
    await sw.click();
    await expect(sw).not.toHaveAttribute('aria-checked', before!);
    await page.getByRole('button', { name: 'Annulla' }).last().click();
    await expect(sw).toHaveAttribute('aria-checked', before!);
  }
  await page.getByRole('switch', { name: 'Testo grande' }).click();
  await expect.poll(async () => (await settings(page)).large_text).toBe(true);
  await page.reload();
  await expect(page.locator('body')).toHaveClass(/large-text/);
});

test('studio: direzioni con le frecce, distribuzione, scrittura coerente', async ({ page }) => {
  await page.goto('/impostazioni/studio');
  await page.getByRole('radio', { name: 'Giapponese → Italiano' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('radio', { name: 'Italiano → Giapponese' })).toBeChecked();
  await expect(page.getByRole('radio', { name: 'Italiano → Giapponese' })).toBeFocused();
  await page.keyboard.press('End');
  await page.getByLabel(/Distribuzione/).fill('40');
  await expect.poll(async () => (await settings(page)).vocab_jp_it_share).toBe(40);

  const writing = page.getByRole('switch', { name: 'Pratica di scrittura' });
  await writing.click();
  await expect(writing).toBeChecked();
  await page.getByRole('radio', { name: 'Giapponese → Italiano' }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Ora studi solo' })).toBeVisible();
  await writing.click();
  await expect.poll(async () => (await settings(page)).writing_enabled).toBe(false);
  await page.goto('/mazzi/vocabolario');
  await expect(page.getByRole('switch', { name: 'Scrittura per questo mazzo' })).not.toBeChecked();
});

test('carico: stepper, preset, tempo con le frecce, piano adattivo, modalità', async ({ page }) => {
  await page.goto('/impostazioni/carico');
  await page.getByRole('button', { name: 'Aumenta: Nuove carte al giorno: Hiragana' }).click();
  await page.getByRole('group', { name: 'Valori rapidi per Nuove carte al giorno: Katakana' }).getByRole('button', { name: '10' }).click();
  await page.getByRole('radio', { name: '15 min' }).focus();
  await page.keyboard.press('ArrowRight');
  await page.getByRole('switch', { name: 'Piano adattivo' }).click();
  await page.getByRole('switch', { name: 'Salta prerequisiti' }).click();
  await page.getByLabel('Modalità predefinita delle sessioni').selectOption('light');
  await expect.poll(() => settings(page)).toMatchObject({
    new_cards_per_day: { hiragana: 6, katakana: 10 },
    daily_minutes: 30,
    adaptive_enabled: false,
    skip_prerequisites: true,
    session_mode: 'light',
  });
});

test('account: errori accanto al modulo, registrazione, uscita confermata, accesso', async ({ page }, info) => {
  const email = `e2e-${Date.now()}-${info.workerIndex}@example.test`;
  await page.goto('/impostazioni/account');
  const submit = page.getByRole('button', { name: 'Crea account e sincronizza' });
  await submit.click();
  await expect(page.getByRole('alert')).toContainText('«@»');
  await page.getByLabel('Email').fill(email);
  await page.getByLabel(/^Password/).fill('corta');
  await submit.click();
  await expect(page.getByRole('alert')).toContainText('8 caratteri');
  await page.getByLabel(/^Password/).fill('password-lunga');
  await page.getByRole('button', { name: 'Mostra password' }).click();
  await expect(page.getByLabel(/^Password/)).toHaveAttribute('type', 'text');
  await page.getByLabel('Nome').fill('Aki');
  await submit.click();
  await expect(page.getByText('Sincronizzato', { exact: true })).toBeVisible();

  await page.getByRole('button', { name: 'Esci dall’account' }).click();
  await page.getByRole('button', { name: 'Resta' }).click();
  await page.getByRole('button', { name: 'Esci dall’account' }).click();
  await page.getByRole('button', { name: 'Esci', exact: true }).click();

  await expect(page, 'dopo l’uscita si riparte da un nuovo ospite').toHaveURL(/onboarding/);
  await onboard(page);
  await page.goto('/impostazioni/account');
  await page.getByRole('tab', { name: 'Crea account' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText('non vengono trasferiti')).toBeVisible();
  await page.getByLabel('Email').fill(email);
  await page.getByLabel(/^Password/).fill('sbagliata-123');
  await page.getByRole('button', { name: 'Accedi', exact: true }).click();
  await expect(page.locator('.toast.error')).toBeVisible();
  await page.getByLabel(/^Password/).fill('password-lunga');
  await page.getByRole('button', { name: 'Accedi', exact: true }).click();
  await expect(page.getByText(email)).toBeVisible();
});

test('backup: esporta, rifiuta un file non valido, ripristina dopo conferma', async ({ page }) => {
  await page.goto('/impostazioni/backup');
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Esporta backup' }).click()]);
  const content = readFileSync(await download.path());
  expect(JSON.parse(content.toString()).format).toBe('fudatomo-backup');

  const input = page.getByLabel('File di backup da ripristinare');
  await input.setInputFiles({ name: 'rotto.json', mimeType: 'application/json', buffer: Buffer.from('ciao') });
  await page.getByRole('button', { name: 'Ripristina', exact: true }).click();
  await expect(page.getByText('non è un backup di Fudatomo')).toBeVisible();

  await input.setInputFiles({ name: 'ok.json', mimeType: 'application/json', buffer: content });
  await page.getByRole('button', { name: 'Annulla' }).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await input.setInputFiles({ name: 'ok.json', mimeType: 'application/json', buffer: content });
  await page.getByRole('button', { name: 'Ripristina', exact: true }).click();
  await expect(page.getByText('Ripristino completato')).toBeVisible();
});

test('eliminazione dati: bloccata senza la parola, poi si riparte da capo', async ({ page }) => {
  await page.goto('/impostazioni/dati');
  const wipe = page.getByRole('button', { name: 'Elimina tutti i dati' });
  await expect(wipe).toBeDisabled();
  await page.getByLabel('Scrivi ELIMINA per confermare').fill('ELIMINA');
  await wipe.click();
  await expect(page).toHaveURL(/onboarding/);
});

test('indice, sottopagine e ritorno', async ({ page }) => {
  await page.goto('/impostazioni');
  await page.getByRole('link', { name: /Informazioni/ }).click();
  await expect(page.getByText('Annulla ultima risposta')).toBeVisible();
  await page.getByRole('button', { name: 'Torna alle impostazioni' }).click();
  await expect(page).toHaveURL(/impostazioni$/);
  await page.getByRole('link', { name: /Sincronizzazione/ }).click();
  await expect(page.getByRole('switch')).toHaveCount(0);
  await page.getByRole('button', { name: 'Sincronizza ora' }).click();
  await expect(page.getByText(/Ultima sincronizzazione|Nessuna sincronizzazione/)).toBeVisible();
});
