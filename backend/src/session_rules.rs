//! Cycle 17 (suggestion #6): the two rules every session obeys, whatever its kind (practice,
//! mistakes, exam, duel, daily):
//!
//! 1. no question twice (same English prompt + expression + figure, see [`question_fingerprint`]);
//! 2. no two consecutive questions with the same correct answer ([`same_answer`]: numbers by
//!    value, so `1/2` and `0.5` count as the same answer; match/order index lists such as `1,0`
//!    are opaque — only an identical list of the same kind is the same answer, never a number).
//!
//! Since cycle 45 there is also a wish: a session of everyday word problems doesn't tell the same
//! story again with other numbers while its difficulty level has another one
//! ([`SessionRules::new_situation`]). It never breaks a rule nor changes the difficulty.
//!
//! Every session builder draws its questions through [`SessionRules`]: a candidate that breaks
//! a rule is regenerated, [`MAX_TRIES`] times at the wanted difficulty position(s), then (tiny
//! pools, e.g. `special_angles` has 6 easy questions) [`WIDEN_TRIES`] times at each other
//! position, nearest first. When still no candidate satisfies both rules, the best one is kept:
//! a fresh question beats one with a different answer. `IMPOSSIBLE_SKILLS` lists the skills
//! where the rules can't always hold.

use crate::{answer::answers_match, generators::Question, interactive};
use std::collections::HashSet;

/// Candidates drawn at the wanted difficulty position(s) per question.
pub const MAX_TRIES: usize = 80;
/// Then, for a tiny pool, candidates drawn at each other position (nearest first): the
/// difficulty may drift rather than break a rule.
pub const WIDEN_TRIES: usize = 20;

/// Skills where the two rules can't always be satisfied (documented in docs/API.md and the
/// README). Empty: every generator has enough distinct questions and answers at every
/// difficulty position (asserted by the tests below).
#[cfg(test)]
pub const IMPOSSIBLE_SKILLS: &[&str] = &[];

/// Identity of a question: expression, English prompt and figure (world 8 questions share an
/// expression like `A = ?`); interactive questions (cycle 21) add their kind and items, in any
/// order (see [`interactive::identity`]). `choices` = the stored choices.
pub fn fingerprint(
    kind: &str,
    expression: &str,
    prompt_en: &str,
    figure_json: Option<&str>,
    choices: Option<&[String]>,
) -> String {
    let base = format!(
        "{expression}\u{1f}{prompt_en}\u{1f}{}",
        figure_json.unwrap_or("")
    );
    match interactive::identity(kind, choices) {
        Some(items) => format!("{base}\u{1f}{items}"),
        None => base,
    }
}

/// Whether two correct answers count as "the same answer" (rule 2). Match/order answers are
/// opaque index lists: equal only to the identical list of the same kind (never read as
/// numbers: `1,0` is not `1`). Everything else is compared as answers are checked.
pub fn same_answer(kind_a: &str, a: &str, kind_b: &str, b: &str) -> bool {
    if interactive::has_index_answer(kind_a) || interactive::has_index_answer(kind_b) {
        kind_a == kind_b && a.trim() == b.trim()
    } else {
        answers_match(a, b)
    }
}

/// [`fingerprint`] of a generated question.
pub fn question_fingerprint(q: &Question) -> String {
    let fig = q
        .figure
        .as_ref()
        .and_then(|f| serde_json::to_value(f).ok())
        .map(|v| v.to_string());
    fingerprint(
        q.kind.as_str(),
        &q.expression,
        &q.prompt.en,
        fig.as_deref(),
        q.choices.as_deref(),
    )
}

/// Draws up to `tries` candidates (`gen(attempt)`) and returns the first one whose `score` is
/// `best`, else the first one with the highest score. `None` only when `gen` gives `None`.
///
/// `wish` prefers among equal scores: a `best` candidate without it is only kept if none of the
/// first [`MAX_TRIES`] has both.
pub fn pick_best<T>(
    tries: usize,
    best: u32,
    mut gen: impl FnMut(usize) -> Option<T>,
    score: impl Fn(&T) -> u32,
    wish: impl Fn(&T) -> bool,
) -> Option<T> {
    let mut kept: Option<((u32, bool), T)> = None;
    for attempt in 0..tries.max(1) {
        if attempt >= MAX_TRIES && kept.as_ref().is_some_and(|((s, _), _)| *s >= best) {
            break;
        }
        let c = gen(attempt)?;
        let s = (score(&c).min(best), wish(&c));
        if s == (best, true) {
            return Some(c);
        }
        if kept.as_ref().is_none_or(|(k, _)| s > *k) {
            kept = Some((s, c));
        }
    }
    kept.map(|(_, c)| c)
}

/// The questions of one session so far.
#[derive(Debug, Clone, Default)]
pub struct SessionRules {
    seen: HashSet<String>,
    /// Kind and correct answer of the previous question.
    last_answer: Option<(&'static str, String)>,
    /// Situations of the everyday word problems asked so far.
    situations: HashSet<&'static str>,
}

/// The situation of an everyday word problem, with all those of its difficulty level (`None` for
/// any other question).
fn situation(q: &Question) -> Option<(&'static str, Vec<&'static str>)> {
    // Only those have a story and nothing else.
    (q.expression.is_empty() && !q.input.is_interactive())
        .then(|| crate::word_problems::situation_and_level(&q.prompt.en))
        .flatten()
}

/// Score of a candidate that keeps both rules (see [`SessionRules::score`]).
pub const BOTH_RULES: u32 = 3;

impl SessionRules {
    pub fn new() -> Self {
        Self::default()
    }

    /// The question was already asked in this session.
    pub fn is_repeat(&self, q: &Question) -> bool {
        self.seen.contains(&question_fingerprint(q))
    }

    /// The question's correct answer is the previous question's.
    pub fn repeats_last_answer(&self, q: &Question) -> bool {
        self.last_answer
            .as_ref()
            .is_some_and(|(k, a)| same_answer(k, a, q.kind.as_str(), &q.answer))
    }

    /// Not the story of an earlier question, unless every story of its difficulty level has
    /// been told (always true for other questions).
    pub fn new_situation(&self, q: &Question) -> bool {
        situation(q).is_none_or(|(id, level)| {
            !self.situations.contains(id) || level.iter().all(|s| self.situations.contains(s))
        })
    }

    /// 2 for a fresh question + 1 for a new answer ([`BOTH_RULES`] = both rules kept).
    pub fn score(&self, q: &Question) -> u32 {
        2 * u32::from(!self.is_repeat(q)) + u32::from(!self.repeats_last_answer(q))
    }

    /// Record `q` as the session's next question.
    pub fn accept(&mut self, q: &Question) {
        self.seen.insert(question_fingerprint(q));
        self.last_answer = Some((q.kind.as_str(), q.answer.clone()));
        self.situations.extend(situation(q).map(|(id, _)| id));
    }

    /// The next question, generated by `gen(position)` around `position` (of an `n`-question
    /// session; see [`attempt_positions`]), recorded.
    pub fn next_at(
        &mut self,
        position: usize,
        n: usize,
        mut gen: impl FnMut(usize) -> Option<Question>,
    ) -> Option<Question> {
        let seq = attempt_positions(&[position], n);
        // The first candidate fixes whether this position is interactive (cycle 21: positions
        // 2, 6, … of an eligible skill always are): a widened attempt at another position must
        // not swap an interactive question for a plain one (or the other way round).
        let wants = std::cell::Cell::new(None);
        let q = pick_best(
            seq.len(),
            BOTH_RULES,
            |i| gen(seq[i]),
            |q| {
                let inter = interactive::is_interactive(q.kind.as_str());
                let first = wants.get().unwrap_or(inter);
                wants.set(Some(first));
                if first != inter {
                    return 0;
                }
                self.score(q)
            },
            |q| self.new_situation(q),
        )?;
        self.accept(&q);
        Some(q)
    }
}

/// The position of every attempt: [`MAX_TRIES`] cycling through `base` (in its order), then
/// [`WIDEN_TRIES`] at each other position of `0..n`, nearest to `base` first (ties: easier
/// first).
pub fn attempt_positions(base: &[usize], n: usize) -> Vec<usize> {
    let mut seq: Vec<usize> = if base.is_empty() {
        vec![0; MAX_TRIES]
    } else {
        (0..MAX_TRIES).map(|i| base[i % base.len()]).collect()
    };
    let dist = |p: usize| base.iter().map(|b| b.abs_diff(p)).min().unwrap_or(p);
    let mut rest: Vec<usize> = (0..n).filter(|p| !base.contains(p)).collect();
    rest.sort_by_key(|p| (dist(*p), *p));
    for p in rest {
        seq.extend(std::iter::repeat_n(p, WIDEN_TRIES));
    }
    seq
}

/// Both rules hold for this sequence of questions (tests and callers' self-checks).
#[cfg(test)]
pub fn violations(qs: &[&Question]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (i, q) in qs.iter().enumerate() {
        if !seen.insert(question_fingerprint(q)) {
            out.push(format!("#{i} repeats {:?} {}", q.prompt.en, q.expression));
        }
        if i > 0
            && same_answer(
                qs[i - 1].kind.as_str(),
                &qs[i - 1].answer,
                q.kind.as_str(),
                &q.answer,
            )
        {
            out.push(format!(
                "#{i} same answer {} as #{} ({} / {})",
                q.answer,
                i - 1,
                qs[i - 1].expression,
                q.expression
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests;
