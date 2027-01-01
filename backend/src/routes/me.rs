use crate::{
    account,
    age::{set_age, Age, Group},
    auth::{self as a, CurrentUser},
    avatar::{self, Avatar},
    error::{ApiJson, AppError, AppResult},
    game,
    l10n::{is_valid_locale, LOCALE_ERROR},
    models::{User, UserEnvelope, USER_COLUMNS},
    state::AppState,
    weekly,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct DeleteMeReq {
    password: String,
    /// The account's username (case-insensitive).
    confirm: String,
}

/// `DELETE /api/me` (cycle 15): checks in the documented order, then deletes everything in one
/// transaction and clears the cookie.
pub async fn delete_me(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<DeleteMeReq>,
) -> AppResult<Response> {
    account::check_deletable(&user)?;
    if !st
        .delete_account_limiter
        .check(&format!("delete-account|{}", user.id))
    {
        return Err(AppError::RateLimited);
    }
    if !account::confirm_matches(&req.confirm, &user.username) {
        return Err(AppError::ConfirmMismatch);
    }
    if req.password.chars().count() > super::auth::MAX_PASSWORD
        || !a::verify_password(req.password, user.valid_password_hash()).await?
    {
        return Err(AppError::InvalidCredentials);
    }
    let mut tx = st.pool.begin().await?;
    account::delete_account(&mut tx, user.id).await?;
    tx.commit().await?;
    tracing::info!(user_id = user.id, "account deleted");
    let mut h = HeaderMap::new();
    h.insert(header::SET_COOKIE, a::clear_cookie(st.config.cookie_secure));
    Ok((StatusCode::NO_CONTENT, h).into_response())
}

/// `GET /api/me/export` (cycle 15): the caller's own data as a JSON download.
pub async fn export(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Response> {
    if !st.export_limiter.check(&format!("export|{}", user.id)) {
        return Err(AppError::RateLimited);
    }
    let now = chrono::Utc::now();
    let mut data = None;
    for step in EXPORT_STEPS {
        match step {
            ExportStep::CloseDuels => super::duels::sweep_user(&st, user.id, now).await?,
            ExportStep::CloseExams => {
                let cur = crate::progress::load_curriculum(&st.pool).await?;
                super::exams::close_expired(&st, &cur, user.id, now).await?
            }
            ExportStep::CloseDaily => super::daily::close_expired(&st, user.id, now).await?,
            ExportStep::Collect => data = Some(account::export(&st.pool, &user).await?),
        }
    }
    let data = data.ok_or_else(|| AppError::Internal(anyhow::anyhow!("export not collected")))?;
    Ok(export_response(&user.username, now.date_naive(), &data))
}

/// What `GET /api/me/export` does, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportStep {
    /// Due duels (expired phases, plays past their deadline) are closed.
    CloseDuels,
    /// Expired world exams are closed (counted as attempts).
    CloseExams,
    /// Expired daily challenges are closed (with their XP when completed).
    CloseDaily,
    /// The data is read (one snapshot).
    Collect,
}

/// Cycle 16: close everything that is due **before** reading, so the export never shows a duel,
/// exam or daily challenge as still running past its deadline.
const EXPORT_STEPS: [ExportStep; 4] = [
    ExportStep::CloseDuels,
    ExportStep::CloseExams,
    ExportStep::CloseDaily,
    ExportStep::Collect,
];

fn export_response(username: &str, day: chrono::NaiveDate, data: &impl Serialize) -> Response {
    let disposition = format!(
        "attachment; filename=\"{}\"",
        account::export_filename(username, day)
    );
    let mut h = HeaderMap::new();
    h.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    (h, Json(data)).into_response()
}

#[derive(Deserialize)]
pub struct UpdateMeReq {
    locale: Option<String>,
    /// Must be a JSON boolean (strings/numbers are rejected by serde → 400 validation_error).
    show_on_leaderboard: Option<bool>,
    /// `system` | `light` | `dark` (since cycle 9).
    theme: Option<String>,
    /// `planets` | `map`; explicit `null` clears it (automatic); omitted = unchanged (cycle 34).
    #[serde(default, deserialize_with = "double_option")]
    learn_view: Option<Option<String>>,
    /// `{kind, target}` or `null` (clears it); omitted = unchanged (cycle 36).
    #[serde(default, deserialize_with = "double_option")]
    weekly_goal: Option<Option<weekly::Goal>>,
    /// The 8 part ids, or `null` (back to the id-derived default); omitted = unchanged
    /// (cycle 40).
    #[serde(default, deserialize_with = "double_option")]
    avatar: Option<Option<Avatar>>,
    /// `{group, parent_consent}` (cycle 57); omitted or null = unchanged.
    age: Option<Age>,
}

fn double_option<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// `PATCH /api/me` response: `{user}` plus what setting the weekly goal did (cycle 36).
#[derive(Serialize)]
pub struct UpdateMeOut {
    #[serde(flatten)]
    envelope: UserEnvelope,
    weekly_goal_reached_now: bool,
    shield_earned: bool,
    weekly_bonus_xp: i64,
}

pub const LEARN_VIEWS: [&str; 2] = ["planets", "map"];
pub const LEARN_VIEW_ERROR: &str = "learn_view must be one of: planets, map, or null";

pub const THEMES: [&str; 3] = ["system", "light", "dark"];
pub const THEME_ERROR: &str = "theme must be one of: system, light, dark";

/// `UPDATE` for `PATCH /api/me`: only the given fields change (COALESCE keeps the others).
const UPDATE_ME_SQL: &str = concat!(
    "UPDATE users
     SET locale = COALESCE($1, locale),
         show_on_leaderboard = COALESCE($2, show_on_leaderboard),
         theme = COALESCE($3, theme),
         learn_view = CASE WHEN $4 THEN $5 ELSE learn_view END,
         avatar = CASE WHEN $6 THEN $7 ELSE avatar END, ",
    set_age!("9"),
    " WHERE id = $8"
);

pub async fn update_me(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<UpdateMeReq>,
) -> AppResult<Json<UpdateMeOut>> {
    let mut user = user;
    let locale = req.locale.as_deref().map(patch_locale).transpose()?;
    let theme = req.theme.as_deref().map(patch_theme).transpose()?;
    let age = req.age.map(Age::check).transpose()?;
    let learn_set = req.learn_view.is_some();
    let learn_view = patch_learn_view(req.learn_view.as_ref().and_then(|v| v.as_deref()))?;
    let goal = patch_weekly_goal(req.weekly_goal)?;
    let avatar_set = req.avatar.is_some();
    // Cycle 40: every part must exist and be unlocked (from the earned badges, never revoked),
    // checked before anything is written.
    if let Some(Some(av)) = &req.avatar {
        let mut conn = st.pool.acquire().await?;
        av.validate(&avatar::earned_badges(&mut conn, user.id).await?)?;
    }
    let avatar_json = req.avatar.flatten().map(|a| a.to_json());
    let mut week = None;
    if locale.is_some()
        || req.show_on_leaderboard.is_some()
        || theme.is_some()
        || learn_set
        || avatar_set
        || age.is_some()
    {
        // The row gone (account deleted while this request ran) → 401, not 500.
        user = a::caller_row(
            sqlx::query_as::<_, User>(&format!("{UPDATE_ME_SQL} RETURNING {USER_COLUMNS}"))
                .bind(locale)
                .bind(req.show_on_leaderboard)
                .bind(theme)
                .bind(learn_set)
                .bind(learn_view)
                .bind(avatar_set)
                .bind(avatar_json)
                .bind(user.id)
                .bind(age.map(Group::key))
                .fetch_one(&st.pool)
                .await,
        )?;
    }
    if let Some(goal) = goal {
        // Cycle 36: the goal, its week snapshot and a possible reach, with the user row locked.
        let mut tx = st.pool.begin().await?;
        a::lock_caller(&mut tx, user.id).await?;
        week = Some(
            weekly::set_goal(&mut tx, user.id, goal, weekly::today(), user.streak_shields).await?,
        );
        user = a::caller_row(
            sqlx::query_as::<_, User>(&format!("SELECT {USER_COLUMNS} FROM users WHERE id = $1"))
                .bind(user.id)
                .fetch_one(&mut *tx)
                .await,
        )?;
        tx.commit().await?;
    }
    Ok(Json(UpdateMeOut {
        envelope: UserEnvelope::load(&st.pool, &user).await?,
        weekly_goal_reached_now: week.is_some_and(|w| w.reached_now),
        shield_earned: week.is_some_and(|w| w.shield_earned),
        weekly_bonus_xp: week.map_or(0, |w| w.bonus_xp),
    }))
}

/// Weekly goal from `PATCH /api/me`: omitted → `None` (unchanged); `null` → `Some(None)`
/// (clear); an object → only the allowed pairs (400 `validation_error` otherwise).
fn patch_weekly_goal(v: Option<Option<weekly::Goal>>) -> AppResult<Option<Option<weekly::Goal>>> {
    match v {
        Some(Some(g)) => Ok(Some(Some(g.validate()?))),
        other => Ok(other),
    }
}

/// `POST /api/me/shield-notice/seen` (cycle 36): acknowledges the "your shield saved your
/// streak" notice → `{user}`. Idempotent.
pub async fn shield_notice_seen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<UserEnvelope>> {
    let user: User = a::caller_row(
        sqlx::query_as::<_, User>(&format!(
            "{} RETURNING {USER_COLUMNS}",
            weekly::SHIELD_NOTICE_SEEN_SQL
        ))
        .bind(user.id)
        .fetch_one(&st.pool)
        .await,
    )?;
    Ok(Json(UserEnvelope::load(&st.pool, &user).await?))
}

/// `GET /api/me/avatar-parts` (cycle 40): the catalogue with the caller's locked/unlocked state,
/// conditions and progress.
pub async fn avatar_parts(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<avatar::PartsOut>> {
    let mut conn = st.pool.acquire().await?;
    let earned = avatar::earned_badges(&mut conn, user.id).await?;
    let facts = crate::badges::load_facts(&mut conn, user.id).await?;
    Ok(Json(avatar::parts_out(user.avatar(), &earned, &facts)))
}

/// `GET /api/me/weekly-history` (cycle 36): the last 8 weeks, oldest first.
pub async fn weekly_history(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<weekly::HistoryOut>> {
    Ok(Json(
        weekly::load_history(&st.pool, user.id, user.weekly_goal()).await?,
    ))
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

/// Learn view from `PATCH /api/me`: `planets` | `map` (no trimming, case-sensitive).
fn patch_learn_view(v: Option<&str>) -> AppResult<Option<&str>> {
    match v {
        Some(v) if LEARN_VIEWS.contains(&v) => Ok(Some(v)),
        Some(_) => Err(AppError::validation(LEARN_VIEW_ERROR)),
        None => Ok(None),
    }
}

/// Finished practice sessions with at least one answered question (empty sessions and "Fix my
/// mistakes" sessions don't count).
const SESSIONS_PLAYED_SQL: &str = "SELECT COUNT(*) FROM practice_sessions s
     WHERE s.user_id = $1 AND s.finished_at IS NOT NULL AND s.kind = 'practice'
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
         WHERE s.user_id = $1 AND s.kind = 'practice' AND q.user_answer IS NOT NULL",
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
        export_response, patch_learn_view, patch_locale, patch_theme, DeleteMeReq, ExportStep,
        UpdateMeReq, EXPORT_STEPS, SESSIONS_PLAYED_SQL, THEME_ERROR, UPDATE_ME_SQL,
    };

    /// Cycle 16: the export closes due duels, expired exams and expired daily challenges
    /// first, and reads the data last (once).
    #[test]
    fn export_closes_due_activities_before_reading() {
        let last = EXPORT_STEPS.len() - 1;
        assert_eq!(EXPORT_STEPS[last], ExportStep::Collect);
        assert_eq!(
            EXPORT_STEPS
                .iter()
                .filter(|s| **s == ExportStep::Collect)
                .count(),
            1
        );
        for s in [
            ExportStep::CloseDuels,
            ExportStep::CloseExams,
            ExportStep::CloseDaily,
        ] {
            let i = EXPORT_STEPS.iter().position(|x| *x == s).unwrap();
            assert!(i < last, "{s:?}");
        }
    }
    use axum::http::header;

    #[test]
    fn delete_body_shape() {
        let r: DeleteMeReq =
            serde_json::from_str(r#"{"password": "secret123", "confirm": "ana"}"#).unwrap();
        assert_eq!(
            (r.password.as_str(), r.confirm.as_str()),
            ("secret123", "ana")
        );
        for bad in [
            r#"{"password": "secret123"}"#,
            r#"{"confirm": "ana"}"#,
            r#"{"password": 1, "confirm": "ana"}"#,
            r#"{"password": "x", "confirm": null}"#,
        ] {
            assert!(serde_json::from_str::<DeleteMeReq>(bad).is_err(), "{bad}");
        }
    }

    #[tokio::test]
    async fn export_is_an_attachment() {
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let res = export_response(
            "ana",
            day,
            &serde_json::json!({"format": "mathclass-export"}),
        );
        assert_eq!(res.status().as_u16(), 200);
        let h = res.headers();
        assert_eq!(
            h[header::CONTENT_DISPOSITION],
            "attachment; filename=\"mathclass-ana-2026-12-07.json\""
        );
        assert_eq!(h[header::CACHE_CONTROL], "no-store");
        assert_eq!(h[header::CONTENT_TYPE], "application/json");
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["format"], "mathclass-export");
    }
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
        assert!(sql.contains("learn_view = CASE WHEN $4 THEN $5 ELSE learn_view END"));
        assert!(sql.contains("avatar = CASE WHEN $6 THEN $7 ELSE avatar END"));
        assert!(sql.contains("WHERE id = $8"));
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
    fn patch_learn_view_values() {
        assert_eq!(patch_learn_view(Some("map")).unwrap(), Some("map"));
        assert_eq!(patch_learn_view(Some("planets")).unwrap(), Some("planets"));
        assert_eq!(patch_learn_view(None).unwrap(), None);
        for bad in ["", "Map", " map", "grid", "auto"] {
            match patch_learn_view(Some(bad)) {
                Err(e) => assert_eq!(e.code(), "validation_error", "{bad}"),
                Ok(_) => panic!("{bad} accepted"),
            }
        }
    }

    #[test]
    fn learn_view_body_shape() {
        assert!(parse("{}").unwrap().learn_view.is_none());
        assert_eq!(
            parse(r#"{"learn_view": null}"#).unwrap().learn_view,
            Some(None)
        );
        assert_eq!(
            parse(r#"{"learn_view": "map"}"#).unwrap().learn_view,
            Some(Some("map".to_string()))
        );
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
            r#"{"learn_view": 1}"#,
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
        // Cycle 16: "Fix my mistakes" sessions are not counted.
        assert!(sql.contains("s.kind = 'practice'"), "{sql}");
    }
}
