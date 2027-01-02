import { get, set, del } from 'idb-keyval';
import type { Bootstrap, CardProgress, QueueItem, SessionResultSummary, SyncOperation } from '../types';

const BOOT_KEY = 'fudatomo:bootstrap-cache';
const OUTBOX_KEY = 'fudatomo:outbox';
const LOCAL_SESSION_KEY = 'fudatomo:local-session';

export interface LocalSessionState {
  id: string;
  kind: string;
  deck_ids: string[];
  deck_slugs: string[];
  status: string;
  queue: QueueItem[];
  answered: number;
  results: SessionResultSummary[];
  new_used: Record<string, number>;
  notes: string[];
  started_at: number;
  time_limit_ms: number | null;
  plan: Record<string, unknown>;
  version: number;
  updated_at: number;
  /** Fotografia precedente all'ultima risposta offline (un solo livello di «Annulla»). */
  undo?: LocalUndo;
}

export interface LocalUndo {
  op_id: string;
  card_id: string;
  direction: string;
  progress: CardProgress | null;
  queue: QueueItem[];
  new_used: Record<string, number>;
  answered: number;
  results: number;
}

async function safeGet<T>(key: string): Promise<T | undefined> {
  try {
    return await get<T>(key);
  } catch {
    return undefined;
  }
}

async function safeSet(key: string, value: unknown) {
  try {
    await set(key, value);
  } catch {
    /* IndexedDB non disponibile (es. navigazione privata) */
  }
}

export const cacheBootstrap = (boot: Bootstrap) => safeSet(BOOT_KEY, { saved_at: Date.now(), boot });
export const readCachedBootstrap = async (): Promise<Bootstrap | null> => {
  const cached = await safeGet<{ saved_at: number; boot: Bootstrap }>(BOOT_KEY);
  return cached?.boot ?? null;
};
export const clearCache = () => del(BOOT_KEY).catch(() => undefined);

export const getOutbox = async (): Promise<SyncOperation[]> => (await safeGet<SyncOperation[]>(OUTBOX_KEY)) ?? [];
export const setOutbox = (ops: SyncOperation[]) => safeSet(OUTBOX_KEY, ops);
export async function addToOutbox(op: SyncOperation): Promise<SyncOperation[]> {
  const ops = await getOutbox();
  if (!ops.some((o) => o.id === op.id)) ops.push(op);
  await setOutbox(ops);
  return ops;
}

export const getLocalSession = async (): Promise<LocalSessionState | null> => (await safeGet<LocalSessionState>(LOCAL_SESSION_KEY)) ?? null;
export const saveLocalSession = (s: LocalSessionState | null) => (s ? safeSet(LOCAL_SESSION_KEY, s) : del(LOCAL_SESSION_KEY).catch(() => undefined));

// Preferenze locali non critiche
export function localFlag(key: string): boolean {
  try {
    return localStorage.getItem(`fudatomo:${key}`) === '1';
  } catch {
    return false;
  }
}
export function setLocalFlag(key: string, value: boolean) {
  try {
    if (value) localStorage.setItem(`fudatomo:${key}`, '1');
    else localStorage.removeItem(`fudatomo:${key}`);
  } catch {
    /* ignore */
  }
}
