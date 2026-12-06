use crate::{
    auth::CurrentUser,
    error::AppResult,
    l10n::L10n,
    progress::{load_curriculum, load_progress},
    state::AppState,
};
use axum::{extract::State, Json};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Serialize)]
pub struct SkillOut {
    id: i32,
    key: String,
    order: i32,
    title: L10n,
    description: L10n,
    unlocked: bool,
    stars: i16,
    best_score: i32,
    best_time_ms: Option<i64>,
    lesson_seen: bool,
}

#[derive(Serialize)]
pub struct WorldOut {
    id: i32,
    key: String,
    order: i32,
    title: L10n,
    description: L10n,
    unlocked: bool,
    skills: Vec<SkillOut>,
}

#[derive(Serialize)]
pub struct CurriculumOut {
    worlds: Vec<WorldOut>,
}

pub async fn get_curriculum(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<CurriculumOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let progress = load_progress(&st.pool, user.id).await?;
    let unlocked = cur.unlocked(&progress);
    let seen: HashSet<i32> = sqlx::query_scalar::<_, i32>(super::lessons::LESSONS_SEEN_SQL)
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?
        .into_iter()
        .collect();

    let worlds = cur
        .worlds
        .iter()
        .map(|w| {
            let skills: Vec<SkillOut> = cur
                .skills
                .iter()
                .filter(|s| s.world_id == w.id)
                .map(|s| {
                    let p = progress.get(&s.id).copied().unwrap_or_default();
                    SkillOut {
                        id: s.id,
                        key: s.key.clone(),
                        order: s.ord,
                        title: s.title.0.clone(),
                        description: s.description.0.clone(),
                        unlocked: unlocked.contains(&s.id),
                        stars: p.stars,
                        best_score: p.best_score,
                        best_time_ms: p.best_time_ms,
                        lesson_seen: seen.contains(&s.id),
                    }
                })
                .collect();
            WorldOut {
                id: w.id,
                key: w.key.clone(),
                order: w.ord,
                title: w.title.0.clone(),
                description: w.description.0.clone(),
                unlocked: skills.first().is_some_and(|s| s.unlocked),
                skills,
            }
        })
        .collect();
    Ok(Json(CurriculumOut { worlds }))
}
