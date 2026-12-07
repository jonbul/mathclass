use crate::{
    auth::{AdminUser, CurrentUser},
    error::{ApiJson, AppError, AppResult},
    state::AppState,
    suggestions::{self as sg, AdminSuggestionOut, Counts, Row, SuggestionOut},
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateReq {
    text: String,
}

#[derive(Serialize)]
pub struct SuggestionEnvelope {
    suggestion: SuggestionOut,
}

pub async fn create(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<CreateReq>,
) -> AppResult<(StatusCode, Json<SuggestionEnvelope>)> {
    let text = sg::validate_text(&req.text).map_err(AppError::validation)?;
    let mut tx = st.pool.begin().await?;
    // Lock the user row (and read the current locale): serializes concurrent submissions so the
    // pending limit can't be exceeded.
    crate::auth::lock_caller(&mut tx, user.id).await?;
    let locale: String = crate::auth::caller_row(
        sqlx::query_scalar("SELECT locale FROM users WHERE id = $1")
            .bind(user.id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    let pending: i64 = sqlx::query_scalar(sg::PENDING_COUNT_SQL)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await?;
    if !sg::can_submit(pending) {
        return Err(AppError::TooManyRequests(sg::TOO_MANY_PENDING.into()));
    }
    let row: Row = sqlx::query_as(&sg::insert_sql())
        .bind(user.id)
        .bind(&text)
        .bind(&locale)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(SuggestionEnvelope {
            suggestion: row.to_out(),
        }),
    ))
}

pub async fn mine(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<Vec<SuggestionOut>>> {
    let rows: Vec<Row> = sqlx::query_as(&sg::mine_sql())
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(rows.iter().map(Row::to_out).collect()))
}

#[derive(Deserialize)]
pub struct AdminListQuery {
    status: Option<String>,
}

#[derive(Serialize)]
pub struct AdminListOut {
    counts: Counts,
    suggestions: Vec<AdminSuggestionOut>,
}

pub async fn admin_list(
    State(st): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<AdminListQuery>,
) -> AppResult<Json<AdminListOut>> {
    let filter = sg::parse_filter(q.status.as_deref()).map_err(AppError::validation)?;
    let rows: Vec<Row> = sqlx::query_as(&sg::admin_list_sql())
        .bind(filter.sql_value())
        .fetch_all(&st.pool)
        .await?;
    let counts: Vec<(String, i64)> = sqlx::query_as(sg::COUNTS_SQL).fetch_all(&st.pool).await?;
    Ok(Json(AdminListOut {
        counts: Counts::from_rows(&counts),
        suggestions: rows.iter().map(Row::to_admin_out).collect(),
    }))
}

#[derive(Deserialize)]
pub struct ReviewReq {
    status: String,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Serialize)]
pub struct AdminSuggestionEnvelope {
    suggestion: AdminSuggestionOut,
}

pub async fn admin_review(
    State(st): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<String>,
    ApiJson(req): ApiJson<ReviewReq>,
) -> AppResult<Json<AdminSuggestionEnvelope>> {
    let id = parse_id(&id)?;
    let review =
        sg::validate_review(&req.status, req.reason.as_deref()).map_err(AppError::validation)?;
    let row: Option<Row> = sqlx::query_as(&sg::review_sql())
        .bind(id)
        .bind(review.status)
        .bind(&review.reason)
        .bind(admin.id)
        .fetch_optional(&st.pool)
        .await?;
    let Some(row) = row else {
        // Unknown id → 404; an existing row was skipped because it is applied (final) → 409.
        return Err(match status_of(&st, id).await? {
            None => AppError::not_found("suggestion not found"),
            Some(_) => AppError::SuggestionWrongState(sg::APPLIED_IS_FINAL.into()),
        });
    };
    Ok(Json(AdminSuggestionEnvelope {
        suggestion: row.to_admin_out(),
    }))
}

fn parse_id(id: &str) -> AppResult<i64> {
    id.trim()
        .parse()
        .map_err(|_| AppError::not_found("suggestion not found"))
}

async fn status_of(st: &AppState, id: i64) -> AppResult<Option<String>> {
    Ok(sqlx::query_scalar(sg::STATUS_OF_SQL)
        .bind(id)
        .fetch_optional(&st.pool)
        .await?)
}

#[derive(Deserialize)]
pub struct AppliedReq {
    #[serde(default)]
    version: Option<String>,
}

/// `POST /api/admin/suggestions/{id}/applied`: `accepted` → `applied` (final). Anything else →
/// 409 `suggestion_wrong_state`, so a repeated call changes nothing.
pub async fn admin_applied(
    State(st): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<String>,
    ApiJson(req): ApiJson<AppliedReq>,
) -> AppResult<Json<AdminSuggestionEnvelope>> {
    let id = parse_id(&id)?;
    let version = sg::validate_version(req.version.as_deref(), &st.config.app_version)
        .map_err(AppError::validation)?;
    let row: Option<Row> = sqlx::query_as(&sg::applied_sql())
        .bind(id)
        .bind(&version)
        .fetch_optional(&st.pool)
        .await?;
    let Some(row) = row else {
        return Err(match status_of(&st, id).await? {
            None => AppError::not_found("suggestion not found"),
            Some(status) => AppError::SuggestionWrongState(sg::not_appliable_message(&status)),
        });
    };
    Ok(Json(AdminSuggestionEnvelope {
        suggestion: row.to_admin_out(),
    }))
}

/// `GET /api/suggestions/unseen`: the caller's own status changes not seen yet.
pub async fn unseen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<Vec<SuggestionOut>>> {
    let rows: Vec<Row> = sqlx::query_as(&sg::unseen_sql())
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(rows.iter().map(Row::to_out).collect()))
}

#[derive(Deserialize)]
pub struct SeenReq {
    ids: Vec<i64>,
}

#[derive(Serialize)]
pub struct SeenOut {
    marked: u64,
}

/// `POST /api/suggestions/seen`: marks the current status of the caller's own `ids` as seen.
pub async fn seen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<SeenReq>,
) -> AppResult<Json<SeenOut>> {
    sg::validate_seen_ids(&req.ids).map_err(AppError::validation)?;
    if req.ids.is_empty() {
        return Ok(Json(SeenOut { marked: 0 }));
    }
    let marked = sqlx::query(sg::SEEN_SQL)
        .bind(user.id)
        .bind(&req.ids)
        .execute(&st.pool)
        .await?
        .rows_affected();
    Ok(Json(SeenOut { marked }))
}

#[cfg(test)]
mod tests {
    /// Every `admin_*` handler takes the `AdminUser` extractor (401 anonymous, 403 for players,
    /// see `auth::require_admin`); the author endpoints take `CurrentUser` (own rows only).
    #[test]
    fn admin_handlers_are_admin_only() {
        let src = include_str!("suggestions.rs");
        let src = &src[..src.find("#[cfg(test)]").unwrap()];
        let handler = |name: &str| {
            let start = src
                .find(&format!("pub async fn {name}("))
                .unwrap_or_else(|| panic!("{name} missing"));
            let rest = &src[start..];
            rest[..rest.find(") ->").unwrap()].to_string()
        };
        for name in ["admin_list", "admin_review", "admin_applied"] {
            assert!(handler(name).contains("AdminUser("), "{name}");
        }
        for name in ["create", "mine", "unseen", "seen"] {
            let h = handler(name);
            assert!(h.contains("CurrentUser(user)"), "{name}");
            assert!(
                !h.contains("Path("),
                "{name} must not take another user's id"
            );
        }
        // The applied write needs a JSON body (same CSRF rule as the other admin writes).
        assert!(handler("admin_applied").contains("ApiJson("));
    }
}
