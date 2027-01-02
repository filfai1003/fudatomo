import { expect, onboard, rate, answered, test } from './helpers';

test.beforeEach(async ({ page }) => {
  await onboard(page);
});

test('mazzi: filtri con le frecce, ricerca, avviso richiudibile, sblocco annullabile', async ({ page }) => {
  await page.goto('/mazzi');
  const banners = page.locator('.deck-banner');
  await expect(banners).toHaveCount(4);
  await page.getByRole('tab', { name: 'Tutti' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(banners).toHaveCount(1);
  await page.keyboard.press('ArrowRight');
  await expect(banners).toHaveCount(3);
  await page.keyboard.press('Home');

  await page.getByRole('button', { name: 'Cerca nei mazzi' }).click();
  await page.getByRole('textbox', { name: 'Cerca nei mazzi' }).fill('kata');
  await expect(banners).toHaveCount(1);
  await page.getByRole('button', { name: 'Chiudi ricerca' }).click();
  await expect(banners).toHaveCount(4);

  await page.getByRole('button', { name: 'Salta i prerequisiti' }).click();
  await expect(page.locator('.deck-banner.locked')).toHaveCount(0);
  await page.getByRole('button', { name: 'Annulla' }).click();
  await expect(page.locator('.deck-banner.locked')).toHaveCount(3);
  await page.getByRole('button', { name: 'Nascondi avviso' }).click();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Nascondi avviso' })).toHaveCount(0);
});

test('dettaglio mazzo: studia in alto, ricerca carte, altre carte, combinazioni', async ({ page }) => {
  await page.goto('/mazzi/hiragana');
  await expect(page.getByRole('button', { name: 'Studia Hiragana' })).toBeInViewport();
  await expect(page.getByText('Bordo tratteggiato')).toBeVisible();
  const rows = page.locator('.card-list .list-item');
  await expect(rows).toHaveCount(60);
  await page.getByRole('button', { name: /^Mostra altre/ }).click();
  await expect.poll(() => rows.count()).toBeGreaterThan(60);
  await page.getByLabel('Cerca carte').fill('zzzz');
  await expect(page.getByText('Nessuna carta trovata')).toBeVisible();
});

test('progressi e statistiche: senza dati «—», poi i numeri dello studio; schede da tastiera', async ({ page }) => {
  await page.goto('/statistiche');
  await expect(page.locator('.stat-row .num').first()).toHaveText('—');
  await page.goto('/piano-adattivo');
  await expect(page.getByText('Stima iniziale')).toBeVisible();

  await page.goto('/studio');
  await rate(page, 'Bene');
  await expect(answered(page)).toHaveText(/^1 /);

  await page.goto('/statistiche');
  await expect(page.locator('.stat-row .num').first()).toHaveText(/%/);
  await page.getByRole('button', { name: /Altri dati/ }).click();
  await expect(page.getByText('Stabilità mediana').last()).toBeVisible();
  await page.getByRole('tab', { name: 'Panoramica' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText('Distribuzione delle valutazioni')).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('tab', { name: 'Evoluzione' })).toHaveAttribute('aria-selected', 'true');

  await page.goto('/progressi');
  await page.getByRole('tab', { name: 'Panoramica' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText(/^Bloccato ·/)).toHaveCount(3);
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText('Tempo totale di studio')).toBeVisible();
});

test('piano: giorni con le frecce, giornata speciale, eliminazione annullabile, date coerenti', async ({ page }) => {
  await page.goto('/piano');
  const days = page.getByRole('tab');
  await expect(days).toHaveCount(7);
  await days.first().focus();
  await page.keyboard.press('ArrowRight');
  await expect(days.nth(1)).toHaveAttribute('aria-selected', 'true');

  await page.getByRole('button', { name: /^Giornate speciali/ }).click();
  const from = page.getByLabel('Dal', { exact: true });
  const to = page.getByLabel('Al', { exact: true });
  const future = new Date(Date.now() + 3 * 86_400_000).toISOString().slice(0, 10);
  await from.fill(future);
  await expect(to).toHaveValue(future);
  await page.getByLabel('Tipo di giornata').selectOption('pause');
  await page.getByRole('button', { name: 'Aggiungi al piano' }).click();
  const remove = page.getByRole('button', { name: 'Elimina giornata speciale' });
  await expect(remove).toHaveCount(1);
  await remove.click();
  await expect(remove).toHaveCount(0);
  await page.getByRole('button', { name: 'Annulla' }).last().click();
  await expect(page.getByRole('button', { name: /1 giornate programmate/ })).toBeVisible();

  await page.getByRole('button', { name: /^Motore adattivo/ }).click();
  await page.getByRole('button', { name: /^Elenco dei prossimi/ }).click();
  await expect(page.getByText(/· Oggi/)).toBeVisible();
});

test('saturazione e altro: pannelli e collegamenti', async ({ page }) => {
  await page.goto('/piano-adattivo');
  for (const name of [/^Le fasce/, /^Come si adatta/, /^Spiegazioni/, /^Suggerimenti/]) {
    const panel = page.getByRole('button', { name });
    await panel.click();
    await expect(panel).toHaveAttribute('aria-expanded', 'true');
  }
  await expect(page.getByText('Learning Capacity')).toHaveCount(0);
  await page.goto('/altro');
  for (const [name, url] of [['Statistiche', /statistiche/], ['Piano di studio', /piano$/], ['Backup e ripristino', /backup/]] as const) {
    await page.goto('/altro');
    await page.getByRole('main').getByRole('link', { name: new RegExp(`^${name}`) }).click();
    await expect(page).toHaveURL(url);
  }
});
