// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError, NetworkError, apiFetch, deviceId, getToken, setToken } from './client';
import * as endpoints from './endpoints';

const reply = (status: number, body: unknown) => new Response(typeof body === 'string' ? body : JSON.stringify(body), { status });

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe('client API', () => {
  it('invia il token e restituisce il JSON', async () => {
    const fetch = vi.fn().mockResolvedValue(reply(200, { a: 1 }));
    vi.stubGlobal('fetch', fetch);
    setToken('abc');
    expect(await apiFetch('/x')).toEqual({ a: 1 });
    expect(fetch.mock.calls[0][1].headers.Authorization).toBe('Bearer abc');
    setToken(null);
    expect(getToken()).toBeNull();
  });

  it('traduce errori del server, risposte non JSON, 204 e rete assente', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(reply(409, { error: { message: 'Conflitto', code: 'conflict' } })));
    await expect(apiFetch('/x')).rejects.toMatchObject({ status: 409, message: 'Conflitto', code: 'conflict' });
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(reply(502, '<html>')));
    await expect(apiFetch('/x')).rejects.toBeInstanceOf(ApiError);
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(null, { status: 204 })));
    expect(await apiFetch('/x')).toBeUndefined();
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')));
    await expect(apiFetch('/x')).rejects.toBeInstanceOf(NetworkError);
  });

  it('l’identificativo del dispositivo è stabile', () => {
    expect(deviceId()).toBe(deviceId());
  });

  it('ogni endpoint chiama un percorso /api', async () => {
    const fetch = vi.fn().mockImplementation(async () => reply(200, {}));
    vi.stubGlobal('fetch', fetch);
    for (const [name, fn] of Object.entries(endpoints)) {
      if (typeof fn !== 'function') continue;
      fetch.mockClear();
      await (fn as (...a: unknown[]) => Promise<unknown>)('id', 'x', 'y');
      if (fetch.mock.calls.length) expect(fetch.mock.calls[0][0], name).toMatch(/^\/api\//);
    }
  });
});
