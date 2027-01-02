import { answered, apiGet, expect, onboard, test } from './helpers';

test('percorso completo: passi, frecce, indietro e arrivo in Home', async ({ page }) => {
  await page.goto('/mazzi');
  await expect(page, 'senza onboarding si viene riportati all’inizio').toHaveURL(/onboarding/);
  await page.getByLabel('Come vuoi essere chiamato?').fill('Aki');
  await page.getByRole('button', { name: 'Iniziamo' }).click();
  await expect(page.getByText('Passo 1 di 3')).toBeVisible();

  await page.getByRole('radio', { name: /^Principiante/ }).focus();
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('radio', { name: /^Conosco già gli Hiragana/ })).toBeChecked();
  await page.keyboard.press('ArrowUp');
  await page.getByRole('button', { name: 'Continua' }).click();

  await page.getByRole('switch', { name: 'Pratica di scrittura' }).click();
  await expect(page.getByText('scegli quella direzione')).toBeVisible();
  await page.getByRole('radio', { name: 'Entrambe' }).click();
  await expect(page.getByLabel(/Distribuzione/)).toBeVisible();
  await page.getByRole('button', { name: 'Indietro' }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  await page.getByRole('button', { name: '30 minuti' }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  await page.getByRole('button', { name: /Salta il test/ }).click();

  await expect(page.getByText('Aki, riprendi')).toBeVisible();
  await page.reload();
  await expect(page).not.toHaveURL(/onboarding/);
  const { settings } = await apiGet(page, '/api/bootstrap');
  expect(settings).toMatchObject({ daily_minutes: 30, writing_enabled: true, vocab_direction_mode: 'both' });
});

test('test di posizionamento: correzione dell’ultima risposta e salvataggio', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Iniziamo' }).click();
  await page.getByRole('radio', { name: /^Conosco entrambi/ }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  await page.getByRole('button', { name: 'Continua' }).click();
  await page.getByRole('button', { name: /Inizia il test/ }).click();

  const counter = page.locator('.onboarding .badge');
  await expect(counter).toHaveText(/^1 \//);
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.getByRole('button', { name: 'Lo sapevo già' }).click();
  await expect(counter).toHaveText(/^2 \//);
  await page.getByRole('button', { name: 'Correggi la risposta precedente' }).click();
  await expect(counter).toHaveText(/^1 \//);
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.getByRole('button', { name: 'Non lo conoscevo' }).click();
  await page.getByRole('button', { name: 'Mostra risposta' }).click();
  await page.getByRole('button', { name: 'Lo sapevo già' }).click();
  await page.getByRole('button', { name: /Interrompi il test/ }).click();

  await expect(page.getByText(/Posizionamento completato: 1 contenuti/)).toBeVisible();
  await expect(page.getByRole('button', { name: /Studia ora/ })).toBeVisible();
});

test('utente avanzato: tutti i mazzi sbloccati', async ({ page }) => {
  await onboard(page, 'Utente avanzato');
  await page.goto('/mazzi');
  await page.getByRole('tab', { name: 'Bloccati' }).click();
  await expect(page.getByText('Nessun mazzo corrisponde')).toBeVisible();
  await page.goto('/studio');
  await expect(answered(page)).toHaveText(/^0 \/ /);
});
