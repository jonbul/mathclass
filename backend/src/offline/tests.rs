//! Pure rules of offline practice (cycle 41).

use super::*;
use chrono::TimeZone;
use serde_json::json;

fn t(day: u32, h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, h, m, s).unwrap()
}

// ------------------------------------------------------------------ skills

#[test]
fn pack_skills_are_current_then_next_unlocked_then_previous() {
    let order = [1, 2, 3, 4, 5, 6, 7];
    let unlocked: HashSet<i32> = [1, 2, 3, 5, 6].into();
    let stars: HashMap<i32, i16> = [(1, 3), (2, 3), (3, 1)].into();
    // Default current = the first unlocked skill with < 3 stars; then the next 2 unlocked.
    assert_eq!(pick_skills(&order, &unlocked, &stars, None), vec![3, 5, 6]);
    // Explicit current skill.
    assert_eq!(
        pick_skills(&order, &unlocked, &stars, Some(2)),
        vec![2, 3, 5]
    );
    // Near the end: the previous unlocked skills fill the gap, nearest first.
    assert_eq!(
        pick_skills(&order, &unlocked, &stars, Some(6)),
        vec![6, 5, 3]
    );
    assert_eq!(
        pick_skills(&order, &unlocked, &stars, Some(5)),
        vec![5, 6, 3]
    );
    // A locked "current" skill is never used (the default applies).
    assert_eq!(
        pick_skills(&order, &unlocked, &stars, Some(4)),
        vec![3, 5, 6]
    );
    // Every unlocked skill mastered: the last unlocked skill is current.
    let all3: HashMap<i32, i16> = [(1, 3), (2, 3), (3, 3), (5, 3), (6, 3)].into();
    assert_eq!(pick_skills(&order, &unlocked, &all3, None), vec![6, 5, 3]);
    // A new player: only skill 1.
    assert_eq!(
        pick_skills(&order, &[1].into(), &HashMap::new(), None),
        vec![1]
    );
    // Nothing unlocked: empty; never a locked skill.
    assert!(pick_skills(&order, &HashSet::new(), &HashMap::new(), None).is_empty());
    for cur in [None, Some(1), Some(7)] {
        let got = pick_skills(&order, &unlocked, &stars, cur);
        assert!(got.len() <= PACK_SKILLS);
        assert!(got.iter().all(|s| unlocked.contains(s)), "{got:?}");
    }
}

// ------------------------------------------------------------------ signature

fn ids() -> Vec<Uuid> {
    (0..10).map(|_| Uuid::new_v4()).collect()
}

#[test]
fn signature_covers_every_field_and_rejects_tampering() {
    let key = b"0123456789abcdef0123456789abcdef";
    let q = ids();
    let base = Signed {
        offline_session_id: Uuid::new_v4(),
        pack_id: Uuid::new_v4(),
        user_id: 7,
        skill_id: 3,
        expires_at: t(24, 10, 0, 0),
        question_ids: &q,
    };
    let sig = base.sign(key);
    assert_eq!(sig.len(), 64);
    assert!(sig
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert!(base.verify(key, &sig));
    assert!(base.verify(key, &format!(" {sig} ")));
    // Deterministic, and the key matters.
    assert_eq!(base.sign(key), sig);
    assert!(!base.verify(b"another key another key another k", &sig));
    // A flipped character, a truncated or a non-hex signature.
    let mut flipped: Vec<char> = sig.chars().collect();
    flipped[10] = if flipped[10] == 'a' { 'b' } else { 'a' };
    assert!(!base.verify(key, &flipped.iter().collect::<String>()));
    assert!(!base.verify(key, &sig[..62]));
    assert!(!base.verify(key, "zz"));
    assert!(!base.verify(key, ""));
    // Each covered field changes the signature.
    let other_q = ids();
    let mut swapped = q.clone();
    swapped.swap(0, 1);
    let variants = [
        Signed {
            offline_session_id: Uuid::new_v4(),
            ..base
        },
        Signed {
            pack_id: Uuid::new_v4(),
            ..base
        },
        Signed { user_id: 8, ..base },
        Signed {
            skill_id: 4,
            ..base
        },
        Signed {
            expires_at: t(25, 10, 0, 0),
            ..base
        },
        Signed {
            question_ids: &other_q,
            ..base
        },
        Signed {
            question_ids: &swapped,
            ..base
        },
        Signed {
            question_ids: &q[..9],
            ..base
        },
    ];
    for v in &variants {
        assert!(!v.verify(key, &sig));
    }
    // Sub-second precision is not covered (Postgres stores microseconds).
    let fine = Signed {
        expires_at: t(24, 10, 0, 0) + Duration::nanoseconds(123_456_789),
        ..base
    };
    assert!(fine.verify(key, &sig));
}

// ------------------------------------------------------------------ timing

fn timing(started: DateTime<Utc>, finished: DateTime<Utc>, now: DateTime<Utc>) -> Timing {
    let issued_at = t(10, 8, 0, 0);
    Timing {
        issued_at,
        expires_at: expires_at(issued_at),
        started_at: started,
        finished_at: finished,
        now,
        answered: 10,
    }
}

#[test]
fn pack_windows() {
    let i = t(10, 8, 0, 0);
    assert_eq!(expires_at(i), t(17, 8, 0, 0));
    assert_eq!(sync_until(expires_at(i)), t(24, 8, 0, 0));
}

#[test]
fn plausible_recent_results_are_backdated_to_their_finish() {
    let c = check_timing(timing(t(12, 9, 0, 0), t(12, 9, 5, 0), t(13, 18, 0, 0))).unwrap();
    assert_eq!(
        c,
        Credit {
            at: t(12, 9, 5, 0),
            backdated: true,
            duration_ms: 300_000
        }
    );
    // Exactly 1 s per answered question is enough.
    let c = check_timing(timing(t(12, 9, 0, 0), t(12, 9, 0, 10), t(12, 10, 0, 0))).unwrap();
    assert_eq!(c.duration_ms, 10_000);
    // Finished just inside the clock skew in the future: clamped to now.
    let c = check_timing(timing(t(12, 9, 0, 0), t(12, 9, 9, 0), t(12, 9, 5, 0))).unwrap();
    assert_eq!((c.at, c.backdated), (t(12, 9, 5, 0), true));
    // Started a little before the pack was issued (device clock behind): accepted.
    assert!(check_timing(timing(t(10, 7, 56, 0), t(10, 8, 10, 0), t(10, 9, 0, 0))).is_ok());
}

#[test]
fn old_results_are_credited_at_sync_time() {
    // Finished on the 16th, synced on the 23rd + 1 min (> 7 days, < sync_until).
    let now = t(23, 9, 6, 0);
    let c = check_timing(timing(t(16, 9, 0, 0), t(16, 9, 5, 0), now)).unwrap();
    assert_eq!((c.at, c.backdated, c.duration_ms), (now, false, 300_000));
    // Exactly 7 days old: still backdated.
    let c = check_timing(timing(t(16, 9, 0, 0), t(16, 9, 5, 0), t(23, 9, 5, 0))).unwrap();
    assert!(c.backdated);
}

#[test]
fn expired_results_are_rejected() {
    // Synced after sync_until (24th 08:00).
    assert_eq!(
        check_timing(timing(t(12, 9, 0, 0), t(12, 9, 5, 0), t(24, 8, 0, 1))),
        Err(Reject::Expired)
    );
    // Played after the pack expired (17th 08:00).
    assert_eq!(
        check_timing(timing(t(17, 7, 59, 0), t(17, 8, 1, 0), t(17, 9, 0, 0))),
        Err(Reject::Expired)
    );
    // Right at the limits: fine.
    assert!(check_timing(timing(t(17, 7, 50, 0), t(17, 8, 0, 0), t(24, 8, 0, 0))).is_ok());
}

#[test]
fn implausible_timings_are_rejected() {
    let now = t(12, 12, 0, 0);
    for (started, finished, answered) in [
        // Finished before it started.
        (t(12, 9, 5, 0), t(12, 9, 0, 0), 10),
        // Too fast: 10 answers in 9 s.
        (t(12, 9, 0, 0), t(12, 9, 0, 9), 10),
        // Started more than 5 min before the pack was issued.
        (t(10, 7, 54, 0), t(10, 8, 10, 0), 10),
        // Finished in the future (beyond the skew).
        (t(12, 11, 59, 0), t(12, 12, 5, 1), 10),
    ] {
        let mut tm = timing(started, finished, now);
        tm.answered = answered;
        assert_eq!(
            check_timing(tm),
            Err(Reject::ImplausibleTiming),
            "{started} {finished}"
        );
    }
    // No answers: no minimum duration.
    let mut tm = timing(t(12, 9, 0, 0), t(12, 9, 0, 0), now);
    tm.answered = 0;
    assert!(check_timing(tm).is_ok());
}

// ------------------------------------------------------------------ answers

#[test]
fn answer_lists_are_checked() {
    let q = ids();
    let a = |i: usize, v: Value| (q[i].to_string(), v);
    let m = answer_map(&q, &[a(0, json!("85")), a(1, json!(12)), a(2, json!(" "))]).unwrap();
    assert_eq!(m.len(), 2, "an empty answer = not answered");
    assert_eq!(m[&q[0]], "85");
    assert_eq!(m[&q[1]], "12");
    // Upper-case ids are fine.
    let m = answer_map(&q, &[(q[3].to_string().to_uppercase(), json!("1"))]).unwrap();
    assert_eq!(m[&q[3]], "1");
    assert!(answer_map(&q, &[]).unwrap().is_empty());
    let bad: Vec<Vec<(String, Value)>> = vec![
        vec![(Uuid::new_v4().to_string(), json!("1"))],
        vec![("not-a-uuid".into(), json!("1"))],
        vec![a(0, json!("1")), a(0, json!("2"))],
        vec![a(0, json!({"x": 1}))],
        vec![a(0, json!(null))],
        vec![a(0, json!("9".repeat(65)))],
        (0..11).map(|i| a(i % 10, json!("1"))).collect(),
    ];
    for b in bad {
        assert_eq!(answer_map(&q, &b), Err(Reject::InvalidAnswers), "{b:?}");
    }
}

#[test]
fn reject_codes() {
    let codes: Vec<&str> = [
        Reject::UnknownSession,
        Reject::BadSignature,
        Reject::AlreadySynced,
        Reject::Expired,
        Reject::ImplausibleTiming,
        Reject::InvalidAnswers,
    ]
    .iter()
    .map(|r| r.code())
    .collect();
    assert_eq!(
        codes,
        [
            "unknown_session",
            "bad_signature",
            "already_synced",
            "expired",
            "implausible_timing",
            "invalid_answers"
        ]
    );
}

// ------------------------------------------------------------------ SQL

#[test]
fn sync_statements_are_owner_bound_and_once_only() {
    let f = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        f(LOCK_SESSION_SQL).ends_with("WHERE id = $1 AND pack_id = $2 AND user_id = $3 FOR UPDATE")
    );
    assert!(f(PACK_SQL).ends_with("WHERE id = $1 AND user_id = $2"));
    assert!(f(MARK_SYNCED_SQL).ends_with("WHERE id = $1 AND synced_at IS NULL"));
    // The credited session is an offline practice session; questions keep their pack ids.
    assert!(INSERT_PRACTICE_SQL.contains("'practice', TRUE"));
    assert!(f(INSERT_ANSWERED_SQL).contains("SELECT q.id, $2, q.idx"));
    assert!(f(INSERT_ANSWERED_SQL).ends_with("FROM offline_questions q WHERE q.id = $1"));
    assert!(f(TRIM_PACKS_SQL).contains("LIMIT $2"));
    assert!(PURGE_SQL.contains("expires_at < now()"));
    // The constants of the contract.
    assert_eq!(
        (
            PACK_VALID_DAYS,
            SYNC_GRACE_DAYS,
            BACKDATE_DAYS,
            MIN_MS_PER_ANSWER
        ),
        (7, 7, 7, 1000)
    );
    assert_eq!((MAX_RESULTS, PACK_MAX_BYTES, PACKS_KEPT), (9, 200_000, 5));
    assert_eq!((PACKS_PER_WINDOW, PACKS_WINDOW_SECS), (30, 3600));
}
