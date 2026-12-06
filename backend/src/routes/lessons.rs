//! Lessons (cycle 7): `GET /skills/{id}/lesson` and `POST /skills/{id}/lesson/seen`.

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    lessons::{self, LessonOut},
    progress::{load_curriculum, load_progress, Curriculum, SkillRow, UserProgress},
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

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

fn lesson_for(skill: &SkillRow) -> AppResult<LessonOut> {
    let def = lessons::find(&skill.key)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("no lesson for skill {}", skill.key)))?;
    Ok(def.to_out(skill.id, skill.title.0.clone()))
}

pub async fn get_lesson(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(skill_id): Path<String>,
) -> AppResult<Json<LessonOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    let skill = accessible_skill(&cur, &progress, &skill_id)?;
    Ok(Json(lesson_for(skill)?))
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

    /// The real curriculum, with ids 1.. in order.
    fn curriculum() -> Curriculum {
        let mut worlds = vec![];
        let mut skills = vec![];
        let mut id = 0;
        for (wi, w) in WORLDS.iter().enumerate() {
            worlds.push(WorldRow {
                id: wi as i32 + 1,
                key: w.key.into(),
                ord: wi as i32 + 1,
                title: SqlJson(L10n::same(w.key)),
                description: SqlJson(L10n::same("")),
            });
            for (si, s) in w.skills.iter().enumerate() {
                id += 1;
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
        for bad in ["0", "44", "999", "abc", "", "1.5", "-1"] {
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
        // World 2 passed by exam: its lessons open (skills 6..=10), world 3 stays locked.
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
        assert_eq!(
            status(accessible_skill(&cur, &ex, "11")),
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
        }
        let unknown = SkillRow {
            key: "nope".into(),
            ..cur.skills[0].clone()
        };
        assert!(lesson_for(&unknown).is_err());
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
