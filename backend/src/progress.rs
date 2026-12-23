//! DB helpers: curriculum structure + a user's per-skill progress and unlock state.

use crate::{
    curriculum::is_extra_skill,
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
    /// Unlock structure; `exam_worlds` = world ids skipped by a passed exam.
    pub fn structure(&self, exam_worlds: &HashSet<i32>) -> Vec<WorldSkills> {
        self.worlds
            .iter()
            .map(|w| WorldSkills {
                skill_ids: self.world_skill_ids(w.id),
                exam_unlocked: exam_worlds.contains(&w.id),
                extra_ids: self
                    .skills
                    .iter()
                    .filter(|s| s.world_id == w.id && is_extra_skill(&s.key))
                    .map(|s| s.id)
                    .collect(),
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

    /// World ids that are completed: at least one skill, every non-extra skill with >= 2 stars
    /// (the same rule that opens the next world). A world skipped by exam is not "completed"
    /// here: its exam is simply `passed`.
    pub fn completed_worlds(&self, progress: &UserProgress) -> HashSet<i32> {
        self.worlds
            .iter()
            .zip(self.structure(&HashSet::new()))
            .filter(|(_, w)| !w.skill_ids.is_empty())
            .filter(|(_, w)| {
                w.skill_ids
                    .iter()
                    .filter(|id| !w.extra_ids.contains(id))
                    .all(|id| {
                        progress.get(id).map(|p| p.stars).unwrap_or(0) >= crate::game::UNLOCK_STARS
                    })
            })
            .map(|(w, _)| w.id)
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

const WORLDS_SQL: &str = "SELECT id, key, ord, title, description FROM worlds ORDER BY ord, id";
const SKILLS_SQL: &str = "SELECT s.id, s.key, s.world_id, s.ord, s.title, s.description
     FROM skills s JOIN worlds w ON w.id = s.world_id
     ORDER BY w.ord, w.id, s.ord, s.id";

pub async fn load_curriculum<'e>(
    ex: impl PgExecutor<'e> + Copy,
) -> Result<Curriculum, sqlx::Error> {
    let worlds: Vec<WorldRow> = sqlx::query_as(WORLDS_SQL).fetch_all(ex).await?;
    let skills: Vec<SkillRow> = sqlx::query_as(SKILLS_SQL).fetch_all(ex).await?;
    Ok(Curriculum { worlds, skills })
}

/// [`load_curriculum`] inside a transaction / on one connection (cycle 33: badge facts).
pub async fn load_curriculum_conn(
    conn: &mut sqlx::PgConnection,
) -> Result<Curriculum, sqlx::Error> {
    let worlds: Vec<WorldRow> = sqlx::query_as(WORLDS_SQL).fetch_all(&mut *conn).await?;
    let skills: Vec<SkillRow> = sqlx::query_as(SKILLS_SQL).fetch_all(&mut *conn).await?;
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
           WHERE finished_at IS NOT NULL AND stars >= 1 AND kind = 'practice' AND NOT offline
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

    /// The real curriculum as the database holds it after cycle 26: the old skills keep their
    /// ids (1..=64, seeded first), the extra skills get new ids (seeded later) but sit at the end
    /// of their worlds (since cycle 37 one sits in the middle of world 8). `with_extras: false`
    /// = the database before them.
    fn real_curriculum(with_extras: bool) -> Curriculum {
        use crate::curriculum::WORLDS;
        let t = || Json(L10n::new("a", "b", "c", "d", "e"));
        let mut old_id = 0;
        let mut extra_id = 1000;
        let mut worlds = Vec::new();
        let mut skills = Vec::new();
        for (wi, w) in WORLDS.iter().enumerate() {
            let wid = wi as i32 + 1;
            worlds.push(WorldRow {
                id: wid,
                key: w.key.into(),
                ord: wid,
                title: t(),
                description: t(),
            });
            for (si, sk) in w.skills.iter().enumerate() {
                let extra = is_extra_skill(sk.key);
                if extra && !with_extras {
                    continue;
                }
                let id = if extra {
                    extra_id += 1;
                    extra_id
                } else {
                    old_id += 1;
                    old_id
                };
                skills.push(SkillRow {
                    id,
                    key: sk.key.into(),
                    world_id: wid,
                    ord: si as i32 + 1,
                    title: t(),
                    description: t(),
                });
            }
        }
        Curriculum { worlds, skills }
    }

    /// Cycle 26 owner rule: adding skills at the end of worlds never re-locks anything a player
    /// had unlocked (worlds, skills), whatever their stars, practised skills or exams.
    #[test]
    fn extra_skills_never_relock_existing_players() {
        let before = real_curriculum(false);
        let after = real_curriculum(true);
        assert_eq!(before.skills.len(), 98);
        assert_eq!(after.skills.len(), 113);
        // Cycle 37: the inserted skill sits between `angles` and `pythagoras` and is marked
        // extra too (it gates neither `pythagoras` nor world 9).
        for k in crate::curriculum::INSERTED_SKILLS {
            let i = after.skills.iter().position(|s| s.key == *k).unwrap();
            assert_eq!(after.skills[i - 1].key, "angles");
            assert_eq!(after.skills[i + 1].key, "pythagoras");
            let s = &after.skills[i];
            let st = after.structure(&HashSet::new());
            assert!(st[s.world_id as usize - 1].extra_ids.contains(&s.id), "{k}");
        }
        // Every appended skill (cycles 26 and 45) comes after all the old ones of its world and is
        // marked in the structure; the word problems are the last.
        let appended = crate::curriculum::EXTRA_SKILLS
            .iter()
            .chain(crate::curriculum::STORY_SKILLS)
            .chain(crate::curriculum::LINPROG_SKILLS);
        for k in appended {
            let s = after.skills.iter().find(|s| s.key == *k).unwrap();
            let ids = after.world_skill_ids(s.world_id);
            let at = ids.iter().position(|i| *i == s.id).unwrap();
            assert!(
                ids[at..].iter().all(|i| *i >= 1000),
                "{k} is not at the end"
            );
            if crate::curriculum::STORY_SKILLS.contains(k) {
                assert_eq!(ids.last(), Some(&s.id), "{k} is not last");
            }
            let st = after.structure(&HashSet::new());
            assert!(st[s.world_id as usize - 1].extra_ids.contains(&s.id), "{k}");
        }
        let old_ids: Vec<i32> = before.skills.iter().map(|s| s.id).collect();
        let worlds_open = |c: &Curriculum, u: &HashSet<i32>| -> Vec<bool> {
            c.worlds
                .iter()
                .map(|w| {
                    c.world_skill_ids(w.id)
                        .first()
                        .is_some_and(|f| u.contains(f))
                })
                .collect()
        };
        let check = |prog: &UserProgress, what: &str| {
            let u0 = before.unlocked(prog);
            let u1 = after.unlocked(prog);
            assert!(
                u0.is_subset(&u1),
                "{what}: re-locked {:?}",
                u0.difference(&u1)
            );
            // The old skills unlock exactly as before.
            let u1_old: HashSet<i32> = u1.iter().copied().filter(|i| *i < 1000).collect();
            assert_eq!(u0, u1_old, "{what}");
            assert_eq!(
                worlds_open(&before, &u0),
                worlds_open(&after, &u1),
                "{what}"
            );
        };
        let p = |stars: i16| SkillProgress {
            stars,
            ..Default::default()
        };
        // A player at every point of the 2-star path: the first k old skills at 2 stars (the
        // player who finished world N and opened N+1 without playing it is among them).
        for k in 0..=old_ids.len() {
            let skills: HashMap<i32, SkillProgress> =
                old_ids[..k].iter().map(|id| (*id, p(2))).collect();
            let prog = UserProgress {
                skills,
                exam_worlds: HashSet::new(),
            };
            check(&prog, &format!("first {k} skills at 2 stars"));
            // …who also played the next skill once (1 star) — grandfathered.
            if k < old_ids.len() {
                let mut prog = prog.clone();
                prog.skills.insert(old_ids[k], p(1));
                check(&prog, &format!("first {k} + one 1-star"));
            }
        }
        // Mixed stars and exams, deterministic pseudo-random patterns.
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        for case in 0..400 {
            let mut skills = HashMap::new();
            for id in &old_ids {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                match x % 5 {
                    0 => {}
                    1 => {
                        skills.insert(*id, p(1));
                    }
                    _ => {
                        skills.insert(*id, p(2 + (x % 2) as i16));
                    }
                }
            }
            let exam_worlds: HashSet<i32> =
                (1..=12).filter(|w| (x >> w).is_multiple_of(7)).collect();
            check(
                &UserProgress {
                    skills,
                    exam_worlds,
                },
                &format!("case {case}"),
            );
        }
        // A player who finished world 2 (old skills) sees money_change unlocked and world 3 open.
        let n2: usize = before.world_skill_ids(1).len() + before.world_skill_ids(2).len();
        let prog = UserProgress {
            skills: old_ids[..n2].iter().map(|id| (*id, p(2))).collect(),
            exam_worlds: HashSet::new(),
        };
        let u = after.unlocked(&prog);
        let money = after
            .skills
            .iter()
            .find(|s| s.key == "money_change")
            .unwrap();
        assert!(u.contains(&money.id));
        let id = |k: &str| after.skills.iter().find(|s| s.key == k).unwrap().id;
        // Cycle 45: the word problems open from the same skill, not from money_change.
        assert!(u.contains(&id("problems_add_sub")) && !u.contains(&id("problems_mul_div")));
        assert!(u.contains(&after.world_skill_ids(3)[0]));
    }

    /// Cycle 45: a player who had every skill of the 90 (and one who had only what opens the
    /// next world) keeps every world completed and open with the word problems still unplayed;
    /// passing or failing them changes neither.
    #[test]
    fn word_problems_keep_finished_worlds_finished() {
        let cur = real_curriculum(true);
        let is_story = |k: &str| crate::curriculum::STORY_SKILLS.contains(&k);
        let p = |stars: i16| SkillProgress {
            stars,
            ..Default::default()
        };
        let with = |story: Option<i16>, extras: bool| UserProgress {
            skills: cur
                .skills
                .iter()
                .filter(|s| extras || !is_extra_skill(&s.key) || is_story(&s.key))
                .filter_map(|s| match (is_story(&s.key), story) {
                    (false, _) => Some((s.id, p(2))),
                    (true, Some(n)) => Some((s.id, p(n))),
                    (true, None) => None,
                })
                .collect(),
            exam_worlds: HashSet::new(),
        };
        let every_world: HashSet<i32> = cur.worlds.iter().map(|w| w.id).collect();
        let every_skill: HashSet<i32> = cur.skills.iter().map(|s| s.id).collect();
        for extras in [true, false] {
            for story in [None, Some(0), Some(1), Some(3)] {
                let prog = with(story, extras);
                assert_eq!(cur.completed_worlds(&prog), every_world);
                assert_eq!(
                    cur.unlocked(&prog),
                    every_skill,
                    "the new ones are open too"
                );
            }
        }
        // A world skipped by its exam opens its word problems, and the next world, as before.
        for (k, w) in [("problems_add_sub", 2), ("problems_fractions", 4)] {
            let prog = UserProgress {
                skills: HashMap::new(),
                exam_worlds: HashSet::from([w]),
            };
            let u = cur.unlocked(&prog);
            let s = cur.skills.iter().find(|s| s.key == k).unwrap();
            assert_eq!(s.world_id, w);
            assert!(u.contains(&s.id) && u.contains(&cur.world_skill_ids(w + 1)[0]));
        }
    }

    /// Cycle 49: a player who had finished world 17 (with or without world 18) before linear
    /// programming keeps world 17 completed and world 18 open with the three skills unplayed, failed
    /// or passed; they are open at once. Who skipped world 17 by its exam gets them open too.
    #[test]
    fn linear_programming_keeps_world_17_finished() {
        let cur = real_curriculum(true);
        let id = |k: &str| cur.skills.iter().find(|s| s.key == k).unwrap().id;
        let new: Vec<i32> = crate::curriculum::LINPROG_SKILLS
            .iter()
            .map(|k| id(k))
            .collect();
        assert_eq!(cur.world_skill_ids(17)[7..], new[..]);
        let p = |stars: i16| SkillProgress {
            stars,
            ..Default::default()
        };
        let w18 = cur.world_skill_ids(18);
        for last_world in [17, 18] {
            let old = cur
                .skills
                .iter()
                .filter(|s| s.world_id <= last_world && !new.contains(&s.id));
            let mut prog = UserProgress {
                skills: old.map(|s| (s.id, p(2))).collect(),
                exam_worlds: HashSet::new(),
            };
            for stars in [None, Some(0), Some(1), Some(3)] {
                for n in &new {
                    match stars {
                        Some(k) => prog.skills.insert(*n, p(k)),
                        None => prog.skills.remove(n),
                    };
                }
                let done = cur.completed_worlds(&prog);
                assert!((1..=last_world).all(|w| done.contains(&w)), "{stars:?}");
                let open = cur.unlocked(&prog);
                assert!(new.iter().all(|n| open.contains(n)));
                assert!(open.contains(&w18[0]));
                assert_eq!(open.contains(&w18[1]), last_world == 18);
            }
            // The last old skill at one star: nothing new opens and world 17 is not finished, as before.
            prog.skills.insert(id("nonlinear_systems"), p(1));
            prog.skills.retain(|k, _| !new.contains(k));
            assert!(!cur.completed_worlds(&prog).contains(&17));
            assert!(new.iter().all(|n| !cur.unlocked(&prog).contains(n)));
        }
        let skipped = UserProgress {
            skills: HashMap::new(),
            exam_worlds: HashSet::from([17]),
        };
        let open = cur.unlocked(&skipped);
        assert!(new.iter().all(|n| open.contains(n)) && open.contains(&w18[0]));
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

    /// Cycle 31: the niconiconi case on the real curriculum — passed the world 2 exam with 0
    /// stars, so world 3 is open; as a new user, the world 1 exam opens world 2.
    #[test]
    fn exam_skips_its_world_on_the_real_curriculum() {
        let cur = real_curriculum(true);
        let first = |w: i32| cur.world_skill_ids(w)[0];
        let exam = |w: i32| UserProgress {
            skills: HashMap::new(),
            exam_worlds: HashSet::from([w]),
        };
        let u = cur.unlocked(&exam(2));
        assert!(cur.world_skill_ids(2).iter().all(|id| u.contains(id)));
        assert!(u.contains(&first(3)) && !u.contains(&cur.world_skill_ids(3)[1]));
        assert!(!u.contains(&first(4)));
        let u = cur.unlocked(&exam(1));
        assert!(cur.world_skill_ids(1).iter().all(|id| u.contains(id)));
        assert!(u.contains(&first(2)) && !u.contains(&first(3)));
        // `completed_worlds`: needs 2 stars on every non-extra skill; extras don't count.
        let done: HashMap<i32, SkillProgress> = cur
            .world_skill_ids(1)
            .iter()
            .map(|id| {
                (
                    *id,
                    SkillProgress {
                        stars: 2,
                        ..Default::default()
                    },
                )
            })
            .collect();
        let p = UserProgress {
            skills: done,
            exam_worlds: HashSet::new(),
        };
        assert_eq!(cur.completed_worlds(&p), HashSet::from([1]));
        assert!(cur.completed_worlds(&exam(1)).is_empty());
    }
}
