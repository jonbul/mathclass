//! A practice question recovered as structured data from its expression (and, where the
//! expression alone is ambiguous, the English prompt), plus its correct answer.
//!
//! The parser understands exactly the notation the generators (and the lesson examples) use.
//! It is the base of the mistake heuristics and, in tests, an independent check that every
//! generated answer and every lesson example answer is right.

use super::eval::{self, Tok};
use super::{algebra, geometry};
use crate::answer::{parse_number, Ratio};
use crate::figure::{AngleKind, Figure, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Num {
    Int(i64),
    Frac(i64, i64),
}

impl Num {
    pub fn value(self) -> Ratio {
        match self {
            Num::Int(n) => eval::int(n),
            Num::Frac(a, b) => Ratio::new(a as i128, b as i128).unwrap_or(eval::int(0)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissingForm {
    /// a + ? = s
    SecondAddend,
    /// ? + b = s
    FirstAddend,
    /// s − ? = a
    Subtrahend,
    /// ? − b = a
    Minuend,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Count(i64),
    Next(i64),
    Prev(i64),
    Between(i64, i64),
    Compare(Num, Num),
    Extreme {
        nums: Vec<i64>,
        biggest: bool,
    },
    /// Digit of `x` at `place` (1, 10, 100).
    Digit {
        x: i64,
        place: i64,
    },
    Sequence {
        vals: Vec<Option<i64>>,
        step: i64,
        hole: usize,
    },
    Add(i64, i64),
    Sub(i64, i64),
    Missing {
        form: MissingForm,
        x: i64,
        y: i64,
    },
    Mul(i64, i64),
    Div(i64, i64),
    DivRem {
        a: i64,
        d: i64,
        remainder: bool,
    },
    Shape {
        k: i64,
        d: i64,
        unshaded: bool,
    },
    /// `ln/ld = rn/rd` with exactly one of `rn`, `rd` missing.
    Equiv {
        ln: i64,
        ld: i64,
        rn: Option<i64>,
        rd: Option<i64>,
    },
    Simplify(i64, i64),
    FracOp {
        a: i64,
        b: i64,
        c: i64,
        d: i64,
        sub: bool,
    },
    FracToDec(i64, i64),
    /// The decimal `raw / p10` (p10 = 10, 100, 1000) as a fraction.
    DecToFrac {
        raw: i64,
        p10: i64,
    },
    PctToFrac(i64),
    PctToDec(i64),
    DecToPct {
        raw: i64,
        p10: i64,
    },
    FracToPct(i64, i64),
    PctOf {
        p: i64,
        whole: i64,
    },
    PriceChange {
        price: i64,
        p: i64,
        up: bool,
    },
    PctChange {
        a: i64,
        b: i64,
    },
    RatioSimplify(i64, i64),
    RatioMissing {
        a: i64,
        b: i64,
        c: i64,
    },
    Proportion {
        a: i64,
        t: i64,
        b: i64,
    },
    IntAddSub {
        a: i64,
        b: i64,
        sub: bool,
    },
    IntMulDiv {
        a: i64,
        b: i64,
        div: bool,
    },
    Ops(String),
    Power(i64, u32),
    PowerExp {
        b: i64,
        r: i64,
    },
    Sqrt(i64),
    SqrtBetween(i64),
    // ---------------------------------------------------------- world 7 (algebra)
    /// The value of `expr` (in x) for `x`.
    Evaluate {
        x: i64,
        expr: String,
    },
    /// `lhs = ?x + k` (`ask_x`) or `lhs = ax + ?`.
    LikeTerms {
        lhs: String,
        ask_x: bool,
    },
    /// Choose the simplified form of `lhs`.
    LikeChoice(String),
    /// Linear equation `lhs = rhs`, solve for x.
    Equation {
        lhs: String,
        rhs: String,
    },
    // ---------------------------------------------------------- world 8 (geometry)
    /// Rectangle / square perimeter; `lw`, `lh` = the numbers as labelled (units may differ).
    RectPerimeter {
        w: i64,
        h: i64,
        square: bool,
        lw: Ratio,
        lh: Ratio,
    },
    TriPerimeter([i64; 3]),
    LPerimeter {
        w: i64,
        h: i64,
        cw: i64,
        ch: i64,
    },
    RectArea {
        w: i64,
        h: i64,
        square: bool,
    },
    /// Triangle area; `slant` = a labelled side that is not the height.
    TriArea {
        base: i64,
        height: i64,
        slant: Option<i64>,
    },
    LArea {
        w: i64,
        h: i64,
        cw: i64,
        ch: i64,
    },
    /// Side `x` of a rectangle (other side `other`) or square from its perimeter / area.
    MissingSide {
        total: i64,
        perimeter: bool,
        square: bool,
        other: i64,
    },
    Circle {
        r: i64,
        d_shown: bool,
        area: bool,
        pi_terms: bool,
    },
    Angle {
        kind: AngleKind,
        known: Vec<i64>,
        opposite: bool,
    },
    /// Right triangle: `hyp_asked` → legs `a`, `b`; else hypotenuse `a` and leg `b`.
    Pyth {
        a: i64,
        b: i64,
        hyp_asked: bool,
    },
    Volume {
        l: i64,
        w: i64,
        h: i64,
    },
    VolumeMissing {
        v: i64,
        p: i64,
        q: i64,
    },
    /// Worlds 9–11 (cycle 13).
    Adv(super::adv::Adv),
    /// World 12 (cycle 24).
    Stats(super::stats::Stats),
    /// Cycle 26 extra skills.
    Extra(super::extra::Extra),
    /// Cycle 37, `triangle_angle_sum`.
    Tri(super::triangles::Tri),
    /// Cycle 45, everyday word problems (read back from the English prompt).
    Story(super::problems::Story),
    /// World 13 (cycle 27).
    Coords(super::coords::Coord),
    /// World 14 (cycle 28).
    ExpLog(super::explog::ExpLog),
    AdvCalc(super::advcalc::AdvCalc),
    LogicMat(super::logicmat::W16),
    /// World 17 (cycle 46).
    Alg3(super::algebra3::Alg3),
    /// World 18 (cycle 48).
    Func(super::functions::Func),
    /// Linear programming (cycle 49).
    Lp(super::linprog::Lp),
}

/// A correct answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ans {
    Num(Ratio),
    /// `a:b` in lowest terms.
    Ratio(i64, i64),
    Text(String),
}

impl Ans {
    /// ASCII form, like the generators' answers (`-5`, `2/3`, `0.75`, `3:2`, `<`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn to_answer_string(&self) -> String {
        match self {
            Ans::Num(r) => ratio_str(*r),
            Ans::Ratio(a, b) => format!("{a}:{b}"),
            Ans::Text(s) => s.clone(),
        }
    }

    pub fn value(&self) -> Option<Ratio> {
        match self {
            Ans::Num(r) => Some(*r),
            Ans::Ratio(a, b) => Ratio::new(*a as i128, *b as i128),
            Ans::Text(_) => None,
        }
    }
}

/// `n/d` in lowest terms or a whole number, ASCII minus.
#[cfg_attr(not(test), allow(dead_code))]
pub fn ratio_str(r: Ratio) -> String {
    if r.den == 1 {
        return r.num.to_string();
    }
    format!("{}/{}", r.num, r.den)
}

/// Exact decimal with `.` if it terminates within 6 places.
pub fn decimal(r: Ratio) -> Option<String> {
    let mut scale: i128 = 1;
    let mut places = 0usize;
    while (r.num * scale) % r.den != 0 {
        scale *= 10;
        places += 1;
        if places > 6 {
            return None;
        }
    }
    let v = r.num * scale / r.den;
    if places == 0 {
        return Some(v.to_string());
    }
    let sign = if v < 0 { "-" } else { "" };
    let v = v.abs();
    let p = 10i128.pow(places as u32);
    Some(format!("{sign}{}.{:0places$}", v / p, v % p))
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub fn q(n: i64, d: i64) -> Ratio {
    Ratio::new(n as i128, d as i128).unwrap_or(eval::int(0))
}

// ------------------------------------------------------------------ token helpers

/// Signed integer, U+2212 minus, optional surrounding brackets: `12`, `−5`, `(−5)`.
pub fn int_tok(s: &str) -> Option<i64> {
    let s = s.trim();
    let s = s
        .strip_prefix('(')
        .and_then(|x| x.strip_suffix(')'))
        .unwrap_or(s);
    let s = s.trim();
    let (neg, body) = match s.strip_prefix('\u{2212}') {
        Some(b) => (true, b),
        None => (false, s),
    };
    if body.is_empty() || body.len() > 12 || !body.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = body.parse().ok()?;
    Some(if neg { -v } else { v })
}

fn nat(s: &str) -> Option<i64> {
    int_tok(s).filter(|v| *v >= 0)
}

/// `a/b` with whole positive terms.
fn frac_tok(s: &str) -> Option<(i64, i64)> {
    let (a, b) = s.trim().split_once('/')?;
    let (a, b) = (nat(a)?, nat(b)?);
    (b > 0).then_some((a, b))
}

fn num_tok(s: &str) -> Option<Num> {
    if let Some((a, b)) = frac_tok(s) {
        return Some(Num::Frac(a, b));
    }
    int_tok(s).map(Num::Int)
}

/// Decimal like `0.75` → (75, 100).
fn dec_tok(s: &str) -> Option<(i64, i64)> {
    let s = s.trim();
    let (i, f) = s.split_once('.')?;
    if f.is_empty() || f.len() > 3 || !f.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let ip = nat(i)?;
    let p10 = 10i64.pow(f.len() as u32);
    Some((ip * p10 + f.parse::<i64>().ok()?, p10))
}

/// Split `s` at the single occurrence of ` op ` (spaces around).
fn split_op<'a>(s: &'a str, op: &str) -> Option<(&'a str, &'a str)> {
    let pat = format!(" {op} ");
    let mut it = s.match_indices(&pat);
    let (i, _) = it.next()?;
    if it.next().is_some() {
        return None;
    }
    Some((&s[..i], &s[i + pat.len()..]))
}

fn pct_tok(s: &str) -> Option<i64> {
    nat(s.trim().strip_suffix('%')?)
}

fn euro_tok(s: &str) -> Option<i64> {
    nat(s.trim().strip_suffix('€')?)
}

// ------------------------------------------------------------------ parse

/// Number at the start of a figure label: `"8 cm"` → 8, `"1.2 m"` → 1.2.
pub fn label_num(fig: &Figure, key: &str) -> Option<Ratio> {
    parse_number(fig.label(key)?.split_whitespace().next()?)
}

fn label_int(fig: &Figure, key: &str) -> Option<i64> {
    let r = label_num(fig, key)?;
    (r.den == 1).then_some(r.num as i64)
}

fn is_x(fig: &Figure, key: &str) -> bool {
    fig.label(key) == Some("x")
}

/// `"P = 36 cm, x = ?"` → 36 (the given total before the unknown).
fn given_total(e: &str, sym: &str) -> Option<i64> {
    let rest = e.strip_prefix(sym)?.strip_prefix(" = ")?;
    let (total, ask) = rest.split_once(", ")?;
    (ask == "x = ?").then_some(())?;
    nat(total.split_whitespace().next()?)
}

/// World 8: the problem from the expression (what is asked) and the figure (the numbers).
fn parse_geometry(key: &str, e: &str, p: &str, fig: &Figure) -> Option<Problem> {
    use Problem as P;
    Some(match (key, fig) {
        (
            "perimeter",
            Figure::Rect {
                w, h, equal_sides, ..
            },
        ) => {
            if e == "P = ?" {
                let lw = label_num(fig, "w")?;
                let lh = if *equal_sides {
                    label_num(fig, "h").unwrap_or(lw)
                } else {
                    label_num(fig, "h")?
                };
                P::RectPerimeter {
                    w: *w,
                    h: *h,
                    square: *equal_sides,
                    lw,
                    lh,
                }
            } else {
                let total = given_total(e, "P")?;
                is_x(fig, "w").then_some(())?;
                let other = if *equal_sides {
                    0
                } else {
                    label_int(fig, "h")?
                };
                P::MissingSide {
                    total,
                    perimeter: true,
                    square: *equal_sides,
                    other,
                }
            }
        }
        ("perimeter", Figure::Triangle { .. }) => {
            (e == "P = ?").then_some(())?;
            P::TriPerimeter([
                label_int(fig, "AB")?,
                label_int(fig, "BC")?,
                label_int(fig, "CA")?,
            ])
        }
        (
            "perimeter" | "area_rect_triangle",
            Figure::Lshape {
                w, h, cut_w, cut_h, ..
            },
        ) => {
            let (w, h, cw, ch) = (*w, *h, *cut_w, *cut_h);
            (w > cw && h > ch && cw > 0 && ch > 0).then_some(())?;
            if key == "perimeter" {
                (e == "P = ?").then_some(P::LPerimeter { w, h, cw, ch })?
            } else {
                (e == "A = ?").then_some(P::LArea { w, h, cw, ch })?
            }
        }
        (
            "area_rect_triangle",
            Figure::Rect {
                w, h, equal_sides, ..
            },
        ) => {
            if e == "A = ?" {
                P::RectArea {
                    w: *w,
                    h: *h,
                    square: *equal_sides,
                }
            } else {
                let total = given_total(e, "A")?;
                (is_x(fig, "w") && !equal_sides).then_some(())?;
                P::MissingSide {
                    total,
                    perimeter: false,
                    square: false,
                    other: label_int(fig, "h")?,
                }
            }
        }
        (
            "area_rect_triangle",
            Figure::Triangle {
                right_angle,
                height,
                ..
            },
        ) => {
            (e == "A = ?").then_some(())?;
            let base = label_int(fig, "AB")?;
            let (h, slant) = if *height {
                let slant = label_int(fig, "CA").or_else(|| label_int(fig, "BC"));
                (label_int(fig, "h")?, slant)
            } else {
                match right_angle.as_deref() {
                    Some("A") => (label_int(fig, "CA")?, label_int(fig, "BC")),
                    Some("B") => (label_int(fig, "BC")?, label_int(fig, "CA")),
                    _ => return None,
                }
            };
            P::TriArea {
                base,
                height: h,
                slant,
            }
        }
        ("area_circle_circumference", Figure::Circle { r, .. }) => {
            let area = match e {
                "A = ?" => true,
                "C = ?" => false,
                _ => return None,
            };
            let d_shown = fig.label("d").is_some();
            let shown = if d_shown {
                label_int(fig, "d")? == 2 * r
            } else {
                label_int(fig, "r")? == *r
            };
            (shown && *r > 0).then_some(P::Circle {
                r: *r,
                d_shown,
                area,
                pi_terms: p.contains("in terms of π"),
            })?
        }
        (
            "angles",
            Figure::Angles {
                kind,
                known,
                position,
                ..
            },
        ) => {
            (e == "x = ?" && !known.is_empty()).then_some(())?;
            let opposite = match (kind, position) {
                (AngleKind::Vertical, Some(Position::Opposite)) => true,
                (AngleKind::Vertical, Some(Position::Adjacent)) => false,
                (AngleKind::Vertical, None) => return None,
                _ => false,
            };
            P::Angle {
                kind: *kind,
                known: known.clone(),
                opposite,
            }
        }
        ("pythagoras", Figure::Triangle { right_angle, .. }) => {
            (e == "x = ?" && right_angle.as_deref() == Some("A")).then_some(())?;
            if is_x(fig, "BC") {
                P::Pyth {
                    a: label_int(fig, "AB")?,
                    b: label_int(fig, "CA")?,
                    hyp_asked: true,
                }
            } else {
                let leg = if is_x(fig, "AB") {
                    label_int(fig, "CA")?
                } else if is_x(fig, "CA") {
                    label_int(fig, "AB")?
                } else {
                    return None;
                };
                let hyp = label_int(fig, "BC")?;
                (hyp > leg).then_some(P::Pyth {
                    a: hyp,
                    b: leg,
                    hyp_asked: false,
                })?
            }
        }
        ("volume_cuboid", Figure::Cuboid { l, w, h, .. }) => {
            if e == "V = ?" {
                P::Volume {
                    l: *l,
                    w: *w,
                    h: *h,
                }
            } else {
                let v = given_total(e, "V")?;
                let known: Vec<i64> = ["l", "w", "h"]
                    .iter()
                    .filter(|k| !is_x(fig, k))
                    .map(|k| label_int(fig, k))
                    .collect::<Option<_>>()?;
                let xs = ["l", "w", "h"].iter().filter(|k| is_x(fig, k)).count();
                (xs == 1 && known.len() == 2).then_some(P::VolumeMissing {
                    v,
                    p: known[0],
                    q: known[1],
                })?
            }
        }
        _ => return None,
    })
}

/// [`parse`] with the question's figure (needed for world 8).
pub fn parse_full(
    key: &str,
    expression: &str,
    prompt_en: &str,
    figure: Option<&Figure>,
) -> Option<Problem> {
    if super::adv::KEYS.contains(&key) {
        return super::adv::parse(key, expression, prompt_en, figure).map(Problem::Adv);
    }
    if super::stats::KEYS.contains(&key) {
        return super::stats::parse(key, expression, prompt_en, figure).map(Problem::Stats);
    }
    if super::advcalc::KEYS.contains(&key) {
        return super::advcalc::parse(key, expression, prompt_en).map(Problem::AdvCalc);
    }
    if super::logicmat::KEYS.contains(&key) {
        return super::logicmat::parse(key, expression, prompt_en, figure).map(Problem::LogicMat);
    }
    if super::algebra3::KEYS.contains(&key) {
        return super::algebra3::parse(key, expression, prompt_en, figure).map(Problem::Alg3);
    }
    if super::functions::KEYS.contains(&key) {
        return super::functions::parse(key, expression, prompt_en, figure).map(Problem::Func);
    }
    if super::linprog::KEYS.contains(&key) {
        return super::linprog::parse(expression, prompt_en, figure).map(Problem::Lp);
    }
    if super::explog::KEYS.contains(&key) {
        return super::explog::parse(key, expression, prompt_en).map(Problem::ExpLog);
    }
    if super::coords::KEYS.contains(&key) {
        return super::coords::parse(key, expression, prompt_en).map(Problem::Coords);
    }
    if super::extra::KEYS.contains(&key) {
        return super::extra::parse(key, expression, prompt_en, figure).map(Problem::Extra);
    }
    if super::triangles::KEYS.contains(&key) {
        return super::triangles::parse(expression).map(Problem::Tri);
    }
    if super::problems::KEYS.contains(&key) {
        return super::problems::parse(key, prompt_en).map(Problem::Story);
    }
    match figure {
        Some(f) => parse_geometry(key, expression.trim(), prompt_en, f),
        None => parse(key, expression, prompt_en),
    }
}

/// Recover the problem behind a question of skill `key`. `None` for anything unexpected.
pub fn parse(key: &str, expression: &str, prompt_en: &str) -> Option<Problem> {
    let e = expression.trim();
    let asks = e.ends_with("= ?");
    let body = e.strip_suffix("= ?").map(str::trim).unwrap_or(e);
    let p = prompt_en;
    use Problem as P;
    Some(match key {
        "count_to_20" => {
            if !e.chars().all(|c| c == '★' || c == ' ') {
                return None;
            }
            let n = e.chars().filter(|c| *c == '★').count() as i64;
            (n > 0).then_some(P::Count(n))?
        }
        "before_after" => {
            let parts: Vec<&str> = e.split(", ").collect();
            match parts.as_slice() {
                [x, "?"] => P::Next(nat(x)?),
                ["?", y] => P::Prev(nat(y)?),
                [a, "?", c] => {
                    let (a, c) = (nat(a)?, nat(c)?);
                    (c == a + 2).then_some(P::Between(a, c))?
                }
                _ => return None,
            }
        }
        "compare_numbers" | "compare_integers" | "compare_fractions" => {
            if let Some((a, b)) = split_op(e, "?") {
                P::Compare(num_tok(a)?, num_tok(b)?)
            } else {
                if key == "compare_fractions" {
                    return None;
                }
                let nums: Option<Vec<i64>> = e.split_whitespace().map(int_tok).collect();
                let nums = nums?;
                let biggest = if p.contains("biggest") {
                    true
                } else if p.contains("smallest") {
                    false
                } else {
                    return None;
                };
                (nums.len() >= 2).then_some(P::Extreme { nums, biggest })?
            }
        }
        "place_value" => {
            let x = nat(e)?;
            let place = if p.contains("tens") {
                10
            } else if p.contains("hundreds") {
                100
            } else if p.contains("ones") {
                1
            } else {
                return None;
            };
            P::Digit { x, place }
        }
        "skip_counting" => {
            let parts: Vec<&str> = e.split(", ").collect();
            let vals: Vec<Option<i64>> = parts
                .iter()
                .map(|s| if *s == "?" { None } else { nat(s) })
                .collect();
            if parts.len() < 3 || parts.iter().filter(|s| **s == "?").count() != 1 {
                return None;
            }
            if vals
                .iter()
                .zip(&parts)
                .any(|(v, s)| v.is_none() && *s != "?")
            {
                return None;
            }
            let hole = parts.iter().position(|s| *s == "?")?;
            let step = (0..vals.len() - 1).find_map(|i| Some(vals[i + 1]? - vals[i]?))?;
            // Every known value must fit the same arithmetic sequence.
            let start = (0..vals.len()).find_map(|i| vals[i].map(|v| v - step * i as i64))?;
            let ok = vals
                .iter()
                .enumerate()
                .all(|(i, v)| v.is_none_or(|v| v == start + step * i as i64));
            (ok && step != 0).then_some(P::Sequence { vals, step, hole })?
        }
        "add_within_20" | "add_within_100" => {
            let (a, b) = split_op(body, "+")?;
            asks.then_some(P::Add(nat(a)?, nat(b)?))?
        }
        "sub_within_20" | "sub_within_100" => {
            let (a, b) = split_op(body, "\u{2212}")?;
            let (a, b) = (nat(a)?, nat(b)?);
            (asks && a >= b).then_some(P::Sub(a, b))?
        }
        "missing_number" => {
            let (lhs, rhs) = e.split_once(" = ")?;
            let r = nat(rhs)?;
            if let Some((x, y)) = split_op(lhs, "+") {
                match (x, y) {
                    (x, "?") => P::Missing {
                        form: MissingForm::SecondAddend,
                        x: nat(x)?,
                        y: r,
                    },
                    ("?", y) => P::Missing {
                        form: MissingForm::FirstAddend,
                        x: nat(y)?,
                        y: r,
                    },
                    _ => return None,
                }
            } else {
                let (x, y) = split_op(lhs, "\u{2212}")?;
                match (x, y) {
                    (x, "?") => P::Missing {
                        form: MissingForm::Subtrahend,
                        x: nat(x)?,
                        y: r,
                    },
                    ("?", y) => P::Missing {
                        form: MissingForm::Minuend,
                        x: nat(y)?,
                        y: r,
                    },
                    _ => return None,
                }
            }
        }
        "times_tables_2_5_10" | "times_tables" | "multiply_one_digit" => {
            let (a, b) = split_op(body, "×")?;
            asks.then_some(P::Mul(nat(a)?, nat(b)?))?
        }
        "division_facts" => {
            let (a, d) = split_op(body, "÷")?;
            let (a, d) = (nat(a)?, nat(d)?);
            (asks && d > 0 && a % d == 0).then_some(P::Div(a, d))?
        }
        "division_remainder" => {
            let (a, d) = split_op(e, "÷")?;
            let (a, d) = (nat(a)?, nat(d)?);
            let remainder = if p.contains("remainder") && !p.contains("quotient") {
                true
            } else if p.contains("quotient") {
                false
            } else {
                return None;
            };
            (d > 0).then_some(P::DivRem { a, d, remainder })?
        }
        "fraction_of_shape" => {
            if e.is_empty() || !e.chars().all(|c| c == '■' || c == '□') {
                return None;
            }
            let k = e.chars().filter(|c| *c == '■').count() as i64;
            let d = e.chars().count() as i64;
            P::Shape {
                k,
                d,
                unshaded: p.contains("NOT"),
            }
        }
        "equivalent_fractions" => {
            let (l, r) = e.split_once(" = ")?;
            let (ln, ld) = frac_tok(l)?;
            let (rn, rd) = r.split_once('/')?;
            let opt = |s: &str| {
                if s == "?" {
                    Some(None)
                } else {
                    nat(s).map(Some)
                }
            };
            let (rn, rd) = (opt(rn)?, opt(rd)?);
            if rn.is_some() == rd.is_some() || ld == 0 || rd == Some(0) {
                return None;
            }
            P::Equiv { ln, ld, rn, rd }
        }
        "simplify_fractions" => {
            let (a, b) = frac_tok(body)?;
            asks.then_some(P::Simplify(a, b))?
        }
        "add_sub_fractions" => {
            let (l, r, sub) = match split_op(body, "+") {
                Some((l, r)) => (l, r, false),
                None => {
                    let (l, r) = split_op(body, "\u{2212}")?;
                    (l, r, true)
                }
            };
            let ((a, b), (c, d)) = (frac_tok(l)?, frac_tok(r)?);
            asks.then_some(P::FracOp { a, b, c, d, sub })?
        }
        "decimals_fractions" => {
            if !asks {
                return None;
            }
            if let Some((n, d)) = frac_tok(body) {
                P::FracToDec(n, d)
            } else {
                let (raw, p10) = dec_tok(body)?;
                P::DecToFrac { raw, p10 }
            }
        }
        "percent_to_fraction_decimal" => {
            if let Some(lhs) = e.strip_suffix("= ?%") {
                let lhs = lhs.trim();
                if let Some((a, d)) = frac_tok(lhs) {
                    P::FracToPct(a, d)
                } else {
                    let (raw, p10) = dec_tok(lhs)?;
                    P::DecToPct { raw, p10 }
                }
            } else {
                let pc = pct_tok(body).filter(|_| asks)?;
                if p.contains("fraction") {
                    P::PctToFrac(pc)
                } else if p.contains("decimal") {
                    P::PctToDec(pc)
                } else {
                    return None;
                }
            }
        }
        "percent_of_number" => {
            let (pc, w) = split_op(body, "×")?;
            asks.then_some(P::PctOf {
                p: pct_tok(pc)?,
                whole: nat(w)?,
            })?
        }
        "percent_change" => {
            if let Some((a, b)) = split_op(e, "→") {
                P::PctChange {
                    a: euro_tok(a)?,
                    b: euro_tok(b)?,
                }
            } else {
                let (l, r, up) = match split_op(body, "+") {
                    Some((l, r)) => (l, r, true),
                    None => {
                        let (l, r) = split_op(body, "\u{2212}")?;
                        (l, r, false)
                    }
                };
                asks.then_some(P::PriceChange {
                    price: euro_tok(l)?,
                    p: pct_tok(r)?,
                    up,
                })?
            }
        }
        "ratios" => {
            if let Some((l, r)) = e.split_once(" = ") {
                if r == "?" {
                    let (a, b) = l.split_once(':')?;
                    P::RatioSimplify(nat(a)?, nat(b)?)
                } else {
                    let (a, b) = l.split_once(':')?;
                    let (c, d) = r.split_once(':')?;
                    (d == "?").then_some(())?;
                    P::RatioMissing {
                        a: nat(a)?,
                        b: nat(b)?,
                        c: nat(c)?,
                    }
                }
            } else {
                return None;
            }
        }
        "proportions" => {
            let (first, second) = e.split_once(", ")?;
            let (a, t) = split_op(first, "→")?;
            let (b, qm) = split_op(second, "→")?;
            (qm == "?").then_some(())?;
            P::Proportion {
                a: nat(a)?,
                t: nat(t)?,
                b: nat(b)?,
            }
        }
        "add_sub_integers" => {
            let (l, r, sub) = match split_op(body, "+") {
                Some((l, r)) => (l, r, false),
                None => {
                    let (l, r) = split_op(body, "\u{2212}")?;
                    (l, r, true)
                }
            };
            asks.then_some(P::IntAddSub {
                a: int_tok(l)?,
                b: int_tok(r)?,
                sub,
            })?
        }
        "mul_div_integers" => {
            let (l, r, div) = match split_op(body, "×") {
                Some((l, r)) => (l, r, false),
                None => {
                    let (l, r) = split_op(body, "÷")?;
                    (l, r, true)
                }
            };
            let (a, b) = (int_tok(l)?, int_tok(r)?);
            if b == 0 || (div && a % b != 0) || !asks {
                return None;
            }
            P::IntMulDiv { a, b, div }
        }
        "order_of_operations" => {
            let t = eval::tokenize(body)?;
            eval::eval_tokens(&t, eval::Mode::Correct)?;
            asks.then_some(P::Ops(body.to_string()))?
        }
        "powers" => {
            if let Some((l, r)) = e.split_once(" = ") {
                if r == "?" {
                    let (b, x) = l.split_once('^')?;
                    let x = nat(x)?;
                    (x <= 12).then_some(P::Power(nat(b)?, x as u32))?
                } else {
                    let (b, x) = l.split_once('^')?;
                    (x == "?").then_some(())?;
                    let (b, r) = (nat(b)?, nat(r)?);
                    (b >= 2 && exponent_of(b, r).is_some()).then_some(P::PowerExp { b, r })?
                }
            } else {
                return None;
            }
        }
        "square_roots" => {
            let m = nat(body.strip_prefix('√')?)?;
            if asks {
                (isqrt(m).pow(2) == m).then_some(P::Sqrt(m))?
            } else {
                (isqrt(m).pow(2) != m).then_some(P::SqrtBetween(m))?
            }
        }
        "evaluate_expressions" => {
            let (xv, ex) = e.split_once(" → ")?;
            let x = int_tok(xv.strip_prefix("x = ")?)?;
            let ex = ex.strip_suffix(" = ?")?.trim();
            algebra::value_at(ex, x)?;
            P::Evaluate {
                x,
                expr: ex.to_string(),
            }
        }
        "simplify_like_terms" => {
            if let Some((lhs, rhs)) = e.split_once(" = ") {
                let l = algebra::lin(lhs)?;
                if let Some(rest) = rhs.strip_prefix("?x") {
                    // The number term shown must be the real one.
                    let shown = if rest.is_empty() {
                        eval::int(0)
                    } else {
                        algebra::lin(&format!("0{rest}"))?.b
                    };
                    (shown == l.b).then_some(P::LikeTerms {
                        lhs: lhs.to_string(),
                        ask_x: true,
                    })?
                } else {
                    let shown = algebra::lin(rhs.strip_suffix(" + ?")?)?;
                    (shown.b == eval::int(0) && shown.a == l.a).then_some(P::LikeTerms {
                        lhs: lhs.to_string(),
                        ask_x: false,
                    })?
                }
            } else {
                algebra::lin(e)?;
                P::LikeChoice(e.to_string())
            }
        }
        "one_step_equations" | "two_step_equations" | "equations_negatives_fractions" => {
            let (l, r) = e.split_once(" = ")?;
            algebra::solve(l, r)?;
            P::Equation {
                lhs: l.to_string(),
                rhs: r.to_string(),
            }
        }
        _ => return None,
    })
}

pub fn isqrt(m: i64) -> i64 {
    if m < 0 {
        return 0;
    }
    let mut k = (m as f64).sqrt() as i64;
    while k * k > m {
        k -= 1;
    }
    while (k + 1) * (k + 1) <= m {
        k += 1;
    }
    k
}

/// `e` with `b^e = r`.
pub fn exponent_of(b: i64, r: i64) -> Option<i64> {
    let mut v: i64 = 1;
    for e in 0..=30 {
        if v == r {
            return Some(e);
        }
        v = v.checked_mul(b)?;
        if v > r {
            return None;
        }
    }
    None
}

pub fn sign_of(a: Ratio, b: Ratio) -> &'static str {
    match (a.num * b.den).cmp(&(b.num * a.den)) {
        std::cmp::Ordering::Less => "<",
        std::cmp::Ordering::Greater => ">",
        std::cmp::Ordering::Equal => "=",
    }
}

pub fn between_text(lo: i64, m: i64) -> String {
    format!("{lo} < √{m} < {}", lo + 1)
}

impl Problem {
    /// The correct answer, or `None` if the numbers make no sense (never for parsed questions
    /// of the generators).
    pub fn answer(&self) -> Option<Ans> {
        use Problem as P;
        let n = |v: i64| Some(Ans::Num(eval::int(v)));
        match self {
            P::Count(v) => n(*v),
            P::Next(x) => n(x + 1),
            P::Prev(y) => n(y - 1),
            P::Between(a, _) => n(a + 1),
            P::Compare(a, b) => Some(Ans::Text(sign_of(a.value(), b.value()).into())),
            P::Extreme { nums, biggest } => {
                let v = if *biggest {
                    nums.iter().max()
                } else {
                    nums.iter().min()
                };
                n(*v?)
            }
            P::Digit { x, place } => n((x / place) % 10),
            P::Sequence { vals, step, hole } => {
                let start = (0..vals.len()).find_map(|i| vals[i].map(|v| v - step * i as i64))?;
                n(start + step * *hole as i64)
            }
            P::Add(a, b) => n(a + b),
            P::Sub(a, b) => n(a - b),
            P::Missing { form, x, y } => match form {
                MissingForm::SecondAddend | MissingForm::FirstAddend => n(y - x),
                MissingForm::Subtrahend => n(x - y),
                MissingForm::Minuend => n(x + y),
            },
            P::Mul(a, b) => n(a * b),
            P::Div(a, d) => n(a / d),
            P::DivRem { a, d, remainder } => n(if *remainder { a % d } else { a / d }),
            P::Shape { k, d, unshaded } => {
                Some(Ans::Num(q(if *unshaded { d - k } else { *k }, *d)))
            }
            P::Equiv { ln, ld, rn, rd } => match (rn, rd) {
                (None, Some(rd)) => {
                    let v = ln.checked_mul(*rd)?;
                    (v % ld == 0).then_some(())?;
                    n(v / ld)
                }
                (Some(rn), None) => {
                    let v = ld.checked_mul(*rn)?;
                    (*ln != 0 && v % ln == 0).then_some(())?;
                    n(v / ln)
                }
                _ => None,
            },
            P::Simplify(a, b) => Some(Ans::Num(q(*a, *b))),
            P::FracOp { a, b, c, d, sub } => {
                let (x, y) = (q(*a, *b), q(*c, *d));
                Some(Ans::Num(if *sub {
                    eval::sub(x, y)?
                } else {
                    eval::add(x, y)?
                }))
            }
            P::FracToDec(n_, d) => Some(Ans::Num(q(*n_, *d))),
            P::DecToFrac { raw, p10 } => Some(Ans::Num(q(*raw, *p10))),
            P::PctToFrac(p) | P::PctToDec(p) => Some(Ans::Num(q(*p, 100))),
            P::DecToPct { raw, p10 } => Some(Ans::Num(q(raw * 100, *p10))),
            P::FracToPct(a, d) => Some(Ans::Num(q(a * 100, *d))),
            P::PctOf { p, whole } => Some(Ans::Num(q(p * whole, 100))),
            P::PriceChange { price, p, up } => {
                let d = q(price * p, 100);
                let base = eval::int(*price);
                Some(Ans::Num(if *up {
                    eval::add(base, d)?
                } else {
                    eval::sub(base, d)?
                }))
            }
            P::PctChange { a, b } => Some(Ans::Num(q((b - a).abs() * 100, *a))),
            P::RatioSimplify(a, b) => {
                let g = gcd(*a, *b).max(1);
                Some(Ans::Ratio(a / g, b / g))
            }
            P::RatioMissing { a, b, c } => Some(Ans::Num(q(b * c, *a))),
            P::Proportion { a, t, b } => Some(Ans::Num(q(t * b, *a))),
            P::IntAddSub { a, b, sub } => n(if *sub { a - b } else { a + b }),
            P::IntMulDiv { a, b, div } => n(if *div { a / b } else { a * b }),
            P::Ops(s) => Some(Ans::Num(eval::eval(s)?)),
            P::Power(b, e) => n(b.checked_pow(*e)?),
            P::PowerExp { b, r } => n(exponent_of(*b, *r)?),
            P::Sqrt(m) => n(isqrt(*m)),
            P::SqrtBetween(m) => Some(Ans::Text(between_text(isqrt(*m), *m))),
            P::Evaluate { x, expr } => Some(Ans::Num(algebra::value_at(expr, *x)?)),
            P::LikeTerms { lhs, ask_x } => {
                let l = algebra::lin(lhs)?;
                Some(Ans::Num(if *ask_x { l.a } else { l.b }))
            }
            P::LikeChoice(lhs) => Some(Ans::Text(algebra::lin_text(algebra::lin(lhs)?)?)),
            P::Equation { lhs, rhs } => Some(Ans::Num(algebra::solve(lhs, rhs)?)),
            P::RectPerimeter { w, h, .. } => n(2 * (w + h)),
            P::TriPerimeter(s) => n(s.iter().sum()),
            P::LPerimeter { w, h, .. } => n(2 * (w + h)),
            P::RectArea { w, h, .. } => n(w * h),
            P::TriArea { base, height, .. } => Some(Ans::Num(q(base * height, 2))),
            P::LArea { w, h, cw, ch } => n(w * h - cw * ch),
            P::MissingSide {
                total,
                perimeter,
                square,
                other,
            } => Some(Ans::Num(match (perimeter, square) {
                (true, true) => q(*total, 4),
                (true, false) => q(total - 2 * other, 2),
                (false, _) => q(*total, *other),
            })),
            P::Circle {
                r, area, pi_terms, ..
            } => {
                let k = if *area { r * r } else { 2 * r };
                if *pi_terms {
                    Some(Ans::Text(super::geometry::pi_term(k)))
                } else {
                    Some(Ans::Num(geometry::circle(eval::int(k)).0))
                }
            }
            P::Angle {
                kind,
                known,
                opposite,
            } => {
                let sum: i64 = known.iter().sum();
                n(match kind {
                    AngleKind::Straight | AngleKind::Triangle => 180 - sum,
                    AngleKind::Point => 360 - sum,
                    AngleKind::Vertical if *opposite => known[0],
                    AngleKind::Vertical => 180 - known[0],
                })
            }
            P::Pyth { a, b, hyp_asked } => {
                let sq = if *hyp_asked {
                    a * a + b * b
                } else {
                    a * a - b * b
                };
                Some(Ans::Num(geometry::sqrt_rounded(sq)?.0))
            }
            P::Volume { l, w, h } => n(l * w * h),
            P::VolumeMissing { v, p, q: k } => Some(Ans::Num(q(*v, p * k))),
            P::Adv(a) => a.answer(),
            P::Stats(st) => st.answer(),
            P::Extra(x) => x.answer(),
            P::Tri(t) => t.answer(),
            P::Story(s) => s.answer(),
            P::Coords(c) => c.answer(),
            P::ExpLog(x) => x.answer(),
            P::AdvCalc(x) => x.answer(),
            P::LogicMat(x) => x.answer(),
            P::Alg3(x) => x.answer(),
            P::Func(x) => x.answer(),
            P::Lp(x) => x.answer(),
        }
    }

    /// The correct answer, looking at the choices when the question needs them ("which statement
    /// is true?", world 18).
    pub fn answer_among(&self, choices: Option<&[String]>) -> Option<Ans> {
        match self {
            Problem::Func(x) => x.answer_among(choices),
            Problem::Lp(x) => x.answer_among(choices),
            _ => self.answer(),
        }
    }

    /// Numeric tolerance of the answer (docs/API.md, "Rounding and tolerance"), if any.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tolerance(&self) -> Option<Ratio> {
        match self {
            Problem::Circle {
                r,
                area,
                pi_terms: false,
                ..
            } => Some(geometry::circle(eval::int(if *area { r * r } else { 2 * r })).1),
            Problem::Pyth { a, b, hyp_asked } => {
                let sq = if *hyp_asked {
                    a * a + b * b
                } else {
                    a * a - b * b
                };
                geometry::sqrt_rounded(sq)?.1
            }
            Problem::Adv(a) => a.tolerance(),
            Problem::Coords(c) => c.tolerance(),
            Problem::ExpLog(x) => x.tolerance(),
            Problem::AdvCalc(x) => x.tolerance(),
            Problem::LogicMat(x) => x.tolerance(),
            Problem::Alg3(x) => x.tolerance(),
            Problem::Func(x) => x.tolerance(),
            _ => None,
        }
    }
}

/// Tokens of an order-of-operations expression (for the mistaken evaluations).
pub fn ops_tokens(s: &str) -> Option<Vec<Tok>> {
    eval::tokenize(s)
}

/// Parse a typed/choice answer into a value (numbers, fractions, ratios `a:b`).
pub fn given_value(given: &str) -> Option<Ratio> {
    if let Some((a, b)) = crate::answer::parse_ratio(given) {
        return Ratio::new(a, b);
    }
    parse_number(given)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ans(key: &str, e: &str, p: &str) -> String {
        parse(key, e, p)
            .unwrap_or_else(|| panic!("{key}: {e}"))
            .answer()
            .unwrap()
            .to_answer_string()
    }

    #[test]
    fn parses_examples_of_every_shape() {
        assert_eq!(ans("count_to_20", "★★★★★ ★★", ""), "7");
        assert_eq!(ans("before_after", "34, ?", ""), "35");
        assert_eq!(ans("before_after", "?, 35", ""), "34");
        assert_eq!(ans("before_after", "33, ?, 35", ""), "34");
        assert_eq!(ans("compare_numbers", "89 ? 102", ""), "<");
        assert_eq!(
            ans(
                "compare_numbers",
                "4   9   2",
                "Which number is the biggest?"
            ),
            "9"
        );
        assert_eq!(
            ans(
                "compare_integers",
                "−8   −3   2",
                "Which number is the smallest?"
            ),
            "-8"
        );
        assert_eq!(
            ans("place_value", "345", "What is the tens digit of 345?"),
            "4"
        );
        assert_eq!(ans("skip_counting", "20, 15, ?, 5, 0", ""), "10");
        assert_eq!(ans("add_within_100", "47 + 38 = ?", ""), "85");
        assert_eq!(ans("sub_within_100", "52 − 27 = ?", ""), "25");
        assert_eq!(ans("missing_number", "? − 4 = 9", ""), "13");
        assert_eq!(
            ans("division_remainder", "23 ÷ 4", "What is the remainder?"),
            "3"
        );
        assert_eq!(
            ans(
                "fraction_of_shape",
                "■■■□□",
                "What fraction of the bar is NOT shaded?"
            ),
            "2/5"
        );
        assert_eq!(ans("equivalent_fractions", "2/3 = ?/12", ""), "8");
        assert_eq!(ans("equivalent_fractions", "8/12 = 2/?", ""), "3");
        assert_eq!(ans("simplify_fractions", "8/12 = ?", ""), "2/3");
        assert_eq!(ans("compare_fractions", "3/4 ? 2/3", ""), ">");
        assert_eq!(ans("add_sub_fractions", "1/2 + 1/3 = ?", ""), "5/6");
        assert_eq!(ans("decimals_fractions", "3/4 = ?", ""), "3/4");
        assert_eq!(ans("decimals_fractions", "0.25 = ?", ""), "1/4");
        assert_eq!(ans("percent_to_fraction_decimal", "0.35 = ?%", ""), "35");
        assert_eq!(ans("percent_to_fraction_decimal", "3/4 = ?%", ""), "75");
        assert_eq!(ans("percent_of_number", "25% × 80 = ?", ""), "20");
        assert_eq!(ans("percent_change", "80 € − 25% = ?", ""), "60");
        assert_eq!(ans("percent_change", "80 € → 60 €", ""), "25");
        assert_eq!(ans("ratios", "12:8 = ?", ""), "3:2");
        assert_eq!(ans("ratios", "2:3 = 8:?", ""), "12");
        assert_eq!(ans("proportions", "3 → 12, 5 → ?", ""), "20");
        assert_eq!(ans("add_sub_integers", "−7 − (−3) = ?", ""), "-4");
        assert_eq!(ans("mul_div_integers", "−24 ÷ (−6) = ?", ""), "4");
        assert_eq!(ans("order_of_operations", "3 + 4 × 2 = ?", ""), "11");
        assert_eq!(ans("powers", "2^5 = ?", ""), "32");
        assert_eq!(ans("powers", "3^? = 81", ""), "4");
        assert_eq!(ans("square_roots", "√49 = ?", ""), "7");
        assert_eq!(ans("square_roots", "√20", ""), "4 < √20 < 5");
    }

    #[test]
    fn rejects_garbage() {
        for (k, e) in [
            ("add_within_100", "47 - 38 = ?"),
            ("add_within_100", "abc"),
            ("count_to_20", ""),
            ("division_facts", "7 ÷ 2 = ?"),
            ("square_roots", "√20 = ?"),
            ("skip_counting", "2, 4, 7, ?"),
            ("nope", "1 + 1 = ?"),
        ] {
            assert!(parse(k, e, "").is_none(), "{k}: {e}");
        }
    }
}
