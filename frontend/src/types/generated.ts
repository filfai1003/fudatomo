// File generato da scripts/generate-types.mjs — non modificare a mano.
// Fonte: backend DTO Rust (cargo run --bin export_dto)

export interface ActiveSessionResponse {
  session?: SessionView | null;
}

export interface AdaptiveMetric {
  accuracy: number;
  avg_response_ms: number;
  capacity: number;
  computed_at: number;
  consistency: number;
  date: string;
  id: string;
  metrics: string;
  retention: number;
  user_id: string;
  workload: number;
}

export interface AdaptiveMetricDto {
  accuracy: number;
  avg_response_ms: number;
  capacity: number;
  consistency: number;
  date: string;
  retention: number;
  workload: number;
}

export interface AnswerRequest {
  card_id: string;
  device_id?: string | null;
  direction?: string | null;
  elapsed_ms?: number;
  op_id?: string | null;
  rating: number;
  reviewed_at?: number | null;
  writing_input?: string | null;
}

export interface AnswerResponse {
  finished: boolean;
  next?: QueueItem | null;
  outcome: ReviewOutcome;
  progress?: CardProgress | null;
  session: AnswerSession;
}

export type AnswerSession = SessionView | AnswerSessionSummary;

export interface AnswerSessionSummary {
  answered: number;
  id: string;
  notes: string[];
  plan: unknown;
  remaining: number;
  results: SessionResultSummary[];
  started_at: number;
  status: string;
  time_limit_ms?: number | null;
}

export interface AuthResponse {
  token: string;
  user: PublicUser;
}

export interface BackupResponse {
  adaptive_metrics: AdaptiveMetric[];
  daily_plans: DailyPlan[];
  exported_at: number;
  format: string;
  format_version: number;
  progress: CardProgress[];
  review_history: ReviewHistory[];
  scheduled_breaks: ScheduledBreak[];
  settings: UserSettings;
  study_sessions: StudySession[];
  user?: BackupUser | null;
  writing_attempts: WritingAttempt[];
}

export interface BackupUser {
  display_name: string;
  email?: string | null;
  id: string;
  mother_tongue: string;
  onboarding_level: string;
}

export interface BootstrapResponse {
  active_session?: SessionView | null;
  breaks: ScheduledBreak[];
  cards: Card[];
  decks: DeckSummary[];
  kana_combinations: KanaCombinationRow[];
  kana_components: KanaComponentRow[];
  plan: PlanInfo;
  progress: CardProgress[];
  server_time: number;
  settings: UserSettings;
  stats: BootstrapStats;
  user: PublicUser;
}

export interface BootstrapStats {
  accuracy: number;
  active_days_14: number;
  active_days_7: number;
  avg_response_ms: number;
  avg_stability: number;
  due_today: number;
  known_existing: number;
  matured_ratio: number;
  new_learned: number;
  overdue: number;
  retention: number;
  reviews_today: number;
  total_reviews: number;
}

export interface BreakRequest {
  ends_on?: string | null;
  kind: string;
  note?: string;
  starts_on: string;
}

export interface BreakResponse {
  created_at: number;
  ends_on: string;
  id: string;
  kind: string;
  note: string;
  starts_on: string;
}

export interface BreaksResponse {
  breaks: ScheduledBreak[];
}

export interface BudgetDeck {
  base: number;
  budget: number;
  multiplier: number;
  reason: string;
  slug: string;
}

export interface BudgetPlan {
  day_mode: DayMode;
  decisions: EngineDecision[];
  decks: BudgetDeck[];
  multiplier: number;
  reviews_first: boolean;
}

export type CapacityBand = 'overload' | 'moderate' | 'optimal' | 'high_headroom';

export interface CapacityResult {
  accuracy_score: number;
  band: CapacityBand;
  capacity: number;
  consistency_score: number;
  explanations: EngineDecision[];
  overdue_recovery_cap: number;
  pressure: number;
  retention_score: number;
  review_capacity: number;
  speed_score: number;
  workload_score: number;
}

export interface Card {
  back: string;
  created_at: number;
  deck_id: string;
  difficulty: number;
  extra: string;
  front: string;
  id: string;
  kind: string;
  reading: string;
  sort_order: number;
  tags: string;
  version: number;
}

export interface CardProgress {
  avg_response_ms: number;
  card_id: string;
  difficulty: number;
  direction: string;
  due_at?: number | null;
  elapsed_days: number;
  id: string;
  known_before: number;
  lapses: number;
  last_review_at?: number | null;
  origin: string;
  reps: number;
  review_count: number;
  scheduled_days: number;
  stability: number;
  state: string;
  updated_at: number;
  user_id: string;
  version: number;
}

export interface ChangeLogEntry {
  changed_at: number;
  entity_id: string;
  entity_type: string;
  id: string;
  operation: string;
  version: number;
}

export interface ConflictsResponse {
  conflicts: SyncConflictDto[];
}

export interface CreateSessionRequest {
  deck_slugs?: string[];
  device_id?: string | null;
  free_mode?: boolean;
  include_early?: boolean;
  kind?: string | null;
  mode?: string | null;
  new_extra?: number;
  resume?: boolean | null;
  time_limit_minutes?: number | null;
}

export interface DailyPlan {
  capacity: number;
  created_at: number;
  date: string;
  decisions: string;
  id: string;
  new_budget: string;
  reviews_due: number;
  updated_at: number;
  user_id: string;
}

export interface DailyStat {
  accuracy: number;
  correct: number;
  date: string;
  new_learned: number;
  reviews: number;
  time_ms: number;
}

export type DayMode = 'standard' | 'light' | 'pause' | 'intensive';

export interface Deck {
  description: string;
  id: string;
  kind: string;
  name: string;
  slug: string;
  sort_order: number;
  unlock_rule: string;
}

export interface DeckCounts {
  base_cards: number;
  combinations_total: number;
  combinations_unlocked: number;
  due: number;
  known_existing: number;
  learned_new: number;
  matured: number;
  new_learned_total: number;
  placement: number;
  total_cards: number;
}

export interface DeckSeed {
  description: string;
  id: string;
  kind: string;
  name: string;
  slug: string;
  sort_order: number;
  unlock_rule: unknown;
}

export interface DeckStat {
  known_existing: number;
  learned_new: number;
  learning: number;
  mature: number;
  new: number;
  placement: number;
  relearning: number;
  review: number;
  slug: string;
  total: number;
}

export interface DeckSummary {
  counts: DeckCounts;
  description: string;
  id: string;
  kind: string;
  name: string;
  slug: string;
  sort_order: number;
  unlock_reason: string;
  unlock_rule: unknown;
  unlocked: boolean;
}

export interface DifficultyBucket {
  count: number;
  label: string;
}

export interface EngineDecision {
  detail: string;
  impact: string;
  kind: string;
  title: string;
}

export interface GuestRequest {
  device_id?: string | null;
  display_name?: string;
}

export interface HealthResponse {
  database: boolean;
  dialect: string;
  service: string;
  status: string;
  version: string;
}

export interface KanaCombination {
  base_component_id: string;
  card_id?: string | null;
  id: string;
  kind: string;
  result: string;
  romaji: string;
  script: string;
  small_component_id: string;
  sort_order: number;
}

export interface KanaCombinationRow {
  base_component_id: string;
  card_id?: string | null;
  id: string;
  result: string;
  romaji: string;
  script: string;
  small_component_id: string;
  sort_order: number;
}

export interface KanaComponent {
  base_char: string;
  card_id?: string | null;
  char: string;
  id: string;
  kind: string;
  romaji: string;
  row: string;
  script: string;
  sort_order: number;
  unlocked_by_default: number;
}

export interface KanaComponentRow {
  card_id?: string | null;
  char: string;
  id: string;
  kind: string;
  romaji: string;
  script: string;
  unlocked_by_default: number;
}

export interface KanaDiagnoseRequest {
  given_romaji: string;
  result: string;
  script?: string | null;
}

export interface KanaDiagnosis {
  correct: boolean;
  error_kind: KanaErrorKind;
  expected_romaji: string;
  explanation_it: string;
  given_romaji: string;
  responsible_component: string;
  review_targets: string[];
}

export type KanaErrorKind = 'correct' | 'base_kana' | 'small_kana' | 'combination' | 'pronunciation' | 'recognition' | 'wrong_kana' | 'invalid_romaji';

export interface KnownWordDecision {
  consolidate: boolean;
  consume_new_budget: boolean;
  count_as_learned: boolean;
  explanation_it: string;
  known_before: boolean;
  schedule_verification: boolean;
}

export interface LoginRequest {
  device_id?: string | null;
  email: string;
  password: string;
}

export interface MeResponse {
  settings: UserSettings;
  user: PublicUser;
}

export interface NewCardOverrides {
  grammatica?: number;
  hiragana?: number;
  katakana?: number;
  vocabolario?: number;
}

export interface OkResponse {
  ok: boolean;
}

export type OnboardingLevel = 'absolute_beginner' | 'knows_hiragana' | 'knows_katakana' | 'knows_both' | 'knows_some_vocab' | 'advanced';

export interface OnboardingRequest {
  adaptive_enabled?: boolean | null;
  daily_minutes?: number | null;
  display_name?: string | null;
  level?: string | null;
  mother_tongue?: string | null;
  new_cards_per_day?: NewCardOverrides | null;
  skip_prerequisites?: boolean | null;
  vocab_direction_mode?: string | null;
  vocab_jp_it_share?: number | null;
  writing_enabled?: boolean | null;
}

export interface OnboardingResponse {
  level: string;
  marked_prior_knowledge: number;
  ok: boolean;
  settings: UserSettings;
  skip_prerequisites: boolean;
}

export interface PlacementAnswer {
  card_id: string;
  correct: boolean;
  direction?: string | null;
}

export interface PlacementDeckResult {
  correct: number;
  slug: string;
  total: number;
}

export interface PlacementItem {
  back: string;
  card_id: string;
  deck_slug: string;
  direction: string;
  extra: unknown;
  front: string;
  kind: string;
  reading: string;
}

export interface PlacementSampleQuery {
  level?: string | null;
}

export interface PlacementSampleResponse {
  items: PlacementItem[];
  total: number;
}

export interface PlacementSubmitRequest {
  answers: PlacementAnswer[];
}

export interface PlacementSubmitResponse {
  by_deck: PlacementDeckResult[];
  correct: number;
  marked_as_known: number;
  note: string;
  total: number;
}

export interface PlanDay {
  breaking: boolean;
  date: string;
  day_mode: string;
  load_minutes: number;
  new_budget: Record<string, number>;
  reviews_estimated: number;
  suggested_light_day: boolean;
  weekday: string;
}

export interface PlanInfo {
  band: string;
  band_label: string;
  budget: BudgetPlan;
  capacity: CapacityResult;
  date: string;
  day_mode: string;
  decisions: EngineDecision[];
  explanations: EngineDecision[];
  new_used_today: Record<string, number>;
}

export interface PlanQuery {
  days?: number;
}

export interface PlanResponse {
  band_label: string;
  budget: BudgetPlan;
  capacity: CapacityResult;
  date: string;
  day_mode: string;
  days: PlanDay[];
  decisions: EngineDecision[];
  explanations: EngineDecision[];
  overdue: number;
  reviews_due: number;
}

export interface ProgressOverviewResponse {
  capacity: CapacityResult;
  daily: DailyStat[];
  decks: Record<string, DeckStat>;
  stages: StagesDto;
  streak: StreakDto;
  summary: StatsSummaryDto;
}

export interface PublicUser {
  created_at: number;
  display_name: string;
  email?: string | null;
  id: string;
  is_guest: number;
  mother_tongue: string;
  onboarding_level: string;
}

export interface PullQuery {
  limit?: number;
  since?: number;
}

export interface PushRequest {
  device_id?: string;
  operations: SyncOperation[];
}

export interface PutSettingsRequest {
  adaptive_enabled?: boolean;
  base_version?: number | null;
  daily_minutes?: number;
  large_text?: boolean;
  mother_tongue?: string;
  new_cards_per_day?: NewCardOverrides;
  notifications_enabled?: boolean;
  offline_mode?: boolean;
  reduce_motion?: boolean;
  session_mode?: string;
  show_furigana?: boolean;
  skip_prerequisites?: boolean;
  sync_enabled?: boolean;
  theme?: string;
  vocab_direction_mode?: string;
  vocab_jp_it_share?: number;
  writing_decks?: string[];
  writing_enabled?: boolean;
}

export interface QueueItem {
  card_id: string;
  deck_slug: string;
  direction: string;
  free_mode: boolean;
  is_extra?: boolean;
  is_new: boolean;
  kind: string;
  requeues?: number;
  was_early: boolean;
}

export interface RatingsDto {
  again: number;
  easy: number;
  good: number;
  hard: number;
}

export interface RegisterRequest {
  device_id?: string | null;
  display_name?: string;
  email: string;
  password: string;
}

export interface ResolveRequest {
  resolution: string;
}

export interface ResolveResponse {
  ok: boolean;
  resolution: string;
}

export interface RestoreResponse {
  progress_seen: number;
  restored: boolean;
  reviews_imported: number;
}

export interface ReviewHistory {
  card_id: string;
  created_at: number;
  device_id?: string | null;
  difficulty_after: number;
  direction: string;
  elapsed_ms: number;
  free_mode: number;
  id: string;
  rating: number;
  reviewed_at: number;
  scheduled_days: number;
  session_id?: string | null;
  stability_after: number;
  state_after: string;
  state_before: string;
  user_id: string;
  was_early: number;
}

export interface ReviewInput {
  base_version?: number | null;
  card_id: string;
  device_id?: string | null;
  direction?: string | null;
  elapsed_ms?: number;
  free_mode?: boolean;
  op_id?: string | null;
  rating: number;
  reviewed_at?: number | null;
  session_id?: string | null;
  was_early?: boolean;
  writing_input?: string | null;
}

export interface ReviewOutcome {
  budget_refund: boolean;
  card_id: string;
  conflict: boolean;
  difficulty: number;
  direction: string;
  due_at?: number | null;
  duplicate: boolean;
  explanation_it: string;
  history_id: string;
  interval_days: number;
  known_word: KnownWordDecision;
  progress_version: number;
  rating: number;
  rating_applied: number;
  stability: number;
  stage_after: string;
  state_after: string;
  state_before: string;
  writing?: WritingResult | null;
}

export type Role = 'guest' | 'student';

export interface ScheduledBreak {
  created_at: number;
  ends_on: string;
  id: string;
  kind: string;
  note: string;
  starts_on: string;
  user_id: string;
}

export interface SessionResultSummary {
  card_id: string;
  correct: boolean;
  direction: string;
  elapsed_ms: number;
  interval_days: number;
  is_extra: boolean;
  known_before: boolean;
  rating: number;
  rating_applied: number;
  was_early: boolean;
}

export interface SessionState {
  answered?: number;
  day_mode?: string;
  new_used?: Record<string, number>;
  notes?: string[];
  queue?: QueueItem[];
  results?: SessionResultSummary[];
  started_at?: number;
  time_limit_ms?: number | null;
  undo?: UndoSnapshot | null;
}

export interface SessionView {
  answered: number;
  current?: QueueItem | null;
  deck_ids: unknown;
  ended_at?: number | null;
  id: string;
  kind: string;
  plan: unknown;
  remaining: number;
  resumed?: boolean | null;
  started_at: number;
  state: SessionState;
  status: string;
  updated_at: number;
  version: number;
}

export interface SettingsResponse {
  conflict: boolean;
  settings: UserSettings;
  version: number;
}

export interface StagesDto {
  consolidating: number;
  learning: number;
  mature: number;
  new: number;
  relearning: number;
}

export interface StatsResponse {
  adaptive_metrics: AdaptiveMetricDto[];
  capacity: CapacityResult;
  daily: DailyStat[];
  decks: Record<string, DeckStat>;
  difficulty_distribution: DifficultyBucket[];
  ratings: RatingsDto;
  stages: StagesDto;
  streak: StreakDto;
  summary: StatsSummaryDto;
}

export interface StatsSummaryDto {
  accuracy: number;
  avg_response_ms: number;
  avg_stability: number;
  due_today: number;
  known_existing: number;
  matured_ratio: number;
  median_stability: number;
  new_learned: number;
  overdue: number;
  retention: number;
  reviews_today: number;
  time_today_ms: number;
  total_reviews: number;
  total_study_time_ms: number;
  vocabulary_matured: number;
}

export interface StreakDto {
  active_days_14: number;
  active_days_7: number;
  consistency_score: number;
  current: number;
  longest: number;
  note: string;
  weekly_frequency: number;
}

export interface StudySession {
  deck_ids: string;
  device_id?: string | null;
  ended_at?: number | null;
  id: string;
  kind: string;
  plan: string;
  started_at: number;
  state: string;
  status: string;
  updated_at: number;
  user_id: string;
  version: number;
}

export interface SyncConflictDto {
  created_at: number;
  details: unknown;
  entity_id: string;
  entity_type: string;
  id: string;
  local_version: number;
  remote_version: number;
  resolution: string;
  resolved_at?: number | null;
}

export interface SyncOperation {
  base_version?: number | null;
  client_timestamp?: number;
  device_id?: string;
  entity_id: string;
  entity_type: string;
  id: string;
  op_type: string;
  payload?: unknown;
}

export interface SyncOpResult {
  applied: boolean;
  conflict: boolean;
  duplicate: boolean;
  entity_id: string;
  entity_type: string;
  op_id: string;
  result: unknown;
}

export interface SyncPullResponse {
  changes: ChangeLogEntry[];
  has_more: boolean;
  next_since: number;
  server_time: number;
}

export interface SyncPushResponse {
  applied: number;
  conflicts: number;
  duplicates: number;
  results: SyncOpResult[];
  server_time: number;
}

export interface UndoSnapshot {
  card_id: string;
  direction: string;
  history_id: string;
  new_used: Record<string, number>;
  progress?: CardProgress | null;
  queue: QueueItem[];
  version_after: number;
}

export interface User {
  created_at: number;
  display_name: string;
  email?: string | null;
  id: string;
  is_guest: number;
  mother_tongue: string;
  onboarding_level: string;
  updated_at: number;
  version: number;
}

export interface UserSettings {
  adaptive_enabled?: boolean;
  daily_minutes?: number;
  large_text?: boolean;
  mother_tongue?: string;
  new_cards_per_day?: NewCardOverrides;
  notifications_enabled?: boolean;
  offline_mode?: boolean;
  reduce_motion?: boolean;
  session_mode?: string;
  show_furigana?: boolean;
  skip_prerequisites?: boolean;
  sync_enabled?: boolean;
  theme?: string;
  vocab_direction_mode?: string;
  vocab_jp_it_share?: number;
  writing_decks?: string[];
  writing_enabled?: boolean;
}

export interface WipeDataRequest {
  confirm: string;
}

export interface WipeDataResponse {
  account_deleted: boolean;
  ok: boolean;
  wiped: boolean;
}

export interface WritingAttempt {
  card_id: string;
  created_at: number;
  diff: string;
  direction: string;
  error_types: string;
  expected: string;
  id: string;
  input: string;
  is_correct: number;
  user_id: string;
}

export interface WritingCheckRequest {
  expected_forms: string[];
  input: string;
  script?: string | null;
}

export interface WritingDiff {
  extra: string[];
  missing: string[];
  wrong: WrongElement[];
}

export type WritingErrorType = 'empty' | 'invalid_romaji' | 'sokuon' | 'small_kana' | 'dakuten' | 'long_vowel' | 'script_mismatch' | 'wrong_kana' | 'missing_kana' | 'extra_kana' | 'wrong_kanji';

export interface WritingResult {
  converted_kana: string;
  correct: boolean;
  diff: WritingDiff;
  error_labels: string[];
  error_types: WritingErrorType[];
  expected: string;
  explanation_it: string;
  matched_variant: boolean;
  normalized_input: string;
  orthographic_only: boolean;
  semantic_preserved: boolean;
}

export interface WrongElement {
  expected: string;
  got: string;
}
