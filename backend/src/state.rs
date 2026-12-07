use crate::{auth::RateLimiter, config::Config};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Login attempts per IP + login name.
    pub login_limiter: Arc<RateLimiter>,
    /// Registrations per IP.
    pub register_limiter: Arc<RateLimiter>,
    /// Friend request creation per user (`friends::REQUESTS_PER_HOUR`).
    pub friend_request_limiter: Arc<RateLimiter>,
    /// `DELETE /api/me` attempts per user (`account::DELETE_ATTEMPTS`).
    pub delete_account_limiter: Arc<RateLimiter>,
    /// `GET /api/me/export` downloads per user (`account::EXPORTS`).
    pub export_limiter: Arc<RateLimiter>,
}
