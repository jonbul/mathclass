use crate::{
    auth::RateLimiter,
    config::{Config, Limit, RateLimits},
};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Login attempts per IP + login name, change-password per user (`RATE_LIMIT_LOGIN_*`).
    pub login_limiter: Arc<RateLimiter>,
    /// Registrations per IP (`RATE_LIMIT_REGISTER_*`).
    pub register_limiter: Arc<RateLimiter>,
    /// Friend request creation per user (`RATE_LIMIT_FRIEND_REQUESTS_*`).
    pub friend_request_limiter: Arc<RateLimiter>,
    /// `DELETE /api/me` attempts per user (`RATE_LIMIT_DELETE_ACCOUNT_*`).
    pub delete_account_limiter: Arc<RateLimiter>,
    /// `GET /api/me/export` downloads per user (`RATE_LIMIT_EXPORT_*`).
    pub export_limiter: Arc<RateLimiter>,
}

fn limiter(l: Limit) -> Arc<RateLimiter> {
    Arc::new(RateLimiter::new(l.max, l.window))
}

impl AppState {
    /// State with fresh limiters built from `config.rate_limits`.
    pub fn new(pool: PgPool, config: Config) -> Self {
        let RateLimits {
            login,
            register,
            friend_requests,
            delete_account,
            export,
        } = config.rate_limits;
        Self {
            pool,
            config: Arc::new(config),
            login_limiter: limiter(login),
            register_limiter: limiter(register),
            friend_request_limiter: limiter(friend_requests),
            delete_account_limiter: limiter(delete_account),
            export_limiter: limiter(export),
        }
    }
}
