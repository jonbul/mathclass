//! World 16 (cycle 30, logic, sets & matrices): a stored question recovered from its
//! expression, English prompt and figure (docs/API.md "World 16 notation"), solved exactly and
//! independently of the generators, plus the mistake heuristics. The small languages of the
//! world (statements, set expressions, matrices) live here too; the generators build their
//! texts with them.

use super::problem::Ans;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::{matrix_str, parse_matrix, Ratio};
use crate::figure::{venn_regions, Figure};
use crate::l10n::L10n;
use std::collections::{BTreeMap, BTreeSet};

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "sets_venn",
    "logic_truth_tables",
    "matrix_operations",
    "matrix_multiplication",
    "determinants_systems",
];

type Q = Ratio;

fn qi(v: i64) -> Q {
    eval::int(v)
}

// ------------------------------------------------------------------ truth values

/// The letter of a truth value in each language (en T/F, es V/F, eu E/F, ca V/F, gl V/F).
pub fn letters(b: bool) -> [&'static str; 5] {
    if b {
        ["T", "V", "E", "V", "V"]
    } else {
        ["F"; 5]
    }
}

/// A text built per language from that language's truth letters (`f(true_letter,
/// false_letter)`).
pub fn per_locale(f: impl Fn(&str, &str) -> String) -> L10n {
    let (t, fl) = (letters(true), letters(false));
    L10n::new(
        f(t[0], fl[0]),
        f(t[1], fl[1]),
        f(t[2], fl[2]),
        f(t[3], fl[3]),
        f(t[4], fl[4]),
    )
}

/// `T` / `F` (canonical, in expressions, choices and answers).
pub fn tf(b: bool) -> &'static str {
    if b {
        "T"
    } else {
        "F"
    }
}

/// A canonical text with its truth letters replaced by the given language's (`T` → `V`):
/// only standalone capital `T`/`F`.
pub fn localize_tf(s: &str, t: &str, f: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, ch) in c.iter().enumerate() {
        let alone = !(i > 0 && c[i - 1].is_alphanumeric())
            && !c.get(i + 1).is_some_and(|x| x.is_alphanumeric());
        match ch {
            'T' if alone => out.push_str(t),
            'F' if alone => out.push_str(f),
            _ => out.push(*ch),
        }
    }
    out
}

// ------------------------------------------------------------------ statements

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    And,
    Or,
    Imp,
    Iff,
}

impl Op {
    pub fn sym(self) -> &'static str {
        match self {
            Op::And => "∧",
            Op::Or => "∨",
            Op::Imp => "→",
            Op::Iff => "↔",
        }
    }
}

/// A statement in p, q, r.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lf {
    V(char),
    Not(Box<Lf>),
    Bin(Op, Box<Lf>, Box<Lf>),
}

/// How a statement is worked out: the right way (`Sem::default()`) or with one typical slip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sem {
    /// p → q worked out like p ∧ q.
    pub imp_and: bool,
    /// p ∨ q false when both are true.
    pub or_xor: bool,
    /// Every ¬ left out.
    pub no_not: bool,
    /// p ↔ q worked out like p → q.
    pub iff_imp: bool,
}

impl Lf {
    pub fn v(c: char) -> Lf {
        Lf::V(c)
    }
    pub fn not(x: Lf) -> Lf {
        Lf::Not(Box::new(x))
    }
    pub fn bin(op: Op, a: Lf, b: Lf) -> Lf {
        Lf::Bin(op, Box::new(a), Box::new(b))
    }

    /// `(p ∧ ¬q) → r`: binary connectives bracketed except at the top.
    pub fn text(&self) -> String {
        self.text_in(true)
    }

    fn text_in(&self, top: bool) -> String {
        match self {
            Lf::V(c) => c.to_string(),
            Lf::Not(x) => format!("¬{}", x.text_in(false)),
            Lf::Bin(op, a, b) => {
                let s = format!("{} {} {}", a.text_in(false), op.sym(), b.text_in(false));
                if top {
                    s
                } else {
                    format!("({s})")
                }
            }
        }
    }

    pub fn eval(&self, val: &dyn Fn(char) -> bool, sem: Sem) -> bool {
        match self {
            Lf::V(c) => val(*c),
            Lf::Not(x) => {
                let v = x.eval(val, sem);
                if sem.no_not {
                    v
                } else {
                    !v
                }
            }
            Lf::Bin(op, a, b) => {
                let (x, y) = (a.eval(val, sem), b.eval(val, sem));
                match op {
                    Op::And => x && y,
                    Op::Or if sem.or_xor => x != y,
                    Op::Or => x || y,
                    Op::Imp if sem.imp_and => x && y,
                    Op::Imp => !x || y,
                    Op::Iff if sem.iff_imp => !x || y,
                    Op::Iff => x == y,
                }
            }
        }
    }

    /// The letters used, alphabetical.
    pub fn vars(&self) -> Vec<char> {
        let mut out = BTreeSet::new();
        self.collect(&mut out);
        out.into_iter().collect()
    }

    fn collect(&self, out: &mut BTreeSet<char>) {
        match self {
            Lf::V(c) => {
                out.insert(*c);
            }
            Lf::Not(x) => x.collect(out),
            Lf::Bin(_, a, b) => {
                a.collect(out);
                b.collect(out);
            }
        }
    }

    pub fn has(&self, op: Op) -> bool {
        match self {
            Lf::V(_) => false,
            Lf::Not(x) => x.has(op),
            Lf::Bin(o, a, b) => *o == op || a.has(op) || b.has(op),
        }
    }

    pub fn has_not(&self) -> bool {
        match self {
            Lf::V(_) => false,
            Lf::Not(_) => true,
            Lf::Bin(_, a, b) => a.has_not() || b.has_not(),
        }
    }

    /// The truth-table column over `vars` (rows TT…, FF…, see [`rows`]).
    pub fn column(&self, vars: &[char], sem: Sem) -> Vec<bool> {
        rows(vars.len())
            .iter()
            .map(|r| self.eval(&|c| r[vars.iter().position(|v| *v == c).unwrap_or(0)], sem))
            .collect()
    }
}

/// The rows of a truth table of `k` letters: the first letter T for the first half, …, the last
/// letter alternating (TT, TF, FT, FF).
pub fn rows(k: usize) -> Vec<Vec<bool>> {
    (0..1usize << k)
        .map(|r| (0..k).map(|i| (r >> (k - 1 - i)) & 1 == 0).collect())
        .collect()
}

/// `T, F, F, T`.
pub fn column_text(col: &[bool]) -> String {
    col.iter().map(|b| tf(*b)).collect::<Vec<_>>().join(", ")
}

/// Parses a statement written like [`Lf::text`].
pub fn parse_lf(s: &str) -> Option<Lf> {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut i = 0;
    let f = lf_expr(&c, &mut i)?;
    (i == c.len()).then_some(f)
}

fn lf_op(c: char) -> Option<Op> {
    Some(match c {
        '∧' => Op::And,
        '∨' => Op::Or,
        '→' => Op::Imp,
        '↔' => Op::Iff,
        _ => return None,
    })
}

fn lf_expr(c: &[char], i: &mut usize) -> Option<Lf> {
    let a = lf_unary(c, i)?;
    match c.get(*i).copied().and_then(lf_op) {
        Some(op) => {
            *i += 1;
            let b = lf_unary(c, i)?;
            Some(Lf::bin(op, a, b))
        }
        None => Some(a),
    }
}

fn lf_unary(c: &[char], i: &mut usize) -> Option<Lf> {
    match c.get(*i)? {
        '¬' => {
            *i += 1;
            Some(Lf::not(lf_unary(c, i)?))
        }
        '(' => {
            *i += 1;
            let f = lf_expr(c, i)?;
            (c.get(*i) == Some(&')')).then_some(())?;
            *i += 1;
            Some(f)
        }
        ch @ ('p' | 'q' | 'r') => {
            *i += 1;
            Some(Lf::V(*ch))
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ sets

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOp {
    Union,
    Inter,
    Diff,
}

impl SOp {
    pub fn sym(self) -> &'static str {
        match self {
            SOp::Union => "∪",
            SOp::Inter => "∩",
            SOp::Diff => "∖",
        }
    }
}

/// A set expression in A, B, C (and U).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Se {
    S(char),
    Comp(Box<Se>),
    Bin(SOp, Box<Se>, Box<Se>),
}

pub type Set = BTreeSet<i64>;

impl Se {
    pub fn s(c: char) -> Se {
        Se::S(c)
    }
    pub fn comp(x: Se) -> Se {
        Se::Comp(Box::new(x))
    }
    pub fn bin(op: SOp, a: Se, b: Se) -> Se {
        Se::Bin(op, Box::new(a), Box::new(b))
    }

    /// `A ∩ (B ∪ C)`, `(A ∪ B)′`, `A ∩ B ∩ C` (a chain of the same ∪/∩ is not bracketed).
    pub fn text(&self) -> String {
        match self {
            Se::S(c) => c.to_string(),
            Se::Comp(x) => match **x {
                Se::S(c) => format!("{c}′"),
                _ => format!("({})′", x.text()),
            },
            Se::Bin(op, a, b) => {
                let left = match &**a {
                    Se::Bin(o, ..) if o == op && *op != SOp::Diff => a.text(),
                    Se::Bin(..) => format!("({})", a.text()),
                    _ => a.text(),
                };
                let right = match &**b {
                    Se::Bin(..) => format!("({})", b.text()),
                    _ => b.text(),
                };
                format!("{left} {} {right}", op.sym())
            }
        }
    }

    pub fn eval(&self, env: &dyn Fn(char) -> Option<Set>, u: &Set) -> Option<Set> {
        Some(match self {
            Se::S('U') => u.clone(),
            Se::S(c) => env(*c)?,
            Se::Comp(x) => u.difference(&x.eval(env, u)?).copied().collect(),
            Se::Bin(op, a, b) => {
                let (x, y) = (a.eval(env, u)?, b.eval(env, u)?);
                match op {
                    SOp::Union => x.union(&y).copied().collect(),
                    SOp::Inter => x.intersection(&y).copied().collect(),
                    SOp::Diff => x.difference(&y).copied().collect(),
                }
            }
        })
    }

    /// ∪ and ∩ swapped everywhere.
    pub fn swapped(&self) -> Se {
        match self {
            Se::S(c) => Se::S(*c),
            Se::Comp(x) => Se::comp(x.swapped()),
            Se::Bin(op, a, b) => {
                let o = match op {
                    SOp::Union => SOp::Inter,
                    SOp::Inter => SOp::Union,
                    SOp::Diff => SOp::Diff,
                };
                Se::bin(o, a.swapped(), b.swapped())
            }
        }
    }

    pub fn has(&self, op: SOp) -> bool {
        match self {
            Se::S(_) => false,
            Se::Comp(x) => x.has(op),
            Se::Bin(o, a, b) => *o == op || a.has(op) || b.has(op),
        }
    }

    /// The region keys of a Venn diagram of `names` that make up this set.
    pub fn regions(&self, names: &[String]) -> Option<BTreeSet<String>> {
        let keys = venn_regions(names);
        let idx: Set = (0..keys.len() as i64).collect();
        let env = |c: char| -> Option<Set> {
            names.iter().any(|n| n.starts_with(c)).then(|| {
                keys.iter()
                    .enumerate()
                    .filter(|(_, k)| k.contains(c))
                    .map(|(i, _)| i as i64)
                    .collect()
            })
        };
        let s = self.eval(&env, &idx)?;
        Some(s.into_iter().map(|i| keys[i as usize].clone()).collect())
    }
}

/// Parses a set expression written like [`Se::text`].
pub fn parse_se(s: &str) -> Option<Se> {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut i = 0;
    let e = se_expr(&c, &mut i)?;
    (i == c.len()).then_some(e)
}

fn se_expr(c: &[char], i: &mut usize) -> Option<Se> {
    let mut a = se_post(c, i)?;
    loop {
        let op = match c.get(*i) {
            Some('∪') => SOp::Union,
            Some('∩') => SOp::Inter,
            Some('∖') => SOp::Diff,
            _ => return Some(a),
        };
        *i += 1;
        let b = se_post(c, i)?;
        a = Se::bin(op, a, b);
    }
}

fn se_post(c: &[char], i: &mut usize) -> Option<Se> {
    let mut a = match c.get(*i)? {
        '(' => {
            *i += 1;
            let e = se_expr(c, i)?;
            (c.get(*i) == Some(&')')).then_some(())?;
            *i += 1;
            e
        }
        ch @ ('A' | 'B' | 'C' | 'U') => {
            *i += 1;
            Se::S(*ch)
        }
        _ => return None,
    };
    while c.get(*i) == Some(&'′') {
        *i += 1;
        a = Se::comp(a);
    }
    Some(a)
}

/// `{1, 3, 5}` or `∅`.
pub fn set_text(s: &Set) -> String {
    if s.is_empty() {
        return "∅".into();
    }
    let v: Vec<String> = s.iter().map(|x| n(*x)).collect();
    format!("{{{}}}", v.join(", "))
}

/// Reads `{1, 3, 5}` / `∅`.
pub fn parse_set(s: &str) -> Option<Set> {
    let s = s.trim();
    if s == "∅" {
        return Some(Set::new());
    }
    let inner = s.strip_prefix('{')?.strip_suffix('}')?;
    inner.split(", ").map(int).collect()
}

/// The fixed catalogue of shaded-region answers (two and three sets; distinct regions).
pub const SHADED_2: [&str; 8] = [
    "A ∩ B",
    "A ∪ B",
    "A ∖ B",
    "B ∖ A",
    "A′",
    "B′",
    "(A ∪ B)′",
    "(A ∩ B)′",
];
pub const SHADED_3: [&str; 10] = [
    "A ∩ B ∩ C",
    "A ∪ B ∪ C",
    "A ∩ (B ∪ C)",
    "A ∪ (B ∩ C)",
    "(A ∩ B) ∪ C",
    "(A ∪ B) ∩ C",
    "(A ∩ B) ∖ C",
    "(A ∪ B) ∖ C",
    "A ∖ (B ∪ C)",
    "(B ∩ C) ∖ A",
];

// ------------------------------------------------------------------ matrices

pub type Mx = Vec<Vec<Q>>;

pub fn mi(rows: &[Vec<i64>]) -> Mx {
    rows.iter()
        .map(|r| r.iter().map(|v| qi(*v)).collect())
        .collect()
}

/// `[[2, −1], [3, 4]]` (U+2212, fractions `3/5`).
pub fn mat_text(m: &Mx) -> String {
    let rows: Vec<String> = m
        .iter()
        .map(|r| {
            let c: Vec<String> = r.iter().map(|v| rs(*v)).collect();
            format!("[{}]", c.join(", "))
        })
        .collect();
    format!("[{}]", rows.join(", "))
}

fn mat_add(a: &Mx, b: &Mx, ka: Q, kb: Q) -> Option<Mx> {
    if a.len() != b.len() || a[0].len() != b[0].len() {
        return None;
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            x.iter()
                .zip(y)
                .map(|(u, v)| eval::add(eval::mul(ka, *u)?, eval::mul(kb, *v)?))
                .collect()
        })
        .collect()
}

pub fn mat_scale(a: &Mx, k: Q) -> Option<Mx> {
    a.iter()
        .map(|r| r.iter().map(|v| eval::mul(k, *v)).collect())
        .collect()
}

pub fn mat_mul(a: &Mx, b: &Mx) -> Option<Mx> {
    if a[0].len() != b.len() {
        return None;
    }
    (0..a.len())
        .map(|i| {
            (0..b[0].len())
                .map(|j| {
                    (0..b.len())
                        .try_fold(qi(0), |acc, k| eval::add(acc, eval::mul(a[i][k], b[k][j])?))
                })
                .collect()
        })
        .collect()
}

pub fn transpose(a: &Mx) -> Mx {
    (0..a[0].len())
        .map(|j| a.iter().map(|r| r[j]).collect())
        .collect()
}

fn entrywise(a: &Mx, b: &Mx) -> Option<Mx> {
    if a.len() != b.len() || a[0].len() != b[0].len() {
        return None;
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| x.iter().zip(y).map(|(u, v)| eval::mul(*u, *v)).collect())
        .collect()
}

/// Row i of A times row j of B (needs as many columns in both).
fn row_row(a: &Mx, b: &Mx) -> Option<Mx> {
    if a[0].len() != b[0].len() {
        return None;
    }
    mat_mul(a, &transpose(b))
}

pub fn det(a: &Mx) -> Option<Q> {
    let d2 = |a: Q, b: Q, c: Q, d: Q| eval::sub(eval::mul(a, d)?, eval::mul(b, c)?);
    match (a.len(), a[0].len()) {
        (2, 2) => d2(a[0][0], a[0][1], a[1][0], a[1][1]),
        (3, 3) => {
            let m = minors(a)?;
            let t = eval::sub(eval::mul(a[0][0], m[0])?, eval::mul(a[0][1], m[1])?)?;
            eval::add(t, eval::mul(a[0][2], m[2])?)
        }
        _ => None,
    }
}

/// The three minors of the first row of a 3 × 3 matrix.
pub fn minors(a: &Mx) -> Option<[Q; 3]> {
    let d2 = |c1: usize, c2: usize| {
        eval::sub(
            eval::mul(a[1][c1], a[2][c2])?,
            eval::mul(a[1][c2], a[2][c1])?,
        )
    };
    Some([d2(1, 2)?, d2(0, 2)?, d2(0, 1)?])
}

pub fn inverse(a: &Mx) -> Option<Mx> {
    let d = det(a)?;
    (d.num != 0 && a.len() == 2).then_some(())?;
    let adj = vec![
        vec![a[1][1], eval::neg(a[0][1])],
        vec![eval::neg(a[1][0]), a[0][0]],
    ];
    mat_scale(&adj, eval::div(qi(1), d)?)
}

/// `₂₁` (row, column).
pub fn subscript(i: usize, j: usize) -> String {
    let d = |k: usize| char::from_u32(0x2080 + k as u32).unwrap_or('?');
    format!("{}{}", d(i), d(j))
}

fn unsub(s: &str) -> Option<(usize, usize)> {
    let v: Vec<usize> = s
        .chars()
        .map(|c| (c as u32).checked_sub(0x2080).map(|x| x as usize))
        .collect::<Option<_>>()?;
    match v.as_slice() {
        [i, j] if (1..=3).contains(i) && (1..=3).contains(j) => Some((*i, *j)),
        _ => None,
    }
}

/// A linear combination αA + βB, a transpose, or a product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mex {
    Lin(i64, i64),
    Trans,
    Prod { ab: bool },
}

impl Mex {
    pub fn apply(self, a: &Mx, b: Option<&Mx>) -> Option<Mx> {
        match self {
            Mex::Lin(ka, 0) => mat_scale(a, qi(ka)),
            Mex::Lin(ka, kb) => mat_add(a, b?, qi(ka), qi(kb)),
            Mex::Trans => Some(transpose(a)),
            Mex::Prod { ab: true } => mat_mul(a, b?),
            Mex::Prod { ab: false } => mat_mul(b?, a),
        }
    }

    /// `A + B`, `2A − 3B`, `3A`, `Aᵀ`, `AB`.
    pub fn text(self) -> String {
        let term = |k: i64, m: char| match k {
            1 => m.to_string(),
            -1 => format!("−{m}"),
            k => format!("{}{m}", n(k)),
        };
        match self {
            Mex::Lin(ka, 0) => term(ka, 'A'),
            Mex::Lin(ka, kb) => {
                let sign = if kb < 0 { "−" } else { "+" };
                format!("{} {sign} {}", term(ka, 'A'), term(kb.abs(), 'B'))
            }
            Mex::Trans => "Aᵀ".into(),
            Mex::Prod { ab: true } => "AB".into(),
            Mex::Prod { ab: false } => "BA".into(),
        }
    }
}

fn parse_mex(s: &str) -> Option<Mex> {
    match s {
        "Aᵀ" => return Some(Mex::Trans),
        "AB" => return Some(Mex::Prod { ab: true }),
        "BA" => return Some(Mex::Prod { ab: false }),
        _ => {}
    }
    let coef = |t: &str, m: char| -> Option<i64> {
        let c = t.strip_suffix(m)?;
        match c {
            "" => Some(1),
            "−" => Some(-1),
            _ => int(c),
        }
    };
    if let Some((l, r)) = s.split_once(" + ") {
        return Some(Mex::Lin(coef(l, 'A')?, coef(r, 'B')?));
    }
    if let Some((l, r)) = s.split_once(" − ") {
        return Some(Mex::Lin(coef(l, 'A')?, -coef(r, 'B')?));
    }
    Some(Mex::Lin(coef(s, 'A')?, 0))
}

/// `A = [[…]], B = [[…]]` → the matrices by name.
fn parse_defs(s: &str) -> Option<BTreeMap<char, Mx>> {
    let mut out = BTreeMap::new();
    let mut rest = s.trim();
    while !rest.is_empty() {
        let mut ch = rest.chars();
        let name = ch.next()?;
        let r = ch.as_str().strip_prefix(" = ")?;
        let mut depth = 0;
        let mut end = None;
        for (i, c) in r.char_indices() {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = end?;
        out.insert(name, parse_matrix(&r[..end])?);
        rest = r[end..].trim_start_matches(", ").trim();
    }
    Some(out)
}

// ------------------------------------------------------------------ problems

/// What a counting fact or question is about (inclusion–exclusion).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum W16 {
    /// `A = {…}, B = {…} → A ∪ B = ?` (a set to choose).
    SetOp {
        sets: BTreeMap<char, Set>,
        u: Option<Set>,
        e: Se,
    },
    /// `… → n(A ∪ B) = ?`.
    SetCount {
        sets: BTreeMap<char, Set>,
        u: Option<Set>,
        e: Se,
    },
    /// A Venn region: the figure's counts, the asked region (`"?"`), a given total.
    Region {
        names: Vec<String>,
        counts: BTreeMap<String, i64>,
        asked: String,
        given: Se,
        total: i64,
    },
    /// Inclusion–exclusion facts `n(…) = v` and the asked set.
    Incl {
        facts: BTreeMap<String, i64>,
        asked: String,
    },
    /// Which set is shaded.
    Shaded {
        names: Vec<String>,
        shaded: BTreeSet<String>,
    },
    /// `p = T, q = F: statement`.
    Eval {
        vals: Vec<(char, bool)>,
        f: Lf,
    },
    /// The number of true rows of the truth table.
    Count {
        f: Lf,
    },
    /// `statement ≡ ?`.
    Equiv {
        f: Lf,
    },
    /// An entry `(…)ᵢⱼ`.
    Entry {
        a: Mx,
        b: Option<Mx>,
        e: Mex,
        i: usize,
        j: usize,
    },
    /// A whole matrix.
    Whole {
        a: Mx,
        b: Option<Mx>,
        e: Mex,
    },
    /// The size of AB for A m × n, B p × q.
    Size {
        m: i64,
        n: i64,
        p: i64,
        q: i64,
    },
    Det(Mx),
    /// `A = [[k, b], [c, d]] → k = ?` (not invertible).
    Singular {
        b: i64,
        c: i64,
        d: i64,
    },
    InvEntry {
        a: Mx,
        i: usize,
        j: usize,
    },
    InvWhole(Mx),
    /// `a1x + b1y = c1, a2x + b2y = c2 → x = ?` (or y).
    System {
        eq: [[i64; 3]; 2],
        ask_x: bool,
    },
}

fn int(s: &str) -> Option<i64> {
    let s = s.trim().replace('\u{2212}', "-");
    s.parse().ok()
}

/// `n(A ∩ B) = 5` → (`A ∩ B`, 5); `n((A ∪ B)′) = ?` → (`(A ∪ B)′`, None).
fn fact(s: &str) -> Option<(&str, Option<i64>)> {
    let (l, r) = s.trim().rsplit_once(" = ")?;
    let inner = l.strip_prefix("n(")?.strip_suffix(')')?;
    Some((inner, if r == "?" { None } else { Some(int(r)?) }))
}

/// `2x + y = 5` → [2, 1, 5].
fn equation(s: &str) -> Option<[i64; 3]> {
    let (l, r) = s.split_once(" = ")?;
    let c = int(r)?;
    let l = l.trim();
    let (xpart, ypart, sign) = if let Some((a, b)) = l.split_once(" + ") {
        (a, b, 1)
    } else {
        let (a, b) = l.split_once(" − ")?;
        (a, b, -1)
    };
    let co = |t: &str, v: char| -> Option<i64> {
        let c = t.strip_suffix(v)?;
        match c {
            "" => Some(1),
            "−" => Some(-1),
            _ => int(c),
        }
    };
    Some([co(xpart, 'x')?, sign * co(ypart, 'y')?, c])
}

pub fn parse(key: &str, e: &str, prompt: &str, figure: Option<&Figure>) -> Option<W16> {
    let e = e.trim();
    match key {
        "sets_venn" => parse_sets(e, figure),
        "logic_truth_tables" => {
            if let Some(f) = e.strip_suffix(" ≡ ?") {
                return Some(W16::Equiv { f: parse_lf(f)? });
            }
            if let Some((vals, f)) = e.split_once(": ") {
                let vals: Vec<(char, bool)> = vals
                    .split(", ")
                    .map(|v| {
                        let (l, r) = v.split_once(" = ")?;
                        let c = l.chars().next()?;
                        (l.len() == 1).then_some(())?;
                        Some((
                            c,
                            match r {
                                "T" => true,
                                "F" => false,
                                _ => return None,
                            },
                        ))
                    })
                    .collect::<Option<_>>()?;
                let f = parse_lf(f)?;
                // Every letter of the statement has a value.
                f.vars()
                    .iter()
                    .all(|c| vals.iter().any(|(v, _)| v == c))
                    .then_some(())?;
                return Some(W16::Eval { vals, f });
            }
            prompt.contains("rows").then_some(())?;
            Some(W16::Count { f: parse_lf(e)? })
        }
        _ => parse_matrix_q(key, e),
    }
}

fn parse_sets(e: &str, figure: Option<&Figure>) -> Option<W16> {
    if let Some(Figure::Venn {
        sets,
        regions,
        shaded,
    }) = figure
    {
        if !shaded.is_empty() {
            (e == sets.join(", ")).then_some(())?;
            return Some(W16::Shaded {
                names: sets.clone(),
                shaded: shaded.iter().cloned().collect(),
            });
        }
        let (l, r) = e.split_once(" → ")?;
        let (g, total) = fact(l)?;
        let (a, none) = fact(r)?;
        none.is_none().then_some(())?;
        let asked: Vec<&String> = regions
            .iter()
            .filter(|(_, v)| v.as_str() == "?")
            .map(|(k, _)| k)
            .collect();
        let [asked] = asked.as_slice() else {
            return None;
        };
        let mut counts = BTreeMap::new();
        for (k, v) in regions {
            if v != "?" {
                counts.insert(k.clone(), int(v)?);
            }
        }
        // The asked expression names exactly the "?" region.
        let names = sets.clone();
        let want: BTreeSet<String> = [(*asked).clone()].into();
        (parse_se(a)?.regions(&names)? == want).then_some(())?;
        return Some(W16::Region {
            names,
            counts,
            asked: (*asked).clone(),
            given: parse_se(g)?,
            total: total?,
        });
    }
    let (l, r) = e.split_once(" → ")?;
    if l.starts_with("n(") {
        let mut facts = BTreeMap::new();
        for f in l.split(", ") {
            let (k, v) = fact(f)?;
            facts.insert(parse_se(k)?.text(), v?);
        }
        let (a, none) = fact(r)?;
        none.is_none().then_some(())?;
        return Some(W16::Incl {
            facts,
            asked: parse_se(a)?.text(),
        });
    }
    let mut sets = BTreeMap::new();
    let mut u = None;
    // `U = {…}, A = {…}`: split at `}, `.
    for part in l.split("}, ") {
        let part = if part.ends_with('}') || part.ends_with('∅') {
            part.to_string()
        } else {
            format!("{part}}}")
        };
        let (name, s) = part.split_once(" = ")?;
        let name = name.chars().next()?;
        let set = parse_set(&s.replace("∅}", "∅"))?;
        if name == 'U' {
            u = Some(set);
        } else {
            sets.insert(name, set);
        }
    }
    let asked = r.strip_suffix(" = ?")?;
    if let Some(inner) = asked.strip_prefix("n(").and_then(|x| x.strip_suffix(')')) {
        return Some(W16::SetCount {
            sets,
            u,
            e: parse_se(inner)?,
        });
    }
    Some(W16::SetOp {
        sets,
        u,
        e: parse_se(asked)?,
    })
}

fn parse_matrix_q(key: &str, e: &str) -> Option<W16> {
    let (l, r) = e.split_once(" → ")?;
    let asked = r.strip_suffix(" = ?")?;
    if key == "matrix_multiplication" && l.starts_with("A: ") {
        let dims = |s: &str| -> Option<(i64, i64)> {
            let (a, b) = s.split_once(" × ")?;
            Some((int(a)?, int(b)?))
        };
        let (a, b) = l.split_once(", ")?;
        let (m, n) = dims(a.strip_prefix("A: ")?)?;
        let (p, q) = dims(b.strip_prefix("B: ")?)?;
        (asked == "AB").then_some(())?;
        return Some(W16::Size { m, n, p, q });
    }
    if key == "determinants_systems" && !l.contains('[') {
        let (a, b) = l.split_once(", ")?;
        let ask_x = match asked {
            "x" => true,
            "y" => false,
            _ => return None,
        };
        return Some(W16::System {
            eq: [equation(a)?, equation(b)?],
            ask_x,
        });
    }
    if let Some(rest) = l.strip_prefix("A = [[k, ") {
        (asked == "k" && key == "determinants_systems").then_some(())?;
        let m = parse_matrix(&format!("[[0, {rest}"))?;
        let v = |r: usize, c: usize| -> Option<i64> {
            let x = m.get(r)?.get(c)?;
            (x.den == 1).then_some(x.num as i64)
        };
        return Some(W16::Singular {
            b: v(0, 1)?,
            c: v(1, 0)?,
            d: v(1, 1)?,
        });
    }
    let defs = parse_defs(l)?;
    let a = defs.get(&'A')?.clone();
    let b = defs.get(&'B').cloned();
    if key == "determinants_systems" {
        (b.is_none()).then_some(())?;
        if asked == "det(A)" {
            return Some(W16::Det(a));
        }
        if asked == "A⁻¹" {
            return Some(W16::InvWhole(a));
        }
        let (i, j) = unsub(asked.strip_prefix("(A⁻¹)")?)?;
        return Some(W16::InvEntry { a, i, j });
    }
    if let Some(inner) = asked.strip_prefix('(') {
        let (x, s) = inner.rsplit_once(')')?;
        let (i, j) = unsub(s)?;
        let e = parse_mex(x)?;
        check_mex(key, e)?;
        return Some(W16::Entry { a, b, e, i, j });
    }
    let e = parse_mex(asked)?;
    check_mex(key, e)?;
    Some(W16::Whole { a, b, e })
}

/// Products belong to `matrix_multiplication`, the rest to `matrix_operations`.
fn check_mex(key: &str, e: Mex) -> Option<()> {
    let prod = matches!(e, Mex::Prod { .. });
    (prod == (key == "matrix_multiplication")).then_some(())
}

// ------------------------------------------------------------------ solving

impl W16 {
    fn env(sets: &BTreeMap<char, Set>) -> impl Fn(char) -> Option<Set> + '_ {
        move |c| sets.get(&c).cloned()
    }

    fn universe(sets: &BTreeMap<char, Set>, u: &Option<Set>) -> Set {
        u.clone()
            .unwrap_or_else(|| sets.values().flatten().copied().collect())
    }

    fn set_value(&self) -> Option<Set> {
        match self {
            W16::SetOp { sets, u, e } | W16::SetCount { sets, u, e } => {
                // A complement needs the universal set.
                (u.is_some() || !has_comp(e)).then_some(())?;
                e.eval(&Self::env(sets), &Self::universe(sets, u))
            }
            _ => None,
        }
    }

    /// n(…) from inclusion–exclusion facts.
    fn incl(facts: &BTreeMap<String, i64>, asked: &str) -> Option<i64> {
        let g = |k: &str| facts.get(k).copied();
        let three = g("C").is_some();
        let union = if three {
            g("A")? + g("B")? + g("C")? - g("A ∩ B")? - g("A ∩ C")? - g("B ∩ C")? + g("A ∩ B ∩ C")?
        } else {
            match g("A ∪ B") {
                Some(v) => v,
                None => g("A")? + g("B")? - g("A ∩ B")?,
            }
        };
        Some(match asked {
            "A ∪ B" | "A ∪ B ∪ C" => union,
            "(A ∪ B)′" | "(A ∪ B ∪ C)′" => g("U")? - union,
            "A ∩ B" if !three => g("A")? + g("B")? - union,
            _ => return None,
        })
    }

    fn region_value(&self) -> Option<i64> {
        let W16::Region {
            names,
            counts,
            asked,
            given,
            total,
        } = self
        else {
            return None;
        };
        let rs = given.regions(names)?;
        rs.contains(asked).then_some(())?;
        let mut v = *total;
        for r in rs.iter().filter(|r| *r != asked) {
            v -= counts.get(r)?;
        }
        Some(v)
    }

    fn shaded_answer(names: &[String], shaded: &BTreeSet<String>) -> Option<String> {
        let cat: &[&str] = if names.len() == 3 {
            &SHADED_3
        } else {
            &SHADED_2
        };
        let hits: Vec<&&str> = cat
            .iter()
            .filter(|t| parse_se(t).and_then(|e| e.regions(names)).as_ref() == Some(shaded))
            .collect();
        (hits.len() == 1).then(|| hits[0].to_string())
    }

    fn eval_vals(vals: &[(char, bool)]) -> impl Fn(char) -> bool + '_ {
        move |c| vals.iter().find(|(v, _)| *v == c).is_some_and(|(_, b)| *b)
    }

    fn count(f: &Lf, sem: Sem) -> i64 {
        f.column(&f.vars(), sem).iter().filter(|b| **b).count() as i64
    }

    /// The equivalent statement the answer is written as (by the shape of the left side).
    fn equivalent(f: &Lf) -> Option<Lf> {
        Some(match f {
            Lf::Not(x) => match &**x {
                Lf::Bin(Op::And, a, b) => {
                    Lf::bin(Op::Or, Lf::not((**a).clone()), Lf::not((**b).clone()))
                }
                Lf::Bin(Op::Or, a, b) => {
                    Lf::bin(Op::And, Lf::not((**a).clone()), Lf::not((**b).clone()))
                }
                Lf::Bin(Op::Imp, a, b) => Lf::bin(Op::And, (**a).clone(), Lf::not((**b).clone())),
                _ => return None,
            },
            Lf::Bin(Op::Imp, a, b) => {
                Lf::bin(Op::Imp, Lf::not((**b).clone()), Lf::not((**a).clone()))
            }
            Lf::Bin(Op::Iff, a, b) => Lf::bin(
                Op::And,
                Lf::bin(Op::Imp, (**a).clone(), (**b).clone()),
                Lf::bin(Op::Imp, (**b).clone(), (**a).clone()),
            ),
            _ => return None,
        })
    }

    fn system(eq: &[[i64; 3]; 2]) -> Option<(Q, Q, Q)> {
        let [[a1, b1, c1], [a2, b2, c2]] = *eq;
        let d = a1 * b2 - b1 * a2;
        (d != 0).then_some(())?;
        Some((qi(d), qi(c1 * b2 - b1 * c2), qi(a1 * c2 - c1 * a2)))
    }

    fn value(&self) -> Option<Q> {
        Some(match self {
            W16::SetCount { .. } => qi(self.set_value()?.len() as i64),
            W16::Region { .. } => qi(self.region_value()?),
            W16::Incl { facts, asked } => qi(Self::incl(facts, asked)?),
            W16::Count { f } => qi(Self::count(f, Sem::default())),
            W16::Entry { a, b, e, i, j } => *e.apply(a, b.as_ref())?.get(i - 1)?.get(j - 1)?,
            W16::Det(a) => det(a)?,
            W16::Singular { b, c, d } => eval::div(qi(b * c), qi(*d))?,
            W16::InvEntry { a, i, j } => *inverse(a)?.get(i - 1)?.get(j - 1)?,
            W16::System { eq, ask_x } => {
                let (d, dx, dy) = Self::system(eq)?;
                eval::div(if *ask_x { dx } else { dy }, d)?
            }
            _ => return None,
        })
    }

    /// No tolerance: every answer is exact.
    pub fn tolerance(&self) -> Option<Ratio> {
        None
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        Some(match self {
            W16::SetOp { .. } => Ans::Text(set_text(&self.set_value()?)),
            W16::Shaded { names, shaded } => Ans::Text(Self::shaded_answer(names, shaded)?),
            W16::Eval { vals, f } => {
                Ans::Text(tf(f.eval(&Self::eval_vals(vals), Sem::default())).to_string())
            }
            W16::Equiv { f } => Ans::Text(Self::equivalent(f)?.text()),
            W16::Whole { a, b, e } => Ans::Text(matrix_str(&e.apply(a, b.as_ref())?)),
            W16::InvWhole(a) => Ans::Text(matrix_str(&inverse(a)?)),
            W16::Size { m, n, p, q } => Ans::Text(if n == p {
                format!("{m} × {q}")
            } else {
                "not_defined".into()
            }),
            other => Ans::Num(other.value()?),
        })
    }
}

fn has_comp(e: &Se) -> bool {
    match e {
        Se::S(_) => false,
        Se::Comp(_) => true,
        Se::Bin(_, a, b) => has_comp(a) || has_comp(b),
    }
}

// ------------------------------------------------------------------ heuristics

fn swapped_msg(right: &str) -> L10n {
    l5!(
        "∪ (union) keeps the elements in either set, ∩ (intersection) only those in both: you swapped them. The answer is {right}.",
        "∪ (unión) reúne los elementos de cualquiera de los dos conjuntos, ∩ (intersección) solo los que están en los dos: los has cambiado. La respuesta es {right}.",
        "∪ (bildura) bi multzoetako edozeinetan dauden elementuak dira, ∩ (ebakidura) bietan daudenak bakarrik: alderantziz hartu dituzu. Erantzuna {right} da.",
        "∪ (unió) reuneix els elements de qualsevol dels dos conjunts, ∩ (intersecció) només els que són als dos: els has canviat. La resposta és {right}.",
        "∪ (unión) reúne os elementos de calquera dos dous conxuntos, ∩ (intersección) só os que están nos dous: cambiáchelos. A resposta é {right}.",
    )
}

/// `x` as an operand of ∖ (bracketed when it is itself an operation).
fn se_operand(x: &Se) -> String {
    match x {
        Se::Bin(..) => format!("({})", x.text()),
        _ => x.text(),
    }
}

/// The reversed-difference message with the asked operands (`x ∖ y` asked, `y ∖ x` worked out).
fn diff_msg(x: &Se, y: &Se, right: &str) -> L10n {
    let (x, y) = (se_operand(x), se_operand(y));
    l5!(
        "{x} ∖ {y} keeps the elements of {x} that are not in {y}; you worked out {y} ∖ {x}. The answer is {right}.",
        "{x} ∖ {y} son los elementos de {x} que no están en {y}; has calculado {y} ∖ {x}. La respuesta es {right}.",
        "{x} ∖ {y} {y}-n ez dauden {x}-ren elementuak dira; {y} ∖ {x} kalkulatu duzu. Erantzuna {right} da.",
        "{x} ∖ {y} són els elements de {x} que no són a {y}; has calculat {y} ∖ {x}. La resposta és {right}.",
        "{x} ∖ {y} son os elementos de {x} que non están en {y}; calculaches {y} ∖ {x}. A resposta é {right}.",
    )
}

fn comp_msg(right: &str) -> L10n {
    l5!(
        "The ′ asks for the complement: everything in U that is not in the set. The answer is {right}.",
        "La ′ pide el complementario: todo lo que está en U y no está en el conjunto. La respuesta es {right}.",
        "′ ikurrak osagarria eskatzen du: U-n dagoen eta multzoan ez dagoen guztia. Erantzuna {right} da.",
        "La ′ demana el complementari: tot el que és a U i no és al conjunt. La resposta és {right}.",
        "A ′ pide o complementario: todo o que está en U e non está no conxunto. A resposta é {right}.",
    )
}

fn morgan_sets_msg(right: &str) -> L10n {
    l5!(
        "When the complement goes inside the bracket, ∪ becomes ∩ and ∩ becomes ∪ (De Morgan’s laws). The answer is {right}.",
        "Cuando el complementario entra en el paréntesis, ∪ pasa a ∩ y ∩ pasa a ∪ (leyes de De Morgan). La respuesta es {right}.",
        "Osagarria parentesiaren barrura sartzen denean, ∪ ∩ bihurtzen da eta ∩ ∪ (De Morganen legeak). Erantzuna {right} da.",
        "Quan el complementari entra al parèntesi, ∪ passa a ∩ i ∩ passa a ∪ (lleis de De Morgan). La resposta és {right}.",
        "Cando o complementario entra na paréntese, ∪ pasa a ∩ e ∩ pasa a ∪ (leis de De Morgan). A resposta é {right}.",
    )
}

fn double_msg(right: &str) -> L10n {
    l5!(
        "The elements in both sets were counted twice: subtract the overlap, n(A ∪ B) = n(A) + n(B) − n(A ∩ B). The answer is {right}.",
        "Los elementos que están en los dos conjuntos se han contado dos veces: resta la intersección, n(A ∪ B) = n(A) + n(B) − n(A ∩ B). La respuesta es {right}.",
        "Bi multzoetan dauden elementuak bi aldiz zenbatu dira: kendu ebakidura, n(A ∪ B) = n(A) + n(B) − n(A ∩ B). Erantzuna {right} da.",
        "Els elements que són als dos conjunts s’han comptat dues vegades: resta la intersecció, n(A ∪ B) = n(A) + n(B) − n(A ∩ B). La resposta és {right}.",
        "Os elementos que están nos dous conxuntos contáronse dúas veces: resta a intersección, n(A ∪ B) = n(A) + n(B) − n(A ∩ B). A resposta é {right}.",
    )
}

fn triple_msg(right: &str) -> L10n {
    l5!(
        "With three sets the middle region is subtracted three times and added three times, so add n(A ∩ B ∩ C) back once: n(A ∪ B ∪ C) = n(A) + n(B) + n(C) − n(A ∩ B) − n(A ∩ C) − n(B ∩ C) + n(A ∩ B ∩ C). The answer is {right}.",
        "Con tres conjuntos la región central se suma tres veces y se resta tres veces, así que hay que volver a sumar n(A ∩ B ∩ C): n(A ∪ B ∪ C) = n(A) + n(B) + n(C) − n(A ∩ B) − n(A ∩ C) − n(B ∩ C) + n(A ∩ B ∩ C). La respuesta es {right}.",
        "Hiru multzorekin erdiko eskualdea hiru aldiz batzen eta hiru aldiz kentzen da; beraz, n(A ∩ B ∩ C) berriro batu behar da: n(A ∪ B ∪ C) = n(A) + n(B) + n(C) − n(A ∩ B) − n(A ∩ C) − n(B ∩ C) + n(A ∩ B ∩ C). Erantzuna {right} da.",
        "Amb tres conjunts la regió central se suma tres vegades i es resta tres vegades, així que cal tornar a sumar n(A ∩ B ∩ C): n(A ∪ B ∪ C) = n(A) + n(B) + n(C) − n(A ∩ B) − n(A ∩ C) − n(B ∩ C) + n(A ∩ B ∩ C). La resposta és {right}.",
        "Con tres conxuntos a rexión central súmase tres veces e réstase tres veces, así que hai que volver sumar n(A ∩ B ∩ C): n(A ∪ B ∪ C) = n(A) + n(B) + n(C) − n(A ∩ B) − n(A ∩ C) − n(B ∩ C) + n(A ∩ B ∩ C). A resposta é {right}.",
    )
}

fn neither_msg(right: &str) -> L10n {
    l5!(
        "Inside the circles and outside them are different regions: n(outside) = n(U) − n(inside the circles). The answer is {right}.",
        "Dentro de los círculos y fuera de ellos son regiones distintas: n(fuera) = n(U) − n(dentro de los círculos). La respuesta es {right}.",
        "Zirkuluen barrua eta kanpoa eskualde desberdinak dira: n(kanpoan) = n(U) − n(zirkuluen barruan). Erantzuna {right} da.",
        "Dins dels cercles i fora d’ells són regions diferents: n(fora) = n(U) − n(dins dels cercles). La resposta és {right}.",
        "Dentro dos círculos e fóra deles son rexións distintas: n(fóra) = n(U) − n(dentro dos círculos). A resposta é {right}.",
    )
}

fn region_msg(right: &str) -> L10n {
    l5!(
        "The total given covers several regions of the diagram: subtract every other region inside it to leave only the one with “?”. The answer is {right}.",
        "El total dado abarca varias regiones del diagrama: resta todas las demás regiones que contiene para que quede solo la de “?”. La respuesta es {right}.",
        "Emandako guztizkoak diagramaren hainbat eskualde hartzen ditu: kendu barruko beste eskualde guztiak, “?” duena bakarrik gera dadin. Erantzuna {right} da.",
        "El total donat abasta diverses regions del diagrama: resta totes les altres regions que conté perquè només quedi la de “?”. La resposta és {right}.",
        "O total dado abrangue varias rexións do diagrama: resta todas as demais rexións que contén para que quede só a de “?”. A resposta é {right}.",
    )
}

/// A message with the right truth value in each language's letters.
fn tv_msg(code: &str, right: bool, f: &Lf) -> L10n {
    let [e, s, b, c, g] = letters(right);
    let (en, es, eu, ca, gl) = match code {
        "implication_false_antecedent" => (
            "p → q is false only when p is true and q is false; when p is false the implication is true.",
            "p → q solo es falso cuando p es verdadero y q es falso; si p es falso, la implicación es verdadera.",
            "p → q faltsua da p egia eta q faltsua direnean bakarrik; p faltsua bada, inplikazioa egia da.",
            "p → q només és fals quan p és vertader i q és fals; si p és fals, la implicació és vertadera.",
            "p → q só é falso cando p é verdadeiro e q é falso; se p é falso, a implicación é verdadeira.",
        ),
        "or_as_exclusive" => (
            "p ∨ q is true when at least one of them is true, also when both are.",
            "p ∨ q es verdadero cuando al menos uno de los dos lo es, también cuando lo son los dos.",
            "p ∨ q egia da gutxienez bat egia denean, baita biak egia direnean ere.",
            "p ∨ q és vertader quan almenys un dels dos ho és, també quan ho són tots dos.",
            "p ∨ q é verdadeiro cando polo menos un dos dous o é, tamén cando o son os dous.",
        ),
        "negation_ignored" => (
            "Each ¬ turns a value round (true becomes false and false becomes true); it cannot be skipped.",
            "Cada ¬ cambia el valor (verdadero pasa a falso y falso a verdadero); no se puede saltar.",
            "¬ bakoitzak balioa aldatzen du (egia faltsu bihurtzen da eta faltsua egia); ezin da saltatu.",
            "Cada ¬ canvia el valor (vertader passa a fals i fals a vertader); no es pot saltar.",
            "Cada ¬ cambia o valor (verdadeiro pasa a falso e falso a verdadeiro); non se pode saltar.",
        ),
        _ => (
            "p ↔ q is true when both have the same value (both true or both false), not like p → q.",
            "p ↔ q es verdadero cuando los dos tienen el mismo valor (los dos verdaderos o los dos falsos), no como p → q.",
            "p ↔ q egia da biek balio bera dutenean (biak egia edo biak faltsu), ez p → q bezala.",
            "p ↔ q és vertader quan tots dos tenen el mateix valor (tots dos vertaders o tots dos falsos), no com p → q.",
            "p ↔ q é verdadeiro cando os dous teñen o mesmo valor (os dous verdadeiros ou os dous falsos), non como p → q.",
        ),
    };
    let op = match code {
        "implication_false_antecedent" => Op::Imp,
        "or_as_exclusive" => Op::Or,
        "negation_ignored" => Op::And,
        _ => Op::Iff,
    };
    // The question's own operands instead of the generic p and q.
    let (x, y) = first_operands(f, op).unwrap_or(("p".into(), "q".into()));
    let w = |t: &str| use_letters(t, &x, &y);
    L10n::new(
        format!("{} The answer is {e}.", w(en)),
        format!("{} La respuesta es {s}.", w(es)),
        format!("{} Erantzuna {b} da.", w(eu)),
        format!("{} La resposta és {c}.", w(ca)),
        format!("{} A resposta é {g}.", w(gl)),
    )
}

/// The operands of the first `op` in `f` (bracketed when not a single letter or negated letter).
fn first_operands(f: &Lf, op: Op) -> Option<(String, String)> {
    let wrap = |x: &Lf| match x {
        Lf::Bin(..) => format!("({})", x.text()),
        _ => x.text(),
    };
    match f {
        Lf::V(_) => None,
        Lf::Not(x) => first_operands(x, op),
        Lf::Bin(o, a, b) => {
            if *o == op {
                Some((wrap(a), wrap(b)))
            } else {
                first_operands(a, op).or_else(|| first_operands(b, op))
            }
        }
    }
}

/// Replace the stand-alone letters `p` and `q` of a generic explanation by `x` and `y`
/// (a letter inside a word is left alone).
pub fn use_letters(text: &str, x: &str, y: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &c) in cs.iter().enumerate() {
        let alone = (i == 0 || !cs[i - 1].is_alphabetic())
            && cs.get(i + 1).is_none_or(|n| !n.is_alphabetic());
        match c {
            'p' if alone => out.push_str(x),
            'q' if alone => out.push_str(y),
            _ => out.push(c),
        }
    }
    out
}

/// The same rule as [`tv_msg`] for a count of true rows.
fn count_msg(code: &str, right: i64, f: &Lf) -> L10n {
    let base = tv_msg(code, true, f);
    let cut = |s: &str| {
        s.rsplit_once(". ")
            .map(|x| x.0.to_string())
            .unwrap_or_default()
    };
    L10n::new(
        format!("{}. It is true in {right} rows.", cut(&base.en)),
        format!("{}. Es verdadero en {right} filas.", cut(&base.es)),
        format!("{}. {right} errenkadatan da egia.", cut(&base.eu)),
        format!("{}. És vertader en {right} files.", cut(&base.ca)),
        format!("{}. É verdadeiro en {right} filas.", cut(&base.gl)),
    )
}

/// The slips a statement allows: (code, semantics).
fn slips(f: &Lf) -> Vec<(&'static str, Sem)> {
    let mut out = Vec::new();
    if f.has(Op::Imp) {
        out.push((
            "implication_false_antecedent",
            Sem {
                imp_and: true,
                ..Sem::default()
            },
        ));
    }
    if f.has(Op::Or) {
        out.push((
            "or_as_exclusive",
            Sem {
                or_xor: true,
                ..Sem::default()
            },
        ));
    }
    if f.has(Op::Iff) {
        out.push((
            "biconditional_as_implication",
            Sem {
                iff_imp: true,
                ..Sem::default()
            },
        ));
    }
    if f.has_not() {
        out.push((
            "negation_ignored",
            Sem {
                no_not: true,
                ..Sem::default()
            },
        ));
    }
    out
}

fn sets_cands(p: &W16, out: &mut Vec<Cand>) -> Option<()> {
    match p {
        W16::SetOp { sets, u, e } | W16::SetCount { sets, u, e } => {
            let count = matches!(p, W16::SetCount { .. });
            let uni = W16::universe(sets, u);
            let env = W16::env(sets);
            let val = |x: &Se| x.eval(&env, &uni);
            let right_set = val(e)?;
            let right = if count {
                right_set.len().to_string()
            } else {
                set_text(&right_set)
            };
            let push = |out: &mut Vec<Cand>, code: &'static str, s: Set, msg: L10n| {
                if count {
                    out.push(Cand::int(code, s.len() as i64, msg));
                } else {
                    out.push(Cand::text(code, set_text(&s), msg));
                }
            };
            if let Se::Bin(SOp::Diff, a, b) = e {
                push(
                    out,
                    "difference_reversed",
                    val(&Se::bin(SOp::Diff, (**b).clone(), (**a).clone()))?,
                    diff_msg(a, b, &right),
                );
            }
            if let Se::Comp(x) = e {
                push(out, "complement_not_taken", val(x)?, comp_msg(&right));
                if let Se::Bin(op @ (SOp::Union | SOp::Inter), a, b) = &**x {
                    let same = Se::bin(*op, Se::comp((**a).clone()), Se::comp((**b).clone()));
                    push(
                        out,
                        "de_morgan_not_flipped",
                        val(&same)?,
                        morgan_sets_msg(&right),
                    );
                }
            }
            if e.has(SOp::Union) || e.has(SOp::Inter) {
                push(
                    out,
                    "union_intersection_swapped",
                    val(&e.swapped())?,
                    swapped_msg(&right),
                );
            }
            if count {
                if let Se::Bin(SOp::Union, a, b) = e {
                    let v = val(a)?.len() + val(b)?.len();
                    out.push(Cand::int(
                        "overlap_double_counted",
                        v as i64,
                        double_msg(&right),
                    ));
                }
            }
        }
        W16::Region {
            names,
            counts,
            asked,
            given,
            total,
        } => {
            let right = p.region_value()?;
            let rs = given.regions(names)?;
            let others: Vec<i64> = rs
                .iter()
                .filter(|r| *r != asked)
                .map(|r| counts.get(r).copied())
                .collect::<Option<_>>()?;
            let msg = region_msg(&n(right));
            out.push(Cand::int("region_not_subtracted", *total, msg.clone()));
            for o in &others {
                out.push(Cand::int("region_not_subtracted", right + o, msg.clone()));
            }
            if *given == Se::s('U') {
                out.push(Cand::int(
                    "neither_confused",
                    total - right,
                    neither_msg(&n(right)),
                ));
            }
        }
        W16::Incl { facts, asked } => {
            let right = W16::incl(facts, asked)?;
            let s = n(right);
            let g = |k: &str| facts.get(k).copied();
            let three = g("C").is_some();
            let singles = g("A")? + g("B")? + g("C").unwrap_or(0);
            let union = W16::incl(facts, if three { "A ∪ B ∪ C" } else { "A ∪ B" })?;
            match asked.as_str() {
                "A ∪ B" | "A ∪ B ∪ C" => {
                    if !facts.contains_key("A ∪ B") {
                        out.push(Cand::int("overlap_double_counted", singles, double_msg(&s)));
                    }
                    if three {
                        let abc = g("A ∩ B ∩ C")?;
                        for v in [union - abc, union - 2 * abc] {
                            out.push(Cand::int("triple_overlap_missed", v, triple_msg(&s)));
                        }
                    }
                }
                "(A ∪ B)′" | "(A ∪ B ∪ C)′" => {
                    out.push(Cand::int("neither_confused", union, neither_msg(&s)));
                    out.push(Cand::int(
                        "overlap_double_counted",
                        g("U")? - singles,
                        double_msg(&s),
                    ));
                    if three {
                        let abc = g("A ∩ B ∩ C")?;
                        out.push(Cand::int(
                            "triple_overlap_missed",
                            g("U")? - (union - abc),
                            triple_msg(&s),
                        ));
                    }
                }
                _ => {}
            }
        }
        W16::Shaded { names, shaded } => {
            let right = W16::shaded_answer(names, shaded)?;
            let e = parse_se(&right)?;
            if e.has(SOp::Union) || e.has(SOp::Inter) {
                out.push(Cand::text(
                    "union_intersection_swapped",
                    e.swapped().text(),
                    swapped_msg(&right),
                ));
            }
            if let Se::Bin(SOp::Diff, a, b) = &e {
                out.push(Cand::text(
                    "difference_reversed",
                    Se::bin(SOp::Diff, (**b).clone(), (**a).clone()).text(),
                    diff_msg(a, b, &right),
                ));
            }
            if let Se::Comp(x) = &e {
                out.push(Cand::text(
                    "complement_not_taken",
                    x.text(),
                    comp_msg(&right),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

fn logic_cands(p: &W16, out: &mut Vec<Cand>) -> Option<()> {
    match p {
        W16::Eval { vals, f } => {
            let right = f.eval(&W16::eval_vals(vals), Sem::default());
            for (code, sem) in slips(f) {
                let v = f.eval(&W16::eval_vals(vals), sem);
                out.push(Cand::text(code, tf(v), tv_msg(code, right, f)));
            }
        }
        W16::Count { f } => {
            let right = W16::count(f, Sem::default());
            for (code, sem) in slips(f) {
                out.push(Cand::int(
                    code,
                    W16::count(f, sem),
                    count_msg(code, right, f),
                ));
            }
        }
        W16::Equiv { f } => {
            let right = W16::equivalent(f)?.text();
            match f {
                Lf::Not(x) => {
                    if let Lf::Bin(op @ (Op::And | Op::Or), a, b) = &**x {
                        let same = Lf::bin(*op, Lf::not((**a).clone()), Lf::not((**b).clone()));
                        out.push(Cand::text(
                            "de_morgan_not_flipped",
                            same.text(),
                            l5!(
                                "When ¬ goes inside the bracket, ∧ becomes ∨ and ∨ becomes ∧ (De Morgan’s laws): {right}.",
                                "Cuando ¬ entra en el paréntesis, ∧ pasa a ∨ y ∨ pasa a ∧ (leyes de De Morgan): {right}.",
                                "¬ parentesiaren barrura sartzen denean, ∧ ∨ bihurtzen da eta ∨ ∧ (De Morganen legeak): {right}.",
                                "Quan ¬ entra al parèntesi, ∧ passa a ∨ i ∨ passa a ∧ (lleis de De Morgan): {right}.",
                                "Cando ¬ entra na paréntese, ∧ pasa a ∨ e ∨ pasa a ∧ (leis de De Morgan): {right}.",
                            ),
                        ));
                        out.push(Cand::text(
                            "negation_ignored",
                            Lf::bin(*op, (**a).clone(), (**b).clone()).text(),
                            l5!(
                                "The ¬ in front of the bracket cannot be dropped: it changes the whole statement. The equivalent statement is {right}.",
                                "El ¬ delante del paréntesis no se puede quitar: cambia todo el enunciado. El enunciado equivalente es {right}.",
                                "Parentesiaren aurreko ¬ ezin da kendu: enuntziatu osoa aldatzen du. Enuntziatu baliokidea {right} da.",
                                "El ¬ davant del parèntesi no es pot treure: canvia tot l’enunciat. L’enunciat equivalent és {right}.",
                                "O ¬ diante da paréntese non se pode quitar: cambia todo o enunciado. O enunciado equivalente é {right}.",
                            ),
                        ));
                    }
                }
                Lf::Bin(Op::Imp, a, b) => {
                    out.push(Cand::text(
                        "converse_confused",
                        Lf::bin(Op::Imp, (**b).clone(), (**a).clone()).text(),
                        l5!(
                            "Swapping the two sides of → (the converse) gives a different statement. Only the contrapositive is equivalent: {right}.",
                            "Intercambiar los dos lados de → (el recíproco) da otro enunciado. Solo el contrarrecíproco es equivalente: {right}.",
                            "→-ren bi aldeak trukatzeak (elkarrekikoa) beste enuntziatu bat ematen du. Kontrako elkarrekikoa bakarrik da baliokidea: {right}.",
                            "Intercanviar els dos costats de → (el recíproc) dona un altre enunciat. Només el contrarecíproc és equivalent: {right}.",
                            "Intercambiar os dous lados de → (o recíproco) dá outro enunciado. Só o contrarrecíproco é equivalente: {right}.",
                        ),
                    ));
                    out.push(Cand::text(
                        "inverse_confused",
                        Lf::bin(Op::Imp, Lf::not((**a).clone()), Lf::not((**b).clone())).text(),
                        l5!(
                            "Negating both sides without swapping them (the inverse) gives a different statement. Negate and swap (the contrapositive): {right}.",
                            "Negar los dos lados sin intercambiarlos (el contrario) da otro enunciado. Niega e intercambia (el contrarrecíproco): {right}.",
                            "Bi aldeak ukatzeak trukatu gabe (kontrakoa) beste enuntziatu bat ematen du. Ukatu eta trukatu (kontrako elkarrekikoa): {right}.",
                            "Negar els dos costats sense intercanviar-los (el contrari) dona un altre enunciat. Nega i intercanvia (el contrarecíproc): {right}.",
                            "Negar os dous lados sen intercambialos (o contrario) dá outro enunciado. Nega e intercambia (o contrarrecíproco): {right}.",
                        ),
                    ));
                }
                Lf::Bin(Op::Iff, a, b) => {
                    out.push(Cand::text(
                        "biconditional_as_implication",
                        Lf::bin(Op::Imp, (**a).clone(), (**b).clone()).text(),
                        l5!(
                            "↔ works in both directions: it is (p → q) ∧ (q → p), not only p → q. The equivalent statement is {right}.",
                            "↔ funciona en los dos sentidos: es (p → q) ∧ (q → p), no solo p → q. El enunciado equivalente es {right}.",
                            "↔ bi noranzkoetan doa: (p → q) ∧ (q → p) da, ez p → q bakarrik. Enuntziatu baliokidea {right} da.",
                            "↔ funciona en els dos sentits: és (p → q) ∧ (q → p), no només p → q. L’enunciat equivalent és {right}.",
                            "↔ funciona nos dous sentidos: é (p → q) ∧ (q → p), non só p → q. O enunciado equivalente é {right}.",
                        ),
                    ));
                }
                _ => {}
            }
        }
        _ => {}
    }
    Some(())
}

/// A matrix answer candidate: whole matrices as their canonical text, entries as numbers.
fn mat_cand(
    out: &mut Vec<Cand>,
    code: &'static str,
    m: Option<Mx>,
    at: Option<(usize, usize)>,
    msg: L10n,
) {
    let Some(m) = m else { return };
    match at {
        Some((i, j)) => {
            if let Some(v) = m.get(i - 1).and_then(|r| r.get(j - 1)) {
                out.push(Cand::num(code, *v, msg));
            }
        }
        None => out.push(Cand::text(code, matrix_str(&m), msg)),
    }
}

fn shown(v: &Option<Mx>, at: Option<(usize, usize)>) -> String {
    match (v, at) {
        (Some(m), Some((i, j))) => m
            .get(i - 1)
            .and_then(|r| r.get(j - 1))
            .map(|x| rs(*x))
            .unwrap_or_default(),
        (Some(m), None) => mat_text(m),
        _ => String::new(),
    }
}

fn matrix_cands(p: &W16, out: &mut Vec<Cand>) -> Option<()> {
    let (a, b, e, at) = match p {
        W16::Entry { a, b, e, i, j } => (a, b.as_ref(), *e, Some((*i, *j))),
        W16::Whole { a, b, e } => (a, b.as_ref(), *e, None),
        _ => return Some(()),
    };
    let right_m = e.apply(a, b);
    let s = shown(&right_m, at);
    let swapped_at = at.map(|(i, j)| (j, i));
    match e {
        Mex::Lin(ka, kb) => {
            if kb < 0 {
                mat_cand(
                    out,
                    "subtraction_reversed",
                    Mex::Lin(-ka, -kb).apply(a, b),
                    at,
                    l5!(
                        "The order of a subtraction matters: take the second matrix away from the first, entry by entry. The answer is {s}.",
                        "El orden de la resta importa: resta la segunda matriz de la primera, entrada a entrada. La respuesta es {s}.",
                        "Kenketaren ordenak garrantzia du: kendu bigarren matrizea lehenengotik, elementuz elementu. Erantzuna {s} da.",
                        "L’ordre de la resta importa: resta la segona matriu de la primera, element a element. La resposta és {s}.",
                        "A orde da resta importa: resta a segunda matriz da primeira, elemento a elemento. A resposta é {s}.",
                    ),
                );
            }
            if kb == 0 && ka != 1 {
                let added: Mx = a
                    .iter()
                    .map(|r| {
                        r.iter()
                            .map(|v| eval::add(*v, qi(ka)).unwrap_or(*v))
                            .collect()
                    })
                    .collect();
                let k = n(ka);
                mat_cand(
                    out,
                    "scalar_added",
                    Some(added),
                    at,
                    l5!(
                        "{k}A means {k} × every entry, not {k} added to it. The answer is {s}.",
                        "{k}A significa {k} × cada entrada, no sumarle {k}. La respuesta es {s}.",
                        "{k}A elementu bakoitza bider {k} da, ez {k} batzea. Erantzuna {s} da.",
                        "{k}A vol dir {k} × cada element, no sumar-hi {k}. La resposta és {s}.",
                        "{k}A significa {k} × cada elemento, non sumarlle {k}. A resposta é {s}.",
                    ),
                );
            }
            if kb != 0 && (ka.abs() != 1 || kb.abs() != 1) {
                let msg = l5!(
                    "Each number in front multiplies every entry of its matrix: do not forget one. The answer is {s}.",
                    "Cada número de delante multiplica todas las entradas de su matriz: no te olvides de ninguno. La respuesta es {s}.",
                    "Aurreko zenbaki bakoitzak bere matrizearen elementu guztiak biderkatzen ditu: ez ahaztu bat ere. Erantzuna {s} da.",
                    "Cada nombre del davant multiplica tots els elements de la seva matriu: no te n’oblidis de cap. La resposta és {s}.",
                    "Cada número de diante multiplica todos os elementos da súa matriz: non esquezas ningún. A resposta é {s}.",
                );
                if ka.abs() != 1 {
                    mat_cand(
                        out,
                        "scalar_missed",
                        Mex::Lin(ka.signum(), kb).apply(a, b),
                        at,
                        msg.clone(),
                    );
                }
                if kb.abs() != 1 {
                    mat_cand(
                        out,
                        "scalar_missed",
                        Mex::Lin(ka, kb.signum()).apply(a, b),
                        at,
                        msg,
                    );
                }
            }
        }
        Mex::Trans => {
            let kept = if at.is_some() || (a.len() == a[0].len()) {
                Some(a.clone())
            } else {
                None
            };
            mat_cand(
                out,
                "transpose_index_kept",
                kept,
                at,
                l5!(
                    "In Aᵀ the rows of A become columns: the entry in row i, column j of Aᵀ is the entry in row j, column i of A. The answer is {s}.",
                    "En Aᵀ las filas de A pasan a ser columnas: la entrada de la fila i, columna j de Aᵀ es la de la fila j, columna i de A. La respuesta es {s}.",
                    "Aᵀ-n A-ren errenkadak zutabe bihurtzen dira: Aᵀ-ren i errenkadako eta j zutabeko elementua A-ren j errenkadako eta i zutabekoa da. Erantzuna {s} da.",
                    "A Aᵀ les files d’A passen a ser columnes: l’element de la fila i, columna j d’Aᵀ és el de la fila j, columna i d’A. La resposta és {s}.",
                    "En Aᵀ as filas de A pasan a ser columnas: o elemento da fila i, columna j de Aᵀ é o da fila j, columna i de A. A resposta é {s}.",
                ),
            );
            return Some(());
        }
        Mex::Prod { ab } => {
            let (x, y) = if ab { (a, b?) } else { (b?, a) };
            mat_cand(
                out,
                "entrywise_product",
                entrywise(x, y),
                at,
                l5!(
                    "A matrix product is not entry by entry: each entry is a row of the first matrix times a column of the second (multiply in pairs and add). The answer is {s}.",
                    "El producto de matrices no es entrada a entrada: cada entrada es una fila de la primera matriz por una columna de la segunda (multiplica por parejas y suma). La respuesta es {s}.",
                    "Matrizeen biderkadura ez da elementuz elementu: elementu bakoitza lehenengo matrizearen errenkada bat bider bigarrenaren zutabe bat da (biderkatu binaka eta batu). Erantzuna {s} da.",
                    "El producte de matrius no és element a element: cada element és una fila de la primera matriu per una columna de la segona (multiplica per parelles i suma). La resposta és {s}.",
                    "O produto de matrices non é elemento a elemento: cada elemento é unha fila da primeira matriz por unha columna da segunda (multiplica por parellas e suma). A resposta é {s}.",
                ),
            );
            let other = if ab { "BA" } else { "AB" };
            let asked = match (at, ab) {
                (Some((i, j)), true) => format!("(AB){}", subscript(i, j)),
                (Some((i, j)), false) => format!("(BA){}", subscript(i, j)),
                (None, true) => "AB".to_string(),
                (None, false) => "BA".to_string(),
            };
            mat_cand(
                out,
                "factors_commuted",
                mat_mul(y, x),
                at,
                l5!(
                    "That is {other}: matrix products do not commute, the order matters. {asked} = {s}.",
                    "Eso es {other}: el producto de matrices no es conmutativo, el orden importa. {asked} = {s}.",
                    "Hori {other} da: matrizeen biderkadura ez da trukakorra, ordenak garrantzia du. {asked} = {s}.",
                    "Això és {other}: el producte de matrius no és commutatiu, l’ordre importa. {asked} = {s}.",
                    "Iso é {other}: o produto de matrices non é conmutativo, a orde importa. {asked} = {s}.",
                ),
            );
            mat_cand(
                out,
                "row_times_row",
                row_row(x, y),
                at,
                l5!(
                    "Multiply a row of the first matrix by a column of the second, not by a row. The answer is {s}.",
                    "Multiplica una fila de la primera matriz por una columna de la segunda, no por una fila. La respuesta es {s}.",
                    "Biderkatu lehenengo matrizearen errenkada bat bigarrenaren zutabe batez, ez errenkada batez. Erantzuna {s} da.",
                    "Multiplica una fila de la primera matriu per una columna de la segona, no per una fila. La resposta és {s}.",
                    "Multiplica unha fila da primeira matriz por unha columna da segunda, non por unha fila. A resposta é {s}.",
                ),
            );
        }
    }
    let swap_msg = l5!(
        "Row first, then column: the entry in row i, column j. You read row and column the other way round. The answer is {s}.",
        "Primero la fila y después la columna: la entrada de la fila i, columna j. Has leído fila y columna al revés. La respuesta es {s}.",
        "Lehenik errenkada eta gero zutabea: i errenkadako eta j zutabeko elementua. Errenkada eta zutabea alderantziz irakurri dituzu. Erantzuna {s} da.",
        "Primer la fila i després la columna: l’element de la fila i, columna j. Has llegit fila i columna al revés. La resposta és {s}.",
        "Primeiro a fila e despois a columna: o elemento da fila i, columna j. Liches fila e columna ao revés. A resposta é {s}.",
    );
    match at {
        Some(_) => mat_cand(out, "entry_indices_swapped", right_m, swapped_at, swap_msg),
        None => {
            if let Some(m) = &right_m {
                if m.len() == m[0].len() {
                    mat_cand(
                        out,
                        "entry_indices_swapped",
                        Some(transpose(m)),
                        None,
                        swap_msg,
                    );
                }
            }
        }
    }
    Some(())
}

fn det2_msgs(right: &str) -> (L10n, L10n) {
    (
        l5!(
            "det [[a, b], [c, d]] = a × d − b × c: the two products are subtracted, not added. The answer is {right}.",
            "det [[a, b], [c, d]] = a × d − b × c: los dos productos se restan, no se suman. La respuesta es {right}.",
            "det [[a, b], [c, d]] = a × d − b × c: bi biderkadurak kendu egiten dira, ez batu. Erantzuna {right} da.",
            "det [[a, b], [c, d]] = a × d − b × c: els dos productes es resten, no se sumen. La resposta és {right}.",
            "det [[a, b], [c, d]] = a × d − b × c: os dous produtos réstanse, non se suman. A resposta é {right}.",
        ),
        l5!(
            "Start with the main diagonal: det = a × d − b × c (not b × c − a × d). The answer is {right}.",
            "Empieza por la diagonal principal: det = a × d − b × c (no b × c − a × d). La respuesta es {right}.",
            "Hasi diagonal nagusitik: det = a × d − b × c (ez b × c − a × d). Erantzuna {right} da.",
            "Comença per la diagonal principal: det = a × d − b × c (no b × c − a × d). La resposta és {right}.",
            "Comeza pola diagonal principal: det = a × d − b × c (non b × c − a × d). A resposta é {right}.",
        ),
    )
}

fn det_cands(p: &W16, out: &mut Vec<Cand>) -> Option<()> {
    match p {
        W16::Det(a) => {
            let right = det(a)?;
            let s = rs(right);
            if a.len() == 2 {
                let (added, reversed) = det2_msgs(&s);
                out.push(Cand::num(
                    "det_diagonals_added",
                    eval::add(eval::mul(a[0][0], a[1][1])?, eval::mul(a[0][1], a[1][0])?)?,
                    added,
                ));
                out.push(Cand::num("det_sign_reversed", eval::neg(right), reversed));
            } else {
                let m = minors(a)?;
                let all = eval::add(
                    eval::add(eval::mul(a[0][0], m[0])?, eval::mul(a[0][1], m[1])?)?,
                    eval::mul(a[0][2], m[2])?,
                )?;
                out.push(Cand::num(
                    "cofactor_signs_ignored",
                    all,
                    l5!(
                        "Along the first row the cofactor signs are +, −, +: det = a × M₁₁ − b × M₁₂ + c × M₁₃. The answer is {s}.",
                        "En la primera fila los signos de los adjuntos son +, −, +: det = a × M₁₁ − b × M₁₂ + c × M₁₃. La respuesta es {s}.",
                        "Lehen errenkadan adjuntuen zeinuak +, −, + dira: det = a × M₁₁ − b × M₁₂ + c × M₁₃. Erantzuna {s} da.",
                        "A la primera fila els signes dels adjunts són +, −, +: det = a × M₁₁ − b × M₁₂ + c × M₁₃. La resposta és {s}.",
                        "Na primeira fila os signos dos adxuntos son +, −, +: det = a × M₁₁ − b × M₁₂ + c × M₁₃. A resposta é {s}.",
                    ),
                ));
                out.push(Cand::num(
                    "det_sign_reversed",
                    eval::neg(right),
                    l5!(
                        "Each 2 × 2 minor is (main diagonal) − (other diagonal), and the first-row signs are +, −, +; one of them was turned round. The answer is {s}.",
                        "Cada menor 2 × 2 es (diagonal principal) − (otra diagonal), y los signos de la primera fila son +, −, +; se ha dado la vuelta a uno. La respuesta es {s}.",
                        "2 × 2 minor bakoitza (diagonal nagusia) − (beste diagonala) da, eta lehen errenkadako zeinuak +, −, + dira; bat alderantziz hartu da. Erantzuna {s} da.",
                        "Cada menor 2 × 2 és (diagonal principal) − (l’altra diagonal), i els signes de la primera fila són +, −, +; se n’ha girat un. La resposta és {s}.",
                        "Cada menor 2 × 2 é (diagonal principal) − (outra diagonal), e os signos da primeira fila son +, −, +; deuse a volta a un. A resposta é {s}.",
                    ),
                ));
            }
        }
        W16::Singular { b, c, d } => {
            let right = rs(eval::div(qi(b * c), qi(*d))?);
            out.push(Cand::num(
                "det_diagonals_added",
                eval::div(qi(-b * c), qi(*d))?,
                l5!(
                    "det(A) = k × d − b × c (a subtraction), so det(A) = 0 gives k = b × c ÷ d = {right}.",
                    "det(A) = k × d − b × c (una resta), así que det(A) = 0 da k = b × c ÷ d = {right}.",
                    "det(A) = k × d − b × c (kenketa bat); beraz, det(A) = 0 eginda k = b × c ÷ d = {right}.",
                    "det(A) = k × d − b × c (una resta), així que det(A) = 0 dona k = b × c ÷ d = {right}.",
                    "det(A) = k × d − b × c (unha resta), así que det(A) = 0 dá k = b × c ÷ d = {right}.",
                ),
            ));
        }
        W16::InvEntry { a, i, j } => {
            let d = det(a)?;
            let s = rs(p.value()?);
            let adj = vec![
                vec![a[1][1], eval::neg(a[0][1])],
                vec![eval::neg(a[1][0]), a[0][0]],
            ];
            let at = Some((*i, *j));
            inverse_cands(out, a, &adj, d, at, &s);
        }
        W16::InvWhole(a) => {
            let d = det(a)?;
            let s = mat_text(&inverse(a)?);
            let adj = vec![
                vec![a[1][1], eval::neg(a[0][1])],
                vec![eval::neg(a[1][0]), a[0][0]],
            ];
            inverse_cands(out, a, &adj, d, None, &s);
        }
        W16::System { eq, ask_x } => {
            let (d, dx, dy) = W16::system(eq)?;
            let (mine, other) = if *ask_x { (dx, dy) } else { (dy, dx) };
            let right = eval::div(mine, d)?;
            let s = rs(right);
            let (v, w) = if *ask_x { ("x", "y") } else { ("y", "x") };
            out.push(Cand::num(
                "cramer_unknowns_swapped",
                eval::div(other, d)?,
                l5!(
                    "That is the value of {w}; {v} = {s}.",
                    "Ese es el valor de {w}; {v} = {s}.",
                    "Hori {w}-ren balioa da; {v} = {s}.",
                    "Aquest és el valor de {w}; {v} = {s}.",
                    "Ese é o valor de {w}; {v} = {s}.",
                ),
            ));
            if mine.num != 0 {
                out.push(Cand::num(
                    "cramer_inverted",
                    eval::div(d, mine)?,
                    l5!(
                        "Cramer’s rule divides the replaced determinant by the determinant of the coefficients: {v} = D{v} ÷ D = {s}.",
                        "La regla de Cramer divide el determinante sustituido entre el determinante de los coeficientes: {v} = D{v} ÷ D = {s}.",
                        "Cramerren erregelak ordeztutako determinantea koefizienteen determinanteaz zatitzen du: {v} = D{v} ÷ D = {s}.",
                        "La regla de Cramer divideix el determinant substituït entre el determinant dels coeficients: {v} = D{v} ÷ D = {s}.",
                        "A regra de Cramer divide o determinante substituído entre o determinante dos coeficientes: {v} = D{v} ÷ D = {s}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "det_sign_reversed",
                eval::neg(right),
                l5!(
                    "Check the order in each determinant: (main diagonal) − (other diagonal). {v} = {s}.",
                    "Revisa el orden en cada determinante: (diagonal principal) − (otra diagonal). {v} = {s}.",
                    "Begiratu determinante bakoitzeko ordena: (diagonal nagusia) − (beste diagonala). {v} = {s}.",
                    "Revisa l’ordre a cada determinant: (diagonal principal) − (l’altra diagonal). {v} = {s}.",
                    "Revisa a orde en cada determinante: (diagonal principal) − (outra diagonal). {v} = {s}.",
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

fn inverse_cands(out: &mut Vec<Cand>, a: &Mx, adj: &Mx, d: Q, at: Option<(usize, usize)>, s: &str) {
    let inv_d = eval::div(qi(1), d);
    let Some(inv_d) = inv_d else { return };
    let dd = rs(d);
    mat_cand(
        out,
        "inverse_not_divided",
        Some(adj.clone()),
        at,
        l5!(
            "After swapping a and d and changing the signs of b and c, divide every entry by det(A) = {dd}. The answer is {s}.",
            "Después de intercambiar a y d y cambiar el signo de b y c, divide cada entrada entre det(A) = {dd}. La respuesta es {s}.",
            "a eta d trukatu eta b eta c-ren zeinua aldatu ondoren, zatitu elementu bakoitza det(A) = {dd} zenbakiaz. Erantzuna {s} da.",
            "Després d’intercanviar a i d i canviar el signe de b i c, divideix cada element entre det(A) = {dd}. La resposta és {s}.",
            "Despois de intercambiar a e d e cambiar o signo de b e c, divide cada elemento entre det(A) = {dd}. A resposta é {s}.",
        ),
    );
    let no_swap = vec![vec![a[0][0], adj[0][1]], vec![adj[1][0], a[1][1]]];
    mat_cand(
        out,
        "inverse_swap_missing",
        mat_scale(&no_swap, inv_d),
        at,
        l5!(
            "In the inverse of [[a, b], [c, d]] the entries a and d change places: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. The answer is {s}.",
            "En la inversa de [[a, b], [c, d]] las entradas a y d cambian de sitio: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. La respuesta es {s}.",
            "[[a, b], [c, d]] matrizearen alderantzizkoan a eta d lekuz aldatzen dira: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. Erantzuna {s} da.",
            "A la inversa de [[a, b], [c, d]] els elements a i d canvien de lloc: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. La resposta és {s}.",
            "Na inversa de [[a, b], [c, d]] os elementos a e d cambian de sitio: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. A resposta é {s}.",
        ),
    );
    let no_signs = vec![vec![adj[0][0], a[0][1]], vec![a[1][0], adj[1][1]]];
    mat_cand(
        out,
        "inverse_signs_missing",
        mat_scale(&no_signs, inv_d),
        at,
        l5!(
            "In the inverse the entries b and c change sign: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. The answer is {s}.",
            "En la inversa las entradas b y c cambian de signo: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. La respuesta es {s}.",
            "Alderantzizkoan b eta c elementuek zeinua aldatzen dute: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. Erantzuna {s} da.",
            "A la inversa els elements b i c canvien de signe: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. La resposta és {s}.",
            "Na inversa os elementos b e c cambian de signo: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]]. A resposta é {s}.",
        ),
    );
}

fn size_cands(p: &W16, out: &mut Vec<Cand>) -> Option<()> {
    let W16::Size { m, n: nn, p: pp, q } = p else {
        return Some(());
    };
    let right = if nn == pp {
        format!("{m} × {q}")
    } else {
        "not_defined".to_string()
    };
    let shown_right = if nn == pp {
        format!("{m} × {q}")
    } else {
        "—".to_string()
    };
    if nn == pp {
        out.push(Cand::text(
            "product_size_inner",
            format!("{nn} × {pp}"),
            l5!(
                "The inner sizes must match (A has {nn} columns, B has {pp} rows); the product takes the outer ones: rows of A × columns of B = {shown_right}.",
                "Los tamaños de dentro tienen que coincidir (A tiene {nn} columnas y B tiene {pp} filas); el producto toma los de fuera: filas de A × columnas de B = {shown_right}.",
                "Barruko neurriek bat etorri behar dute (A-k {nn} zutabe ditu eta B-k {pp} errenkada); biderkadurak kanpokoak hartzen ditu: A-ren errenkadak × B-ren zutabeak = {shown_right}.",
                "Les mides de dins han de coincidir (A té {nn} columnes i B té {pp} files); el producte pren les de fora: files d’A × columnes de B = {shown_right}.",
                "Os tamaños de dentro teñen que coincidir (A ten {nn} columnas e B ten {pp} filas); o produto toma os de fóra: filas de A × columnas de B = {shown_right}.",
            ),
        ));
        out.push(Cand::text(
            "product_defined_confused",
            "not_defined",
            l5!(
                "AB exists because A has as many columns as B has rows ({nn}). Its size is {shown_right}.",
                "AB existe porque A tiene tantas columnas como filas tiene B ({nn}). Su tamaño es {shown_right}.",
                "AB badago, A-k B-k errenkadak adina zutabe baititu ({nn}). Bere neurria {shown_right} da.",
                "AB existeix perquè A té tantes columnes com files té B ({nn}). La seva mida és {shown_right}.",
                "AB existe porque A ten tantas columnas como filas ten B ({nn}). O seu tamaño é {shown_right}.",
            ),
        ));
    } else {
        let _ = right;
        out.push(Cand::text(
            "product_defined_confused",
            format!("{m} × {q}"),
            l5!(
                "AB only exists when A has as many columns as B has rows; here {nn} ≠ {pp}, so it is not defined.",
                "AB solo existe cuando A tiene tantas columnas como filas tiene B; aquí {nn} ≠ {pp}, así que no está definido.",
                "AB A-k B-k errenkadak adina zutabe dituenean bakarrik dago; hemen {nn} ≠ {pp}; beraz, ez dago definituta.",
                "AB només existeix quan A té tantes columnes com files té B; aquí {nn} ≠ {pp}, així que no està definit.",
                "AB só existe cando A ten tantas columnas como filas ten B; aquí {nn} ≠ {pp}, así que non está definido.",
            ),
        ));
    }
    Some(())
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::LogicMat(c) = p else {
        return;
    };
    let _ = sets_cands(c, out);
    let _ = logic_cands(c, out);
    let _ = matrix_cands(c, out);
    let _ = det_cands(c, out);
    let _ = size_cands(c, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ans(key: &str, e: &str, prompt: &str, fig: Option<&Figure>) -> String {
        parse(key, e, prompt, fig)
            .unwrap_or_else(|| panic!("{key}: {e}"))
            .answer()
            .unwrap()
            .to_answer_string()
    }

    #[test]
    fn statements_parse_print_and_evaluate() {
        for t in [
            "(p ∧ ¬q) → r",
            "¬(p ∨ q)",
            "p ↔ q",
            "¬¬p",
            "(p → q) ∧ (q → p)",
        ] {
            assert_eq!(parse_lf(t).unwrap().text(), t);
        }
        assert!(parse_lf("p ∧ q ∧ r").is_none(), "always bracketed");
        let f = parse_lf("p → q").unwrap();
        assert_eq!(
            column_text(&f.column(&['p', 'q'], Sem::default())),
            "T, F, T, T"
        );
        let imp = Sem {
            imp_and: true,
            ..Sem::default()
        };
        assert_eq!(column_text(&f.column(&['p', 'q'], imp)), "T, F, F, F");
        assert_eq!(
            rows(2),
            vec![
                vec![true, true],
                vec![true, false],
                vec![false, true],
                vec![false, false]
            ]
        );
        assert_eq!(localize_tf("p = T, q = F: T", "V", "F"), "p = V, q = F: V");
        assert_eq!(localize_tf("Aᵀ, TF", "V", "F"), "Aᵀ, TF");
    }

    #[test]
    fn sets_parse_print_and_regions() {
        for t in [
            "A ∩ (B ∪ C)",
            "(A ∪ B)′",
            "A ∩ B ∩ C",
            "A ∩ B′ ∩ C′",
            "(A ∩ B) ∖ C",
            "A′",
        ] {
            assert_eq!(parse_se(t).unwrap().text(), t);
        }
        let names: Vec<String> = ["A", "B"].iter().map(|s| s.to_string()).collect();
        let r = parse_se("A ∖ B").unwrap().regions(&names).unwrap();
        assert_eq!(r, BTreeSet::from(["A".to_string()]));
        // The catalogues have distinct regions.
        for (cat, k) in [(&SHADED_2[..], 2), (&SHADED_3[..], 3)] {
            let names: Vec<String> = ["A", "B", "C"][..k].iter().map(|s| s.to_string()).collect();
            let all: BTreeSet<_> = cat
                .iter()
                .map(|t| parse_se(t).unwrap().regions(&names).unwrap())
                .collect();
            assert_eq!(all.len(), cat.len());
            for t in cat {
                assert_eq!(parse_se(t).unwrap().text(), *t);
            }
        }
        assert_eq!(set_text(&Set::new()), "∅");
        assert_eq!(parse_set("{1, 3, 5}").unwrap().len(), 3);
    }

    #[test]
    fn api_examples_solve() {
        let s = "sets_venn";
        assert_eq!(
            ans(
                s,
                "U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, A = {1, 2, 5, 8}, B = {2, 3, 5} → A ∪ B = ?",
                "",
                None
            ),
            "{1, 2, 3, 5, 8}"
        );
        assert_eq!(
            ans(s, "A = {1, 2, 5, 8}, B = {2, 3, 5} → A ∩ B = ?", "", None),
            "{2, 5}"
        );
        assert_eq!(
            ans(
                s,
                "A = {1, 2, 5, 8}, B = {2, 3, 5} → n(A ∖ B) = ?",
                "",
                None
            ),
            "2"
        );
        assert_eq!(
            ans(
                s,
                "U = {1, 2, 3, 4, 5, 6}, A = {1, 2}, B = {2, 3} → (A ∪ B)′ = ?",
                "",
                None
            ),
            "{4, 5, 6}"
        );
        assert_eq!(ans(s, "A = {1, 2}, B = {3, 4} → A ∩ B = ?", "", None), "∅");
        assert_eq!(
            ans(
                s,
                "n(U) = 30, n(A) = 18, n(B) = 12, n(A ∩ B) = 5 → n((A ∪ B)′) = ?",
                "",
                None
            ),
            "5"
        );
        assert_eq!(
            ans(
                s,
                "n(A) = 18, n(B) = 12, n(A ∪ B) = 25 → n(A ∩ B) = ?",
                "",
                None
            ),
            "5"
        );
        assert_eq!(
            ans(s, "n(A) = 20, n(B) = 18, n(C) = 15, n(A ∩ B) = 7, n(A ∩ C) = 5, n(B ∩ C) = 4, n(A ∩ B ∩ C) = 2 → n(A ∪ B ∪ C) = ?", "", None),
            "39"
        );
        let v = Figure::Venn {
            sets: vec!["A".into(), "B".into()],
            regions: crate::figure::labels([
                ("A", "?".into()),
                ("AB", "3".into()),
                ("B", "4".into()),
                ("", "5".into()),
            ]),
            shaded: vec![],
        };
        assert_eq!(ans(s, "n(A) = 13 → n(A ∖ B) = ?", "", Some(&v)), "10");
        assert!(
            parse(s, "n(A) = 13 → n(A ∩ B) = ?", "", Some(&v)).is_none(),
            "names another region"
        );
        let sh = Figure::Venn {
            sets: vec!["A".into(), "B".into()],
            regions: Default::default(),
            shaded: vec!["A".into()],
        };
        assert_eq!(ans(s, "A, B", "", Some(&sh)), "A ∖ B");
        let l = "logic_truth_tables";
        assert_eq!(ans(l, "p = T, q = F: (p ∧ ¬q) → q", "", None), "F");
        assert_eq!(ans(l, "¬(p ∧ q) ≡ ?", "", None), "¬p ∨ ¬q");
        assert_eq!(ans(l, "p → q ≡ ?", "", None), "¬q → ¬p");
        assert_eq!(
            ans(l, "(p ∧ q) → r", "in how many rows is it true?", None),
            "7"
        );
        let m = "matrix_operations";
        assert_eq!(
            ans(
                m,
                "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?",
                "",
                None
            ),
            "[[3, 4], [1, 7]]"
        );
        assert_eq!(
            ans(
                m,
                "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → (A − B)₁₂ = ?",
                "",
                None
            ),
            "-6"
        );
        assert_eq!(
            ans(m, "A = [[2, −1, 3], [3, 4, 1]] → Aᵀ = ?", "", None),
            "[[2, 3], [-1, 4], [3, 1]]"
        );
        assert_eq!(
            ans(
                m,
                "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → (2A − 3B)₁₁ = ?",
                "",
                None
            ),
            "1"
        );
        let p = "matrix_multiplication";
        assert_eq!(
            ans(
                p,
                "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?",
                "",
                None
            ),
            "[[0, 9], [7, -1]]"
        );
        assert_eq!(
            ans(
                p,
                "A = [[1, 2, −1], [3, 1, 2]], B = [[2, 1], [1, −3], [4, 2]] → AB = ?",
                "",
                None
            ),
            "[[0, -7], [15, 4]]"
        );
        assert_eq!(ans(p, "A: 2 × 3, B: 3 × 4 → AB = ?", "", None), "2 × 4");
        assert_eq!(
            ans(p, "A: 2 × 3, B: 2 × 4 → AB = ?", "", None),
            "not_defined"
        );
        let d = "determinants_systems";
        assert_eq!(ans(d, "A = [[3, 1], [2, 4]] → det(A) = ?", "", None), "10");
        assert_eq!(
            ans(
                d,
                "A = [[1, 2, −1], [3, −1, 2], [2, 1, 1]] → det(A) = ?",
                "",
                None
            ),
            "-6"
        );
        assert_eq!(ans(d, "A = [[k, 2], [3, 6]] → k = ?", "", None), "1");
        assert_eq!(
            ans(d, "A = [[4, 7], [2, 6]] → (A⁻¹)₁₂ = ?", "", None),
            "-7/10"
        );
        assert_eq!(
            ans(d, "A = [[4, 7], [2, 6]] → A⁻¹ = ?", "", None),
            "[[3/5, -7/10], [-1/5, 2/5]]"
        );
        assert_eq!(ans(d, "2x + y = 5, x − 3y = −1 → x = ?", "", None), "2");
        assert_eq!(ans(d, "2x + y = 5, x − 3y = −1 → y = ?", "", None), "1");
    }
}
