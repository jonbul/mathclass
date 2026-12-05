use crate::{
    auth::CurrentUser,
    error::{ApiJson, AppError, AppResult},
    game,
    l10n::is_valid_locale,
    models::{User, UserEnvelope, USER_COLUMNS},
    state::AppState,
};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct UpdateMeReq {
    locale: Option<String>,
}

pub async fn update_me(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<UpdateMeReq>,
) -> AppResult<Json<UserEnvelope>> {
    let mut user = user;
    if let Some(locale) = req.locale {
        let locale = locale.trim();
        if !is_valid_locale(locale) {
            return Err(AppError::validation("locale must be one of en, es, eu"));
        }
        user = sqlx::query_as::<_, User>(&format!(
            "UPDATE users SET locale = $1 WHERE id = $2 RETURNING {USER_COLUMNS}"
        ))
        .bind(locale)
        .bind(user.id)
        .fetch_one(&st.pool)
        .await?;
    }
    Ok(Json(UserEnvelope::from(&user)))
}

#[derive(Serialize)]
pub struct StatsOut {
    xp: i64,
    level: i64,
    streak_days: i32,
    stars_total: i64,
    skills_completed: i64,
    sessions_played: i64,
    accuracy: f64,
}

pub async fn stats(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<StatsOut>> {
    let (stars_total, skills_completed): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(stars), 0)::BIGINT, COUNT(*) FILTER (WHERE stars >= 1)
         FROM skill_progress WHERE user_id = $1",
    )
    .bind(user.id)
    .fetch_one(&st.pool)
    .await?;
    let sessions_played: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM practice_sessions WHERE user_id = $1 AND finished_at IS NOT NULL",
    )
    .bind(user.id)
    .fetch_one(&st.pool)
    .await?;
    let (answered, correct): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE q.correct)
         FROM session_questions q JOIN practice_sessions s ON s.id = q.session_id
         WHERE s.user_id = $1 AND q.user_answer IS NOT NULL",
    )
    .bind(user.id)
    .fetch_one(&st.pool)
    .await?;
    let accuracy = if answered > 0 {
        correct as f64 / answered as f64
    } else {
        0.0
    };
    Ok(Json(StatsOut {
        xp: user.xp,
        level: game::level_for_xp(user.xp),
        streak_days: user.current_streak(),
        stars_total,
        skills_completed,
        sessions_played,
        accuracy,
    }))
}
