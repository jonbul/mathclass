//! "Fix my mistakes" (cycle 16): topics built from the player's own recent wrong answers, the
//! "fixed" rule, the session mix (fresh questions near the failed difficulty, preferring
//! questions where the topic's mistake is possible), the reward, and every SQL statement.
//!
//! Pure rules live here (unit-tested); `routes/mistakes.rs` loads the rows, diagnoses them
//! with the normal heuristics and wires the endpoints; `routes/sessions.rs` answers and
//! finishes mistakes sessions through the normal session endpoints.

pub mod labels;

use crate::{
    answer::Input,
    daily,
    diagnosis::{self, QuestionView},
    game,
    generators::{self, Kind, Question, QUESTIONS_PER_SESSION},
};
use chrono::{DateTime, Duration, Utc};
use rand::{seq::SliceRandom, Rng};
use std::collections::{HashMap, HashSet};

/// Wrong answers older than this don't make topics.
pub const WINDOW_DAYS: i64 = 30;
/// Topics seen within this many days come first.
pub const RECENT_DAYS: i64 = 7;
/// The mistake topics: the first 8 open ones.
pub const MAX_TOPICS: usize = 8;
/// Questions per mistakes session.
pub const SESSION_QUESTIONS: usize = 10;
/// Correct answers in a row (in mistakes sessions) that fix a topic.
pub const FIX_TARGET: i64 = 2;
/// At most this many recent wrong answers are looked at.
#[cfg_attr(not(test), allow(dead_code))]
pub const MAX_SCANNED: i64 = 500;
/// Tries to get a question that is not a repeat.
pub const FRESH_TRIES: usize = 40;
/// Fresh candidates checked for "the topic's mistake is possible".
pub const CODE_TRIES: usize = 24;
/// Difficulty assumed for a failed world exam question (exams use positions 4–9).
pub const EXAM_POSITION: usize = 6;

pub fn window_start(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::days(WINDOW_DAYS)
}

/// A topic: one skill and one diagnosis code (`None` = the skill's "other mistakes").
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TopicKey {
    pub skill_id: i32,
    pub code: Option<String>,
}

impl TopicKey {
    pub fn new(skill_id: i32, code: Option<&str>) -> Self {
        Self {
            skill_id,
            code: code.map(str::to_string),
        }
    }

    /// Stored form of the code in `mistake_fixes` ('' = none).
    pub fn stored_code(&self) -> &str {
        self.code.as_deref().unwrap_or("")
    }

    pub fn from_stored(skill_id: i32, code: &str) -> Self {
        Self {
            skill_id,
            code: (!code.is_empty()).then(|| code.to_string()),
        }
    }
}

/// One of the player's wrong answers, already diagnosed.
#[derive(Debug, Clone)]
pub struct Mistake {
    pub key: TopicKey,
    pub at: DateTime<Utc>,
    /// Generator position (difficulty 0..9) of the failed question.
    pub position: usize,
    /// Identity of the failed question (to avoid asking it again).
    pub fingerprint: String,
}

/// Where a wrong answer comes from (the `source` column of [`SOURCES_SQL`]).
#[cfg_attr(not(test), allow(dead_code))]
pub const SOURCES: [&str; 5] = ["practice", "mistakes", "exam", "duel", "daily"];

/// Generator position (0 = easiest … 9 = hardest) of a failed question: its index scaled to a
/// 10-question session (practice, duels), the stored position (mistakes sessions), a fixed one
/// for exams, and for daily challenges the middle of the range used for the current stars.
pub fn failed_position(
    source: &str,
    idx: i32,
    total: i32,
    stored: Option<i16>,
    stars: i16,
) -> usize {
    let last = QUESTIONS_PER_SESSION - 1;
    let scaled = || {
        if total <= 0 {
            0
        } else {
            (idx.max(0) as usize * QUESTIONS_PER_SESSION / total as usize).min(last)
        }
    };
    match source {
        "mistakes" => stored.map_or_else(scaled, |p| (p.max(0) as usize).min(last)),
        "exam" => EXAM_POSITION,
        "daily" => {
            let r = daily::positions_for(stars);
            (r.start() + r.end()) / 2
        }
        _ => scaled(),
    }
}

/// Identity of a question: expression, English prompt and figure (world 8 questions share an
/// expression like `A = ?`).
pub fn fingerprint(expression: &str, prompt_en: &str, figure_json: Option<&str>) -> String {
    format!(
        "{expression}\u{1f}{prompt_en}\u{1f}{}",
        figure_json.unwrap_or("")
    )
}

pub fn question_fingerprint(q: &Question) -> String {
    let fig = q
        .figure
        .as_ref()
        .and_then(|f| serde_json::to_value(f).ok())
        .map(|v| v.to_string());
    fingerprint(&q.expression, &q.prompt.en, fig.as_deref())
}

/// A topic with its occurrences in the window.
#[derive(Debug, Clone)]
pub struct Topic {
    pub key: TopicKey,
    pub count: i64,
    pub last_seen: DateTime<Utc>,
    /// Position of the most recent occurrence.
    pub position: usize,
    /// Fingerprints of the failed questions.
    pub seen: Vec<String>,
    /// Curriculum order of the skill (ties).
    pub order: usize,
    pub fixed_progress: i64,
}

/// Groups wrong answers into topics: only answers since `since`, only on skills `allowed`
/// says yes to (unlocked), and only skills with a known curriculum order.
pub fn group(
    mistakes: &[Mistake],
    since: DateTime<Utc>,
    skill_order: &HashMap<i32, usize>,
    allowed: impl Fn(i32) -> bool,
) -> Vec<Topic> {
    let mut by: HashMap<TopicKey, Topic> = HashMap::new();
    for m in mistakes {
        if m.at < since || !allowed(m.key.skill_id) {
            continue;
        }
        let Some(order) = skill_order.get(&m.key.skill_id) else {
            continue;
        };
        let t = by.entry(m.key.clone()).or_insert_with(|| Topic {
            key: m.key.clone(),
            count: 0,
            last_seen: m.at,
            position: m.position,
            seen: Vec::new(),
            order: *order,
            fixed_progress: 0,
        });
        t.count += 1;
        if m.at > t.last_seen {
            t.last_seen = m.at;
            t.position = m.position;
        }
        if !t.seen.contains(&m.fingerprint) {
            t.seen.push(m.fingerprint.clone());
        }
    }
    by.into_values().collect()
}

/// An answer, in a mistakes session, to a question generated for a topic.
#[derive(Debug, Clone)]
pub struct Attempt {
    pub key: TopicKey,
    pub correct: bool,
    pub at: DateTime<Utc>,
}

/// A recorded fix: the topic and its last occurrence when it was fixed.
#[derive(Debug, Clone)]
pub struct Fix {
    pub key: TopicKey,
    pub last_seen: DateTime<Utc>,
}

/// `(correct answers in a row at the end, reached the target at some point)` over the topic's
/// attempts answered after `last_seen` (`attempts` in answer order).
pub fn run_after(attempts: &[Attempt], key: &TopicKey, last_seen: DateTime<Utc>) -> (i64, bool) {
    let (mut run, mut reached) = (0i64, false);
    for a in attempts
        .iter()
        .filter(|a| &a.key == key && a.at > last_seen)
    {
        run = if a.correct { run + 1 } else { 0 };
        reached |= run >= FIX_TARGET;
    }
    (run, reached)
}

/// The topic was fixed after its last occurrence (a new mistake reopens it).
pub fn is_fixed(fixes: &[Fix], key: &TopicKey, last_seen: DateTime<Utc>) -> bool {
    fixes
        .iter()
        .any(|f| &f.key == key && f.last_seen >= last_seen)
}

/// Display order: seen in the last 7 days first, then more occurrences, then more recent, then
/// curriculum order, then code (`None` last).
pub fn sort_topics(topics: &mut [Topic], now: DateTime<Utc>) {
    let recent_from = now - Duration::days(RECENT_DAYS);
    topics.sort_by(|a, b| {
        (b.last_seen >= recent_from)
            .cmp(&(a.last_seen >= recent_from))
            .then(b.count.cmp(&a.count))
            .then(b.last_seen.cmp(&a.last_seen))
            .then(a.order.cmp(&b.order))
            .then_with(|| match (&a.key.code, &b.key.code) {
                (Some(x), Some(y)) => x.cmp(y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
    });
}

/// Open topics (not fixed), with their progress, in display order.
pub fn open_topics(
    topics: Vec<Topic>,
    attempts: &[Attempt],
    fixes: &[Fix],
    now: DateTime<Utc>,
) -> Vec<Topic> {
    let mut open: Vec<Topic> = topics
        .into_iter()
        .filter_map(|mut t| {
            if is_fixed(fixes, &t.key, t.last_seen) {
                return None;
            }
            let (run, reached) = run_after(attempts, &t.key, t.last_seen);
            if reached {
                return None;
            }
            t.fixed_progress = run;
            Some(t)
        })
        .collect();
    sort_topics(&mut open, now);
    open
}

/// A topic after an answer in a mistakes session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicStatus {
    pub fixed_progress: i64,
    pub fixed: bool,
    /// Record a fix with this `last_seen` (the target was reached and no fix covers it yet).
    pub record_fix: Option<DateTime<Utc>>,
}

/// Status of `key` given its last occurrence (`None` = no occurrence in the window any more).
pub fn topic_status(
    key: &TopicKey,
    last_seen: Option<DateTime<Utc>>,
    since: DateTime<Utc>,
    attempts: &[Attempt],
    fixes: &[Fix],
) -> TopicStatus {
    let Some(seen) = last_seen else {
        let (run, _) = run_after(attempts, key, since);
        return TopicStatus {
            fixed_progress: run.min(FIX_TARGET),
            fixed: false,
            record_fix: None,
        };
    };
    if is_fixed(fixes, key, seen) {
        return TopicStatus {
            fixed_progress: FIX_TARGET,
            fixed: true,
            record_fix: None,
        };
    }
    let (run, reached) = run_after(attempts, key, seen);
    if reached {
        TopicStatus {
            fixed_progress: FIX_TARGET,
            fixed: true,
            record_fix: Some(seen),
        }
    } else {
        TopicStatus {
            fixed_progress: run,
            fixed: false,
            record_fix: None,
        }
    }
}

/// Topic index of each question: interleaved, the first topics get the extra questions.
pub fn plan(topics: usize, questions: usize) -> Vec<usize> {
    if topics == 0 {
        return Vec::new();
    }
    (0..questions).map(|i| i % topics).collect()
}

/// The diagnosis view of a freshly generated question.
fn view<'a>(skill_key: &'a str, q: &'a Question) -> QuestionView<'a> {
    QuestionView {
        skill_key,
        expression: &q.expression,
        prompt_en: &q.prompt.en,
        answer: &q.answer,
        input: if q.kind == Kind::Choice {
            Input::Choice
        } else {
            q.input
        },
        lowest_terms: q.lowest_terms,
        choices: q.choices.as_deref(),
        figure: q.figure.as_ref(),
        tolerance: q.tolerance.as_deref(),
    }
}

/// The question makes the mistake `code` possible (best effort, see `possible_codes`).
pub fn mistake_possible(skill_key: &str, q: &Question, code: &str) -> bool {
    diagnosis::possible_codes(&view(skill_key, q)).contains(&code)
}

/// Positions near a failed one: the failed position ±1 (within 0..9), in random order.
pub fn near_positions<R: Rng + ?Sized>(failed: usize, rng: &mut R) -> Vec<usize> {
    let last = QUESTIONS_PER_SESSION - 1;
    let f = failed.min(last);
    let mut v: Vec<usize> = (f.saturating_sub(1)..=(f + 1).min(last)).collect();
    v.shuffle(rng);
    v
}

/// One new question for a topic whose failed question was at position `failed`: generated at
/// a position within ±1 of it; never one in `avoid` (best effort, up to [`FRESH_TRIES`]); with a
/// code, the first of up to [`CODE_TRIES`] fresh candidates where the mistake is possible
/// (trying the near positions in turn: some positions only make choice questions whose
/// choices can't show every mistake), else the first fresh one. Returns the question and its
/// position; `None` if the skill has no generator.
pub fn pick_question<R: rand::RngCore>(
    skill_key: &str,
    code: Option<&str>,
    failed: usize,
    avoid: &HashSet<String>,
    rng: &mut R,
) -> Option<(Question, usize)> {
    let positions = near_positions(failed, rng);
    let mut fallback: Option<(Question, usize)> = None;
    let mut checked = 0;
    let mut last = None;
    for i in 0..FRESH_TRIES {
        let position = positions[i % positions.len()];
        let q = generators::generate_at(skill_key, rng, position, QUESTIONS_PER_SESSION)?;
        if avoid.contains(&question_fingerprint(&q)) {
            last = Some((q, position));
            continue;
        }
        let Some(code) = code else {
            return Some((q, position));
        };
        if mistake_possible(skill_key, &q, code) {
            return Some((q, position));
        }
        checked += 1;
        if fallback.is_none() {
            fallback = Some((q, position));
        }
        if checked >= CODE_TRIES {
            break;
        }
    }
    fallback.or(last)
}

/// A planned question: topic index, position and the question.
pub struct Planned {
    pub topic: usize,
    pub position: usize,
    pub question: Question,
}

/// The session's questions for `topics` (`(skill key, topic)`), 10 in all: fresh (never one of
/// the topic's failed questions, never twice in the session), near the failed difficulty.
pub fn generate_session<R: rand::RngCore>(
    topics: &[(String, Topic)],
    rng: &mut R,
) -> Option<Vec<Planned>> {
    let mut used: HashSet<String> = HashSet::new();
    let mut out = Vec::with_capacity(SESSION_QUESTIONS);
    for ti in plan(topics.len(), SESSION_QUESTIONS) {
        let (key, t) = &topics[ti];
        let mut avoid = used.clone();
        avoid.extend(t.seen.iter().cloned());
        let (q, position) = pick_question(key, t.key.code.as_deref(), t.position, &avoid, rng)?;
        used.insert(question_fingerprint(&q));
        out.push(Planned {
            topic: ti,
            position,
            question: q,
        });
    }
    Some(out)
}

/// XP and whether the session counts (streak): 2 per correct answer, no bonus, nothing for an
/// empty session.
pub fn reward(answered: i64, correct: i64) -> (i64, bool) {
    if answered <= 0 {
        (0, false)
    } else {
        (correct.max(0) * game::XP_PER_CORRECT_MASTERED, true)
    }
}

// ------------------------------------------------------------------ SQL

/// The caller's wrong answers since `$2` (newest first, at most [`MAX_SCANNED`]); `$3` = only
/// this skill (NULL = all). Running exams/daily challenges and unfinished duel plays are left
/// out (their answers are hidden while they run); unanswered questions are never mistakes.
pub const SOURCES_SQL: &str = "SELECT * FROM (
       SELECT ps.kind AS source, COALESCE(q.skill_id, ps.skill_id) AS skill_id, q.idx, ps.total,
              q.difficulty, q.prompt, q.expression, q.kind, q.input, q.lowest_terms, q.answer,
              q.choices, q.figure, q.tolerance, q.user_answer, q.answered_at
       FROM session_questions q JOIN practice_sessions ps ON ps.id = q.session_id
       WHERE ps.user_id = $1 AND q.correct = FALSE AND q.user_answer IS NOT NULL
         AND q.answered_at >= $2
       UNION ALL
       SELECT 'exam', q.skill_id, q.idx, e.total, NULL::SMALLINT, q.prompt, q.expression, q.kind,
              q.input, q.lowest_terms, q.answer, q.choices, q.figure, q.tolerance,
              q.user_answer, q.answered_at
       FROM exam_questions q JOIN world_exams e ON e.id = q.exam_id
       WHERE e.user_id = $1 AND e.finished_at IS NOT NULL AND q.correct = FALSE
         AND q.user_answer IS NOT NULL AND q.answered_at >= $2
       UNION ALL
       SELECT 'duel', d.skill_id, q.idx, d.total, NULL::SMALLINT, q.prompt, q.expression, q.kind,
              q.input, q.lowest_terms, q.answer, q.choices, q.figure, q.tolerance,
              a.user_answer, a.answered_at
       FROM duel_answers a
       JOIN duel_questions q ON q.id = a.question_id
       JOIN duels d ON d.id = a.duel_id
       JOIN duel_plays p ON p.duel_id = a.duel_id AND p.user_id = a.user_id
       WHERE a.user_id = $1 AND p.finished_at IS NOT NULL AND a.correct = FALSE
         AND a.answered_at >= $2
       UNION ALL
       SELECT 'daily', q.skill_id, q.idx, c.total, NULL::SMALLINT, q.prompt, q.expression, q.kind,
              q.input, q.lowest_terms, q.answer, q.choices, q.figure, q.tolerance,
              q.user_answer, q.answered_at
       FROM daily_questions q JOIN daily_challenges c ON c.id = q.challenge_id
       WHERE c.user_id = $1 AND c.finished_at IS NOT NULL AND q.correct = FALSE
         AND q.user_answer IS NOT NULL AND q.answered_at >= $2
     ) m
     WHERE ($3::INT IS NULL OR m.skill_id = $3)
     ORDER BY m.answered_at DESC
     LIMIT 500";

/// Answers in the caller's mistakes sessions since `$2`, in answer order.
pub const ATTEMPTS_SQL: &str = "SELECT q.skill_id, q.topic_code, q.correct, q.answered_at
     FROM session_questions q JOIN practice_sessions ps ON ps.id = q.session_id
     WHERE ps.user_id = $1 AND ps.kind = 'mistakes' AND q.skill_id IS NOT NULL
       AND q.user_answer IS NOT NULL AND q.answered_at >= $2
     ORDER BY q.answered_at, q.idx";

/// The caller's recorded fixes.
pub const FIXES_SQL: &str =
    "SELECT skill_id, code, last_seen FROM mistake_fixes WHERE user_id = $1";

/// Distinct topics ever fixed (`fixed_total`, badge `mistakes_fixed_10`).
pub const FIXED_TOTAL_SQL: &str = "SELECT COUNT(*) FROM
     (SELECT DISTINCT skill_id, code FROM mistake_fixes WHERE user_id = $1) t";

/// Records a fix once per topic occurrence (unique), even when answers race.
pub const INSERT_FIX_SQL: &str = "INSERT INTO mistake_fixes
       (user_id, skill_id, code, last_seen, fixed_at, session_id)
     VALUES ($1, $2, $3, $4, clock_timestamp(), $5)
     ON CONFLICT (user_id, skill_id, code, last_seen) DO NOTHING
     RETURNING id";

/// Topics fixed by answers of one session, in fix order.
pub const SESSION_FIXES_SQL: &str = "SELECT skill_id, code FROM mistake_fixes
     WHERE session_id = $1 AND user_id = $2 ORDER BY fixed_at, id";

pub const INSERT_SESSION_SQL: &str =
    "INSERT INTO practice_sessions (id, user_id, skill_id, total, kind)
     VALUES ($1, $2, $3, $4, 'mistakes')";

pub const INSERT_QUESTION_SQL: &str = "INSERT INTO session_questions
       (id, session_id, idx, kind, prompt, expression, choices, answer, explanation,
        input, lowest_terms, figure, tolerance, skill_id, topic_code, difficulty)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)";

/// Records an answer in a mistakes session (under the user row lock; `clock_timestamp()` keeps
/// the answer order even for transactions that waited for the lock).
pub const ANSWER_SQL: &str = "UPDATE session_questions
     SET user_answer = $1, correct = $2, answered_at = clock_timestamp()
     WHERE id = $3 AND session_id = $4 AND user_answer IS NULL";

/// Finishes a mistakes session: no stars (0), the XP; returns the duration (ms, ≥ 0).
pub const FINISH_SQL: &str = "UPDATE practice_sessions
     SET finished_at = now(), correct_count = $1, stars = 0, xp_gained = $2
     WHERE id = $3 AND kind = 'mistakes'
     RETURNING GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)";

#[cfg(test)]
mod tests;
