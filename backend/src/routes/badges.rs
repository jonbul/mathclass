use crate::{
    auth::CurrentUser,
    badges::{self, BadgeOut},
    error::AppResult,
    state::AppState,
};
use axum::{extract::State, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct BadgesOut {
    badges: Vec<BadgeOut>,
}

pub async fn list(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<BadgesOut>> {
    let mut conn = st.pool.acquire().await?;
    let facts = badges::load_facts(&mut conn, user.id).await?;
    let earned = badges::load_earned(&mut conn, user.id).await?;
    Ok(Json(BadgesOut {
        badges: badges::badge_list(&facts, &earned),
    }))
}
