//! HTTP routes under `/api`.

mod auth;
mod claude;
mod curriculum;
mod health;
mod me;
mod sessions;

use crate::{error::not_found_fallback, state::AppState};
use axum::{
    routing::{get, patch, post},
    Router,
};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health))
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/change-password", post(auth::change_password))
        .route("/me", patch(me::update_me))
        .route("/me/stats", get(me::stats))
        .route("/curriculum", get(curriculum::get_curriculum))
        .route("/skills/{skill_id}/sessions", post(sessions::start))
        .route("/sessions/{session_id}/answer", post(sessions::answer))
        .route("/sessions/{session_id}/finish", post(sessions::finish))
        .route("/claude/status", get(claude::status))
        .route("/claude/control", post(claude::control))
        .fallback(not_found_fallback);

    Router::new()
        .nest("/api", api)
        .fallback(not_found_fallback)
        .with_state(state)
}
