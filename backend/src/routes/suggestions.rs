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
    let id: i64 = id
        .trim()
        .parse()
        .map_err(|_| AppError::not_found("suggestion not found"))?;
    let review =
        sg::validate_review(&req.status, req.reason.as_deref()).map_err(AppError::validation)?;
    let row: Row = sqlx::query_as(&sg::review_sql())
        .bind(id)
        .bind(review.status)
        .bind(&review.reason)
        .bind(admin.id)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::not_found("suggestion not found"))?;
    Ok(Json(AdminSuggestionEnvelope {
        suggestion: row.to_admin_out(),
    }))
}
