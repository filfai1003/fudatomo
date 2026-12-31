//! Bootstrap: stato applicativo completo per il client (utente, impostazioni,
//! mazzi, carte, progressi, piano, statistiche, kana e pause).

use crate::db::{date_from_ms, now_ms, Pool};
use crate::dto::bootstrap::{
    BootstrapResponse, BootstrapStats, KanaCombinationRow, KanaComponentRow, PlanInfo,
};
use crate::dto::common::PublicUser;
use crate::error::ApiResult;
use crate::models::User;
use crate::repositories::{breaks, kana, sessions};
use crate::services::deck::compute_deck_summaries;
use crate::services::session::session_view;
use crate::services::settings::get_settings;
use crate::services::stats::{compute_plan_for_today, compute_stats, new_used_today};

pub async fn bootstrap(pool: &Pool, user: &User) -> ApiResult<BootstrapResponse> {
    let user_id = &user.id;
    let now = now_ms();
    let settings = get_settings(pool, user_id).await?;
    let decks = compute_deck_summaries(
        pool,
        user_id,
        &settings,
        &user.onboarding_level,
        now,
    )
    .await?;
    let cards = crate::repositories::cards::list_all(pool).await?;
    let progress = crate::repositories::progress::list_by_user(pool, user_id).await?;
    let (capacity, budget, day_mode) =
        compute_plan_for_today(pool, user_id, &settings, now).await?;
    let stats = compute_stats(pool, user_id, now).await?;
    let used_today = new_used_today(pool, user_id, now).await?;
    let active = sessions::find_active(pool, user_id).await?;
    let breaks = breaks::list_by_user(pool, user_id).await?;
    let combos = kana::combinations_full(pool).await?;
    let components = kana::components_bootstrap(pool).await?;

    let combo_json: Vec<KanaCombinationRow> = combos
        .into_iter()
        .map(
            |(id, script, base, small, result, romaji, card_id, sort_order)| KanaCombinationRow {
                id,
                script,
                base_component_id: base,
                small_component_id: small,
                result,
                romaji,
                card_id,
                sort_order,
            },
        )
        .collect();
    let comp_json: Vec<KanaComponentRow> = components
        .into_iter()
        .map(|(id, script, ch, romaji, kind, card_id, unlocked)| KanaComponentRow {
            id,
            script,
            char: ch,
            romaji,
            kind,
            card_id,
            unlocked_by_default: unlocked,
        })
        .collect();

    let explanations = capacity.explanations.clone();
    let decisions = budget.decisions.clone();
    let band = capacity.band.key().to_string();
    let band_label = capacity.band.label_it().to_string();
    Ok(BootstrapResponse {
        server_time: now,
        user: PublicUser::from(user),
        settings: settings.clone(),
        decks,
        cards,
        progress,
        active_session: active.as_ref().map(session_view),
        plan: PlanInfo {
            date: date_from_ms(now),
            band,
            band_label,
            capacity,
            budget,
            day_mode: format!("{:?}", day_mode).to_lowercase(),
            new_used_today: used_today,
            explanations,
            decisions,
        },
        stats: BootstrapStats {
            total_reviews: stats.total_reviews,
            accuracy: stats.accuracy,
            retention: stats.retention,
            avg_response_ms: stats.avg_response_ms,
            avg_stability: stats.avg_stability,
            matured_ratio: stats.matured_ratio,
            reviews_today: stats.reviews_today,
            due_today: stats.due_today,
            overdue: stats.overdue,
            new_learned: stats.new_learned,
            known_existing: stats.known_existing,
            active_days_7: stats.active_days_7,
            active_days_14: stats.active_days_14,
        },
        kana_combinations: combo_json,
        kana_components: comp_json,
        breaks,
    })
}
