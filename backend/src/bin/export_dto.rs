//! Esporta lo schema JSON (draft-07) di tutti i DTO dell'API su stdout.
//!
//! Uso: `cargo run --bin export_dto > ../frontend/src/types/dto.schema.json`
//!
//! Ogni tipo viene raccolto con `schemars::schema_for!`; i tipi annidati
//! referenziati con `$ref` vengono uniti sotto `definitions`.

use schemars::{schema_for, JsonSchema};
use serde_json::{json, Map, Value};

fn collect<T: JsonSchema>(definitions: &mut Map<String, Value>) {
    let name = T::schema_name().to_string();
    let mut schema = serde_json::to_value(schema_for!(T)).expect("schema serializzabile");
    if let Some(obj) = schema.as_object_mut() {
        obj.remove("$schema");
        if let Some(inner) = obj.remove("definitions") {
            if let Some(inner_map) = inner.as_object() {
                for (k, v) in inner_map {
                    definitions.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
    }
    definitions.insert(name, schema);
}

macro_rules! collect_all {
    ($defs:expr, [$($t:ty),* $(,)?]) => {
        $( collect::<$t>($defs); )*
    };
}

fn main() {
    let mut definitions = Map::new();
    collect_all!(
        &mut definitions,
        [
            // Common / health
            fudatomo::dto::common::PublicUser,
            fudatomo::dto::common::OkResponse,
            fudatomo::dto::health::HealthResponse,
            // Auth
            fudatomo::dto::auth::RegisterRequest,
            fudatomo::dto::auth::LoginRequest,
            fudatomo::dto::auth::GuestRequest,
            fudatomo::dto::auth::AuthResponse,
            fudatomo::dto::auth::MeResponse,
            // Settings
            fudatomo::dto::settings::PutSettingsRequest,
            fudatomo::dto::settings::SettingsResponse,
            // Onboarding
            fudatomo::dto::onboarding::OnboardingRequest,
            fudatomo::dto::onboarding::OnboardingResponse,
            // Placement
            fudatomo::dto::placement::PlacementSampleQuery,
            fudatomo::dto::placement::PlacementSubmitRequest,
            fudatomo::dto::placement::PlacementAnswer,
            fudatomo::dto::placement::PlacementItem,
            fudatomo::dto::placement::PlacementSampleResponse,
            fudatomo::dto::placement::PlacementDeckResult,
            fudatomo::dto::placement::PlacementSubmitResponse,
            // Plan
            fudatomo::dto::plan::PlanQuery,
            fudatomo::dto::plan::PlanDay,
            fudatomo::dto::plan::PlanResponse,
            // Bootstrap
            fudatomo::dto::bootstrap::DeckCounts,
            fudatomo::dto::bootstrap::DeckSummary,
            fudatomo::dto::bootstrap::PlanInfo,
            fudatomo::dto::bootstrap::BootstrapStats,
            fudatomo::dto::bootstrap::KanaCombinationRow,
            fudatomo::dto::bootstrap::KanaComponentRow,
            fudatomo::dto::bootstrap::BootstrapResponse,
            // Stats
            fudatomo::dto::stats::StatsSummaryDto,
            fudatomo::dto::stats::StreakDto,
            fudatomo::dto::stats::DailyStat,
            fudatomo::dto::stats::DeckStat,
            fudatomo::dto::stats::StagesDto,
            fudatomo::dto::stats::RatingsDto,
            fudatomo::dto::stats::DifficultyBucket,
            fudatomo::dto::stats::AdaptiveMetricDto,
            fudatomo::dto::stats::StatsResponse,
            fudatomo::dto::stats::ProgressOverviewResponse,
            // Review
            fudatomo::dto::review::ReviewInput,
            fudatomo::dto::review::ReviewOutcome,
            // Sessions
            fudatomo::dto::sessions::SessionState,
            fudatomo::dto::sessions::SessionResultSummary,
            fudatomo::dto::sessions::SessionView,
            fudatomo::dto::sessions::CreateSessionRequest,
            fudatomo::dto::sessions::ActiveSessionResponse,
            fudatomo::dto::sessions::AnswerRequest,
            fudatomo::dto::sessions::AnswerSessionSummary,
            fudatomo::dto::sessions::AnswerSession,
            fudatomo::dto::sessions::AnswerResponse,
            // Sync
            fudatomo::dto::sync::SyncOperation,
            fudatomo::dto::sync::SyncOpResult,
            fudatomo::dto::sync::PushRequest,
            fudatomo::dto::sync::PullQuery,
            fudatomo::dto::sync::ChangeLogEntry,
            fudatomo::dto::sync::SyncPushResponse,
            fudatomo::dto::sync::SyncPullResponse,
            fudatomo::dto::sync::SyncConflictDto,
            fudatomo::dto::sync::ConflictsResponse,
            fudatomo::dto::sync::ResolveRequest,
            fudatomo::dto::sync::ResolveResponse,
            // Breaks
            fudatomo::dto::breaks::BreakRequest,
            fudatomo::dto::breaks::BreaksResponse,
            fudatomo::dto::breaks::BreakResponse,
            // Engines
            fudatomo::dto::engines::KanaDiagnoseRequest,
            fudatomo::dto::engines::WritingCheckRequest,
            // Backup
            fudatomo::dto::backup::BackupUser,
            fudatomo::dto::backup::BackupResponse,
            fudatomo::dto::backup::RestoreResponse,
            // Eliminazione dati personali
            fudatomo::dto::data::WipeDataRequest,
            fudatomo::dto::data::WipeDataResponse,
            // Modelli di dominio
            fudatomo::models::Role,
            fudatomo::models::User,
            fudatomo::models::Deck,
            fudatomo::models::Card,
            fudatomo::models::CardProgress,
            fudatomo::models::ReviewHistory,
            fudatomo::models::StudySession,
            fudatomo::models::DailyPlan,
            fudatomo::models::AdaptiveMetric,
            fudatomo::models::ScheduledBreak,
            fudatomo::models::KanaComponent,
            fudatomo::models::KanaCombination,
            fudatomo::models::WritingAttempt,
            fudatomo::models::UserSettings,
            fudatomo::models::NewCardOverrides,
            // Output dei motori
            fudatomo::engines::load::CapacityBand,
            fudatomo::engines::load::EngineDecision,
            fudatomo::engines::load::CapacityResult,
            fudatomo::engines::load::DayMode,
            fudatomo::engines::load::BudgetDeck,
            fudatomo::engines::load::BudgetPlan,
            fudatomo::engines::session::QueueItem,
            fudatomo::engines::writing::WritingErrorType,
            fudatomo::engines::writing::WritingDiff,
            fudatomo::engines::writing::WrongElement,
            fudatomo::engines::writing::WritingResult,
            fudatomo::engines::known_word::KnownWordDecision,
            fudatomo::engines::kana::KanaErrorKind,
            fudatomo::engines::kana::KanaDiagnosis,
            fudatomo::services::content::OnboardingLevel,
            fudatomo::services::content::DeckSeed,
        ]
    );

    let doc = json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "Fudatomo API DTO",
        "definitions": definitions,
    });
    println!("{}", serde_json::to_string_pretty(&doc).expect("JSON valido"));
}
