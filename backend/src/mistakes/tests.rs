use super::*;
use rand::{rngs::StdRng, SeedableRng};

fn t0() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-07T12:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn days_ago(d: i64) -> DateTime<Utc> {
    t0() - Duration::days(d)
}

fn mins(m: i64) -> DateTime<Utc> {
    t0() + Duration::minutes(m)
}

fn key(skill: i32, code: Option<&str>) -> TopicKey {
    TopicKey::new(skill, code)
}

fn m(skill: i32, code: Option<&str>, at: DateTime<Utc>, pos: usize, fp: &str) -> Mistake {
    Mistake {
        key: key(skill, code),
        at,
        position: pos,
        fingerprint: fp.into(),
    }
}

fn order() -> HashMap<i32, usize> {
    HashMap::from([(1, 0), (2, 1), (3, 2), (4, 3)])
}

fn all(_: i32) -> bool {
    true
}

fn topic(skill: i32, code: Option<&str>, count: i64, last_seen: DateTime<Utc>) -> Topic {
    Topic {
        key: key(skill, code),
        count,
        last_seen,
        position: 5,
        seen: vec![],
        order: *order().get(&skill).unwrap_or(&99),
        fixed_progress: 0,
    }
}

fn att(skill: i32, code: Option<&str>, correct: bool, at: DateTime<Utc>) -> Attempt {
    Attempt {
        key: key(skill, code),
        correct,
        at,
    }
}

// ------------------------------------------------------------------ grouping

#[test]
fn groups_by_skill_and_code_and_counts() {
    let ms = vec![
        m(1, Some("forgot_carry"), days_ago(3), 4, "a"),
        m(1, Some("forgot_carry"), days_ago(1), 7, "b"),
        m(1, Some("forgot_carry"), days_ago(2), 2, "b"),
        m(1, Some("off_by_one"), days_ago(1), 3, "c"),
        m(1, None, days_ago(1), 3, "d"),
        m(2, Some("forgot_carry"), days_ago(1), 3, "e"),
    ];
    let mut g = group(&ms, window_start(t0()), &order(), all);
    g.sort_by(|a, b| a.key.cmp(&b.key));
    let keys: Vec<&TopicKey> = g.iter().map(|t| &t.key).collect();
    assert_eq!(
        keys,
        vec![
            &key(1, None),
            &key(1, Some("forgot_carry")),
            &key(1, Some("off_by_one")),
            &key(2, Some("forgot_carry")),
        ]
    );
    let carry = &g[1];
    assert_eq!(carry.count, 3);
    assert_eq!(carry.last_seen, days_ago(1));
    // The position of the most recent occurrence.
    assert_eq!(carry.position, 7);
    // Each failed question once.
    assert_eq!(carry.seen, vec!["a".to_string(), "b".to_string()]);
}

#[test]
fn only_the_last_30_days_count() {
    let ms = vec![
        m(1, Some("forgot_carry"), days_ago(31), 4, "a"),
        m(
            1,
            Some("forgot_carry"),
            days_ago(30) + Duration::seconds(1),
            4,
            "b",
        ),
        m(2, Some("off_by_one"), days_ago(40), 4, "c"),
    ];
    let g = group(&ms, window_start(t0()), &order(), all);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].count, 1);
    assert_eq!(g[0].seen, vec!["b".to_string()]);
    assert_eq!(WINDOW_DAYS, 30);
    assert_eq!(window_start(t0()), days_ago(30));
}

#[test]
fn locked_and_unknown_skills_are_left_out() {
    let ms = vec![
        m(1, None, days_ago(1), 4, "a"),
        m(3, None, days_ago(1), 4, "b"),
        m(99, None, days_ago(1), 4, "c"),
    ];
    let g = group(&ms, window_start(t0()), &order(), |id| id != 3);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].key.skill_id, 1);
}

#[test]
fn failed_position_per_source() {
    // Practice and duels: the index scaled to 10 questions.
    assert_eq!(failed_position("practice", 7, 10, None, 0), 7);
    assert_eq!(failed_position("duel", 7, 8, None, 0), 8);
    assert_eq!(failed_position("duel", 0, 8, None, 3), 0);
    assert_eq!(failed_position("practice", 30, 10, None, 0), 9);
    assert_eq!(failed_position("practice", 3, 0, None, 0), 0);
    // Mistakes sessions: the stored position (index fallback for safety).
    assert_eq!(failed_position("mistakes", 0, 10, Some(8), 0), 8);
    assert_eq!(failed_position("mistakes", 4, 10, None, 0), 4);
    assert_eq!(failed_position("mistakes", 4, 10, Some(40), 0), 9);
    // Exams: fixed; daily: the middle of the range for the current stars.
    assert_eq!(failed_position("exam", 0, 12, None, 0), EXAM_POSITION);
    let daily: Vec<usize> = (0..=3)
        .map(|s| failed_position("daily", 0, 8, None, s))
        .collect();
    assert_eq!(daily, vec![1, 3, 5, 7]);
    for s in SOURCES {
        assert!(failed_position(s, 5, 10, Some(5), 2) <= 9);
    }
}

#[test]
fn new_positions_stay_near_the_failed_one() {
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..50 {
        let mut p = near_positions(5, &mut rng);
        p.sort_unstable();
        assert_eq!(p, vec![4, 5, 6]);
        let mut p = near_positions(0, &mut rng);
        p.sort_unstable();
        assert_eq!(p, vec![0, 1]);
        let mut p = near_positions(9, &mut rng);
        p.sort_unstable();
        assert_eq!(p, vec![8, 9]);
        let mut p = near_positions(40, &mut rng);
        p.sort_unstable();
        assert_eq!(p, vec![8, 9]);
    }
    // Every generated question of a session lands within ±1 of the failed position.
    let mut seen = HashSet::new();
    for seed in 0..40 {
        let mut rng = StdRng::seed_from_u64(seed);
        let (_, pos) = pick_question(
            "add_within_100",
            None,
            5,
            &HashSet::new(),
            &SessionRules::new(),
            &mut rng,
        )
        .unwrap();
        assert!((4..=6).contains(&pos));
        seen.insert(pos);
    }
    assert_eq!(seen.len(), 3);
}

// ------------------------------------------------------------------ ordering

#[test]
fn recent_first_then_frequent_then_latest() {
    let now = t0();
    let mut ts = vec![
        topic(1, Some("a"), 9, days_ago(10)), // old but frequent
        topic(2, Some("b"), 1, days_ago(1)),
        topic(3, Some("c"), 3, days_ago(2)),
        topic(4, Some("d"), 3, days_ago(1)),
        topic(1, None, 3, days_ago(1)),
        topic(1, Some("e"), 3, days_ago(1)),
    ];
    sort_topics(&mut ts, now);
    let got: Vec<(i32, Option<&str>)> = ts
        .iter()
        .map(|t| (t.key.skill_id, t.key.code.as_deref()))
        .collect();
    assert_eq!(
        got,
        vec![
            // Seen this week, 3 times, last seen yesterday: curriculum order, then code (None last).
            (1, Some("e")),
            (1, None),
            (4, Some("d")),
            // Same count, seen earlier.
            (3, Some("c")),
            (2, Some("b")),
            // Older than 7 days comes after every recent topic, however frequent.
            (1, Some("a")),
        ]
    );
}

#[test]
fn open_topics_are_sorted_and_capped_by_the_caller() {
    let ts: Vec<Topic> = (0..12)
        .map(|i| topic(1, Some(CODES_FOR_TEST[i]), 12 - i as i64, days_ago(1)))
        .collect();
    let open = open_topics(ts, &[], &[], t0());
    assert_eq!(open.len(), 12);
    assert_eq!(open[0].count, 12);
    let top: Vec<&Topic> = open.iter().take(MAX_TOPICS).collect();
    assert_eq!(top.len(), 8);
    assert_eq!(top[7].count, 5);
}

const CODES_FOR_TEST: [&str; 12] = [
    "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "b1", "b2", "b3",
];

// ------------------------------------------------------------------ fixed rule

#[test]
fn two_correct_in_a_row_fix_a_topic() {
    let k = key(1, Some("forgot_carry"));
    let seen = mins(0);
    assert_eq!(run_after(&[], &k, seen), (0, false));
    let one = [att(1, Some("forgot_carry"), true, mins(1))];
    assert_eq!(run_after(&one, &k, seen), (1, false));
    let two = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(1, Some("forgot_carry"), true, mins(2)),
    ];
    assert_eq!(run_after(&two, &k, seen), (2, true));
    assert_eq!(FIX_TARGET, 2);
}

#[test]
fn a_wrong_answer_resets_the_run() {
    let k = key(1, Some("forgot_carry"));
    let a = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(1, Some("forgot_carry"), false, mins(2)),
        att(1, Some("forgot_carry"), true, mins(3)),
    ];
    assert_eq!(run_after(&a, &k, mins(0)), (1, false));
    // Other topics' answers in between don't break it…
    let b = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(2, Some("forgot_carry"), false, mins(2)),
        att(1, None, false, mins(3)),
        att(1, Some("forgot_carry"), true, mins(4)),
    ];
    assert_eq!(run_after(&b, &k, mins(0)), (2, true));
}

#[test]
fn only_answers_after_the_last_occurrence_count() {
    let k = key(1, Some("forgot_carry"));
    let a = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(1, Some("forgot_carry"), true, mins(2)),
        att(1, Some("forgot_carry"), true, mins(5)),
    ];
    // A new mistake at minute 3: only the answer at minute 5 counts.
    assert_eq!(run_after(&a, &k, mins(3)), (1, false));
}

#[test]
fn fixed_topics_leave_the_list_and_come_back_after_a_new_mistake() {
    let k = key(1, Some("forgot_carry"));
    let fixes = vec![Fix {
        key: k.clone(),
        last_seen: mins(0),
    }];
    // Fixed: hidden.
    let open = open_topics(
        vec![topic(1, Some("forgot_carry"), 2, mins(0))],
        &[],
        &fixes,
        mins(10),
    );
    assert!(open.is_empty());
    // Occurrences before the fix never reopen it (same last occurrence).
    assert!(is_fixed(&fixes, &k, mins(0)));
    assert!(is_fixed(&fixes, &k, mins(-5)));
    // A new mistake later (anywhere): back with progress 0.
    let open = open_topics(
        vec![topic(1, Some("forgot_carry"), 3, mins(7))],
        &[],
        &fixes,
        mins(10),
    );
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].fixed_progress, 0);
    // Another topic of the same skill is not affected by this fix.
    assert!(!is_fixed(&fixes, &key(1, None), mins(0)));
    assert!(!is_fixed(&fixes, &key(2, Some("forgot_carry")), mins(0)));
}

#[test]
fn open_topics_carry_their_progress_and_hide_reached_ones() {
    let a = vec![
        att(1, Some("x"), true, mins(1)),
        att(2, Some("y"), true, mins(1)),
        att(2, Some("y"), true, mins(2)),
    ];
    let open = open_topics(
        vec![
            topic(1, Some("x"), 1, mins(0)),
            topic(2, Some("y"), 1, mins(0)),
        ],
        &a,
        &[],
        mins(5),
    );
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].key, key(1, Some("x")));
    assert_eq!(open[0].fixed_progress, 1);
}

#[test]
fn topic_status_after_an_answer() {
    let k = key(1, Some("forgot_carry"));
    let since = days_ago(30);
    let one = [att(1, Some("forgot_carry"), true, mins(1))];
    let two = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(1, Some("forgot_carry"), true, mins(2)),
    ];
    assert_eq!(
        topic_status(&k, Some(mins(0)), since, &one, &[]),
        TopicStatus {
            fixed_progress: 1,
            fixed: false,
            record_fix: None
        }
    );
    // Reached: record a fix for this occurrence.
    assert_eq!(
        topic_status(&k, Some(mins(0)), since, &two, &[]),
        TopicStatus {
            fixed_progress: 2,
            fixed: true,
            record_fix: Some(mins(0))
        }
    );
    // Already recorded (a concurrent answer, or a third question of the topic): nothing new.
    let fixes = [Fix {
        key: k.clone(),
        last_seen: mins(0),
    }];
    assert_eq!(
        topic_status(&k, Some(mins(0)), since, &two, &fixes),
        TopicStatus {
            fixed_progress: 2,
            fixed: true,
            record_fix: None
        }
    );
    // A wrong answer with the topic's own code is a new occurrence: progress back to 0.
    let after_wrong = [
        att(1, Some("forgot_carry"), true, mins(1)),
        att(1, Some("forgot_carry"), false, mins(2)),
    ];
    assert_eq!(
        topic_status(&k, Some(mins(2)), since, &after_wrong, &[]).fixed_progress,
        0
    );
    // No occurrence left in the window: never recorded.
    let s = topic_status(&k, None, since, &two, &[]);
    assert!(!s.fixed && s.record_fix.is_none());
}

// ------------------------------------------------------------------ session

#[test]
fn plan_interleaves_topics() {
    assert_eq!(plan(1, 10), vec![0; 10]);
    assert_eq!(plan(3, 10), vec![0, 1, 2, 0, 1, 2, 0, 1, 2, 0]);
    let p = plan(8, 10);
    assert_eq!(p, vec![0, 1, 2, 3, 4, 5, 6, 7, 0, 1]);
    assert!(plan(0, 10).is_empty());
    assert_eq!(SESSION_QUESTIONS, 10);
}

#[test]
fn questions_are_fresh_not_repeats() {
    // The first question this seed would give at position 0 is a failed one: never asked.
    let mut rng = StdRng::seed_from_u64(7);
    let first = generators::generate_at("count_to_20", &mut rng, 0, QUESTIONS_PER_SESSION).unwrap();
    let fp = question_fingerprint(&first);
    let avoid = HashSet::from([fp.clone()]);
    let mut rng = StdRng::seed_from_u64(7);
    // Only position 0 or 1 is tried here; repeat until position 0 came first.
    for seed in 0..20 {
        let mut rng = StdRng::seed_from_u64(seed);
        let (q, _) = pick_question(
            "count_to_20",
            None,
            0,
            &avoid,
            &SessionRules::new(),
            &mut rng,
        )
        .unwrap();
        assert_ne!(question_fingerprint(&q), fp);
    }
    // Unknown skill: no question.
    assert!(pick_question("nope", None, 0, &avoid, &SessionRules::new(), &mut rng).is_none());
}

#[test]
fn a_session_has_10_new_distinct_questions_near_the_failed_level() {
    let mut rng = StdRng::seed_from_u64(3);
    // Failed questions of the topics: whatever this seed would generate first.
    let failed: Vec<Question> = (0..5)
        .map(|i| {
            generators::generate_at("add_within_100", &mut rng, 8, 10)
                .unwrap_or_else(|| panic!("{i}"))
        })
        .collect();
    let t = Topic {
        seen: failed.iter().map(question_fingerprint).collect(),
        // Carrying questions are the hard ones (positions 7–9) in this skill.
        position: 8,
        ..topic(1, Some("forgot_carry"), 3, mins(0))
    };
    let u = Topic {
        position: 2,
        ..topic(2, None, 1, mins(0))
    };
    let topics = vec![
        ("add_within_100".to_string(), t.clone()),
        ("multiply_one_digit".to_string(), u),
    ];
    for seed in 0..30 {
        let mut rng = StdRng::seed_from_u64(seed);
        let qs = generate_session(&topics, &mut rng).unwrap();
        assert_eq!(qs.len(), 10);
        let mut fps = HashSet::new();
        for (i, p) in qs.iter().enumerate() {
            assert_eq!(p.topic, i % 2);
            let fp = question_fingerprint(&p.question);
            assert!(fps.insert(fp.clone()), "repeat in session: {fp}");
            if p.topic == 0 {
                assert!(!t.seen.contains(&fp), "a failed question again: {fp}");
                assert!((7..=9).contains(&p.position));
                // The topic's mistake is possible in each of its questions (best effort; for
                // this skill it always works).
                assert!(
                    mistake_possible("add_within_100", &p.question, "forgot_carry"),
                    "{} {:?}",
                    p.question.expression,
                    p.question.choices
                );
            } else {
                assert!((1..=3).contains(&p.position));
            }
        }
    }
}

#[test]
fn mistake_preference_is_best_effort() {
    // A code the skill can never show: still a fresh question (no endless loop, no failure).
    let mut rng = StdRng::seed_from_u64(1);
    let q = pick_question(
        "count_to_20",
        Some("differentiated_instead"),
        3,
        &HashSet::new(),
        &SessionRules::new(),
        &mut rng,
    );
    assert!(q.is_some());
}

// ------------------------------------------------------------------ rewards

#[test]
fn xp_is_2_per_correct_without_bonus() {
    assert_eq!(reward(10, 10), (20, true));
    assert_eq!(reward(10, 7), (14, true));
    assert_eq!(reward(3, 0), (0, true));
    // The practice rule would give 10 per correct + 20 for a perfect session.
    assert_eq!(game::xp_for(10, 3, false), 120);
    assert_eq!(reward(10, 10).0, game::xp_for(10, 3, true));
}

#[test]
fn an_empty_session_does_not_count() {
    assert_eq!(reward(0, 0), (0, false));
    // Not counted → the practice streak and last active day stay as they were.
    let d = t0().date_naive();
    let yesterday = d.pred_opt().unwrap();
    let (_, stored, last) = game::streak_after_finish(false, Some(yesterday), 4, d);
    assert_eq!((stored, last), (4, Some(yesterday)));
    // Counted (≥ 1 answer) → it is practice: the streak goes on.
    let (streak, _, last) = game::streak_after_finish(reward(1, 0).1, Some(yesterday), 4, d);
    assert_eq!((streak, last), (5, Some(d)));
}

// ------------------------------------------------------------------ SQL

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn sources_are_the_players_own_answers() {
    let s = flat(SOURCES_SQL);
    // Every branch is filtered on the caller.
    assert_eq!(s.matches("user_id = $1").count(), 4, "{s}");
    for from in [
        "FROM session_questions q JOIN practice_sessions ps",
        "FROM exam_questions q JOIN world_exams e",
        "FROM duel_answers a",
        "FROM daily_questions q JOIN daily_challenges c",
    ] {
        assert!(s.contains(from), "{from}");
    }
    // Practice of both kinds; exams/daily only finished; duels only the caller's finished play.
    assert!(s.contains("SELECT ps.kind AS source"));
    assert!(s.contains("e.user_id = $1 AND e.finished_at IS NOT NULL"));
    assert!(s.contains("c.user_id = $1 AND c.finished_at IS NOT NULL"));
    assert!(s.contains("p.duel_id = a.duel_id AND p.user_id = a.user_id"));
    assert!(s.contains("a.user_id = $1 AND p.finished_at IS NOT NULL"));
    // Wrong, answered, within the window.
    assert_eq!(s.matches("correct = FALSE").count(), 4);
    assert_eq!(s.matches("user_answer IS NOT NULL").count(), 3);
    assert_eq!(s.matches("answered_at >= $2").count(), 4);
    assert!(s.ends_with(&format!("ORDER BY m.answered_at DESC LIMIT {MAX_SCANNED}")));
    assert!(s.contains("($3::INT IS NULL OR m.skill_id = $3)"));
    // Each source label used in SQL is a known source.
    for src in ["'exam'", "'duel'", "'daily'"] {
        assert!(SOURCES.contains(&src.trim_matches('\'')));
    }
}

#[test]
fn attempts_are_mistakes_session_answers_in_order() {
    let s = flat(ATTEMPTS_SQL);
    assert!(s.contains("ps.user_id = $1 AND ps.kind = 'mistakes'"));
    assert!(s.contains("q.user_answer IS NOT NULL"));
    assert!(s.ends_with("ORDER BY q.answered_at, q.idx"));
}

#[test]
fn concurrency_guards() {
    // A fix is recorded once per topic occurrence, whatever races.
    let f = flat(INSERT_FIX_SQL);
    assert!(f.contains("ON CONFLICT (user_id, skill_id, code, last_seen) DO NOTHING"));
    // An answer is stored once.
    let a = flat(ANSWER_SQL);
    assert!(a.contains("AND user_answer IS NULL"));
    assert!(a.contains("clock_timestamp()"));
    // Finish: only mistakes sessions, no stars, nothing about best times or progress.
    let fin = flat(FINISH_SQL);
    assert!(fin.contains("stars = 0"));
    assert!(fin.contains("WHERE id = $3 AND kind = 'mistakes'"));
    for bad in ["best_time", "skill_progress", "users"] {
        assert!(!fin.contains(bad), "{bad}");
    }
    let m = include_str!("../../migrations/0012_mistakes.sql");
    assert!(m.contains("UNIQUE (user_id, skill_id, code, last_seen)"));
}

#[test]
fn sessions_are_stored_as_mistakes() {
    assert!(flat(INSERT_SESSION_SQL).ends_with("VALUES ($1, $2, $3, $4, 'mistakes')"));
    let q = flat(INSERT_QUESTION_SQL);
    assert!(q.contains("skill_id, topic_code, difficulty"));
    assert_eq!(q.matches('$').count(), 16);
    assert!(flat(FIXED_TOTAL_SQL).contains("SELECT DISTINCT skill_id, code FROM mistake_fixes"));
    assert!(flat(SESSION_FIXES_SQL).contains("WHERE session_id = $1 AND user_id = $2"));
}

#[test]
fn migration_is_additive() {
    let m = include_str!("../../migrations/0012_mistakes.sql");
    let up = m.to_uppercase();
    let up = up
        .replace("ON DELETE CASCADE", "")
        .replace("ON DELETE SET NULL", "");
    for bad in [
        "DROP ",
        "DELETE ",
        "UPDATE ",
        "TRUNCATE",
        "ALTER COLUMN",
        "RENAME",
    ] {
        assert!(!up.contains(bad), "{bad}");
    }
    for line in up.lines().filter(|l| l.starts_with("ALTER TABLE")) {
        assert!(line.contains("ADD COLUMN IF NOT EXISTS"), "{line}");
    }
    assert!(m.contains("DEFAULT 'practice'"));
}

#[test]
fn stored_codes() {
    let k = key(3, None);
    assert_eq!(k.stored_code(), "");
    assert_eq!(TopicKey::from_stored(3, ""), k);
    let k = key(3, Some("forgot_pi"));
    assert_eq!(TopicKey::from_stored(3, k.stored_code()), k);
}

// ------------------------------------------------------------------ labels

#[test]
fn every_code_has_a_short_label_in_five_languages() {
    for code in diagnosis::CODES {
        assert!(labels::has_label(code), "{code} has no label");
        let l = labels::label(Some(code));
        for text in l.all() {
            assert!(!text.trim().is_empty(), "{code}");
            assert!(text.chars().count() <= 40, "{code}: {text}");
            assert_ne!(text, *code, "{code}: untranslated");
        }
        // Catalan uses the typographic apostrophe.
        assert!(!l.ca.contains('\''), "{code}: {}", l.ca);
    }
    let other = labels::label(None);
    assert_eq!(other.en, "Other mistakes");
    assert_eq!(other.gl, "Outros erros");
    // A code from a newer server still has a label.
    assert_eq!(labels::label(Some("brand_new_code")).en, "brand_new_code");
}
