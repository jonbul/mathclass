use super::*;
use crate::game::{shielded_effective_streak, shielded_streak_after_finish, streak_after_finish};

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn row(week: &str, sessions: i32, stars: i32, goal: Option<(&str, i32)>) -> WeekRow {
    WeekRow {
        week_start: d(week),
        sessions,
        stars,
        goal_kind: goal.map(|g| g.0.to_string()),
        goal_target: goal.map(|g| g.1),
        reached_at: None,
        reached_kind: None,
        reached_target: None,
        bonus_xp: 0,
    }
}

fn goal(kind: GoalKind, target: i32) -> Option<Goal> {
    Some(Goal { kind, target })
}

// ------------------------------------------------------------------ week boundaries

/// Weeks run Monday..Sunday on the UTC day (same day as the streak), across month, year and
/// leap-day boundaries.
#[test]
fn week_starts_on_monday_utc() {
    for (day, monday) in [
        ("2026-12-14", "2026-12-14"), // Monday is its own week start
        ("2026-12-16", "2026-12-14"),
        ("2026-12-20", "2026-12-14"), // Sunday still belongs to that week
        ("2026-12-21", "2026-12-21"), // next Monday starts a new week
        ("2026-12-31", "2026-12-28"),
        ("2027-01-03", "2026-12-28"), // the week spans the new year
        ("2027-01-04", "2027-01-04"),
        ("2028-03-01", "2028-02-28"), // leap year: Feb 29 inside the week
        ("2026-11-01", "2026-10-26"), // a month boundary (and the EU DST change weekend)
    ] {
        assert_eq!(week_start(d(day)), d(monday), "{day}");
        assert_eq!(week_start(d(monday)).weekday(), chrono::Weekday::Mon);
    }
    // The UTC day decides: Sunday 23:59 UTC and Monday 00:00 UTC are different weeks, even
    // though both are Monday in Madrid.
    let sun = DateTime::parse_from_rfc3339("2026-12-20T23:59:59Z")
        .unwrap()
        .with_timezone(&Utc)
        .date_naive();
    let mon = DateTime::parse_from_rfc3339("2026-12-21T00:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
        .date_naive();
    assert_eq!(week_start(sun), d("2026-12-14"));
    assert_eq!(week_start(mon), d("2026-12-21"));
    // Progress of last week's row is not this week's.
    let r = row("2026-12-14", 4, 0, Some(("sessions", 3)));
    assert_eq!(
        current_progress(Some(&r), goal(GoalKind::Sessions, 3), d("2026-12-21")),
        ProgressOut::empty(d("2026-12-21"))
    );
    assert_eq!(
        current_progress(Some(&r), goal(GoalKind::Sessions, 3), d("2026-12-20")).value,
        4
    );
}

// ------------------------------------------------------------------ goals

#[test]
fn only_the_allowed_goals_are_valid() {
    for (kind, targets) in [
        (GoalKind::Sessions, SESSIONS_TARGETS),
        (GoalKind::Stars, STARS_TARGETS),
    ] {
        for target in targets {
            assert!(
                Goal { kind, target }.validate().is_ok(),
                "{kind:?} {target}"
            );
        }
    }
    assert_eq!(SESSIONS_TARGETS, [3, 5, 7]);
    assert_eq!(STARS_TARGETS, [5, 10, 20]);
    for (kind, target) in [
        (GoalKind::Sessions, 4),
        (GoalKind::Sessions, 10),
        (GoalKind::Sessions, 0),
        (GoalKind::Sessions, -3),
        (GoalKind::Stars, 3),
        (GoalKind::Stars, 7),
        (GoalKind::Stars, 1000),
    ] {
        let e = Goal { kind, target }.validate().unwrap_err();
        assert_eq!((e.code(), e.status().as_u16()), ("validation_error", 400));
        assert_eq!(e.to_string(), GOAL_ERROR);
    }
    // Stored columns: both NULL = none; anything invalid is treated as none.
    assert_eq!(Goal::from_columns(None, None), None);
    assert_eq!(
        Goal::from_columns(Some("stars"), Some(10)),
        goal(GoalKind::Stars, 10)
    );
    assert_eq!(Goal::from_columns(Some("stars"), None), None);
    assert_eq!(Goal::from_columns(Some("xp"), Some(10)), None);
    assert_eq!(Goal::from_columns(Some("sessions"), Some(4)), None);
}

#[test]
fn goal_json_shape() {
    let g: Goal = serde_json::from_str(r#"{"kind": "sessions", "target": 5}"#).unwrap();
    assert_eq!(Some(g), goal(GoalKind::Sessions, 5));
    assert_eq!(
        serde_json::to_value(g).unwrap(),
        serde_json::json!({"kind": "sessions", "target": 5})
    );
    for bad in [
        r#"{"kind": "Sessions", "target": 5}"#,
        r#"{"kind": "xp", "target": 5}"#,
        r#"{"kind": "sessions", "target": "5"}"#,
        r#"{"kind": "sessions", "target": 5.0}"#,
        r#"{"kind": "sessions", "target": 5.5}"#,
        r#"{"kind": "sessions"}"#,
        r#"{"target": 5}"#,
        r#"{"kind": "sessions", "target": 5, "extra": 1}"#,
        r#"{"kind": null, "target": 5}"#,
        r#""sessions""#,
        r#"[3]"#,
        r#"3"#,
    ] {
        assert!(serde_json::from_str::<Goal>(bad).is_err(), "{bad}");
    }
}

// ------------------------------------------------------------------ what counts

/// Stars count only when a skill's best stars rise; replays and worse results add nothing.
#[test]
fn only_risen_stars_count() {
    assert_eq!(star_rise(0, 2), 2);
    assert_eq!(star_rise(2, 3), 1);
    assert_eq!(star_rise(3, 3), 0);
    assert_eq!(star_rise(3, 1), 0);
    assert_eq!(star_rise(2, 0), 0);
    assert_eq!(star_rise(0, 0), 0);
    // Farming a mastered skill never adds stars, however often.
    assert_eq!((0..50).map(|_| star_rise(3, 3)).sum::<i32>(), 0);
    // The value follows the goal's kind (sessions without a goal).
    assert_eq!(value_for(Some(GoalKind::Stars), 4, 9), 9);
    assert_eq!(value_for(Some(GoalKind::Sessions), 4, 9), 4);
    assert_eq!(value_for(None, 4, 9), 4);
}

/// Only practice finishes (sessions route) record weekly progress: the daily challenge, world
/// exams, lessons and duels never touch the weekly goal or the shields (like the streak).
#[test]
fn only_streak_finishes_count_for_the_week() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/");
    for f in [
        "daily.rs",
        "exam.rs",
        "duel.rs",
        "routes/daily.rs",
        "routes/exams.rs",
        "routes/duels.rs",
        "routes/lessons.rs",
    ] {
        let src = std::fs::read_to_string(format!("{root}{f}")).unwrap();
        for bad in [
            "weekly::",
            "weekly_goals",
            "streak_shields",
            "shield_used_notice",
        ] {
            assert!(!src.contains(bad), "{f} uses {bad}");
        }
    }
    for sql in crate::daily::WRITE_SQL
        .iter()
        .chain(crate::exam::ALL_SQL)
        .chain(crate::duel::ALL_SQL)
    {
        assert!(!sql.contains("weekly_goals"), "{sql}");
        assert!(!sql.contains("streak_shields"), "{sql}");
    }
    // The sessions finish records exactly one session per counting finish, with the stars risen.
    let src = std::fs::read_to_string(format!("{root}routes/sessions.rs")).unwrap();
    assert_eq!(src.matches("weekly::record_finish(").count(), 1);
    assert!(src.contains("weekly::star_rise(prior_stars, stars)"));
    let flat = RECORD_FINISH_SQL
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(flat.contains("sessions = weekly_goals.sessions + EXCLUDED.sessions"));
    assert!(flat.contains("stars = weekly_goals.stars + EXCLUDED.stars"));
}

// ------------------------------------------------------------------ reaching once

/// The reach is a conditional update (once per week, only when met) and the bonus XP event is
/// unique per user and week; the shield is capped in SQL.
#[test]
fn reach_is_guarded_in_sql() {
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let reach = flat(REACH_SQL);
    assert!(reach.contains("WHERE user_id = $1 AND week_start = $2 AND reached_at IS NULL"));
    assert!(
        reach.contains("(CASE goal_kind WHEN 'stars' THEN stars ELSE sessions END) >= goal_target")
    );
    assert!(reach.contains("RETURNING"));
    let ev = flat(BONUS_XP_EVENT_SQL);
    assert!(ev.contains("ON CONFLICT (user_id, weekly_goal_week) DO NOTHING"));
    let mig = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/migrations/0017_weekly_goals.sql"
    ))
    .unwrap();
    assert!(flat(&mig).contains("CREATE UNIQUE INDEX IF NOT EXISTS xp_events_weekly_goal_uniq ON xp_events (user_id, weekly_goal_week)"));
    assert!(flat(&mig).contains("PRIMARY KEY (user_id, week_start)"));
    assert!(flat(&mig).contains("CHECK (streak_shields BETWEEN 0 AND 2)"));
    assert!(flat(REWARD_SQL).contains("streak_shields = LEAST($3, u.streak_shields + 1)"));
    assert_eq!(BONUS_XP, 30);
    assert_eq!(crate::game::MAX_SHIELDS, 2);
}

// ------------------------------------------------------------------ shields

/// One missed day and one shield: the shield is spent and the streak goes on.
#[test]
fn one_miss_spends_one_shield() {
    let today = d("2026-12-16");
    let s = shielded_streak_after_finish(true, Some(d("2026-12-14")), 5, 1, today);
    assert_eq!(s.streak, 6);
    assert_eq!((s.stored, s.last_active), (6, Some(today)));
    assert_eq!((s.shields, s.spent, s.saved), (0, 1, Some(5)));
    // Two shields, one miss: only one is spent.
    let s = shielded_streak_after_finish(true, Some(d("2026-12-14")), 5, 2, today);
    assert_eq!((s.streak, s.shields, s.spent), (6, 1, 1));
}

/// Two missed days need two shields; with one the streak breaks and the shield is kept.
#[test]
fn two_misses_with_one_shield_break_the_streak() {
    let today = d("2026-12-16");
    let s = shielded_streak_after_finish(true, Some(d("2026-12-13")), 5, 1, today);
    assert_eq!(s.streak, 1);
    assert_eq!((s.shields, s.spent, s.saved), (1, 0, None));
    let s = shielded_streak_after_finish(true, Some(d("2026-12-13")), 5, 2, today);
    assert_eq!((s.streak, s.shields, s.spent, s.saved), (6, 0, 2, Some(5)));
    // Three missed days can never be bridged (at most 2 shields).
    let s = shielded_streak_after_finish(true, Some(d("2026-12-12")), 5, 2, today);
    assert_eq!((s.streak, s.shields, s.spent), (1, 2, 0));
}

/// No miss, an empty session, no streak or no shields: nothing is spent and the result is
/// exactly the old rule.
#[test]
fn shields_change_nothing_else() {
    let today = d("2026-12-16");
    // Played today or yesterday: no spend.
    for last in ["2026-12-16", "2026-12-15"] {
        let s = shielded_streak_after_finish(true, Some(d(last)), 5, 2, today);
        assert_eq!((s.spent, s.shields), (0, 2), "{last}");
    }
    // Empty session: nothing spent, the streak still shows (alive thanks to the shield).
    let s = shielded_streak_after_finish(false, Some(d("2026-12-14")), 5, 1, today);
    assert_eq!((s.streak, s.stored, s.shields, s.spent), (5, 5, 1, 0));
    assert_eq!(s.last_active, Some(d("2026-12-14")));
    // A broken (0) stored streak is not "saved".
    let s = shielded_streak_after_finish(true, Some(d("2026-12-14")), 0, 1, today);
    assert_eq!((s.streak, s.spent, s.shields), (1, 0, 1));
    // 0 shields: identical to the old rule for every gap.
    for gap in 0..6u64 {
        let last = today - Days::new(gap);
        for counts in [true, false] {
            let s = shielded_streak_after_finish(counts, Some(last), 4, 0, today);
            assert_eq!(
                (s.streak, s.stored, s.last_active),
                streak_after_finish(counts, Some(last), 4, today),
                "gap {gap} counts {counts}"
            );
            assert_eq!(
                shielded_effective_streak(Some(last), 4, 0, today),
                crate::game::effective_streak(Some(last), 4, today)
            );
        }
    }
    let s = shielded_streak_after_finish(true, None, 0, 2, today);
    assert_eq!((s.streak, s.shields, s.spent), (1, 2, 0));
}

/// Shown streak: alive while the held shields can still bridge the missed days.
#[test]
fn shown_streak_counts_held_shields() {
    let today = d("2026-12-16");
    assert_eq!(
        shielded_effective_streak(Some(d("2026-12-14")), 5, 0, today),
        0
    );
    assert_eq!(
        shielded_effective_streak(Some(d("2026-12-14")), 5, 1, today),
        5
    );
    assert_eq!(
        shielded_effective_streak(Some(d("2026-12-13")), 5, 1, today),
        0
    );
    assert_eq!(
        shielded_effective_streak(Some(d("2026-12-13")), 5, 2, today),
        5
    );
    assert_eq!(
        shielded_effective_streak(Some(d("2026-12-12")), 5, 2, today),
        0
    );
    assert_eq!(shielded_effective_streak(None, 0, 2, today), 0);
}

// ------------------------------------------------------------------ history

#[test]
fn history_has_eight_weeks_oldest_first() {
    let today = d("2026-12-16");
    let mut reached = row("2026-11-30", 5, 1, Some(("stars", 10)));
    reached.reached_at = Some(Utc::now());
    reached.reached_kind = Some("sessions".into());
    reached.reached_target = Some(5);
    let rows = vec![
        // Before the window: its goal fills the first weeks.
        row("2026-10-12", 2, 0, Some(("sessions", 3))),
        row("2026-11-09", 1, 4, Some(("stars", 5))),
        reached,
        row("2026-12-07", 0, 0, None),
    ];
    let h = history(&rows, goal(GoalKind::Sessions, 7), today);
    assert_eq!(h.len(), HISTORY_WEEKS);
    let starts: Vec<String> = h.iter().map(|w| w.week_start.to_string()).collect();
    assert_eq!(
        starts,
        [
            "2026-10-26",
            "2026-11-02",
            "2026-11-09",
            "2026-11-16",
            "2026-11-23",
            "2026-11-30",
            "2026-12-07",
            "2026-12-14"
        ]
    );
    // Gap weeks keep the goal in force, with 0 progress.
    assert_eq!(h[0].goal, goal(GoalKind::Sessions, 3));
    assert_eq!((h[0].value, h[0].reached), (0, false));
    assert_eq!(h[2].goal, goal(GoalKind::Stars, 5));
    assert_eq!(h[2].value, 4);
    assert_eq!(h[3].goal, goal(GoalKind::Stars, 5));
    // A reached week shows the goal it reached (changed afterwards to stars 10).
    assert_eq!(h[5].goal, goal(GoalKind::Sessions, 5));
    assert_eq!((h[5].value, h[5].reached), (5, true));
    // Cleared goal: null, value = sessions.
    assert_eq!(h[6].goal, None);
    // The current week (no row yet) shows the current goal.
    assert_eq!(h[7].goal, goal(GoalKind::Sessions, 7));
    assert_eq!((h[7].value, h[7].reached), (0, false));
    let v = serde_json::to_value(&h[5]).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"week_start": "2026-11-30",
            "goal": {"kind": "sessions", "target": 5}, "value": 5, "reached": true})
    );
    // A new player: 8 empty weeks without a goal.
    let h = history(&[], None, today);
    assert_eq!(h.len(), 8);
    assert!(h
        .iter()
        .all(|w| w.goal.is_none() && w.value == 0 && !w.reached));
}
