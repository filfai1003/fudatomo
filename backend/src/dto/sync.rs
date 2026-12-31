use crate::dto::{validate_max_len, Validate, MAX_SYNC_BATCH};
use crate::error::{ApiError, ApiResult};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SyncOperation {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub op_type: String,
    #[serde(default)]
    pub payload: Value,
    #[serde(default)]
    pub client_timestamp: i64,
    pub base_version: Option<i64>,
    #[serde(default)]
    pub device_id: String,
}

impl Validate for SyncOperation {
    fn validate(&self) -> ApiResult<()> {
        if self.id.is_empty() || self.id.len() > 100 {
            return Err(ApiError::bad_request("id operazione non valido"));
        }
        if self.entity_type.is_empty() || self.op_type.is_empty() {
            return Err(ApiError::bad_request("entity_type e op_type sono obbligatori"));
        }
        validate_max_len("entity_id", &self.entity_id, 200)?;
        validate_max_len("device_id", &self.device_id, 100)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SyncOpResult {
    pub op_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub applied: bool,
    pub duplicate: bool,
    pub conflict: bool,
    pub result: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PushRequest {
    #[serde(default)]
    pub device_id: String,
    pub operations: Vec<SyncOperation>,
}

impl Validate for PushRequest {
    fn validate(&self) -> ApiResult<()> {
        // Limite di batch a livello di richiesta; le singole operazioni vengono
        // validate nel servizio così un'operazione errata non blocca il batch.
        if self.operations.len() > MAX_SYNC_BATCH {
            return Err(ApiError::bad_request(
                "Troppe operazioni in una sola richiesta (massimo 500)",
            ));
        }
        validate_max_len("device_id", &self.device_id, 100)?;
        Ok(())
    }
}

fn default_limit() -> i64 {
    500
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PullQuery {
    #[serde(default)]
    pub since: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

impl Validate for PullQuery {
    fn validate(&self) -> ApiResult<()> {
        // `limit` viene limitato nell'intervallo 1..=1000 dal servizio.
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ChangeLogEntry {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub version: i64,
    pub operation: String,
    pub changed_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SyncPushResponse {
    pub results: Vec<SyncOpResult>,
    pub applied: usize,
    pub duplicates: usize,
    pub conflicts: usize,
    pub server_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SyncPullResponse {
    pub changes: Vec<ChangeLogEntry>,
    pub server_time: i64,
    pub next_since: i64,
    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SyncConflictDto {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub local_version: i64,
    pub remote_version: i64,
    pub resolution: String,
    pub details: Value,
    pub created_at: i64,
    pub resolved_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ConflictsResponse {
    pub conflicts: Vec<SyncConflictDto>,
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct ResolveRequest {
    pub resolution: String,
}

impl Validate for ResolveRequest {
    fn validate(&self) -> ApiResult<()> {
        if !matches!(
            self.resolution.as_str(),
            "keep_server" | "keep_local" | "rebase_review" | "merged"
        ) {
            return Err(ApiError::bad_request("Risoluzione non valida"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ResolveResponse {
    pub ok: bool,
    pub resolution: String,
}
