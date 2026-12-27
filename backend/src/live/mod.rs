//! Live Match (cycles 51 and 52): real-time game for 2–30 players in a room that lives in memory.
//! Rules: docs/cycles/cycle-51.md and cycle-52.md (guests); protocol: docs/API.md "Live Match".
//!
//! * [`room`]: the rules, a pure state machine (the time is always a parameter, no IO);
//! * [`guests`]: the tokens of the players without an account;
//! * [`hub`]: the open rooms, one task per room around that state machine;
//! * `routes::live`: REST and the WebSocket connections.
//!
//! A match never touches XP, stars, streaks, badges or leaderboards.

pub mod guests;
pub mod hub;
pub mod room;

#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod tests;

use crate::{
    answer::Input,
    curriculum::WORLDS,
    error::{AppError, AppResult},
    generators::{self, Question},
    l10n::L10n,
    routes::sessions::QuestionOut,
    session_rules::{question_fingerprint, same_answer, SessionRules},
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
    time::Duration,
};
use uuid::Uuid;

pub const MAX_PLAYERS: usize = 30;
pub const MAX_ROOMS: usize = 200;
pub const MAX_TOPICS: usize = 5;
pub const QUESTION_COUNTS: [usize; 4] = [5, 10, 15, 20];
/// Sudden death questions before the tied players share the win.
pub const SUDDEN_QUESTIONS: usize = 5;

// ------------------------------------------------------------------ settings

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    Quick,
    Normal,
    Notebook,
}

impl Pace {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Quick => "quick",
            Self::Normal => "normal",
            Self::Notebook => "notebook",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Quick, Self::Normal, Self::Notebook]
            .into_iter()
            .find(|p| p.as_str() == s)
    }
}

/// Every duration of the game, together so the tests can use short ones.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub countdown: Duration,
    pub reveal: Duration,
    pub sudden_intro: Duration,
    /// `(question, after the first correct answer)` of quick, normal and notebook.
    pub paces: [(Duration, Duration); 3],
    /// How long after the time ran out an answer may still arrive; also the most that a player's
    /// connection can explain (the largest answer time allowance).
    pub late: Duration,
    /// Added to the measured round trip in the answer time allowance.
    pub jitter: Duration,
    /// A dropped player still counts as connected this long.
    pub drop_grace: Duration,
    pub host_gone: Duration,
    /// The same in the lobby: longer, as the host may be in another app sharing the link.
    pub host_gone_lobby: Duration,
    /// Everybody gone: the match closes.
    pub empty: Duration,
    /// Sudden death with fewer than two tied players connected.
    pub sudden_wait: Duration,
    /// Unstarted rooms, and results nobody leaves.
    pub idle: Duration,
    pub ping_every: Duration,
    pub silent: Duration,
    pub session_check: Duration,
    /// A guest's token that nobody plays with is valid this long.
    pub guest_token: Duration,
}

impl Timing {
    pub const DEFAULT: Self = Self {
        countdown: Duration::from_secs(3),
        reveal: Duration::from_secs(4),
        sudden_intro: Duration::from_secs(4),
        paces: [
            (Duration::from_secs(30), Duration::from_secs(10)),
            (Duration::from_secs(60), Duration::from_secs(20)),
            (Duration::from_secs(120), Duration::from_secs(40)),
        ],
        late: Duration::from_millis(1500),
        jitter: Duration::from_millis(150),
        drop_grace: Duration::from_secs(5),
        host_gone: Duration::from_secs(30),
        host_gone_lobby: Duration::from_secs(300),
        empty: Duration::from_secs(120),
        sudden_wait: Duration::from_secs(15),
        idle: Duration::from_secs(30 * 60),
        ping_every: Duration::from_secs(20),
        silent: Duration::from_secs(45),
        session_check: Duration::from_secs(60),
        guest_token: Duration::from_secs(120),
    };

    pub fn pace(&self, p: Pace) -> (Duration, Duration) {
        self.paces[p as usize]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub skill_ids: Vec<i32>,
    pub questions: usize,
    pub pace: Pace,
    pub host_plays: bool,
    /// People without an account may join (cycle 52). Never changes.
    pub guests: bool,
    /// Listed for every player with an account (cycle 55): the host decides.
    pub open: bool,
    /// Everybody is a number, except who shows their name: rooms with guests or made open. Never changes.
    pub hidden: bool,
    /// The topics as JSON, for guests: they can't read the curriculum.
    pub skills: Value,
}

/// What a topic is called.
#[derive(Debug, Clone, Serialize)]
pub struct Topic {
    pub key: String,
    pub world_key: String,
    pub title: L10n,
}

/// Playable topics by skill id (see [`eligible_keys`]).
pub type Catalog = HashMap<i32, Topic>;

impl Settings {
    pub fn check(
        catalog: &Catalog,
        skill_ids: Vec<i32>,
        questions: usize,
        pace: &str,
        host_plays: bool,
        guests: bool,
        open: bool,
    ) -> AppResult<Self> {
        let distinct: HashSet<i32> = skill_ids.iter().copied().collect();
        if skill_ids.is_empty() || skill_ids.len() > MAX_TOPICS || distinct.len() != skill_ids.len()
        {
            return Err(AppError::validation(
                "choose between 1 and 5 different topics",
            ));
        }
        let skills = skill_ids
            .iter()
            .map(|id| {
                let mut skill = serde_json::to_value(catalog.get(id)?).ok()?;
                skill["id"] = json!(id);
                Some(skill)
            })
            .collect::<Option<Value>>()
            .ok_or_else(|| AppError::validation("this topic can't be played in a live match"))?;
        if !QUESTION_COUNTS.contains(&questions) {
            return Err(AppError::validation("questions must be 5, 10, 15 or 20"));
        }
        let pace = Pace::parse(pace)
            .ok_or_else(|| AppError::validation("pace must be quick, normal or notebook"))?;
        Ok(Self {
            skill_ids,
            questions,
            pace,
            host_plays,
            guests,
            open,
            hidden: guests || open,
            skills,
        })
    }
}

// ------------------------------------------------------------------ room code

pub const CODE_LEN: usize = 6;

pub fn new_code<R: Rng + ?Sized>(rng: &mut R) -> String {
    let alphabet = crate::classroom::CODE_ALPHABET.as_bytes();
    (0..CODE_LEN)
        .map(|_| char::from(alphabet[rng.gen_range(0..alphabet.len())]))
        .collect()
}

// ------------------------------------------------------------------ questions

/// One question of a match: what everybody gets, and what only the server knows until the reveal.
#[derive(Debug, Clone)]
pub struct LiveQuestion {
    /// The practice `QuestionOut` JSON.
    pub public: Value,
    pub input: Input,
    pub lowest_terms: bool,
    pub choices: Option<Vec<String>>,
    pub tolerance: Option<String>,
    pub answer: String,
    pub explanation: Value,
}

#[derive(Serialize)]
struct Explanation {
    #[serde(serialize_with = "crate::l10n::ser_locale_decimals_opt")]
    text: Option<L10n>,
}

impl LiveQuestion {
    pub fn new(index: usize, mut q: Question) -> Self {
        let explanation = serde_json::to_value(Explanation {
            text: q.explanation.take(),
        })
        .map(|mut v| v["text"].take())
        .unwrap_or_default();
        Self {
            input: q.input,
            lowest_terms: q.lowest_terms,
            choices: q.choices.clone(),
            tolerance: q.tolerance.clone(),
            answer: q.answer.clone(),
            explanation,
            public: serde_json::to_value(QuestionOut::new(Uuid::new_v4(), index as i32, q))
                .unwrap_or_default(),
        }
    }

    pub fn tries(&self) -> u8 {
        if self.input == Input::Choice {
            1
        } else {
            3
        }
    }
}

/// Choice or a short typed answer.
pub fn allowed(input: Input) -> bool {
    matches!(
        input,
        Input::Choice
            | Input::Integer
            | Input::Decimal
            | Input::Fraction
            | Input::Ratio
            | Input::Time
    )
}

/// Draws per position before trying the next one.
const DRAWS: usize = 12;

/// An allowed question at position `i` of `n`, or the nearest position that gives one.
fn allowed_at<R: rand::RngCore>(key: &str, rng: &mut R, i: usize, n: usize) -> Option<Question> {
    let mut positions: Vec<usize> = (0..n).collect();
    positions.sort_by_key(|p| (p.abs_diff(i), *p));
    for p in positions {
        for _ in 0..DRAWS {
            let q = generators::generate_at(key, rng, p, n)?;
            if allowed(q.input) {
                return Some(q);
            }
        }
    }
    None
}

/// A question may come back only after at least this many others (cycle 52).
pub const REPEAT_GAP: usize = 10;

/// The `count` questions of a match (difficulty rising, topics in turn) followed by the sudden
/// death ones (hardest position). Keeps the session rules: no question twice. A topic with few
/// questions that ran out of new ones starts again with those asked longest ago.
fn draw<R: rand::RngCore>(keys: &[&str], count: usize, rng: &mut R) -> Option<Vec<Question>> {
    let mut rules = SessionRules::new();
    let mut asked: Vec<Question> = Vec::new();
    // Where each question was asked last, by fingerprint.
    let mut last: HashMap<String, usize> = HashMap::new();
    for i in 0..count + SUDDEN_QUESTIONS {
        let turn = i % keys.len().max(1);
        let key = keys.get(turn)?;
        let mut q = rules.next_at(i.min(count - 1), count, |p| allowed_at(key, rng, p, count))?;
        if last.contains_key(&question_fingerprint(&q)) {
            let mut old: Vec<usize> = last
                .values()
                .copied()
                .filter(|at| at % keys.len() == turn && i - at > REPEAT_GAP)
                .collect();
            old.sort();
            let differs = |at: &&usize| {
                asked.last().is_none_or(|p| {
                    let o = &asked[**at];
                    !same_answer(p.kind.as_str(), &p.answer, o.kind.as_str(), &o.answer)
                })
            };
            if let Some(at) = old.iter().find(differs).or(old.first()) {
                q = asked[*at].clone();
                rules.accept(&q);
            }
        }
        last.insert(question_fingerprint(&q), i);
        asked.push(q);
    }
    Some(asked)
}

/// Never the same question again within [`REPEAT_GAP`] others.
fn well_spaced(qs: &[Question]) -> bool {
    let mut last = HashMap::new();
    qs.iter().enumerate().all(|(i, q)| {
        last.insert(question_fingerprint(q), i)
            .is_none_or(|at| i - at > REPEAT_GAP)
    })
}

pub fn make_questions(catalog: &Catalog, settings: &Settings) -> Option<Vec<LiveQuestion>> {
    let keys: Vec<&str> = settings
        .skill_ids
        .iter()
        .map(|id| catalog.get(id).map(|t| t.key.as_str()))
        .collect::<Option<_>>()?;
    // The first draw is nearly always good (see `is_eligible`).
    let mut draws = (0..5).map_while(|_| draw(&keys, settings.questions, &mut rand::thread_rng()));
    let qs = draws.find(|qs| well_spaced(qs))?;
    Some(
        qs.into_iter()
            .enumerate()
            .map(|(i, q)| LiveQuestion::new(i, q))
            .collect(),
    )
}

/// Enough allowed questions: the longest match with this topic alone never repeats one too soon.
fn is_eligible(key: &str) -> bool {
    let longest = QUESTION_COUNTS[QUESTION_COUNTS.len() - 1];
    (0..3).all(|seed| {
        let mut rng = StdRng::seed_from_u64(seed);
        draw(&[key], longest, &mut rng).is_some_and(|qs| well_spaced(&qs))
    })
}

/// Keys of the skills that can be played live. Computed once (fixed seeds: always the same).
pub fn eligible_keys() -> &'static HashSet<&'static str> {
    static KEYS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    KEYS.get_or_init(|| {
        WORLDS
            .iter()
            .flat_map(|w| w.skills)
            .map(|s| s.key)
            .filter(|k| is_eligible(k))
            .collect()
    })
}

// ------------------------------------------------------------------ stored matches

pub const INSERT_MATCH_SQL: &str = "INSERT INTO live_matches
       (id, skill_ids, questions, rounds_played, pace, sudden_death, started_at, finished_at)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)";

/// Players whose account was deleted meanwhile are left out.
pub const INSERT_PLAYERS_SQL: &str =
    "INSERT INTO live_match_players (match_id, user_id, score, position, winner)
     SELECT $1, u.id, p.score, p.position, p.winner
     FROM UNNEST($2::bigint[], $3::int[], $4::int[], $5::bool[])
          AS p(user_id, score, position, winner)
     JOIN users u ON u.id = p.user_id";
