//! Onboarding: aggiornamento del livello, delle impostazioni e marcatura delle
//! conoscenze dichiarate prima di iniziare (`origin = existing`).

use crate::db::{now_ms, Pool};
use crate::dto::onboarding::{OnboardingRequest, OnboardingResponse};
use crate::error::ApiResult;
use crate::models::{Card, CardProgress, User};
use crate::repositories::{cards, progress, users};
use crate::services::content::OnboardingLevel;
use crate::services::settings::{get_settings, save_settings};

async fn mark_prior_knowledge(
    pool: &Pool,
    user_id: &str,
    cards_list: &[Card],
    level: OnboardingLevel,
    now: i64,
) -> ApiResult<usize> {
    let mark_hira = matches!(
        level,
        OnboardingLevel::KnowsHiragana
            | OnboardingLevel::KnowsBoth
            | OnboardingLevel::KnowsSomeVocab
            | OnboardingLevel::Advanced
    );
    let mark_kata = matches!(
        level,
        OnboardingLevel::KnowsKatakana
            | OnboardingLevel::KnowsBoth
            | OnboardingLevel::KnowsSomeVocab
            | OnboardingLevel::Advanced
    );
    let mark_vocab = matches!(level, OnboardingLevel::Advanced);

    let mut marked = 0usize;
    for card in cards_list {
        let is_hira_base =
            card.kind == "kana" && card.tags == "base" && card.id.starts_with("hiragana-");
        let is_kata_base =
            card.kind == "kana" && card.tags == "base" && card.id.starts_with("katakana-");
        let is_easy_vocab = card.kind == "vocab" && card.difficulty <= 2;
        let should_mark = (mark_hira && is_hira_base)
            || (mark_kata && is_kata_base)
            || (mark_vocab && is_easy_vocab);
        if !should_mark {
            continue;
        }
        let directions: Vec<&str> = if card.kind == "vocab" {
            vec!["jp_it", "it_jp"]
        } else {
            vec!["default"]
        };
        for dir in directions {
            if progress::find_by_user_card_direction(pool, user_id, &card.id, dir)
                .await?
                .is_some()
            {
                continue;
            }
            // Conoscenza dichiarata prima di Fudatomo: origin = existing, non conta
            // come nuovo contenuto appreso, ma è programmata per una verifica futura.
            let stability = 10.0;
            let due = now + 7 * 86_400_000;
            let row = CardProgress {
                id: uuid::Uuid::new_v4().to_string(),
                user_id: user_id.to_string(),
                card_id: card.id.clone(),
                direction: dir.to_string(),
                state: "review".to_string(),
                due_at: Some(due),
                stability,
                difficulty: 5.0,
                elapsed_days: 0.0,
                scheduled_days: 7.0,
                reps: 1,
                lapses: 0,
                review_count: 0,
                last_review_at: None,
                avg_response_ms: 0,
                known_before: 1,
                origin: "existing".to_string(),
                version: 1,
                updated_at: now,
            };
            progress::insert(pool, &row).await?;
            marked += 1;
        }
    }
    Ok(marked)
}

pub async fn onboarding(
    pool: &Pool,
    user: &User,
    req: &OnboardingRequest,
) -> ApiResult<OnboardingResponse> {
    let user_id = &user.id;
    let now = now_ms();
    let mut settings = get_settings(pool, user_id).await?;

    let level_str = match req.level.as_deref() {
        Some(
            l @ ("knows_hiragana" | "knows_katakana" | "knows_both" | "knows_some_vocab"
            | "advanced"),
        ) => l.to_string(),
        Some("absolute_beginner") => "absolute_beginner".to_string(),
        _ => user.onboarding_level.clone(),
    };

    if let Some(name) = &req.display_name {
        let name: String = name.trim().chars().take(60).collect();
        if !name.is_empty() {
            users::update_display_name(pool, user_id, &name).await?;
        }
    }
    if let Some(mt) = &req.mother_tongue {
        settings.mother_tongue = mt.clone();
    }
    if let Some(m) = &req.vocab_direction_mode {
        settings.vocab_direction_mode = m.clone();
    }
    if let Some(share) = req.vocab_jp_it_share {
        settings.vocab_jp_it_share = share;
    }
    if let Some(w) = req.writing_enabled {
        settings.writing_enabled = w;
    }
    if let Some(m) = req.daily_minutes {
        settings.daily_minutes = m;
    }
    if let Some(a) = req.adaptive_enabled {
        settings.adaptive_enabled = a;
    }
    if let Some(n) = req.new_cards_per_day.clone() {
        settings.new_cards_per_day = n;
    }
    let level_enum = OnboardingLevel::from_str(&level_str);
    settings.skip_prerequisites = req
        .skip_prerequisites
        .unwrap_or(settings.skip_prerequisites || level_enum.implies_prerequisites());
    settings = settings.sanitized();

    users::update_onboarding(pool, user_id, &level_str, &settings.mother_tongue, now).await?;
    save_settings(pool, user_id, &settings).await?;

    // Conoscenze dichiarate prima dell'iscrizione.
    let all_cards = cards::list_all(pool).await?;
    let marked = mark_prior_knowledge(pool, user_id, &all_cards, level_enum, now).await?;

    Ok(OnboardingResponse {
        ok: true,
        level: level_str,
        marked_prior_knowledge: marked,
        skip_prerequisites: settings.skip_prerequisites,
        settings,
    })
}
