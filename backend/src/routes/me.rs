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
    /// Must be a JSON boolean (strings/numbers are rejected by serde → 400 validation_error).
    show_on_leaderboard: Option<bool>,
    /// `system` | `light` | `dark` (since cycle 9).
    theme: Option<String>,
}

pub const THEMES: [&str; 3] = ["system", "light", "dark"];
pub const THEME_ERROR: &str = "theme must be one of: system, light, dark";

/// `UPDATE` for `PATCH /api/me`: only the given fields change (COALESCE keeps the others).
const UPDATE_ME_SQL: &str = "UPDATE users
     SET locale = COALESCE($1, locale),
         show_on_leaderboard = COALESCE($2, show_on_leaderboard),
         theme = COALESCE($3, theme)
     WHERE id = $4";

pub async fn update_me(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<UpdateMeReq>,
) -> AppResult<Json<UserEnvelope>> {
    let mut user = user;
    let locale = req.locale.as_deref().map(patch_locale).transpose()?;
    let theme = req.theme.as_deref().map(patch_theme).transpose()?;
    if locale.is_some() || req.show_on_leaderboard.is_some() || theme.is_some() {
        user = sqlx::query_as::<_, User>(&format!("{UPDATE_ME_SQL} RETURNING {USER_COLUMNS}"))
            .bind(locale)
            .bind(req.show_on_leaderboard)
            .bind(theme)
            .bind(user.id)
            .fetch_one(&st.pool)
            .await?;
    }
    Ok(Json(UserEnvelope::load(&st.pool, &user).await?))
}

/// Locale from `PATCH /api/me`: exactly one of `LOCALES` (no trimming).
fn patch_locale(locale: &str) -> AppResult<&str> {
    if is_valid_locale(locale) {
        Ok(locale)
    } else {
        Err(AppError::validation(LOCALE_ERROR))
    }
}

/// Theme from `PATCH /api/me`: exactly one of `THEMES` (no trimming, case-sensitive).
fn patch_theme(theme: &str) -> AppResult<&str> {
    if THEMES.contains(&theme) {
        Ok(theme)
    } else {
        Err(AppError::validation(THEME_ERROR))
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
    use super::{
        patch_locale, patch_theme, UpdateMeReq, SESSIONS_PLAYED_SQL, THEME_ERROR, UPDATE_ME_SQL,
    };
    use crate::error::AppError;

    fn parse(s: &str) -> Result<UpdateMeReq, serde_json::Error> {
        serde_json::from_str(s)
    }

    #[test]
    fn patch_show_on_leaderboard_must_be_boolean() {
        let r = parse(r#"{"show_on_leaderboard": false}"#).unwrap();
        assert_eq!(r.show_on_leaderboard, Some(false));
        assert!(r.locale.is_none());
        let r = parse(r#"{"show_on_leaderboard": true, "locale": "gl"}"#).unwrap();
        assert_eq!(
            (r.show_on_leaderboard, r.locale.as_deref()),
            (Some(true), Some("gl"))
        );
        assert_eq!(
            parse(r#"{"show_on_leaderboard": null}"#)
                .unwrap()
                .show_on_leaderboard,
            None
        );
        assert_eq!(parse("{}").unwrap().show_on_leaderboard, None);
        for bad in [
            r#"{"show_on_leaderboard": "true"}"#,
            r#"{"show_on_leaderboard": 1}"#,
            r#"{"show_on_leaderboard": "false"}"#,
            r#"{"show_on_leaderboard": []}"#,
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn update_me_keeps_unsent_fields() {
        let sql = UPDATE_ME_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.contains("locale = COALESCE($1, locale)"));
        assert!(sql.contains("show_on_leaderboard = COALESCE($2, show_on_leaderboard)"));
        assert!(sql.contains("theme = COALESCE($3, theme)"));
        assert!(sql.contains("WHERE id = $4"));
    }

    #[test]
    fn patch_themes() {
        for t in ["system", "light", "dark"] {
            assert_eq!(patch_theme(t).unwrap(), t);
        }
        for t in ["", " ", "Dark", "LIGHT", " dark", "dark\n", "auto", "black"] {
            match patch_theme(t) {
                Err(e @ AppError::Validation(_)) => {
                    assert_eq!(e.status().as_u16(), 400);
                    assert_eq!(e.code(), "validation_error");
                    assert_eq!(e.to_string(), THEME_ERROR);
                }
                other => panic!("{t:?}: {other:?}"),
            }
        }
    }

    #[test]
    fn patch_theme_body_shape() {
        let r = parse(r#"{"theme": "dark"}"#).unwrap();
        assert_eq!(r.theme.as_deref(), Some("dark"));
        assert!(r.locale.is_none() && r.show_on_leaderboard.is_none());
        assert!(parse(r#"{"theme": null}"#).unwrap().theme.is_none());
        assert!(parse("{}").unwrap().theme.is_none());
        let r =
            parse(r#"{"theme": "light", "locale": "es", "show_on_leaderboard": false}"#).unwrap();
        assert_eq!(
            (
                r.theme.as_deref(),
                r.locale.as_deref(),
                r.show_on_leaderboard
            ),
            (Some("light"), Some("es"), Some(false))
        );
        for bad in [
            r#"{"theme": 1}"#,
            r#"{"theme": true}"#,
            r#"{"theme": ["dark"]}"#,
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn patch_locales() {
        for l in ["en", "es", "eu", "ca", "gl"] {
            assert_eq!(patch_locale(l).unwrap(), l);
        }
        for l in ["", " ", " gl\n", "ca ", " es", "fr", "ca-ES", "GL"] {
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
