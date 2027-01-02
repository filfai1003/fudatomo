import { expect, onboard, test } from './helpers';

const ROUTES: [string, string, RegExp][] = [
  ['/', 'Fudatomo', /Buon|Ciao|sera/],
  ['/mazzi', 'Mazzi · Fudatomo', /Mazzi/],
  ['/mazzi/hiragana', 'Mazzi · Fudatomo', /Hiragana/],
  ['/mazzi/katakana', 'Mazzi · Fudatomo', /Katakana/],
  ['/mazzi/vocabolario', 'Mazzi · Fudatomo', /Vocabolario/],
  ['/mazzi/grammatica', 'Mazzi · Fudatomo', /Grammatica/],
  ['/progressi', 'Progressi · Fudatomo', /Progressi/],
  ['/statistiche', 'Statistiche · Fudatomo', /Statistiche/],
  ['/piano', 'Piano di studio · Fudatomo', /Piano di studio/],
  ['/piano-adattivo', 'Saturazione · Fudatomo', /Saturazione/],
  ['/altro', 'Altro · Fudatomo', /Altro/],
  ['/impostazioni', 'Impostazioni · Fudatomo', /Impostazioni/],
  ...['account', 'studio', 'carico', 'aspetto', 'sincronizzazione', 'backup', 'dati', 'info'].map(
    (s): [string, string, RegExp] => [`/impostazioni/${s}`, 'Impostazioni · Fudatomo', /.+/],
  ),
  ['/studio', 'Studio · Fudatomo', /Ripasso/],
];

test('ogni pagina: un solo titolo, nessuno scorrimento orizzontale, controlli con nome', async ({ page }) => {
  await onboard(page);
  for (const [path, title, heading] of ROUTES) {
    await test.step(path, async () => {
      await page.goto(path);
      await expect(page).toHaveTitle(title);
      await expect(page.locator('h1')).toHaveCount(1);
      await expect(page.locator('h1')).toHaveText(heading);
      const report = await page.evaluate(() => ({
        overflow: document.documentElement.scrollWidth - window.innerWidth,
        unnamed: [...document.querySelectorAll<HTMLInputElement>('button, a[href], input, select')]
          .filter((e) => e.getClientRects().length > 0)
          .filter((e) => !(e.getAttribute('aria-label') || e.textContent?.trim() || e.labels?.length || e.getAttribute('aria-labelledby')))
          .map((e) => e.outerHTML.slice(0, 80)),
      }));
      expect(report.overflow).toBeLessThanOrEqual(0);
      expect(report.unnamed).toEqual([]);
    });
  }
});

test('la navigazione principale indica sempre dove ci si trova', async ({ page, isMobile, viewport }) => {
  await onboard(page);
  const nav = page.getByRole(viewport!.width < 900 ? 'navigation' : 'complementary', {
    name: viewport!.width < 900 ? 'Navigazione inferiore' : 'Navigazione principale',
  });
  await nav.getByRole('link', { name: /Mazzi/ }).click();
  await expect(nav.locator('.nav-item.active')).toHaveText(/Mazzi/);
  await page.goto('/statistiche');
  await expect(nav.locator('.nav-item.active')).toHaveText(viewport!.width < 900 ? /Altro/ : /Statistiche/);
});

test('indirizzi sbagliati e pagine inesistenti hanno un’uscita', async ({ page }) => {
  await onboard(page);
  await page.goto('/non-esiste');
  await expect(page).toHaveURL(/\/$/);
  await page.goto('/mazzi/nulla');
  await page.getByRole('link', { name: 'Torna ai mazzi' }).click();
  await expect(page).toHaveURL(/mazzi$/);
  await page.goto('/impostazioni/nulla');
  await page.getByRole('button', { name: 'Torna alle impostazioni' }).click();
  await expect(page).toHaveURL(/impostazioni$/);
});

test('Indietro funziona anche aprendo un mazzo da link diretto', async ({ page }) => {
  await onboard(page);
  await page.goto('/mazzi/hiragana');
  await page.getByRole('button', { name: 'Indietro' }).click();
  await expect(page).not.toHaveURL(/hiragana/);
});

test('la Home porta alle impostazioni e a ogni mazzo, anche bloccato', async ({ page }) => {
  await onboard(page);
  await page.getByRole('link', { name: 'Impostazioni' }).first().click();
  await expect(page).toHaveURL(/impostazioni$/);
  await page.goto('/');
  await page.getByRole('link', { name: /^Katakana:/ }).click();
  await expect(page).toHaveURL(/mazzi\/katakana/);
  await expect(page.getByRole('button', { name: 'Salta i prerequisiti' })).toBeVisible();
});
