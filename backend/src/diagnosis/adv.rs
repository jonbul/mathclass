//! Worlds 9–11 (algebra II, trigonometry, calculus): a stored question recovered as structured
//! data from its expression, English prompt and figure, and solved independently of the
//! generators (exact polynomials from [`super::poly`]; trigonometry in floating point, rounded
//! to 1 decimal place as documented in docs/API.md, "Rounding and tolerance").

use super::eval;
use super::poly::{self, Poly};
use super::problem::{int_tok, q, Ans};
use crate::answer::Ratio;
use crate::figure::Figure;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "expand_factorise",
    "quadratic_equations",
    "linear_functions",
    "function_values",
    "simultaneous_equations",
    "trig_ratios_right_triangle",
    "find_side",
    "find_angle",
    "special_angles",
    "sine_cosine_rule",
    "limits_basic",
    "derivative_power_rule",
    "tangent_slope",
    "stationary_points",
    "integral_basic",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trig {
    Sin,
    Cos,
    Tan,
}

impl Trig {
    pub fn name(self) -> &'static str {
        match self {
            Trig::Sin => "sin",
            Trig::Cos => "cos",
            Trig::Tan => "tan",
        }
    }

    fn parse(s: &str) -> Option<Trig> {
        Some(match s {
            "sin" => Trig::Sin,
            "cos" => Trig::Cos,
            "tan" => Trig::Tan,
            _ => return None,
        })
    }

    /// Value at `deg` degrees.
    pub fn at_deg(self, deg: f64) -> f64 {
        let r = deg.to_radians();
        match self {
            Trig::Sin => r.sin(),
            Trig::Cos => r.cos(),
            Trig::Tan => r.tan(),
        }
    }
}

/// A side of a right triangle seen from the marked acute angle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Opp,
    Adj,
    Hyp,
}

/// Which solution of a quadratic is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Larger,
    Smaller,
    Both,
}

/// What a derivative question asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivAsk {
    /// `f′(x) = ?x^e`
    Coef(u32),
    /// `f′(x) = c·x^?`
    Exp(i64),
    /// `f′(a) = ?`
    At(i64),
}

/// How a general triangle is solved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    CosSide,
    SinSide,
    CosAngle,
    SinAngle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adv {
    // ------------------------------------------------------------ world 9
    /// `lhs = rhs` with one `?`: the number that makes it an identity.
    Identity {
        lhs: String,
        rhs: String,
    },
    /// Factorised form of a monic quadratic with two integer roots (choice).
    FactorChoice(Poly),
    /// `lhs = rhs` quadratic in x.
    Quadratic {
        poly: Poly,
        which: Which,
    },
    /// The line through two points; `ask_b` = the intercept, else the slope.
    Line {
        p1: (i64, i64),
        p2: (i64, i64),
        ask_b: bool,
    },
    /// Function definitions (name, polynomial) and the asked call, innermost value last:
    /// `f(g(2))` → names ["f", "g"], arg 2.
    FnValue {
        defs: Vec<(char, Poly)>,
        calls: Vec<char>,
        arg: i64,
    },
    /// a·x + b·y = c, twice; `ask_y`.
    Simul {
        eqs: [[i64; 3]; 2],
        ask_y: bool,
    },
    // ------------------------------------------------------------ world 10
    /// All three sides of a right triangle known, a ratio of the marked angle asked.
    TrigRatio {
        f: Trig,
        opp: i64,
        adj: i64,
        hyp: i64,
    },
    /// Right triangle: angle `deg`, one known side, find another.
    RightSide {
        deg: i64,
        known: (Role, i64),
        want: Role,
    },
    /// Right triangle: two known sides, find the marked angle.
    RightAngle {
        a: (Role, i64),
        b: (Role, i64),
    },
    /// `sin 60° = ?` (exact value, as text).
    Special {
        f: Trig,
        deg: i64,
    },
    /// `sin x = √3/2 → x = ?` (degrees).
    SpecialInverse {
        f: Trig,
        value: String,
    },
    /// General triangle; index 0, 1, 2 = A, B, C (sides a = BC, b = CA, c = AB).
    General {
        sides: [Option<i64>; 3],
        angles: [Option<i64>; 3],
        /// (is a side, index)
        unknown: (bool, usize),
    },
    // ------------------------------------------------------------ world 11
    Limit {
        a: i64,
        num: Poly,
        den: Poly,
    },
    Deriv {
        f: Poly,
        ask: DerivAsk,
    },
    Tangent {
        f: Poly,
        a: i64,
        ask_b: bool,
    },
    Stationary {
        f: Poly,
        max: bool,
    },
    Integral {
        f: Poly,
        a: i64,
        b: i64,
    },
}

// ------------------------------------------------------------------ exact helpers

fn ratio_sqrt(r: Ratio) -> Option<Ratio> {
    if r.num < 0 {
        return None;
    }
    let s = |v: i128| {
        let k = (v as f64).sqrt().round() as i128;
        (k * k == v).then_some(k)
    };
    Ratio::new(s(r.num)?, s(r.den)?)
}

/// Rational roots of a polynomial of degree 1 or 2 (ascending, distinct). `None` when there
/// are none, or they are not rational.
pub fn rational_roots(p: &Poly) -> Option<Vec<Ratio>> {
    match p.degree() {
        1 => Some(vec![eval::div(eval::neg(p.coef(0)), p.coef(1))?]),
        2 => {
            let (a, b, c) = (p.coef(2), p.coef(1), p.coef(0));
            let d = eval::sub(eval::mul(b, b)?, eval::mul(eval::int(4), eval::mul(a, c)?)?)?;
            let s = ratio_sqrt(d)?;
            let two_a = eval::mul(eval::int(2), a)?;
            let r1 = eval::div(eval::sub(eval::neg(b), s)?, two_a)?;
            let r2 = eval::div(eval::add(eval::neg(b), s)?, two_a)?;
            let mut v = vec![r1, r2];
            v.sort_by(|x, y| (x.num * y.den).cmp(&(y.num * x.den)));
            v.dedup();
            Some(v)
        }
        _ => None,
    }
}

/// `(x + 2)(x + 3)`: the factor brackets of a monic quadratic, constants ascending.
pub fn factor_text(roots: &[i64]) -> String {
    let mut cs: Vec<i64> = roots.iter().map(|r| -r).collect();
    cs.sort_unstable();
    cs.iter()
        .map(|c| {
            if *c < 0 {
                format!("(x \u{2212} {})", -c)
            } else {
                format!("(x + {c})")
            }
        })
        .collect()
}

/// `{−1/2, 2}`: a solution set, smaller first.
pub fn set_text(roots: &[Ratio]) -> String {
    let parts: Vec<String> = roots.iter().map(|r| super::rs(*r)).collect();
    format!("{{{}}}", parts.join(", "))
}

/// A value in floating point rounded to 1 decimal place, exact.
pub fn round1(v: f64) -> Ratio {
    Ratio::new((v * 10.0).round() as i128, 10).unwrap_or(eval::int(0))
}

/// The documented tolerance of the rounded world 10 answers.
pub fn tol() -> Ratio {
    q(1, 10)
}

/// Exact special values (as written in choices) of sin/cos/tan at 0, 30, 45, 60, 90 degrees.
pub fn special_value(f: Trig, deg: i64) -> Option<&'static str> {
    Some(match (f, deg) {
        (Trig::Sin, 0) | (Trig::Cos, 90) | (Trig::Tan, 0) => "0",
        (Trig::Sin, 30) | (Trig::Cos, 60) => "1/2",
        (Trig::Sin, 45) | (Trig::Cos, 45) => "√2/2",
        (Trig::Sin, 60) | (Trig::Cos, 30) => "√3/2",
        (Trig::Sin, 90) | (Trig::Cos, 0) | (Trig::Tan, 45) => "1",
        (Trig::Tan, 30) => "√3/3",
        (Trig::Tan, 60) => "√3",
        _ => return None,
    })
}

/// The side lengths of a right triangle from the angle at the marked vertex.
pub fn right_side(deg: f64, known: (Role, f64), want: Role) -> f64 {
    let (s, c, t) = (
        Trig::Sin.at_deg(deg),
        Trig::Cos.at_deg(deg),
        Trig::Tan.at_deg(deg),
    );
    // Hypotenuse first, then the wanted side.
    let hyp = match known.0 {
        Role::Hyp => known.1,
        Role::Opp => known.1 / s,
        Role::Adj => known.1 / c,
    };
    match want {
        Role::Hyp => hyp,
        Role::Opp => {
            if known.0 == Role::Adj {
                known.1 * t
            } else {
                hyp * s
            }
        }
        Role::Adj => {
            if known.0 == Role::Opp {
                known.1 / t
            } else {
                hyp * c
            }
        }
    }
}

/// The marked angle (degrees) from two known sides.
pub fn right_angle_from(a: (Role, f64), b: (Role, f64)) -> Option<f64> {
    use Role::*;
    let get = |r: Role| [a, b].iter().find(|s| s.0 == r).map(|s| s.1);
    let v = match (get(Opp), get(Adj), get(Hyp)) {
        (Some(o), Some(d), None) => (o / d).atan(),
        (Some(o), None, Some(h)) if o < h => (o / h).asin(),
        (None, Some(d), Some(h)) if d < h => (d / h).acos(),
        _ => return None,
    };
    Some(v.to_degrees())
}

/// Solve a general triangle for its unknown; also says which rule it takes.
pub fn general_solve(
    sides: &[Option<i64>; 3],
    angles: &[Option<i64>; 3],
    unknown: (bool, usize),
) -> Option<(f64, Method)> {
    let s = |i: usize| sides[i].map(|v| v as f64);
    let mut ang: [Option<f64>; 3] = angles.map(|a| a.map(|v| v as f64));
    // The third angle when two are known.
    let known: Vec<usize> = (0..3).filter(|i| ang[*i].is_some()).collect();
    if known.len() == 2 {
        let missing = (0..3).find(|i| ang[*i].is_none())?;
        ang[missing] = Some(180.0 - ang[known[0]]? - ang[known[1]]?);
    }
    let (is_side, i) = unknown;
    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
    let cosd = |d: f64| Trig::Cos.at_deg(d);
    let sind = |d: f64| Trig::Sin.at_deg(d);
    if is_side {
        if let (Some(ai), Some(sj), Some(sk)) = (angles[i], s(j), s(k)) {
            let v = sj * sj + sk * sk - 2.0 * sj * sk * cosd(ai as f64);
            return (v > 0.0).then(|| (v.sqrt(), Method::CosSide));
        }
        let ai = ang[i]?;
        let o = [j, k]
            .into_iter()
            .find(|o| s(*o).is_some() && ang[*o].is_some())?;
        return Some((s(o)? * sind(ai) / sind(ang[o]?), Method::SinSide));
    }
    if let (Some(si), Some(sj), Some(sk)) = (s(i), s(j), s(k)) {
        let c = (sj * sj + sk * sk - si * si) / (2.0 * sj * sk);
        return (c.abs() < 1.0).then(|| (c.acos().to_degrees(), Method::CosAngle));
    }
    let si = s(i)?;
    let o = [j, k]
        .into_iter()
        .find(|o| s(*o).is_some() && angles[*o].is_some())?;
    let v = si * sind(angles[o]? as f64) / s(o)?;
    // Only the unambiguous case: the asked angle is opposite the shorter side (acute).
    (v < 1.0 && si < s(o)?).then(|| (v.asin().to_degrees(), Method::SinAngle))
}

// ------------------------------------------------------------------ parsing

/// `f(x) = 2x + 1` → ('f', poly).
fn definition(s: &str) -> Option<(char, Poly)> {
    let (l, r) = s.split_once(" = ")?;
    let mut cs = l.chars();
    let name = cs.next()?;
    (cs.as_str() == "(x)" && (name == 'f' || name == 'g')).then_some(())?;
    Some((name, poly::parse(r)?))
}

/// `(1, 3)` → (1, 3).
fn point(s: &str) -> Option<(i64, i64)> {
    let s = s.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (a, b) = s.split_once(", ")?;
    Some((int_tok(a)?, int_tok(b)?))
}

/// `2x + y = 11` → [2, 1, 11] (also `x − 3y = −2`, `y = 2x − 1`, …).
fn lin2(eq: &str) -> Option<[i64; 3]> {
    let (l, r) = eq.split_once(" = ")?;
    // f(x, y) = L − R is linear: f(x, y) = a·x + b·y − c.
    let side = |s: &str, y: i64| poly::parse(&s.replace('y', &format!("({y})")));
    let f = |y: i64| side(l, y)?.sub(&side(r, y)?);
    let (f0, f1) = (f(0)?, f(1)?);
    if f0.degree() > 1 || f1.degree() > 1 {
        return None;
    }
    let a = f0.coef(1);
    let b = eval::sub(f1.coef(0), f0.coef(0))?;
    let c = eval::neg(f0.coef(0));
    let int = |r: Ratio| (r.den == 1).then(|| i64::try_from(r.num).ok()).flatten();
    Some([int(a)?, int(b)?, int(c)?])
}

/// Lengths from a label like `"8 cm"`.
fn len_label(fig: &Figure, key: &str) -> Option<Option<i64>> {
    let l = fig.label(key)?;
    if l == "x" {
        return Some(None);
    }
    let (n, unit) = l.split_once(' ')?;
    (unit == "cm").then_some(())?;
    Some(Some(n.parse().ok()?))
}

/// Triangle parts: (sides a, b, c as label values), (angle labels A, B, C), right angle.
type Parts = ([Option<Option<i64>>; 3], [Option<String>; 3], Option<usize>);

fn triangle_parts(fig: &Figure) -> Option<Parts> {
    let Figure::Triangle {
        right_angle,
        angles,
        ..
    } = fig
    else {
        return None;
    };
    let sides = ["BC", "CA", "AB"].map(|k| len_label(fig, k));
    let angs = ["A", "B", "C"].map(|k| angles.get(k).cloned());
    let ra = match right_angle.as_deref() {
        None => None,
        Some(v) => Some(["A", "B", "C"].iter().position(|c| *c == v)?),
    };
    Some((sides, angs, ra))
}

fn deg_tok(s: &str) -> Option<i64> {
    int_tok(s.strip_suffix('°')?)
}

/// The marked vertex, and per side its role and value (`Some(None)` = the unknown x).
type RightSides = (String, [(Role, Option<Option<i64>>); 3]);

/// Right triangle: the marked vertex, its label and the roles of the three sides.
fn right_triangle(fig: &Figure) -> Option<RightSides> {
    let (sides, angs, ra) = triangle_parts(fig)?;
    let r = ra?;
    let marked: Vec<usize> = (0..3).filter(|i| angs[*i].is_some()).collect();
    let [v] = marked[..] else { return None };
    (v != r).then_some(())?;
    // Side i is opposite vertex i.
    let roles = [0, 1, 2].map(|i| {
        let role = if i == r {
            Role::Hyp
        } else if i == v {
            Role::Opp
        } else {
            Role::Adj
        };
        (role, sides[i])
    });
    Some((angs[v].clone()?, roles))
}

fn roles_known(roles: &[(Role, Option<Option<i64>>); 3]) -> (Vec<(Role, i64)>, Vec<Role>) {
    let mut known = Vec::new();
    let mut xs = Vec::new();
    for (role, v) in roles {
        match v {
            Some(Some(n)) => known.push((*role, *n)),
            Some(None) => xs.push(*role),
            None => {}
        }
    }
    (known, xs)
}

/// Recover a world 9–11 question. `None` for anything unexpected.
pub fn parse(key: &str, e: &str, prompt_en: &str, fig: Option<&Figure>) -> Option<Adv> {
    let e = e.trim();
    let p = prompt_en.to_lowercase();
    Some(match key {
        "expand_factorise" => match e.split_once(" = ") {
            Some((l, r)) => {
                (e.matches('?').count() == 1 && fig.is_none()).then_some(())?;
                let a = Adv::Identity {
                    lhs: l.to_string(),
                    rhs: r.to_string(),
                };
                a.answer()?;
                a
            }
            None => {
                let f = poly::parse(e)?;
                let roots = rational_roots(&f)?;
                (f.degree() == 2
                    && f.coef(2) == eval::int(1)
                    && roots.len() == 2
                    && roots.iter().all(|r| r.den == 1 && r.num != 0))
                .then_some(Adv::FactorChoice(f))?
            }
        },
        "quadratic_equations" => {
            let (l, r) = e.split_once(" = ")?;
            let f = poly::parse(l)?.sub(&poly::parse(r)?)?;
            let which = if p.contains("larger") {
                Which::Larger
            } else if p.contains("smaller") {
                Which::Smaller
            } else if p.contains("solutions") {
                Which::Both
            } else {
                return None;
            };
            (f.degree() == 2 && rational_roots(&f)?.len() == 2)
                .then_some(Adv::Quadratic { poly: f, which })?
        }
        "linear_functions" => {
            let (pts, ask) = match e.split_once(" → ") {
                Some((pts, ask)) => {
                    let (a, b) = pts.split_once("), (")?;
                    ((point(&format!("{a})"))?, point(&format!("({b}"))?), ask)
                }
                None => {
                    let Some(Figure::Graph { points, .. }) = fig else {
                        return None;
                    };
                    let [a, b] = &points[..] else { return None };
                    let int = |v: f64| (v.fract() == 0.0 && v.abs() < 1e6).then_some(v as i64);
                    (((int(a.x)?, int(a.y)?), (int(b.x)?, int(b.y)?)), e)
                }
            };
            let ask_b = match ask {
                "m = ?" => false,
                "b = ?" => true,
                _ => return None,
            };
            (pts.0 .0 != pts.1 .0).then_some(Adv::Line {
                p1: pts.0,
                p2: pts.1,
                ask_b,
            })?
        }
        "function_values" => {
            let (defs, call) = e.split_once(" → ")?;
            let defs: Option<Vec<(char, Poly)>> = defs.split(", ").map(definition).collect();
            let defs = defs?;
            let mut call = call.strip_suffix(" = ?")?;
            let mut calls = Vec::new();
            while let Some(c) = call.chars().next().filter(|c| c.is_ascii_alphabetic()) {
                defs.iter().any(|d| d.0 == c).then_some(())?;
                calls.push(c);
                call = call[1..].strip_prefix('(')?.strip_suffix(')')?;
            }
            (!calls.is_empty() && calls.len() <= 2).then_some(())?;
            Adv::FnValue {
                defs,
                calls,
                arg: int_tok(call)?,
            }
        }
        "simultaneous_equations" => {
            let (eqs, ask) = e.split_once(" → ")?;
            let (e1, e2) = eqs.split_once(", ")?;
            let ask_y = match ask {
                "x = ?" => false,
                "y = ?" => true,
                _ => return None,
            };
            let a = Adv::Simul {
                eqs: [lin2(e1)?, lin2(e2)?],
                ask_y,
            };
            a.answer()?;
            a
        }
        "trig_ratios_right_triangle" => {
            let f = e
                .strip_suffix(" θ = ?")
                .and_then(Trig::parse)
                .filter(|_| fig.is_some())?;
            let (label, roles) = right_triangle(fig?)?;
            (label == "θ").then_some(())?;
            let (known, xs) = roles_known(&roles);
            (known.len() == 3 && xs.is_empty()).then_some(())?;
            let get = |r: Role| known.iter().find(|k| k.0 == r).map(|k| k.1);
            let (opp, adj, hyp) = (get(Role::Opp)?, get(Role::Adj)?, get(Role::Hyp)?);
            (opp * opp + adj * adj == hyp * hyp).then_some(Adv::TrigRatio { f, opp, adj, hyp })?
        }
        "find_side" | "find_angle" => {
            (e == "x = ?").then_some(())?;
            let (label, roles) = right_triangle(fig?)?;
            let (known, xs) = roles_known(&roles);
            if key == "find_side" {
                let [k] = known[..] else { return None };
                let [want] = xs[..] else { return None };
                let deg = deg_tok(&label).filter(|d| (1..90).contains(d))?;
                Adv::RightSide {
                    deg,
                    known: k,
                    want,
                }
            } else {
                (label == "x" && xs.is_empty()).then_some(())?;
                let [a, b] = known[..] else { return None };
                right_angle_from((a.0, a.1 as f64), (b.0, b.1 as f64))?;
                Adv::RightAngle { a, b }
            }
        }
        "special_angles" => {
            if let Some((l, r)) = e.split_once(" → ") {
                (r == "x = ?").then_some(())?;
                let (f, rest) = l.split_once(" x = ")?;
                let f = Trig::parse(f)?;
                let a = Adv::SpecialInverse {
                    f,
                    value: rest.to_string(),
                };
                a.answer()?;
                a
            } else {
                let (f, rest) = e.strip_suffix(" = ?")?.split_once(' ')?;
                let f = Trig::parse(f)?;
                let deg = deg_tok(rest)?;
                special_value(f, deg)?;
                Adv::Special { f, deg }
            }
        }
        "sine_cosine_rule" => {
            (e == "x = ?").then_some(())?;
            let (sides, angs, ra) = triangle_parts(fig?)?;
            ra.is_none().then_some(())?;
            let mut unknown = None;
            let mut s = [None; 3];
            let mut a = [None; 3];
            for i in 0..3 {
                match sides[i] {
                    Some(Some(v)) => s[i] = Some(v),
                    Some(None) => unknown = unknown.xor(Some((true, i))),
                    None => {}
                }
                match angs[i].as_deref() {
                    Some("x") => unknown = unknown.xor(Some((false, i))),
                    Some(t) => a[i] = Some(deg_tok(t)?),
                    None => {}
                }
            }
            let g = Adv::General {
                sides: s,
                angles: a,
                unknown: unknown?,
            };
            g.answer()?;
            g
        }
        "limits_basic" => {
            let rest = e.strip_prefix("lim x→")?.strip_suffix(" = ?")?;
            let (a, body) = rest.split_once(' ')?;
            let a = int_tok(a)?;
            let (num, den) = match split_quotient(body) {
                Some((n, d)) => (n, d),
                None => (bracketed(body)?, "1".to_string()),
            };
            let l = Adv::Limit {
                a,
                num: poly::parse(&num)?,
                den: poly::parse(&den)?,
            };
            l.answer()?;
            l
        }
        "derivative_power_rule" => {
            let (def, ask) = e.split_once(" → ")?;
            let (name, f) = definition(def)?;
            (name == 'f').then_some(())?;
            let ask = if let Some(a) = ask.strip_prefix("f′(x) = ?x") {
                let e = match a {
                    "" => 1,
                    _ => a.strip_prefix('^')?.parse().ok()?,
                };
                DerivAsk::Coef(e)
            } else if let Some(c) = ask.strip_prefix("f′(x) = ") {
                let c = c.strip_suffix("x^?")?;
                DerivAsk::Exp(if c.is_empty() { 1 } else { int_tok(c)? })
            } else {
                let a = ask.strip_prefix("f′(")?.strip_suffix(") = ?")?;
                DerivAsk::At(int_tok(a)?)
            };
            if !matches!(ask, DerivAsk::At(_)) {
                // Only single terms a·x^n.
                (f.0.iter().filter(|c| c.num != 0).count() == 1 && f.degree() >= 2).then_some(())?;
            }
            let d = Adv::Deriv { f, ask };
            d.answer()?;
            d
        }
        "tangent_slope" => {
            let (given, ask) = e.split_once(" → ")?;
            let (def, at) = given.split_once(", x = ")?;
            let (name, f) = definition(def)?;
            (name == 'f').then_some(())?;
            let ask_b = match ask {
                "m = ?" => false,
                "b = ?" => true,
                _ => return None,
            };
            Adv::Tangent {
                f,
                a: int_tok(at)?,
                ask_b,
            }
        }
        "stationary_points" => {
            let (def, ask) = e.split_once(" → ")?;
            (ask == "x = ?").then_some(())?;
            let (name, f) = definition(def)?;
            (name == 'f').then_some(())?;
            let max = if p.contains("maximum") {
                true
            } else if p.contains("minimum") {
                false
            } else {
                return None;
            };
            let s = Adv::Stationary { f, max };
            s.answer()?;
            s
        }
        "integral_basic" => {
            let rest = e.strip_prefix("∫_")?.strip_suffix(" dx = ?")?;
            let (a, rest) = rest.split_once('^')?;
            let (b, body) = rest.split_once(' ')?;
            Adv::Integral {
                f: poly::parse(&bracketed(body)?)?,
                a: int_tok(a)?,
                b: int_tok(b)?,
            }
        }
        _ => return None,
    })
}

/// `(…)` → the inside, when the brackets enclose everything.
fn bracketed(s: &str) -> Option<String> {
    let inner = s.strip_prefix('(')?.strip_suffix(')')?;
    // The first bracket must close at the very end.
    let mut depth = 0i32;
    for c in inner.chars() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            _ => {}
        }
    }
    (depth == 0).then(|| inner.to_string())
}

/// `(N)/(D)` → (N, D).
fn split_quotient(s: &str) -> Option<(String, String)> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let rest = s[i + 1..].strip_prefix('/')?;
                    return Some((bracketed(&s[..=i])?, bracketed(rest)?));
                }
            }
            _ => {}
        }
    }
    None
}

// ------------------------------------------------------------------ solving

impl Adv {
    /// The value of `f(g(…(arg)))` for a list of calls (outermost first).
    pub fn call_value(defs: &[(char, Poly)], calls: &[char], arg: i64) -> Option<Ratio> {
        let mut v = eval::int(arg);
        for c in calls.iter().rev() {
            let f = &defs.iter().find(|d| d.0 == *c)?.1;
            v = f.at(v)?;
        }
        Some(v)
    }

    /// Solutions (x, y) of a 2 × 2 system with a unique solution.
    pub fn simul_solution(eqs: &[[i64; 3]; 2]) -> Option<(Ratio, Ratio)> {
        let [[a, b, c], [d, e, f]] = *eqs;
        let det = a * e - b * d;
        (det != 0).then_some(())?;
        Some((q(c * e - b * f, det), q(a * f - c * d, det)))
    }

    /// The slope and intercept of the line through two points.
    pub fn line(p1: (i64, i64), p2: (i64, i64)) -> Option<(Ratio, Ratio)> {
        let m = q(p2.1 - p1.1, p2.0 - p1.0);
        (p2.0 != p1.0).then_some(())?;
        let b = eval::sub(eval::int(p1.1), eval::mul(m, eval::int(p1.0))?)?;
        Some((m, b))
    }

    /// The `k` that makes `lhs = rhs` (with `?` = k) an identity in x.
    pub fn identity_value(lhs: &str, rhs: &str) -> Option<Ratio> {
        let side = |k: &str| -> Option<Poly> {
            poly::parse(&lhs.replace('?', k))?.sub(&poly::parse(&rhs.replace('?', k))?)
        };
        let d0 = side("(0)")?;
        let d1 = side("(1)")?;
        let slope = d1.sub(&d0)?;
        let i = (0..=slope.degree()).find(|i| slope.coef(*i).num != 0)?;
        let k = eval::div(eval::neg(d0.coef(i)), slope.coef(i))?;
        // It really is an identity with that k.
        let ks = format!("({})", super::rs(k).replace('\u{2212}', "0 \u{2212} "));
        side(&ks)?.is_zero().then_some(k)
    }

    /// The stationary points (x of max, x of min) of a quadratic or cubic.
    pub fn stationary(f: &Poly) -> Option<(Option<Ratio>, Option<Ratio>)> {
        let d = f.deriv();
        let roots = rational_roots(&d)?;
        let dd = d.deriv();
        let (mut max, mut min) = (None, None);
        for r in roots {
            let s = dd.at(r)?;
            match s.num.signum() {
                -1 => max = Some(r),
                1 => min = Some(r),
                _ => return None,
            }
        }
        Some((max, min))
    }

    pub fn answer(&self) -> Option<Ans> {
        let num = |r: Ratio| Some(Ans::Num(r));
        match self {
            Adv::Identity { lhs, rhs } => num(Adv::identity_value(lhs, rhs)?),
            Adv::FactorChoice(f) => {
                let roots: Vec<i64> = rational_roots(f)?.iter().map(|r| r.num as i64).collect();
                Some(Ans::Text(factor_text(&roots)))
            }
            Adv::Quadratic { poly, which } => {
                let r = rational_roots(poly)?;
                match which {
                    Which::Larger => num(r[1]),
                    Which::Smaller => num(r[0]),
                    Which::Both => Some(Ans::Text(set_text(&r))),
                }
            }
            Adv::Line { p1, p2, ask_b } => {
                let (m, b) = Adv::line(*p1, *p2)?;
                num(if *ask_b { b } else { m })
            }
            Adv::FnValue { defs, calls, arg } => num(Adv::call_value(defs, calls, *arg)?),
            Adv::Simul { eqs, ask_y } => {
                let (x, y) = Adv::simul_solution(eqs)?;
                num(if *ask_y { y } else { x })
            }
            Adv::TrigRatio { f, opp, adj, hyp } => num(match f {
                Trig::Sin => q(*opp, *hyp),
                Trig::Cos => q(*adj, *hyp),
                Trig::Tan => q(*opp, *adj),
            }),
            Adv::RightSide { deg, known, want } => num(round1(right_side(
                *deg as f64,
                (known.0, known.1 as f64),
                *want,
            ))),
            Adv::RightAngle { a, b } => num(round1(right_angle_from(
                (a.0, a.1 as f64),
                (b.0, b.1 as f64),
            )?)),
            Adv::Special { f, deg } => Some(Ans::Text(special_value(*f, *deg)?.to_string())),
            Adv::SpecialInverse { f, value } => {
                let deg = (0..=90)
                    .step_by(15)
                    .filter(|d| special_value(*f, *d) == Some(value.as_str()))
                    .collect::<Vec<_>>();
                let [d] = deg[..] else { return None };
                num(eval::int(d))
            }
            Adv::General {
                sides,
                angles,
                unknown,
            } => num(round1(general_solve(sides, angles, *unknown)?.0)),
            Adv::Limit { a, num: n, den } => {
                let (mut n, mut d) = (n.clone(), den.clone());
                let a = eval::int(*a);
                for _ in 0..4 {
                    if d.at(a)?.num != 0 {
                        return Some(Ans::Num(eval::div(n.at(a)?, d.at(a)?)?));
                    }
                    if n.at(a)?.num != 0 {
                        return None;
                    }
                    n = n.div_root(a)?;
                    d = d.div_root(a)?;
                }
                None
            }
            Adv::Deriv { f, ask } => {
                let d = f.deriv();
                match ask {
                    DerivAsk::Coef(e) => num(d.coef(*e as usize)),
                    DerivAsk::Exp(c) => {
                        let e = d.degree();
                        (d.coef(e) == eval::int(*c)).then(|| Ans::Num(eval::int(e as i64)))
                    }
                    DerivAsk::At(a) => num(d.at_int(*a)?),
                }
            }
            Adv::Tangent { f, a, ask_b } => {
                let m = f.deriv().at_int(*a)?;
                if *ask_b {
                    num(eval::sub(f.at_int(*a)?, eval::mul(m, eval::int(*a))?)?)
                } else {
                    num(m)
                }
            }
            Adv::Stationary { f, max } => {
                let (mx, mn) = Adv::stationary(f)?;
                num(if *max { mx? } else { mn? })
            }
            Adv::Integral { f, a, b } => {
                let g = f.antideriv()?;
                num(eval::sub(g.at_int(*b)?, g.at_int(*a)?)?)
            }
        }
    }

    /// The tolerance of the answer (world 10 rounded values), if any.
    pub fn tolerance(&self) -> Option<Ratio> {
        matches!(
            self,
            Adv::RightSide { .. } | Adv::RightAngle { .. } | Adv::General { .. }
        )
        .then(tol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ans(key: &str, e: &str, p: &str) -> String {
        parse(key, e, p, None)
            .unwrap_or_else(|| panic!("{key}: no parse {e}"))
            .answer()
            .unwrap()
            .to_answer_string()
    }

    #[test]
    fn solves_examples() {
        let k = "expand_factorise";
        assert_eq!(ans(k, "(x + 3)(x + 4) = x^2 + ?x + 12", ""), "7");
        assert_eq!(ans(k, "(x + 3)(x − 5) = x^2 − 2x + ?", ""), "-15");
        assert_eq!(ans(k, "(x + 3)(x − 5) = x^2 + ?x − 15", ""), "-2");
        assert_eq!(ans(k, "x^2 − x − 12 = (x + 3)(x + ?)", ""), "-4");
        assert_eq!(ans(k, "6x + 15 = ?(2x + 5)", ""), "3");
        assert_eq!(ans(k, "x^2 + 5x + 6", ""), "(x + 2)(x + 3)");
        assert_eq!(ans(k, "x^2 + 2x − 15", ""), "(x \u{2212} 3)(x + 5)");
        // Not an identity for any number.
        assert!(parse(k, "(x + 3)(x + 4) = x^2 + ?x + 13", "", None).is_none());
        let k = "quadratic_equations";
        assert_eq!(ans(k, "2x^2 − 3x − 2 = 0", "the smaller solution"), "-1/2");
        assert_eq!(ans(k, "x^2 + 6x = 16", "Give the larger solution"), "2");
        assert_eq!(
            ans(k, "x^2 = 49", "Which are the solutions?"),
            "{\u{2212}7, 7}"
        );
        assert_eq!(ans("linear_functions", "(1, 3), (3, 7) → m = ?", ""), "2");
        assert_eq!(ans("linear_functions", "(−2, 5), (2, −3) → b = ?", ""), "1");
        let k = "function_values";
        assert_eq!(ans(k, "f(x) = x^2 − 3x → f(−2) = ?", ""), "10");
        assert_eq!(
            ans(k, "f(x) = 2x + 1, g(x) = x^2 − 3 → f(g(2)) = ?", ""),
            "3"
        );
        assert_eq!(
            ans(k, "f(x) = 2x + 1, g(x) = x^2 − 3 → g(f(2)) = ?", ""),
            "22"
        );
        let k = "simultaneous_equations";
        assert_eq!(ans(k, "x + y = 10, x − y = 4 → x = ?", ""), "7");
        assert_eq!(ans(k, "3x + 2y = 16, 2x − 3y = −11 → y = ?", ""), "5");
        let k = "special_angles";
        assert_eq!(ans(k, "sin 60° = ?", ""), "√3/2");
        assert_eq!(ans(k, "tan 30° = ?", ""), "√3/3");
        assert_eq!(ans(k, "cos x = 1/2 → x = ?", ""), "60");
        let k = "limits_basic";
        assert_eq!(ans(k, "lim x→3 (x^2 − 9)/(x − 3) = ?", ""), "6");
        assert_eq!(ans(k, "lim x→2 (x^2 + 3x − 1) = ?", ""), "9");
        assert_eq!(ans(k, "lim x→−1 (x^2 − 1)/(x^2 + x) = ?", ""), "2");
        assert_eq!(ans(k, "lim x→2 (x^2 − 4)/(x^2 − x − 2) = ?", ""), "4/3");
        let k = "derivative_power_rule";
        assert_eq!(ans(k, "f(x) = 4x^3 → f′(x) = ?x^2", ""), "12");
        assert_eq!(ans(k, "f(x) = 4x^3 → f′(x) = 12x^?", ""), "2");
        assert_eq!(ans(k, "f(x) = 3x^2 → f′(x) = 6x^?", ""), "1");
        assert_eq!(ans(k, "f(x) = x^3 − 2x^2 + 5 → f′(2) = ?", ""), "4");
        let k = "tangent_slope";
        assert_eq!(ans(k, "f(x) = x^2 − 4x + 3, x = 3 → m = ?", ""), "2");
        assert_eq!(ans(k, "f(x) = x^2 − 4x + 3, x = 3 → b = ?", ""), "-6");
        let k = "stationary_points";
        assert_eq!(ans(k, "f(x) = x^2 − 6x + 5 → x = ?", "the minimum"), "3");
        assert_eq!(
            ans(k, "f(x) = 2x^3 − 9x^2 + 12x → x = ?", "the maximum"),
            "1"
        );
        assert_eq!(
            ans(k, "f(x) = 2x^3 − 9x^2 + 12x → x = ?", "the minimum"),
            "2"
        );
        assert!(parse(k, "f(x) = x^2 − 6x + 5 → x = ?", "the maximum", None).is_none());
        let k = "integral_basic";
        assert_eq!(ans(k, "∫_0^2 (3x^2 + 1) dx = ?", ""), "10");
        assert_eq!(ans(k, "∫_1^3 (x^2) dx = ?", ""), "26/3");
        assert_eq!(ans(k, "∫_−1^2 (x^2 − 2x) dx = ?", ""), "0");
    }

    #[test]
    fn triangles() {
        // 3-4-5 with the right angle at B, θ at A: opposite BC = 3.
        assert!((right_side(30.0, (Role::Hyp, 10.0), Role::Opp) - 5.0).abs() < 1e-9);
        assert!((right_side(45.0, (Role::Adj, 7.0), Role::Opp) - 7.0).abs() < 1e-9);
        assert!((right_side(60.0, (Role::Opp, 6.0), Role::Hyp) - 6.928203).abs() < 1e-6);
        let a = right_angle_from((Role::Opp, 1.0), (Role::Hyp, 2.0)).unwrap();
        assert!((a - 30.0).abs() < 1e-9);
        // Cosine rule: b = 5, c = 7, A = 60° → a² = 25 + 49 − 35 = 39.
        let (v, m) = general_solve(
            &[None, Some(5), Some(7)],
            &[Some(60), None, None],
            (true, 0),
        )
        .unwrap();
        assert_eq!(m, Method::CosSide);
        assert!((v - 39f64.sqrt()).abs() < 1e-9);
        // 3 sides: 3, 5, 7 → the angle opposite 7 is 120°.
        let (v, m) = general_solve(
            &[Some(3), Some(5), Some(7)],
            &[None, None, None],
            (false, 2),
        )
        .unwrap();
        assert_eq!(m, Method::CosAngle);
        assert!((v - 120.0).abs() < 1e-9);
        assert_eq!(round1(5.7357), Ratio::new(57, 10).unwrap());
        assert_eq!(round1(30.0), eval::int(30));
    }
}
