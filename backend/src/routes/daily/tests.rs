use super::*;
use crate::{
    curriculum::WORLDS,
    progress::{SkillProgress, SkillRow, WorldRow},
};
use chrono::Duration;
use std::collections::HashSet;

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
                title: SqlJson(L10n::same(s.key)),
                description: SqlJson(L10n::same("")),
            });
        }
    }
    Curriculum { worlds, skills }
}

fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-07T10:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn progress(stars: &[(i32, i16)], exam_worlds: &[i32]) -> UserProgress {
    UserProgress {
        skills: stars
            .iter()
            .map(|(id, s)| {
                (
                    *id,
                    SkillProgress {
                        stars: *s,
                        ..Default::default()
                    },
                )
            })
            .collect(),
        exam_worlds: exam_worlds.iter().copied().collect(),
    }
}

/// The pool the start handler builds, from the real unlock rule.
fn pool_for(cur: &Curriculum, p: &UserProgress) -> Vec<SkillInfo> {
    daily::pool(
        &skill_infos(cur, p, &HashMap::new()),
        &cur.unlocked(p),
        is_new_player(p),
    )
}

#[test]
fn new_player_pool_is_world_one() {
    let cur = curriculum();
    let p = UserProgress::default();
    assert!(is_new_player(&p));
    let pool = pool_for(&cur, &p);
    assert!(!pool.is_empty());
    assert!(pool.iter().all(|s| s.world_index == 0));
    assert_eq!(pool[0].key, WORLDS[0].skills[0].key);
    // Practising something or passing an exam ends the "new player" case.
    assert!(!is_new_player(&progress(&[(1, 0)], &[])));
    assert!(!is_new_player(&progress(&[], &[2])));
}

#[test]
fn pool_follows_the_unlock_rule_with_stars_and_exams() {
    let cur = curriculum();
    let w1 = cur.world_skill_ids(1);
    let w2 = cur.world_skill_ids(2);
    // 2 stars on every world-1 skill → world 1 + first skill of world 2 are unlocked, but the
    // first skill of world 2 is not started yet, so it stays out of the challenge (#10).
    let stars: Vec<(i32, i16)> = w1.iter().map(|id| (*id, 2)).collect();
    let p = progress(&stars, &[]);
    let ids: HashSet<i32> = pool_for(&cur, &p).iter().map(|s| s.id).collect();
    let expected: HashSet<i32> = w1.iter().copied().collect();
    assert_eq!(ids, expected);
    assert!(cur.unlocked(&p).contains(&w2[0]) && !ids.contains(&w2[0]));
    // Stars are carried into the mix.
    assert!(pool_for(&cur, &p).iter().all(|s| s.stars == 2));
    // A passed exam opens its world for the challenge too.
    let p = progress(&[(1, 0)], &[3]);
    let ids: HashSet<i32> = pool_for(&cur, &p).iter().map(|s| s.id).collect();
    assert!(cur.world_skill_ids(3).iter().all(|id| ids.contains(id)));
    assert!(ids.is_subset(&cur.unlocked(&p)));
    // Never a locked skill, whatever the draw.
    let pool = pool_for(&cur, &p);
    let unlocked = cur.unlocked(&p);
    for seed in 0..100u64 {
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let qs = daily::generate(&pool, now(), &mut rng).unwrap();
        assert!(qs.iter().all(|(id, _)| unlocked.contains(id)));
    }
}

#[test]
fn last_practised_and_world_index_are_mapped() {
    let cur = curriculum();
    let w2 = cur.world_skill_ids(2);
    let t = now() - Duration::days(1);
    let infos = skill_infos(
        &cur,
        &progress(&[(w2[0], 3)], &[]),
        &HashMap::from([(w2[0], t)]),
    );
    let s = infos.iter().find(|s| s.id == w2[0]).unwrap();
    assert_eq!((s.world_index, s.stars, s.last_practised), (1, 3, Some(t)));
    assert_eq!(infos.len(), cur.skills.len());
}

#[test]
fn answers_have_no_hints() {
    let v = serde_json::to_value(daily_answer_out(false, 3, 2)).unwrap();
    assert_eq!(v["correct"], false);
    assert!(v["correct_answer"].is_null());
    assert!(v["explanation"].is_null() && v["diagnosis"].is_null());
    assert_eq!(
        (v["answered"].as_i64(), v["correct_count"].as_i64()),
        (Some(3), Some(2))
    );
    assert_eq!(v.as_object().unwrap().len(), 6);
}

fn review_row(user_answer: Option<&str>, correct: Option<bool>) -> DailyReviewRow {
    DailyReviewRow {
        q: ReviewRow {
            id: Uuid::nil(),
            idx: 0,
            kind: "numeric".into(),
            input: Some("integer".into()),
            prompt: SqlJson(L10n::same("Solve")),
            expression: "47 + 38 = ?".into(),
            choices: None,
            answer: "85".into(),
            explanation: Some(SqlJson(L10n::same("47 + 38 = 85"))),
            user_answer: user_answer.map(str::to_string),
            correct,
            lowest_terms: false,
            figure: None,
            tolerance: None,
        },
        skill_id: 9,
        skill_key: "add_within_100".into(),
    }
}

#[test]
fn review_hides_hints_until_finished_then_shows_diagnoses() {
    let v = serde_json::to_value(daily_review_question(
        false,
        review_row(Some("75"), Some(false)),
    ))
    .unwrap();
    assert_eq!(v["skill_id"], 9);
    assert_eq!(v["your_answer"], "75");
    assert_eq!(v["correct_answer"], "85");
    assert!(v["explanation"].is_null() && v["diagnosis"].is_null());
    let v = serde_json::to_value(daily_review_question(false, review_row(None, None))).unwrap();
    assert!(v["correct_answer"].is_null());
    let v = serde_json::to_value(daily_review_question(
        true,
        review_row(Some("75"), Some(false)),
    ))
    .unwrap();
    assert_eq!(v["diagnosis"]["code"], "forgot_carry");
    assert!(v["explanation"].is_object());
    assert_eq!(v.as_object().unwrap().len(), 14);
}

fn challenge() -> ChallengeRow {
    ChallengeRow {
        id: Uuid::nil(),
        day: daily::day_of(now()),
        total: 8,
        created_at: now(),
        expires_at: now() + daily::time_limit(),
        finished_at: None,
        correct_count: None,
        completed: false,
        expired: false,
        xp_gained: None,
    }
}

#[test]
fn finish_out_has_xp_level_and_daily_streak_but_no_stars_or_record() {
    let st = Streak {
        current: 5,
        best: 9,
    };
    // 1190 + 50 = 1240 XP: level 4 (900..1600) both before and after.
    let v = serde_json::to_value(finish_out(
        &challenge(),
        7,
        (true, false, 50),
        1240,
        st,
        vec![],
        312_000,
    ))
    .unwrap();
    assert_eq!(v["challenge_id"], Uuid::nil().to_string());
    assert_eq!(v["day"], "2026-12-07");
    assert_eq!(
        (v["correct_count"].as_i64(), v["total"].as_i64()),
        (Some(7), Some(8))
    );
    assert_eq!(v["xp_gained"], 50);
    assert_eq!(v["total_xp"], 1240);
    assert_eq!(v["level"], 4);
    assert_eq!(v["level_up"], false);
    assert_eq!(v["streak"]["current"], 5);
    assert_eq!(v["streak"]["best"], 9);
    assert_eq!(v["duration_ms"], 312_000);
    for k in [
        "stars",
        "new_record",
        "unlocked_skill_ids",
        "streak_days",
        "best_time_ms",
    ] {
        assert!(v.get(k).is_none(), "{k}");
    }
    assert_eq!(v.as_object().unwrap().len(), 13);
    // Crossing a level boundary with the daily XP is a level up.
    let v = serde_json::to_value(finish_out(
        &challenge(),
        8,
        (true, false, 50),
        420,
        st,
        vec![],
        1,
    ))
    .unwrap();
    assert_eq!(
        (v["level"].as_i64(), v["level_up"].as_bool()),
        (Some(3), Some(true))
    );
    // Not completed: no XP, no level up.
    let v = serde_json::to_value(finish_out(
        &challenge(),
        0,
        (false, true, 0),
        400,
        st,
        vec![],
        900_000,
    ))
    .unwrap();
    assert_eq!(v["completed"], false);
    assert_eq!(v["expired"], true);
    assert_eq!(v["xp_gained"], 0);
    assert_eq!(v["level_up"], false);
}

#[test]
fn start_out_shape() {
    let v = serde_json::to_value(start_out(&challenge(), true, vec![])).unwrap();
    for k in [
        "challenge_id",
        "day",
        "total",
        "resumed",
        "started_at",
        "expires_at",
        "questions",
    ] {
        assert!(v.get(k).is_some(), "{k}");
    }
    assert_eq!(v["resumed"], true);
    assert_eq!(v["started_at"], "2026-12-07T10:00:00Z");
    assert_eq!(v["expires_at"], "2026-12-07T10:15:00Z");
    assert_eq!(v.as_object().unwrap().len(), 7);
}
