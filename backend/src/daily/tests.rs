use super::*;
use crate::curriculum::WORLDS;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::HashMap;

fn utc(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tokens(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

// ------------------------------------------------------------------ Madrid days

#[test]
fn madrid_day_boundaries_in_winter_and_summer() {
    // Winter (CET, +1): the day changes at 23:00 UTC.
    assert_eq!(day_of(utc("2026-12-07T22:59:59Z")), d("2026-12-07"));
    assert_eq!(day_of(utc("2026-12-07T23:00:00Z")), d("2026-12-08"));
    assert_eq!(day_of(utc("2026-12-07T00:30:00Z")), d("2026-12-07"));
    assert_eq!(
        madrid_rfc3339(next_challenge_at(utc("2026-12-07T10:00:00Z"))),
        "2026-12-08T00:00:00+01:00"
    );
    assert_eq!(
        next_challenge_at(utc("2026-12-07T22:59:59Z")),
        utc("2026-12-07T23:00:00Z")
    );
    assert_eq!(
        next_challenge_at(utc("2026-12-07T23:00:00Z")),
        utc("2026-12-08T23:00:00Z")
    );
    // Summer (CEST, +2): the day changes at 22:00 UTC.
    assert_eq!(day_of(utc("2026-07-14T21:59:59Z")), d("2026-07-14"));
    assert_eq!(day_of(utc("2026-07-14T22:00:00Z")), d("2026-07-15"));
    assert_eq!(
        madrid_rfc3339(next_challenge_at(utc("2026-07-14T12:00:00Z"))),
        "2026-07-15T00:00:00+02:00"
    );
    // New year.
    assert_eq!(day_of(utc("2026-12-31T23:00:00Z")), d("2027-01-01"));
}

#[test]
fn madrid_days_across_dst_changes() {
    // Spring forward (Sunday 29 March 2026, 02:00 → 03:00): that day lasts 23 hours.
    assert_eq!(day_of(utc("2026-03-28T22:59:59Z")), d("2026-03-28"));
    assert_eq!(day_of(utc("2026-03-28T23:00:00Z")), d("2026-03-29"));
    assert_eq!(day_of(utc("2026-03-29T21:59:59Z")), d("2026-03-29"));
    assert_eq!(day_of(utc("2026-03-29T22:00:00Z")), d("2026-03-30"));
    let start = utc("2026-03-28T23:00:00Z");
    let end = next_challenge_at(start);
    assert_eq!(end, utc("2026-03-29T22:00:00Z"));
    assert_eq!(end - start, Duration::hours(23));
    assert_eq!(madrid_rfc3339(end), "2026-03-30T00:00:00+02:00");
    // Fall back (Sunday 25 October 2026, 03:00 → 02:00): that day lasts 25 hours.
    assert_eq!(day_of(utc("2026-10-24T21:59:59Z")), d("2026-10-24"));
    assert_eq!(day_of(utc("2026-10-24T22:00:00Z")), d("2026-10-25"));
    assert_eq!(day_of(utc("2026-10-25T22:59:59Z")), d("2026-10-25"));
    assert_eq!(day_of(utc("2026-10-25T23:00:00Z")), d("2026-10-26"));
    let start = utc("2026-10-24T22:00:00Z");
    let end = next_challenge_at(start);
    assert_eq!(end, utc("2026-10-25T23:00:00Z"));
    assert_eq!(end - start, Duration::hours(25));
    assert_eq!(madrid_rfc3339(end), "2026-10-26T00:00:00+01:00");
    // Inside the changeover hours themselves.
    assert_eq!(day_of(utc("2026-03-29T01:30:00Z")), d("2026-03-29"));
    assert_eq!(day_of(utc("2026-10-25T00:30:00Z")), d("2026-10-25"));
    assert_eq!(day_of(utc("2026-10-25T01:30:00Z")), d("2026-10-25"));
}

#[test]
fn madrid_day_is_the_leaderboard_helper() {
    // Same helper as the weekly leaderboard: the week starts at the Monday's day boundary.
    let t = utc("2026-11-29T23:00:00Z"); // Monday 30 Nov 00:00 Madrid
    let (ws, _) = crate::leaderboard::week_bounds(t);
    assert_eq!(ws, t);
    assert_eq!(day_of(t), d("2026-11-30"));
    assert_eq!(day_of(t - Duration::seconds(1)), d("2026-11-29"));
}

// ------------------------------------------------------------------ reward

#[test]
fn xp_once_with_the_exact_amounts() {
    assert_eq!((XP_COMPLETE, XP_BONUS, BONUS_THRESHOLD), (30, 20, 7));
    // Nothing answered: not completed, no XP.
    assert_eq!(reward(0, 0), (false, 0));
    // Completed: 30, +20 from 7/8 right.
    assert_eq!(reward(1, 0), (true, 30));
    assert_eq!(reward(8, 0), (true, 30));
    assert_eq!(reward(8, 6), (true, 30));
    assert_eq!(reward(8, 7), (true, 50));
    assert_eq!(reward(8, 8), (true, 50));
    assert_eq!(reward(7, 7), (true, 50));
    // Only 0, 30 or 50 are possible.
    for a in 0..=8 {
        for c in 0..=a {
            assert!([0, 30, 50].contains(&reward(a, c).1));
        }
    }
}

// ------------------------------------------------------------------ streak

#[test]
fn daily_streak_counts_consecutive_completed_days() {
    let today = d("2026-12-07");
    assert_eq!(
        streak(&[], today),
        Streak {
            current: 0,
            best: 0
        }
    );
    assert_eq!(
        streak(&[today], today),
        Streak {
            current: 1,
            best: 1
        }
    );
    let three = [d("2026-12-05"), d("2026-12-06"), d("2026-12-07")];
    assert_eq!(
        streak(&three, today),
        Streak {
            current: 3,
            best: 3
        }
    );
    // Today not done yet: the streak still runs from yesterday.
    let upto_yesterday = [d("2026-12-04"), d("2026-12-05"), d("2026-12-06")];
    assert_eq!(
        streak(&upto_yesterday, today),
        Streak {
            current: 3,
            best: 3
        }
    );
    // Duplicates don't count twice.
    let dup = [d("2026-12-06"), d("2026-12-06"), d("2026-12-07")];
    assert_eq!(
        streak(&dup, today),
        Streak {
            current: 2,
            best: 2
        }
    );
}

#[test]
fn a_missed_day_resets_the_daily_streak() {
    let today = d("2026-12-07");
    // Last completed day before yesterday: broken.
    let old = [
        d("2026-12-01"),
        d("2026-12-02"),
        d("2026-12-03"),
        d("2026-12-05"),
    ];
    assert_eq!(
        streak(&old, today),
        Streak {
            current: 0,
            best: 3
        }
    );
    // A gap in the middle restarts the count; best keeps the longest run.
    let gap = [
        d("2026-11-20"),
        d("2026-11-21"),
        d("2026-11-22"),
        d("2026-11-23"),
        d("2026-12-05"),
        d("2026-12-07"),
    ];
    assert_eq!(
        streak(&gap, today),
        Streak {
            current: 1,
            best: 4
        }
    );
    // Across a DST change and a month end it is just calendar days.
    let dst = [d("2026-10-24"), d("2026-10-25"), d("2026-10-26")];
    assert_eq!(streak(&dst, d("2026-10-26")).current, 3);
    let month = [d("2026-11-30"), d("2026-12-01")];
    assert_eq!(streak(&month, d("2026-12-02")).current, 2);
    assert_eq!(streak(&month, d("2026-12-03")).current, 0);
}

// ------------------------------------------------------------------ question mix

fn info(id: i32, world: usize, stars: i16, last: Option<DateTime<Utc>>) -> SkillInfo {
    SkillInfo {
        id,
        key: format!("s{id}"),
        world_index: world,
        stars,
        last_practised: last,
        exam_world: false,
    }
}

fn now() -> DateTime<Utc> {
    utc("2026-12-07T10:00:00Z")
}

/// The real curriculum, ids 1.. in order.
fn curriculum_infos(stars: &HashMap<i32, i16>) -> Vec<SkillInfo> {
    let mut v = Vec::new();
    let mut id = 0;
    for (wi, w) in WORLDS.iter().enumerate() {
        for s in w.skills {
            id += 1;
            v.push(SkillInfo {
                id,
                key: s.key.to_string(),
                world_index: wi,
                stars: stars.get(&id).copied().unwrap_or(0),
                last_practised: None,
                exam_world: false,
            });
        }
    }
    v
}

#[test]
fn pool_has_only_unlocked_skills_and_world_one_for_new_players() {
    let skills = vec![
        info(1, 0, 3, None),
        info(2, 0, 1, None),
        info(3, 1, 0, None),
        info(4, 2, 0, None),
    ];
    let unlocked = HashSet::from([1, 2, 3]);
    let p = pool(&skills, &unlocked, false);
    // Skill 3 is unlocked but not started (0 stars, never practised): not in the pool (#10).
    assert_eq!(p.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2]);
    // New player: world 1 only (even if something else were unlocked).
    let p = pool(&skills, &unlocked, true);
    assert_eq!(p.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2]);
    assert!(pool(&skills, &HashSet::new(), false).is_empty());
}

#[test]
fn questions_only_come_from_unlocked_skills() {
    let skills = curriculum_infos(&HashMap::new());
    let unlocked: HashSet<i32> = [1, 2, 3, 7, 8].into_iter().collect();
    let p = pool(&skills, &unlocked, false);
    for seed in 0..200u64 {
        let qs = generate(&p, now(), &mut StdRng::seed_from_u64(seed)).unwrap();
        assert_eq!(qs.len(), DAILY_QUESTIONS);
        for (id, q) in &qs {
            assert!(unlocked.contains(id), "locked skill {id}");
            // Match/order questions (cycle 21) may have no expression.
            assert!(!q.answer.is_empty());
            assert!(!q.expression.is_empty() || q.input.is_interactive());
        }
    }
}

#[test]
fn brand_new_player_gets_world_one_questions() {
    let skills = curriculum_infos(&HashMap::new());
    // A new player has only the first skill of world 1 unlocked.
    let unlocked = HashSet::from([1]);
    let p = pool(&skills, &unlocked, true);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].key, WORLDS[0].skills[0].key);
    for seed in 0..50u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let plan = plan(&p, now(), &mut rng);
        assert_eq!(plan.len(), DAILY_QUESTIONS);
        // 0 stars → the easiest positions.
        assert!(plan.iter().all(|(i, pos)| *i == 0 && *pos <= 3), "{plan:?}");
        let qs = generate(&p, now(), &mut rng).unwrap();
        assert!(qs.iter().all(|(id, _)| *id == 1));
    }
}

#[test]
fn mix_is_six_learning_and_two_review_questions() {
    let p = vec![
        info(1, 0, 3, None),
        info(2, 0, 3, None),
        info(3, 0, 3, None),
        info(4, 1, 2, None),
        info(5, 1, 1, None),
        info(6, 1, 0, None),
        info(7, 2, 0, None),
        info(8, 2, 2, None),
        info(9, 2, 1, None),
    ];
    for seed in 0..300u64 {
        let plan = plan(&p, now(), &mut StdRng::seed_from_u64(seed));
        assert_eq!(plan.len(), 8);
        let review: Vec<usize> = plan
            .iter()
            .filter(|(i, _)| p[*i].stars >= 3)
            .map(|x| x.0)
            .collect();
        let learning: Vec<usize> = plan
            .iter()
            .filter(|(i, _)| p[*i].stars < 3)
            .map(|x| x.0)
            .collect();
        assert_eq!((learning.len(), review.len()), (6, 2), "{plan:?}");
        // Distinct skills first: 6 learning skills available → 6 different ones.
        assert_eq!(learning.iter().collect::<HashSet<_>>().len(), 6);
        assert_eq!(review.iter().collect::<HashSet<_>>().len(), 2);
    }
    // Only learning skills → 8 learning; few skills repeat as evenly as possible.
    let l = vec![
        info(1, 0, 0, None),
        info(2, 0, 1, None),
        info(3, 0, 2, None),
    ];
    for seed in 0..100u64 {
        let plan = plan(&l, now(), &mut StdRng::seed_from_u64(seed));
        assert_eq!(plan.len(), 8);
        let mut c = [0; 3];
        for (i, _) in &plan {
            c[*i] += 1;
        }
        assert!(c.iter().all(|n| (2..=3).contains(n)), "{c:?}");
    }
    // Only mastered skills → 8 review questions at the hard positions.
    let r = vec![info(1, 0, 3, None), info(2, 0, 3, None)];
    let plan = plan(&r, now(), &mut StdRng::seed_from_u64(3));
    assert_eq!(plan.len(), 8);
    assert!(plan.iter().all(|(_, pos)| (6..=9).contains(pos)));
    // Empty pool → nothing (the route reports an internal error; can't happen: the first skill
    // is always unlocked).
    assert!(super::plan(&[], now(), &mut StdRng::seed_from_u64(0)).is_empty());
    assert!(generate(&[], now(), &mut StdRng::seed_from_u64(0)).is_none());
}

#[test]
fn difficulty_follows_the_stars_on_each_skill() {
    assert_eq!(positions_for(0), 0..=3);
    assert_eq!(positions_for(1), 2..=5);
    assert_eq!(positions_for(2), 4..=7);
    assert_eq!(positions_for(3), 6..=9);
    let p = vec![
        info(1, 0, 0, None),
        info(2, 0, 1, None),
        info(3, 0, 2, None),
        info(4, 0, 3, None),
    ];
    for seed in 0..200u64 {
        for (i, pos) in plan(&p, now(), &mut StdRng::seed_from_u64(seed)) {
            assert!(positions_for(p[i].stars).contains(&pos), "{i} {pos}");
        }
    }
}

#[test]
fn weak_and_recent_skills_come_up_most() {
    let recent = Some(now() - Duration::days(2));
    let old = Some(now() - Duration::days(40));
    assert_eq!(weight(&info(1, 0, 0, None), now()), 7);
    assert_eq!(weight(&info(1, 0, 1, None), now()), 5);
    assert_eq!(weight(&info(1, 0, 2, None), now()), 3);
    assert_eq!(weight(&info(1, 0, 2, old), now()), 3);
    assert_eq!(weight(&info(1, 0, 2, recent), now()), 7);
    assert_eq!(weight(&info(1, 0, 0, recent), now()), 11);
    // Exactly 7 days ago still counts as recent; 8 doesn't.
    let seven = Some(now() - Duration::days(RECENT_DAYS));
    assert_eq!(weight(&info(1, 0, 2, seven), now()), 7);
    let eight = Some(now() - Duration::days(8));
    assert_eq!(weight(&info(1, 0, 2, eight), now()), 3);

    // Many learning skills (more than 6): the weak, recent one is picked far more often than a
    // 2-star skill not practised for weeks.
    let mut p: Vec<SkillInfo> = (1..=20).map(|i| info(i, 0, 2, old)).collect();
    p[0] = info(1, 0, 0, recent);
    let (mut weak, mut strong) = (0, 0);
    for seed in 0..2000u64 {
        let plan = plan(&p, now(), &mut StdRng::seed_from_u64(seed));
        weak += plan.iter().filter(|(i, _)| *i == 0).count();
        strong += plan.iter().filter(|(i, _)| *i == 19).count();
    }
    assert!(weak * 2 > strong * 3, "weak {weak} strong {strong}");
}

#[test]
fn every_world_can_make_a_challenge() {
    // Every skill has a generator at every daily position.
    let mut stars = HashMap::new();
    for id in 1..=200 {
        stars.insert(id, (id % 4) as i16);
    }
    let skills = curriculum_infos(&stars);
    for w in 0..WORLDS.len() {
        let p: Vec<SkillInfo> = skills
            .iter()
            .filter(|s| s.world_index == w)
            .cloned()
            .collect();
        for seed in 0..20u64 {
            let qs = generate(&p, now(), &mut StdRng::seed_from_u64(seed)).expect("generator");
            assert_eq!(qs.len(), DAILY_QUESTIONS);
        }
    }
    // Shuffled: not always grouped learning-then-review.
    let p: Vec<SkillInfo> = skills.iter().take(12).cloned().collect();
    let grouped = (0..30u64)
        .filter(|seed| {
            let plan = plan(&p, now(), &mut StdRng::seed_from_u64(*seed));
            plan.iter().take(6).all(|(i, _)| p[*i].stars < 3)
        })
        .count();
    assert!(grouped < 30);
}

// ------------------------------------------------------------------ status / time limit

fn row(start: DateTime<Utc>) -> ChallengeRow {
    ChallengeRow {
        id: Uuid::nil(),
        day: day_of(start),
        total: 8,
        created_at: start,
        expires_at: start + time_limit(),
        finished_at: None,
        correct_count: None,
        completed: false,
        expired: false,
        xp_gained: None,
    }
}

#[test]
fn fifteen_minute_limit() {
    assert_eq!(time_limit(), Duration::minutes(15));
    let c = row(now());
    assert_eq!(c.expires_at - c.created_at, Duration::minutes(15));
    assert!(!c.is_done(now()));
    assert!(!c.is_done(now() + Duration::seconds(14 * 60 + 59)));
    assert!(c.is_done(now() + Duration::minutes(15)));
    let s = status(
        now() + Duration::minutes(14),
        Some((&c, 3, 2)),
        Streak::default(),
    );
    assert_eq!(s.state, State::InProgress);
    assert_eq!(s.time_limit_minutes, 15);
    assert_eq!(s.expires_at.as_deref(), Some("2026-12-07T10:15:00Z"));
    // Expired but not closed yet: already done (and marked expired).
    let s = status(
        now() + Duration::minutes(15),
        Some((&c, 3, 2)),
        Streak::default(),
    );
    assert_eq!(s.state, State::Done);
    assert!(s.expired);
}

#[test]
fn status_states_and_shape() {
    let st = Streak {
        current: 4,
        best: 9,
    };
    let s = status(now(), None, st);
    assert_eq!(s.state, State::New);
    assert_eq!(s.day, "2026-12-07");
    assert!(s.challenge_id.is_none() && s.started_at.is_none() && s.expires_at.is_none());
    assert_eq!((s.answered, s.correct_count, s.total), (0, 0, 8));
    assert!(!s.completed && !s.expired && s.xp_gained.is_none());
    assert_eq!(s.next_challenge_at, "2026-12-08T00:00:00+01:00");
    let v = serde_json::to_value(&s).unwrap();
    for k in [
        "day",
        "state",
        "challenge_id",
        "total",
        "time_limit_minutes",
        "started_at",
        "expires_at",
        "answered",
        "correct_count",
        "completed",
        "expired",
        "xp_gained",
        "next_challenge_at",
        "streak",
        "xp_complete",
        "xp_bonus",
        "bonus_threshold",
    ] {
        assert!(v.get(k).is_some(), "{k}");
    }
    assert_eq!(v.as_object().unwrap().len(), 17);
    assert_eq!(v["state"], "new");
    assert_eq!(v["streak"]["current"], 4);
    assert_eq!(v["streak"]["best"], 9);
    assert_eq!(
        (v["xp_complete"].as_i64(), v["xp_bonus"].as_i64()),
        (Some(30), Some(20))
    );
    assert_eq!(v["bonus_threshold"], 7);
    // In progress: XP not known yet.
    let c = row(now());
    let v = serde_json::to_value(status(now(), Some((&c, 2, 1)), st)).unwrap();
    assert_eq!(v["state"], "in_progress");
    assert_eq!(v["started_at"], "2026-12-07T10:00:00Z");
    assert_eq!(
        (v["answered"].as_i64(), v["correct_count"].as_i64()),
        (Some(2), Some(1))
    );
    assert!(v["xp_gained"].is_null());
    // Done.
    let mut c = row(now());
    c.finished_at = Some(now() + Duration::minutes(5));
    c.completed = true;
    c.correct_count = Some(7);
    c.xp_gained = Some(50);
    let v =
        serde_json::to_value(status(now() + Duration::minutes(6), Some((&c, 8, 7)), st)).unwrap();
    assert_eq!(v["state"], "done");
    assert_eq!(v["completed"], true);
    assert_eq!(v["expired"], false);
    assert_eq!(v["xp_gained"], 50);
    // Done with 0 answers: not completed, 0 XP.
    let mut c = row(now());
    c.finished_at = Some(now() + Duration::minutes(1));
    c.xp_gained = Some(0);
    let v =
        serde_json::to_value(status(now() + Duration::minutes(2), Some((&c, 0, 0)), st)).unwrap();
    assert_eq!(
        (v["state"].as_str(), v["completed"].as_bool()),
        (Some("done"), Some(false))
    );
    assert_eq!(v["xp_gained"], 0);
}

#[test]
fn one_challenge_per_day_and_the_same_set_on_reload() {
    // First start creates; any later start the same day resumes the same stored challenge
    // (a double start included); once finished or expired, today is done.
    assert_eq!(start_action(None, now()), StartAction::Create);
    let c = row(now());
    assert_eq!(start_action(Some(&c), now()), StartAction::Resume);
    assert_eq!(
        start_action(Some(&c), now() + Duration::minutes(14)),
        StartAction::Resume
    );
    assert_eq!(
        start_action(Some(&c), now() + Duration::minutes(15)),
        StartAction::Done
    );
    let mut f = c.clone();
    f.finished_at = Some(now() + Duration::minutes(3));
    assert_eq!(
        start_action(Some(&f), now() + Duration::minutes(4)),
        StartAction::Done
    );
    // Today's row is looked up by (user, day); the next Madrid day starts fresh.
    assert!(norm(TODAY_SQL).ends_with("WHERE user_id = $1 AND day = $2"));
    assert_ne!(day_of(now() + Duration::days(1)), c.day);
    // Resuming reads the stored questions in their stored order.
    assert_eq!(
        norm(START_QUESTIONS_SQL),
        "SELECT id, idx, skill_id, kind, input, prompt, expression, choices, figure \
         FROM daily_questions WHERE challenge_id = $1 ORDER BY idx"
    );
}

#[test]
fn a_challenge_belongs_to_the_day_it_was_started() {
    // Started at 23:55 Madrid: still playable at 00:05, counted for the day before; the new
    // day shows a new challenge.
    let start = utc("2026-12-07T22:55:00Z");
    let c = row(start);
    assert_eq!(c.day, d("2026-12-07"));
    let after_midnight = utc("2026-12-07T23:05:00Z");
    assert!(!c.is_done(after_midnight));
    assert_eq!(day_of(after_midnight), d("2026-12-08"));
    assert_eq!(
        status(after_midnight, None, Streak::default()).day,
        "2026-12-08"
    );
}

// ------------------------------------------------------------------ SQL

/// A daily challenge never changes stars, best scores, best times, the practice streak or
/// practice sessions: no statement touches them, and the only `users` write is `xp`.
#[test]
fn no_star_best_time_or_practice_streak_changes() {
    for sql in ALL_SQL {
        let t = tokens(sql);
        for bad in [
            "stars",
            "best_score",
            "best_time_ms",
            "streak_days",
            "last_active_date",
            "skill_progress",
            "session_questions",
            "world_unlocks",
        ] {
            assert!(!t.iter().any(|x| x == bad), "{bad} in {sql}");
        }
    }
    for sql in WRITE_SQL {
        let t = tokens(sql);
        assert!(!t.iter().any(|x| x == "practice_sessions"), "{sql}");
        assert!(!t.iter().any(|x| x == "session_id"), "{sql}");
    }
    // Practice sessions are only read (last practised time).
    for sql in ALL_SQL {
        if tokens(sql).iter().any(|x| x == "practice_sessions") {
            assert!(norm(sql).starts_with("SELECT"), "{sql}");
        }
    }
    assert_eq!(
        norm(ADD_XP_SQL),
        "UPDATE users SET xp = xp + $1 WHERE id = $2 RETURNING xp"
    );
    // Every UPDATE of `users` is the XP one.
    for sql in ALL_SQL {
        if norm(sql).starts_with("UPDATE users") {
            assert_eq!(*sql, ADD_XP_SQL);
        }
    }
}

#[test]
fn xp_is_recorded_once_and_counts_in_the_weekly_leaderboard() {
    let x = norm(XP_EVENT_SQL);
    assert!(
        x.starts_with("INSERT INTO xp_events (user_id, amount, created_at, daily_challenge_id)")
    );
    assert!(
        x.ends_with("ON CONFLICT (daily_challenge_id) DO NOTHING"),
        "{x}"
    );
    // The weekly boards sum every XP event in the week, whatever its source.
    let w = norm(crate::leaderboard::WEEK_SQL);
    assert!(
        w.contains("SUM(e.amount)") && w.contains("e.created_at >= $1"),
        "{w}"
    );
    assert!(
        !w.contains("session_id") && !w.contains("daily_challenge_id"),
        "{w}"
    );
    let f = norm(&crate::leaderboard::friends_week_sql());
    assert!(!f.contains("session_id"), "{f}");
    // All-time boards read users.xp, which the finish increments.
    assert!(norm(crate::leaderboard::ALL_SQL).contains("xp AS period_xp"));
}

/// Concurrency: one challenge per user and day, a double start resumes, a double finish gives
/// XP once (the guarded UPDATE returns no row the second time → 400).
#[test]
fn concurrency_guards() {
    assert!(LOCK_USER_SQL.ends_with("FOR UPDATE"));
    let i = norm(INSERT_CHALLENGE_SQL);
    assert!(i.ends_with("ON CONFLICT (user_id, day) DO NOTHING"), "{i}");
    let f = norm(FINISH_SQL);
    assert!(f.contains("WHERE id = $4 AND finished_at IS NULL"), "{f}");
    assert!(f.contains("LEAST($5::TIMESTAMPTZ, expires_at)"), "{f}");
    assert!(f.contains("RETURNING"), "{f}");
    let a = norm(ANSWER_SQL);
    assert!(a.contains("user_answer IS NULL"), "{a}");
    assert!(
        a.contains("c.finished_at IS NULL AND c.expires_at > $5"),
        "{a}"
    );
    assert!(norm(CHALLENGE_SQL).ends_with("WHERE id = $1 AND user_id = $2"));
    assert!(norm(TODAY_SQL).ends_with("WHERE user_id = $1 AND day = $2"));
    assert!(norm(START_QUESTIONS_SQL).ends_with("ORDER BY idx"));
    assert!(norm(REVIEW_SQL).ends_with("ORDER BY q.idx"));
    let p = norm(PENDING_SQL);
    assert!(
        p.contains("finished_at IS NOT NULL OR expires_at <= $3"),
        "{p}"
    );
    assert!(norm(STREAK_DAYS_SQL).contains("AND completed"));
}

#[test]
fn migration_is_additive_with_one_challenge_per_day() {
    let m = include_str!("../../migrations/0011_daily_challenges.sql");
    let up = m.to_uppercase().replace("ON DELETE", "");
    for bad in [
        "DROP ",
        "DELETE ",
        "UPDATE ",
        "TRUNCATE",
        "RENAME",
        "ALTER COLUMN",
    ] {
        assert!(!up.contains(bad), "{bad}");
    }
    // The only ALTER adds a nullable column.
    for line in up.lines().filter(|l| l.contains("ALTER TABLE")) {
        assert!(line.contains("ADD COLUMN IF NOT EXISTS"), "{line}");
    }
    let n = norm(m);
    assert!(n.contains("UNIQUE (user_id, day)"));
    assert!(n.contains("UNIQUE (challenge_id, idx)"));
    assert!(n.contains("ADD COLUMN IF NOT EXISTS daily_challenge_id UUID UNIQUE"));
}

/// Cycle 16: "recently practised" ignores "Fix my mistakes" sessions (their `skill_id` is just
/// the first topic's skill).
#[test]
fn recently_practised_is_practice_only() {
    let s = LAST_PRACTISED_SQL
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(s.contains("AND kind = 'practice'"), "{s}");
}

#[test]
fn unlocked_but_unstarted_skills_never_come_up() {
    // Suggestion #10: the next skill is unlocked but the player hasn't started it.
    let t = now() - Duration::days(2);
    let skills = vec![
        info(1, 0, 2, Some(t)),
        info(2, 0, 0, Some(t)), // practised, no stars yet: studied
        info(3, 0, 0, None),    // unlocked, never practised: not studied
        info(4, 1, 0, None),
    ];
    let unlocked = HashSet::from([1, 2, 3, 4]);
    let p = pool(&skills, &unlocked, false);
    assert_eq!(p.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2]);
    // With real generators: only the two studied skills appear in the questions.
    let mut real = curriculum_infos(&HashMap::from([(1, 2)]));
    real[1].last_practised = Some(t);
    let p = pool(&real, &HashSet::from([1, 2, 3]), false);
    for seed in 0..100u64 {
        let qs = generate(&p, now(), &mut StdRng::seed_from_u64(seed)).unwrap();
        assert!(qs.iter().all(|(id, _)| *id == 1 || *id == 2));
    }
    // Nothing studied yet: fall back to what is unlocked.
    let fresh = vec![info(1, 0, 0, None), info(2, 0, 0, None)];
    let p = pool(&fresh, &HashSet::from([1]), true);
    assert_eq!(p.iter().map(|s| s.id).collect::<Vec<_>>(), [1]);
}
