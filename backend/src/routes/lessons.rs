//! Lessons (cycle 7): `GET /skills/{id}/lesson` and `POST /skills/{id}/lesson/seen`.
//! Since cycle 17 the lesson carries `prev` / `next` links in curriculum order.

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    l10n::L10n,
    lessons::{self, LessonOut},
    progress::{load_curriculum, load_progress, Curriculum, SkillRow, UserProgress},
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Marks a lesson as seen; the first time is kept.
pub(crate) const LESSON_SEEN_SQL: &str = "INSERT INTO lesson_views (user_id, skill_id)
     VALUES ($1, $2) ON CONFLICT (user_id, skill_id) DO NOTHING";

/// Skills whose lesson the user has seen (for the curriculum's `lesson_seen`).
pub(crate) const LESSONS_SEEN_SQL: &str = "SELECT skill_id FROM lesson_views WHERE user_id = $1";

/// Access rule shared by both endpoints: unknown or non-numeric id → 404, locked → 403.
fn accessible_skill<'a>(
    cur: &'a Curriculum,
    progress: &UserProgress,
    raw_id: &str,
) -> AppResult<&'a SkillRow> {
    let skill_id: i32 = raw_id
        .trim()
        .parse()
        .map_err(|_| AppError::not_found("skill not found"))?;
    let skill = cur
        .skills
        .iter()
        .find(|s| s.id == skill_id)
        .ok_or_else(|| AppError::not_found("skill not found"))?;
    if !cur.unlocked(progress).contains(&skill_id) {
        return Err(AppError::forbidden("this skill is still locked"));
    }
    Ok(skill)
}

/// A neighbouring lesson (cycle 17).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonLink {
    skill_id: i32,
    title: L10n,
    world_id: i32,
    unlocked: bool,
}

/// The lesson plus its neighbours in curriculum order.
#[derive(Serialize)]
pub struct LessonResponse {
    #[serde(flatten)]
    lesson: LessonOut,
    prev: Option<LessonLink>,
    next: Option<LessonLink>,
    /// Lessons this one links to (cycle 37), usually none.
    related: Vec<LessonLink>,
}

/// `(prev, next)` of `skill_id` in curriculum order (`cur.skills` is ordered by world order,
/// then skill order), with the caller's unlock state.
fn neighbours(
    cur: &Curriculum,
    unlocked: &HashSet<i32>,
    skill_id: i32,
) -> (Option<LessonLink>, Option<LessonLink>) {
    let Some(i) = cur.skills.iter().position(|s| s.id == skill_id) else {
        return (None, None);
    };
    let link = |s: &SkillRow| LessonLink {
        skill_id: s.id,
        title: s.title.0.clone(),
        world_id: s.world_id,
        unlocked: unlocked.contains(&s.id),
    };
    let prev = i.checked_sub(1).and_then(|j| cur.skills.get(j)).map(link);
    let next = cur.skills.get(i + 1).map(link);
    (prev, next)
}

/// The `related` lessons of a skill's lesson (cycle 37), with the caller's unlock state.
fn related_links(cur: &Curriculum, unlocked: &HashSet<i32>, key: &str) -> Vec<LessonLink> {
    lessons::related(key)
        .iter()
        .filter_map(|k| cur.skills.iter().find(|s| s.key == *k))
        .map(|s| LessonLink {
            skill_id: s.id,
            title: s.title.0.clone(),
            world_id: s.world_id,
            unlocked: unlocked.contains(&s.id),
        })
        .collect()
}

fn lesson_for(skill: &SkillRow) -> AppResult<LessonOut> {
    let def = lessons::find(&skill.key)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("no lesson for skill {}", skill.key)))?;
    Ok(def.to_out(skill.id, skill.title.0.clone()))
}

/// `GET /skills/{id}/lesson?prefetch=1` (cycle 41): the app saving the lesson for offline use in
/// the background. The player did not open anything, so the skill keeps its "New" badge.
#[derive(Debug, Default, Deserialize)]
pub struct LessonQuery {
    #[serde(default)]
    prefetch: Option<String>,
}

impl LessonQuery {
    /// Does this request count as the player opening the lesson (clears the skill's `is_new`)?
    pub(crate) fn counts_as_opened(&self) -> bool {
        !matches!(self.prefetch.as_deref(), Some("1") | Some("true"))
    }
}

pub async fn get_lesson(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(skill_id): Path<String>,
    Query(q): Query<LessonQuery>,
) -> AppResult<Json<LessonResponse>> {
    let cur = load_curriculum(&st.pool).await?;
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    let skill = accessible_skill(&cur, &progress, &skill_id)?;
    // Cycle 24: opening the lesson opens the skill (clears its `is_new`) — but not a background
    // prefetch for offline practice (cycle 41).
    if q.counts_as_opened() {
        crate::content_updates::mark_skill_opened(&st.pool, user.id, &skill.key).await?;
    }
    Ok(Json(lesson_response(&cur, &progress, skill)?))
}

fn lesson_response(
    cur: &Curriculum,
    progress: &UserProgress,
    skill: &SkillRow,
) -> AppResult<LessonResponse> {
    let unlocked = cur.unlocked(progress);
    let (prev, next) = neighbours(cur, &unlocked, skill.id);
    Ok(LessonResponse {
        lesson: lesson_for(skill)?,
        prev,
        next,
        related: related_links(cur, &unlocked, &skill.key),
    })
}

#[derive(Serialize)]
pub struct SeenOut {
    skill_id: i32,
    lesson_seen: bool,
}

pub async fn mark_seen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(skill_id): Path<String>,
) -> AppResult<Json<SeenOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    let skill = accessible_skill(&cur, &progress, &skill_id)?;
    sqlx::query(LESSON_SEEN_SQL)
        .bind(user.id)
        .bind(skill.id)
        .execute(&st.pool)
        .await?;
    crate::content_updates::mark_skill_opened(&st.pool, user.id, &skill.key).await?;
    Ok(Json(SeenOut {
        skill_id: skill.id,
        lesson_seen: true,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        curriculum::WORLDS,
        l10n::L10n,
        progress::{SkillProgress, WorldRow},
    };
    use axum::{http::StatusCode, response::IntoResponse};
    use sqlx::types::Json as SqlJson;
    use std::collections::HashMap;

    #[test]
    fn a_prefetch_does_not_open_the_skill() {
        let q = |p: Option<&str>| LessonQuery {
            prefetch: p.map(str::to_string),
        };
        assert!(LessonQuery::default().counts_as_opened());
        assert!(q(None).counts_as_opened());
        assert!(q(Some("0")).counts_as_opened());
        assert!(q(Some("")).counts_as_opened());
        assert!(!q(Some("1")).counts_as_opened());
        assert!(!q(Some("true")).counts_as_opened());
    }

    /// The real curriculum, with ids 1.. in order.
    /// The curriculum as an existing database has it: the 64 original skills keep ids 1..=64
    /// and the cycle 26 extra skills get ids 65..=69, ordered at the end of their worlds.
    fn curriculum() -> Curriculum {
        let mut worlds = vec![];
        let mut skills = vec![];
        let mut id = 0;
        let mut extra_id = 64;
        let mut story_id = 90;
        let mut later_id = 96;
        let mut linprog_id = 110;
        for (wi, w) in WORLDS.iter().enumerate() {
            worlds.push(WorldRow {
                id: wi as i32 + 1,
                key: w.key.into(),
                ord: wi as i32 + 1,
                title: SqlJson(L10n::same(w.key)),
                description: SqlJson(L10n::same("")),
            });
            for (si, s) in w.skills.iter().enumerate() {
                // Worlds 13–16 (cycles 27–30) were seeded after the cycle 26 extra skills: ids
                // 70–89; the cycle 37 inserted skill (world 8) came last: id 90.
                let id = if crate::curriculum::INSERTED_SKILLS.contains(&s.key) {
                    90
                } else if crate::curriculum::STORY_SKILLS.contains(&s.key) {
                    // Cycle 45: the word problems, ids 91–96.
                    story_id += 1;
                    story_id
                } else if crate::curriculum::LINPROG_SKILLS.contains(&s.key) {
                    // Cycle 49: linear programming, ids 111–113.
                    linprog_id += 1;
                    linprog_id
                } else if wi >= 16 {
                    // Cycles 46 and 48: worlds 17 and 18, ids 97–110.
                    later_id += 1;
                    later_id
                } else if crate::curriculum::EXTRA_SKILLS.contains(&s.key) || wi >= 12 {
                    extra_id += 1;
                    extra_id
                } else {
                    id += 1;
                    id
                };
                skills.push(SkillRow {
                    id,
                    key: s.key.into(),
                    world_id: wi as i32 + 1,
                    ord: si as i32 + 1,
                    title: SqlJson(L10n::same(format!("title {}", s.key))),
                    description: SqlJson(L10n::same("")),
                });
            }
        }
        Curriculum { worlds, skills }
    }

    fn status(r: AppResult<&SkillRow>) -> StatusCode {
        match r {
            Ok(_) => StatusCode::OK,
            Err(e) => e.into_response().status(),
        }
    }

    #[test]
    fn locked_lesson_is_403_unknown_is_404() {
        let cur = curriculum();
        let none = UserProgress::default();
        // A new user: only the first skill is open.
        assert_eq!(status(accessible_skill(&cur, &none, "1")), StatusCode::OK);
        assert_eq!(status(accessible_skill(&cur, &none, " 1 ")), StatusCode::OK);
        assert_eq!(
            status(accessible_skill(&cur, &none, "2")),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            status(accessible_skill(&cur, &none, "32")),
            StatusCode::FORBIDDEN
        );
        for bad in ["0", "114", "999", "abc", "", "1.5", "-1"] {
            assert_eq!(
                status(accessible_skill(&cur, &none, bad)),
                StatusCode::NOT_FOUND,
                "{bad}"
            );
        }
        // One star on skill 1 is not enough; two stars open skill 2.
        let prog = |stars| UserProgress {
            skills: HashMap::from([(
                1,
                SkillProgress {
                    stars,
                    best_score: 8,
                    best_time_ms: None,
                },
            )]),
            ..Default::default()
        };
        assert_eq!(
            status(accessible_skill(&cur, &prog(1), "2")),
            StatusCode::FORBIDDEN
        );
        let p = prog(2);
        assert_eq!(status(accessible_skill(&cur, &p, "2")), StatusCode::OK);
        assert_eq!(
            status(accessible_skill(&cur, &p, "3")),
            StatusCode::FORBIDDEN
        );
        // World 2 skipped by exam: its lessons open (skills 6..=10) and so does world 3's first
        // skill (cycle 31); the rest of world 3 stays locked.
        let ex = UserProgress {
            exam_worlds: std::collections::HashSet::from([2]),
            ..Default::default()
        };
        for id in ["6", "8", "10"] {
            assert_eq!(
                status(accessible_skill(&cur, &ex, id)),
                StatusCode::OK,
                "{id}"
            );
        }
        assert_eq!(status(accessible_skill(&cur, &ex, "11")), StatusCode::OK);
        assert_eq!(
            status(accessible_skill(&cur, &ex, "12")),
            StatusCode::FORBIDDEN
        );
    }

    #[test]
    fn every_curriculum_skill_serves_its_lesson() {
        let cur = curriculum();
        for s in &cur.skills {
            let v = serde_json::to_value(lesson_for(s).unwrap()).unwrap();
            assert_eq!(v["skill_id"], s.id);
            assert_eq!(v["title"]["en"], format!("title {}", s.key));
            // Cycle 39: every lesson has its "In real life" section and icon.
            let rl = v["real_life"].as_array().unwrap();
            assert!((1..=2).contains(&rl.len()), "{}", s.key);
            assert!(rl[0]["text"]["gl"].is_string(), "{}", s.key);
            assert!(v["real_life_icon"].as_str().is_some_and(|i| !i.is_empty()));
        }
        let unknown = SkillRow {
            key: "nope".into(),
            ..cur.skills[0].clone()
        };
        assert!(lesson_for(&unknown).is_err());
    }

    fn stars_on(ids: impl IntoIterator<Item = i32>, stars: i16) -> UserProgress {
        UserProgress {
            skills: ids
                .into_iter()
                .map(|id| {
                    (
                        id,
                        SkillProgress {
                            stars,
                            best_score: 8,
                            best_time_ms: None,
                        },
                    )
                })
                .collect(),
            ..Default::default()
        }
    }

    fn links(cur: &Curriculum, p: &UserProgress, id: i32) -> serde_json::Value {
        let skill = cur.skills.iter().find(|s| s.id == id).unwrap();
        let v = serde_json::to_value(lesson_response(cur, p, skill).unwrap()).unwrap();
        // The lesson itself is still there (flattened).
        assert_eq!(v["skill_id"], id);
        assert!(v["steps"].is_array());
        serde_json::json!({"prev": v["prev"], "next": v["next"]})
    }

    fn link(id: i32, key: &str, world: i32, unlocked: bool) -> serde_json::Value {
        serde_json::json!({
            "skill_id": id,
            "title": serde_json::to_value(L10n::same(format!("title {key}"))).unwrap(),
            "world_id": world,
            "unlocked": unlocked,
        })
    }

    #[test]
    fn first_skill_has_no_prev_and_a_locked_next() {
        let cur = curriculum();
        let k = |i: usize| cur.skills[i].key.clone();
        let none = UserProgress::default();
        assert_eq!(
            links(&cur, &none, 1),
            serde_json::json!({"prev": null, "next": link(2, &k(1), 1, false)})
        );
        // Two stars on skill 1: the next one opens; prev of skill 2 is skill 1.
        let p = stars_on([1], 2);
        assert_eq!(links(&cur, &p, 1)["next"], link(2, &k(1), 1, true));
        assert_eq!(
            links(&cur, &p, 2),
            serde_json::json!({"prev": link(1, &k(0), 1, true), "next": link(3, &k(2), 1, false)})
        );
    }

    #[test]
    fn last_skill_has_no_next() {
        let cur = curriculum();
        let last = cur.skills.last().unwrap().clone();
        let before = &cur.skills[cur.skills.len() - 2];
        let all = stars_on(cur.skills.iter().map(|s| s.id), 3);
        let v = links(&cur, &all, last.id);
        assert_eq!(v["next"], serde_json::Value::Null);
        assert_eq!(
            v["prev"],
            link(before.id, &before.key, before.world_id, true)
        );
        assert_eq!(cur.skills.len(), 113);
    }

    #[test]
    fn links_cross_worlds_in_curriculum_order() {
        let cur = curriculum();
        // Every skill: prev/next are the neighbours in the ordered list (no gaps, no repeats).
        let all = stars_on(cur.skills.iter().map(|s| s.id), 2);
        for (i, s) in cur.skills.iter().enumerate() {
            let v = links(&cur, &all, s.id);
            let want = |j: Option<usize>| {
                j.and_then(|j| cur.skills.get(j))
                    .map_or(serde_json::Value::Null, |n| {
                        link(n.id, &n.key, n.world_id, true)
                    })
            };
            assert_eq!(v["prev"], want(i.checked_sub(1)), "{}", s.key);
            assert_eq!(v["next"], want(Some(i + 1)), "{}", s.key);
        }
        // Last skill of world 1 (id 5) → first of world 2 (id 6), locked until every world 1
        // skill has 2 stars.
        let w1 = stars_on(1..=4, 2);
        let mut p = w1.clone();
        p.skills.insert(
            5,
            SkillProgress {
                stars: 1,
                best_score: 6,
                best_time_ms: None,
            },
        );
        let v = links(&cur, &p, 5);
        assert_eq!(v["next"]["skill_id"], 6);
        assert_eq!(v["next"]["world_id"], 2);
        assert_eq!(v["next"]["unlocked"], false);
        let v = links(&cur, &stars_on(1..=5, 2), 5);
        assert_eq!(v["next"]["unlocked"], true);
    }

    #[test]
    fn links_respect_exam_unlocks_and_grandfathering() {
        let cur = curriculum();
        // World 2 opened by exam (skills 6..=10), nothing practised: the first skill of world
        // 2 has a locked prev (world 1's last skill) and an unlocked next; the last skill of
        // world 2 has a locked next (world 3 needs stars or its own exam).
        let ex = UserProgress {
            exam_worlds: HashSet::from([2]),
            ..Default::default()
        };
        let v = links(&cur, &ex, 6);
        assert_eq!(v["prev"]["skill_id"], 5);
        assert_eq!(v["prev"]["unlocked"], false);
        assert_eq!(v["next"]["skill_id"], 7);
        assert_eq!(v["next"]["unlocked"], true);
        // Since cycle 26 the last skill of world 2 is money_change (id 65), open by the exam.
        let v = links(&cur, &ex, 10);
        assert_eq!(v["next"]["skill_id"], 65);
        assert_eq!(v["next"]["unlocked"], true);
        let v = links(&cur, &ex, 65);
        assert_eq!(v["prev"]["skill_id"], 10);
        // Since cycle 45 the word problems (id 91) come after it, open by the exam too.
        assert_eq!(v["next"]["skill_id"], 91);
        assert_eq!(v["next"]["unlocked"], true);
        let v = links(&cur, &ex, 91);
        assert_eq!(v["prev"]["skill_id"], 65);
        assert_eq!(v["next"]["skill_id"], 11);
        // Cycle 31: the exam skips world 2, so world 3's first skill is open.
        assert_eq!(v["next"]["unlocked"], true);
        // Grandfathered: skill 3 practised with 0 stars stays open even though skill 2 has
        // only 1 star; skill 4 after it stays locked.
        let mut g = stars_on([1], 2);
        g.skills.insert(
            2,
            SkillProgress {
                stars: 1,
                best_score: 5,
                best_time_ms: None,
            },
        );
        g.skills.insert(3, SkillProgress::default());
        let v = links(&cur, &g, 2);
        assert_eq!(v["next"]["skill_id"], 3);
        assert_eq!(v["next"]["unlocked"], true);
        let v = links(&cur, &g, 3);
        assert_eq!(v["prev"]["unlocked"], true);
        assert_eq!(v["next"]["skill_id"], 4);
        assert_eq!(v["next"]["unlocked"], false);
        // Unknown id: no neighbours.
        assert_eq!(neighbours(&cur, &HashSet::new(), 999), (None, None));
    }

    /// Cycle 37: the inserted `triangle_angle_sum` (id 90) sits between `angles` and
    /// `pythagoras` in the prev/next chain, opens with `angles` at 2 stars without locking
    /// `pythagoras`, and the World 10 `find_angle` lesson links to it in `related`.
    #[test]
    fn inserted_skill_links_and_related_lessons() {
        let cur = curriculum();
        let id = |k: &str| cur.skills.iter().find(|s| s.key == k).unwrap().id;
        let (angles, tri, pyth) = (id("angles"), id("triangle_angle_sum"), id("pythagoras"));
        assert_eq!(tri, 90);
        let before_pyth: Vec<i32> = cur
            .skills
            .iter()
            .take_while(|s| s.key != "angles")
            .map(|s| s.id)
            .collect();
        let p = stars_on(before_pyth.iter().copied().chain([angles]), 2);
        let v = links(&cur, &p, angles);
        assert_eq!(v["next"]["skill_id"], tri);
        assert_eq!(v["next"]["unlocked"], true);
        let v = links(&cur, &p, tri);
        assert_eq!(v["prev"]["skill_id"], angles);
        assert_eq!(v["next"]["skill_id"], pyth);
        assert_eq!(
            v["next"]["unlocked"], true,
            "the inserted skill gates nothing"
        );
        // `related`: find_angle's, with the caller's unlock state.
        let skill = |k: &str| cur.skills.iter().find(|s| s.key == k).unwrap();
        let all = stars_on(cur.skills.iter().map(|s| s.id), 2);
        let v = serde_json::to_value(lesson_response(&cur, &all, skill("find_angle")).unwrap())
            .unwrap();
        assert_eq!(
            v["related"],
            serde_json::json!([link(tri, "triangle_angle_sum", 8, true)])
        );
        // The reminder is in the lesson's tips, in every language.
        let tips = v["tips"].as_array().unwrap();
        assert!(tips.iter().any(|t| t["en"]
            .as_str()
            .unwrap()
            .contains("The angles of a triangle add up to 180°, so in a right triangle the two acute angles add up to 90°")));
        assert!(tips
            .iter()
            .any(|t| t["es"].as_str().unwrap().contains("suman 180°")));
        assert!(tips.iter().any(|t| t["ca"]
            .as_str()
            .unwrap()
            .contains("d’un triangle sumen 180°")));
        // Locked for a player who never got 2 stars on `angles` (it still shows, disabled).
        let none = UserProgress::default();
        let v = serde_json::to_value(lesson_response(&cur, &none, skill("find_angle")).unwrap())
            .unwrap();
        assert_eq!(v["related"][0]["unlocked"], false);
        for s in &cur.skills {
            if s.key == "find_angle" {
                continue;
            }
            let v = serde_json::to_value(lesson_response(&cur, &all, s).unwrap()).unwrap();
            // cycle 43: the World 13 distance and circle lessons link to Pythagoras
            let want = match s.key.as_str() {
                "distance_midpoint" | "circles_plane" => {
                    serde_json::json!([link(pyth, "pythagoras", 8, true)])
                }
                // cycle 53: the series lesson links to sequences
                "series_sums" => {
                    let r = skill("sequences");
                    serde_json::json!([link(r.id, "sequences", r.world_id, true)])
                }
                // cycles 46 and 48: every world 17 and 18 lesson links to what it builds on
                k if crate::diagnosis::algebra3::KEYS.contains(&k)
                    || crate::diagnosis::functions::KEYS.contains(&k)
                    || crate::diagnosis::linprog::KEYS.contains(&k) =>
                {
                    let of = |k: &&str| {
                        let r = skill(k);
                        link(r.id, k, r.world_id, true)
                    };
                    lessons::related(k).iter().map(of).collect()
                }
                _ => serde_json::json!([]),
            };
            assert_eq!(v["related"], want, "{}", s.key);
        }
    }

    #[test]
    fn lesson_seen_is_idempotent_per_user_and_skill() {
        let sql = LESSON_SEEN_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.starts_with("INSERT INTO lesson_views (user_id, skill_id) VALUES ($1, $2)"));
        assert!(sql.ends_with("ON CONFLICT (user_id, skill_id) DO NOTHING"));
        assert!(LESSONS_SEEN_SQL.contains("WHERE user_id = $1"));
        let mig = include_str!("../../migrations/0005_lesson_views.sql");
        assert!(mig.contains("PRIMARY KEY (user_id, skill_id)"));
        assert!(mig.contains("CREATE TABLE IF NOT EXISTS lesson_views"));
        let v = serde_json::to_value(SeenOut {
            skill_id: 5,
            lesson_seen: true,
        })
        .unwrap();
        assert_eq!(v, serde_json::json!({"skill_id": 5, "lesson_seen": true}));
    }
}
