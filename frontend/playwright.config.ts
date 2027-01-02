import { defineConfig, devices } from '@playwright/test';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const PORT = 8799;
const db = join(tmpdir(), `fudatomo-e2e-${Date.now()}.db`);

/** Test end-to-end sull'app compilata, servita dal backend vero con un database usa e getta. */
export default defineConfig({
  testDir: './e2e',
  timeout: 45_000,
  fullyParallel: true,
  workers: 4,
  reporter: 'list',
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    trace: 'retain-on-failure',
    serviceWorkers: 'block',
    locale: 'it-IT',
  },
  projects: [
    { name: 'mobile', use: { ...devices['Desktop Chrome'], viewport: { width: 390, height: 844 } } },
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1280, height: 800 } }, testMatch: /navigation|study/ },
  ],
  webServer: {
    command: 'cargo run --release --quiet --bin fudatomo -- serve',
    cwd: '../backend',
    url: `http://127.0.0.1:${PORT}/api/health`,
    timeout: 300_000,
    reuseExistingServer: false,
    // E2E_DATABASE_URL permette di provare la stessa suite su PostgreSQL.
    env: { DATABASE_URL: process.env.E2E_DATABASE_URL ?? `sqlite://${db}?mode=rwc`, STATIC_DIR: '../frontend/dist', HOST: '127.0.0.1', PORT: String(PORT) },
  },
});
