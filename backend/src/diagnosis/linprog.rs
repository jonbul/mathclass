//! Linear programming (cycle 49, three extra skills of world 17): inequalities in x and y, their
//! regions and vertices, a stored question recovered from its expression, English prompt and
//! drawing (docs/API.md "Linear programming notation"), solved exactly, plus the mistake
//! heuristics.

use super::problem::Ans;
use super::{eval, l5, n, par, Cand, Given};
use crate::answer::{parse_point, Ratio};
use crate::figure::{Figure, GraphBorder};
use crate::l10n::L10n;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "linear_inequalities_plane",
    "feasible_region",
    "linear_programming",
];

/// Answer keys of "is this point a solution?" and of "how is it drawn?", in the order shown.
pub const STATUS: [&str; 4] = ["yes_inside", "yes_border", "no_border", "no_outside"];
pub const DRAWN: [&str; 4] = [
    "solid_with",
    "solid_without",
    "dashed_with",
    "dashed_without",
];
/// The names of a region's vertices.
pub const NAMES: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

pub type P = (i64, i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Le,
    Ge,
    Lt,
    Gt,
}

impl Op {
    pub fn text(self) -> &'static str {
        match self {
            Op::Le => "≤",
            Op::Ge => "≥",
            Op::Lt => "<",
            Op::Gt => ">",
        }
    }
    fn parse(s: &str) -> Option<Op> {
        [Op::Le, Op::Ge, Op::Lt, Op::Gt]
            .into_iter()
            .find(|o| o.text() == s)
    }
    /// `<` and `>` leave the border out.
    pub fn strict(self) -> bool {
        matches!(self, Op::Lt | Op::Gt)
    }
    /// `≤ ↔ ≥`, `< ↔ >`.
    pub fn flipped(self) -> Op {
        match self {
            Op::Le => Op::Ge,
            Op::Ge => Op::Le,
            Op::Lt => Op::Gt,
            Op::Gt => Op::Lt,
        }
    }
    /// `≤ ↔ <`, `≥ ↔ >`.
    pub fn other_border(self) -> Op {
        match self {
            Op::Le => Op::Lt,
            Op::Lt => Op::Le,
            Op::Ge => Op::Gt,
            Op::Gt => Op::Ge,
        }
    }
    fn holds(self, l: i64, r: i64) -> bool {
        match self {
            Op::Le => l <= r,
            Op::Ge => l >= r,
            Op::Lt => l < r,
            Op::Gt => l > r,
        }
    }
}

/// `ax + by op c`; with `solved`, written with y alone: `y op mx + n` (b = 1, a = −m, c = n).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ineq {
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub op: Op,
    pub solved: bool,
}

/// `3x − 2y`, `x`, `−y + 4`: coefficients of x and y and the constant.
fn parse_linear(s: &str) -> Option<[i64; 3]> {
    let mut out = [0; 3];
    let mut sign = 1;
    for (i, w) in s.split(' ').enumerate() {
        if i % 2 == 1 {
            sign = match w {
                "+" => 1,
                "−" => -1,
                _ => return None,
            };
            continue;
        }
        let (neg, w) = match w.strip_prefix('−') {
            Some(w) => (-1, w),
            None => (1, w),
        };
        let (k, num) = match w.chars().last()? {
            'x' => (0, &w[..w.len() - 1]),
            'y' => (1, &w[..w.len() - 1]),
            _ => (2, w),
        };
        let v: i64 = if num.is_empty() && k < 2 {
            1
        } else {
            num.chars().all(|c| c.is_ascii_digit()).then_some(())?;
            num.parse().ok().filter(|v| *v < 100_000)?
        };
        out[k] += sign * neg * v;
    }
    Some(out)
}

/// `3x − 2y + 5` (no zero terms; "0" when all are).
pub fn linear_text(cs: [i64; 3]) -> String {
    let mut s = String::new();
    for (c, v) in cs.iter().zip(["x", "y", ""]) {
        if *c == 0 {
            continue;
        }
        let k = c.abs();
        let body = if k == 1 && !v.is_empty() {
            v.to_string()
        } else {
            format!("{k}{v}")
        };
        s += match (s.is_empty(), *c < 0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        };
        s += &body;
    }
    if s.is_empty() {
        s.push('0');
    }
    s
}

/// `ax + by + c` with numbers in place: `2 × 4 + 3 × (−1)`.
pub fn put_in(cs: [i64; 3], (x, y): P) -> String {
    let mut s = String::new();
    for (c, v) in cs.iter().zip([Some(x), Some(y), None]) {
        if *c == 0 {
            continue;
        }
        let first = s.is_empty();
        let k = c.abs();
        let body = match v {
            None => k.to_string(),
            Some(v) if k == 1 && first && *c > 0 => n(v),
            Some(v) if k == 1 => par(v),
            Some(v) => format!("{k} × {}", par(v)),
        };
        s += match (first, *c < 0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        };
        s += &body;
    }
    s
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

impl Ineq {
    pub fn new(a: i64, b: i64, op: Op, c: i64) -> Ineq {
        Ineq {
            a,
            b,
            c,
            op,
            solved: false,
        }
    }

    pub fn parse(s: &str) -> Option<Ineq> {
        let w: Vec<&str> = s.split(' ').collect();
        let k = w.iter().position(|t| Op::parse(t).is_some())?;
        let op = Op::parse(w[k])?;
        let l = parse_linear(&w[..k].join(" "))?;
        let r = parse_linear(&w[k + 1..].join(" "))?;
        let i = Ineq {
            a: l[0] - r[0],
            b: l[1] - r[1],
            c: r[2] - l[2],
            op,
            solved: l == [0, 1, 0] && r[0] != 0 && r[1] == 0,
        };
        ((i.a, i.b) != (0, 0)).then_some(i)
    }

    pub fn text(&self) -> String {
        let op = self.op.text();
        if self.solved {
            return format!("y {op} {}", linear_text([-self.a, 0, self.c]));
        }
        format!("{} {op} {}", linear_text([self.a, self.b, 0]), n(self.c))
    }

    /// The equation of its border.
    pub fn border(&self) -> String {
        if self.solved {
            return format!("y = {}", linear_text([-self.a, 0, self.c]));
        }
        format!("{} = {}", linear_text([self.a, self.b, 0]), n(self.c))
    }

    pub fn with(self, op: Op) -> Ineq {
        Ineq { op, ..self }
    }

    /// x and y change places (written `ax + by`).
    pub fn swapped(self) -> Ineq {
        Ineq::new(self.b, self.a, self.op, self.c)
    }

    pub fn value(&self, (x, y): P) -> i64 {
        self.a * x + self.b * y
    }

    pub fn holds(&self, p: P) -> bool {
        self.op.holds(self.value(p), self.c)
    }

    pub fn on_border(&self, p: P) -> bool {
        self.value(p) == self.c
    }

    /// The same set of points gives the same numbers: a·x + b·y ≤ c (or < c) in lowest terms.
    pub fn canon(&self) -> (i64, i64, i64, bool) {
        let s = if matches!(self.op, Op::Ge | Op::Gt) {
            -1
        } else {
            1
        };
        let g = gcd(gcd(self.a, self.b), self.c).max(1) * s;
        (self.a / g, self.b / g, self.c / g, self.op.strict())
    }

    pub fn same(&self, o: &Ineq) -> bool {
        self.canon() == o.canon()
    }

    /// The numbers put in, with the true sign between the two sides: `2 × 4 + 3 = 11 > 8`,
    /// `x = 5 > 3`; a point of the border gives an equality: `2 × 4 = 8`, `x = 3`.
    pub fn check(&self, p: P) -> String {
        let sign = |l: i64, r: i64| if l < r { "<" } else { ">" };
        if self.solved {
            let cs = [-self.a, 0, self.c];
            let (t, v) = (put_in(cs, p), -self.a * p.0 + self.c);
            let y = n(p.1);
            return if p.1 == v {
                format!("{y} = {t}")
            } else {
                format!("{y} {} {t} = {}", sign(p.1, v), n(v))
            };
        }
        let v = self.value(p);
        let t = match (self.a, self.b) {
            (1, 0) => "x".to_string(),
            (0, 1) => "y".to_string(),
            _ => put_in([self.a, self.b, 0], p),
        };
        let c = n(self.c);
        if v == self.c {
            return format!("{t} = {c}");
        }
        format!("{t} = {} {} {c}", n(v), sign(v, self.c))
    }
}

/// `x ≥ 0, y ≥ 0, x + 2y ≤ 8`.
pub fn system_text(v: &[Ineq]) -> String {
    let v: Vec<String> = v.iter().map(Ineq::text).collect();
    v.join(", ")
}

pub fn parse_system(s: &str) -> Option<Vec<Ineq>> {
    s.split(", ").map(Ineq::parse).collect()
}

pub fn point_text((x, y): P) -> String {
    format!("({}, {})", n(x), n(y))
}

/// Where two borders meet.
pub fn meet(p: &Ineq, q: &Ineq) -> Option<(Ratio, Ratio)> {
    let det = p.a * q.b - q.a * p.b;
    if det == 0 {
        return None;
    }
    let f = |v: i64| eval::div(eval::int(v), eval::int(det));
    Some((f(p.c * q.b - q.c * p.b)?, f(p.a * q.c - q.a * p.c)?))
}

fn whole((x, y): (Ratio, Ratio)) -> Option<P> {
    (x.den == 1 && y.den == 1).then_some((x.num as i64, y.num as i64))
}

pub fn meet_whole(p: &Ineq, q: &Ineq) -> Option<P> {
    whole(meet(p, q)?)
}

/// The corners of the region of a system (borders included), whole numbers only: `None` when one
/// is not. In turn around the region, from the lowest one, the leftmost if two are.
pub fn corners(v: &[Ineq]) -> Option<Vec<P>> {
    let mut out: Vec<P> = vec![];
    for (i, p) in v.iter().enumerate() {
        for q in &v[i + 1..] {
            let Some((x, y)) = meet(p, q) else { continue };
            // (Both denominators are 1 when it is whole; otherwise compare with everything × den.)
            let inside = v.iter().all(|r| {
                let l = r.a as i128 * x.num * y.den + r.b as i128 * y.num * x.den;
                let c = r.c as i128 * x.den * y.den;
                match r.op {
                    Op::Le | Op::Lt => l <= c,
                    Op::Ge | Op::Gt => l >= c,
                }
            });
            if inside {
                let p = whole((x, y))?;
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    let k = out.len().max(1) as f64;
    let mid = |f: fn(&P) -> i64| out.iter().map(|p| f(p) as f64).sum::<f64>() / k;
    let (cx, cy) = (mid(|p| p.0), mid(|p| p.1));
    out.sort_by(|p, q| {
        let turn = |p: &P| (p.1 as f64 - cy).atan2(p.0 as f64 - cx);
        turn(p).total_cmp(&turn(q))
    });
    let first = (0..out.len()).min_by_key(|i| (out[*i].1, out[*i].0));
    out.rotate_left(first.unwrap_or(0));
    Some(out)
}

/// z = px + qy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    pub p: i64,
    pub q: i64,
}

impl Goal {
    pub fn text(&self) -> String {
        format!("z = {}", linear_text([self.p, self.q, 0]))
    }
    fn parse(s: &str) -> Option<Goal> {
        let [p, q, 0] = parse_linear(s.strip_prefix("z = ")?)? else {
            return None;
        };
        Some(Goal { p, q })
    }
    pub fn at(&self, (x, y): P) -> i64 {
        self.p * x + self.q * y
    }
    /// `3 × 4 + 2 × 1 = 14`.
    pub fn line(&self, p: P) -> String {
        let (t, v) = (put_in([self.p, self.q, 0], p), n(self.at(p)));
        if t == v {
            v
        } else {
            format!("{t} = {v}")
        }
    }
    /// The only best point (`None` in a tie).
    pub fn best(&self, pts: &[P], max: bool) -> Option<P> {
        let sign = if max { 1 } else { -1 };
        let top = pts.iter().map(|p| sign * self.at(*p)).max()?;
        let mut hits = pts.iter().filter(|p| sign * self.at(**p) == top);
        let first = *hits.next()?;
        hits.next().is_none().then_some(first)
    }
    /// `(0, 0): 0; (4, 0): 3 × 4 + 2 × 0 = 12`.
    pub fn table(&self, pts: &[P]) -> String {
        let v: Vec<String> = pts
            .iter()
            .map(|p| format!("{}: {}", point_text(*p), self.line(*p)))
            .collect();
        v.join("; ")
    }
}

// ------------------------------------------------------------------ drawings

/// The inequalities a graph draws: each border is solid or dashed, and the shaded part is on one
/// side of it.
pub fn drawn(fig: &Figure) -> Option<Vec<Ineq>> {
    let Figure::Graph {
        x_range,
        y_range,
        borders,
        areas,
        ..
    } = fig
    else {
        return None;
    };
    let pts = &areas.first()?.points;
    let k = pts.len() as f64;
    let mid = [0, 1].map(|i| pts.iter().map(|p| p[i]).sum::<f64>() / k);
    borders
        .iter()
        .map(|b| {
            let (p, q) = two_whole_points(b, *x_range, *y_range)?;
            let (mut a, mut bb) = (q.1 - p.1, p.0 - q.0);
            let g = gcd(a, bb) * if a < 0 || (a == 0 && bb < 0) { -1 } else { 1 };
            (a, bb) = (a / g, bb / g);
            let c = a * p.0 + bb * p.1;
            let inside = a as f64 * mid[0] + bb as f64 * mid[1] < c as f64;
            let op = match (inside, b.dashed) {
                (true, false) => Op::Le,
                (true, true) => Op::Lt,
                (false, false) => Op::Ge,
                (false, true) => Op::Gt,
            };
            Some(Ineq::new(a, bb, op, c))
        })
        .collect()
}

fn two_whole_points(b: &GraphBorder, xr: [i64; 2], yr: [i64; 2]) -> Option<(P, P)> {
    let (dx, dy) = (b.to[0] - b.from[0], b.to[1] - b.from[1]);
    let len = dx.hypot(dy);
    let mut on = (xr[0]..=xr[1])
        .flat_map(|x| (yr[0]..=yr[1]).map(move |y| (x, y)))
        .filter(|(x, y)| {
            let d = dx * (*y as f64 - b.from[1]) - dy * (*x as f64 - b.from[0]);
            (d / len).abs() < 1e-3
        });
    Some((on.next()?, on.next()?))
}

/// The same region: every inequality of one is in the other.
pub fn same_system(p: &[Ineq], q: &[Ineq]) -> bool {
    let within = |p: &[Ineq], q: &[Ineq]| p.iter().all(|i| q.iter().any(|j| i.same(j)));
    p.len() == q.len() && within(p, q) && within(q, p)
}

// ------------------------------------------------------------------ questions

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lp {
    /// Which point meets all of them (`yes`), or is no solution.
    Points {
        v: Vec<Ineq>,
        yes: bool,
    },
    Status(Ineq, P),
    /// Which inequality is drawn.
    Which(Ineq),
    /// Which of the drawings is the one of the system.
    Pick(Vec<Ineq>, Vec<Vec<Ineq>>),
    HowDrawn(Ineq),
    /// Where the border cuts the x-axis (y-axis).
    Cut(Ineq, bool),
    /// Which inequalities complete the drawn system (some are given).
    System(Vec<Ineq>, Vec<Ineq>),
    Meet(Ineq, Ineq),
    Vertex(Vec<Ineq>),
    /// Which inequality the point does not meet.
    Fails(Vec<Ineq>, P),
    Value(Goal, P),
    /// The best vertex by its name on the drawing.
    BestName(Goal, bool, Vec<(String, P)>),
    BestValue(Goal, bool, Vec<P>),
    /// The best point (`x = 4, y = 2` when `amounts`).
    BestPoint {
        z: Goal,
        max: bool,
        v: Vec<Ineq>,
        amounts: bool,
    },
    /// A condition in words: `a` and `b` are 1 for a total.
    Condition(Ineq),
    Objective(Goal),
}

/// The whole numbers of a sentence, in order.
fn ints(s: &str) -> Vec<i64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter_map(|w| w.parse().ok())
        .collect()
}

pub fn amounts_text((x, y): P) -> String {
    format!("x = {}, y = {}", n(x), n(y))
}

pub fn parse(expression: &str, prompt: &str, figure: Option<&Figure>) -> Option<Lp> {
    let has = |t: &str| prompt.contains(t);
    let max = !(has("z least") || has("least value") || has("lowest"));
    let (e, _) = expression.split_once(" → ").unwrap_or((expression, ""));
    if has("Which inequality is drawn") {
        let [i] = drawn(figure?)?[..] else {
            return None;
        };
        return Some(Lp::Which(i));
    }
    if has("Which graph shows") {
        let Figure::Graphs { graphs } = figure? else {
            return None;
        };
        let all = graphs.iter().map(drawn).collect::<Option<_>>()?;
        return Some(Lp::Pick(parse_system(e)?, all));
    }
    if has("complete the region") {
        let given = parse_system(e.strip_suffix(", ?")?)?;
        return Some(Lp::System(given, drawn(figure?)?));
    }
    if has("Which inequality says") {
        let i = match ints(prompt)[..] {
            [a, b, c] => Ineq::new(a, b, Op::Le, c),
            [c] if has("at least") => Ineq::new(1, 1, Op::Ge, c),
            [c] => Ineq::new(1, 1, Op::Le, c),
            _ => return None,
        };
        return Some(Lp::Condition(i));
    }
    if has("objective function") {
        let [p, q] = ints(prompt)[..] else {
            return None;
        };
        return Some(Lp::Objective(Goal { p, q }));
    }
    if let Some((rest, z)) = e.rsplit_once("z = ") {
        let z = format!("z = {z}");
        let rest = rest.trim_end_matches(", ");
        let (z, list) = match z.split_once(", (") {
            // `z = 3x + 2y, (4, 1)`
            Some((z, p)) => {
                let p = parse_point(&format!("({p}").replace('−', "-"))?;
                return Some(Lp::Value(Goal::parse(z)?, p));
            }
            None => (Goal::parse(&z)?, rest),
        };
        if list.is_empty() {
            let Figure::Graph { points, .. } = figure? else {
                return None;
            };
            let named: Vec<(String, P)> = points
                .iter()
                .filter_map(|p| Some((p.label.clone()?, (p.x as i64, p.y as i64))))
                .collect();
            if has("At which vertex") {
                return Some(Lp::BestName(z, max, named));
            }
            let pts = named.into_iter().map(|p| p.1).collect();
            return Some(Lp::BestValue(z, max, pts));
        }
        if list.starts_with('(') {
            let pts = list
                .split("), (")
                .map(|p| parse_point(&p.trim_matches(['(', ')']).replace('−', "-")))
                .collect::<Option<Vec<P>>>()?;
            return Some(Lp::BestValue(z, max, pts));
        }
        let v = parse_system(list)?;
        if has("At which point") || has("How many of each") {
            let amounts = has("How many of each");
            return Some(Lp::BestPoint { z, max, v, amounts });
        }
        return Some(Lp::BestValue(z, max, corners(&v)?));
    }
    let v = parse_system(e)?;
    let point = || {
        let p = &prompt[prompt.find('(')?..=prompt.find(')')?];
        parse_point(&p.replace('−', "-"))
    };
    match v[..] {
        _ if has("of these points is a vertex") => Some(Lp::Vertex(v)),
        _ if has("does it not meet") => Some(Lp::Fails(v, point()?)),
        [i, j] if has("do the borders") => Some(Lp::Meet(i, j)),
        [i] if has("Is the point") => Some(Lp::Status(i, point()?)),
        [i] if has("How is") => Some(Lp::HowDrawn(i)),
        [i] if has("cut the x-axis") => Some(Lp::Cut(i, true)),
        [i] if has("cut the y-axis") => Some(Lp::Cut(i, false)),
        _ if has("of these points") => Some(Lp::Points {
            v,
            yes: !has("is not a solution"),
        }),
        _ => None,
    }
}

fn read_point(s: &str) -> Option<P> {
    parse_point(&s.replace('−', "-"))
}

fn read_amounts(s: &str) -> Option<P> {
    let (x, y) = s.strip_prefix("x = ")?.split_once(", y = ")?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn graph_key(k: usize) -> &'static str {
    super::functions::GRAPHS[k]
}

impl Lp {
    /// The one choice for which `ok` holds.
    fn only(ch: Option<&[String]>, ok: impl Fn(&str) -> bool) -> Option<Ans> {
        let mut hits = ch?.iter().filter(|c| ok(c));
        let first = hits.next()?;
        hits.next().is_none().then(|| Ans::Text(first.clone()))
    }

    pub fn answer_among(&self, ch: Option<&[String]>) -> Option<Ans> {
        match self {
            Lp::Points { v, yes } => Lp::only(ch, |c| {
                read_point(c).is_some_and(|p| v.iter().all(|i| i.holds(p)) == *yes)
            }),
            Lp::Which(i) => Lp::only(ch, |c| Ineq::parse(c).is_some_and(|j| j.same(i))),
            Lp::System(given, all) => Lp::only(ch, |c| {
                parse_system(c).is_some_and(|mut v| {
                    v.extend(given.iter().copied());
                    same_system(&v, all)
                })
            }),
            Lp::Vertex(v) => {
                let at = corners(v)?;
                Lp::only(ch, |c| read_point(c).is_some_and(|p| at.contains(&p)))
            }
            _ => self.answer(),
        }
    }

    /// The correct answer (`None` when it needs the choices).
    pub fn answer(&self) -> Option<Ans> {
        let text = |s: &str| Some(Ans::Text(s.to_string()));
        let num = |v: i64| Some(Ans::Num(eval::int(v)));
        match self {
            Lp::Points { .. } | Lp::Which(_) | Lp::System(..) | Lp::Vertex(_) => None,
            Lp::Status(i, p) => text(status(i, *p)),
            Lp::Pick(v, all) => {
                let mut hits = (0..all.len()).filter(|k| same_system(v, &all[*k]));
                let k = hits.next()?;
                hits.next().is_none().then(|| text(graph_key(k)))?
            }
            Lp::HowDrawn(i) => text(how_drawn(i)?),
            Lp::Cut(i, x) => num(cut(i, *x)?),
            Lp::Meet(p, q) => meet_whole(p, q).map(|p| Ans::Text(point_text(p))),
            Lp::Fails(v, p) => {
                let mut bad = v.iter().filter(|i| !i.holds(*p));
                let first = bad.next()?;
                bad.next().is_none().then(|| Ans::Text(first.text()))
            }
            Lp::Value(z, p) => num(z.at(*p)),
            Lp::BestName(z, max, v) => {
                let pts: Vec<P> = v.iter().map(|p| p.1).collect();
                let best = z.best(&pts, *max)?;
                text(&v.iter().find(|p| p.1 == best)?.0)
            }
            Lp::BestValue(z, max, v) => num(z.at(z.best(v, *max)?)),
            Lp::BestPoint { z, max, v, amounts } => {
                let p = z.best(&corners(v)?, *max)?;
                Some(Ans::Text(if *amounts {
                    amounts_text(p)
                } else {
                    point_text(p)
                }))
            }
            Lp::Condition(i) => Some(Ans::Text(i.text())),
            Lp::Objective(z) => Some(Ans::Text(z.text())),
        }
    }
}

pub fn status(i: &Ineq, p: P) -> &'static str {
    match (i.holds(p), i.on_border(p)) {
        (true, false) => STATUS[0],
        (true, true) => STATUS[1],
        (false, true) => STATUS[2],
        (false, false) => STATUS[3],
    }
}

/// Solid or dashed, and on the side of (0, 0) or on the other (`None` when the border goes through
/// it).
pub fn how_drawn(i: &Ineq) -> Option<&'static str> {
    (i.c != 0).then_some(())?;
    let k = 2 * usize::from(i.op.strict()) + usize::from(!i.holds((0, 0)));
    Some(DRAWN[k])
}

/// The x (y) of the cut of the border with that axis, when it is whole.
pub fn cut(i: &Ineq, x: bool) -> Option<i64> {
    let k = if x { i.a } else { i.b };
    (k != 0 && i.c % k == 0).then(|| i.c / k)
}

// ------------------------------------------------------------------ mistakes

/// Two sentences together.
fn and(a: L10n, b: L10n) -> L10n {
    super::join(&super::join(&a, &L10n::same(" ")), &b)
}

pub(crate) fn border_rule(strict: bool) -> L10n {
    if strict {
        l5!(
            "The signs < and > leave the border out: it is drawn dashed.",
            "Los signos < y > dejan fuera la frontera: se dibuja discontinua.",
            "< eta > zeinuek muga kanpoan uzten dute: etenda marrazten da.",
            "Els signes < i > deixen fora la frontera: es dibuixa discontínua.",
            "Os signos < e > deixan fóra a fronteira: debúxase descontinua.",
        )
    } else {
        l5!(
            "The signs ≤ and ≥ include the border: it is drawn as a solid line.",
            "Los signos ≤ y ≥ incluyen la frontera: se dibuja continua.",
            "≤ eta ≥ zeinuek muga barne hartzen dute: marra jarraituz marrazten da.",
            "Els signes ≤ i ≥ inclouen la frontera: es dibuixa contínua.",
            "Os signos ≤ e ≥ inclúen a fronteira: debúxase continua.",
        )
    }
}

/// (0, 0), or the nearest easy point off the border, to choose the side.
fn test_point(i: &Ineq) -> P {
    [(0, 0), (1, 0), (0, 1)]
        .into_iter()
        .find(|p| !i.on_border(*p))
        .unwrap_or((1, 1))
}

pub(crate) fn side_rule(i: &Ineq) -> L10n {
    let p = test_point(i);
    let (at, check, t) = (point_text(p), i.check(p), i.text());
    if i.holds(p) {
        l5!(
            "Try a point such as {at} in {t}: {check}. It is a solution, so its side is the shaded one.",
            "Prueba un punto, por ejemplo {at}, en {t}: {check}. Es solución, así que se sombrea su lado.",
            "Probatu puntu bat, adibidez {at}, inekuazio honetan: {t}. {check}. Soluzioa da; beraz, haren aldea itzaleztatzen da.",
            "Prova un punt, per exemple {at}, a {t}: {check}. És solució, així que s’ombreja el seu costat.",
            "Proba un punto, por exemplo {at}, en {t}: {check}. É solución, así que se sombrea o seu lado.",
        )
    } else {
        l5!(
            "Try a point such as {at} in {t}: {check}. It is not a solution, so the other side is the shaded one.",
            "Prueba un punto, por ejemplo {at}, en {t}: {check}. No es solución, así que se sombrea el otro lado.",
            "Probatu puntu bat, adibidez {at}, inekuazio honetan: {t}. {check}. Ez da soluzioa; beraz, beste aldea itzaleztatzen da.",
            "Prova un punt, per exemple {at}, a {t}: {check}. No és solució, així que s’ombreja l’altre costat.",
            "Proba un punto, por exemplo {at}, en {t}: {check}. Non é solución, así que se sombrea o outro lado.",
        )
    }
}

fn fails_msg(i: &Ineq, p: P) -> L10n {
    let (at, t, check) = (point_text(p), i.text(), i.check(p));
    l5!(
        "The point {at} does not meet {t}: {check}.",
        "El punto {at} no cumple {t}: {check}.",
        "{at} puntuak ez du betetzen {t}: {check}.",
        "El punt {at} no compleix {t}: {check}.",
        "O punto {at} non cumpre {t}: {check}.",
    )
}

fn swapped_msg(i: &Ineq) -> L10n {
    let cut = |x: bool| {
        cut(i, x).map(|v| {
            if x {
                point_text((v, 0))
            } else {
                point_text((0, v))
            }
        })
    };
    if let (Some(px), Some(py), true) = (cut(true), cut(false), i.c != 0) {
        return l5!(
            "The numbers of x and y have changed places. The border of the right one cuts the axes at {px} and {py}: x goes first, along the horizontal axis.",
            "Los números de x e y están intercambiados. La frontera correcta corta los ejes en {px} y {py}: la x va primero, en el eje horizontal.",
            "x-ren eta y-ren zenbakiak trukatuta daude. Muga zuzenak {px} eta {py} puntuetan ebakitzen ditu ardatzak: x lehenengoa da, ardatz horizontalean.",
            "Els nombres de x i y estan intercanviats. La frontera correcta talla els eixos en {px} i {py}: la x va primer, a l’eix horitzontal.",
            "Os números de x e y están intercambiados. A fronteira correcta corta os eixes en {px} e {py}: o x vai primeiro, no eixe horizontal.",
        );
    }
    l5!(
        "x and y have changed places: x is read along the horizontal axis and y along the vertical one.",
        "La x y la y están intercambiadas: la x se lee en el eje horizontal y la y en el vertical.",
        "x eta y trukatuta daude: x ardatz horizontalean irakurtzen da, eta y bertikalean.",
        "La x i la y estan intercanviades: la x es llegeix a l’eix horitzontal i la y al vertical.",
        "O x e o y están intercambiados: o x lese no eixe horizontal e o y no vertical.",
    )
}

/// What is different between a wrong inequality and the right one.
fn compare(right: &Ineq, wrong: &Ineq) -> (&'static str, L10n) {
    let (r, w) = (right.canon(), wrong.canon());
    if (r.0, r.1, r.2) == (w.0, w.1, w.2) {
        return ("border_forgotten", border_rule(right.op.strict()));
    }
    if (r.0, r.1, r.2) == (-w.0, -w.1, -w.2) {
        return ("half_plane_side", side_rule(right));
    }
    if (r.0, r.1, r.2) == (w.1, w.0, w.2) || (r.0, r.1, r.2) == (-w.1, -w.0, -w.2) {
        return ("coordinates_swapped", swapped_msg(right));
    }
    let b = right.border();
    (
        "border_line_wrong",
        l5!(
            "That border is another line. The right one is {b}: check two of its points.",
            "Esa frontera es otra recta. La correcta es {b}: comprueba dos de sus puntos.",
            "Muga hori beste zuzen bat da. Muga egokia {b} da: egiaztatu haren bi puntu.",
            "Aquesta frontera és una altra recta. La correcta és {b}: comprova dos dels seus punts.",
            "Esa fronteira é outra recta. A correcta é {b}: comproba dous dos seus puntos.",
        ),
    )
}

/// The first inequality of `right` that `wrong` does not have, and the one it has instead.
fn compare_systems(right: &[Ineq], wrong: &[Ineq]) -> Option<(&'static str, L10n)> {
    let (k, r) = right
        .iter()
        .enumerate()
        .find(|(_, i)| !wrong.iter().any(|j| i.same(j)))?;
    let spare: Vec<&Ineq> = wrong
        .iter()
        .filter(|j| !right.iter().any(|i| i.same(j)))
        .collect();
    let w = spare.iter().min_by_key(|j| {
        let ((a, b, ..), (c, d, ..)) = (r.canon(), j.canon());
        let order = [(c, d), (-c, -d), (d, c), (-d, -c)];
        order.iter().position(|v| *v == (a, b)).unwrap_or(9)
    });
    let w = w.copied().or(wrong.get(k))?;
    Some(compare(r, w))
}

fn best_msg(z: &Goal, pts: &[P], max: bool) -> Option<L10n> {
    let best = z.best(pts, max)?;
    let (table, at, v) = (z.table(pts), point_text(best), n(z.at(best)));
    let zt = z.text();
    Some(if max {
        l5!(
            "Work out {zt} at every vertex: {table}. The greatest is {v}, at {at}.",
            "Calcula {zt} en todos los vértices: {table}. El mayor es {v}, en {at}.",
            "Kalkulatu {zt} erpin guztietan: {table}. Handiena {v} da, {at} puntuan.",
            "Calcula {zt} a tots els vèrtexs: {table}. El més gran és {v}, en {at}.",
            "Calcula {zt} en todos os vértices: {table}. O maior é {v}, en {at}.",
        )
    } else {
        l5!(
            "Work out {zt} at every vertex: {table}. The least is {v}, at {at}.",
            "Calcula {zt} en todos los vértices: {table}. El menor es {v}, en {at}.",
            "Kalkulatu {zt} erpin guztietan: {table}. Txikiena {v} da, {at} puntuan.",
            "Calcula {zt} a tots els vèrtexs: {table}. El més petit és {v}, en {at}.",
            "Calcula {zt} en todos os vértices: {table}. O menor é {v}, en {at}.",
        )
    })
}

fn opposite_msg(max: bool) -> L10n {
    if max {
        l5!(
            "That is the least value of z, and the greatest is asked.",
            "Ese es el valor mínimo de z, y se pide el máximo.",
            "Hori z-ren balio minimoa da, eta maximoa eskatzen da.",
            "Aquest és el valor mínim de z, i es demana el màxim.",
            "Ese é o valor mínimo de z, e pídese o máximo.",
        )
    } else {
        l5!(
            "That is the greatest value of z, and the least is asked.",
            "Ese es el valor máximo de z, y se pide el mínimo.",
            "Hori z-ren balio maximoa da, eta minimoa eskatzen da.",
            "Aquest és el valor màxim de z, i es demana el mínim.",
            "Ese é o valor máximo de z, e pídese o mínimo.",
        )
    }
}

/// A wrong best point: why it is wrong.
fn wrong_best(z: &Goal, max: bool, v: &[Ineq], pts: &[P], p: P) -> Option<(&'static str, L10n)> {
    if let Some(i) = v.iter().find(|i| !i.holds(p)) {
        return Some((
            "vertex_not_checked",
            and(
                fails_msg(i, p),
                l5!(
                    "It is outside the feasible region, so it cannot be the answer.",
                    "Está fuera de la región factible, así que no puede ser la respuesta.",
                    "Eskualde bideragarritik kanpo dago; beraz, ezin da erantzuna izan.",
                    "És fora de la regió factible, així que no pot ser la resposta.",
                    "Está fóra da rexión factible, así que non pode ser a resposta.",
                ),
            ),
        ));
    }
    let all = best_msg(z, pts, max)?;
    if z.best(pts, !max) == Some(p) {
        return Some(("max_min_swapped", and(opposite_msg(max), all)));
    }
    Some(("not_best_vertex", all))
}

fn one_point_msg(v: &[Ineq], p: P) -> Option<(&'static str, L10n)> {
    let i = v.iter().find(|i| !i.holds(p))?;
    if i.on_border(p) {
        return Some((
            "border_forgotten",
            and(fails_msg(i, p), border_rule(i.op.strict())),
        ));
    }
    let mirror = (p.1, p.0);
    if p.0 != p.1 && v.iter().all(|i| i.holds(mirror)) {
        let (x, y) = (n(p.0), n(p.1));
        return Some((
            "coordinates_swapped",
            and(
                fails_msg(i, p),
                l5!(
                    "The first number is x and the second is y: here x = {x} and y = {y}.",
                    "El primer número es la x y el segundo la y: aquí x = {x} e y = {y}.",
                    "Lehenengo zenbakia x da eta bigarrena y: hemen x = {x} eta y = {y}.",
                    "El primer nombre és la x i el segon la y: aquí x = {x} i y = {y}.",
                    "O primeiro número é o x e o segundo o y: aquí x = {x} e y = {y}.",
                ),
            ),
        ));
    }
    let code = if v.len() > 1 {
        "one_inequality_missed"
    } else {
        "half_plane_side"
    };
    Some((code, fails_msg(i, p)))
}

fn status_cand(i: &Ineq, p: P, given: &str) -> Option<(&'static str, L10n)> {
    let right = status(i, p);
    let (at, check) = (point_text(p), i.check(p));
    let on = |s: &str| s.ends_with("border");
    if on(right) && on(given) {
        let msg = l5!(
            "The point {at} is on the border: {check}.",
            "El punto {at} está en la frontera: {check}.",
            "{at} puntua mugan dago: {check}.",
            "El punt {at} és a la frontera: {check}.",
            "O punto {at} está na fronteira: {check}.",
        );
        return Some(("border_forgotten", and(msg, border_rule(i.op.strict()))));
    }
    if on(right) || on(given) {
        let line = i.border();
        let msg = if on(right) {
            l5!(
                "Put {at} in the inequality: {check}. Both sides are equal, so the point is on the border {line}.",
                "Sustituye {at} en la inecuación: {check}. Los dos lados son iguales, así que el punto está en la frontera {line}.",
                "Ordezkatu {at} inekuazioan: {check}. Bi aldeak berdinak dira; beraz, puntua {line} mugan dago.",
                "Substitueix {at} a la inequació: {check}. Els dos costats són iguals, així que el punt és a la frontera {line}.",
                "Substitúe {at} na inecuación: {check}. Os dous lados son iguais, así que o punto está na fronteira {line}.",
            )
        } else {
            l5!(
                "Put {at} in the inequality: {check}. The two sides are not equal, so the point is not on the border {line}.",
                "Sustituye {at} en la inecuación: {check}. Los dos lados no son iguales, así que el punto no está en la frontera {line}.",
                "Ordezkatu {at} inekuazioan: {check}. Bi aldeak ez dira berdinak; beraz, puntua ez dago {line} mugan.",
                "Substitueix {at} a la inequació: {check}. Els dos costats no són iguals, així que el punt no és a la frontera {line}.",
                "Substitúe {at} na inecuación: {check}. Os dous lados non son iguais, así que o punto non está na fronteira {line}.",
            )
        };
        return Some(("border_misplaced", msg));
    }
    let t = i.text();
    let msg = if right == STATUS[0] {
        l5!(
            "Put {at} in the inequality: {check}. That is what {t} asks for, so it is a solution.",
            "Sustituye {at} en la inecuación: {check}. Es justo lo que pide {t}, así que es solución.",
            "Ordezkatu {at} inekuazioan: {check}. Hori da, hain zuzen, {t} inekuazioak eskatzen duena; beraz, soluzioa da.",
            "Substitueix {at} a la inequació: {check}. És justament el que demana {t}, així que és solució.",
            "Substitúe {at} na inecuación: {check}. É xusto o que pide {t}, así que é solución.",
        )
    } else {
        l5!(
            "Put {at} in the inequality: {check}. That is the opposite of what {t} asks for, so it is not a solution.",
            "Sustituye {at} en la inecuación: {check}. Es lo contrario de lo que pide {t}, así que no es solución.",
            "Ordezkatu {at} inekuazioan: {check}. {t} inekuazioak eskatzen duenaren kontrakoa da; beraz, ez da soluzioa.",
            "Substitueix {at} a la inequació: {check}. És el contrari del que demana {t}, així que no és solució.",
            "Substitúe {at} na inecuación: {check}. É o contrario do que pide {t}, así que non é solución.",
        )
    };
    Some(("half_plane_side", msg))
}

fn how_drawn_cand(i: &Ineq, given: &str) -> Option<(&'static str, L10n)> {
    let right = how_drawn(i)?;
    let line = |s: &str| s.starts_with("solid");
    let side = |s: &str| s.ends_with("without");
    Some(
        match (line(right) == line(given), side(right) == side(given)) {
            (true, _) => ("half_plane_side", side_rule(i)),
            (_, true) => ("border_forgotten", border_rule(i.op.strict())),
            _ => (
                "border_forgotten",
                and(border_rule(i.op.strict()), side_rule(i)),
            ),
        },
    )
}

/// A point that is no vertex of the region.
fn not_vertex(v: &[Ineq], p: P) -> Option<(&'static str, L10n)> {
    if let Some(i) = v.iter().find(|i| !i.holds(p)) {
        let msg = and(
            fails_msg(i, p),
            l5!(
                "Two borders may meet outside the region: a vertex has to meet all the inequalities.",
                "Dos fronteras pueden cortarse fuera de la región: un vértice tiene que cumplir todas las inecuaciones.",
                "Bi muga eskualdetik kanpo ebaki daitezke: erpin batek inekuazio guztiak bete behar ditu.",
                "Dues fronteres es poden tallar fora de la regió: un vèrtex ha de complir totes les inequacions.",
                "Dúas fronteiras poden cortarse fóra da rexión: un vértice ten que cumprir todas as inecuacións.",
            ),
        );
        return Some(("vertex_not_checked", msg));
    }
    let at = point_text(p);
    let msg = if v.iter().any(|i| i.on_border(p)) {
        l5!(
            "The point {at} is on one border only. A vertex is a corner: two borders meet there.",
            "El punto {at} está en una sola frontera. Un vértice es una esquina: ahí se cortan dos fronteras.",
            "{at} puntua muga bakar batean dago. Erpina izkina bat da: bi muga ebakitzen dira han.",
            "El punt {at} és en una sola frontera. Un vèrtex és una cantonada: allà es tallen dues fronteres.",
            "O punto {at} está nunha soa fronteira. Un vértice é unha esquina: aí córtanse dúas fronteiras.",
        )
    } else {
        l5!(
            "The point {at} is inside the region, on no border. A vertex is a corner: two borders meet there.",
            "El punto {at} está dentro de la región, en ninguna frontera. Un vértice es una esquina: ahí se cortan dos fronteras.",
            "{at} puntua eskualdearen barruan dago, ez dago mugan. Erpina izkina bat da: bi muga ebakitzen dira han.",
            "El punt {at} és dins de la regió, en cap frontera. Un vèrtex és una cantonada: allà es tallen dues fronteres.",
            "O punto {at} está dentro da rexión, en ningunha fronteira. Un vértice é unha esquina: aí córtanse dúas fronteiras.",
        )
    };
    Some(("not_a_vertex", msg))
}

fn condition_cand(i: &Ineq, given: &str) -> Option<(&'static str, L10n)> {
    let g = Ineq::parse(given)?;
    let (a, b, c) = (i.a, i.b, i.c);
    let least = i.op == Op::Ge;
    let sign = |least: bool| {
        if least {
            l5!(
                "“At least {c}” means {c} or more: the sign is ≥.",
                "«Al menos {c}» significa {c} o más: el signo es ≥.",
                "«Gutxienez {c}» esaldiak {c} edo gehiago esan nahi du: zeinua ≥ da.",
                "«Almenys {c}» vol dir {c} o més: el signe és ≥.",
                "«Polo menos {c}» significa {c} ou máis: o signo é ≥.",
            )
        } else {
            l5!(
                "“At most {c}” means {c} or fewer: the sign is ≤.",
                "«Como máximo {c}» significa {c} o menos: el signo es ≤.",
                "«Gehienez {c}» esaldiak {c} edo gutxiago esan nahi du: zeinua ≤ da.",
                "«Com a màxim {c}» vol dir {c} o menys: el signe és ≤.",
                "«Como máximo {c}» significa {c} ou menos: o signo é ≤.",
            )
        }
    };
    if (g.a, g.b, g.c) == (a, b, c) {
        let code = if g.op.strict() && g.op.other_border() == i.op {
            "border_forgotten"
        } else {
            "constraint_reversed"
        };
        return Some((code, sign(least)));
    }
    if (a, b) == (1, 1) {
        return Some((
            "coefficients_ignored",
            l5!(
                "It is a total, so the two amounts are added, each counted once: x + y.",
                "Es un total, así que se suman las dos cantidades, contando cada una una vez: x + y.",
                "Guztizkoa da; beraz, bi kantitateak batu egiten dira, bakoitza behin zenbatuta: x + y.",
                "És un total, així que se sumen les dues quantitats, comptant cadascuna una vegada: x + y.",
                "É un total, así que se suman as dúas cantidades, contando cada unha unha vez: x + y.",
            ),
        ));
    }
    let code = if (g.a, g.b) == (b, a) {
        "coefficients_swapped"
    } else {
        "coefficients_ignored"
    };
    Some((
        code,
        l5!(
            "x is what comes first in the text and needs {a} each: {a}x. y needs {b} each: {b}y. Together, {a}x + {b}y.",
            "x es lo que se nombra primero y necesita {a} cada uno: {a}x. y necesita {b} cada uno: {b}y. En total, {a}x + {b}y.",
            "x testuan lehenengo aipatzen dena da, eta bakoitzak {a} behar ditu: {a}x. y bakoitzak {b} behar ditu: {b}y. Guztira, {a}x + {b}y.",
            "x és el que s’anomena primer i necessita {a} cadascun: {a}x. y necessita {b} cadascun: {b}y. En total, {a}x + {b}y.",
            "x é o que se nomea primeiro e precisa {a} cada un: {a}x. y precisa {b} cada un: {b}y. En total, {a}x + {b}y.",
        ),
    ))
}

fn objective_cand(z: &Goal, given: &str) -> Option<(&'static str, L10n)> {
    let g = Goal::parse(given)?;
    let (p, q) = (z.p, z.q);
    if (g.p, g.q) == (p, -q) {
        return Some((
            "wrong_operation",
            l5!(
                "Both products bring in money, so their profits are added: {p}x + {q}y.",
                "Los dos productos dan dinero, así que los beneficios se suman: {p}x + {q}y.",
                "Bi produktuek dirua ematen dute; beraz, irabaziak batu egiten dira: {p}x + {q}y.",
                "Els dos productes donen diners, així que els beneficis se sumen: {p}x + {q}y.",
                "Os dous produtos dan diñeiro, así que os beneficios súmanse: {p}x + {q}y.",
            ),
        ));
    }
    let code = if (g.p, g.q) == (q, p) {
        "coefficients_swapped"
    } else {
        "coefficients_ignored"
    };
    Some((
        code,
        l5!(
            "Each x gives {p} €, so x of them give {p}x; each y gives {q} €, so y of them give {q}y.",
            "Cada x da {p} €, así que en total dan {p}x; cada y da {q} €, así que en total dan {q}y.",
            "x bakoitzak {p} € ematen du; beraz, guztira {p}x. y bakoitzak {q} € ematen du; beraz, guztira {q}y.",
            "Cada x dona {p} €, així que en total donen {p}x; cada y dona {q} €, així que en total donen {q}y.",
            "Cada x dá {p} €, así que en total dan {p}x; cada y dá {q} €, así que en total dan {q}y.",
        ),
    ))
}

fn cut_cands(i: &Ineq, x: bool, out: &mut Vec<Cand>) -> Option<()> {
    let v = cut(i, x)?;
    let (coef, axis, other) = if x { (i.a, "x", "y") } else { (i.b, "y", "x") };
    let (eq, at) = (i.border(), n(v));
    if let Some(w) = cut(i, !x) {
        out.push(Cand::int(
            "axes_confused",
            w,
            l5!(
                "That is the cut with the {other}-axis. On the {axis}-axis {other} = 0: in {eq} that gives {axis} = {at}.",
                "Ese es el corte con el eje {other}. En el eje {axis}, {other} = 0: en {eq} queda {axis} = {at}.",
                "Hori {other} ardatzarekiko ebaki-puntua da. {axis} ardatzean {other} = 0 da: {eq} berdinketan {axis} = {at} geratzen da.",
                "Aquest és el tall amb l’eix {other}. A l’eix {axis}, {other} = 0: a {eq} queda {axis} = {at}.",
                "Ese é o corte co eixe {other}. No eixe {axis}, {other} = 0: en {eq} queda {axis} = {at}.",
            ),
        ));
    }
    if coef != 1 && !i.solved {
        let (k, c) = (
            linear_text(if x { [coef, 0, 0] } else { [0, coef, 0] }),
            n(i.c),
        );
        let d = par(coef);
        out.push(Cand::int(
            "divided_one_side",
            i.c,
            l5!(
                "One step is missing: {k} = {c}, and now divide by {d}: {axis} = {at}.",
                "Falta un paso: {k} = {c}, y ahora divide entre {d}: {axis} = {at}.",
                "Urrats bat falta da: {k} = {c}, eta orain zatitu {d} zenbakiaz: {axis} = {at}.",
                "Falta un pas: {k} = {c}, i ara divideix entre {d}: {axis} = {at}.",
                "Falta un paso: {k} = {c}, e agora divide entre {d}: {axis} = {at}.",
            ),
        ));
    }
    out.push(Cand::int(
        "wrong_sign",
        -v,
        super::algebra3::wrong_sign(&at),
    ));
    Some(())
}

fn best_value_cands(z: &Goal, max: bool, pts: &[P], out: &mut Vec<Cand>) -> Option<()> {
    let best = z.best(pts, max)?;
    let all = best_msg(z, pts, max)?;
    if let Some(p) = z.best(pts, !max) {
        out.push(Cand::int(
            "max_min_swapped",
            z.at(p),
            and(opposite_msg(max), all.clone()),
        ));
    }
    for p in pts {
        out.push(Cand::int("not_best_vertex", z.at(*p), all.clone()));
    }
    out.push(Cand::int(
        "coordinates_swapped",
        z.at((best.1, best.0)),
        value_msg(z, best),
    ));
    Some(())
}

/// Which number goes in place of x and which of y.
fn value_msg(z: &Goal, p: P) -> L10n {
    let (x, y, at, line, zt) = (n(p.0), n(p.1), point_text(p), z.line(p), z.text());
    l5!(
        "In {at} the first number is x = {x} and the second y = {y}. In {zt}: {line}.",
        "En {at} el primer número es x = {x} y el segundo y = {y}. En {zt}: {line}.",
        "{at} puntuan lehenengo zenbakia x = {x} da eta bigarrena y = {y}. {zt} funtzioan: {line}.",
        "En {at} el primer nombre és x = {x} i el segon y = {y}. A {zt}: {line}.",
        "En {at} o primeiro número é x = {x} e o segundo y = {y}. En {zt}: {line}.",
    )
}

fn value_cands(z: &Goal, p: P, out: &mut Vec<Cand>) {
    let (msg, line) = (value_msg(z, p), z.line(p));
    out.push(Cand::int(
        "coordinates_swapped",
        z.at((p.1, p.0)),
        msg.clone(),
    ));
    let one = l5!(
        "Both parts count: {line}.",
        "Cuentan las dos partes: {line}.",
        "Bi zatiek balio dute: {line}.",
        "Compten totes dues parts: {line}.",
        "Contan as dúas partes: {line}.",
    );
    out.push(Cand::int("divided_one_term", z.p * p.0, one.clone()));
    out.push(Cand::int("divided_one_term", z.q * p.1, one));
    let mult = l5!(
        "Each number in front multiplies its letter: {line}.",
        "Cada número que va delante multiplica a su letra: {line}.",
        "Aurreko zenbaki bakoitzak bere letra biderkatzen du: {line}.",
        "Cada nombre del davant multiplica la seva lletra: {line}.",
        "Cada número que vai diante multiplica a súa letra: {line}.",
    );
    out.push(Cand::int("coefficients_ignored", p.0 + p.1, mult));
    out.push(Cand::int(
        "wrong_sign",
        z.p * p.0 - z.q * p.1,
        l5!(
            "Look at the sign between the two parts: {line}.",
            "Fíjate en el signo que hay entre las dos partes: {line}.",
            "Begiratu bi zatien arteko zeinuari: {line}.",
            "Fixa’t en el signe que hi ha entre les dues parts: {line}.",
            "Fíxate no signo que hai entre as dúas partes: {line}.",
        ),
    ));
}

fn meet_cands(p: &Ineq, q: &Ineq, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    let at = meet_whole(p, q)?;
    let (e1, e2, t) = (p.border(), q.border(), point_text(at));
    out.push(Cand::text(
        "coordinates_swapped",
        point_text((at.1, at.0)),
        l5!(
            "Those are the two numbers, but x goes first: {t}.",
            "Son esos dos números, pero la x va primero: {t}.",
            "Bi zenbaki horiek dira, baina x lehenengo idazten da: {t}.",
            "Són aquests dos nombres, però la x va primer: {t}.",
            "Son eses dous números, pero o x vai primeiro: {t}.",
        ),
    ));
    let g = read_point(&given.raw)?;
    let (ok, bad) = match (p.on_border(g), q.on_border(g)) {
        (true, false) => (&e1, q),
        (false, true) => (&e2, p),
        _ => return Some(()),
    };
    let (gt, bt, check) = (point_text(g), bad.border(), bad.check(g));
    out.push(Cand::text(
        "one_inequality_missed",
        given.raw.clone(),
        l5!(
            "{gt} is on {ok}, but not on {bt}: {check}. The point has to be on both borders at once: solve the system.",
            "{gt} está en {ok}, pero no en {bt}: {check}. El punto tiene que estar en las dos fronteras a la vez: resuelve el sistema.",
            "{gt} puntua {ok} mugan dago, baina ez {bt} mugan: {check}. Puntuak bi mugetan egon behar du aldi berean: ebatzi sistema.",
            "{gt} és a {ok}, però no a {bt}: {check}. El punt ha de ser a les dues fronteres alhora: resol el sistema.",
            "{gt} está en {ok}, pero non en {bt}: {check}. O punto ten que estar nas dúas fronteiras á vez: resolve o sistema.",
        ),
    ));
    Some(())
}

/// A wrong choice, explained.
fn chosen(c: &Lp, raw: &str) -> Option<(&'static str, L10n)> {
    match c {
        Lp::Points { v, yes: true } => one_point_msg(v, read_point(raw)?),
        Lp::Points { v, yes: false } => {
            let p = read_point(raw)?;
            let (i, at) = (v.first()?, point_text(p));
            let (t, check) = (i.text(), i.check(p));
            Some((
                "solution_given",
                l5!(
                    "The point {at} does meet {t}: {check}. The one that does not is asked.",
                    "El punto {at} sí cumple {t}: {check}. Se pide el que no la cumple.",
                    "{at} puntuak bai, betetzen du {t}: {check}. Betetzen ez duena eskatzen da.",
                    "El punt {at} sí que compleix {t}: {check}. Es demana el que no la compleix.",
                    "O punto {at} si cumpre {t}: {check}. Pídese o que non a cumpre.",
                ),
            ))
        }
        Lp::Status(i, p) => status_cand(i, *p, raw),
        Lp::Which(i) => Some(compare(i, &Ineq::parse(raw)?)),
        Lp::Pick(v, all) => {
            let k = super::functions::GRAPHS.iter().position(|g| *g == raw)?;
            compare_systems(v, all.get(k)?)
        }
        Lp::HowDrawn(i) => how_drawn_cand(i, raw),
        Lp::System(given, all) => {
            let mut v = parse_system(raw)?;
            v.extend(given.iter().copied());
            compare_systems(all, &v)
        }
        Lp::Vertex(v) => not_vertex(v, read_point(raw)?),
        Lp::Fails(v, p) => {
            let i = Ineq::parse(raw)?;
            let bad = v.iter().find(|i| !i.holds(*p))?;
            let (at, t, check) = (point_text(*p), i.text(), i.check(*p));
            let ok = l5!(
                "The point {at} does meet {t}: {check}.",
                "El punto {at} sí cumple {t}: {check}.",
                "{at} puntuak bai, betetzen du {t}: {check}.",
                "El punt {at} sí que compleix {t}: {check}.",
                "O punto {at} si cumpre {t}: {check}.",
            );
            Some(("solution_given", and(ok, fails_msg(bad, *p))))
        }
        Lp::BestName(z, max, v) => {
            let pts: Vec<P> = v.iter().map(|p| p.1).collect();
            let p = v.iter().find(|p| p.0 == raw)?.1;
            wrong_best(z, *max, &[], &pts, p)
        }
        Lp::BestPoint { z, max, v, .. } => {
            let p = read_point(raw).or_else(|| read_amounts(raw))?;
            wrong_best(z, *max, v, &corners(v)?, p)
        }
        Lp::Condition(i) => condition_cand(i, raw),
        Lp::Objective(z) => objective_cand(z, raw),
        _ => None,
    }
}

pub(super) fn candidates(p: &super::problem::Problem, given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Lp(c) = p else {
        return;
    };
    match c {
        Lp::Cut(i, x) => {
            cut_cands(i, *x, out);
        }
        Lp::Value(z, p) => value_cands(z, *p, out),
        Lp::BestValue(z, max, pts) => {
            best_value_cands(z, *max, pts, out);
        }
        Lp::Meet(p, q) => {
            meet_cands(p, q, given, out);
        }
        _ => {
            if let Some((code, msg)) = chosen(c, &given.raw) {
                out.push(Cand::text(code, given.raw.clone(), msg));
            }
        }
    }
}
