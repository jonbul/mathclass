use crate::state::AppState;
use axum::{extract::State, Json};
use serde_json::{json, Value};

pub async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": state.config.app_version,
        // Matches being played: ops/deploy.sh waits for them.
        "live_matches": state.live.playing(),
    }))
}
