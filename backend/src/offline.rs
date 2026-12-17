//! Offline practice (cycle 41): signed packs of server-issued practice sessions **without
//! answers**, graded when their results sync.
//!
//! Pure rules live here (unit-tested): the skills of a pack, the HMAC signature, the timing
//! checks and the backdating rule, the answer list checks, plus every SQL statement.
//! `routes/offline.rs` wires the endpoints; a synced session becomes a normal finished practice
//! session through `routes/sessions.rs::finish_practice` (stars, XP, streak, weekly goal,
//! badges, cosmetics exactly as online).

use crate::routes::sessions::given_answer;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// A pack's sessions must be finished within this many days of issue (`expires_at`).
pub const PACK_VALID_DAYS: i64 = 7;
/// Results are still accepted this many days after `expires_at` (`sync_until`).
pub const SYNC_GRACE_DAYS: i64 = 7;
/// A result is credited at its `finished_at` only when that is at most this many days old.
pub const BACKDATE_DAYS: i64 = 7;
/// A session must last at least this long per answered question.
pub const MIN_MS_PER_ANSWER: i64 = 1000;
/// Allowed difference between the device clock and the server clock.
pub const CLOCK_SKEW_SECS: i64 = 300;
/// Skills per pack (the current one + 2).
pub const PACK_SKILLS: usize = 3;
/// Sessions per skill.
pub const SESSIONS_PER_SKILL: usize = 3;
/// Most JSON bytes of a pack's sessions.
pub const PACK_MAX_BYTES: usize = 200_000;
/// Packs kept per user (a newer pack deletes the oldest).
pub const PACKS_KEPT: i64 = 5;
/// Most results in one sync request (one pack).
pub const MAX_RESULTS: usize = PACK_SKILLS * SESSIONS_PER_SKILL;
/// `POST /api/offline/pack` per user and window (`RATE_LIMIT_OFFLINE_PACK`).
pub const PACKS_PER_WINDOW: usize = 30;
pub const PACKS_WINDOW_SECS: u64 = 3600;

pub fn expires_at(issued_at: DateTime<Utc>) -> DateTime<Utc> {
    issued_at + Duration::days(PACK_VALID_DAYS)
}

pub fn sync_until(expires_at: DateTime<Utc>) -> DateTime<Utc> {
    expires_at + Duration::days(SYNC_GRACE_DAYS)
}

// ------------------------------------------------------------------ skills

/// The skills of a pack: `current` (or the first unlocked skill with < 3 stars, else the last
/// unlocked one), then the next unlocked skills after it, then the unlocked ones just before
/// it (nearest first), at most [`PACK_SKILLS`]. `order` = curriculum order.
pub fn pick_skills(
    order: &[i32],
    unlocked: &HashSet<i32>,
    stars: &HashMap<i32, i16>,
    current: Option<i32>,
) -> Vec<i32> {
    let open: Vec<i32> = order
        .iter()
        .copied()
        .filter(|id| unlocked.contains(id))
        .collect();
    let current = current.filter(|c| open.contains(c)).or_else(|| {
        open.iter()
            .copied()
            .find(|id| stars.get(id).copied().unwrap_or(0) < 3)
            .or_else(|| open.last().copied())
    });
    let Some(current) = current else {
        return Vec::new();
    };
    let at = open.iter().position(|id| *id == current).unwrap_or(0);
    let mut out = vec![current];
    out.extend(open[at + 1..].iter().copied().take(PACK_SKILLS - 1));
    out.extend(open[..at].iter().rev().copied());
    out.truncate(PACK_SKILLS);
    out
}

// ------------------------------------------------------------------ signature

/// What a session's signature covers.
pub struct Signed<'a> {
    pub offline_session_id: Uuid,
    pub pack_id: Uuid,
    pub user_id: i64,
    pub skill_id: i32,
    pub expires_at: DateTime<Utc>,
    /// The session's question ids, in index order.
    pub question_ids: &'a [Uuid],
}

impl Signed<'_> {
    fn message(&self) -> String {
        let ids: Vec<String> = self.question_ids.iter().map(Uuid::to_string).collect();
        format!(
            "mathclass-offline-v1\n{}\n{}\n{}\n{}\n{}\n{}",
            self.offline_session_id,
            self.pack_id,
            self.user_id,
            self.skill_id,
            self.expires_at.timestamp(),
            ids.join(",")
        )
    }

    fn mac(&self, key: &[u8]) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
        mac.update(self.message().as_bytes());
        mac
    }

    /// HMAC-SHA256, lowercase hex (64 characters).
    pub fn sign(&self, key: &[u8]) -> String {
        hex::encode(self.mac(key).finalize().into_bytes())
    }

    /// Constant-time check of a signature sent back by the client.
    pub fn verify(&self, key: &[u8], given: &str) -> bool {
        match hex::decode(given.trim()) {
            Ok(bytes) => self.mac(key).verify_slice(&bytes).is_ok(),
            Err(_) => false,
        }
    }
}

// ------------------------------------------------------------------ sync checks

/// Why a synced result is not credited (`error` of the result).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    UnknownSession,
    BadSignature,
    AlreadySynced,
    Expired,
    ImplausibleTiming,
    InvalidAnswers,
}

impl Reject {
    pub fn code(self) -> &'static str {
        match self {
            Reject::UnknownSession => "unknown_session",
            Reject::BadSignature => "bad_signature",
            Reject::AlreadySynced => "already_synced",
            Reject::Expired => "expired",
            Reject::ImplausibleTiming => "implausible_timing",
            Reject::InvalidAnswers => "invalid_answers",
        }
    }
}

/// The timing of one result, against its pack and the server clock.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub now: DateTime<Utc>,
    pub answered: usize,
}

/// When a valid result is credited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    pub at: DateTime<Utc>,
    /// Credited at its own `finished_at` (else at the sync time).
    pub backdated: bool,
    /// The session's duration (`finished_at − started_at`, ms).
    pub duration_ms: i64,
}

/// Expiry first, then plausibility; a valid result is credited at `finished_at` (clamped to
/// now) when that is at most [`BACKDATE_DAYS`] old, else at `now`.
pub fn check_timing(t: Timing) -> Result<Credit, Reject> {
    let skew = Duration::seconds(CLOCK_SKEW_SECS);
    if t.now > sync_until(t.expires_at) || t.finished_at > t.expires_at {
        return Err(Reject::Expired);
    }
    let duration_ms = (t.finished_at - t.started_at).num_milliseconds();
    if duration_ms < 0
        || t.started_at < t.issued_at - skew
        || t.finished_at > t.now + skew
        || duration_ms < t.answered as i64 * MIN_MS_PER_ANSWER
    {
        return Err(Reject::ImplausibleTiming);
    }
    let finished = t.finished_at.min(t.now);
    Ok(if t.now - finished <= Duration::days(BACKDATE_DAYS) {
        Credit {
            at: finished,
            backdated: true,
            duration_ms,
        }
    } else {
        Credit {
            at: t.now,
            backdated: false,
            duration_ms,
        }
    })
}

/// The answers of one result, checked against the session's question ids: `question id →
/// answer text` (empty answers = not answered, left out). Unknown/malformed ids, duplicates,
/// too many answers or a bad answer value → [`Reject::InvalidAnswers`].
pub fn answer_map(
    question_ids: &[Uuid],
    answers: &[(String, Value)],
) -> Result<HashMap<Uuid, String>, Reject> {
    if answers.len() > question_ids.len() {
        return Err(Reject::InvalidAnswers);
    }
    let known: HashSet<&Uuid> = question_ids.iter().collect();
    let mut seen = HashSet::new();
    let mut out = HashMap::new();
    for (raw_id, v) in answers {
        let id = Uuid::parse_str(raw_id.trim()).map_err(|_| Reject::InvalidAnswers)?;
        if !known.contains(&id) || !seen.insert(id) {
            return Err(Reject::InvalidAnswers);
        }
        let given = given_answer(v).map_err(|_| Reject::InvalidAnswers)?;
        if !given.is_empty() {
            out.insert(id, given);
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------ SQL

pub const INSERT_PACK_SQL: &str =
    "INSERT INTO offline_packs (id, user_id, created_at, expires_at) VALUES ($1, $2, $3, $4)";

pub const INSERT_SESSION_SQL: &str =
    "INSERT INTO offline_sessions (id, pack_id, user_id, skill_id, idx, total)
     VALUES ($1, $2, $3, $4, $5, $6)";

pub const INSERT_QUESTION_SQL: &str = "INSERT INTO offline_questions
       (id, offline_session_id, idx, kind, prompt, expression, choices, answer, explanation,
        input, lowest_terms, figure, tolerance)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)";

/// Keeps only the user's newest [`PACKS_KEPT`] packs (their sessions/questions cascade).
pub const TRIM_PACKS_SQL: &str = "DELETE FROM offline_packs
     WHERE user_id = $1 AND id NOT IN
       (SELECT id FROM offline_packs WHERE user_id = $1
        ORDER BY created_at DESC, id DESC LIMIT $2)";

/// Packs whose results can no longer sync (1 day after `sync_until`).
pub const PURGE_SQL: &str =
    "DELETE FROM offline_packs WHERE expires_at < now() - make_interval(days => $1)";

/// The caller's pack (`$1` pack, `$2` user).
pub const PACK_SQL: &str = "SELECT created_at, expires_at FROM offline_packs
     WHERE id = $1 AND user_id = $2";

/// One session of the caller's pack, locked (`$1` session, `$2` pack, `$3` user).
pub const LOCK_SESSION_SQL: &str = "SELECT skill_id, total, synced_at, practice_session_id
     FROM offline_sessions WHERE id = $1 AND pack_id = $2 AND user_id = $3 FOR UPDATE";

pub const QUESTIONS_SQL: &str = "SELECT q.id, sk.key AS skill_key, q.prompt, q.expression, q.kind,
            q.choices, q.answer, q.explanation, NULL::TEXT AS user_answer, q.input, q.lowest_terms,
            q.figure, q.tolerance
     FROM offline_questions q
     JOIN offline_sessions os ON os.id = q.offline_session_id
     JOIN skills sk ON sk.id = os.skill_id
     WHERE q.offline_session_id = $1 ORDER BY q.idx";

/// The credited practice session (offline, finished later by `finish_practice`).
pub const INSERT_PRACTICE_SQL: &str =
    "INSERT INTO practice_sessions (id, user_id, skill_id, total, kind, offline, created_at)
     VALUES ($1, $2, $3, $4, 'practice', TRUE, $5)";

/// Copies one stored question with the player's answer (same question id as in the pack).
pub const INSERT_ANSWERED_SQL: &str = "INSERT INTO session_questions
       (id, session_id, idx, kind, prompt, expression, choices, answer, explanation, input,
        lowest_terms, figure, tolerance, user_answer, correct, answered_at)
     SELECT q.id, $2, q.idx, q.kind, q.prompt, q.expression, q.choices, q.answer, q.explanation,
            q.input, q.lowest_terms, q.figure, q.tolerance, $3, $4, $5
     FROM offline_questions q WHERE q.id = $1";

/// Marks the session synced — only once (`synced_at IS NULL`).
pub const MARK_SYNCED_SQL: &str = "UPDATE offline_sessions
     SET synced_at = now(), practice_session_id = $2
     WHERE id = $1 AND synced_at IS NULL";

/// Hourly cleanup (cycle 41): packs past `sync_until` + 1 day.
pub async fn purge_expired(pool: &sqlx::PgPool) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query(PURGE_SQL)
        .bind((SYNC_GRACE_DAYS + 1) as i32)
        .execute(pool)
        .await?
        .rows_affected())
}

#[cfg(test)]
pub(crate) mod db_tests;
#[cfg(test)]
mod tests;
