//! World skip exams: pure rules (question mix, availability, cooldown, expiry, pass) and the
//! SQL they use. See "World exams" in docs/API.md. Exams never touch stars, XP, best times,
//! streaks or leaderboards: nothing here writes `users`, `skill_progress`, `practice_sessions` or
//! `xp_events` (a unit test checks the SQL).

use crate::generators::{self, Question, QUESTIONS_PER_SESSION};
use crate::session_rules::SessionRules;
use chrono::{DateTime, Duration, Utc};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Questions per exam.
pub const EXAM_QUESTIONS: usize = 12;
/// An exam expires this long after it starts.
pub const EXAM_MINUTES: i64 = 30;
/// Waiting time after a failed (or expired) attempt, per world.
pub const COOLDOWN_HOURS: i64 = 24;

pub fn time_limit() -> Duration {
    Duration::minutes(EXAM_MINUTES)
}

pub fn cooldown() -> Duration {
    Duration::hours(COOLDOWN_HOURS)
}

/// Only a perfect score passes.
pub fn is_pass(correct: i64, total: i64) -> bool {
    total > 0 && correct == total
}

// ------------------------------------------------------------------ question mix

/// How many questions each of `skills` skills gets: every skill at least once, `total` in all
/// (or one each when there are more skills than questions), as even as possible; the extra ones
/// go to randomly chosen skills.
pub fn question_counts<R: Rng + ?Sized>(skills: usize, total: usize, rng: &mut R) -> Vec<usize> {
    if skills == 0 {
        return Vec::new();
    }
    let total = total.max(skills);
    let mut counts = vec![total / skills; skills];
    let mut idx: Vec<usize> = (0..skills).collect();
    idx.shuffle(rng);
    for i in idx.into_iter().take(total % skills) {
        counts[i] += 1;
    }
    counts
}

/// Positions inside a practice session (0..10, difficulty rises with the position) used for a
/// skill that gets `count` exam questions: from the middle of a session up to the hardest
/// question (`count == 1` → a harder-than-average one).
pub fn positions(count: usize) -> Vec<usize> {
    let last = QUESTIONS_PER_SESSION - 1;
    let first = QUESTIONS_PER_SESSION / 2 - 1;
    match count {
        0 => Vec::new(),
        1 => vec![QUESTIONS_PER_SESSION * 7 / 10],
        c => (0..c)
            .map(|j| first + j * (last - first) / (c - 1))
            .collect(),
    }
}

/// Generate an exam for a world's skills `(skill_id, key)`: every skill at least once,
/// `EXAM_QUESTIONS` in all, shuffled. `None` when a skill has no generator.
pub fn generate_exam<R: Rng>(
    skills: &[(i32, String)],
    rng: &mut R,
) -> Option<Vec<(i32, Question)>> {
    let counts = question_counts(skills.len(), EXAM_QUESTIONS, rng);
    // Shuffle the plan first, then generate in the final order so the session rules (no
    // repeat, no two consecutive equal answers) see the real sequence.
    let mut plan: Vec<(i32, &str, usize)> = skills
        .iter()
        .zip(counts)
        .flat_map(|((id, key), count)| {
            positions(count)
                .into_iter()
                .map(move |pos| (*id, key.as_str(), pos))
        })
        .collect();
    plan.shuffle(rng);
    let mut rules = SessionRules::new();
    plan.into_iter()
        .map(|(id, key, pos)| {
            rules
                .next_at(pos, QUESTIONS_PER_SESSION, |p| {
                    generators::generate_at(key, rng, p, QUESTIONS_PER_SESSION)
                })
                .map(|q| (id, q))
        })
        .collect()
}

// ------------------------------------------------------------------ availability

/// One exam attempt of the user (any world).
#[derive(Debug, Clone)]
pub struct Attempt {
    pub id: Uuid,
    pub world_id: i32,
    pub world_key: String,
    pub expires_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub passed: Option<bool>,
}

impl Attempt {
    /// Still running (not finished, not expired) at `now`.
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.finished_at.is_none() && now < self.expires_at
    }

    /// End of a failed attempt (finish time, or expiry for one never finished); `None` while
    /// running or when passed.
    pub fn failed_end(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        match (self.finished_at, self.passed) {
            (Some(_), Some(true)) => None,
            (Some(t), _) => Some(t),
            (None, _) if now >= self.expires_at => Some(self.expires_at),
            (None, _) => None,
        }
    }
}

/// End of the running cooldown for `world_id`, if any.
pub fn retry_at(attempts: &[Attempt], world_id: i32, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    attempts
        .iter()
        .filter(|a| a.world_id == world_id)
        .filter_map(|a| a.failed_end(now))
        .map(|end| end + cooldown())
        .filter(|t| *t > now)
        .max()
}

/// The user's running exam (any world).
pub fn active(attempts: &[Attempt], now: DateTime<Utc>) -> Option<&Attempt> {
    attempts.iter().find(|a| a.is_active(now))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Passed,
    AlreadyUnlocked,
    PreviousWorldLocked,
    InProgress,
    OtherExamInProgress,
    Cooldown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActiveExam {
    pub exam_id: Uuid,
    pub world_key: String,
    pub expires_at: String,
}

/// Repeating the exam of a finished world to review it (cycle 58).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Review {
    Available,
    InProgress,
    OtherExamInProgress,
}

/// `ExamStatus` in docs/API.md.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExamStatus {
    pub world_id: i32,
    pub world_key: String,
    pub has_exam: bool,
    pub available: bool,
    pub reason: Option<Reason>,
    pub passed: bool,
    pub passed_at: Option<String>,
    pub retry_at: Option<String>,
    pub active_exam: Option<ActiveExam>,
    pub total: usize,
    pub time_limit_minutes: i64,
    pub cooldown_hours: i64,
    /// Only for finished worlds (`reason` passed / already_unlocked), else null.
    pub review: Option<Review>,
}

pub fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// What the availability rule looks at for one world.
pub struct WorldCtx<'a> {
    pub world_id: i32,
    pub world_key: &'a str,
    pub skill_ids: &'a [i32],
    /// Every non-extra skill has >= 2 stars: nothing left to skip.
    pub completed: bool,
}

/// Exam status of one world for a user.
pub fn status(
    w: &WorldCtx,
    unlocked: &HashSet<i32>,
    passed: &HashMap<i32, DateTime<Utc>>,
    attempts: &[Attempt],
    now: DateTime<Utc>,
) -> ExamStatus {
    // Cycle 31: every world has an exam, it skips the world itself.
    let has_exam = true;
    let passed_at = passed.get(&w.world_id).copied();
    let act = active(attempts, now);
    let retry = retry_at(attempts, w.world_id, now);
    let reason = if passed_at.is_some() {
        Some(Reason::Passed)
    } else if w.completed {
        Some(Reason::AlreadyUnlocked)
    } else if !w.skill_ids.iter().any(|id| unlocked.contains(id)) {
        // The world is not reached yet (name kept for compatibility).
        Some(Reason::PreviousWorldLocked)
    } else if let Some(a) = act {
        Some(if a.world_id == w.world_id {
            Reason::InProgress
        } else {
            Reason::OtherExamInProgress
        })
    } else if retry.is_some() {
        Some(Reason::Cooldown)
    } else {
        None
    };
    // A finished world's exam can be repeated at any time, whatever failed before.
    let review = (passed_at.is_some() || w.completed).then_some(match act {
        None => Review::Available,
        Some(a) if a.world_id == w.world_id => Review::InProgress,
        Some(_) => Review::OtherExamInProgress,
    });
    ExamStatus {
        world_id: w.world_id,
        world_key: w.world_key.to_string(),
        has_exam,
        available: reason.is_none(),
        reason,
        passed: passed_at.is_some(),
        passed_at: passed_at.map(rfc3339),
        retry_at: retry.map(rfc3339),
        active_exam: act.map(|a| ActiveExam {
            exam_id: a.id,
            world_key: a.world_key.clone(),
            expires_at: rfc3339(a.expires_at),
        }),
        total: EXAM_QUESTIONS,
        time_limit_minutes: EXAM_MINUTES,
        cooldown_hours: COOLDOWN_HOURS,
        review,
    }
}

// ------------------------------------------------------------------ SQL

/// Attempts that can still matter: running/unclosed ones and failures of the last cooldown.
pub const ATTEMPTS_SQL: &str =
    "SELECT e.id, e.world_id, w.key, e.expires_at, e.finished_at, e.passed
     FROM world_exams e JOIN worlds w ON w.id = e.world_id
     WHERE e.user_id = $1
       AND (e.finished_at IS NULL
            OR (e.passed = FALSE AND NOT e.review AND e.finished_at > $2::TIMESTAMPTZ - INTERVAL '24 hours'))
     ORDER BY e.created_at";

/// Worlds passed by exam, with the date.
pub const PASSED_SQL: &str = "SELECT world_id, unlocked_at FROM world_unlocks WHERE user_id = $1";

/// Exams to close because they expired unfinished.
pub const EXPIRED_SQL: &str = "SELECT id FROM world_exams
     WHERE user_id = $1 AND finished_at IS NULL AND expires_at <= $2";

pub const INSERT_EXAM_SQL: &str =
    "INSERT INTO world_exams (id, user_id, world_id, total, created_at, expires_at, review)
     VALUES ($1, $2, $3, $4, $5, $6, $7)";

pub const INSERT_QUESTION_SQL: &str = "INSERT INTO exam_questions
       (id, exam_id, idx, skill_id, kind, input, lowest_terms, prompt, expression, choices,
        answer, explanation, figure, tolerance)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)";

/// Owner check in the query: someone else's exam is "not found".
pub const EXAM_SQL: &str = "SELECT e.world_id, w.key, e.total, e.created_at, e.expires_at,
            e.finished_at, e.passed, e.expired, e.review
     FROM world_exams e JOIN worlds w ON w.id = e.world_id
     WHERE e.id = $1 AND e.user_id = $2";

pub const QUESTION_SQL: &str =
    "SELECT sk.key AS skill_key, q.prompt, q.expression, q.kind, q.choices,
            q.answer, q.explanation, q.user_answer, q.input, q.lowest_terms, q.figure, q.tolerance
     FROM exam_questions q JOIN skills sk ON sk.id = q.skill_id
     WHERE q.id = $1 AND q.exam_id = $2";

/// Records an answer only while the exam is running and not expired (`$5` = now).
pub const ANSWER_SQL: &str =
    "UPDATE exam_questions SET user_answer = $1, correct = $2, answered_at = $5
     WHERE id = $3 AND exam_id = $4 AND user_answer IS NULL
       AND EXISTS (SELECT 1 FROM world_exams e
                   WHERE e.id = $4 AND e.finished_at IS NULL AND e.expires_at > $5)";

pub const COUNTS_SQL: &str = "SELECT COUNT(*) FILTER (WHERE user_answer IS NOT NULL),
            COUNT(*) FILTER (WHERE correct)
     FROM exam_questions WHERE exam_id = $1";

pub const REVIEW_SQL: &str =
    "SELECT q.id, q.idx, q.kind, q.input, q.prompt, q.expression, q.choices,
            q.answer, q.explanation, q.user_answer, q.correct, q.lowest_terms, q.figure,
            q.tolerance, q.skill_id, sk.key AS skill_key
     FROM exam_questions q JOIN skills sk ON sk.id = q.skill_id
     WHERE q.exam_id = $1 ORDER BY q.idx";

/// Closes an exam (`$4` = now): finish time capped at the expiry; returns (expired, duration ms).
pub const FINISH_SQL: &str = "UPDATE world_exams
     SET finished_at = LEAST($4::TIMESTAMPTZ, expires_at), correct_count = $1, passed = $2,
         expired = ($4::TIMESTAMPTZ > expires_at)
     WHERE id = $3 AND finished_at IS NULL
     RETURNING finished_at, expired,
               GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)";

/// A passed exam unlocks its world for good (idempotent).
pub const UNLOCK_SQL: &str = "INSERT INTO world_unlocks (user_id, world_id, exam_id, unlocked_at)
     VALUES ($1, $2, $3, $4)
     ON CONFLICT (user_id, world_id) DO NOTHING";

/// Every statement an exam runs (for the "no XP / stars / streak" test).
#[cfg(test)]
pub const ALL_SQL: &[&str] = &[
    ATTEMPTS_SQL,
    PASSED_SQL,
    EXPIRED_SQL,
    INSERT_EXAM_SQL,
    INSERT_QUESTION_SQL,
    EXAM_SQL,
    QUESTION_SQL,
    ANSWER_SQL,
    COUNTS_SQL,
    REVIEW_SQL,
    FINISH_SQL,
    UNLOCK_SQL,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curriculum::WORLDS;
    use rand::{rngs::StdRng, SeedableRng};

    fn t0() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-06T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn attempt(world_id: i32, started_min: i64) -> Attempt {
        Attempt {
            id: Uuid::new_v4(),
            world_id,
            world_key: format!("w{world_id}"),
            expires_at: t0() + Duration::minutes(started_min + EXAM_MINUTES),
            finished_at: None,
            passed: None,
        }
    }

    fn norm(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn question_mix_covers_every_skill_with_twelve_questions() {
        for seed in 0..300u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for k in 1..=12usize {
                let c = question_counts(k, EXAM_QUESTIONS, &mut rng);
                assert_eq!(c.len(), k);
                assert_eq!(c.iter().sum::<usize>(), EXAM_QUESTIONS, "{k}: {c:?}");
                assert!(c.iter().all(|n| *n >= 1));
                let (lo, hi) = (c.iter().min().unwrap(), c.iter().max().unwrap());
                assert!(hi - lo <= 1, "{c:?}");
            }
        }
        // More skills than questions: one each.
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(question_counts(14, 12, &mut rng), vec![1; 14]);
        assert!(question_counts(0, 12, &mut rng).is_empty());
    }

    #[test]
    fn positions_include_the_hardest_levels() {
        assert_eq!(positions(1), vec![7]);
        assert_eq!(positions(2), vec![4, 9]);
        assert_eq!(positions(3), vec![4, 6, 9]);
        for c in 1..=12 {
            let p = positions(c);
            assert_eq!(p.len(), c);
            assert!(
                p.iter().all(|i| (4..QUESTIONS_PER_SESSION).contains(i)),
                "{p:?}"
            );
            if c > 1 {
                assert_eq!(*p.last().unwrap(), QUESTIONS_PER_SESSION - 1);
            }
        }
    }

    #[test]
    fn every_world_exam_mixes_all_its_skills() {
        for (wi, w) in WORLDS.iter().enumerate() {
            let skills: Vec<(i32, String)> = w
                .skills
                .iter()
                .enumerate()
                .map(|(i, s)| (100 * wi as i32 + i as i32, s.key.to_string()))
                .collect();
            for seed in 0..40u64 {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = generate_exam(&skills, &mut rng).expect(w.key);
                assert_eq!(qs.len(), EXAM_QUESTIONS, "{}", w.key);
                for (id, _) in &skills {
                    assert!(qs.iter().any(|(s, _)| s == id), "{}: skill {id}", w.key);
                }
                for (_, q) in &qs {
                    // Match/order questions (cycle 21) may have no expression.
                    assert!(
                        !q.expression.is_empty()
                            || q.input.is_interactive()
                            || crate::word_problems::situation_id(&q.prompt.en).is_some()
                    );
                    assert!(!q.answer.is_empty());
                }
            }
        }
        // Questions come shuffled (not grouped by skill every time).
        let skills: Vec<(i32, String)> = WORLDS[7]
            .skills
            .iter()
            .enumerate()
            .map(|(i, s)| (i as i32, s.key.to_string()))
            .collect();
        let grouped = (0..20u64)
            .filter(|seed| {
                let qs = generate_exam(&skills, &mut StdRng::seed_from_u64(*seed)).unwrap();
                qs.windows(2).all(|p| p[0].0 <= p[1].0)
            })
            .count();
        assert!(grouped < 20);
        // Unknown skill → None.
        assert!(generate_exam(&[(1, "nope".into())], &mut StdRng::seed_from_u64(0)).is_none());
    }

    #[test]
    fn only_a_perfect_score_passes() {
        assert!(is_pass(12, 12));
        assert!(!is_pass(11, 12));
        assert!(!is_pass(0, 12));
        assert!(!is_pass(0, 0));
    }

    #[test]
    fn expiry_after_thirty_minutes() {
        let a = attempt(2, 0);
        assert!(a.is_active(t0()));
        assert!(a.is_active(t0() + Duration::minutes(29)));
        assert!(!a.is_active(t0() + Duration::minutes(30)));
        // An expired unfinished attempt counts as failed at its expiry.
        assert_eq!(a.failed_end(t0() + Duration::minutes(10)), None);
        assert_eq!(
            a.failed_end(t0() + Duration::minutes(45)),
            Some(t0() + Duration::minutes(30))
        );
        assert_eq!(time_limit(), Duration::minutes(30));
    }

    #[test]
    fn cooldown_is_24_hours_per_world_after_a_fail() {
        let mut a = attempt(2, 0);
        let end = t0() + Duration::minutes(5);
        a.finished_at = Some(end);
        a.passed = Some(false);
        let at = |h: i64, m: i64| end + Duration::hours(h) + Duration::minutes(m);
        let at_list = [a.clone()];
        assert_eq!(
            retry_at(&at_list, 2, at(0, 1)),
            Some(end + Duration::hours(24))
        );
        assert_eq!(
            retry_at(&at_list, 2, at(23, 59)),
            Some(end + Duration::hours(24))
        );
        assert_eq!(retry_at(&at_list, 2, at(24, 0)), None);
        // Other worlds are not affected.
        assert_eq!(retry_at(&at_list, 3, at(1, 0)), None);
        // A pass never starts a cooldown.
        let mut p = a.clone();
        p.passed = Some(true);
        assert_eq!(retry_at(&[p], 2, at(1, 0)), None);
        // An expired attempt: cooldown from its expiry.
        let e = attempt(4, 0);
        assert_eq!(
            retry_at(&[e], 4, t0() + Duration::hours(2)),
            Some(t0() + Duration::minutes(30) + Duration::hours(24))
        );
        assert_eq!(cooldown(), Duration::hours(24));
    }

    struct W {
        skills: Vec<i32>,
        completed: bool,
    }

    fn ctx(w: &W) -> WorldCtx<'_> {
        WorldCtx {
            world_id: 2,
            world_key: "addition_subtraction",
            skill_ids: &w.skills,
            completed: w.completed,
        }
    }

    fn open(skills: Vec<i32>) -> W {
        W {
            skills,
            completed: false,
        }
    }

    #[test]
    fn availability_per_world() {
        let w = open(vec![6, 7, 8]);
        let none = HashMap::new();
        let now = t0();
        // Reached (first skill unlocked) and not completed → available, world 1 included.
        let s = status(&ctx(&w), &HashSet::from([6]), &none, &[], now);
        assert!(s.has_exam && s.available && s.reason.is_none() && s.review.is_none());
        assert_eq!(
            (s.total, s.time_limit_minutes, s.cooldown_hours),
            (12, 30, 24)
        );
        // Partly or fully unlocked by chain/grandfathering but not completed: still skippable.
        let s = status(&ctx(&w), &HashSet::from([6, 7, 8]), &none, &[], now);
        assert!(s.available);
        // Not reached: no skill of the world unlocked.
        let s = status(&ctx(&w), &HashSet::from([1, 2]), &none, &[], now);
        assert_eq!(s.reason, Some(Reason::PreviousWorldLocked));
        assert!(s.has_exam && !s.available);
        // Completed by stars: nothing to skip.
        let done = W {
            skills: vec![6, 7, 8],
            completed: true,
        };
        let s = status(&ctx(&done), &HashSet::from([6, 7, 8]), &none, &[], now);
        assert_eq!(s.reason, Some(Reason::AlreadyUnlocked));
        assert_eq!(s.review, Some(Review::Available));
        // Repeating it (cycle 58): running here or elsewhere; a failed attempt never blocks it.
        let on = HashSet::from([6, 7, 8]);
        let rv = |a: Attempt| status(&ctx(&done), &on, &none, &[a], now).review;
        assert_eq!(rv(attempt(2, 0)), Some(Review::InProgress));
        assert_eq!(rv(attempt(5, 0)), Some(Review::OtherExamInProgress));
        let mut failed = attempt(2, -5);
        failed.finished_at = Some(now);
        failed.passed = Some(false);
        assert_eq!(rv(failed), Some(Review::Available));
        // Passed.
        let passed = HashMap::from([(2, now)]);
        let s = status(&ctx(&w), &HashSet::from([6, 7, 8]), &passed, &[], now);
        assert_eq!(s.reason, Some(Reason::Passed));
        assert!(s.passed);
        assert_eq!(s.review, Some(Review::Available));
        assert_eq!(s.passed_at.as_deref(), Some("2026-12-06T10:00:00Z"));
    }

    #[test]
    fn one_active_exam_and_cooldown_block_availability() {
        let w = open(vec![6, 7]);
        let un = HashSet::from([6]);
        let none = HashMap::new();
        let now = t0() + Duration::minutes(5);
        // Running exam for this world.
        let a = attempt(2, 0);
        let s = status(&ctx(&w), &un, &none, std::slice::from_ref(&a), now);
        assert_eq!(s.reason, Some(Reason::InProgress));
        assert_eq!(s.active_exam.as_ref().unwrap().exam_id, a.id);
        // Running exam for another world.
        let b = attempt(5, 0);
        let s = status(&ctx(&w), &un, &none, std::slice::from_ref(&b), now);
        assert_eq!(s.reason, Some(Reason::OtherExamInProgress));
        assert_eq!(s.active_exam.unwrap().world_key, "w5");
        // Expired: no longer active, now cooling down.
        let later = t0() + Duration::minutes(31);
        let s = status(&ctx(&w), &un, &none, std::slice::from_ref(&a), later);
        assert_eq!(s.reason, Some(Reason::Cooldown));
        assert!(s.active_exam.is_none());
        assert_eq!(s.retry_at.as_deref(), Some("2026-12-07T10:30:00Z"));
        // After the cooldown it is available again.
        let s = status(&ctx(&w), &un, &none, &[a], t0() + Duration::hours(25));
        assert!(s.available);
        assert!(s.retry_at.is_none());
    }

    #[test]
    fn status_serializes_as_documented() {
        let w = open(vec![6]);
        let v = serde_json::to_value(status(
            &ctx(&w),
            &HashSet::from([6]),
            &HashMap::new(),
            &[],
            t0(),
        ))
        .unwrap();
        for k in [
            "world_id",
            "world_key",
            "has_exam",
            "available",
            "reason",
            "passed",
            "passed_at",
            "retry_at",
            "active_exam",
            "total",
            "time_limit_minutes",
            "cooldown_hours",
            "review",
        ] {
            assert!(v.get(k).is_some(), "{k}");
        }
        assert_eq!(v.as_object().unwrap().len(), 13);
        assert!(v["reason"].is_null());
        let r = serde_json::to_value(Reason::OtherExamInProgress).unwrap();
        assert_eq!(r, "other_exam_in_progress");
        assert_eq!(
            serde_json::to_value(Reason::PreviousWorldLocked).unwrap(),
            "previous_world_locked"
        );
    }

    /// Exams never give stars, XP or best times and never touch streaks or leaderboards: no
    /// exam statement reads or writes those tables/columns.
    #[test]
    fn exam_sql_never_touches_xp_stars_streak_or_sessions() {
        for sql in ALL_SQL {
            let s = sql.to_lowercase();
            let tokens: Vec<&str> = s
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .collect();
            for bad in [
                "xp",
                "xp_events",
                "stars",
                "best_score",
                "best_time_ms",
                "streak_days",
                "last_active_date",
                "skill_progress",
                "practice_sessions",
                "session_questions",
                "users",
            ] {
                assert!(!tokens.contains(&bad), "{bad} in {s}");
            }
        }
    }

    #[test]
    fn exam_sql_shapes() {
        let a = norm(ANSWER_SQL);
        assert!(a.contains("user_answer IS NULL"), "{a}");
        assert!(
            a.contains("e.finished_at IS NULL AND e.expires_at > $5"),
            "{a}"
        );
        let f = norm(FINISH_SQL);
        assert!(f.contains("LEAST($4::TIMESTAMPTZ, expires_at)"), "{f}");
        assert!(f.contains("WHERE id = $3 AND finished_at IS NULL"), "{f}");
        assert!(norm(UNLOCK_SQL).contains("ON CONFLICT (user_id, world_id) DO NOTHING"));
        assert!(norm(EXAM_SQL).ends_with("WHERE e.id = $1 AND e.user_id = $2"));
        let at = norm(ATTEMPTS_SQL);
        assert!(
            at.contains("e.finished_at IS NULL OR (e.passed = FALSE AND NOT e.review"),
            "{at}"
        );
        assert!(at.contains("INTERVAL '24 hours'"), "{at}");
        assert!(norm(REVIEW_SQL).ends_with("ORDER BY q.idx"));
    }
}
