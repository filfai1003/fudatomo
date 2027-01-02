import { answered, apiGet, expect, onboard, rate, test } from './helpers';

// Qui il service worker è attivo: si prova la PWA vera.
test.use({ serviceWorkers: 'allow' });

test('offline: ricarica, studia, annulla, poi sincronizza una sola volta', async ({ page, context }) => {
  await onboard(page);
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  await page.reload();
  await expect(page.getByRole('button', { name: /Studia ora/ })).toBeVisible();

  await context.setOffline(true);
  await page.reload();
  await expect(page.getByRole('status').filter({ hasText: 'Modalità offline' })).toBeVisible();
  await page.getByRole('button', { name: /Studia ora/ }).click();
  await expect(answered(page)).toHaveText('0 / 5');

  await rate(page, 'Bene');
  await rate(page, 'Facile');
  await expect(answered(page)).toHaveText(/^2 /);
  await page.getByRole('button', { name: 'Annulla ultima risposta' }).click();
  await expect(answered(page)).toHaveText(/^1 /);

  await page.reload();
  await expect(answered(page), 'la sessione offline sopravvive al ricaricamento').toHaveText(/^1 /);

  await context.setOffline(false);
  await expect.poll(async () => (await apiGet(page, '/api/stats')).summary.total_reviews, { timeout: 15_000 }).toBe(1);
});
