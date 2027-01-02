//! Test di integrazione: migrazioni, seeding, API REST, sessioni, sincronizzazione.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use fudatomo::routes::{self, AppState};
use fudatomo::config::{Config, Dialect};
use fudatomo::{db, services::seed};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

struct TestApp {
    app: Router,
    pool: sqlx::AnyPool,
    token: String,
}

async fn setup() -> TestApp {
    let pool = db::test_pool().await;
    seed::seed_content(&pool).await.expect("seed");
    let cfg = Config::for_tests();
    let state = AppState {
        pool: pool.clone(),
        config: Arc::new(cfg),
        dialect: Dialect::Sqlite,
    };
    let app = routes::router(state);
    let (status, body) = raw_request(&app, Method::POST, "/api/auth/guest", None, Some(json!({"display_name": "Tester"}))).await;
    assert_eq!(status, StatusCode::OK, "guest login: {body}");
    let token = body["token"].as_str().unwrap().to_string();
    TestApp { app, pool, token }
}

async fn raw_request(app: &Router, method: Method, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(t) = token {
        builder = builder.header("authorization", format!("Bearer {t}"));
    }
    let req = builder
        .body(match body {
            Some(b) => Body::from(b.to_string()),
            None => Body::empty(),
        })
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(json!({"raw": String::from_utf8_lossy(&bytes).to_string()}));
    (status, value)
}

impl TestApp {
    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        raw_request(&self.app, Method::GET, uri, Some(&self.token), None).await
    }
    async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        raw_request(&self.app, Method::POST, uri, Some(&self.token), Some(body)).await
    }
}

#[tokio::test]
async fn migrations_are_versioned_and_idempotent() {
    let pool = db::test_pool().await;
    let again = db::migrate(&pool, Dialect::Sqlite).await.unwrap();
    assert!(again.is_empty(), "migrazioni già applicate");
    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let names: Vec<String> = tables.into_iter().map(|t| t.0).collect();
    for expected in [
        "users", "decks", "cards", "card_progress", "review_history", "study_sessions", "daily_plans",
        "adaptive_metrics", "user_settings", "scheduled_breaks", "media_assets", "card_images",
        "audio_assets", "kana_components", "kana_combinations", "vocabulary_directions",
        "writing_attempts", "session_preferences", "devices", "sync_operations", "sync_conflicts",
        "change_log", "placement_results", "auth_sessions",
    ] {
        assert!(names.contains(&expected.to_string()), "tabella mancante: {expected}");
    }
    let versions: Vec<(String,)> = sqlx::query_as("SELECT version FROM schema_migrations").fetch_all(&pool).await.unwrap();
    assert_eq!(versions.len(), 2);
    assert!(versions.iter().any(|v| v.0 == "002_new_cards_defaults"));
}

#[tokio::test]
async fn migration_002_updates_only_untouched_default_settings() {
    let pool = db::test_pool().await;
    let now = db::now_ms();
    // Account con i vecchi default e account con impostazioni personalizzate.
    let old_defaults = r#"{"mother_tongue":"it","new_cards_per_day":{"hiragana":5,"katakana":7,"vocabolario":20,"grammatica":3},"daily_minutes":15}"#;
    let custom = r#"{"mother_tongue":"it","new_cards_per_day":{"hiragana":9,"katakana":7,"vocabolario":20,"grammatica":3},"daily_minutes":15}"#;
    for (uid, settings) in [("u-old", old_defaults), ("u-custom", custom)] {
        sqlx::query("INSERT INTO users (id, email, display_name, password_hash, is_guest, onboarding_level, mother_tongue, created_at, updated_at) VALUES (?, NULL, 'x', NULL, 1, 'absolute_beginner', 'it', ?, ?)")
            .bind(uid).bind(now).bind(now).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO user_settings (user_id, settings, version, updated_at) VALUES (?, ?, 1, ?)")
            .bind(uid).bind(settings).bind(now).execute(&pool).await.unwrap();
    }
    // La migrazione è già stata registrata dal test_pool: rieseguiamo il solo SQL.
    sqlx::raw_sql(include_str!("../migrations/sqlite/002_new_cards_defaults.sql"))
        .execute(&pool).await.unwrap();
    let (old_after,): (String,) = sqlx::query_as("SELECT settings FROM user_settings WHERE user_id = 'u-old'").fetch_one(&pool).await.unwrap();
    assert!(old_after.contains(r#""new_cards_per_day":{"hiragana":5,"katakana":5,"vocabolario":5,"grammatica":1}"#), "{old_after}");
    let (custom_after,): (String,) = sqlx::query_as("SELECT settings FROM user_settings WHERE user_id = 'u-custom'").fetch_one(&pool).await.unwrap();
    assert!(custom_after.contains(r#""hiragana":9,"katakana":7,"vocabolario":20,"grammatica":3"#), "le impostazioni personalizzate non vanno toccate: {custom_after}");
    // Idempotente
    sqlx::raw_sql(include_str!("../migrations/sqlite/002_new_cards_defaults.sql")).execute(&pool).await.unwrap();
    let (old_again,): (String,) = sqlx::query_as("SELECT settings FROM user_settings WHERE user_id = 'u-old'").fetch_one(&pool).await.unwrap();
    assert_eq!(old_again, old_after);
}

#[tokio::test]
async fn seed_creates_full_content() {
    let pool = db::test_pool().await;
    let report = seed::seed_content(&pool).await.unwrap();
    assert!(report.seeded);
    assert_eq!(report.decks, 4);
    assert_eq!(report.vocab, 500);
    assert_eq!(report.grammar, 120);
    assert!(report.combinations > 100 && report.combinations < 200);

    let base_hira: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM cards WHERE kind = 'kana' AND tags = 'base' AND id LIKE 'hiragana-%'")
        .fetch_one(&pool).await.unwrap();
    let base_kata: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM cards WHERE kind = 'kana' AND tags = 'base' AND id LIKE 'katakana-%'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(base_hira.0, 46);
    assert_eq!(base_kata.0, 46);
    let vocab: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM cards WHERE kind = 'vocab'").fetch_one(&pool).await.unwrap();
    let grammar: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM cards WHERE kind = 'grammar'").fetch_one(&pool).await.unwrap();
    assert_eq!(vocab.0, 500);
    assert_eq!(grammar.0, 120);

    // Idempotente
    let second = seed::seed_content(&pool).await.unwrap();
    assert!(!second.seeded);
}

#[tokio::test]
async fn auth_register_login_and_protection() {
    let pool = db::test_pool().await;
    seed::seed_content(&pool).await.unwrap();
    let cfg = Config::for_tests();
    let app = routes::router(AppState { pool, config: Arc::new(cfg), dialect: Dialect::Sqlite });

    // Endpoint protetto senza token
    let (status, _) = raw_request(&app, Method::GET, "/api/bootstrap", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = raw_request(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"email": "mario@example.com", "password": "password123", "display_name": "Mario"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["token"].is_string());

    // Email duplicata
    let (status, _) = raw_request(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"email": "mario@example.com", "password": "password123"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Password sbagliata
    let (status, _) = raw_request(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({"email": "mario@example.com", "password": "wrongpassword"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Login corretto
    let (status, body) = raw_request(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({"email": "mario@example.com", "password": "password123"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = body["token"].as_str().unwrap().to_string();
    let (status, boot) = raw_request(&app, Method::GET, "/api/bootstrap", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boot["decks"].as_array().unwrap().len(), 4);
    assert_eq!(boot["cards"].as_array().unwrap().len(), 866);
}

#[tokio::test]
async fn session_flow_records_review_and_is_resumable() {
    let t = setup().await;
    let (status, boot) = t.get("/api/bootstrap").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boot["decks"][0]["slug"], "hiragana");

    // Avvia una sessione di soli hiragana
    let (status, session) = t.post("/api/sessions", json!({"deck_slugs": ["hiragana"], "mode": "standard"})).await;
    assert_eq!(status, StatusCode::OK, "{session}");
    assert!(session["id"].is_string(), "{session}");
    assert_eq!(session["kind"], "single");
    // Il budget hiragana è 5 e non ci sono ripetizioni
    assert!(session["remaining"].as_u64().unwrap() >= 5, "{session}");

    let current = session["current"].clone();
    let card_id = current["card_id"].as_str().unwrap().to_string();
    let deck_slug = current["deck_slug"].as_str().unwrap().to_string();
    assert_eq!(deck_slug, "hiragana");

    // Rispondi "Bene"
    let (status, ans) = t
        .post(
            &format!("/api/sessions/{}/answer", session["id"].as_str().unwrap()),
            json!({"op_id": uuid::Uuid::new_v4().to_string(), "card_id": card_id, "rating": 3, "elapsed_ms": 1200}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ans}");
    assert_eq!(ans["outcome"]["state_after"], "review");
    assert_eq!(ans["outcome"]["duplicate"], false);
    assert!(ans["outcome"]["interval_days"].as_f64().unwrap() >= 1.0);
    assert_eq!(ans["progress"]["review_count"], 1);
    assert_eq!(ans["progress"]["origin"], "learned");

    // Sessione interrotta: deve essere recuperabile con lo stato corrente
    let (status, active) = t.get("/api/sessions/active").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(active["session"]["id"], session["id"]);
    assert_eq!(active["session"]["answered"], 1);
    assert!(active["session"]["current"].is_object());

    // Pausa e ripresa
    let id = session["id"].as_str().unwrap();
    let (_, paused) = t.post(&format!("/api/sessions/{id}/pause"), json!({})).await;
    assert_eq!(paused["status"], "paused");
    let (_, resumed) = t.post(&format!("/api/sessions/{id}/resume"), json!({})).await;
    assert_eq!(resumed["status"], "active");

    // La stessa operazione inviata due volte non duplica la revisione
    let op = uuid::Uuid::new_v4().to_string();
    let next_card = ans["next"]["card_id"].as_str().unwrap().to_string();
    let (_, first) = t
        .post(&format!("/api/sessions/{id}/answer"), json!({"op_id": op, "card_id": next_card, "rating": 3, "elapsed_ms": 900}))
        .await;
    assert_eq!(first["outcome"]["duplicate"], false);
    let (status, second) = t
        .post(&format!("/api/sessions/{id}/answer"), json!({"op_id": op, "card_id": next_card, "rating": 3, "elapsed_ms": 900}))
        .await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_eq!(second["outcome"]["duplicate"], true);
    // Il retry non fa avanzare di nuovo la coda
    assert_eq!(second["session"]["answered"], first["session"]["answered"]);

    // Storico: una sola revisione per quell'op
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM review_history WHERE id = ?")
        .bind(&op)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);

    // Lo storico è stato registrato
    let (total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM review_history").fetch_one(&t.pool).await.unwrap();
    assert_eq!(total, 2);
}

#[tokio::test]
async fn unlock_rules_and_skip_prerequisites() {
    let t = setup().await;
    let (_, boot) = t.get("/api/bootstrap").await;
    let decks = boot["decks"].as_array().unwrap();
    let find = |slug: &str| decks.iter().find(|d| d["slug"] == slug).unwrap();
    assert_eq!(find("hiragana")["unlocked"], true);
    assert_eq!(find("katakana")["unlocked"], false);
    assert_eq!(find("vocabolario")["unlocked"], false);
    assert_eq!(find("grammatica")["unlocked"], false);

    // Un mazzo bloccato non può essere studiato: nessun mazzo disponibile -> errore
    let (status, err) = t.post("/api/sessions", json!({"deck_slugs": ["katakana"], "resume": false})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(err["error"]["message"].as_str().unwrap().contains("Nessun mazzo"));

    // Imposta skip_prerequisites
    let (_, settings) = t.get("/api/settings").await;
    let mut s = settings.clone();
    s["skip_prerequisites"] = json!(true);
    let (status, _) = raw_request(&t.app, Method::PUT, "/api/settings", Some(&t.token), Some(s)).await;
    assert_eq!(status, StatusCode::OK);
    let (_, boot) = t.get("/api/bootstrap").await;
    let decks = boot["decks"].as_array().unwrap();
    let find = |slug: &str| decks.iter().find(|d| d["slug"] == slug).unwrap();
    assert_eq!(find("katakana")["unlocked"], true);
    assert_eq!(find("vocabolario")["unlocked"], true);
    assert_eq!(find("grammatica")["unlocked"], true);
}

#[tokio::test]
async fn known_word_detection_does_not_consume_budget_or_count_as_learned() {
    let t = setup().await;
    // Sblocca i prerequisiti e studia il vocabolario in direzione jp_it
    let (_, settings) = t.get("/api/settings").await;
    let mut s = settings.clone();
    s["skip_prerequisites"] = json!(true);
    s["vocab_direction_mode"] = json!("jp_it");
    raw_request(&t.app, Method::PUT, "/api/settings", Some(&t.token), Some(s)).await;

    let (_, session) = t.post("/api/sessions", json!({"deck_slugs": ["vocabolario"], "resume": false})).await;
    let current = session["current"].clone();
    let card_id = current["card_id"].as_str().unwrap().to_string();
    assert_eq!(current["is_new"], true);
    let new_used_before = session["state"]["new_used"]["vocabolario"].as_u64().unwrap();
    assert!(new_used_before >= 1);

    // Good alla prima esposizione -> gia conosciuta
    let (status, ans) = t
        .post(
            &format!("/api/sessions/{}/answer", session["id"].as_str().unwrap()),
            json!({"op_id": uuid::Uuid::new_v4().to_string(), "card_id": card_id, "rating": 3, "elapsed_ms": 800}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ans}");
    assert_eq!(ans["outcome"]["known_word"]["known_before"], true);
    assert_eq!(ans["outcome"]["budget_refund"], true);
    assert_eq!(ans["outcome"]["known_word"]["count_as_learned"], false);
    assert_eq!(ans["progress"]["origin"], "existing");
    assert_eq!(ans["progress"]["known_before"], 1);
    // Viene comunque programmata una verifica futura
    assert!(ans["progress"]["due_at"].as_i64().is_some());
    assert!(ans["progress"]["stability"].as_f64().unwrap() > 0.0);
    // Il budget è stato rimborsato
    assert_eq!(ans["session"]["remaining"].as_u64().unwrap() >= 1, true);

    // Non conteggiata tra i contenuti appresi con Fudatomo
    let (_, stats) = t.get("/api/stats").await;
    assert_eq!(stats["summary"]["new_learned"], 0);
    assert_eq!(stats["summary"]["known_existing"], 1);

    // Hard alla prima esposizione -> da consolidare
    let next = ans["next"]["card_id"].as_str().unwrap().to_string();
    let (_, ans2) = t
        .post(
            &format!("/api/sessions/{}/answer", session["id"].as_str().unwrap()),
            json!({"op_id": uuid::Uuid::new_v4().to_string(), "card_id": next, "rating": 2, "elapsed_ms": 1500}),
        )
        .await;
    assert_eq!(ans2["outcome"]["known_word"]["consolidate"], true);
    assert_eq!(ans2["outcome"]["known_word"]["known_before"], false);
    assert_eq!(ans2["progress"]["origin"], "learned");
}

#[tokio::test]
async fn vocabulary_directions_have_independent_progress() {
    let t = setup().await;
    let (_, settings) = t.get("/api/settings").await;
    let mut s = settings.clone();
    s["skip_prerequisites"] = json!(true);
    s["vocab_direction_mode"] = json!("both");
    s["vocab_jp_it_share"] = json!(50);
    raw_request(&t.app, Method::PUT, "/api/settings", Some(&t.token), Some(s)).await;

    // Revisione diretta jp_it su vocab-001
    let op1 = uuid::Uuid::new_v4().to_string();
    let (status, _) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": op1, "entity_type": "review", "entity_id": "vocab-001", "op_type": "review.create",
                "client_timestamp": db::now_ms(),
                "payload": {"card_id": "vocab-001", "direction": "jp_it", "rating": 3, "elapsed_ms": 1000}
            }]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    // La direzione it_jp deve restare nuova
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT direction, state FROM card_progress WHERE card_id = 'vocab-001' ORDER BY direction",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows, vec![("jp_it".to_string(), "review".to_string())]);

    // Seconda revisione in it_jp: progresso indipendente
    let op2 = uuid::Uuid::new_v4().to_string();
    t.post(
        "/api/sync/push",
        json!({"device_id": "dev-a", "operations": [{
            "id": op2, "entity_type": "review", "entity_id": "vocab-001", "op_type": "review.create",
            "client_timestamp": db::now_ms(),
            "payload": {"card_id": "vocab-001", "direction": "it_jp", "rating": 1, "elapsed_ms": 3000}
        }]}),
    )
    .await;
    let rows: Vec<(String, String, f64)> = sqlx::query_as(
        "SELECT direction, state, stability FROM card_progress WHERE card_id = 'vocab-001' ORDER BY direction",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "it_jp");
    assert_eq!(rows[0].1, "learning");
    assert_eq!(rows[1].0, "jp_it");
    assert_eq!(rows[1].1, "review");
    assert!(rows[1].2 > rows[0].2);
}

#[tokio::test]
async fn writing_error_caps_rating_but_preserves_meaning() {
    let t = setup().await;
    let (_, settings) = t.get("/api/settings").await;
    let mut s = settings.clone();
    s["skip_prerequisites"] = json!(true);
    s["vocab_direction_mode"] = json!("it_jp");
    s["writing_enabled"] = json!(true);
    raw_request(&t.app, Method::PUT, "/api/settings", Some(&t.token), Some(s)).await;

    // Trova una carta vocab con lettura in kana e risposta errata
    let (card_id, reading): (String, String) = sqlx::query_as(
        "SELECT id, reading FROM cards WHERE kind = 'vocab' AND difficulty = 1 ORDER BY sort_order LIMIT 1",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();

    let (status, ans) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": card_id,
                "op_type": "review.create", "client_timestamp": db::now_ms(),
                "payload": {"card_id": card_id, "direction": "it_jp", "rating": 4, "elapsed_ms": 2000, "writing_input": "xxxxx"}
            }]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ans}");
    let outcome = &ans["results"][0]["result"];
    assert_eq!(outcome["rating"], 4);
    assert_eq!(outcome["rating_applied"], 2, "limitata a Difficile");
    assert_eq!(outcome["writing"]["correct"], false);
    assert_eq!(outcome["writing"]["semantic_preserved"], true);
    let _ = reading;

    // Scrittura corretta in romaji -> valutazione piena
    let (card2, reading2): (String, String) = sqlx::query_as(
        "SELECT id, reading FROM cards WHERE kind = 'vocab' AND reading = 'みず' LIMIT 1",
    )
    .fetch_optional(&t.pool)
    .await
    .unwrap()
    .unwrap_or_else(|| ("vocab-001".to_string(), "mizu".to_string()));
    let (_, ans2) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": card2,
                "op_type": "review.create", "client_timestamp": db::now_ms(),
                "payload": {"card_id": card2, "direction": "it_jp", "rating": 4, "elapsed_ms": 1200, "writing_input": reading2}
            }]}),
        )
        .await;
    assert_eq!(ans2["results"][0]["result"]["writing"]["correct"], true, "{ans2}");
    assert_eq!(ans2["results"][0]["result"]["rating_applied"], 4);
    let (attempts,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM writing_attempts").fetch_one(&t.pool).await.unwrap();
    assert_eq!(attempts, 2);
}

#[tokio::test]
async fn sync_push_is_idempotent_and_detects_conflicts() {
    let t = setup().await;
    let op = uuid::Uuid::new_v4().to_string();
    let payload = json!({"device_id": "dev-a", "operations": [{
        "id": op, "entity_type": "review", "entity_id": "hiragana-あ", "op_type": "review.create",
        "client_timestamp": db::now_ms(),
        "payload": {"card_id": "hiragana-あ", "rating": 3, "elapsed_ms": 1000, "reviewed_at": db::now_ms()}
    }]});
    let (status, first) = t.post("/api/sync/push", payload.clone()).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["applied"], 1);
    assert_eq!(first["results"][0]["duplicate"], false);

    // Reinvio identico (es. rete caduta): nessun duplicato
    let (_, second) = t.post("/api/sync/push", payload.clone()).await;
    assert_eq!(second["duplicates"], 1);
    assert_eq!(second["applied"], 0);
    assert_eq!(second["results"][0]["duplicate"], true);
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM review_history WHERE id = ?")
        .bind(&op).fetch_one(&t.pool).await.unwrap();
    assert_eq!(count, 1);
    let (ops,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sync_operations WHERE id = ?")
        .bind(&op).fetch_one(&t.pool).await.unwrap();
    assert_eq!(ops, 1);

    // Revisione offline basata su una versione ormai vecchia -> conflitto registrato, revisione applicata
    let (_, conflict) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-b", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": "hiragana-あ",
                "op_type": "review.create", "client_timestamp": db::now_ms(), "base_version": 0,
                "payload": {"card_id": "hiragana-あ", "rating": 3, "elapsed_ms": 900}
            }]}),
        )
        .await;
    assert_eq!(conflict["conflicts"], 1);
    assert_eq!(conflict["results"][0]["conflict"], true);
    assert_eq!(conflict["results"][0]["applied"], true);

    let (_, conflicts) = t.get("/api/sync/conflicts").await;
    assert_eq!(conflicts["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(conflicts["conflicts"][0]["resolution"], "rebase_review");

    // Pull incrementale
    let (_, pulled) = t.get("/api/sync/pull?since=0").await;
    assert!(pulled["changes"].as_array().unwrap().len() >= 2);
    let next_since = pulled["next_since"].as_i64().unwrap();
    let (_, pulled2) = t.get(&format!("/api/sync/pull?since={next_since}")).await;
    assert_eq!(pulled2["changes"].as_array().unwrap().len(), 0);

    // Sincronizzazione impostazioni: server wins se il client è più vecchio
    let (_, settings) = t.get("/api/settings").await;
    let mut newer = settings.clone();
    newer["daily_minutes"] = json!(45);
    let (_, push_newer) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "settings", "entity_id": "me",
                "op_type": "settings.update", "client_timestamp": db::now_ms() + 5000,
                "payload": {"settings": newer, "updated_at": db::now_ms() + 5000}
            }]}),
        )
        .await;
    assert_eq!(push_newer["results"][0]["result"]["conflict"], false);
    let mut older = settings.clone();
    older["daily_minutes"] = json!(5);
    let (_, push_older) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-b", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "settings", "entity_id": "me",
                "op_type": "settings.update", "client_timestamp": 1000, "base_version": 0,
                "payload": {"settings": older, "updated_at": 1000}
            }]}),
        )
        .await;
    assert_eq!(push_older["results"][0]["result"]["conflict"], true);
    let (_, after) = t.get("/api/settings").await;
    assert_eq!(after["daily_minutes"], 45);
}

#[tokio::test]
async fn kana_combinations_are_introduced_dynamically() {
    let t = setup().await;
    // All'inizio nessuna combinazione è eleggibile: la sessione hiragana contiene solo carte base/piccole
    let (_, session) = t.post("/api/sessions", json!({"deck_slugs": ["hiragana"], "resume": false, "new_extra": 10})).await;
    let items = session["state"]["queue"].as_array().unwrap();
    for item in items {
        assert_ne!(item["kind"], "kana_combination", "combinazione non ancora sbloccata: {item}");
    }

    // Segna come appresi i componenti き e ゃ (e tutti i base per superare il budget)
    for id in ["hiragana-き", "hiragana-ゃ"] {
        sqlx::query("INSERT INTO card_progress (id, user_id, card_id, direction, state, due_at, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, review_count, last_review_at, avg_response_ms, known_before, origin, version, updated_at) VALUES (?, (SELECT id FROM users LIMIT 1), ?, 'default', 'review', ?, 20.0, 5.0, 0, 20.0, 3, 0, 3, ?, 1000, 0, 'learned', 1, ?)")
            .bind(uuid::Uuid::new_v4().to_string())
            .bind(id)
            .bind(db::now_ms() + 30 * 86_400_000)
            .bind(db::now_ms())
            .bind(db::now_ms())
            .execute(&t.pool)
            .await
            .unwrap();
    }
    // Abbandona la sessione precedente e richiedi una sessione che includa solo recapiti futuri
    let old_id = session["id"].as_str().unwrap();
    t.post(&format!("/api/sessions/{old_id}/abandon"), json!({})).await;
    let (_, session2) = t.post("/api/sessions", json!({"deck_slugs": ["hiragana"], "resume": false, "include_early": true, "new_extra": 10})).await;
    let items = session2["state"]["queue"].as_array().unwrap();
    let combo = items.iter().find(|i| i["card_id"] == "hiragana-きゃ");
    assert!(combo.is_some(), "きゃ dovrebbe essere introdotta dinamicamente: {items:?}");
    assert_eq!(combo.unwrap()["kind"], "kana_combination");
    assert_eq!(combo.unwrap()["is_extra"], true);
    // I componenti già appresi compaiono come studio anticipato
    assert!(items.iter().any(|i| i["card_id"] == "hiragana-き" && i["was_early"] == true));
    // みゃ non è eleggibile (み non appreso)
    assert!(!items.iter().any(|i| i["card_id"] == "hiragana-みゃ"));
    // Le combinazioni eleggibili restano limitate al budget di nuove carte (incluse le extra)
    let new_items = items.iter().filter(|i| i["is_new"] == true).count();
    assert!(new_items <= 15, "nuove carte: {new_items}");
}

#[tokio::test]
async fn placement_marks_prior_knowledge_separately() {
    let t = setup().await;
    let (status, sample) = t.get("/api/placement/sample?level=knows_both").await;
    assert_eq!(status, StatusCode::OK);
    let items = sample["items"].as_array().unwrap();
    assert!(!items.is_empty());
    let answers: Vec<Value> = items
        .iter()
        .enumerate()
        .map(|(i, it)| json!({"card_id": it["card_id"], "direction": it["direction"], "correct": i % 2 == 0}))
        .collect();
    let (status, res) = t.post("/api/placement/submit", json!({"answers": answers})).await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert!(res["marked_as_known"].as_u64().unwrap() > 0);
    // I contenuti posizionati hanno origin = placement e non contano come appresi
    let (_, stats) = t.get("/api/stats").await;
    assert_eq!(stats["summary"]["new_learned"], 0);
    let (placement_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM card_progress WHERE origin = 'placement'")
        .fetch_one(&t.pool).await.unwrap();
    assert_eq!(placement_count as u64, res["marked_as_known"].as_u64().unwrap());
}

#[tokio::test]
async fn onboarding_marks_declared_knowledge_without_counting_it_as_learned() {
    let t = setup().await;
    let (status, res) = t.post("/api/onboarding", json!({"level": "knows_hiragana", "display_name": "Luca"})).await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert_eq!(res["marked_prior_knowledge"], 46);
    let (_, boot) = t.get("/api/bootstrap").await;
    let hira = boot["decks"].as_array().unwrap().iter().find(|d| d["slug"] == "hiragana").unwrap();
    assert_eq!(hira["counts"]["known_existing"], 46);
    assert_eq!(hira["counts"]["learned_new"], 0);
    let kata = boot["decks"].as_array().unwrap().iter().find(|d| d["slug"] == "katakana").unwrap();
    assert_eq!(kata["unlocked"], true, "gli hiragana dichiarati sbloccano i katakana");
    assert_eq!(boot["user"]["display_name"], "Luca");
}

#[tokio::test]
async fn plan_stats_breaks_and_backup_work() {
    let t = setup().await;
    // Alcune revisioni per generare statistiche
    for i in 0..5 {
        t.post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": format!("hiragana-{}", ["あ","い","う","え","お"][i]),
                "op_type": "review.create", "client_timestamp": db::now_ms(),
                "payload": {"card_id": format!("hiragana-{}", ["あ","い","う","え","お"][i]), "rating": if i == 4 { 1 } else { 3 }, "elapsed_ms": 2000}
            }]}),
        )
        .await;
    }
    let (status, stats) = t.get("/api/stats").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stats["summary"]["total_reviews"], 5);
    assert!(stats["capacity"]["capacity"].as_f64().unwrap() > 0.0);
    assert_eq!(stats["stages"]["learning"].as_i64().unwrap(), 1); // お con Again
    assert_eq!(stats["daily"].as_array().unwrap().len(), 30);
    assert!(stats["streak"]["current"].as_i64().unwrap() >= 1);

    // Piano di studio 7 giorni
    let (status, plan) = t.get("/api/plan?days=7").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(plan["days"].as_array().unwrap().len(), 7);
    assert!(plan["decisions"].as_array().unwrap().len() >= 1);

    // Pausa programmata -> nuove carte a zero
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let (status, br) = t.post("/api/breaks", json!({"starts_on": today, "kind": "pause"})).await;
    assert_eq!(status, StatusCode::OK);
    let (_, boot) = t.get("/api/bootstrap").await;
    let budgets = &boot["plan"]["budget"]["decks"];
    assert!(budgets.as_array().unwrap().iter().all(|d| d["budget"] == 0), "pausa: {budgets}");
    let (_, plan2) = t.get("/api/plan?days=2").await;
    assert_eq!(plan2["days"][0]["day_mode"], "pause");
    // Giornata leggera
    let (status, _) = t.post("/api/breaks", json!({"starts_on": today, "kind": "light_day"})).await;
    assert_eq!(status, StatusCode::OK);
    // Elimina pausa
    let (status, _) = raw_request(&t.app, Method::DELETE, &format!("/api/breaks/{}", br["id"].as_str().unwrap()), Some(&t.token), None).await;
    assert_eq!(status, StatusCode::OK);

    // Backup e ripristino
    let (status, backup) = t.get("/api/backup").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(backup["format"], "fudatomo-backup");
    assert_eq!(backup["review_history"].as_array().unwrap().len(), 5);
    let (status, res) = t.post("/api/restore", backup.clone()).await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert_eq!(res["reviews_imported"], 0, "nessun duplicato al ripristino");
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM review_history").fetch_one(&t.pool).await.unwrap();
    assert_eq!(count, 5);
}

#[tokio::test]
async fn engine_endpoints_expose_kana_and_writing() {
    let t = setup().await;
    let (status, diag) = t.post("/api/engines/kana/diagnose", json!({"result": "きゃ", "given_romaji": "ki", "script": "hiragana"})).await;
    assert_eq!(status, StatusCode::OK, "{diag}");
    assert_eq!(diag["error_kind"], "small_kana");
    assert_eq!(diag["responsible_component"], "small");

    let (status, check) = t
        .post(
            "/api/engines/writing/check",
            json!({"expected_forms": ["学校", "がっこう"], "input": "gakou", "script": "mixed"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{check}");
    assert_eq!(check["correct"], false);
    assert_eq!(check["semantic_preserved"], true);
    assert!(check["error_labels"].as_array().unwrap().iter().any(|l| l.as_str().unwrap().contains("Sokuon")));
}

#[tokio::test]
async fn users_cannot_access_or_mutate_another_users_data() {
    let t = setup().await;
    // Secondo utente indipendente.
    let (status, other) = raw_request(
        &t.app,
        Method::POST,
        "/api/auth/guest",
        None,
        Some(json!({"display_name": "Altro"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let other_token = other["token"].as_str().unwrap().to_string();

    // L'utente A crea una sessione e una giornata speciale.
    let (status, session) = t
        .post("/api/sessions", json!({"deck_slugs": ["hiragana"], "resume": false}))
        .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let session_id = session["id"].as_str().unwrap().to_string();
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let (status, br) = t
        .post("/api/breaks", json!({"starts_on": today, "kind": "pause"}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let break_id = br["id"].as_str().unwrap().to_string();

    // B non vede i dati di A.
    let (_, active_b) = raw_request(&t.app, Method::GET, "/api/sessions/active", Some(&other_token), None).await;
    assert!(active_b["session"].is_null());
    let (_, breaks_b) = raw_request(&t.app, Method::GET, "/api/breaks", Some(&other_token), None).await;
    assert_eq!(breaks_b["breaks"].as_array().unwrap().len(), 0);
    let (_, settings_b) = raw_request(&t.app, Method::GET, "/api/settings", Some(&other_token), None).await;
    assert_eq!(settings_b["mother_tongue"], "it");

    // B non può rispondere, mettere in pausa o eliminare risorse di A.
    let card_id = session["current"]["card_id"].as_str().unwrap().to_string();
    let (status, _) = raw_request(
        &t.app,
        Method::POST,
        &format!("/api/sessions/{session_id}/answer"),
        Some(&other_token),
        Some(json!({"card_id": card_id, "rating": 3, "elapsed_ms": 500})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = raw_request(
        &t.app,
        Method::POST,
        &format!("/api/sessions/{session_id}/pause"),
        Some(&other_token),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = raw_request(
        &t.app,
        Method::DELETE,
        &format!("/api/breaks/{break_id}"),
        Some(&other_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // I dati di A sono ancora intatti.
    let (_, active_a) = t.get("/api/sessions/active").await;
    assert_eq!(active_a["session"]["id"], session_id);
    let (_, breaks_a) = t.get("/api/breaks").await;
    assert_eq!(breaks_a["breaks"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn wipe_all_data_for_guest_deletes_the_account_and_invalidates_token() {
    let t = setup().await;
    // Crea un dato personale (una revisione).
    let (status, _) = t
        .post(
            "/api/sync/push",
            json!({"device_id": "dev-a", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": "hiragana-あ",
                "op_type": "review.create", "client_timestamp": db::now_ms(),
                "payload": {"card_id": "hiragana-あ", "rating": 3, "elapsed_ms": 1000}
            }]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    // Conferma sbagliata: rifiutata e dati intatti.
    let (status, err) = t.post("/api/account/wipe", json!({"confirm": "DELETE"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{err}");
    let (status, _) = t.post("/api/account/wipe", json!({"confirm": ""})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (_, boot) = t.get("/api/bootstrap").await;
    assert_eq!(boot["stats"]["total_reviews"], 1);

    // Conferma corretta: l'account ospite viene eliminato (cascade su tutti i dati).
    let (status, res) = t.post("/api/account/wipe", json!({"confirm": "ELIMINA"})).await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert_eq!(res["ok"], true);
    assert_eq!(res["account_deleted"], true);
    assert_eq!(res["wiped"], true);

    // Il token non è più valido e non restano dati personali.
    let (status, _) = t.get("/api/bootstrap").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for table in ["users", "review_history", "card_progress", "user_settings", "auth_sessions"] {
        let (count,): (i64,) = sqlx::query_as(&format!("SELECT COUNT(*) FROM {table}"))
            .fetch_one(&t.pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "tabella {table} non svuotata");
    }
}

#[tokio::test]
async fn wipe_all_data_for_registered_user_resets_personal_data_and_keeps_login() {
    let pool = db::test_pool().await;
    seed::seed_content(&pool).await.unwrap();
    let cfg = Config::for_tests();
    let app = routes::router(AppState { pool: pool.clone(), config: Arc::new(cfg), dialect: Dialect::Sqlite });

    // Utente A registrato + dati personali.
    let (status, reg_a) = raw_request(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"email": "anna@example.com", "password": "password123", "display_name": "Anna"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reg_a}");
    let token_a = reg_a["token"].as_str().unwrap().to_string();

    // Utente B registrato con i propri dati (non deve essere toccato).
    let (status, reg_b) = raw_request(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"email": "bruno@example.com", "password": "password123", "display_name": "Bruno"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reg_b}");
    let token_b = reg_b["token"].as_str().unwrap().to_string();

    for (token, card) in [(&token_a, "hiragana-あ"), (&token_b, "hiragana-い")] {
        let (status, _) = raw_request(
            &app,
            Method::POST,
            "/api/sync/push",
            Some(token),
            Some(json!({"device_id": "dev", "operations": [{
                "id": uuid::Uuid::new_v4().to_string(), "entity_type": "review", "entity_id": card,
                "op_type": "review.create", "client_timestamp": db::now_ms(),
                "payload": {"card_id": card, "rating": 3, "elapsed_ms": 1000}
            }]})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }
    // A modifica le impostazioni e aggiunge una pausa.
    let (_, settings_a) = raw_request(&app, Method::GET, "/api/settings", Some(&token_a), None).await;
    let mut s = settings_a.clone();
    s["daily_minutes"] = json!(45);
    s["skip_prerequisites"] = json!(true);
    raw_request(&app, Method::PUT, "/api/settings", Some(&token_a), Some(s)).await;
    raw_request(
        &app,
        Method::POST,
        "/api/breaks",
        Some(&token_a),
        Some(json!({"starts_on": "2026-01-02", "kind": "pause"})),
    )
    .await;

    // Eliminazione con conferma (minuscolo accettato).
    let (status, res) = raw_request(&app, Method::POST, "/api/account/wipe", Some(&token_a), Some(json!({"confirm": "elimina"}))).await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert_eq!(res["account_deleted"], false);
    assert_eq!(res["wiped"], true);

    // Il login resta valido, i dati sono azzerati e le impostazioni tornano ai default.
    let (status, boot) = raw_request(&app, Method::GET, "/api/bootstrap", Some(&token_a), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boot["progress"].as_array().unwrap().len(), 0);
    assert_eq!(boot["stats"]["total_reviews"], 0);
    assert_eq!(boot["user"]["onboarding_level"], "absolute_beginner");
    assert_eq!(boot["user"]["display_name"], "Anna");
    assert_eq!(boot["settings"]["daily_minutes"], 15);
    assert_eq!(boot["settings"]["skip_prerequisites"], false);
    assert_eq!(boot["settings"]["new_cards_per_day"]["hiragana"], 5);
    assert_eq!(boot["settings"]["new_cards_per_day"]["grammatica"], 1);
    assert_eq!(boot["breaks"].as_array().unwrap().len(), 0);
    assert!(boot["active_session"].is_null());

    // I dati di B sono intatti.
    let (_, boot_b) = raw_request(&app, Method::GET, "/api/bootstrap", Some(&token_b), None).await;
    assert_eq!(boot_b["stats"]["total_reviews"], 1);
    assert_eq!(boot_b["progress"].as_array().unwrap().len(), 1);
    // Nuovo login di A funziona ancora.
    let (status, _) = raw_request(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({"email": "anna@example.com", "password": "password123"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn cache_control_header_is_set() {
    let pool = db::test_pool().await;
    let cfg = Config::for_tests();
    let app = routes::router(AppState { pool, config: Arc::new(cfg), dialect: Dialect::Sqlite });
    // Le API non devono mai essere messe in cache.
    let req = Request::builder().method(Method::GET).uri("/api/health").body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.headers().get("cache-control").and_then(|v| v.to_str().ok()), Some("no-store"));
    // Le rotte SPA (anche non esistenti staticamente) non vanno in cache.
    let req = Request::builder().method(Method::GET).uri("/impostazioni").body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.headers().get("cache-control").and_then(|v| v.to_str().ok()), Some("no-cache"));
}

#[tokio::test]
async fn onboarding_levels_unlock_the_expected_decks() {
    // (livello, mazzi aperti)
    let cases: [(&str, &[&str]); 6] = [
        ("absolute_beginner", &["hiragana"]),
        ("knows_hiragana", &["hiragana", "katakana", "vocabolario"]),
        ("knows_katakana", &["hiragana", "katakana"]),
        ("knows_both", &["hiragana", "katakana", "vocabolario"]),
        ("knows_some_vocab", &["hiragana", "katakana", "vocabolario", "grammatica"]),
        ("advanced", &["hiragana", "katakana", "vocabolario", "grammatica"]),
    ];
    for (level, open) in cases {
        let t = setup().await;
        let (status, _) = t.post("/api/onboarding", json!({ "level": level })).await;
        assert_eq!(status, StatusCode::OK, "{level}");
        let (_, boot) = t.get("/api/bootstrap").await;
        let unlocked: Vec<&str> = boot["decks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["unlocked"] == true)
            .map(|d| d["slug"].as_str().unwrap())
            .collect();
        assert_eq!(unlocked, open, "{level}");
        for d in boot["plan"]["budget"]["decks"].as_array().unwrap() {
            if !open.contains(&d["slug"].as_str().unwrap()) {
                assert_eq!(d["budget"], 0, "{level}: mazzo bloccato nel piano");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Annulla ultima risposta
// ---------------------------------------------------------------------------

async fn count(t: &TestApp, table: &str) -> i64 {
    let (n,): (i64,) = sqlx::query_as(&format!("SELECT COUNT(*) FROM {table}")).fetch_one(&t.pool).await.unwrap();
    n
}

async fn put_settings(t: &TestApp, patch: Value) {
    let (_, mut s) = t.get("/api/settings").await;
    for (k, v) in patch.as_object().unwrap() {
        s[k] = v.clone();
    }
    let (status, body) = raw_request(&t.app, Method::PUT, "/api/settings", Some(&t.token), Some(s)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

async fn answer_current(t: &TestApp, session: &Value, card_id: &str, rating: i32) -> Value {
    let (status, ans) = t
        .post(
            &format!("/api/sessions/{}/answer", session["id"].as_str().unwrap()),
            json!({"op_id": uuid::Uuid::new_v4().to_string(), "card_id": card_id, "rating": rating, "elapsed_ms": 900}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ans}");
    ans
}

async fn start(t: &TestApp, deck: &str) -> (Value, String, String) {
    let (status, session) = t.post("/api/sessions", json!({"deck_slugs": [deck], "resume": false})).await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let id = session["id"].as_str().unwrap().to_string();
    let card = session["current"]["card_id"].as_str().unwrap().to_string();
    (session, id, card)
}

#[tokio::test]
async fn undo_first_answer_removes_progress_and_history_once() {
    let t = setup().await;
    let (session, id, card) = start(&t, "hiragana").await;
    answer_current(&t, &session, &card, 3).await;
    assert_eq!(count(&t, "card_progress").await, 1);
    assert_eq!(count(&t, "review_history").await, 1);

    let (status, undone) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{undone}");
    assert_eq!(undone["answered"], 0);
    assert_eq!(undone["current"]["card_id"], card.as_str());
    assert_eq!(undone["remaining"], session["remaining"]);
    assert_eq!(undone["state"]["results"].as_array().unwrap().len(), 0);
    assert_eq!(count(&t, "card_progress").await, 0);
    assert_eq!(count(&t, "review_history").await, 0);

    // Un solo livello: il secondo «Annulla» viene rifiutato.
    let (status, _) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Si può rispondere di nuovo, con un'altra valutazione.
    let again = answer_current(&t, &undone, &card, 4).await;
    assert_eq!(again["session"]["answered"], 1);
}

#[tokio::test]
async fn undo_restores_the_previous_progress_values() {
    let t = setup().await;
    let (session, _, card) = start(&t, "hiragana").await;
    let first = answer_current(&t, &session, &card, 3).await;
    t.post(&format!("/api/sessions/{}/finish", session["id"].as_str().unwrap()), json!({})).await;

    // Rende la carta scaduta e la ripassa sbagliando.
    sqlx::query("UPDATE card_progress SET due_at = 1").execute(&t.pool).await.unwrap();
    let (second, id, current) = start(&t, "hiragana").await;
    assert_eq!(current, card, "la ripetizione scaduta viene prima delle nuove");
    answer_current(&t, &second, &card, 1).await;

    let (status, _) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::OK);
    let (state, stability, lapses, reviews): (String, f64, i64, i64) =
        sqlx::query_as("SELECT state, stability, lapses, review_count FROM card_progress")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(state, first["progress"]["state"].as_str().unwrap());
    assert!((stability - first["progress"]["stability"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(lapses, 0);
    assert_eq!(reviews, 1);
    assert_eq!(count(&t, "review_history").await, 1);
}

#[tokio::test]
async fn undo_works_on_the_last_card_but_not_after_closing_the_session() {
    let t = setup().await;
    put_settings(&t, json!({"new_cards_per_day": {"hiragana": 1, "katakana": 1, "vocabolario": 1, "grammatica": 1}})).await;
    let (session, id, card) = start(&t, "hiragana").await;
    let ans = answer_current(&t, &session, &card, 3).await;
    assert_eq!(ans["finished"], true);

    let (status, undone) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{undone}");
    assert_eq!(undone["status"], "active");
    assert!(undone["ended_at"].is_null());

    answer_current(&t, &undone, &card, 3).await;
    t.post(&format!("/api/sessions/{id}/finish"), json!({})).await;
    let (status, _) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(count(&t, "review_history").await, 1);
}

#[tokio::test]
async fn undo_restores_budget_and_deletes_the_writing_attempt() {
    let t = setup().await;
    put_settings(&t, json!({"skip_prerequisites": true, "vocab_direction_mode": "it_jp", "writing_enabled": true})).await;
    let (session, id, card) = start(&t, "vocabolario").await;
    let (status, ans) = t
        .post(
            &format!("/api/sessions/{id}/answer"),
            json!({"op_id": uuid::Uuid::new_v4().to_string(), "card_id": card, "rating": 3, "elapsed_ms": 900, "writing_input": "xxxxx"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{ans}");
    assert_eq!(count(&t, "writing_attempts").await, 1);

    let (_, undone) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(count(&t, "writing_attempts").await, 0);
    assert_eq!(undone["state"]["new_used"], session["state"]["new_used"]);
}

#[tokio::test]
async fn undo_is_refused_when_the_card_changed_elsewhere_or_belongs_to_someone_else() {
    let t = setup().await;
    let (session, id, card) = start(&t, "hiragana").await;
    answer_current(&t, &session, &card, 3).await;

    let (_, other) = raw_request(&t.app, Method::POST, "/api/auth/guest", None, Some(json!({}))).await;
    let (status, _) = raw_request(&t.app, Method::POST, &format!("/api/sessions/{id}/undo"), other["token"].as_str(), Some(json!({}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = raw_request(&t.app, Method::POST, &format!("/api/sessions/{id}/undo"), None, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    sqlx::query("UPDATE card_progress SET version = version + 1").execute(&t.pool).await.unwrap();
    let (status, err) = t.post(&format!("/api/sessions/{id}/undo"), json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{err}");
    assert_eq!(count(&t, "review_history").await, 1);
}

#[tokio::test]
async fn registering_from_a_guest_keeps_progress_and_revokes_the_guest_token() {
    let t = setup().await;
    let (session, _, card) = start(&t, "hiragana").await;
    answer_current(&t, &session, &card, 3).await;
    let (_, me) = t.get("/api/auth/me").await;

    let (status, body) = t.post("/api/auth/register", json!({"email": "aki@example.test", "password": "password123"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["id"], me["user"]["id"]);
    let token = body["token"].as_str().unwrap();
    let (_, boot) = raw_request(&t.app, Method::GET, "/api/bootstrap", Some(token), None).await;
    assert_eq!(boot["progress"].as_array().unwrap().len(), 1);
    assert_eq!(boot["user"]["email"], "aki@example.test");

    let (status, _) = t.get("/api/bootstrap").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "il vecchio token ospite non vale più");

    // Da un account già registrato, «registra» crea un utente distinto senza toccare il primo.
    let (status, other) = raw_request(&t.app, Method::POST, "/api/auth/register", Some(token), Some(json!({"email": "due@example.test", "password": "password123"}))).await;
    assert_eq!(status, StatusCode::OK, "{other}");
    assert_ne!(other["user"]["id"], me["user"]["id"]);
}
