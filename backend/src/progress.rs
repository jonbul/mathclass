//! DB helpers: curriculum structure + a user's per-skill progress and unlock state.

use crate::{
    game::{unlocked_skills, WorldSkills},
    l10n::L10n,
};
use sqlx::{types::Json, PgExecutor};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WorldRow {
    pub id: i32,
    pub key: String,
    pub ord: i32,
    pub title: Json<L10n>,
    pub description: Json<L10n>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SkillRow {
    pub id: i32,
    pub key: String,
    pub world_id: i32,
    pub ord: i32,
    pub title: Json<L10n>,
    pub description: Json<L10n>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SkillProgress {
    pub stars: i16,
    pub best_score: i32,
}

pub struct Curriculum {
    pub worlds: Vec<WorldRow>,
    /// Skills ordered by (world order, skill order).
    pub skills: Vec<SkillRow>,
}

impl Curriculum {
    pub fn structure(&self) -> Vec<WorldSkills> {
        self.worlds
            .iter()
            .map(|w| WorldSkills {
                skill_ids: self
                    .skills
                    .iter()
                    .filter(|s| s.world_id == w.id)
                    .map(|s| s.id)
                    .collect(),
            })
            .collect()
    }

    pub fn unlocked(&self, progress: &HashMap<i32, SkillProgress>) -> HashSet<i32> {
        let stars: HashMap<i32, i16> = progress.iter().map(|(k, v)| (*k, v.stars)).collect();
        unlocked_skills(&self.structure(), &stars)
    }
}

pub async fn load_curriculum<'e>(
    ex: impl PgExecutor<'e> + Copy,
) -> Result<Curriculum, sqlx::Error> {
    let worlds: Vec<WorldRow> =
        sqlx::query_as("SELECT id, key, ord, title, description FROM worlds ORDER BY ord, id")
            .fetch_all(ex)
            .await?;
    let skills: Vec<SkillRow> = sqlx::query_as(
        "SELECT s.id, s.key, s.world_id, s.ord, s.title, s.description
         FROM skills s JOIN worlds w ON w.id = s.world_id
         ORDER BY w.ord, w.id, s.ord, s.id",
    )
    .fetch_all(ex)
    .await?;
    Ok(Curriculum { worlds, skills })
}

pub async fn load_progress<'e>(
    ex: impl PgExecutor<'e>,
    user_id: i64,
) -> Result<HashMap<i32, SkillProgress>, sqlx::Error> {
    let rows: Vec<(i32, i16, i32)> =
        sqlx::query_as("SELECT skill_id, stars, best_score FROM skill_progress WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(ex)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, stars, best_score)| (id, SkillProgress { stars, best_score }))
        .collect())
}
