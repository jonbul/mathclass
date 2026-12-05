use crate::{
    auth::CurrentUser,
    error::{ApiJson, AppError, AppResult},
    game,
    l10n::{is_valid_locale, LOCALE_ERROR},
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
        let locale = patch_locale(&locale)?;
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

/// Locale from `PATCH /api/me`: trimmed and one of `LOCALES` (blank is rejected).
fn patch_locale(locale: &str) -> AppResult<&str> {
    let locale = locale.trim();
    if is_valid_locale(locale) {
        Ok(locale)
    } else {
        Err(AppError::validation(LOCALE_ERROR))
    }
}

/// Finished sessions with at least one answered question (empty sessions don't count).
const SESSIONS_PLAYED_SQL: &str = "SELECT COUNT(*) FROM practice_sessions s
     WHERE s.user_id = $1 AND s.finished_at IS NOT NULL
       AND EXISTS (SELECT 1 FROM session_questions q
                   WHERE q.session_id = s.id AND q.user_answer IS NOT NULL)";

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
    let sessions_played: i64 = sqlx::query_scalar(SESSIONS_PLAYED_SQL)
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

#[cfg(test)]
mod tests {
    use super::{patch_locale, SESSIONS_PLAYED_SQL};

    #[test]
    fn patch_locales() {
        for l in ["en", "es", "eu", "ca", "gl"] {
            assert_eq!(patch_locale(l).unwrap(), l);
        }
        assert_eq!(patch_locale(" gl\n").unwrap(), "gl");
        for l in ["", "fr", "ca-ES", "GL"] {
            assert!(patch_locale(l).is_err(), "{l:?}");
        }
    }

    #[test]
    fn sessions_played_ignores_empty_sessions() {
        let sql = SESSIONS_PLAYED_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.contains("finished_at IS NOT NULL"));
        assert!(sql.contains("q.user_answer IS NOT NULL"), "{sql}");
    }
}
