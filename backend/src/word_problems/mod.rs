//! Everyday word problems (cycle 45, player suggestion 20): one skill at the end of worlds 2, 3,
//! 4, 5, 7 and 8. A question is a short story (the prompt, `expression` is empty).
//!
//! Everything is a table: a [`Situation`] is the story in five languages with `{a}` slots, how
//! to choose the numbers, the calculation step by step and the typical mistakes. To add one,
//! append an entry to the skill's file: the generator, the explanation, the diagnosis (which
//! reads the numbers back from the English story, [`read`]) and most tests need nothing else
//! (add the independent answer in `tests.rs` and in `e2e/lib/solver-stories.ts`).
//!
//! Calculations are written in the practice notation (`{a} × {b} − {c}`), filled with the
//! numbers and evaluated by [`crate::diagnosis::eval`]; `{1}` is the result of the first step.

mod algebra;
mod fractions;
mod geometry;
pub mod ideas;
mod percent;
mod times;
mod whole;

use crate::answer::Ratio;
use crate::diagnosis::{ds, eval, rs};
use crate::generators::{choice_q, gcd, lcm, tier, typed, Input, Question};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

/// Text in `[en, es, eu, ca, gl]`.
pub type T = [&'static str; 5];

/// The skills, curriculum order, with their situations.
pub const SKILLS: &[(&str, &[Situation])] = &[
    ("problems_add_sub", whole::ALL),
    ("problems_mul_div", times::ALL),
    ("problems_fractions", fractions::ALL),
    ("problems_percent", percent::ALL),
    ("problems_equations", algebra::ALL),
    ("problems_geometry", geometry::ALL),
];

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "problems_add_sub",
    "problems_mul_div",
    "problems_fractions",
    "problems_percent",
    "problems_equations",
    "problems_geometry",
];

pub fn situations(key: &str) -> &'static [Situation] {
    SKILLS
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(&[], |(_, s)| s)
}

/// How a slot gets its number.
pub enum Var {
    /// A random multiple of the last number between the other two (inclusive).
    R(char, i64, i64, i64),
    /// Calculated from the slots before it.
    D(char, &'static str),
    /// One row of a table: the names of the columns and the rows.
    Rows(&'static str, &'static [&'static [i64]]),
}

/// A condition on the numbers (calculations with slots); other numbers are drawn if it fails.
pub enum When {
    Less(&'static str, &'static str),
    Whole(&'static str),
    Coprime(char, char),
}

/// One step of the solution, with the short reason the explanation gives.
pub enum Step {
    Calc(&'static T, &'static str),
    /// Division with remainder of two slots; its result is the whole quotient.
    DivRem(char, char),
}

/// What is asked.
pub enum Ask {
    /// A typed whole number.
    Int,
    /// A typed decimal.
    Dec,
    /// A typed fraction (any equal value is right).
    Frac,
    /// Choose the calculation (or equation) that fits: the right one, then the wrong ones with
    /// their mistake.
    Plan(&'static str, &'static [(&'static str, &'static str)]),
}

pub struct Situation {
    pub id: &'static str,
    /// 0 easy (first third of a session), 1, 2 hard (last third).
    pub level: usize,
    pub vars: &'static [Var],
    pub when: &'static [When],
    pub text: T,
    pub steps: &'static [Step],
    pub ask: Ask,
    /// World 7: the equation of the story, shown in the explanation.
    pub equation: Option<&'static str>,
    /// Typical mistakes of a typed answer: `(diagnosis code, calculation)`. Stopping at a middle
    /// step is always added.
    pub slips: &'static [(&'static str, &'static str)],
    /// A slot whose number is not needed (only allowed at level 2). Checked by the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    pub extra: Option<char>,
}

/// The numbers of a story by slot name.
pub type Slots = BTreeMap<char, i64>;

/// A solved story.
#[derive(Debug, Clone)]
pub struct Solved {
    /// Each step as an equality (`6 × 8 = 48`) and its result.
    pub lines: Vec<L10n>,
    pub values: Vec<Ratio>,
    /// `correct_answer`: the number, or the right calculation of a `Plan`.
    pub answer: String,
    /// `Plan` only: the wrong calculations with their mistake code.
    pub wrong: Vec<(&'static str, String)>,
}

impl Solved {
    pub fn value(&self) -> Ratio {
        self.values.last().copied().unwrap_or(eval::int(0))
    }
}

// ------------------------------------------------------------------ templates

/// Basque local genitive after a number written in digits: `% 20ko`, `% 25eko`, `% 30eko`.
fn eu_ko(n: i64) -> String {
    let spoken_consonant = matches!(n % 20, 1 | 5 | 10 | 15) || (n % 100 == 0 && n % 1000 != 0);
    format!("{n}{}", if spoken_consonant { "eko" } else { "ko" })
}

/// Catalan "de" before a number: `d’11`, `de 12`.
fn ca_de(n: i64) -> String {
    if n == 1 || n == 11 {
        format!("d’{n}")
    } else {
        format!("de {n}")
    }
}

/// A piece of a template: text, or a slot with an optional form (`{p:ko}`).
#[derive(Debug, PartialEq)]
enum Piece<'a> {
    Text(&'a str),
    Slot(char, &'a str),
}

fn pieces(tpl: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = tpl;
    while let Some(i) = rest.find('{') {
        if i > 0 {
            out.push(Piece::Text(&rest[..i]));
        }
        let end = i + rest[i..].find('}').expect("closed slot");
        let (name, form) = rest[i + 1..end]
            .split_once(':')
            .unwrap_or((&rest[i + 1..end], ""));
        out.push(Piece::Slot(name.chars().next().expect("slot name"), form));
        rest = &rest[end + 1..];
    }
    if !rest.is_empty() {
        out.push(Piece::Text(rest));
    }
    out
}

/// The template with its slots filled; digits are step results (already written).
fn fill(tpl: &str, slots: &Slots, results: &[String]) -> String {
    pieces(tpl)
        .into_iter()
        .map(|p| match p {
            Piece::Text(t) => t.to_string(),
            Piece::Slot(c, form) => match c.to_digit(10) {
                Some(d) => results[d as usize - 1].clone(),
                None => match form {
                    "ko" => eu_ko(slots[&c]),
                    "de" => ca_de(slots[&c]),
                    _ => slots[&c].to_string(),
                },
            },
        })
        .collect()
}

/// The numbers of `text` if it is exactly the template filled in.
fn unfill(tpl: &str, text: &str) -> Option<Slots> {
    // Most templates are ruled out by how they start.
    let start = tpl.split('{').next().unwrap_or_default();
    if !text.starts_with(start) {
        return None;
    }
    let mut out = Slots::new();
    let mut rest = text;
    for p in pieces(tpl) {
        match p {
            Piece::Text(t) => rest = rest.strip_prefix(t)?,
            Piece::Slot(c, form) => {
                if form == "de" {
                    rest = rest.strip_prefix("de ").or(rest.strip_prefix("d’"))?;
                }
                let n = rest.chars().take_while(char::is_ascii_digit).count();
                let v: i64 = rest[..n].parse().ok()?;
                rest = &rest[n..];
                if form == "ko" {
                    rest = rest.strip_prefix("eko").or(rest.strip_prefix("ko"))?;
                }
                if *out.entry(c).or_insert(v) != v {
                    return None;
                }
            }
        }
    }
    rest.is_empty().then_some(out)
}

/// The situation and the numbers of a stored question, from its English story.
pub fn read(key: &str, prompt_en: &str) -> Option<(&'static Situation, Slots)> {
    situations(key)
        .iter()
        .find_map(|s| unfill(s.text[0], prompt_en).map(|v| (s, v)))
}

/// The situation id of an English story (any skill) and the ids of its skill's situations at the
/// same level, for "a session doesn't tell a story twice while there is another one".
pub fn situation_and_level(prompt_en: &str) -> Option<(&'static str, Vec<&'static str>)> {
    let (key, told) = KEYS
        .iter()
        .find_map(|k| read(k, prompt_en).map(|(s, _)| (k, s)))?;
    let level = situations(key)
        .iter()
        .filter(|s| s.level == told.level)
        .map(|s| s.id)
        .collect();
    Some((told.id, level))
}

/// The situation id of an English story.
#[cfg(test)]
pub fn situation_id(prompt_en: &str) -> Option<&'static str> {
    situation_and_level(prompt_en).map(|(id, _)| id)
}

// ------------------------------------------------------------------ solving

/// `1/2 + 1/3` → `3/6 + 2/6 = 5/6`, the middle of a sum or difference of fractions (`None` when
/// there is nothing to show between the calculation and its result).
fn common_denominator(calc: &str, result: &str) -> Option<String> {
    let (op, (a, b)) = ["+", "−"]
        .iter()
        .find_map(|o| Some((*o, calc.split_once(&format!(" {o} "))?)))?;
    if !calc.contains('/') {
        return None;
    }
    let parts = |s: &str| -> Option<(i64, i64)> {
        match s.split_once('/') {
            Some((n, d)) => Some((n.parse().ok()?, d.parse().ok()?)),
            None => Some((s.parse().ok()?, 1)),
        }
    };
    let ((n1, d1), (n2, d2)) = (parts(a)?, parts(b)?);
    let l = lcm(d1, d2);
    let (x, y) = (n1 * l / d1, n2 * l / d2);
    let sum = format!("{}/{l}", if op == "+" { x + y } else { x - y });
    let mut mid = Vec::new();
    if d1 != d2 {
        mid.push(format!("{x}/{l} {op} {y}/{l}"));
    }
    if sum != result {
        mid.push(sum);
    }
    (!mid.is_empty()).then(|| mid.join(" = "))
}

impl Situation {
    /// How results are written.
    fn show(&self, v: Ratio) -> String {
        if matches!(self.ask, Ask::Frac) {
            rs(v)
        } else {
            ds(v)
        }
    }

    /// The story solved step by step. `None` if a calculation is impossible.
    pub fn solve(&self, slots: &Slots) -> Option<Solved> {
        let mut lines = Vec::new();
        let mut values = Vec::new();
        let mut shown: Vec<String> = Vec::new();
        for st in self.steps {
            let (line, v) = match st {
                Step::Calc(_, calc) => {
                    let c = fill(calc, slots, &shown);
                    let v = eval::eval(&c)?;
                    let r = self.show(v);
                    let mut sides = vec![c.clone()];
                    if matches!(self.ask, Ask::Frac) {
                        sides.extend(common_denominator(&c, &r));
                    }
                    sides.push(r);
                    sides.dedup();
                    (L10n::same(sides.join(" = ")), v)
                }
                Step::DivRem(t, n) => {
                    let (t, n) = (slots[t], slots[n]);
                    let (q, r) = (t / n, t % n);
                    let line = |w: &str| format!("{t} ÷ {n} = {q} ({w} {r})");
                    (
                        L10n::new(
                            line("remainder"),
                            line("resto"),
                            line("hondarra"),
                            line("residu"),
                            line("resto"),
                        ),
                        eval::int(q),
                    )
                }
            };
            lines.push(line);
            shown.push(self.show(v));
            values.push(v);
        }
        let (answer, wrong) = match &self.ask {
            Ask::Plan(right, wrong) => (
                fill(right, slots, &[]),
                wrong
                    .iter()
                    .map(|(code, t)| (*code, fill(t, slots, &[])))
                    .collect(),
            ),
            _ => (shown.last()?.clone(), Vec::new()),
        };
        Some(Solved {
            lines,
            values,
            answer,
            wrong,
        })
    }

    /// The value a typical mistake gives.
    pub fn slip_value(&self, calc: &str, slots: &Slots) -> Option<Ratio> {
        eval::eval(&fill(calc, slots, &[]))
    }

    /// The equation of the story (world 7).
    pub fn equation_line(&self, slots: &Slots) -> Option<String> {
        self.equation.map(|e| fill(e, slots, &[]))
    }

    /// The slots of the story that stand alone (not the terms of a fraction).
    fn plain_slots(&self) -> Vec<char> {
        let ps = pieces(self.text[0]);
        let bar = |p: Option<&Piece>, end: bool| match p {
            Some(Piece::Text(t)) if end => t.ends_with('/'),
            Some(Piece::Text(t)) => t.starts_with('/'),
            _ => false,
        };
        (0..ps.len())
            .filter(|&i| !bar(ps.get(i + 1), false) && (i == 0 || !bar(ps.get(i - 1), true)))
            .filter_map(|i| match ps[i] {
                Piece::Slot(c, _) => Some(c),
                _ => None,
            })
            .collect()
    }

    /// The numbers give a good question: every condition holds, nothing is counted as "1 …",
    /// no two loose numbers are equal, every step stays positive, and the answer is a new
    /// number (at least 2 when it is whole), not one copied from the story.
    fn good(&self, slots: &Slots) -> bool {
        let val = |c: &str| eval::eval(&fill(c, slots, &[]));
        let holds = self.when.iter().all(|w| match w {
            When::Less(a, b) => match (val(a), val(b)) {
                (Some(a), Some(b)) => a.num * b.den < b.num * a.den,
                _ => false,
            },
            When::Whole(c) => val(c).is_some_and(|v| v.den == 1),
            When::Coprime(a, b) => gcd(slots[a], slots[b]) == 1,
        });
        if !holds {
            return false;
        }
        let mut plain: Vec<i64> = self.plain_slots().iter().map(|c| slots[c]).collect();
        let Some(sol) = self.solve(slots) else {
            return false;
        };
        let v = sol.value();
        if v.den == 1 {
            plain.push(v.num as i64);
        }
        let n = plain.len();
        plain.sort_unstable();
        plain.dedup();
        plain.len() == n
            && plain.iter().all(|x| *x >= 2)
            && sol.values.iter().all(|v| v.num > 0)
            && (v.den == 1 || !matches!(self.ask, Ask::Int))
    }

    /// Numbers for the story.
    pub fn draw<R: Rng + ?Sized>(&self, rng: &mut R) -> Slots {
        // Every situation has plenty of good numbers (asserted by the tests).
        for _ in 0..10_000 {
            let mut slots = Slots::new();
            let mut whole = true;
            for v in self.vars {
                match v {
                    Var::R(c, lo, hi, step) => {
                        slots.insert(*c, rng.gen_range(lo / step..=hi / step) * step);
                    }
                    Var::D(c, calc) => match eval::eval(&fill(calc, &slots, &[])) {
                        Some(r) if r.den == 1 => {
                            slots.insert(*c, r.num as i64);
                        }
                        _ => {
                            slots.insert(*c, 0);
                            whole = false;
                        }
                    },
                    Var::Rows(names, rows) => {
                        let row = rows[rng.gen_range(0..rows.len())];
                        slots.extend(names.chars().zip(row.iter().copied()));
                    }
                }
            }
            if whole && self.good(&slots) {
                return slots;
            }
        }
        unreachable!("{}: no good numbers", self.id)
    }

    /// The question for these numbers; `rng` only shuffles the choices.
    pub fn question<R: Rng + ?Sized>(&self, slots: &Slots, rng: &mut R) -> Question {
        let sol = self.solve(slots).expect("solvable story");
        let [en, es, eu, ca, gl] = self.text.map(|t| fill(t, slots, &[]));
        let prompt = L10n::new(en, es, eu, ca, gl);
        let expl = Some(self.explanation(slots, &sol));
        let input = match self.ask {
            Ask::Int => Input::Integer,
            Ask::Dec => Input::Decimal,
            Ask::Frac => Input::Fraction,
            Ask::Plan(..) => {
                let mut choices: Vec<String> = sol.wrong.into_iter().map(|(_, c)| c).collect();
                choices.push(sol.answer.clone());
                choices.shuffle(rng);
                return choice_q(prompt, String::new(), choices, sol.answer, expl);
            }
        };
        typed(input, prompt, String::new(), sol.answer, expl)
    }

    /// `In total: 6 × 8 = 48. What is left: 50 − 48 = 2.`; world 7 names the unknown x and
    /// writes the equation first.
    fn explanation(&self, slots: &Slots, sol: &Solved) -> L10n {
        let line = |l: &L10n, lang: usize| l.all()[lang].to_string();
        let text = |lang: usize| -> String {
            if let Some(eq) = self.equation_line(slots) {
                let steps: Vec<String> = sol.lines.iter().map(|l| line(l, lang)).collect();
                let x = self.show(sol.value());
                return ideas::EQUATION[lang]
                    .replace("{eq}", &eq)
                    .replace("{steps}", &steps.join("; "))
                    .replace("{x}", &x);
            }
            self.steps
                .iter()
                .zip(&sol.lines)
                .map(|(st, l)| {
                    let idea = match st {
                        Step::Calc(idea, _) => idea[lang],
                        Step::DivRem(..) => ideas::HOW_MANY[lang],
                    };
                    format!("{idea}: {}.", line(l, lang))
                })
                .collect::<Vec<_>>()
                .join(" ")
        };
        L10n::new(text(0), text(1), text(2), text(3), text(4))
    }
}

/// A question of the skill at position `i` of `n`.
pub fn generate<R: Rng + ?Sized>(key: &str, rng: &mut R, i: usize, n: usize) -> Question {
    let level = tier(i, n);
    let pool: Vec<&Situation> = situations(key)
        .iter()
        .filter(|s| s.level == level)
        .collect();
    let s = pool[rng.gen_range(0..pool.len())];
    let slots = s.draw(rng);
    s.question(&slots, rng)
}

/// One generator per skill for the generator table.
macro_rules! generators {
    ($($name:ident),* $(,)?) => {
        $(pub fn $name<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
            generate(stringify!($name), rng, i, n)
        })*
    };
}
generators!(
    problems_add_sub,
    problems_mul_div,
    problems_fractions,
    problems_percent,
    problems_equations,
    problems_geometry,
);

#[cfg(test)]
mod tests;
