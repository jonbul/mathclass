use crate::{
    auth::AdminUser,
    claude_state::{self, ClaudeStatus, Control},
    error::{ApiJson, AppError, AppResult},
    state::AppState,
};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

pub async fn status(State(st): State<AppState>, AdminUser(_): AdminUser) -> Json<ClaudeStatus> {
    Json(claude_state::read_all(&st.config.claude_state_dir).await)
}

#[derive(Deserialize)]
pub struct ControlReq {
    action: String,
}

#[derive(Serialize)]
pub struct ControlOut {
    control: Control,
}

pub async fn control(
    State(st): State<AppState>,
    AdminUser(user): AdminUser,
    ApiJson(req): ApiJson<ControlReq>,
) -> AppResult<Json<ControlOut>> {
    let stop_requested = match req.action.as_str() {
        "stop_after_current" => true,
        "resume" => false,
        _ => {
            return Err(AppError::validation(
                "action must be stop_after_current or resume",
            ))
        }
    };
    let control = Control {
        stop_requested,
        updated_at: Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
        updated_by: Some(user.username.clone()),
    };
    claude_state::write_control(&st.config.claude_state_dir, &control)
        .await
        .map_err(|e| AppError::Internal(e.context("writing control.json")))?;
    tracing::info!(by = %user.username, stop_requested, "claude control updated");
    Ok(Json(ControlOut { control }))
}
