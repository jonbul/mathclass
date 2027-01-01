use crate::{
    age::{Age, Group},
    auth::{self as a, AnyUser, ClientIp},
    error::{ApiJson, AppError, AppResult},
    l10n::{is_valid_locale, LOCALE_ERROR},
    models::{User, UserEnvelope, USER_COLUMNS},
    state::AppState,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use sqlx::PgPool;

/// New account (cycle 40: with its random avatar, `$5`).
pub const REGISTER_SQL: &str =
    "INSERT INTO users (email, username, password_hash, locale, avatar, age_group, age_confirmed_at,
         parent_consent_at)
     VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $6::TEXT IS NOT NULL THEN now() END,
         CASE WHEN $6 = 'under14' THEN now() END)";

pub const MIN_PASSWORD: usize = 8;
pub const MAX_PASSWORD: usize = 256;

pub fn validate_username(u: &str) -> Result<(), AppError> {
    let len = u.chars().count();
    if !(3..=24).contains(&len) || !u.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(AppError::validation(
            "username must be 3-24 characters: letters, digits or underscore",
        ));
    }
    Ok(())
}

/// Message of the 400 `validation_error` returned when a NEW username contains a rude word.
/// Stable machine-readable value: the frontend matches it to show a translated message.
pub const USERNAME_BLOCKED: &str = "USERNAME_BLOCKED";

/// Format check plus the rude-word filter of class names. Only for choosing a username
/// (registration); lookups of existing users must keep using [`validate_username`].
/// Digits and `_` are handled by the class-name folding (`k4k4`, `f_u_c_k`, `puta_99`).
pub fn validate_new_username(u: &str) -> Result<(), AppError> {
    validate_username(u)?;
    if crate::classroom::has_blocked_word(u) {
        return Err(AppError::validation(USERNAME_BLOCKED));
    }
    Ok(())
}

pub fn validate_email(e: &str) -> Result<(), AppError> {
    let ok = e.len() <= 254
        && !e.chars().any(|c| c.is_whitespace() || c.is_control())
        && match e.split_once('@') {
            Some((local, domain)) => {
                !local.is_empty()
                    && !domain.is_empty()
                    && !domain.contains('@')
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
            }
            None => false,
        };
    if ok {
        Ok(())
    } else {
        Err(AppError::validation("invalid email address"))
    }
}

pub fn validate_password(p: &str) -> Result<(), AppError> {
    let len = p.chars().count();
    if len < MIN_PASSWORD {
        return Err(AppError::validation(format!(
            "password must be at least {MIN_PASSWORD} characters"
        )));
    }
    if len > MAX_PASSWORD {
        return Err(AppError::validation("password is too long"));
    }
    Ok(())
}

fn with_cookie(
    status: StatusCode,
    cookie: axum::http::HeaderValue,
    envelope: UserEnvelope,
) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::SET_COOKIE, cookie);
    (status, headers, Json(envelope)).into_response()
}

#[derive(Deserialize)]
pub struct RegisterReq {
    email: String,
    username: String,
    password: String,
    locale: Option<String>,
    /// Since cycle 57; without it (an older app) the app asks later (`needs_age`).
    age: Option<Age>,
}

pub async fn register(
    State(st): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(req): ApiJson<RegisterReq>,
) -> AppResult<Response> {
    let email = req.email.trim().to_lowercase();
    let username = req.username.trim().to_string();
    validate_email(&email)?;
    validate_new_username(&username)?;
    validate_password(&req.password)?;
    let locale = register_locale(req.locale.as_deref())?;
    let age = req.age.map(Age::check).transpose()?;
    if !st.register_limiter.check(&format!("register:{ip}")) {
        return Err(AppError::RateLimited);
    }

    // Friendly pre-checks; the unique indexes are the real guard.
    let (email_taken, username_taken): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM users WHERE lower(email) = $1),
                EXISTS(SELECT 1 FROM users WHERE lower(username) = lower($2))",
    )
    .bind(&email)
    .bind(&username)
    .fetch_one(&st.pool)
    .await?;
    if email_taken {
        return Err(AppError::EmailTaken);
    }
    if username_taken {
        return Err(AppError::UsernameTaken);
    }

    let hash = a::hash_password(req.password).await?;
    let user: User = sqlx::query_as(&format!("{REGISTER_SQL} RETURNING {USER_COLUMNS}"))
        .bind(&email)
        .bind(&username)
        .bind(&hash)
        .bind(&locale)
        // Cycle 40: a new player gets a random friendly avatar (free parts only), stored at once.
        .bind(crate::avatar::Avatar::random().to_json())
        .bind(age.map(Group::key))
        .fetch_one(&st.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db) if db.constraint() == Some("users_email_key") => {
                AppError::EmailTaken
            }
            sqlx::Error::Database(db) if db.constraint() == Some("users_username_key") => {
                AppError::UsernameTaken
            }
            _ => e.into(),
        })?;

    let token = a::create_session(&st.pool, user.id).await?;
    tracing::info!(user_id = user.id, "user registered");
    Ok(with_cookie(
        StatusCode::CREATED,
        a::session_cookie(&token, st.config.cookie_secure),
        // A brand-new account has no friend requests or duels yet and today's daily challenge
        // is still to do.
        UserEnvelope::new(
            &user,
            0,
            0,
            true,
            crate::weekly::ProgressOut::empty(crate::weekly::today()),
        ),
    ))
}

#[derive(Deserialize)]
pub struct LoginReq {
    login: String,
    password: String,
}

/// The user with this email or username (`login` trimmed and in lower case).
pub(super) async fn find_by_login(pool: &PgPool, login: &str) -> AppResult<Option<User>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {USER_COLUMNS} FROM users WHERE lower(email) = $1 OR lower(username) = $1
         ORDER BY (lower(username) = $1) DESC LIMIT 1"
    ))
    .bind(login)
    .fetch_optional(pool)
    .await?)
}

pub async fn login(
    State(st): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(req): ApiJson<LoginReq>,
) -> AppResult<Response> {
    let login = req.login.trim().to_lowercase();
    if login.is_empty() || req.password.is_empty() {
        return Err(AppError::validation("login and password are required"));
    }
    if login.len() > 254 || req.password.chars().count() > MAX_PASSWORD {
        return Err(AppError::InvalidCredentials);
    }
    // Counted before the password check and taken back when it is right, so parallel guesses
    // cannot slip through (cycle 50). First: a blocked address adds no per-name entries.
    if !st.login_failure_limiter.check(&ip) {
        return Err(AppError::RateLimited);
    }
    if !st.login_limiter.check(&format!("{ip}|{login}")) {
        return Err(AppError::RateLimited);
    }
    let user = find_by_login(&st.pool, &login).await?;

    let ok = a::verify_password(
        req.password,
        user.as_ref().and_then(User::valid_password_hash),
    )
    .await?;
    let user = match (ok, user) {
        (true, Some(u)) => u,
        _ => return Err(AppError::InvalidCredentials),
    };
    st.login_failure_limiter.forgive(&ip);
    let token = a::create_session(&st.pool, user.id).await?;
    Ok(with_cookie(
        StatusCode::OK,
        a::session_cookie(&token, st.config.cookie_secure),
        UserEnvelope::load(&st.pool, &user).await?,
    ))
}

pub async fn logout(State(st): State<AppState>, headers: HeaderMap) -> AppResult<Response> {
    if let Some(token) = a::token_from_headers(&headers) {
        sqlx::query("DELETE FROM auth_sessions WHERE token_hash = $1")
            .bind(a::token_hash(&token))
            .execute(&st.pool)
            .await?;
    }
    let mut h = HeaderMap::new();
    h.insert(header::SET_COOKIE, a::clear_cookie(st.config.cookie_secure));
    Ok((StatusCode::NO_CONTENT, h).into_response())
}

pub async fn me(
    State(st): State<AppState>,
    AnyUser { user, .. }: AnyUser,
) -> AppResult<Json<UserEnvelope>> {
    Ok(Json(UserEnvelope::load(&st.pool, &user).await?))
}

#[derive(Deserialize)]
pub struct ChangePasswordReq {
    current_password: String,
    new_password: String,
}

pub async fn change_password(
    State(st): State<AppState>,
    AnyUser { user, token_hash }: AnyUser,
    ApiJson(req): ApiJson<ChangePasswordReq>,
) -> AppResult<Json<UserEnvelope>> {
    validate_password(&req.new_password)?;
    if req.new_password == req.current_password {
        return Err(AppError::validation(
            "the new password must be different from the current one",
        ));
    }
    if !st
        .login_limiter
        .check(&format!("change-password|{}", user.id))
    {
        return Err(AppError::RateLimited);
    }
    if !a::verify_password(req.current_password, user.valid_password_hash()).await? {
        return Err(AppError::InvalidCredentials);
    }
    let hash = a::hash_password(req.new_password).await?;
    let mut tx = st.pool.begin().await?;
    a::lock_caller(&mut tx, user.id).await?;
    // Replaced since it was checked (an administrator reset it meanwhile): the old one is no use.
    let unchanged: bool = sqlx::query_scalar("SELECT password_hash = $2 FROM users WHERE id = $1")
        .bind(user.id)
        .bind(&user.password_hash)
        .fetch_one(&mut *tx)
        .await?;
    if !unchanged {
        return Err(AppError::InvalidCredentials);
    }
    // The row gone (account deleted meanwhile) → 401, not 500.
    let updated: User = a::caller_row(
        sqlx::query_as(&format!(
            "UPDATE users SET password_hash = $1, must_change_password = FALSE,
                    temp_password_expires_at = NULL WHERE id = $2
             RETURNING {USER_COLUMNS}"
        ))
        .bind(&hash)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await,
    )?;
    // Log out every other device.
    sqlx::query("DELETE FROM auth_sessions WHERE user_id = $1 AND token_hash <> $2")
        .bind(user.id)
        .bind(&token_hash)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(UserEnvelope::load(&st.pool, &updated).await?))
}

/// Locale for a new account: exactly one of `LOCALES` (no trimming; `""` or padded values are
/// rejected), default `en` only when the field is omitted.
fn register_locale(locale: Option<&str>) -> AppResult<String> {
    match locale {
        None => Ok("en".to_string()),
        Some(l) if is_valid_locale(l) => Ok(l.to_string()),
        Some(_) => Err(AppError::validation(LOCALE_ERROR)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_locales() {
        for l in ["en", "es", "eu", "ca", "gl"] {
            assert_eq!(register_locale(Some(l)).unwrap(), l);
        }
        assert_eq!(register_locale(None).unwrap(), "en");
        // Empty, blank and whitespace-padded values are rejected (no trimming).
        for l in ["", "  ", " ca ", "ca ", " es", "eu\n"] {
            assert!(register_locale(Some(l)).is_err(), "{l:?}");
        }
        assert!(register_locale(Some("fr")).is_err());
        assert!(register_locale(Some("gl-ES")).is_err());
    }

    #[test]
    fn usernames() {
        assert!(validate_username("ana").is_ok());
        assert!(validate_username("Ana_99").is_ok());
        assert!(validate_username("ab").is_err());
        assert!(validate_username(&"a".repeat(25)).is_err());
        assert!(validate_username("ana!").is_err());
        assert!(validate_username("añá").is_err());
    }

    #[test]
    fn new_usernames_blocked_and_allowed() {
        for bad in [
            "fuck_you", "puta_99", "k4k4", "f_u_c_k", "MIERDA", "Mierda_1",
        ] {
            let e = validate_new_username(bad).unwrap_err();
            assert_eq!(e.to_string(), USERNAME_BLOCKED, "{bad:?}");
        }
        for ok in [
            "ana",
            "computadora_1",
            "Escunthorpe",
            "sexto_b",
            "pepito",
            "Ana_99",
        ] {
            assert!(validate_new_username(ok).is_ok(), "{ok:?}");
        }
        // Format errors keep the format message.
        let e = validate_new_username("a!").unwrap_err();
        assert_ne!(e.to_string(), USERNAME_BLOCKED);
    }

    #[test]
    fn lookup_validation_does_not_filter() {
        for existing in ["fuck_you", "puta_99", "MIERDA"] {
            assert!(validate_username(existing).is_ok(), "{existing:?}");
        }
    }

    #[test]
    fn emails() {
        assert!(validate_email("a@b.c").is_ok());
        assert!(validate_email("ab.c").is_err());
        assert!(validate_email("a@b").is_err());
        assert!(validate_email("a b@c.d").is_err());
        assert!(validate_email("@c.d").is_err());
    }

    #[test]
    fn passwords() {
        assert!(validate_password("12345678").is_ok());
        assert!(validate_password("1234567").is_err());
    }
}
