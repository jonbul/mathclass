//! Daily challenge (cycle 14): pure rules (Madrid day, question mix, time limit, XP, daily
//! streak, status) and every SQL statement it runs. See "Daily challenge" in docs/API.md.
//!
//! A daily challenge gives XP (added to `users.xp` and recorded in `xp_events`, so it counts in
//! the leaderboards) but never touches stars, best scores, best times, the practice streak or
//! practice sessions: a unit test checks that no statement here mentions those tables/columns.

use crate::{
    badges::longest_run,
    generators::{self, Question, QUESTIONS_PER_SESSION},
    leaderboard::{madrid_day, madrid_midnight, madrid_rfc3339},
    session_rules::SessionRules,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::Serialize;
use std::collections::HashSet;
use std::ops::RangeInclusive;
use uuid::Uuid;

/// Questions per challenge.
pub const DAILY_QUESTIONS: usize = 8;
/// Learning (< 3 stars) questions when the player also has review (3-star) skills.
pub const LEARNING_QUESTIONS: usize = 6;
/// Time limit once started.
pub const DAILY_MINUTES: i64 = 15;
/// XP for completing the challenge (≥ 1 answer).
pub const XP_COMPLETE: i64 = 30;
/// Extra XP for a good score.
pub const XP_BONUS: i64 = 20;
/// Correct answers (out of 8) needed for the bonus.
pub const BONUS_THRESHOLD: i64 = 7;
/// A skill practised this recently counts as "recent" (more weight).
pub const RECENT_DAYS: i64 = 7;

pub fn time_limit() -> Duration {
    Duration::minutes(DAILY_MINUTES)
}

pub fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

// ------------------------------------------------------------------ days

/// Today's challenge day (Europe/Madrid calendar day, DST-aware).
pub fn day_of(now: DateTime<Utc>) -> NaiveDate {
    madrid_day(now)
}

/// When the next challenge becomes available: the next Madrid midnight.
pub fn next_challenge_at(now: DateTime<Utc>) -> DateTime<Utc> {
    madrid_midnight(day_of(now) + Duration::days(1))
}

// ------------------------------------------------------------------ reward

/// `(completed, xp)` for a finished challenge: completed = ≥ 1 answer; 30 XP, +20 with ≥ 7
/// right. Not completed → no XP.
pub fn reward(answered: i64, correct: i64) -> (bool, i64) {
    if answered <= 0 {
        return (false, 0);
    }
    let bonus = if correct >= BONUS_THRESHOLD {
        XP_BONUS
    } else {
        0
    };
    (true, XP_COMPLETE + bonus)
}

// ------------------------------------------------------------------ streak

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Streak {
    pub current: i64,
    pub best: i64,
}

/// Daily streak from the days with a completed challenge (`days` ascending, may repeat).
/// `current` counts back from today, or from yesterday while today is not completed yet; a
/// missed day resets it. `best` is the longest run ever.
pub fn streak(days: &[NaiveDate], today: NaiveDate) -> Streak {
    let best = longest_run(days);
    let set: HashSet<NaiveDate> = days.iter().copied().collect();
    let mut d = if set.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut current = 0;
    while set.contains(&d) {
        current += 1;
        d -= Duration::days(1);
    }
    Streak { current, best }
}

// ------------------------------------------------------------------ question mix

/// One skill the player could get questions from.
#[derive(Debug, Clone)]
pub struct SkillInfo {
    pub id: i32,
    pub key: String,
    /// World position in curriculum order (0 = world 1).
    pub world_index: usize,
    pub stars: i16,
    /// Last finished practice session on this skill.
    pub last_practised: Option<DateTime<Utc>>,
    /// Its world was opened by a passed exam: counts as studied for the daily challenge.
    pub exam_world: bool,
}

/// Skills the challenge may use: unlocked skills the player has already studied (practised at
/// least once, earned stars on, or in a world opened by a passed exam), so a skill that is unlocked but not started yet never comes up
/// (suggestion #10). If nothing has been studied yet, fall back to the unlocked skills (a
/// brand-new player: world 1 only). Keeps the given (curriculum) order.
pub fn pool(skills: &[SkillInfo], unlocked: &HashSet<i32>, new_player: bool) -> Vec<SkillInfo> {
    let available: Vec<&SkillInfo> = skills
        .iter()
        .filter(|s| unlocked.contains(&s.id))
        .filter(|s| !new_player || s.world_index == 0)
        .collect();
    let studied: Vec<SkillInfo> = available
        .iter()
        .filter(|s| s.stars > 0 || s.last_practised.is_some() || s.exam_world)
        .map(|s| (*s).clone())
        .collect();
    if studied.is_empty() {
        available.into_iter().cloned().collect()
    } else {
        studied
    }
}

/// Draw weight of a learning skill: weak and recently practised skills come up most.
pub fn weight(s: &SkillInfo, now: DateTime<Utc>) -> u32 {
    let stars = s.stars.clamp(0, 3) as u32;
    let recent = s
        .last_practised
        .is_some_and(|t| now - t <= Duration::days(RECENT_DAYS));
    1 + 2 * (3 - stars) + if recent { 4 } else { 0 }
}

/// Positions inside a 10-question practice session (difficulty) by stars on the skill.
pub fn positions_for(stars: i16) -> RangeInclusive<usize> {
    match stars {
        i16::MIN..=0 => 0..=3,
        1 => 2..=5,
        2 => 4..=7,
        _ => 6..=QUESTIONS_PER_SESSION - 1,
    }
}

/// `n` picks from `items` (indexes): distinct ones first, drawn by weight without replacement;
/// when there are fewer items than picks they repeat as evenly as possible (in draw order).
fn draw<R: Rng + ?Sized>(weights: &[u32], n: usize, rng: &mut R) -> Vec<usize> {
    if weights.is_empty() || n == 0 {
        return Vec::new();
    }
    let mut left: Vec<usize> = (0..weights.len()).collect();
    let mut order = Vec::new();
    while !left.is_empty() && order.len() < n {
        let total: u32 = left.iter().map(|i| weights[*i].max(1)).sum();
        let mut x = rng.gen_range(0..total);
        let mut k = 0;
        for (j, i) in left.iter().enumerate() {
            let w = weights[*i].max(1);
            if x < w {
                k = j;
                break;
            }
            x -= w;
        }
        order.push(left.remove(k));
    }
    (0..n).map(|j| order[j % order.len()]).collect()
}

/// The mix: `(pool index, position)` for each of the 8 questions, shuffled. 6 learning + 2
/// review when the pool has both kinds, otherwise 8 of the kind it has. Empty pool → empty.
pub fn plan<R: Rng + ?Sized>(
    pool: &[SkillInfo],
    now: DateTime<Utc>,
    rng: &mut R,
) -> Vec<(usize, usize)> {
    let learning: Vec<usize> = (0..pool.len()).filter(|i| pool[*i].stars < 3).collect();
    let review: Vec<usize> = (0..pool.len()).filter(|i| pool[*i].stars >= 3).collect();
    let (nl, nr) = match (learning.is_empty(), review.is_empty()) {
        (false, false) => (LEARNING_QUESTIONS, DAILY_QUESTIONS - LEARNING_QUESTIONS),
        (false, true) => (DAILY_QUESTIONS, 0),
        (true, false) => (0, DAILY_QUESTIONS),
        (true, true) => return Vec::new(),
    };
    let lw: Vec<u32> = learning.iter().map(|i| weight(&pool[*i], now)).collect();
    let rw = vec![1; review.len()];
    let mut out: Vec<(usize, usize)> = draw(&lw, nl, rng)
        .into_iter()
        .map(|j| learning[j])
        .chain(draw(&rw, nr, rng).into_iter().map(|j| review[j]))
        .map(|i| (i, rng.gen_range(positions_for(pool[i].stars))))
        .collect();
    out.shuffle(rng);
    out
}

/// Generate today's questions `(skill_id, question)`. `None` when the pool is empty or a skill
/// has no generator.
pub fn generate<R: Rng>(
    pool: &[SkillInfo],
    now: DateTime<Utc>,
    rng: &mut R,
) -> Option<Vec<(i32, Question)>> {
    let plan = plan(pool, now, rng);
    if plan.is_empty() {
        return None;
    }
    let mut rules = SessionRules::new();
    plan.into_iter()
        .map(|(i, pos)| {
            rules
                .next_at(pos, QUESTIONS_PER_SESSION, |p| {
                    generators::generate_at(&pool[i].key, rng, p, QUESTIONS_PER_SESSION)
                })
                .map(|q| (pool[i].id, q))
        })
        .collect()
}

// ------------------------------------------------------------------ status

/// A stored challenge (as loaded).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ChallengeRow {
    pub id: Uuid,
    pub day: NaiveDate,
    pub total: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    /// Final score (set when finished; the API reads the live counts from the questions).
    #[allow(dead_code)]
    pub correct_count: Option<i32>,
    pub completed: bool,
    pub expired: bool,
    pub xp_gained: Option<i32>,
}

impl ChallengeRow {
    /// Finished, or past its time limit (then it is done even before it is closed).
    pub fn is_done(&self, now: DateTime<Utc>) -> bool {
        self.finished_at.is_some() || now >= self.expires_at
    }
}

/// What `start` does with today's challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartAction {
    /// No challenge today yet: generate and store one.
    Create,
    /// Today's challenge is running: return the stored one unchanged (same questions).
    Resume,
    /// Today's challenge is finished or expired: 409 `daily_done`.
    Done,
}

pub fn start_action(today: Option<&ChallengeRow>, now: DateTime<Utc>) -> StartAction {
    match today {
        None => StartAction::Create,
        Some(c) if c.is_done(now) => StartAction::Done,
        Some(_) => StartAction::Resume,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    New,
    InProgress,
    Done,
}

/// `DailyStatus` in docs/API.md.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DailyStatus {
    pub day: String,
    pub state: State,
    pub challenge_id: Option<Uuid>,
    pub total: usize,
    pub time_limit_minutes: i64,
    pub started_at: Option<String>,
    pub expires_at: Option<String>,
    pub answered: i64,
    pub correct_count: i64,
    pub completed: bool,
    pub expired: bool,
    pub xp_gained: Option<i64>,
    pub next_challenge_at: String,
    pub streak: Streak,
    pub xp_complete: i64,
    pub xp_bonus: i64,
    pub bonus_threshold: i64,
}

/// Today's status. `today` = today's challenge (if any) with its `(answered, correct)` counts.
pub fn status(
    now: DateTime<Utc>,
    today: Option<(&ChallengeRow, i64, i64)>,
    streak: Streak,
) -> DailyStatus {
    let state = match today {
        None => State::New,
        Some((c, _, _)) if c.is_done(now) => State::Done,
        Some(_) => State::InProgress,
    };
    let done = state == State::Done;
    DailyStatus {
        day: day_of(now).to_string(),
        state,
        challenge_id: today.map(|t| t.0.id),
        total: today.map_or(DAILY_QUESTIONS, |t| t.0.total as usize),
        time_limit_minutes: DAILY_MINUTES,
        started_at: today.map(|t| rfc3339(t.0.created_at)),
        expires_at: today.map(|t| rfc3339(t.0.expires_at)),
        answered: today.map_or(0, |t| t.1),
        correct_count: today.map_or(0, |t| t.2),
        completed: done && today.is_some_and(|t| t.0.completed),
        expired: done && today.is_some_and(|t| t.0.expired || t.0.finished_at.is_none()),
        xp_gained: if done {
            today.map(|t| t.0.xp_gained.unwrap_or(0) as i64)
        } else {
            None
        },
        next_challenge_at: madrid_rfc3339(next_challenge_at(now)),
        streak,
        xp_complete: XP_COMPLETE,
        xp_bonus: XP_BONUS,
        bonus_threshold: BONUS_THRESHOLD,
    }
}

// ------------------------------------------------------------------ SQL

/// Serializes start / finish / closing per user (and the XP update).
#[cfg(test)]
pub const LOCK_USER_SQL: &str = crate::auth::LOCK_CALLER_SQL;

pub const TODAY_SQL: &str = "SELECT id, day, total, created_at, expires_at, finished_at,
            correct_count, completed, expired, xp_gained
     FROM daily_challenges WHERE user_id = $1 AND day = $2";

/// Owner check in the query: someone else's challenge is "not found".
pub const CHALLENGE_SQL: &str = "SELECT id, day, total, created_at, expires_at, finished_at,
            correct_count, completed, expired, xp_gained
     FROM daily_challenges WHERE id = $1 AND user_id = $2";

/// Challenges to close because they expired unfinished.
pub const EXPIRED_SQL: &str = "SELECT id FROM daily_challenges
     WHERE user_id = $1 AND finished_at IS NULL AND expires_at <= $2";

/// One challenge per user and day: a second insert for the same day does nothing.
pub const INSERT_CHALLENGE_SQL: &str =
    "INSERT INTO daily_challenges (id, user_id, day, total, created_at, expires_at)
     VALUES ($1, $2, $3, $4, $5, $6)
     ON CONFLICT (user_id, day) DO NOTHING";

pub const INSERT_QUESTION_SQL: &str = "INSERT INTO daily_questions
       (id, challenge_id, idx, skill_id, kind, input, lowest_terms, prompt, expression, choices,
        answer, explanation, figure, tolerance)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)";

/// The stored questions, for resuming (same set, same order).
pub const START_QUESTIONS_SQL: &str =
    "SELECT id, idx, skill_id, kind, input, prompt, expression, choices, figure
     FROM daily_questions WHERE challenge_id = $1 ORDER BY idx";

pub const QUESTION_SQL: &str =
    "SELECT sk.key AS skill_key, q.prompt, q.expression, q.kind, q.choices,
            q.answer, q.explanation, q.user_answer, q.input, q.lowest_terms, q.figure, q.tolerance
     FROM daily_questions q JOIN skills sk ON sk.id = q.skill_id
     WHERE q.id = $1 AND q.challenge_id = $2";

/// Records an answer only while the challenge is running and not expired (`$5` = now).
pub const ANSWER_SQL: &str =
    "UPDATE daily_questions SET user_answer = $1, correct = $2, answered_at = $5
     WHERE id = $3 AND challenge_id = $4 AND user_answer IS NULL
       AND EXISTS (SELECT 1 FROM daily_challenges c
                   WHERE c.id = $4 AND c.finished_at IS NULL AND c.expires_at > $5)";

pub const COUNTS_SQL: &str = "SELECT COUNT(*) FILTER (WHERE user_answer IS NOT NULL),
            COUNT(*) FILTER (WHERE correct)
     FROM daily_questions WHERE challenge_id = $1";

pub const REVIEW_SQL: &str =
    "SELECT q.id, q.idx, q.kind, q.input, q.prompt, q.expression, q.choices,
            q.answer, q.explanation, q.user_answer, q.correct, q.lowest_terms, q.figure,
            q.tolerance, q.skill_id, sk.key AS skill_key
     FROM daily_questions q JOIN skills sk ON sk.id = q.skill_id
     WHERE q.challenge_id = $1 ORDER BY q.idx";

/// Closes a challenge once (`$5` = now; finish time capped at the expiry). Returns nothing when
/// it was already finished, so a second finish can never give XP again.
pub const FINISH_SQL: &str = "UPDATE daily_challenges
     SET finished_at = LEAST($5::TIMESTAMPTZ, expires_at), correct_count = $1, completed = $2,
         xp_gained = $3, expired = ($5::TIMESTAMPTZ > expires_at)
     WHERE id = $4 AND finished_at IS NULL
     RETURNING finished_at, expired,
               GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)";

/// Adds the XP to the user's total (only the `xp` column) and returns the new total.
pub const ADD_XP_SQL: &str = "UPDATE users SET xp = xp + $1 WHERE id = $2 RETURNING xp";

/// XP history (leaderboards): one event per challenge, never twice.
pub const XP_EVENT_SQL: &str =
    "INSERT INTO xp_events (user_id, amount, created_at, daily_challenge_id)
     VALUES ($1, $2, $3, $4)
     ON CONFLICT (daily_challenge_id) DO NOTHING";

/// Days with a completed challenge (daily streak, badges).
pub const STREAK_DAYS_SQL: &str = "SELECT day FROM daily_challenges
     WHERE user_id = $1 AND completed ORDER BY day";

/// Last finished practice session per skill (read only: "recently practised").
pub const LAST_PRACTISED_SQL: &str = "SELECT skill_id, MAX(finished_at) FROM practice_sessions
     WHERE user_id = $1 AND finished_at IS NOT NULL AND kind = 'practice' GROUP BY skill_id";

/// `User.daily_challenge_pending`: today's challenge not finished and not expired (`$2` = today,
/// `$3` = now).
pub const PENDING_SQL: &str = "SELECT NOT EXISTS (SELECT 1 FROM daily_challenges
     WHERE user_id = $1 AND day = $2 AND (finished_at IS NOT NULL OR expires_at <= $3))";

/// Statements that write (for the "no stars / streak / sessions" test).
#[cfg(test)]
pub const WRITE_SQL: &[&str] = &[
    INSERT_CHALLENGE_SQL,
    INSERT_QUESTION_SQL,
    ANSWER_SQL,
    FINISH_SQL,
    ADD_XP_SQL,
    XP_EVENT_SQL,
];

#[cfg(test)]
pub const ALL_SQL: &[&str] = &[
    LOCK_USER_SQL,
    TODAY_SQL,
    CHALLENGE_SQL,
    EXPIRED_SQL,
    INSERT_CHALLENGE_SQL,
    INSERT_QUESTION_SQL,
    START_QUESTIONS_SQL,
    QUESTION_SQL,
    ANSWER_SQL,
    COUNTS_SQL,
    REVIEW_SQL,
    FINISH_SQL,
    ADD_XP_SQL,
    XP_EVENT_SQL,
    STREAK_DAYS_SQL,
    LAST_PRACTISED_SQL,
    PENDING_SQL,
];

#[cfg(test)]
mod tests;
