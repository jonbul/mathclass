//! World 18 (cycle 48, the study of functions): a stored question recovered from its expression,
//! English prompt and drawing (docs/API.md "World 18 notation"), solved exactly, plus the mistake
//! heuristics. The words of the choices (`+∞`, `max:2`, `grows:x > 1`…) live in
//! `generators::world18`.

use super::adv::set_text;
use super::algebra3::real_roots;
use super::poly::{self, Poly};
use super::problem::Ans;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::Ratio;
use crate::figure::{Figure, LineKind};
use crate::l10n::L10n;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "function_domain",
    "limits_infinity",
    "asymptotes",
    "growth_intervals",
    "curvature_inflection",
    "complete_graph",
    "area_between_curves",
];

pub const PLUS_INF: &str = "+∞";
pub const MINUS_INF: &str = "−∞";

type Q = Ratio;

/// A rational function: numerator over denominator (1 for a polynomial).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rat {
    pub num: Poly,
    pub den: Poly,
}

/// A function whose domain is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fx {
    Rat(Rat),
    /// √p
    Root(Poly),
    /// (√p)/d
    RootOver(Poly, Poly),
    /// 1/√p
    OverRoot(Poly),
    /// ln p
    Ln(Poly),
}

/// Where x goes in a limit: ±∞, or a whole number from the right (+1) or from the left (−1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    Inf(i64),
    Side(i64, i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Func {
    /// The value(s) of x outside the domain.
    Excluded(Rat),
    Domain(Fx),
    CutX(Rat),
    CutY(Rat),
    Limit(Rat, To),
    Vertical(Rat),
    Horizontal(Rat),
    Oblique(Rat),
    Asymptotes(Rat),
    /// What f does at a point.
    Behaviour(Poly, i64),
    /// The whole interval where f grows (falls), or opens upwards (downwards): `d` is f′ or f″.
    Interval {
        d: Poly,
        up: bool,
        second: bool,
    },
    /// f′ is given: the x of the maximum or minimum.
    Extreme(Poly, bool),
    /// The y of the maximum or minimum of f.
    ExtremeValue(Poly, bool),
    /// The x of the inflection point; f″ and, when it is given, f.
    Inflection(Poly, Option<Poly>),
    InflectionPoint(Poly),
    Opening(Poly, i64),
    /// Which of the drawn graphs is this function's.
    PickGraph(Rat, Vec<Rat>),
    /// Which function is drawn.
    PickFunction(Rat),
    /// Which statement is true.
    Statement(Rat),
    Region(Poly, Poly),
    Integral(Poly, Poly),
    Area(Poly, Poly),
}

// ------------------------------------------------------------------ reading and writing

fn one() -> Poly {
    Poly::constant(eval::int(1))
}

fn whole(v: Q) -> Option<i64> {
    (v.den == 1).then_some(v.num as i64)
}

pub fn parse_rat(s: &str) -> Option<Rat> {
    let mut depth = 0;
    let cut = s.char_indices().find(|(_, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        depth == 0 && *c == '/'
    });
    let (num, den) = match cut {
        Some((i, _)) => (poly::parse(&s[..i])?, poly::parse(&s[i + 1..])?),
        None => (poly::parse(s)?, one()),
    };
    (!den.is_zero()).then_some(Rat { num, den })
}

fn parse_fx(s: &str) -> Option<Fx> {
    let inner = |s: &str| poly::parse(s.strip_prefix('(')?.strip_suffix(')')?);
    if let Some(p) = s.strip_prefix("ln") {
        return inner(p).map(Fx::Ln);
    }
    if let Some(p) = s.strip_prefix("1/√") {
        return inner(p).map(Fx::OverRoot);
    }
    if let Some(p) = s.strip_prefix("(√") {
        let (p, d) = p.split_once(")/")?;
        return Some(Fx::RootOver(inner(p)?, inner(d)?));
    }
    if let Some(p) = s.strip_prefix('√') {
        return inner(p).map(Fx::Root);
    }
    parse_rat(s).map(Fx::Rat)
}

impl Rat {
    pub fn from_ints(num: &[i64], den: &[i64]) -> Rat {
        Rat {
            num: Poly::from_ints(num),
            den: Poly::from_ints(den),
        }
    }

    pub fn is_poly(&self) -> bool {
        self.den.degree() == 0
    }

    /// `(2x + 1)/(x − 3)`, `6/(x − 3)`, `x^2 − 3`.
    pub fn text(&self) -> String {
        let t = |p: &Poly| poly::text(p).unwrap_or_default();
        if self.is_poly() {
            return t(&self.num);
        }
        if self.num.degree() == 0 {
            return format!("{}/({})", t(&self.num), t(&self.den));
        }
        format!("({})/({})", t(&self.num), t(&self.den))
    }

    /// Different zeros of the denominator, ascending.
    fn excluded(&self) -> Option<Vec<Q>> {
        if self.is_poly() {
            return Some(vec![]);
        }
        real_roots(&self.den)
    }

    /// Quotient and remainder of the polynomial division.
    fn divide(&self) -> Option<(Poly, Poly)> {
        let (mut rest, d) = (self.num.clone(), &self.den);
        let mut quot = Poly::default();
        while !rest.is_zero() && rest.degree() >= d.degree() {
            let k = rest.degree() - d.degree();
            let c = eval::div(rest.coef(rest.degree()), d.coef(d.degree()))?;
            let term = Poly::from_ints(&[0, 1]).pow(k as u32)?.scale(c)?;
            quot = quot.add(&term)?;
            rest = rest.sub(&term.mul(d)?)?;
        }
        Some((quot, rest))
    }

    /// The horizontal (degree 0) or oblique (degree 1) asymptote.
    pub fn end_line(&self) -> Option<Poly> {
        if self.is_poly() {
            return None;
        }
        self.divide().map(|d| d.0).filter(|q| q.degree() <= 1)
    }

    /// Zeros of the denominator where the function goes to ±∞ (not the shared zeros).
    pub fn verticals(&self) -> Option<Vec<Q>> {
        let v = self.excluded()?;
        // (With a shared simple zero the function has a hole there.)
        Some(
            v.into_iter()
                .filter(|a| self.num.at(*a).is_none_or(|y| y.num != 0))
                .collect(),
        )
    }

    fn at(&self, x: Q) -> Option<Q> {
        eval::div(self.num.at(x)?, self.den.at(x)?)
    }

    /// The limit as an answer: a number or `+∞` / `−∞`.
    fn limit(&self, to: To) -> Option<Ans> {
        let inf = |s: i64| Ans::Text(if s > 0 { PLUS_INF } else { MINUS_INF }.to_string());
        match to {
            To::Inf(side) => {
                let (a, b) = (self.num.degree(), self.den.degree());
                let q = eval::div(self.num.coef(a), self.den.coef(b))?;
                Some(match a.cmp(&b) {
                    std::cmp::Ordering::Less => Ans::Num(eval::int(0)),
                    std::cmp::Ordering::Equal => Ans::Num(q),
                    std::cmp::Ordering::Greater => {
                        let odd = (a - b) % 2 == 1 && side < 0;
                        inf(q.num.signum() as i64 * if odd { -1 } else { 1 })
                    }
                })
            }
            To::Side(a, side) => {
                let top = self.num.at_int(a)?;
                (self.den.at_int(a)?.num == 0 && top.num != 0).then_some(())?;
                // The first derivative of the denominator that is not 0 there gives its sign.
                let (mut d, mut s) = (self.den.clone(), 1);
                while d.at_int(a)?.num == 0 {
                    d = d.deriv();
                    s *= side;
                }
                Some(inf(
                    (top.num.signum() * d.at_int(a)?.num.signum()) as i64 * s
                ))
            }
        }
    }
}

/// `x = −2, x = 2, y = 0`.
pub fn asymptotes_text(f: &Rat) -> Option<String> {
    let mut v: Vec<String> = f
        .verticals()?
        .iter()
        .map(|a| format!("x = {}", rs(*a)))
        .collect();
    v.push(line_text(&f.end_line()?)?);
    Some(v.join(", "))
}

/// `y = 2`, `y = x + 1`.
fn line_text(p: &Poly) -> Option<String> {
    Some(format!("y = {}", poly::text(p)?))
}

/// The zero of a linear polynomial, and whether it is positive to its right.
fn border(p: &Poly) -> Option<(Q, bool)> {
    (p.degree() == 1).then_some(())?;
    Some((
        eval::div(eval::neg(p.coef(0)), p.coef(1))?,
        p.coef(1).num > 0,
    ))
}

fn side_text(p: &Poly, strict: bool, flip: bool) -> Option<String> {
    let (r, right) = border(p)?;
    let sign = match (right != flip, strict) {
        (true, true) => ">",
        (true, false) => "≥",
        (false, true) => "<",
        (false, false) => "≤",
    };
    Some(format!("x {sign} {}", rs(r)))
}

fn not_equal(v: &[Q]) -> String {
    let v: Vec<String> = v.iter().map(|r| format!("x ≠ {}", rs(*r))).collect();
    v.join(", ")
}

/// The domain as conditions on x; `all_reals` when there are none.
pub fn domain_text(f: &Fx) -> Option<String> {
    match f {
        Fx::Rat(r) => {
            let v = r.excluded()?;
            Some(if v.is_empty() {
                "all_reals".into()
            } else {
                not_equal(&v)
            })
        }
        Fx::Root(p) => side_text(p, false, false),
        Fx::OverRoot(p) | Fx::Ln(p) => side_text(p, true, false),
        Fx::RootOver(p, d) => {
            let (r, right) = border(p)?;
            let (s, _) = border(d)?;
            let inside = eval::sub(s, r)?.num.signum() == if right { 1 } else { -1 };
            let base = side_text(p, false, false)?;
            Some(if inside {
                format!("{base}, {}", not_equal(&[s]))
            } else {
                base
            })
        }
    }
}

/// The function drawn in a graph: its polynomial, or the one that goes with its asymptotes and
/// the points of its curves.
pub fn drawn(fig: &Figure) -> Option<Rat> {
    let Figure::Graph {
        poly,
        lines,
        curves,
        ..
    } = fig
    else {
        return None;
    };
    if let Some(cs) = poly {
        let ints: Vec<i64> = cs.iter().map(|c| *c as i64).collect();
        return Some(Rat::from_ints(&ints, &[1]));
    }
    let c = lines.iter().find(|l| l.kind == LineKind::Vertical)?.at;
    let end = lines.iter().find(|l| l.kind != LineKind::Vertical)?;
    let line = [end.at, end.slope.unwrap_or(0)];
    // y = line + r/(x − c), with r read about one unit away from x = c.
    let p = curves
        .iter()
        .flat_map(|k| &k.points)
        .find(|p| (p[0] - c as f64).abs() >= 0.9 && (p[0] - c as f64).abs() < 1.6)?;
    let r = (p[1] - line[0] as f64 - line[1] as f64 * p[0]) * (p[0] - c as f64);
    let den = Poly::from_ints(&[-c, 1]);
    let num = Poly::from_ints(&line)
        .mul(&den)?
        .add(&Poly::constant(eval::int(r.round() as i64)))?;
    Some(Rat { num, den })
}

// ------------------------------------------------------------------ features of a function

/// `x > 2`, `x < 2`, `−1 < x < 3` as its ends (`None` = no end).
fn interval(s: &str) -> Option<(Option<Q>, Option<Q>)> {
    let num = |t: &str| crate::answer::parse_number(&t.replace('\u{2212}', "-"));
    if let Some(a) = s.strip_prefix("x > ") {
        return Some((Some(num(a)?), None));
    }
    if let Some(b) = s.strip_prefix("x < ") {
        return Some((None, Some(num(b)?)));
    }
    let (a, b) = s.split_once(" < x < ")?;
    Some((Some(num(a)?), Some(num(b)?)))
}

/// Is `d` positive (negative with `sign` −1) in the whole interval?
fn has_sign(d: &Poly, sign: i128, (a, b): (Option<Q>, Option<Q>)) -> Option<bool> {
    let mut cuts = real_roots(d)?;
    cuts.extend(a);
    cuts.extend(b);
    cuts.sort_by_key(|q| q.num * 60 / q.den);
    let (lo, hi) = (*cuts.first()?, *cuts.last()?);
    let mut tries = vec![eval::sub(lo, eval::int(1))?, eval::add(hi, eval::int(1))?];
    for w in cuts.windows(2) {
        tries.push(eval::div(eval::add(w[0], w[1])?, eval::int(2))?);
    }
    let less = |p: Q, q: Q| p.num * q.den < q.num * p.den;
    let inside = |x: &Q| a.is_none_or(|a| less(a, *x)) && b.is_none_or(|b| less(*x, b));
    let vals: Option<Vec<Q>> = tries.into_iter().filter(inside).map(|x| d.at(x)).collect();
    Some(vals?.iter().all(|v| v.num.signum() == sign))
}

/// Is the statement (`max:2`, `horizontal:3`, `grows:x > 1`…) true of f?
pub fn holds(code: &str, f: &Rat) -> Option<bool> {
    let (kind, arg) = code.split_once(':')?;
    let num = || crate::answer::parse_number(&arg.replace('\u{2212}', "-"));
    match kind {
        "vertical" => return Some(f.verticals()?.contains(&num()?)),
        "horizontal" => {
            return Some(f.end_line() == Some(Poly::constant(num()?).add(&Poly::default())?))
        }
        "cuts_y" => return Some(f.at(eval::int(0)) == Some(num()?)),
        "cuts_x" => return Some(f.at(num()?).is_some_and(|y| y.num == 0)),
        _ => {}
    }
    f.is_poly().then_some(())?;
    let (d1, d2) = (f.num.deriv(), f.num.deriv().deriv());
    let sign = |p: &Poly, x: Q| p.at(x).map(|v| v.num.signum());
    Some(match kind {
        "max" => sign(&d1, num()?)? == 0 && sign(&d2, num()?)? < 0,
        "min" => sign(&d1, num()?)? == 0 && sign(&d2, num()?)? > 0,
        "inflection" => sign(&d2, num()?)? == 0 && sign(&d2.deriv(), num()?)? != 0,
        "grows" => has_sign(&d1, 1, interval(arg)?)?,
        "falls" => has_sign(&d1, -1, interval(arg)?)?,
        "up" => has_sign(&d2, 1, interval(arg)?)?,
        "down" => has_sign(&d2, -1, interval(arg)?)?,
        _ => return None,
    })
}

/// The interval between (or beyond) the zeros of `d` where it has the sign asked for: the one
/// between two zeros, or the side of a single zero.
fn sign_interval(d: &Poly, up: bool) -> Option<String> {
    let v = real_roots(d)?;
    let t = |q: &Q| rs(*q);
    let sign = if up { 1 } else { -1 };
    let options = match &v[..] {
        [a] => vec![format!("x < {}", t(a)), format!("x > {}", t(a))],
        [a, b] => vec![format!("{} < x < {}", t(a), t(b))],
        _ => return None,
    };
    options
        .into_iter()
        .find(|s| interval(s).and_then(|i| has_sign(d, sign, i)) == Some(true))
}

/// Points (x, f(x)) where the derivative `d` of f changes its sign.
fn turning(f: &Poly, d: &Poly) -> Option<Vec<(Q, Q)>> {
    real_roots(d)?
        .into_iter()
        .map(|x| Some((x, f.at(x)?)))
        .collect()
}

fn pt((x, y): (Q, Q)) -> String {
    format!("({}, {})", rs(x), rs(y))
}

/// What to look at in the graph of f: its vertex, its maximum and minimum, or its asymptotes.
pub fn features(f: &Rat) -> Option<L10n> {
    if !f.is_poly() {
        let c = *f.verticals()?.first()?;
        let v = format!("x = {}", rs(c));
        let end = line_text(&f.end_line()?)?;
        let right = match f.limit(To::Side(whole(c)?, 1))? {
            Ans::Text(t) => t,
            _ => return None,
        };
        return Some(l5!(
            "asymptotes {v} and {end}, and just to the right of {v} the curve goes to {right}",
            "asíntotas {v} e {end}, y justo a la derecha de {v} la curva se va a {right}",
            "{v} eta {end} asintotak, eta {v} zuzenaren eskuin-eskuinean {right} aldera doan kurba",
            "asímptotes {v} i {end}, i just a la dreta de {v} la corba se’n va a {right}",
            "asíntotas {v} e {end}, e xusto á dereita de {v} a curva vaise a {right}",
        ));
    }
    let d2 = f.num.deriv().deriv();
    let pts = turning(&f.num, &f.num.deriv())?;
    let up = |x: Q| d2.at(x).map(|v| v.num > 0);
    match pts[..] {
        [v] => {
            let p = pt(v);
            Some(if up(v.0)? {
                l5!(
                    "vertex {p}, opening upwards ∪",
                    "vértice {p}, abierta hacia arriba ∪",
                    "erpina {p}, gorantz irekita ∪",
                    "vèrtex {p}, oberta cap amunt ∪",
                    "vértice {p}, aberta cara arriba ∪",
                )
            } else {
                l5!(
                    "vertex {p}, opening downwards ∩",
                    "vértice {p}, abierta hacia abajo ∩",
                    "erpina {p}, beherantz irekita ∩",
                    "vèrtex {p}, oberta cap avall ∩",
                    "vértice {p}, aberta cara abaixo ∩",
                )
            })
        }
        [a, b] => {
            let (max, min) = if up(a.0)? { (b, a) } else { (a, b) };
            let (max, min) = (pt(max), pt(min));
            Some(l5!(
                "maximum {max} and minimum {min}",
                "máximo {max} y mínimo {min}",
                "maximoa {max} eta minimoa {min}",
                "màxim {max} i mínim {min}",
                "máximo {max} e mínimo {min}",
            ))
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ questions

fn two_curves(e: &str) -> Option<(Poly, Poly)> {
    let e = e.strip_suffix(" → A = ?").unwrap_or(e);
    let (f, g) = e.split_once(", ")?;
    let p = |s: &str| poly::parse(s.strip_prefix("y = ")?);
    Some((p(f)?, p(g)?))
}

fn parse_limit(e: &str) -> Option<Func> {
    let (to, f) = e
        .strip_prefix("lim x→")?
        .strip_suffix(" = ?")?
        .split_once(' ')?;
    let to = match to {
        PLUS_INF => To::Inf(1),
        MINUS_INF => To::Inf(-1),
        _ => {
            let (a, side) = match (to.strip_suffix('⁺'), to.strip_suffix('⁻')) {
                (Some(a), _) => (a, 1),
                (_, Some(a)) => (a, -1),
                _ => return None,
            };
            To::Side(a.replace('\u{2212}', "-").parse().ok()?, side)
        }
    };
    let f = parse_rat(f)?;
    Some(Func::Limit(f, to))
}

/// Recover a world 18 question.
pub fn parse(key: &str, e: &str, prompt: &str, figure: Option<&Figure>) -> Option<Func> {
    let has = |s: &str| prompt.contains(s);
    let e = e.trim();
    if key == "limits_infinity" {
        return parse_limit(e);
    }
    if key == "area_between_curves" {
        let (f, g) = two_curves(e)?;
        return Some(if has("Between which values") {
            Func::Region(f, g)
        } else if has("Which integral") {
            Func::Integral(f, g)
        } else {
            Func::Area(f, g)
        });
    }
    if has("Which function") {
        return drawn(figure?).map(Func::PickFunction);
    }
    // The drawing gives the function when the expression does not.
    let (given, _) = e.split_once(" → ").unwrap_or((e, ""));
    if given == "y = f(x)" {
        let f = drawn(figure?)?;
        if has("true") {
            return Some(Func::Statement(f));
        }
        if has("open at point A") {
            let Some(Figure::Graph { points, .. }) = figure else {
                return None;
            };
            return Some(Func::Opening(f.num, points.first()?.x as i64));
        }
        return Some(Func::Interval {
            d: f.num.deriv(),
            up: has("grows"),
            second: false,
        });
    }
    if let Some(d) = given.strip_prefix("f′(x) = ") {
        return Some(Func::Extreme(poly::parse(d)?, has("maximum")));
    }
    if let Some(d) = given.strip_prefix("f″(x) = ") {
        return Some(Func::Inflection(poly::parse(d)?, None));
    }
    let body = given.strip_prefix("f(x) = ")?;
    if has("What is the domain") {
        return parse_fx(body).map(Func::Domain);
    }
    // `f(x) = …, x = 3`
    let (body, at) = match body.split_once(", x = ") {
        Some((b, a)) => (b, a.replace('\u{2212}', "-").parse::<i64>().ok()),
        None => (body, None),
    };
    let f = parse_rat(body)?;
    if let Some(a) = at {
        return Some(if has("growing") {
            Func::Behaviour(f.num, a)
        } else {
            Func::Opening(f.num, a)
        });
    }
    Some(if has("not in the domain") {
        Func::Excluded(f)
    } else if has("cut the x-axis") {
        Func::CutX(f)
    } else if has("cut the y-axis") {
        Func::CutY(f)
    } else if has("vertical asymptote") {
        Func::Vertical(f)
    } else if has("horizontal asymptote") {
        Func::Horizontal(f)
    } else if has("oblique asymptote") {
        Func::Oblique(f)
    } else if has("all the asymptotes") {
        Func::Asymptotes(f)
    } else if has("interval where f") {
        Func::Interval {
            d: f.num.deriv(),
            up: has("grows"),
            second: false,
        }
    } else if has("interval where the graph opens") {
        Func::Interval {
            d: f.num.deriv().deriv(),
            up: has("upwards"),
            second: true,
        }
    } else if has("y-coordinate") {
        Func::ExtremeValue(f.num, has("maximum"))
    } else if has("At which x is the inflection") {
        Func::Inflection(f.num.deriv().deriv(), Some(f.num))
    } else if has("Which is the inflection") {
        Func::InflectionPoint(f.num)
    } else if has("statement") {
        Func::Statement(f)
    } else if has("Which graph") {
        let Some(Figure::Graphs { graphs }) = figure else {
            return None;
        };
        Func::PickGraph(f, graphs.iter().map(drawn).collect::<Option<_>>()?)
    } else {
        return None;
    })
}

/// The letters of the graphs of a `graphs` figure, as choices.
pub const GRAPHS: [&str; 4] = ["graph_a", "graph_b", "graph_c", "graph_d"];

/// Where a derivative is 0 and changes its sign.
fn sign_changes(d: &Poly) -> Option<Vec<Q>> {
    let mut out = Vec::new();
    for r in real_roots(d)? {
        let (mut left, mut times) = (d.clone(), 0);
        while let Some(q) = left.div_root(r) {
            left = q;
            times += 1;
        }
        if times % 2 == 1 {
            out.push(r);
        }
    }
    Some(out)
}

/// The maximum or minimum of a function with derivative `d`.
fn extreme(d: &Poly, max: bool) -> Option<Q> {
    let dd = d.deriv();
    real_roots(d)?
        .into_iter()
        .find(|x| dd.at(*x).is_some_and(|v| v.num != 0 && (v.num < 0) == max))
}

fn behaviour(f: &Poly, a: i64) -> Option<&'static str> {
    let (d1, d2) = (f.deriv(), f.deriv().deriv());
    Some(
        match (d1.at_int(a)?.num.signum(), d2.at_int(a)?.num.signum()) {
            (1, _) => "grows",
            (-1, _) => "falls",
            (_, -1) => "maximum",
            (_, 1) => "minimum",
            _ => return None,
        },
    )
}

fn opening(f: &Poly, a: i64) -> Option<&'static str> {
    Some(match f.deriv().deriv().at_int(a)?.num.signum() {
        1 => "opens_up",
        -1 => "opens_down",
        _ => "inflection",
    })
}

/// The x where the graphs meet, and the integral of f − g between each two of them.
fn pieces(f: &Poly, g: &Poly) -> Option<(Vec<Q>, Vec<Q>)> {
    let h = f.sub(g)?;
    let (cuts, prim) = (real_roots(&h)?, h.antideriv()?);
    let parts = cuts
        .windows(2)
        .map(|w| eval::sub(prim.at(w[1])?, prim.at(w[0])?))
        .collect::<Option<_>>()?;
    Some((cuts, parts))
}

fn abs(v: Q) -> Q {
    if v.num < 0 {
        eval::neg(v)
    } else {
        v
    }
}

fn total(parts: &[Q]) -> Option<Q> {
    parts.iter().try_fold(eval::int(0), |a, p| eval::add(a, *p))
}

/// `∫_−1^2 (x + 2) dx`.
pub fn integral_text(a: Q, b: Q, p: &Poly) -> Option<String> {
    Some(format!("∫_{}^{} ({}) dx", rs(a), rs(b), poly::text(p)?))
}

impl Func {
    /// The answer of a "which statement is true" question needs its choices; the others don't.
    pub fn answer_among(&self, choices: Option<&[String]>) -> Option<Ans> {
        if let (Func::Statement(f), Some(ch)) = (self, choices) {
            let mut yes = ch.iter().filter(|c| holds(c, f) == Some(true));
            let first = yes.next()?;
            return yes.next().is_none().then(|| Ans::Text(first.clone()));
        }
        self.answer()
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        use Func as F;
        let text = |s: &str| Some(Ans::Text(s.to_string()));
        // One value is a number, several a set.
        let values = |v: Vec<Q>| match v[..] {
            [] => None,
            [a] => Some(Ans::Num(a)),
            _ => Some(Ans::Text(set_text(&v))),
        };
        match self {
            F::Excluded(f) => values(f.excluded()?),
            F::Domain(f) => domain_text(f).map(Ans::Text),
            F::CutX(f) => values(real_roots(&f.num)?),
            F::CutY(f) => f.at(eval::int(0)).map(Ans::Num),
            F::Limit(f, to) => f.limit(*to),
            F::Vertical(f) => values(f.verticals()?),
            F::Horizontal(f) => {
                let l = f.end_line()?;
                (l.degree() == 0).then(|| Ans::Num(l.coef(0)))
            }
            F::Oblique(f) => line_text(&f.end_line()?).map(Ans::Text),
            F::Asymptotes(f) => asymptotes_text(f).map(Ans::Text),
            F::Behaviour(f, a) => text(behaviour(f, *a)?),
            F::Interval { d, up, .. } => sign_interval(d, *up).map(Ans::Text),
            F::Extreme(d, max) => extreme(d, *max).map(Ans::Num),
            F::ExtremeValue(f, max) => f.at(extreme(&f.deriv(), *max)?).map(Ans::Num),
            F::Inflection(d, _) => values(sign_changes(d)?),
            F::InflectionPoint(f) => {
                let x = *sign_changes(&f.deriv().deriv())?.first()?;
                Some(Ans::Text(pt((x, f.at(x)?))))
            }
            F::Opening(f, a) => text(opening(f, *a)?),
            F::PickGraph(f, all) => {
                let k = all.iter().position(|g| g == f)?;
                (all.iter().filter(|g| *g == f).count() == 1).then_some(())?;
                text(GRAPHS.get(k)?)
            }
            F::PickFunction(f) => Some(Ans::Text(f.text())),
            F::Statement(_) => None,
            F::Region(f, g) => {
                let (c, _) = pieces(f, g)?;
                let (a, b) = (rs(*c.first()?), rs(*c.last()?));
                Some(Ans::Text(format!("{a} ≤ x ≤ {b}")))
            }
            F::Integral(f, g) => {
                let (c, parts) = pieces(f, g)?;
                let up = parts.first()?.num > 0;
                let h = if up { f.sub(g)? } else { g.sub(f)? };
                integral_text(*c.first()?, *c.last()?, &h).map(Ans::Text)
            }
            F::Area(f, g) => {
                let parts: Vec<Q> = pieces(f, g)?.1.into_iter().map(abs).collect();
                total(&parts).map(Ans::Num)
            }
        }
    }

    /// No tolerance: every answer is exact.
    pub fn tolerance(&self) -> Option<Ratio> {
        None
    }
}

// ------------------------------------------------------------------ heuristics

fn zero_of_top(f: &Rat, ans: &str) -> Option<L10n> {
    let (num, den) = (poly::text(&f.num)?, poly::text(&f.den)?);
    Some(l5!(
        "That value makes the numerator {num} equal to 0. Look at the denominator: {den} = 0 when x = {ans}.",
        "Ese valor hace 0 el numerador, {num}. Fíjate en el denominador: {den} = 0 cuando x = {ans}.",
        "Balio horrek zenbakitzailea egiten du 0, {num}. Begiratu izendatzaileari: {den} = 0 da x = {ans} denean.",
        "Aquest valor fa 0 el numerador, {num}. Fixa’t en el denominador: {den} = 0 quan x = {ans}.",
        "Ese valor fai 0 o numerador, {num}. Fíxate no denominador: {den} = 0 cando x = {ans}.",
    ))
}

fn domain_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Func::Excluded(f) => {
            let v = f.excluded()?;
            if let [a] = v[..] {
                let at = rs(a);
                if f.num.degree() == 1 {
                    let top = border(&f.num)?.0;
                    out.push(Cand::num(
                        "numerator_for_denominator",
                        top,
                        zero_of_top(f, &at)?,
                    ));
                }
                out.push(Cand::num(
                    "wrong_sign",
                    eval::neg(a),
                    super::algebra3::wrong_sign(&at),
                ));
            } else {
                let s = set_text(&v);
                let mut minus: Vec<Q> = v.iter().map(|r| eval::neg(*r)).collect();
                minus.reverse();
                out.push(Cand::text(
                    "wrong_sign",
                    set_text(&minus),
                    super::algebra3::wrong_sign(&s),
                ));
                if f.num.degree() == 1 {
                    let top = border(&f.num)?.0;
                    // (One of the two zeros may be hidden by the zero of the numerator.)
                    let g = given.raw.replace('-', "\u{2212}");
                    if g.contains(&rs(top)) && g != s {
                        let t = rs(top);
                        out.push(Cand::text(
                            "numerator_for_denominator",
                            g,
                            l5!(
                                "x = {t} makes the numerator 0, and that is allowed. Only the zeros of the denominator are out: {s}.",
                                "x = {t} hace 0 el numerador, y eso sí se puede. Solo quedan fuera los ceros del denominador: {s}.",
                                "x = {t} balioak zenbakitzailea egiten du 0, eta hori egin daiteke. Izendatzailearen zeroak bakarrik geratzen dira kanpoan: {s}.",
                                "x = {t} fa 0 el numerador, i això sí que es pot. Només queden fora els zeros del denominador: {s}.",
                                "x = {t} fai 0 o numerador, e iso si que se pode. Só quedan fóra os ceros do denominador: {s}.",
                            ),
                        ));
                    }
                }
            }
        }
        Func::Domain(f) => {
            let right = domain_text(f)?;
            let (p, strict) = match f {
                Fx::Root(p) | Fx::RootOver(p, _) => (p, false),
                Fx::OverRoot(p) | Fx::Ln(p) => (p, true),
                Fx::Rat(r) => {
                    let den = poly::text(&r.den)?;
                    let msg = if right == "all_reals" {
                        l5!(
                            "The denominator {den} is never 0, because a square is never negative: x can be any number.",
                            "El denominador {den} nunca vale 0, porque un cuadrado nunca es negativo: x puede ser cualquier número.",
                            "{den} izendatzailea ez da inoiz 0, karratu bat ez baita inoiz negatiboa: x edozein zenbaki izan daiteke.",
                            "El denominador {den} mai no val 0, perquè un quadrat mai no és negatiu: x pot ser qualsevol nombre.",
                            "O denominador {den} nunca vale 0, porque un cadrado nunca é negativo: x pode ser calquera número.",
                        )
                    } else {
                        l5!(
                            "A fraction only leaves out the values that make its denominator 0: {den} = 0. The domain is {right}.",
                            "Una fracción solo deja fuera los valores que hacen 0 el denominador: {den} = 0. El dominio es {right}.",
                            "Zatiki batek izendatzailea 0 egiten duten balioak bakarrik uzten ditu kanpoan: {den} = 0. Definizio-eremua {right} da.",
                            "Una fracció només deixa fora els valors que fan 0 el denominador: {den} = 0. El domini és {right}.",
                            "Unha fracción só deixa fóra os valores que fan 0 o denominador: {den} = 0. O dominio é {right}.",
                        )
                    };
                    out.push(Cand::text("domain_denominator", given.raw.clone(), msg));
                    return Some(());
                }
            };
            let ptext = poly::text(p)?;
            let need = if strict {
                format!("{ptext} > 0")
            } else {
                format!("{ptext} ≥ 0")
            };
            if let Fx::RootOver(_, d) = f {
                let den = poly::text(d)?;
                out.push(Cand::text(
                    "one_condition_only",
                    side_text(p, false, false)?,
                    l5!(
                        "The root is right, but the denominator cannot be 0 either: {den} ≠ 0. The domain is {right}.",
                        "La raíz está bien, pero el denominador tampoco puede ser 0: {den} ≠ 0. El dominio es {right}.",
                        "Erroarena ondo dago, baina izendatzailea ere ezin da 0 izan: {den} ≠ 0. Definizio-eremua {right} da.",
                        "L’arrel està bé, però el denominador tampoc no pot ser 0: {den} ≠ 0. El domini és {right}.",
                        "A raíz está ben, pero o denominador tampouco pode ser 0: {den} ≠ 0. O dominio é {right}.",
                    ),
                ));
                out.push(Cand::text(
                    "one_condition_only",
                    not_equal(&[border(d)?.0]),
                    l5!(
                        "The denominator is right, but what is under the root cannot be negative either: {need}. The domain is {right}.",
                        "El denominador está bien, pero lo de dentro de la raíz tampoco puede ser negativo: {need}. El dominio es {right}.",
                        "Izendatzailearena ondo dago, baina erro barrukoa ere ezin da negatiboa izan: {need}. Definizio-eremua {right} da.",
                        "El denominador està bé, però el de dins de l’arrel tampoc no pot ser negatiu: {need}. El domini és {right}.",
                        "O denominador está ben, pero o de dentro da raíz tampouco pode ser negativo: {need}. O dominio é {right}.",
                    ),
                ));
                return Some(());
            }
            let end = match f {
                Fx::Root(_) => l5!(
                    "The square root of 0 exists (it is 0), so the end point belongs to the domain: {need}, that is, {right}.",
                    "La raíz cuadrada de 0 existe (es 0), así que el extremo pertenece al dominio: {need}, es decir, {right}.",
                    "0ren erro karratua badago (0 da); beraz, muturra definizio-eremukoa da: {need}, hau da, {right}.",
                    "L’arrel quadrada de 0 existeix (és 0), així que l’extrem pertany al domini: {need}, és a dir, {right}.",
                    "A raíz cadrada de 0 existe (é 0), así que o extremo pertence ao dominio: {need}, é dicir, {right}.",
                ),
                Fx::Ln(_) => l5!(
                    "ln 0 does not exist, so the end point is out: {need}, that is, {right}.",
                    "ln 0 no existe, así que el extremo queda fuera: {need}, es decir, {right}.",
                    "ln 0 ez da existitzen; beraz, muturra kanpoan geratzen da: {need}, hau da, {right}.",
                    "ln 0 no existeix, així que l’extrem queda fora: {need}, és a dir, {right}.",
                    "ln 0 non existe, así que o extremo queda fóra: {need}, é dicir, {right}.",
                ),
                _ => l5!(
                    "Here the root is in the denominator and cannot be 0, so the end point is out: {need}, that is, {right}.",
                    "Aquí la raíz está en el denominador y no puede ser 0, así que el extremo queda fuera: {need}, es decir, {right}.",
                    "Hemen erroa izendatzailean dago eta ezin da 0 izan; beraz, muturra kanpoan geratzen da: {need}, hau da, {right}.",
                    "Aquí l’arrel és al denominador i no pot ser 0, així que l’extrem queda fora: {need}, és a dir, {right}.",
                    "Aquí a raíz está no denominador e non pode ser 0, así que o extremo queda fóra: {need}, é dicir, {right}.",
                ),
            };
            out.push(Cand::text(
                "domain_end_point",
                side_text(p, !strict, false)?,
                end,
            ));
            let flipped = l5!(
                "Solve {need} step by step: it gives {right}. Check it with one value on each side.",
                "Resuelve {need} paso a paso: sale {right}. Compruébalo con un valor de cada lado.",
                "Ebatzi {need} urratsez urrats: {right} ateratzen da. Egiaztatu alde bakoitzeko balio batekin.",
                "Resol {need} pas a pas: surt {right}. Comprova-ho amb un valor de cada costat.",
                "Resolve {need} paso a paso: sae {right}. Compróbao cun valor de cada lado.",
            );
            for s in [strict, !strict] {
                out.push(Cand::text(
                    "inequality_reversed",
                    side_text(p, s, true)?,
                    flipped.clone(),
                ));
            }
            let minus = p.sub(&Poly::constant(eval::mul(eval::int(2), p.coef(0))?))?;
            for flip in [false, true] {
                out.push(Cand::text(
                    "wrong_sign",
                    side_text(&minus, strict, flip)?,
                    super::algebra3::wrong_sign(&right),
                ));
            }
        }
        Func::CutX(f) | Func::CutY(f) => {
            let on_x = matches!(c, Func::CutX(_));
            let zeros = real_roots(&f.num)?;
            if zeros.len() > 1 && on_x {
                let mut minus: Vec<Q> = zeros.iter().map(|r| eval::neg(*r)).collect();
                minus.reverse();
                let s = set_text(&zeros);
                out.push(Cand::text(
                    "wrong_sign",
                    set_text(&minus),
                    super::algebra3::wrong_sign(&s),
                ));
                return Some(());
            }
            let ans = match c.answer()? {
                Ans::Num(a) => a,
                _ => return None,
            };
            let at = rs(ans);
            let other = if on_x {
                f.at(eval::int(0))?
            } else {
                *zeros.first()?
            };
            let msg = if on_x {
                l5!(
                    "Put f(x) = 0, not x = 0: on the x-axis the height y is 0. It cuts at x = {at}.",
                    "Iguala f(x) = 0, no x = 0: en el eje x la altura y vale 0. Lo corta en x = {at}.",
                    "Egin f(x) = 0, ez x = 0: x ardatzean y altuera 0 da. x = {at} puntuan ebakitzen du.",
                    "Iguala f(x) = 0, no x = 0: a l’eix x l’altura y val 0. El talla en x = {at}.",
                    "Iguala f(x) = 0, non x = 0: no eixe x a altura y vale 0. Córtao en x = {at}.",
                )
            } else {
                l5!(
                    "Put x = 0, not f(x) = 0: on the y-axis x is 0. It cuts at y = {at}.",
                    "Pon x = 0, no f(x) = 0: en el eje y la x vale 0. Lo corta en y = {at}.",
                    "Jarri x = 0, ez f(x) = 0: y ardatzean x-ren balioa 0 da. y = {at} puntuan ebakitzen du.",
                    "Posa x = 0, no f(x) = 0: a l’eix y la x val 0. El talla en y = {at}.",
                    "Pon x = 0, non f(x) = 0: no eixe y o x vale 0. Córtao en y = {at}.",
                )
            };
            out.push(Cand::num("axes_confused", other, msg));
            if on_x && !f.is_poly() {
                let bad = *f.excluded()?.first()?;
                let b = rs(bad);
                out.push(Cand::num(
                    "denominator_for_numerator",
                    bad,
                    l5!(
                        "x = {b} makes the denominator 0: f does not exist there. A fraction is 0 when its numerator is 0: x = {at}.",
                        "x = {b} hace 0 el denominador: ahí f no existe. Una fracción vale 0 cuando su numerador es 0: x = {at}.",
                        "x = {b} balioak izendatzailea egiten du 0: hor f ez da existitzen. Zatiki bat 0 da zenbakitzailea 0 denean: x = {at}.",
                        "x = {b} fa 0 el denominador: aquí f no existeix. Una fracció val 0 quan el numerador és 0: x = {at}.",
                        "x = {b} fai 0 o denominador: aí f non existe. Unha fracción vale 0 cando o seu numerador é 0: x = {at}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "wrong_sign",
                eval::neg(ans),
                super::algebra3::wrong_sign(&at),
            ));
        }
        _ => {}
    }
    Some(())
}

fn limit_cands(f: &Rat, to: To, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    let ans = f.limit(to)?;
    let right = ans.to_answer_string().replace('-', "\u{2212}");
    let is_inf = |s: &str| s == PLUS_INF || s == MINUS_INF;
    let raw = given.raw.replace('-', "\u{2212}");
    if let To::Side(a, side) = to {
        let top = n(whole(f.num.at_int(a)?)?);
        let a = n(a);
        if is_inf(&raw) {
            let cond = format!("x {} {a}", if side > 0 { ">" } else { "<" });
            let same = (right == PLUS_INF) == !top.starts_with('\u{2212}');
            let den = if same { "> 0" } else { "< 0" };
            out.push(Cand::text(
                "infinity_sign",
                raw,
                l5!(
                    "Infinite, yes, but check the sign. Close to that point, with {cond}, the numerator is near {top} and the denominator is {den}: the limit is {right}.",
                    "Es infinito, pero revisa el signo. Cerca de ahí, con {cond}, el numerador se acerca a {top} y el denominador es {den}: el límite es {right}.",
                    "Infinitua da, baina begiratu zeinua. Hor inguruan, {cond} denean, zenbakitzailea {top} baliora hurbiltzen da eta izendatzailea {den} da: limitea {right} da.",
                    "És infinit, però revisa el signe. A prop d’allà, amb {cond}, el numerador s’acosta a {top} i el denominador és {den}: el límit és {right}.",
                    "É infinito, pero revisa o signo. Preto de aí, con {cond}, o numerador achégase a {top} e o denominador é {den}: o límite é {right}.",
                ),
            ));
            return Some(());
        }
        out.push(Cand::text(
            "side_limit_finite",
            raw,
            l5!(
                "The numerator goes to {top} but the denominator goes to 0. Dividing by numbers closer and closer to 0 gives a result as big as you like: {right}.",
                "El numerador tiende a {top}, pero el denominador tiende a 0. Al dividir entre números cada vez más próximos a 0 el resultado crece sin parar: {right}.",
                "Zenbakitzailea {top} baliorantz doa, baina izendatzailea 0rantz. Gero eta 0tik hurbilago dauden zenbakiez zatitzean, emaitza mugarik gabe handitzen da: {right}.",
                "El numerador tendeix a {top}, però el denominador tendeix a 0. En dividir entre nombres cada vegada més propers a 0 el resultat creix sense parar: {right}.",
                "O numerador tende a {top}, pero o denominador tende a 0. Ao dividir entre números cada vez máis próximos a 0 o resultado medra sen parar: {right}.",
            ),
        ));
        return Some(());
    }
    if is_inf(&raw) && is_inf(&right) {
        out.push(Cand::text(
            "infinity_sign",
            raw,
            l5!(
                "Infinite, yes, but check the sign of the terms of highest degree: remember that an odd power of a negative number is negative. The limit is {right}.",
                "Es infinito, pero revisa el signo de los términos de mayor grado: recuerda que una potencia impar de un número negativo es negativa. El límite es {right}.",
                "Infinitua da, baina begiratu maila handieneko gaien zeinua: gogoratu zenbaki negatibo baten berretura bakoitia negatiboa dela. Limitea {right} da.",
                "És infinit, però revisa el signe dels termes de grau més alt: recorda que una potència senar d’un nombre negatiu és negativa. El límit és {right}.",
                "É infinito, pero revisa o signo dos termos de maior grao: lembra que unha potencia impar dun número negativo é negativa. O límite é {right}.",
            ),
        ));
        return Some(());
    }
    if f.is_poly() {
        out.push(Cand::text(
            "degrees_misread",
            raw,
            l5!(
                "A polynomial never settles near a number when x is huge: its term of highest degree goes to infinity. The limit is {right}.",
                "Un polinomio no se queda cerca de un número cuando x es enorme: su término de mayor grado se va a infinito. El límite es {right}.",
                "Polinomio bat ez da zenbaki baten inguruan geratzen x izugarri handia denean: maila handieneko gaia infiniturantz doa. Limitea {right} da.",
                "Un polinomi no es queda a prop d’un nombre quan x és enorme: el terme de grau més alt se’n va a infinit. El límit és {right}.",
                "Un polinomio non queda preto dun número cando x é enorme: o seu termo de maior grao vaise a infinito. O límite é {right}.",
            ),
        ));
        return Some(());
    }
    let (a, b) = (f.num.degree(), f.den.degree());
    if let Ans::Num(v) = ans {
        if v.num != 0 {
            let line = format!(
                "{} ÷ {} = {right}",
                rs(f.num.coef(a)),
                super::par(whole(f.den.coef(b))?)
            );
            let msg = l5!(
                "Numerator and denominator have the same degree, so divide the numbers of the terms of highest degree: {line}.",
                "El numerador y el denominador tienen el mismo grado, así que divide los coeficientes de los términos de mayor grado: {line}.",
                "Zenbakitzaileak eta izendatzaileak maila bera dute; beraz, zatitu maila handieneko gaien koefizienteak: {line}.",
                "El numerador i el denominador tenen el mateix grau, així que divideix els coeficients dels termes de grau més alt: {line}.",
                "O numerador e o denominador teñen o mesmo grao, así que divide os coeficientes dos termos de maior grao: {line}.",
            );
            out.push(Cand::num(
                "fraction_inverted",
                eval::div(eval::int(1), v)?,
                msg.clone(),
            ));
            out.push(Cand::num(
                "wrong_sign",
                eval::neg(v),
                super::algebra3::wrong_sign(&right),
            ));
            if f.den.coef(0).num != 0 {
                out.push(Cand::num(
                    "constant_terms_divided",
                    eval::div(f.num.coef(0), f.den.coef(0))?,
                    msg.clone(),
                ));
            }
            out.push(Cand::num("degrees_misread", eval::int(0), msg.clone()));
            if is_inf(&raw) {
                out.push(Cand::text("degrees_misread", raw, msg));
            }
            return Some(());
        }
    }
    let msg = if a > b {
        l5!(
            "Compare the degrees: the numerator has degree {a} and the denominator {b}, so the numerator wins and the limit is infinite: {right}.",
            "Compara los grados: el numerador tiene grado {a} y el denominador {b}, así que gana el numerador y el límite es infinito: {right}.",
            "Alderatu mailak: zenbakitzailearena {a} da eta izendatzailearena {b}; beraz, zenbakitzaileak irabazten du eta limitea infinitua da: {right}.",
            "Compara els graus: el numerador té grau {a} i el denominador {b}, així que guanya el numerador i el límit és infinit: {right}.",
            "Compara os graos: o numerador ten grao {a} e o denominador {b}, así que gaña o numerador e o límite é infinito: {right}.",
        )
    } else {
        l5!(
            "Compare the degrees: the numerator has degree {a} and the denominator {b}, so the denominator wins and the limit is 0.",
            "Compara los grados: el numerador tiene grado {a} y el denominador {b}, así que gana el denominador y el límite es 0.",
            "Alderatu mailak: zenbakitzailearena {a} da eta izendatzailearena {b}; beraz, izendatzaileak irabazten du eta limitea 0 da.",
            "Compara els graus: el numerador té grau {a} i el denominador {b}, així que guanya el denominador i el límit és 0.",
            "Compara os graos: o numerador ten grao {a} e o denominador {b}, así que gaña o denominador e o límite é 0.",
        )
    };
    out.push(match given.value {
        Some(v) => Cand::num("degrees_misread", v, msg),
        None => Cand::text("degrees_misread", raw, msg),
    });
    Some(())
}

fn asymptote_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Func::Vertical(f) => {
            let Ans::Num(ans) = c.answer()? else {
                return None;
            };
            let at = rs(ans);
            for hole in f.excluded()?.into_iter().filter(|x| *x != ans) {
                let h = rs(hole);
                out.push(Cand::num(
                    "hole_as_asymptote",
                    hole,
                    l5!(
                        "x = {h} makes both the numerator and the denominator 0: the fraction can be simplified and there is only a hole there. The asymptote is x = {at}.",
                        "x = {h} hace 0 el numerador y también el denominador: la fracción se simplifica y ahí solo hay un agujero. La asíntota es x = {at}.",
                        "x = {h} balioak zenbakitzailea eta izendatzailea egiten ditu 0: zatikia sinplifika daiteke, eta hor zulo bat baino ez dago. Asintota x = {at} da.",
                        "x = {h} fa 0 el numerador i també el denominador: la fracció se simplifica i allà només hi ha un forat. L’asímptota és x = {at}.",
                        "x = {h} fai 0 o numerador e tamén o denominador: a fracción simplifícase e aí só hai un burato. A asíntota é x = {at}.",
                    ),
                ));
            }
            for top in real_roots(&f.num).unwrap_or_default() {
                out.push(Cand::num(
                    "numerator_for_denominator",
                    top,
                    zero_of_top(f, &at)?,
                ));
            }
            if let Some(l) = f.end_line().filter(|l| l.degree() == 0) {
                let y = rs(l.coef(0));
                out.push(Cand::num(
                    "asymptotes_swapped",
                    l.coef(0),
                    l5!(
                        "y = {y} is the horizontal asymptote. The vertical one is where the denominator is 0: x = {at}.",
                        "y = {y} es la asíntota horizontal. La vertical está donde el denominador vale 0: x = {at}.",
                        "y = {y} asintota horizontala da. Bertikala izendatzailea 0 den lekuan dago: x = {at}.",
                        "y = {y} és l’asímptota horitzontal. La vertical és on el denominador val 0: x = {at}.",
                        "y = {y} é a asíntota horizontal. A vertical está onde o denominador vale 0: x = {at}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "wrong_sign",
                eval::neg(ans),
                super::algebra3::wrong_sign(&at),
            ));
        }
        Func::Horizontal(f) => {
            let ans = f.end_line()?.coef(0);
            let at = rs(ans);
            if let Some(x) = f.verticals()?.first() {
                let v = rs(*x);
                out.push(Cand::num(
                    "asymptotes_swapped",
                    *x,
                    l5!(
                        "x = {v} is the vertical asymptote. The horizontal one is the limit when x → ±∞: y = {at}.",
                        "x = {v} es la asíntota vertical. La horizontal es el límite cuando x → ±∞: y = {at}.",
                        "x = {v} asintota bertikala da. Horizontala x → ±∞ doanean lortzen den limitea da: y = {at}.",
                        "x = {v} és l’asímptota vertical. L’horitzontal és el límit quan x → ±∞: y = {at}.",
                        "x = {v} é a asíntota vertical. A horizontal é o límite cando x → ±∞: y = {at}.",
                    ),
                ));
            }
            limit_cands(f, To::Inf(1), given, out)?;
        }
        Func::Oblique(f) => {
            let right = line_text(&f.end_line()?)?;
            let l = f.end_line()?;
            let msg = l5!(
                "Divide the numerator by the denominator: the whole quotient, with its number too, is the asymptote: {right}.",
                "Divide el numerador entre el denominador: el cociente entero, con su término independiente, es la asíntota: {right}.",
                "Zatitu zenbakitzailea izendatzaileaz: zatidura osoa, gai askea barne, da asintota: {right}.",
                "Divideix el numerador entre el denominador: el quocient sencer, amb el terme independent, és l’asímptota: {right}.",
                "Divide o numerador entre o denominador: o cociente enteiro, co seu termo independente, é a asíntota: {right}.",
            );
            let x = Poly(vec![eval::int(0), l.coef(1)]);
            out.push(Cand::text("oblique_constant_missed", line_text(&x)?, msg));
            let minus = Poly(vec![eval::neg(l.coef(0)), l.coef(1)]);
            out.push(Cand::text(
                "wrong_sign",
                line_text(&minus)?,
                super::algebra3::wrong_sign(&right),
            ));
            // (Divided only the first terms: x² ÷ x and b·x ÷ x.)
            let naive = Poly(vec![f.num.coef(1), l.coef(1)]);
            out.push(Cand::text(
                "quotient_not_divided",
                line_text(&naive)?,
                l5!(
                    "Dividing term by term by x is not enough: the number in the denominator counts too. Do the whole division (Ruffini): {right}.",
                    "No basta con dividir cada término entre x: el número del denominador también cuenta. Haz la división completa (Ruffini): {right}.",
                    "Ez da nahikoa gai bakoitza x-z zatitzea: izendatzaileko zenbakiak ere balio du. Egin zatiketa osoa (Ruffini): {right}.",
                    "No n’hi ha prou de dividir cada terme entre x: el nombre del denominador també compta. Fes la divisió completa (Ruffini): {right}.",
                    "Non abonda con dividir cada termo entre x: o número do denominador tamén conta. Fai a división completa (Ruffini): {right}.",
                ),
            ));
        }
        Func::Asymptotes(f) => {
            let right = asymptotes_text(f)?;
            let raw = given.raw.replace('-', "\u{2212}");
            // The part of the answer that is not right decides the message.
            let end = format!(", {}", line_text(&f.end_line()?)?);
            let (code, msg) = if raw.ends_with(&end) {
                let v: Vec<String> = f
                    .verticals()?
                    .iter()
                    .map(|a| format!("x = {}", rs(*a)))
                    .collect();
                let (v, den) = (v.join(", "), poly::text(&f.den)?);
                (
                    "wrong_sign",
                    l5!(
                        "The horizontal asymptote is right. The vertical one comes from {den} = 0: {v}.",
                        "La asíntota horizontal está bien. La vertical sale de {den} = 0: {v}.",
                        "Asintota horizontala ondo dago. Bertikala {den} = 0 ekuaziotik ateratzen da: {v}.",
                        "L’asímptota horitzontal està bé. La vertical surt de {den} = 0: {v}.",
                        "A asíntota horizontal está ben. A vertical sae de {den} = 0: {v}.",
                    ),
                )
            } else {
                (
                    "asymptotes_swapped",
                    l5!(
                        "Vertical asymptotes are x = … (denominator 0) and the horizontal one is y = … (the limit when x → ±∞): {right}.",
                        "Las asíntotas verticales son x = … (denominador 0) y la horizontal es y = … (el límite cuando x → ±∞): {right}.",
                        "Asintota bertikalak x = … dira (izendatzailea 0) eta horizontala y = … da (limitea x → ±∞ doanean): {right}.",
                        "Les asímptotes verticals són x = … (denominador 0) i l’horitzontal és y = … (el límit quan x → ±∞): {right}.",
                        "As asíntotas verticais son x = … (denominador 0) e a horizontal é y = … (o límite cando x → ±∞): {right}.",
                    ),
                )
            };
            out.push(Cand::text(code, given.raw.clone(), msg));
        }
        _ => {}
    }
    Some(())
}

/// "f′(3) = 4 > 0".
fn sign_line(name: &str, d: &Poly, a: i64) -> Option<String> {
    let v = d.at_int(a)?;
    let sign = match v.num.signum() {
        1 => " > 0",
        -1 => " < 0",
        _ => "",
    };
    Some(format!("{name}({}) = {}{sign}", n(a), rs(v)))
}

fn growth_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Func::Behaviour(f, a) => {
            let ans = behaviour(f, *a)?;
            let (d1, d2) = (f.deriv(), f.deriv().deriv());
            let at = n(*a);
            let line = sign_line("f′", &d1, *a)?;
            let code = match (ans, given.raw.as_str()) {
                ("grows", "falls") | ("falls", "grows") => "growth_reversed",
                ("maximum", "minimum") | ("minimum", "maximum") => "max_min_swapped",
                _ => "stationary_confused",
            };
            let msg = if matches!(ans, "grows" | "falls") {
                l5!(
                    "Look at the sign of the derivative: {line}. Positive means that f grows and negative that it falls; only where it is 0 can there be a maximum or a minimum.",
                    "Mira el signo de la derivada: {line}. Positiva significa que f crece y negativa que decrece; solo donde vale 0 puede haber un máximo o un mínimo.",
                    "Begiratu deribatuaren zeinuari: {line}. Positiboa bada, f gorakorra da, eta negatiboa bada, beherakorra; 0 den lekuan bakarrik egon daiteke maximoa edo minimoa.",
                    "Mira el signe de la derivada: {line}. Positiva vol dir que f creix i negativa que decreix; només on val 0 hi pot haver un màxim o un mínim.",
                    "Mira o signo da derivada: {line}. Positiva significa que f crece e negativa que decrece; só onde vale 0 pode haber un máximo ou un mínimo.",
                )
            } else {
                let second = sign_line("f″", &d2, *a)?;
                l5!(
                    "At x = {at} f neither grows nor falls: {line}. The second derivative decides: {second}; negative means a maximum and positive a minimum.",
                    "En x = {at} f ni crece ni decrece: {line}. Decide la segunda derivada: {second}; negativa es un máximo y positiva, un mínimo.",
                    "x = {at} puntuan f ez da gorakorra ez beherakorra: {line}. Bigarren deribatuak erabakitzen du: {second}; negatiboa bada, maximoa, eta positiboa bada, minimoa.",
                    "En x = {at} f ni creix ni decreix: {line}. Decideix la segona derivada: {second}; negativa és un màxim i positiva, un mínim.",
                    "En x = {at} f nin crece nin decrece: {line}. Decide a segunda derivada: {second}; negativa é un máximo e positiva, un mínimo.",
                )
            };
            out.push(Cand::text(code, given.raw.clone(), msg));
        }
        Func::Interval { d, up, second } => {
            let right = sign_interval(d, *up)?;
            let name = if *second { "f″" } else { "f′" };
            let sign = if *up { "> 0" } else { "< 0" };
            let zeros: Vec<String> = real_roots(d)?
                .iter()
                .map(|r| format!("x = {}", rs(*r)))
                .collect();
            let zeros = zeros.join(", ");
            let raw = given.raw.replace('-', "\u{2212}");
            let code = if interval(&raw).and_then(|i| has_sign(d, if *up { -1 } else { 1 }, i))
                == Some(true)
            {
                if *second {
                    "curvature_reversed"
                } else {
                    "growth_reversed"
                }
            } else {
                "wrong_interval"
            };
            let msg = l5!(
                "{name}(x) is 0 at {zeros}. Try one value on each side: {name}(x) {sign} only when {right}.",
                "{name}(x) vale 0 en {zeros}. Prueba un valor a cada lado: {name}(x) {sign} solo cuando {right}.",
                "{name}(x) = 0 da {zeros} denean. Probatu balio bat alde bakoitzean: {name}(x) {sign} da {right} denean bakarrik.",
                "{name}(x) val 0 en {zeros}. Prova un valor a cada costat: {name}(x) {sign} només quan {right}.",
                "{name}(x) vale 0 en {zeros}. Proba un valor a cada lado: {name}(x) {sign} só cando {right}.",
            );
            out.push(Cand::text(code, given.raw.clone(), msg));
        }
        Func::Extreme(d, max) => {
            let ans = extreme(d, *max)?;
            let a = rs(ans);
            if let Some(o) = extreme(d, !*max) {
                let msg = if *max {
                    l5!(
                        "f′ is 0 there too, but it changes from − to +: that is the minimum. The maximum, from + to −, is at x = {a}.",
                        "Ahí f′ también vale 0, pero pasa de − a +: es el mínimo. El máximo, de + a −, está en x = {a}.",
                        "Hor ere f′ = 0 da, baina − zeinutik + zeinura pasatzen da: minimoa da. Maximoa, + zeinutik − zeinura, x = {a} puntuan dago.",
                        "Allà f′ també val 0, però passa de − a +: és el mínim. El màxim, de + a −, és en x = {a}.",
                        "Aí f′ tamén vale 0, pero pasa de − a +: é o mínimo. O máximo, de + a −, está en x = {a}.",
                    )
                } else {
                    l5!(
                        "f′ is 0 there too, but it changes from + to −: that is the maximum. The minimum, from − to +, is at x = {a}.",
                        "Ahí f′ también vale 0, pero pasa de + a −: es el máximo. El mínimo, de − a +, está en x = {a}.",
                        "Hor ere f′ = 0 da, baina + zeinutik − zeinura pasatzen da: maximoa da. Minimoa, − zeinutik + zeinura, x = {a} puntuan dago.",
                        "Allà f′ també val 0, però passa de + a −: és el màxim. El mínim, de − a +, és en x = {a}.",
                        "Aí f′ tamén vale 0, pero pasa de + a −: é o máximo. O mínimo, de − a +, está en x = {a}.",
                    )
                };
                out.push(Cand::num("max_min_swapped", o, msg));
            }
            out.push(Cand::num(
                "wrong_sign",
                eval::neg(ans),
                super::algebra3::wrong_sign(&a),
            ));
        }
        Func::ExtremeValue(f, max) => {
            let x = extreme(&f.deriv(), *max)?;
            let (xt, y) = (rs(x), rs(f.at(x)?));
            out.push(Cand::num(
                "optimum_x_value_confused",
                x,
                l5!(
                    "x = {xt} is where it is. The question asks for its y: f({xt}) = {y}.",
                    "x = {xt} es dónde está. Se pide su y: f({xt}) = {y}.",
                    "x = {xt} non dagoen da. y koordenatua eskatzen da: f({xt}) = {y}.",
                    "x = {xt} és on és. Es demana la seva y: f({xt}) = {y}.",
                    "x = {xt} é onde está. Pídese o seu y: f({xt}) = {y}.",
                ),
            ));
            if let Some(o) = extreme(&f.deriv(), !*max) {
                let (o, v) = (rs(o), f.at(o)?);
                let vt = rs(v);
                out.push(Cand::num(
                    "max_min_swapped",
                    v,
                    l5!(
                        "f({o}) = {vt} is the other point (maximum and minimum mixed up). Here it is f({xt}) = {y}.",
                        "f({o}) = {vt} es el otro punto (máximo y mínimo confundidos). Aquí es f({xt}) = {y}.",
                        "f({o}) = {vt} beste puntua da (maximoa eta minimoa nahastuta). Hemen f({xt}) = {y} da.",
                        "f({o}) = {vt} és l’altre punt (màxim i mínim confosos). Aquí és f({xt}) = {y}.",
                        "f({o}) = {vt} é o outro punto (máximo e mínimo confundidos). Aquí é f({xt}) = {y}.",
                    ),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

fn curvature_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Func::Opening(f, a) => {
            let line = sign_line("f″", &f.deriv().deriv(), *a)?;
            out.push(Cand::text(
                "curvature_reversed",
                given.raw.clone(),
                l5!(
                    "Look at the second derivative: {line}. Positive opens upwards ∪, negative opens downwards ∩, and 0 with a change of sign is an inflection point.",
                    "Mira la segunda derivada: {line}. Positiva, se abre hacia arriba ∪; negativa, hacia abajo ∩; y 0 con cambio de signo, punto de inflexión.",
                    "Begiratu bigarren deribatuari: {line}. Positiboa bada, gorantz irekitzen da ∪; negatiboa bada, beherantz ∩; eta 0 bada zeinua aldatuz, inflexio-puntua da.",
                    "Mira la segona derivada: {line}. Positiva, s’obre cap amunt ∪; negativa, cap avall ∩; i 0 amb canvi de signe, punt d’inflexió.",
                    "Mira a segunda derivada: {line}. Positiva, ábrese cara arriba ∪; negativa, cara abaixo ∩; e 0 con cambio de signo, punto de inflexión.",
                ),
            ));
        }
        Func::Inflection(d, f) => {
            let Ans::Num(ans) = c.answer()? else {
                return None;
            };
            let a = rs(ans);
            for r in real_roots(d)?.into_iter().filter(|r| *r != ans) {
                let t = rs(r);
                out.push(Cand::num(
                    "no_sign_change",
                    r,
                    l5!(
                        "f″({t}) = 0, but f″ has the same sign on both sides of x = {t} because of the square: the graph does not change there. The inflection point is at x = {a}.",
                        "f″({t}) = 0, pero f″ tiene el mismo signo a los dos lados de x = {t} por el cuadrado: ahí la gráfica no cambia. El punto de inflexión está en x = {a}.",
                        "f″({t}) = 0 da, baina f″-k zeinu bera du x = {t} puntuaren bi aldeetan, karratuagatik: hor grafikoa ez da aldatzen. Inflexio-puntua x = {a} puntuan dago.",
                        "f″({t}) = 0, però f″ té el mateix signe als dos costats de x = {t} a causa del quadrat: allà la gràfica no canvia. El punt d’inflexió és en x = {a}.",
                        "f″({t}) = 0, pero f″ ten o mesmo signo aos dous lados de x = {t} polo cadrado: aí a gráfica non cambia. O punto de inflexión está en x = {a}.",
                    ),
                ));
            }
            for r in f.iter().filter_map(|f| real_roots(&f.deriv())).flatten() {
                let t = rs(r);
                out.push(Cand::num(
                    "first_derivative_for_second",
                    r,
                    l5!(
                        "x = {t} is where f′(x) = 0 (a maximum or a minimum). For the inflection point solve f″(x) = 0: x = {a}.",
                        "x = {t} es donde f′(x) = 0 (un máximo o un mínimo). Para el punto de inflexión resuelve f″(x) = 0: x = {a}.",
                        "x = {t} puntuan f′(x) = 0 da (maximo edo minimo bat). Inflexio-puntua aurkitzeko, ebatzi f″(x) = 0: x = {a}.",
                        "x = {t} és on f′(x) = 0 (un màxim o un mínim). Per al punt d’inflexió resol f″(x) = 0: x = {a}.",
                        "x = {t} é onde f′(x) = 0 (un máximo ou un mínimo). Para o punto de inflexión resolve f″(x) = 0: x = {a}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "wrong_sign",
                eval::neg(ans),
                super::algebra3::wrong_sign(&a),
            ));
        }
        Func::InflectionPoint(f) => {
            let x = *sign_changes(&f.deriv().deriv())?.first()?;
            let (xt, y) = (rs(x), rs(f.at(x)?));
            let right = pt((x, f.at(x)?));
            for r in real_roots(&f.deriv())? {
                let p = pt((r, f.at(r)?));
                out.push(Cand::text(
                    "first_derivative_for_second",
                    p.clone(),
                    l5!(
                        "{p} is a maximum or a minimum, where f′(x) = 0. At the inflection point f″(x) = 0: {right}.",
                        "{p} es un máximo o un mínimo, donde f′(x) = 0. En el punto de inflexión f″(x) = 0: {right}.",
                        "{p} maximo edo minimo bat da, f′(x) = 0 den lekua. Inflexio-puntuan f″(x) = 0 da: {right}.",
                        "{p} és un màxim o un mínim, on f′(x) = 0. Al punt d’inflexió f″(x) = 0: {right}.",
                        "{p} é un máximo ou un mínimo, onde f′(x) = 0. No punto de inflexión f″(x) = 0: {right}.",
                    ),
                ));
            }
            out.push(Cand::text(
                "function_not_derivative",
                given.raw.clone(),
                l5!(
                    "First the x, with f″(x) = 0: x = {xt}. Then the y, always with f itself: f({xt}) = {y}. The point is {right}.",
                    "Primero la x, con f″(x) = 0: x = {xt}. Después la y, siempre con la propia f: f({xt}) = {y}. El punto es {right}.",
                    "Lehenik x, f″(x) = 0 eginez: x = {xt}. Gero y, beti f bera erabiliz: f({xt}) = {y}. Puntua {right} da.",
                    "Primer la x, amb f″(x) = 0: x = {xt}. Després la y, sempre amb la mateixa f: f({xt}) = {y}. El punt és {right}.",
                    "Primeiro o x, con f″(x) = 0: x = {xt}. Despois o y, sempre coa propia f: f({xt}) = {y}. O punto é {right}.",
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

fn graph_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Func::PickGraph(f, all) => {
            let k = GRAPHS.iter().position(|g| *g == given.raw)?;
            let (theirs, right) = (features(all.get(k)?)?, features(f)?);
            out.push(Cand::text(
                "graph_feature_missed",
                given.raw.clone(),
                L10n::new(
                    format!(
                        "That graph has {}. The graph of f has {}.",
                        theirs.en, right.en
                    ),
                    format!(
                        "Esa gráfica tiene: {}. La de f tiene: {}.",
                        theirs.es, right.es
                    ),
                    format!(
                        "Grafiko horren ezaugarriak: {}. f-renak: {}.",
                        theirs.eu, right.eu
                    ),
                    format!(
                        "Aquesta gràfica té: {}. La de f té: {}.",
                        theirs.ca, right.ca
                    ),
                    format!("Esa gráfica ten: {}. A de f ten: {}.", theirs.gl, right.gl),
                ),
            ));
        }
        Func::PickFunction(f) => {
            let g = parse_rat(&given.raw.replace('-', "\u{2212}"))?;
            let (theirs, right) = (features(&g)?, features(f)?);
            let t = g.text();
            out.push(Cand::text(
                "graph_feature_missed",
                given.raw.clone(),
                L10n::new(
                    format!(
                        "The graph of {t} has {}. The one drawn has {}.",
                        theirs.en, right.en
                    ),
                    format!(
                        "La gráfica de {t} tiene: {}. La dibujada tiene: {}.",
                        theirs.es, right.es
                    ),
                    format!(
                        "{t} funtzioaren grafikoaren ezaugarriak: {}. Marraztutakoarenak: {}.",
                        theirs.eu, right.eu
                    ),
                    format!(
                        "La gràfica de {t} té: {}. La dibuixada té: {}.",
                        theirs.ca, right.ca
                    ),
                    format!(
                        "A gráfica de {t} ten: {}. A debuxada ten: {}.",
                        theirs.gl, right.gl
                    ),
                ),
            ));
        }
        Func::Statement(f) => {
            (!holds(&given.raw, f)?).then_some(())?;
            let r = features(f)?;
            out.push(Cand::text(
                "statement_false",
                given.raw.clone(),
                L10n::new(
                    format!("That is not true. This function has {}: check the statement with that.", r.en),
                    format!("Eso no es verdad. Esta función tiene: {}. Compara la afirmación con eso.", r.es),
                    format!("Hori ez da egia. Funtzio honen ezaugarriak: {}. Alderatu baieztapena horrekin.", r.eu),
                    format!("Això no és cert. Aquesta funció té: {}. Compara l’afirmació amb això.", r.ca),
                    format!("Iso non é verdade. Esta función ten: {}. Compara a afirmación con iso.", r.gl),
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

fn area_cands(c: &Func, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    let (Func::Region(f, g) | Func::Integral(f, g) | Func::Area(f, g)) = c else {
        return None;
    };
    let (cuts, parts) = pieces(f, g)?;
    let (a, b) = (*cuts.first()?, *cuts.last()?);
    let (ft, gt) = (poly::text(f)?, poly::text(g)?);
    let ends: Vec<String> = cuts.iter().map(|x| format!("x = {}", rs(*x))).collect();
    let ends = ends.join(", ");
    let meet = l5!(
        "The region goes from one crossing to the next: {ft} = {gt} gives {ends}.",
        "La región va de un punto de corte al siguiente: {ft} = {gt} da {ends}.",
        "Eremua ebaki-puntu batetik hurrengora doa: {ft} = {gt} berdinketak {ends} ematen du.",
        "La regió va d’un punt de tall al següent: {ft} = {gt} dona {ends}.",
        "A rexión vai dun punto de corte ao seguinte: {ft} = {gt} dá {ends}.",
    );
    match c {
        Func::Region(..) => out.push(Cand::text("limits_not_crossings", given.raw.clone(), meet)),
        Func::Integral(..) => {
            let raw = given.raw.replace('-', "\u{2212}");
            let (top, low) = if parts.first()?.num > 0 {
                (f, g)
            } else {
                (g, f)
            };
            let (tt, lt) = (poly::text(top)?, poly::text(low)?);
            out.push(Cand::text(
                "integral_order_reversed",
                integral_text(a, b, &low.sub(top)?)?,
                l5!(
                    "Wrong way round: that integral is negative. Between the crossings y = {tt} is above, so subtract y = {lt} from it.",
                    "Al revés: esa integral es negativa. Entre los cortes, y = {tt} está arriba, así que a ella se le resta y = {lt}.",
                    "Alderantziz: integral hori negatiboa da. Ebaki-puntuen artean y = {tt} dago goian; beraz, hari kendu behar zaio y = {lt}.",
                    "Al revés: aquesta integral és negativa. Entre els talls, y = {tt} és a dalt, així que a ella se li resta y = {lt}.",
                    "Ao revés: esa integral é negativa. Entre os cortes, y = {tt} está arriba, así que a ela réstaselle y = {lt}.",
                ),
            ));
            out.push(Cand::text(
                "curves_added",
                integral_text(a, b, &top.add(low)?)?,
                l5!(
                    "The height of the region is the top graph minus the bottom one, not their sum: ({tt}) − ({lt}).",
                    "La altura de la región es la gráfica de arriba menos la de abajo, no su suma: ({tt}) − ({lt}).",
                    "Eremuaren altuera goiko grafikoa ken behekoa da, ez bien batura: ({tt}) − ({lt}).",
                    "L’altura de la regió és la gràfica de dalt menys la de baix, no la suma: ({tt}) − ({lt}).",
                    "A altura da rexión é a gráfica de arriba menos a de abaixo, non a súa suma: ({tt}) − ({lt}).",
                ),
            ));
            out.push(Cand::text("limits_not_crossings", raw, meet));
        }
        Func::Area(..) => {
            let Ans::Num(ans) = c.answer()? else {
                return None;
            };
            let at = rs(ans);
            let net = total(&parts)?;
            if parts.len() > 1 {
                let sum: Vec<String> = parts.iter().map(|p| rs(abs(*p))).collect();
                let sum = sum.join(" + ");
                let msg = l5!(
                    "One part is above and the other below, and in a single integral they cancel out. Work out each part and add them as positive: {sum} = {at}.",
                    "Una parte está por encima y la otra por debajo, y en una sola integral se anulan. Calcula cada parte y súmalas en positivo: {sum} = {at}.",
                    "Zati bat gainetik dago eta bestea azpitik, eta integral bakar batean elkar anulatzen dute. Kalkulatu zati bakoitza eta batu positibo gisa: {sum} = {at}.",
                    "Una part és per sobre i l’altra per sota, i en una sola integral s’anul·len. Calcula cada part i suma-les en positiu: {sum} = {at}.",
                    "Unha parte está por riba e a outra por debaixo, e nunha soa integral anúlanse. Calcula cada parte e súmaas en positivo: {sum} = {at}.",
                );
                out.push(Cand::num("signed_area_net", net, msg.clone()));
                out.push(Cand::num("signed_area_net", abs(parts[0]), msg));
            }
            out.push(Cand::num(
                "negative_area",
                eval::neg(ans),
                l5!(
                    "An area is never negative. Subtract the bottom graph from the top one, or take the positive value: {at}.",
                    "Un área nunca es negativa. Resta la gráfica de abajo a la de arriba, o toma el valor positivo: {at}.",
                    "Azalera bat ez da inoiz negatiboa. Kendu goiko grafikoari behekoa, edo hartu balio positiboa: {at}.",
                    "Una àrea mai no és negativa. Resta la gràfica de baix a la de dalt, o pren el valor positiu: {at}.",
                    "Unha área nunca é negativa. Resta a gráfica de abaixo á de arriba, ou toma o valor positivo: {at}.",
                ),
            ));
            let alone = |p: &Poly| {
                let q = p.antideriv()?;
                eval::sub(q.at(b)?, q.at(a)?)
            };
            for p in [f, g] {
                if g.is_zero() {
                    break;
                }
                out.push(Cand::num(
                    "only_one_curve",
                    abs(alone(p)?),
                    l5!(
                        "That uses only one of the graphs. Integrate the difference between the top one and the bottom one: {at}.",
                        "Ahí solo has usado una de las gráficas. Integra la diferencia entre la de arriba y la de abajo: {at}.",
                        "Hor grafikoetako bat bakarrik erabili duzu. Integratu goikoaren eta behekoaren arteko kendura: {at}.",
                        "Aquí només has fet servir una de les gràfiques. Integra la diferència entre la de dalt i la de baix: {at}.",
                        "Aí só usaches unha das gráficas. Integra a diferenza entre a de arriba e a de abaixo: {at}.",
                    ),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

pub(super) fn candidates(p: &super::problem::Problem, given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Func(c) = p else {
        return;
    };
    let _ = match c {
        Func::Limit(f, to) => limit_cands(f, *to, given, out),
        Func::Excluded(_) | Func::Domain(_) | Func::CutX(_) | Func::CutY(_) => {
            domain_cands(c, given, out)
        }
        Func::Vertical(_) | Func::Horizontal(_) | Func::Oblique(_) | Func::Asymptotes(_) => {
            asymptote_cands(c, given, out)
        }
        Func::Behaviour(..)
        | Func::Interval { .. }
        | Func::Extreme(..)
        | Func::ExtremeValue(..) => growth_cands(c, given, out),
        Func::Opening(..) | Func::Inflection(..) | Func::InflectionPoint(_) => {
            curvature_cands(c, given, out)
        }
        Func::PickGraph(..) | Func::PickFunction(_) | Func::Statement(_) => {
            graph_cands(c, given, out)
        }
        Func::Region(..) | Func::Integral(..) | Func::Area(..) => area_cands(c, given, out),
    };
}
