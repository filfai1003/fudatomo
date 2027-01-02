import { answered, expect, onboard, test } from './helpers';

test('scrittura: campo, verifica errata, limite a «Difficile», interruttore in sessione', async ({ page }) => {
  await onboard(page, 'Utente avanzato', { direction: 'Italiano → Giapponese', writing: true });
  await page.goto('/mazzi/vocabolario');
  await page.getByRole('button', { name: 'Studia Vocabolario' }).click();

  const field = page.getByLabel('Risposta in giapponese');
  await page.getByRole('button', { name: 'Verifica' }).click();
  await expect(page.getByRole('alert')).toContainText('Scrivi la risposta');
  await field.fill('zzzz');
  await page.getByRole('button', { name: 'Verifica' }).click();
  await expect(page.getByText('Scrittura da correggere')).toBeVisible();
  await page.getByRole('button', { name: /^Facile:/ }).click();
  await expect(page.getByText(/limitata a «Difficile»/)).toBeVisible();
  await expect(answered(page)).toHaveText(/^1 /);

  await page.getByRole('button', { name: 'Scrittura: attiva' }).click();
  await expect(field).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Mostra risposta' })).toBeVisible();
});

test('la scrittura non compare dove non ha effetto', async ({ page }) => {
  await onboard(page);
  await page.goto('/studio');
  await expect(answered(page)).toBeVisible();
  await expect(page.getByRole('button', { name: /Scrittura:/ })).toHaveCount(0);
});
