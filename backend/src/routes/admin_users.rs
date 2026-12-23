//! `/api/admin/users…` (admin): a temporary password for a user who forgot theirs (cycle 47).
//! The password leaves the server once, in the answer; only its hash is stored and it is never
//! logged.

use crate::{
    auth::{self as a, AdminUser, RateLimiter},
    error::{ApiJson, AppError, AppResult},
    models::User,
    state::AppState,
};
use axum::{
    extract::State,
    http::{header, HeaderName},
    Json,
};
use chrono::{Duration, SecondsFormat, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};

pub const TEMP_PASSWORD_HOURS: i64 = 72;

/// Easy to dictate: no 0/o, 1/l/i, and one case only.
const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
/// 15 characters of 31 = 74 bits, written `xxxxx-xxxxx-xxxxx`.
const GROUPS: usize = 3;
const GROUP_LEN: usize = 5;

fn temp_password() -> String {
    let mut rng = rand::thread_rng();
    let mut out = String::new();
    for g in 0..GROUPS {
        if g > 0 {
            out.push('-');
        }
        for _ in 0..GROUP_LEN {
            out.push(ALPHABET[rng.gen_range(0..ALPHABET.len())] as char);
        }
    }
    out
}

#[derive(Deserialize)]
pub struct UserReq {
    /// Email or username, like at login.
    login: String,
}

#[derive(Serialize)]
pub struct FoundOut {
    username: String,
}

#[derive(Serialize)]
pub struct ResetOut {
    username: String,
    temporary_password: String,
    expires_at: String,
}

/// The user whose password may be reset: 404 when unknown, 403 for any administrator.
async fn target(
    st: &AppState,
    limiter: &RateLimiter,
    key: String,
    req: &UserReq,
) -> AppResult<User> {
    let login = req.login.trim().to_lowercase();
    if login.is_empty() {
        return Err(AppError::validation("login is required"));
    }
    if !limiter.check(&key) {
        return Err(AppError::RateLimited);
    }
    let user = super::auth::find_by_login(&st.pool, &login)
        .await?
        .ok_or_else(user_not_found)?;
    if user.is_admin {
        return Err(AppError::AdminCannotReset);
    }
    Ok(user)
}

fn user_not_found() -> AppError {
    AppError::not_found("user not found")
}

/// `POST /api/admin/users/find`: whose password would be reset, for the confirmation. A POST so
/// the email is never part of an address.
pub async fn find(
    State(st): State<AppState>,
    AdminUser(admin): AdminUser,
    ApiJson(req): ApiJson<UserReq>,
) -> AppResult<Json<FoundOut>> {
    let key = format!("find|{}", admin.id);
    let user = target(&st, &st.password_reset_limiter, key, &req).await?;
    Ok(Json(FoundOut {
        username: user.username,
    }))
}

/// `POST /api/admin/users/reset-password`: a new temporary password; closes the user's sessions.
pub async fn reset_password(
    State(st): State<AppState>,
    AdminUser(admin): AdminUser,
    ApiJson(req): ApiJson<UserReq>,
) -> AppResult<([(HeaderName, &'static str); 1], Json<ResetOut>)> {
    let key = format!("reset|{}", admin.id);
    let user = target(&st, &st.password_reset_limiter, key, &req).await?;
    let password = temp_password();
    let hash = a::hash_password(password.clone()).await?;
    let expires_at = Utc::now() + Duration::hours(TEMP_PASSWORD_HOURS);
    let mut tx = st.pool.begin().await?;
    let updated = sqlx::query(
        "UPDATE users SET password_hash = $2, must_change_password = TRUE,
                temp_password_expires_at = $3
         WHERE id = $1 AND NOT is_admin",
    )
    .bind(user.id)
    .bind(&hash)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    // Deleted meanwhile.
    if updated == 0 {
        return Err(user_not_found());
    }
    sqlx::query("DELETE FROM auth_sessions WHERE user_id = $1")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(by = %admin.username, by_id = admin.id, user_id = user.id, "password reset by an administrator");
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(ResetOut {
            username: user.username,
            temporary_password: password,
            expires_at: expires_at.to_rfc3339_opts(SecondsFormat::Secs, true),
        }),
    ))
}

#[cfg(test)]
mod db_tests;
