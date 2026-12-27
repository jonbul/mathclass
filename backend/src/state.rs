use crate::{
    auth::RateLimiter,
    config::{Config, Limit, RateLimits},
    live::hub::Hub,
};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    /// Login attempts per IP + login name, change-password per user (`RATE_LIMIT_LOGIN_*`).
    pub login_limiter: Arc<RateLimiter>,
    /// Failed logins per IP (`RATE_LIMIT_LOGIN_FAILURES_*`, cycle 50).
    pub login_failure_limiter: Arc<RateLimiter>,
    /// Registrations per IP (`RATE_LIMIT_REGISTER_*`).
    pub register_limiter: Arc<RateLimiter>,
    /// Friend request creation per user (`RATE_LIMIT_FRIEND_REQUESTS_*`).
    pub friend_request_limiter: Arc<RateLimiter>,
    /// `DELETE /api/me` attempts per user (`RATE_LIMIT_DELETE_ACCOUNT_*`).
    pub delete_account_limiter: Arc<RateLimiter>,
    /// `GET /api/me/export` downloads per user (`RATE_LIMIT_EXPORT_*`).
    pub export_limiter: Arc<RateLimiter>,
    /// Class code attempts per user (`RATE_LIMIT_CLASS_JOIN_*`, cycle 33).
    pub class_join_limiter: Arc<RateLimiter>,
    /// Class writes per teacher (`RATE_LIMIT_CLASS_WRITES_*`, cycle 33).
    pub class_write_limiter: Arc<RateLimiter>,
    /// Assignment writes per teacher (`RATE_LIMIT_ASSIGNMENTS_*`, cycle 33).
    pub assignment_limiter: Arc<RateLimiter>,
    /// Worksheets per user (`RATE_LIMIT_WORKSHEETS_*`, cycle 38).
    pub worksheet_limiter: Arc<RateLimiter>,
    /// Offline packs per user (`RATE_LIMIT_OFFLINE_PACK_*`, cycle 41).
    pub offline_pack_limiter: Arc<RateLimiter>,
    /// Password resets per administrator (`RATE_LIMIT_PASSWORD_RESET_*`, cycle 47).
    pub password_reset_limiter: Arc<RateLimiter>,
    /// Live Match code lookups and connections per user (`RATE_LIMIT_LIVE_JOIN_*`, cycle 51).
    pub live_join_limiter: Arc<RateLimiter>,
    /// Live Match rooms created per user (`RATE_LIMIT_LIVE_CREATE_*`, cycle 51).
    pub live_create_limiter: Arc<RateLimiter>,
    /// Live Match previews without a session, per IP (`RATE_LIMIT_LIVE_GUEST_LOOKUP_*`, cycle 52).
    pub live_guest_lookup_limiter: Arc<RateLimiter>,
    /// Live Match guest tokens per IP (`RATE_LIMIT_LIVE_GUEST_JOIN_*`, cycle 52).
    pub live_guest_join_limiter: Arc<RateLimiter>,
    /// The list of open rooms, per user (`RATE_LIMIT_LIVE_OPEN_*`, cycle 55).
    pub live_open_limiter: Arc<RateLimiter>,
    /// The open Live Match rooms (cycle 51).
    pub live: Arc<Hub>,
}

fn limiter(l: Limit) -> Arc<RateLimiter> {
    Arc::new(RateLimiter::new(l.max, l.window))
}

impl AppState {
    /// State with fresh limiters built from `config.rate_limits`.
    pub fn new(pool: PgPool, config: Config) -> Self {
        let RateLimits {
            login,
            login_failures,
            register,
            friend_requests,
            delete_account,
            export,
            class_join,
            class_writes,
            assignments,
            worksheets,
            offline_pack,
            password_reset,
            live_join,
            live_create,
            live_guest_lookup,
            live_guest_join,
            live_open,
        } = config.rate_limits;
        Self {
            live: Hub::new(pool.clone()),
            pool,
            config: Arc::new(config),
            login_limiter: limiter(login),
            login_failure_limiter: limiter(login_failures),
            register_limiter: limiter(register),
            friend_request_limiter: limiter(friend_requests),
            delete_account_limiter: limiter(delete_account),
            export_limiter: limiter(export),
            class_join_limiter: limiter(class_join),
            class_write_limiter: limiter(class_writes),
            assignment_limiter: limiter(assignments),
            worksheet_limiter: limiter(worksheets),
            offline_pack_limiter: limiter(offline_pack),
            password_reset_limiter: limiter(password_reset),
            live_join_limiter: limiter(live_join),
            live_create_limiter: limiter(live_create),
            live_guest_lookup_limiter: limiter(live_guest_lookup),
            live_guest_join_limiter: limiter(live_guest_join),
            live_open_limiter: limiter(live_open),
        }
    }
}
