//! Sincronizzazione offline/online: elaborazione idempotente delle operazioni
//! provenienti dai dispositivi, versionamento, conflitti e pull incrementale.
//!
//! Ogni operazione ha un `id` univoco (UUID generato dal client). Se lo stesso id
//! viene riinviato, viene restituito l'esito già memorizzato senza applicare di
//! nuovo l'operazione: nessuna revisione duplicata.

use crate::db::{now_ms, Pool};
use crate::dto::sync::{
    ChangeLogEntry, ConflictsResponse, PullQuery, PushRequest, ResolveResponse, SyncConflictDto,
    SyncOpResult, SyncOperation, SyncPullResponse, SyncPushResponse,
};
use crate::dto::review::ReviewInput;
use crate::dto::Validate;
use crate::error::{ApiError, ApiResult};
use crate::models::{ScheduledBreak, StudySession, UserSettings, WritingAttempt};
use crate::repositories::{
    breaks, change_log, sessions, settings, sync_conflicts, sync_operations, writing_attempts,
};
use crate::services::review::apply_review;
use crate::services::settings::{get_settings, save_settings};
use serde_json::{json, Value};

pub async fn record_conflict(
    pool: &Pool,
    user_id: &str,
    entity_type: &str,
    entity_id: &str,
    local_version: i64,
    remote_version: i64,
    resolution: &str,
    details: Value,
) -> ApiResult<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_ms();
    sync_conflicts::insert(
        pool,
        &id,
        user_id,
        entity_type,
        entity_id,
        local_version,
        remote_version,
        resolution,
        &details.to_string(),
        now,
    )
    .await?;
    Ok(id)
}

async fn log_change(
    pool: &Pool,
    user_id: &str,
    entity_type: &str,
    entity_id: &str,
    version: i64,
    operation: &str,
    device_id: &str,
) -> ApiResult<()> {
    change_log::insert(
        pool,
        &uuid::Uuid::new_v4().to_string(),
        user_id,
        entity_type,
        entity_id,
        version,
        operation,
        now_ms(),
        device_id,
    )
    .await
}

/// Elabora una singola operazione in modo idempotente.
pub async fn process_operation(
    pool: &Pool,
    user_id: &str,
    op: &SyncOperation,
) -> ApiResult<SyncOpResult> {
    op.validate()?;

    // Già elaborata? Restituisci l'esito memorizzato.
    if let Some((result_json, entity_type, entity_id)) =
        sync_operations::find_result(pool, &op.id).await?
    {
        let result: Value = serde_json::from_str(&result_json).unwrap_or(Value::Null);
        let conflict = result
            .get("conflict")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        return Ok(SyncOpResult {
            op_id: op.id.clone(),
            entity_type,
            entity_id,
            applied: false,
            duplicate: true,
            conflict,
            result,
        });
    }

    let mut conflict = false;
    let result: Value = match (op.entity_type.as_str(), op.op_type.as_str()) {
        ("review", "review.create") => {
            let p = &op.payload;
            let card_id = p
                .get("card_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ApiError::bad_request("payload.card_id mancante"))?;
            let rating = p
                .get("rating")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| ApiError::bad_request("payload.rating mancante"))?
                as i32;
            let input = ReviewInput {
                op_id: Some(op.id.clone()),
                card_id: card_id.to_string(),
                direction: p
                    .get("direction")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                rating,
                elapsed_ms: p.get("elapsed_ms").and_then(|v| v.as_i64()).unwrap_or(0),
                reviewed_at: p
                    .get("reviewed_at")
                    .and_then(|v| v.as_i64())
                    .or(Some(op.client_timestamp)),
                session_id: p
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                device_id: Some(op.device_id.clone()),
                was_early: p
                    .get("was_early")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                free_mode: p
                    .get("free_mode")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                base_version: op
                    .base_version
                    .or_else(|| p.get("base_version").and_then(|v| v.as_i64())),
                writing_input: p
                    .get("writing_input")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            };
            let outcome = apply_review(pool, user_id, &input).await?;
            conflict = outcome.conflict;
            if conflict {
                let remote_version = outcome.progress_version - 1;
                record_conflict(
                    pool,
                    user_id,
                    "card_progress",
                    &format!("{}:{}", outcome.card_id, outcome.direction),
                    input.base_version.unwrap_or(0),
                    remote_version.max(0),
                    "rebase_review",
                    json!({
                        "reason": "La carta era stata modificata su un altro dispositivo: la revisione è stata applicata sulla versione più recente e lo storico è preservato.",
                        "card_id": outcome.card_id,
                        "direction": outcome.direction,
                        "history_id": outcome.history_id,
                    }),
                )
                .await?;
            }
            serde_json::to_value(&outcome)?
        }
        ("settings", "settings.update") => {
            let current = get_settings(pool, user_id).await?;
            let stored = settings::get_json_version_updated(pool, user_id).await?;
            let (current_version, remote_updated_at) =
                stored.map(|(_, v, u)| (v, u)).unwrap_or((0, 0));
            let incoming: UserSettings = serde_json::from_value(
                op.payload
                    .get("settings")
                    .cloned()
                    .unwrap_or_else(|| op.payload.clone()),
            )
            .unwrap_or_else(|_| current.clone());
            let incoming_ts = op
                .payload
                .get("updated_at")
                .and_then(|v| v.as_i64())
                .unwrap_or(op.client_timestamp);
            if incoming_ts >= remote_updated_at || op.base_version == Some(current_version) {
                let version = save_settings(pool, user_id, &incoming).await?;
                log_change(
                    pool,
                    user_id,
                    "user_settings",
                    user_id,
                    version,
                    "update",
                    &op.device_id,
                )
                .await?;
                json!({"settings": incoming, "version": version, "conflict": false})
            } else {
                conflict = true;
                record_conflict(
                    pool,
                    user_id,
                    "user_settings",
                    user_id,
                    op.base_version.unwrap_or(current_version),
                    current_version,
                    "server_wins",
                    json!({"reason": "Impostazioni più recenti presenti sul server", "client_timestamp": incoming_ts, "server_updated_at": remote_updated_at}),
                )
                .await?;
                json!({"settings": current, "version": current_version, "conflict": true})
            }
        }
        ("session", "session.upsert") => {
            let p = &op.payload;
            let existing_session =
                sessions::find_version_status(pool, &op.entity_id, user_id).await?;
            let incoming_version = op
                .base_version
                .or_else(|| p.get("version").and_then(|v| v.as_i64()))
                .unwrap_or(1);
            let kind = p.get("kind").and_then(|v| v.as_str()).unwrap_or("single");
            let deck_ids = p
                .get("deck_ids")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "[]".into());
            let status = p
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("paused");
            let plan = p
                .get("plan")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "{}".into());
            let state = p
                .get("state")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "{}".into());
            let ended_at = p.get("ended_at").and_then(|v| v.as_i64());
            match existing_session {
                Some((remote_version, _status)) if incoming_version < remote_version => {
                    conflict = true;
                    record_conflict(
                        pool,
                        user_id,
                        "study_sessions",
                        &op.entity_id,
                        incoming_version,
                        remote_version,
                        "server_wins",
                        json!({"reason": "Sessione più recente presente sul server"}),
                    )
                    .await?;
                    json!({"synced": false, "conflict": true, "remote_version": remote_version})
                }
                Some((remote_version, _)) => {
                    let now = now_ms();
                    sessions::upsert_update(
                        pool,
                        &op.entity_id,
                        user_id,
                        kind,
                        &deck_ids,
                        status,
                        &plan,
                        &state,
                        ended_at,
                        now,
                        remote_version + 1,
                    )
                    .await?;
                    log_change(
                        pool,
                        user_id,
                        "study_sessions",
                        &op.entity_id,
                        remote_version + 1,
                        "update",
                        &op.device_id,
                    )
                    .await?;
                    json!({"synced": true, "conflict": false, "version": remote_version + 1})
                }
                None => {
                    let row = StudySession {
                        id: op.entity_id.clone(),
                        user_id: user_id.to_string(),
                        kind: kind.to_string(),
                        deck_ids,
                        status: status.to_string(),
                        plan,
                        state,
                        started_at: p
                            .get("started_at")
                            .and_then(|v| v.as_i64())
                            .unwrap_or_else(now_ms),
                        ended_at,
                        updated_at: now_ms(),
                        version: 1,
                        device_id: Some(op.device_id.clone()),
                    };
                    sessions::insert(pool, &row).await?;
                    log_change(
                        pool,
                        user_id,
                        "study_sessions",
                        &op.entity_id,
                        1,
                        "create",
                        &op.device_id,
                    )
                    .await?;
                    json!({"synced": true, "conflict": false, "version": 1})
                }
            }
        }
        ("writing", "writing.create") => {
            let p = &op.payload;
            if !writing_attempts::exists(pool, &op.id).await? {
                let row = WritingAttempt {
                    id: op.id.clone(),
                    user_id: user_id.to_string(),
                    card_id: p
                        .get("card_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    direction: p
                        .get("direction")
                        .and_then(|v| v.as_str())
                        .unwrap_or("it_jp")
                        .to_string(),
                    input: p
                        .get("input")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    expected: p
                        .get("expected")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    is_correct: p
                        .get("is_correct")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false) as i64,
                    error_types: p
                        .get("error_types")
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "[]".into()),
                    diff: p
                        .get("diff")
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "{}".into()),
                    created_at: p
                        .get("created_at")
                        .and_then(|v| v.as_i64())
                        .unwrap_or_else(now_ms),
                };
                writing_attempts::insert(pool, &row).await?;
            }
            json!({"stored": true})
        }
        ("break", "break.create") => {
            let p = &op.payload;
            if !breaks::exists(pool, &op.entity_id).await? {
                let row = ScheduledBreak {
                    id: op.entity_id.clone(),
                    user_id: user_id.to_string(),
                    starts_on: p
                        .get("starts_on")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    ends_on: p
                        .get("ends_on")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    kind: p
                        .get("kind")
                        .and_then(|v| v.as_str())
                        .unwrap_or("light_day")
                        .to_string(),
                    note: p
                        .get("note")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    created_at: now_ms(),
                };
                breaks::insert(pool, &row).await?;
                change_log::insert(
                    pool,
                    &uuid::Uuid::new_v4().to_string(),
                    user_id,
                    "scheduled_breaks",
                    &op.entity_id,
                    1,
                    "create",
                    now_ms(),
                    &op.device_id,
                )
                .await?;
            }
            json!({"stored": true})
        }
        ("break", "break.delete") => {
            breaks::delete(pool, &op.entity_id, user_id).await?;
            log_change(
                pool,
                user_id,
                "scheduled_breaks",
                &op.entity_id,
                1,
                "delete",
                &op.device_id,
            )
            .await?;
            json!({"deleted": true})
        }
        (entity, op_type) => {
            return Err(ApiError::bad_request(format!(
                "Operazione non supportata: {entity}/{op_type}"
            )))
        }
    };

    let now = now_ms();
    let result_str = result.to_string();
    let inserted = sync_operations::insert(
        pool,
        &op.id,
        user_id,
        &op.device_id,
        &op.entity_type,
        &op.entity_id,
        &op.op_type,
        &op.payload.to_string(),
        op.client_timestamp,
        now,
        &result_str,
    )
    .await;

    if let Err(e) = inserted {
        // Possibile elaborazione concorrente dello stesso id: rileggi l'esito.
        if let Some(r) = sync_operations::find_result_only(pool, &op.id).await? {
            return Ok(SyncOpResult {
                op_id: op.id.clone(),
                entity_type: op.entity_type.clone(),
                entity_id: op.entity_id.clone(),
                applied: false,
                duplicate: true,
                conflict,
                result: serde_json::from_str(&r).unwrap_or(Value::Null),
            });
        }
        return Err(e.into());
    }

    Ok(SyncOpResult {
        op_id: op.id.clone(),
        entity_type: op.entity_type.clone(),
        entity_id: op.entity_id.clone(),
        applied: true,
        duplicate: false,
        conflict,
        result,
    })
}

/// Applica un batch di operazioni; un'operazione non valida non blocca le altre.
pub async fn push(
    pool: &Pool,
    user_id: &str,
    req: &PushRequest,
) -> ApiResult<SyncPushResponse> {
    if req.operations.len() > crate::dto::MAX_SYNC_BATCH {
        return Err(ApiError::bad_request(
            "Troppe operazioni in una sola richiesta (massimo 500)",
        ));
    }
    let mut results = Vec::with_capacity(req.operations.len());
    let mut applied = 0usize;
    let mut duplicates = 0usize;
    let mut conflicts = 0usize;
    for mut op in req.operations.clone() {
        if op.device_id.is_empty() {
            op.device_id = req.device_id.clone();
        }
        match process_operation(pool, user_id, &op).await {
            Ok(res) => {
                if res.applied {
                    applied += 1;
                }
                if res.duplicate {
                    duplicates += 1;
                }
                if res.conflict {
                    conflicts += 1;
                }
                results.push(res);
            }
            Err(e) => {
                // Un'operazione non valida non blocca le altre: viene riportata l'eccezione.
                results.push(SyncOpResult {
                    op_id: op.id.clone(),
                    entity_type: op.entity_type.clone(),
                    entity_id: op.entity_id.clone(),
                    applied: false,
                    duplicate: false,
                    conflict: false,
                    result: json!({"error": e.to_string(), "code": e.code()}),
                });
            }
        }
    }
    Ok(SyncPushResponse {
        results,
        applied,
        duplicates,
        conflicts,
        server_time: now_ms(),
    })
}

pub async fn pull(pool: &Pool, user_id: &str, q: &PullQuery) -> ApiResult<SyncPullResponse> {
    let limit = q.limit.clamp(1, 1000);
    let rows = change_log::list_since(pool, user_id, q.since, limit).await?;
    let next_since = rows.last().map(|r| r.5).unwrap_or(q.since);
    let changes: Vec<ChangeLogEntry> = rows
        .into_iter()
        .map(
            |(id, entity_type, entity_id, version, operation, changed_at)| ChangeLogEntry {
                id,
                entity_type,
                entity_id,
                version,
                operation,
                changed_at,
            },
        )
        .collect();
    let has_more = changes.len() as i64 >= limit;
    Ok(SyncPullResponse {
        changes,
        server_time: now_ms(),
        next_since,
        has_more,
    })
}

pub async fn conflicts(pool: &Pool, user_id: &str) -> ApiResult<ConflictsResponse> {
    let rows = sync_conflicts::list_by_user(pool, user_id).await?;
    let conflicts: Vec<SyncConflictDto> = rows
        .into_iter()
        .map(
            |(
                id,
                entity_type,
                entity_id,
                local_version,
                remote_version,
                resolution,
                details,
                created_at,
                resolved_at,
            )| SyncConflictDto {
                id,
                entity_type,
                entity_id,
                local_version,
                remote_version,
                resolution,
                details: serde_json::from_str::<Value>(&details).unwrap_or(Value::Null),
                created_at,
                resolved_at,
            },
        )
        .collect();
    Ok(ConflictsResponse { conflicts })
}

pub async fn resolve_conflict(
    pool: &Pool,
    user_id: &str,
    id: &str,
    resolution: &str,
) -> ApiResult<ResolveResponse> {
    let affected = sync_conflicts::resolve(pool, id, user_id, resolution, now_ms()).await?;
    if affected == 0 {
        return Err(ApiError::not_found("Conflitto non trovato"));
    }
    Ok(ResolveResponse {
        ok: true,
        resolution: resolution.to_string(),
    })
}
