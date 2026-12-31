-- Fudatomo schema — SQLite (installazione locale / offline)
-- Tutti gli identificatori sono UUID testuali generati lato applicazione.
-- I timestamp sono millisecondi epoch (INTEGER). I booleani sono INTEGER 0/1.

CREATE TABLE IF NOT EXISTS users (
  id TEXT PRIMARY KEY,
  email TEXT UNIQUE,
  display_name TEXT NOT NULL DEFAULT '',
  password_hash TEXT,
  is_guest INTEGER NOT NULL DEFAULT 0,
  onboarding_level TEXT NOT NULL DEFAULT 'absolute_beginner',
  mother_tongue TEXT NOT NULL DEFAULT 'it',
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS auth_sessions (
  token_hash TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  device_id TEXT
);

CREATE TABLE IF NOT EXISTS devices (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name TEXT NOT NULL DEFAULT '',
  created_at INTEGER NOT NULL,
  last_seen_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS user_settings (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  settings TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS session_preferences (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  preferences TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  updated_at INTEGER NOT NULL
);

-- ---------------------------------------------------------------------------
-- Contenuti didattici condivisi (separati dai dati personali)
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS decks (
  id TEXT PRIMARY KEY,
  slug TEXT UNIQUE NOT NULL,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  unlock_rule TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS cards (
  id TEXT PRIMARY KEY,
  deck_id TEXT NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  front TEXT NOT NULL,
  back TEXT NOT NULL,
  reading TEXT NOT NULL DEFAULT '',
  extra TEXT NOT NULL DEFAULT '{}',
  difficulty INTEGER NOT NULL DEFAULT 1,
  tags TEXT NOT NULL DEFAULT '',
  sort_order INTEGER NOT NULL DEFAULT 0,
  version INTEGER NOT NULL DEFAULT 1,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_cards_deck ON cards(deck_id, sort_order);

CREATE TABLE IF NOT EXISTS kana_components (
  id TEXT PRIMARY KEY,
  script TEXT NOT NULL,
  char TEXT NOT NULL,
  romaji TEXT NOT NULL,
  kind TEXT NOT NULL,
  base_char TEXT NOT NULL DEFAULT '',
  row TEXT NOT NULL DEFAULT '',
  card_id TEXT REFERENCES cards(id) ON DELETE SET NULL,
  unlocked_by_default INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  UNIQUE(script, char)
);

CREATE TABLE IF NOT EXISTS kana_combinations (
  id TEXT PRIMARY KEY,
  script TEXT NOT NULL,
  base_component_id TEXT NOT NULL REFERENCES kana_components(id) ON DELETE CASCADE,
  small_component_id TEXT NOT NULL REFERENCES kana_components(id) ON DELETE CASCADE,
  result TEXT NOT NULL,
  romaji TEXT NOT NULL,
  kind TEXT NOT NULL,
  card_id TEXT REFERENCES cards(id) ON DELETE SET NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  UNIQUE(script, result)
);

CREATE TABLE IF NOT EXISTS vocabulary_directions (
  card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
  direction TEXT NOT NULL,
  PRIMARY KEY (card_id, direction)
);

CREATE TABLE IF NOT EXISTS media_assets (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  path TEXT NOT NULL,
  mime TEXT NOT NULL DEFAULT '',
  width INTEGER NOT NULL DEFAULT 0,
  height INTEGER NOT NULL DEFAULT 0,
  alt TEXT NOT NULL DEFAULT '',
  author TEXT NOT NULL DEFAULT '',
  license TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS card_images (
  card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
  media_id TEXT NOT NULL REFERENCES media_assets(id) ON DELETE CASCADE,
  PRIMARY KEY (card_id, media_id)
);

CREATE TABLE IF NOT EXISTS audio_assets (
  id TEXT PRIMARY KEY,
  card_id TEXT REFERENCES cards(id) ON DELETE CASCADE,
  path TEXT NOT NULL,
  lang TEXT NOT NULL DEFAULT 'ja',
  source TEXT NOT NULL DEFAULT ''
);

-- ---------------------------------------------------------------------------
-- Progressi personali
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS card_progress (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
  direction TEXT NOT NULL DEFAULT 'default',
  state TEXT NOT NULL DEFAULT 'new',
  due_at INTEGER,
  stability REAL NOT NULL DEFAULT 0,
  difficulty REAL NOT NULL DEFAULT 0,
  elapsed_days REAL NOT NULL DEFAULT 0,
  scheduled_days REAL NOT NULL DEFAULT 0,
  reps INTEGER NOT NULL DEFAULT 0,
  lapses INTEGER NOT NULL DEFAULT 0,
  review_count INTEGER NOT NULL DEFAULT 0,
  last_review_at INTEGER,
  avg_response_ms INTEGER NOT NULL DEFAULT 0,
  known_before INTEGER NOT NULL DEFAULT 0,
  origin TEXT NOT NULL DEFAULT 'new',
  version INTEGER NOT NULL DEFAULT 1,
  updated_at INTEGER NOT NULL,
  UNIQUE(user_id, card_id, direction)
);
CREATE INDEX IF NOT EXISTS idx_progress_due ON card_progress(user_id, direction, due_at);

CREATE TABLE IF NOT EXISTS review_history (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
  direction TEXT NOT NULL DEFAULT 'default',
  session_id TEXT,
  rating INTEGER NOT NULL,
  state_before TEXT NOT NULL,
  state_after TEXT NOT NULL,
  stability_after REAL NOT NULL DEFAULT 0,
  difficulty_after REAL NOT NULL DEFAULT 0,
  elapsed_ms INTEGER NOT NULL DEFAULT 0,
  scheduled_days REAL NOT NULL DEFAULT 0,
  reviewed_at INTEGER NOT NULL,
  was_early INTEGER NOT NULL DEFAULT 0,
  free_mode INTEGER NOT NULL DEFAULT 0,
  device_id TEXT,
  created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_review_user_time ON review_history(user_id, reviewed_at);

CREATE TABLE IF NOT EXISTS study_sessions (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind TEXT NOT NULL DEFAULT 'single',
  deck_ids TEXT NOT NULL DEFAULT '[]',
  status TEXT NOT NULL DEFAULT 'active',
  plan TEXT NOT NULL DEFAULT '{}',
  state TEXT NOT NULL DEFAULT '{}',
  started_at INTEGER NOT NULL,
  ended_at INTEGER,
  updated_at INTEGER NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  device_id TEXT
);
CREATE INDEX IF NOT EXISTS idx_sessions_user ON study_sessions(user_id, status);

CREATE TABLE IF NOT EXISTS daily_plans (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  new_budget TEXT NOT NULL DEFAULT '{}',
  reviews_due INTEGER NOT NULL DEFAULT 0,
  capacity REAL NOT NULL DEFAULT 0,
  decisions TEXT NOT NULL DEFAULT '[]',
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  UNIQUE(user_id, date)
);

CREATE TABLE IF NOT EXISTS adaptive_metrics (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  date TEXT NOT NULL,
  capacity REAL NOT NULL,
  accuracy REAL NOT NULL,
  avg_response_ms INTEGER NOT NULL DEFAULT 0,
  retention REAL NOT NULL DEFAULT 0,
  workload REAL NOT NULL DEFAULT 0,
  consistency REAL NOT NULL DEFAULT 0,
  metrics TEXT NOT NULL DEFAULT '{}',
  computed_at INTEGER NOT NULL,
  UNIQUE(user_id, date)
);

CREATE TABLE IF NOT EXISTS scheduled_breaks (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  starts_on TEXT NOT NULL,
  ends_on TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'light_day',
  note TEXT NOT NULL DEFAULT '',
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS writing_attempts (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  card_id TEXT NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
  direction TEXT NOT NULL DEFAULT 'it_jp',
  input TEXT NOT NULL,
  expected TEXT NOT NULL,
  is_correct INTEGER NOT NULL DEFAULT 0,
  error_types TEXT NOT NULL DEFAULT '[]',
  diff TEXT NOT NULL DEFAULT '{}',
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS placement_results (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  card_id TEXT NOT NULL,
  direction TEXT NOT NULL DEFAULT 'default',
  correct INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL
);

-- ---------------------------------------------------------------------------
-- Sincronizzazione, versionamento, conflitti
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS sync_operations (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  device_id TEXT NOT NULL DEFAULT '',
  entity_type TEXT NOT NULL,
  entity_id TEXT NOT NULL,
  op_type TEXT NOT NULL,
  payload TEXT NOT NULL DEFAULT '{}',
  client_timestamp INTEGER NOT NULL,
  server_timestamp INTEGER NOT NULL,
  result TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX IF NOT EXISTS idx_sync_ops_user_time ON sync_operations(user_id, server_timestamp);

CREATE TABLE IF NOT EXISTS sync_conflicts (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  entity_type TEXT NOT NULL,
  entity_id TEXT NOT NULL,
  local_version INTEGER NOT NULL DEFAULT 0,
  remote_version INTEGER NOT NULL DEFAULT 0,
  resolution TEXT NOT NULL DEFAULT '',
  details TEXT NOT NULL DEFAULT '{}',
  created_at INTEGER NOT NULL,
  resolved_at INTEGER
);

CREATE TABLE IF NOT EXISTS change_log (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  entity_type TEXT NOT NULL,
  entity_id TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  operation TEXT NOT NULL,
  changed_at INTEGER NOT NULL,
  device_id TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_change_log_user_time ON change_log(user_id, changed_at);
