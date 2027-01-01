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
/// A guest of a Live Match room (cycle 52). Only `routes::live` reads it.
pub const GUEST_COOKIE: &str = "mc_guest";
const GUEST_COOKIE_SECS: u32 = 4 * 3600;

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

/// Password checks running at once. Argon2 takes about 19 MB each, so without a limit a flood of
/// logins could use up the memory of the server (cycle 50); the rest wait for their turn.
pub const MAX_PASSWORD_JOBS: usize = 4;
static PASSWORD_JOBS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(MAX_PASSWORD_JOBS);

async fn password_job<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> AppResult<T> {
    let permit = PASSWORD_JOBS
        .acquire()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    tokio::task::spawn_blocking(move || {
        // Held by the job itself: it keeps running when the client disconnects.
        let _permit = permit;
        job()
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))
}

pub async fn hash_password(password: String) -> AppResult<String> {
    password_job(move || hash_password_blocking(&password))
        .await?
        .map_err(AppError::Internal)
}

/// Verify `password` against `hash`; with `None` a dummy hash is checked so timing
/// doesn't reveal whether the account exists.
pub async fn verify_password(password: String, hash: Option<String>) -> AppResult<bool> {
    password_job(move || {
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
    // The last login says which accounts are still used (cycle 57, `account::purge_inactive`).
    sqlx::query(
        "WITH seen AS (UPDATE users SET last_login_at = now() WHERE id = $2)
         INSERT INTO auth_sessions (token_hash, user_id, expires_at) VALUES ($1, $2, $3)",
    )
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

/// Only for its room: a browser can be a guest in several.
pub fn guest_cookie(token: &str, code: &str, secure: bool) -> HeaderValue {
    let s = format!(
        "{GUEST_COOKIE}={token}; Path=/api/live/{code}; Max-Age={GUEST_COOKIE_SECS}; HttpOnly; SameSite=Lax{}",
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
    cookie(headers, COOKIE_NAME)
}

pub fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, v)| *k == name && !v.is_empty())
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

// ------------------------------------------------------------------ caller's row

/// The one statement that locks the caller's own `users` row (writes that touch the user's
/// XP/streak/badges, or must not race an account deletion). Every handler goes through
/// [`lock_caller`] / [`caller_row`], so a row deleted meanwhile is 401, never 500.
pub const LOCK_CALLER_SQL: &str = "SELECT id FROM users WHERE id = $1 FOR UPDATE";

/// A query on the caller's own `users` row: the row being gone (account deleted while the
/// request ran, after the session check) is 401 `unauthorized`, not an internal error.
pub fn caller_row<T>(r: Result<T, sqlx::Error>) -> AppResult<T> {
    match r {
        Ok(v) => Ok(v),
        Err(sqlx::Error::RowNotFound) => Err(AppError::Unauthorized),
        Err(e) => Err(e.into()),
    }
}

/// Locks the caller's `users` row (`FOR UPDATE`) inside the current transaction; a missing row
/// (deleted concurrently) → 401.
pub async fn lock_caller(conn: &mut sqlx::PgConnection, user_id: i64) -> AppResult<()> {
    caller_row(
        sqlx::query_scalar::<_, i64>(LOCK_CALLER_SQL)
            .bind(user_id)
            .fetch_one(conn)
            .await,
    )?;
    Ok(())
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

    /// Take back the last hit of `key`.
    pub fn forgive(&self, key: &str) {
        let mut map = match self.hits.lock() {
            Ok(m) => m,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(q) = map.get_mut(key) {
            q.pop_back();
            if q.is_empty() {
                map.remove(key);
            }
        }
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

    /// Cycle 16: the caller's row deleted while the request runs → 401, not 500.
    #[test]
    fn missing_caller_row_is_unauthorized() {
        let e = caller_row::<i64>(Err(sqlx::Error::RowNotFound)).unwrap_err();
        assert!(matches!(e, AppError::Unauthorized));
        assert_eq!(e.status().as_u16(), 401);
        assert_eq!(e.code(), "unauthorized");
        let e = caller_row::<i64>(Err(sqlx::Error::PoolTimedOut)).unwrap_err();
        assert_eq!(e.status().as_u16(), 500);
        assert_eq!(caller_row(Ok(7)).unwrap(), 7);
    }

    /// Cycle 16: writes that return the caller's own updated `users` row (PATCH /me,
    /// change-password) map a missing row (account deleted meanwhile) to 401.
    #[test]
    fn user_row_updates_map_a_missing_row_to_401() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/routes/");
        for (file, marker) in [
            ("me.rs", "{UPDATE_ME_SQL} RETURNING {USER_COLUMNS}"),
            ("auth.rs", "UPDATE users SET password_hash"),
        ] {
            let src = std::fs::read_to_string(format!("{root}{file}")).unwrap();
            let at = src.find(marker).unwrap_or_else(|| panic!("{file}"));
            let before = &src[at.saturating_sub(200)..at];
            assert!(
                before.contains("caller_row("),
                "{file}: not wrapped in caller_row"
            );
        }
        let e = caller_row::<i64>(Err(sqlx::Error::RowNotFound)).unwrap_err();
        assert_eq!(e.status().as_u16(), 401);
    }

    /// Cycle 16: every lock/read of the caller's own `users` row goes through
    /// `lock_caller`/`caller_row` (a bare `fetch_one` turns a deleted row into a 500, a bare
    /// `execute` lock silently locks nothing). No file but this one may spell the lock.
    #[test]
    fn the_callers_row_is_only_locked_here() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        walk(
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
            &mut files,
        );
        assert!(files.len() > 20);
        for f in files {
            let name = f.to_string_lossy().to_string();
            if name.ends_with("/src/auth.rs") {
                continue;
            }
            let src = std::fs::read_to_string(&f).unwrap();
            let flat = src.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                !flat.contains("FROM users WHERE id = $1 FOR UPDATE"),
                "{name} locks the user row itself"
            );
            for bad in [
                "query(LOCK_USER_SQL)",
                "query(daily::LOCK_USER_SQL)",
                "query(account::LOCK_USER_SQL)",
                "query(LOCK_CALLER_SQL)",
            ] {
                if name.ends_with("/src/account.rs") && bad == "query(LOCK_USER_SQL)" {
                    // Account deletion maps a missing row to 401 itself (fetch_optional).
                    assert!(flat.contains("if locked.is_none() { // Deleted concurrently"));
                    continue;
                }
                assert!(!flat.contains(bad), "{name}: {bad}");
            }
        }
    }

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
            learn_view: None,
            created_at: chrono::Utc::now(),
            is_teacher: false,
            weekly_goal_kind: None,
            weekly_goal_target: None,
            streak_shields: 0,
            shield_used_notice: None,
            avatar: None,
            temp_password_expires_at: None,
            age_group: None,
            age_confirmed_at: None,
            parent_consent_at: None,
            last_login_at: Utc::now(),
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
        // A guest's cookie is never a session.
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("mc_guest=abc"));
        assert_eq!(token_from_headers(&h), None);
        assert_eq!(cookie(&h, GUEST_COOKIE).as_deref(), Some("abc"));
        assert_eq!(
            guest_cookie("abc", "ABC234", true),
            "mc_guest=abc; Path=/api/live/ABC234; Max-Age=14400; HttpOnly; SameSite=Lax; Secure"
        );
        assert!(!guest_cookie("abc", "ABC234", false)
            .to_str()
            .unwrap()
            .contains("Secure"));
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

    /// Cycle 50: a forgiven hit is free, and forgiving an unknown key does nothing.
    #[test]
    fn forgiven_hits_do_not_count() {
        let rl = RateLimiter::new(2, Duration::from_secs(60));
        let t0 = Instant::now();
        for _ in 0..10 {
            assert!(rl.check_at("k", t0));
            rl.forgive("k");
        }
        rl.forgive("unknown");
        assert!(rl.hits.lock().unwrap().is_empty());
        assert!(rl.check_at("k", t0));
        assert!(rl.check_at("k", t0));
        assert!(!rl.check_at("k", t0));
    }

    /// Cycle 50: at most `MAX_PASSWORD_JOBS` password jobs run at once, and all of them finish.
    #[tokio::test(flavor = "multi_thread")]
    async fn password_jobs_are_bounded() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static PEAK: AtomicUsize = AtomicUsize::new(0);
        let jobs: Vec<_> = (0..20)
            .map(|_| {
                tokio::spawn(password_job(|| {
                    PEAK.fetch_max(NOW.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(10));
                    NOW.fetch_sub(1, Ordering::SeqCst);
                }))
            })
            .collect();
        for j in jobs {
            j.await.unwrap().unwrap();
        }
        assert!(PEAK.load(Ordering::SeqCst) <= MAX_PASSWORD_JOBS);
    }
}
