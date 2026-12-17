//! Printable worksheets (cycle 38): `GET /skills/{id}/worksheet?count=&seed=`.
//!
//! A pure read: it never writes anything (no session, progress, XP, streak, goals, mistakes,
//! `is_new`…). See `crate::worksheet` and docs/API.md "Worksheets".

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    l10n::L10n,
    progress::{load_curriculum, load_progress},
    state::AppState,
    worksheet::{self, WorksheetQuestion},
};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct WorksheetQuery {
    count: Option<String>,
    seed: Option<String>,
}

#[derive(Serialize)]
pub struct WorldOut {
    id: i32,
    key: String,
    title: L10n,
}

#[derive(Serialize)]
pub struct WorksheetOut {
    skill_id: i32,
    skill_key: String,
    title: L10n,
    world: WorldOut,
    seed: String,
    count: usize,
    instructions: L10n,
    questions: Vec<WorksheetQuestion>,
}

pub async fn get_worksheet(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(skill_id): Path<String>,
    Query(q): Query<WorksheetQuery>,
) -> AppResult<Json<WorksheetOut>> {
    // Every call counts, before anything else is looked at.
    if !st
        .worksheet_limiter
        .check(&format!("worksheet|{}", user.id))
    {
        return Err(AppError::RateLimited);
    }
    let count = worksheet::parse_count(q.count.as_deref()).map_err(AppError::validation)?;
    let seed = worksheet::parse_seed(q.seed.as_deref()).map_err(AppError::validation)?;
    let skill_id: i32 = skill_id
        .trim()
        .parse()
        .map_err(|_| AppError::not_found("skill not found"))?;
    let cur = load_curriculum(&st.pool).await?;
    let skill = cur
        .skills
        .iter()
        .find(|s| s.id == skill_id)
        .ok_or_else(|| AppError::not_found("skill not found"))?;
    // Teachers may print any skill; everybody else only unlocked ones.
    if !user.is_teacher {
        let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
        if !cur.unlocked(&progress).contains(&skill_id) {
            return Err(AppError::forbidden("this skill is still locked"));
        }
    }
    let world = cur
        .worlds
        .iter()
        .find(|w| w.id == skill.world_id)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("no world for skill {}", skill.key)))?;
    let seed = seed.unwrap_or_else(|| worksheet::new_seed(&mut rand::thread_rng()));
    let questions = worksheet::questions(&skill.key, &seed, count).ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!("no generator for skill {}", skill.key))
    })?;
    Ok(Json(WorksheetOut {
        skill_id,
        skill_key: skill.key.clone(),
        title: skill.title.0.clone(),
        world: WorldOut {
            id: world.id,
            key: world.key.clone(),
            title: world.title.0.clone(),
        },
        seed,
        count,
        instructions: worksheet::sheet_instructions(),
        questions,
    }))
}
