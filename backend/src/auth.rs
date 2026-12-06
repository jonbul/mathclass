//! Passwords, session tokens, cookies, auth extractors and a small in-memory rate limiter.

use crate::{
    error::{AppError, AppResult},
    models::{User, USER_COLUMNS},
    state::AppState,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{header, request::Parts, HeaderMap, HeaderValue},
};
use chrono::{Duration as ChronoDuration, Utc};
use rand::RngCore;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

pub const COOKIE_NAME: &str = "mc_session";
pub const SESSION_DAYS: i64 = 30;

// ------------------------------------------------------------------ passwords

pub fn hash_password_blocking(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| anyhow::anyhow!("hash failed: {e}"))
}

pub fn verify_password_blocking(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub async fn hash_password(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || hash_password_blocking(&password))
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .map_err(AppError::Internal)
}

/// Verify `password` against `hash`; with `None` a dummy hash is checked so timing
/// doesn't reveal whether the account exists.
pub async fn verify_password(password: String, hash: Option<String>) -> AppResult<bool> {
    tokio::task::spawn_blocking(move || {
        static DUMMY: OnceLock<String> = OnceLock::new();
        match hash {
            Some(h) => verify_password_blocking(&password, &h),
            None => {
                let dummy = DUMMY
                    .get_or_init(|| hash_password_blocking("dummy-password").unwrap_or_default());
                let _ = verify_password_blocking(&password, dummy);
                false
            }
        }
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))
}

// ------------------------------------------------------------------ session tokens

pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Create a session row and return the raw token for the cookie.
pub async fn create_session(pool: &PgPool, user_id: i64) -> AppResult<String> {
    let token = new_token();
    let expires = Utc::now() + ChronoDuration::days(SESSION_DAYS);
    sqlx::query("INSERT INTO auth_sessions (token_hash, user_id, expires_at) VALUES ($1, $2, $3)")
        .bind(token_hash(&token))
        .bind(user_id)
        .bind(expires)
        .execute(pool)
        .await?;
    Ok(token)
}

pub async fn delete_expired_sessions(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("DELETE FROM auth_sessions WHERE expires_at <= now()")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let max_age = SESSION_DAYS * 24 * 3600;
    let s = format!(
        "{COOKIE_NAME}={token}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    );
    HeaderValue::from_str(&s).unwrap_or_else(|_| HeaderValue::from_static(""))
}

pub fn clear_cookie(secure: bool) -> HeaderValue {
    if secure {
        HeaderValue::from_static("mc_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax; Secure")
    } else {
        HeaderValue::from_static("mc_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax")
    }
}

/// Extract the session token from the Cookie header(s).
pub fn token_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, v)| *k == COOKIE_NAME && !v.is_empty())
        .map(|(_, v)| v.trim().to_string())
}

// ------------------------------------------------------------------ extractors

/// Any authenticated user, even one that still must change the password.
pub struct AnyUser {
    pub user: User,
    pub token_hash: String,
}

/// Authenticated user who is allowed to use the app (password change not pending).
pub struct CurrentUser(pub User);

/// Authenticated admin (password change not pending).
pub struct AdminUser(pub User);

impl FromRequestParts<AppState> for AnyUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = token_from_headers(&parts.headers).ok_or(AppError::Unauthorized)?;
        if token.len() > 256 {
            return Err(AppError::Unauthorized);
        }
        let th = token_hash(&token);
        let cols = USER_COLUMNS
            .split(", ")
            .map(|c| format!("u.{}", c.trim()))
            .collect::<Vec<_>>()
            .join(", ");
        let user: Option<User> = sqlx::query_as(&format!(
            "SELECT {cols} FROM auth_sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.expires_at > now()"
        ))
        .bind(&th)
        .fetch_optional(&state.pool)
        .await?;
        let user = user.ok_or(AppError::Unauthorized)?;
        Ok(AnyUser {
            user,
            token_hash: th,
        })
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let AnyUser { user, .. } = AnyUser::from_request_parts(parts, state).await?;
        if user.must_change_password {
            return Err(AppError::PasswordChangeRequired);
        }
        Ok(CurrentUser(user))
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let CurrentUser(user) = CurrentUser::from_request_parts(parts, state).await?;
        require_admin(user)
    }
}

/// Admin-only gate (403 `forbidden` for everybody else).
pub fn require_admin(user: User) -> Result<AdminUser, AppError> {
    if !user.is_admin {
        return Err(AppError::forbidden("admin only"));
    }
    Ok(AdminUser(user))
}

/// Best-effort client IP: last X-Forwarded-For hop (appended by our nginx), then
/// X-Real-IP, then the TCP peer.
pub struct ClientIp(pub String);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let from_xff = parts
            .headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let from_real = || {
            parts
                .headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let peer = || {
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|ci| ci.0.ip().to_string())
        };
        Ok(ClientIp(
            from_xff
                .or_else(from_real)
                .or_else(peer)
                .unwrap_or_else(|| "unknown".into()),
        ))
    }
}

// ------------------------------------------------------------------ rate limiting

/// Sliding-window limiter: at most `max` hits per `window` per key.
pub struct RateLimiter {
    max: usize,
    window: Duration,
    hits: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl RateLimiter {
    pub fn new(max: usize, window: Duration) -> Self {
        Self {
            max,
            window,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Record a hit for `key`; returns `false` if the limit is exceeded.
    pub fn check(&self, key: &str) -> bool {
        self.check_at(key, Instant::now())
    }

    fn check_at(&self, key: &str, now: Instant) -> bool {
        let mut map = match self.hits.lock() {
            Ok(m) => m,
            Err(poisoned) => poisoned.into_inner(),
        };
        if map.len() > 10_000 {
            let window = self.window;
            map.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) < window));
        }
        let q = map.entry(key.to_string()).or_default();
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) >= self.window)
        {
            q.pop_front();
        }
        if q.len() >= self.max {
            return false;
        }
        q.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_gate() {
        let user = |is_admin| User {
            id: 1,
            email: "a@b.c".into(),
            username: "ana".into(),
            password_hash: String::new(),
            is_admin,
            must_change_password: false,
            locale: "en".into(),
            xp: 0,
            streak_days: 0,
            last_active_date: None,
            show_on_leaderboard: true,
            theme: "system".into(),
            created_at: chrono::Utc::now(),
        };
        let err = require_admin(user(false)).err().unwrap();
        assert_eq!(err.status(), axum::http::StatusCode::FORBIDDEN);
        assert_eq!(err.code(), "forbidden");
        assert!(require_admin(user(true)).is_ok());
    }

    #[test]
    fn password_roundtrip() {
        let h = hash_password_blocking("secret123").unwrap();
        assert!(verify_password_blocking("secret123", &h));
        assert!(!verify_password_blocking("secret124", &h));
        assert!(!verify_password_blocking("x", "not-a-hash"));
    }

    #[test]
    fn cookie_parsing() {
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; mc_session=abc; b=2"),
        );
        assert_eq!(token_from_headers(&h).as_deref(), Some("abc"));
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("mc_session="));
        assert_eq!(token_from_headers(&h), None);
    }

    #[test]
    fn rate_limiter() {
        let rl = RateLimiter::new(3, Duration::from_secs(60));
        let t0 = Instant::now();
        assert!(rl.check_at("k", t0));
        assert!(rl.check_at("k", t0));
        assert!(rl.check_at("k", t0));
        assert!(!rl.check_at("k", t0));
        assert!(rl.check_at("other", t0));
        assert!(rl.check_at("k", t0 + Duration::from_secs(61)));
    }
}
