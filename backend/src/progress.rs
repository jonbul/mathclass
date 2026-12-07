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

/// A user's progress on one skill. Every entry of the map returned by [`load_progress`] is a
/// *practised* skill (progress row or finished session), which keeps it unlocked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SkillProgress {
    pub stars: i16,
    pub best_score: i32,
    /// Fastest finished session with >= 1 star, in ms.
    pub best_time_ms: Option<i64>,
}

pub struct Curriculum {
    pub worlds: Vec<WorldRow>,
    /// Skills ordered by (world order, skill order).
    pub skills: Vec<SkillRow>,
}

impl Curriculum {
    /// Unlock structure; `exam_worlds` = world ids unlocked by a passed exam.
    pub fn structure(&self, exam_worlds: &HashSet<i32>) -> Vec<WorldSkills> {
        self.worlds
            .iter()
            .map(|w| WorldSkills {
                skill_ids: self.world_skill_ids(w.id),
                exam_unlocked: exam_worlds.contains(&w.id),
            })
            .collect()
    }

    /// Skill ids of one world, in order.
    pub fn world_skill_ids(&self, world_id: i32) -> Vec<i32> {
        self.skills
            .iter()
            .filter(|s| s.world_id == world_id)
            .map(|s| s.id)
            .collect()
    }

    pub fn unlocked(&self, progress: &UserProgress) -> HashSet<i32> {
        let stars: HashMap<i32, i16> = progress.skills.iter().map(|(k, v)| (*k, v.stars)).collect();
        let practised: HashSet<i32> = progress.skills.keys().copied().collect();
        unlocked_skills(&self.structure(&progress.exam_worlds), &stars, &practised)
    }
}

/// Everything the unlock rule needs about one user.
#[derive(Debug, Clone, Default)]
pub struct UserProgress {
    /// Practised skills (see [`SkillProgress`]).
    pub skills: HashMap<i32, SkillProgress>,
    /// Worlds unlocked by a passed skip exam.
    pub exam_worlds: HashSet<i32>,
}

impl UserProgress {
    pub fn get(&self, skill_id: &i32) -> Option<&SkillProgress> {
        self.skills.get(skill_id)
    }
}

/// Worlds the user unlocked by exam.
pub const WORLD_UNLOCKS_SQL: &str = "SELECT world_id FROM world_unlocks WHERE user_id = $1";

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

/// Per-skill progress rows plus skills with a finished practice session but no row (stars 0).
/// "Fix my mistakes" sessions never make a skill "practised" (cycle 16).
const PROGRESS_SQL: &str = "SELECT skill_id, stars, best_score, best_time_ms
     FROM skill_progress WHERE user_id = $1
     UNION ALL
     SELECT DISTINCT s.skill_id, 0::SMALLINT, 0, NULL::BIGINT
     FROM practice_sessions s
     WHERE s.user_id = $1 AND s.finished_at IS NOT NULL AND s.kind = 'practice'
       AND NOT EXISTS (SELECT 1 FROM skill_progress sp
                       WHERE sp.user_id = $1 AND sp.skill_id = s.skill_id)";

/// Best time backfill from finished sessions with >= 1 star (`finished_at - created_at`).
/// Idempotent: only ever lowers `best_time_ms` (or fills NULL) to the minimum that the sessions
/// justify, so re-running changes nothing.
pub const BEST_TIME_BACKFILL_SQL: &str = "UPDATE skill_progress sp
     SET best_time_ms = b.ms
     FROM (SELECT user_id, skill_id,
                  MIN(GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)) AS ms
           FROM practice_sessions
           WHERE finished_at IS NOT NULL AND stars >= 1 AND kind = 'practice'
           GROUP BY user_id, skill_id) b
     WHERE sp.user_id = b.user_id AND sp.skill_id = b.skill_id
       AND (sp.best_time_ms IS NULL OR sp.best_time_ms > b.ms)";

pub async fn backfill_best_times(pool: &sqlx::PgPool) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(BEST_TIME_BACKFILL_SQL)
        .execute(pool)
        .await?
        .rows_affected())
}

/// Per-skill progress plus the worlds unlocked by exam.
pub async fn load_progress(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
) -> Result<UserProgress, sqlx::Error> {
    let skills = load_skill_progress(&mut *conn, user_id).await?;
    let exam_worlds: HashSet<i32> = sqlx::query_scalar::<_, i32>(WORLD_UNLOCKS_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
    Ok(UserProgress {
        skills,
        exam_worlds,
    })
}

pub async fn load_skill_progress<'e>(
    ex: impl PgExecutor<'e>,
    user_id: i64,
) -> Result<HashMap<i32, SkillProgress>, sqlx::Error> {
    let rows: Vec<(i32, i16, i32, Option<i64>)> = sqlx::query_as(PROGRESS_SQL)
        .bind(user_id)
        .fetch_all(ex)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(id, stars, best_score, best_time_ms)| {
            (
                id,
                SkillProgress {
                    stars,
                    best_score,
                    best_time_ms,
                },
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Cycle 16: a "Fix my mistakes" session never makes a skill practised (it could carry a
    /// skill that is locked by the time it finishes) nor sets a best time.
    #[test]
    fn mistakes_sessions_are_not_practice_progress() {
        assert!(norm(PROGRESS_SQL).contains("AND s.kind = 'practice'"));
        assert!(norm(BEST_TIME_BACKFILL_SQL).contains("AND kind = 'practice'"));
    }

    #[test]
    fn practised_includes_finished_sessions_without_progress() {
        let s = norm(PROGRESS_SQL);
        assert!(s.contains("FROM skill_progress WHERE user_id = $1"));
        assert!(s.contains("finished_at IS NOT NULL"));
        assert!(s.contains("NOT EXISTS"));
    }

    #[test]
    fn best_time_backfill_is_idempotent_and_star_filtered() {
        let s = norm(BEST_TIME_BACKFILL_SQL);
        assert!(s.contains("finished_at IS NOT NULL AND stars >= 1"), "{s}");
        assert!(s.contains("MIN("), "{s}");
        // Only updates when it improves (or fills NULL): a second run touches no row.
        assert!(
            s.contains("(sp.best_time_ms IS NULL OR sp.best_time_ms > b.ms)"),
            "{s}"
        );
        assert!(s.contains("finished_at - created_at"));
        assert!(!s.contains("INSERT"), "never creates progress rows");
    }

    #[test]
    fn grandfathered_progress_keeps_skills_unlocked() {
        let t = || Json(L10n::new("a", "b", "c", "d", "e"));
        let world = |id: i32| WorldRow {
            id,
            key: format!("w{id}"),
            ord: id,
            title: t(),
            description: t(),
        };
        let skill = |id: i32, world_id: i32| SkillRow {
            id,
            key: format!("s{id}"),
            world_id,
            ord: id,
            title: t(),
            description: t(),
        };
        let cur = Curriculum {
            worlds: vec![world(1), world(2)],
            skills: vec![skill(10, 1), skill(11, 1), skill(20, 2)],
        };
        let p = |stars: i16| SkillProgress {
            stars,
            ..Default::default()
        };
        let up = |skills: HashMap<i32, SkillProgress>| UserProgress {
            skills,
            exam_worlds: HashSet::new(),
        };
        assert_eq!(cur.unlocked(&up(HashMap::new())), HashSet::from([10]));
        // 1 star: next stays locked unless already practised.
        assert_eq!(
            cur.unlocked(&up(HashMap::from([(10, p(1))]))),
            HashSet::from([10])
        );
        assert_eq!(
            cur.unlocked(&up(HashMap::from([(10, p(1)), (11, p(0))]))),
            HashSet::from([10, 11])
        );
        assert_eq!(
            cur.unlocked(&up(HashMap::from([(10, p(2)), (11, p(2))]))),
            HashSet::from([10, 11, 20])
        );
        // A world passed by exam: its skills open without stars or practice.
        let exam = UserProgress {
            skills: HashMap::new(),
            exam_worlds: HashSet::from([2]),
        };
        assert_eq!(cur.unlocked(&exam), HashSet::from([10, 20]));
        assert!(WORLD_UNLOCKS_SQL.contains("FROM world_unlocks WHERE user_id = $1"));
    }
}
