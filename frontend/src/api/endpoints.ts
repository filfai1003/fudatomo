import type {
  AnswerRequest,
  AnswerResponse,
  AuthResponse,
  Bootstrap,
  CreateSessionRequest,
  KanaDiagnosis,
  MeResponse,
  OnboardingRequest,
  PlacementItem,
  PlanResponse,
  SessionView,
  StatsResponse,
  SyncOperation,
  SyncPushResponse,
  UserSettings,
  WipeDataResponse,
  WritingResult,
} from '../types';
import { apiFetch, deviceId } from './client';

// ---------------------------------------------------------------------------
// Autenticazione
// ---------------------------------------------------------------------------

export const undoSession = (id: string) =>
  apiFetch<SessionView>(`/api/sessions/${encodeURIComponent(id)}/undo`, { method: 'POST', body: {} });

export const authGuest = (display_name?: string) =>
  apiFetch<AuthResponse>('/api/auth/guest', {
    method: 'POST',
    body: { display_name: display_name ?? '', device_id: deviceId() },
    token: null,
  });

export const authRegister = (email: string, password: string, display_name?: string) =>
  apiFetch<AuthResponse>('/api/auth/register', {
    method: 'POST',
    body: { email, password, display_name: display_name ?? '', device_id: deviceId() },
    // Il token dell'ospite viaggia con la richiesta: l'account eredita i suoi progressi.
  });

export const authLogin = (email: string, password: string) =>
  apiFetch<AuthResponse>('/api/auth/login', {
    method: 'POST',
    body: { email, password, device_id: deviceId() },
    token: null,
  });

export const authLogout = () => apiFetch<{ ok: boolean }>('/api/auth/logout', { method: 'POST', body: {} });

export const authMe = () => apiFetch<MeResponse>('/api/auth/me');

// ---------------------------------------------------------------------------
// Applicazione
// ---------------------------------------------------------------------------

export const getBootstrap = () => apiFetch<Bootstrap>('/api/bootstrap');

export const putSettings = (settings: UserSettings, baseVersion?: number) =>
  apiFetch<{ settings: UserSettings; version: number; conflict: boolean }>('/api/settings', {
    method: 'PUT',
    body: { ...settings, base_version: baseVersion },
  });

// Payload di onboarding: alias del DTO Rust.
export type OnboardingPayload = OnboardingRequest;

export const submitOnboarding = (payload: OnboardingPayload) =>
  apiFetch<{ ok: boolean; level: string; marked_prior_knowledge: number; skip_prerequisites: boolean; settings: UserSettings }>(
    '/api/onboarding',
    { method: 'POST', body: payload },
  );

export const getPlacementSample = (level?: string) =>
  apiFetch<{ items: PlacementItem[]; total: number }>(`/api/placement/sample${level ? `?level=${encodeURIComponent(level)}` : ''}`);

export const submitPlacement = (answers: { card_id: string; direction: string; correct: boolean }[]) =>
  apiFetch<{ total: number; correct: number; marked_as_known: number; by_deck: { slug: string; correct: number; total: number }[]; note: string }>(
    '/api/placement/submit',
    { method: 'POST', body: { answers } },
  );

// Payload di creazione sessione: alias del DTO Rust.
export type CreateSessionPayload = CreateSessionRequest;

export const createSession = (payload: CreateSessionPayload) =>
  apiFetch<SessionView>('/api/sessions', { method: 'POST', body: { ...payload, device_id: deviceId() } });

export const getActiveSession = () => apiFetch<{ session: SessionView | null }>('/api/sessions/active');

// Payload di risposta: alias del DTO Rust.
export type AnswerPayload = AnswerRequest;

export const answerSession = (sessionId: string, payload: AnswerPayload) =>
  apiFetch<AnswerResponse>(`/api/sessions/${encodeURIComponent(sessionId)}/answer`, {
    method: 'POST',
    body: { ...payload, device_id: deviceId() },
  });

export const pauseSession = (id: string) => apiFetch<SessionView>(`/api/sessions/${encodeURIComponent(id)}/pause`, { method: 'POST', body: {} });
export const resumeSession = (id: string) => apiFetch<SessionView>(`/api/sessions/${encodeURIComponent(id)}/resume`, { method: 'POST', body: {} });
export const finishSession = (id: string) => apiFetch<SessionView>(`/api/sessions/${encodeURIComponent(id)}/finish`, { method: 'POST', body: {} });
export const abandonSession = (id: string) => apiFetch<SessionView>(`/api/sessions/${encodeURIComponent(id)}/abandon`, { method: 'POST', body: {} });

export const getPlan = (days = 7) => apiFetch<PlanResponse>(`/api/plan?days=${days}`);
export const getStats = () => apiFetch<StatsResponse>('/api/stats');

export const getBreaks = () => apiFetch<{ breaks: Bootstrap['breaks'] }>('/api/breaks');
export const createBreak = (body: { starts_on: string; ends_on?: string; kind: string; note?: string }) =>
  apiFetch<Bootstrap['breaks'][number]>('/api/breaks', { method: 'POST', body });
export const deleteBreak = (id: string) => apiFetch<{ ok: boolean }>(`/api/breaks/${encodeURIComponent(id)}`, { method: 'DELETE' });

export const diagnoseKana = (result: string, given_romaji: string, script?: string) =>
  apiFetch<KanaDiagnosis>('/api/engines/kana/diagnose', { method: 'POST', body: { result, given_romaji, script } });

export const checkWriting = (expected_forms: string[], input: string, script?: string) =>
  apiFetch<WritingResult>('/api/engines/writing/check', { method: 'POST', body: { expected_forms, input, script } });

export const pushSync = (operations: SyncOperation[]) =>
  apiFetch<SyncPushResponse>('/api/sync/push', { method: 'POST', body: { device_id: deviceId(), operations } });

export const pullSync = (since = 0) =>
  apiFetch<{ changes: { id: string; entity_type: string; entity_id: string; version: number; operation: string; changed_at: number }[]; server_time: number; next_since: number; has_more: boolean }>(
    `/api/sync/pull?since=${since}`,
  );

export const getConflicts = () => apiFetch<{ conflicts: Record<string, unknown>[] }>('/api/sync/conflicts');
export const resolveConflict = (id: string, resolution: string) =>
  apiFetch<{ ok: boolean }>(`/api/sync/conflicts/${encodeURIComponent(id)}/resolve`, { method: 'POST', body: { resolution } });

export const getBackup = () => apiFetch<Record<string, unknown>>('/api/backup');
export const restoreBackup = (backup: unknown) => apiFetch<{ restored: boolean; reviews_imported: number }>('/api/restore', { method: 'POST', body: backup });

/** Elimina tutti i dati personali. `confirm` deve essere "ELIMINA". */
export const wipeAllData = (confirm: string) =>
  apiFetch<WipeDataResponse>('/api/account/wipe', { method: 'POST', body: { confirm } });
