//! World 13 (cycle 27, coordinate geometry & vectors): a stored question recovered from its
//! expression and English prompt (docs/API.md "World 13 notation"), solved independently of
//! the generators, plus the mistake heuristics.

use super::geometry::sqrt_rounded;
use super::problem::{int_tok, Ans};
use super::{l5, n, par, rs, Cand, Given};
use crate::answer::Ratio;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "distance_midpoint",
    "line_equations",
    "circles_plane",
    "vectors_basic",
    "vector_length_dot",
];

type P = (i64, i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coord {
    /// The length from `a` to `b` (whole, or rounded to 1 decimal place when not whole).
    Dist {
        a: P,
        b: P,
    },
    /// The length of the vector `u`.
    Length {
        u: P,
    },
    /// The exact length as `√n` (choice).
    ExactRoot {
        a: P,
        b: P,
    },
    Mid {
        a: P,
        b: P,
    },
    /// The endpoint B of AB given A and the midpoint M.
    End {
        a: P,
        m: P,
    },
    Slope {
        a: P,
        b: P,
    },
    /// `b` of y = mx + b through two points (`two`) or through `p` with slope `m`.
    Intercept {
        m: Ratio,
        p: P,
        line: bool,
    },
    Parallel {
        m: i64,
    },
    Perpendicular {
        m: i64,
    },
    Centre {
        a: i64,
        b: i64,
    },
    Radius {
        k: i64,
    },
    RadiusPoint {
        c: P,
        p: P,
    },
    Position {
        a: i64,
        b: i64,
        k: i64,
        p: P,
    },
    CircleEq {
        a: i64,
        b: i64,
        r: i64,
    },
    /// `ka·u + kb·v`.
    Combo {
        ka: i64,
        kb: i64,
        u: P,
        v: P,
    },
    Ab {
        a: P,
        b: P,
    },
    FindV {
        u: P,
        w: P,
    },
    Dot {
        u: P,
        v: P,
    },
    PerpK {
        u: P,
        c: i64,
    },
    PerpTo {
        u: P,
    },
}

// ------------------------------------------------------------------ parsing

/// `(3, −2)` → (3, −2).
fn pair(s: &str) -> Option<P> {
    let inner = s.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (a, b) = inner.split_once(", ")?;
    Some((int_tok(a)?, int_tok(b)?))
}

/// `A(3, −2)` with that name.
fn named(s: &str, name: &str) -> Option<P> {
    pair(s.trim().strip_prefix(name)?)
}

/// `u = (3, −2)`.
fn vector(s: &str, name: &str) -> Option<P> {
    pair(s.trim().strip_prefix(name)?.strip_prefix(" = ")?)
}

/// `y = 2x + 3` → (m, b).
fn line(s: &str) -> Option<(i64, i64)> {
    let rhs = s.trim().strip_prefix("y = ")?;
    let Some((coef, rest)) = rhs.split_once('x') else {
        return Some((0, int_tok(rhs)?));
    };
    let m = match coef {
        "" => 1,
        "−" => -1,
        c => int_tok(c)?,
    };
    let b = if rest.is_empty() {
        0
    } else if let Some(r) = rest.strip_prefix(" + ") {
        int_tok(r)?
    } else {
        -int_tok(rest.strip_prefix(" − ")?)?
    };
    Some((m, b))
}

/// `(x − 2)^2 + (y + 3)^2 = 25` → (2, −3, 25).
fn circle(s: &str) -> Option<(i64, i64, i64)> {
    let (lhs, k) = s.split_once(" = ")?;
    let (px, py) = lhs.split_once("^2 + ")?;
    let px = format!("{px}^2");
    let px = px.as_str();
    let centre = |p: &str, v: &str| -> Option<i64> {
        if p == format!("{v}^2") {
            return Some(0);
        }
        let rest = p.strip_prefix('(')?.strip_suffix(")^2")?.strip_prefix(v)?;
        match rest.strip_prefix(" − ") {
            Some(n) => int_tok(n),
            None => Some(-int_tok(rest.strip_prefix(" + ")?)?),
        }
    };
    Some((centre(px, "x")?, centre(py, "y")?, int_tok(k)?))
}

/// `2u − 3v`, `v − u`, `−2u`, `u + v` → (ku, kv).
fn combo(s: &str) -> Option<P> {
    let t = s.replace(" − ", " + −");
    let (mut ku, mut kv) = (0, 0);
    for term in t.split(" + ") {
        let var = term.chars().last()?;
        let coef = &term[..term.len() - var.len_utf8()];
        let k = match coef {
            "" => 1,
            "−" => -1,
            c => int_tok(c)?,
        };
        match var {
            'u' => ku += k,
            'v' => kv += k,
            _ => return None,
        }
    }
    Some((ku, kv))
}

/// Recover the problem behind a world 13 question. `None` for anything unexpected.
pub fn parse(key: &str, e: &str, prompt: &str) -> Option<Coord> {
    use Coord as C;
    let (given, asked) = e.trim().rsplit_once(" → ")?;
    let parts: Vec<&str> = given.split(", ").collect();
    let two = |x: &str, y: &str| -> Option<(P, P)> {
        // `A(1, 2), B(4, 6)`: four comma-separated pieces.
        let s = given;
        let i = s.find(&format!("), {y}("))?;
        Some((named(&s[..=i], x)?, named(&s[i + 3..], y)?))
    };
    Some(match (key, asked) {
        ("distance_midpoint", "AB = ?") => {
            let (a, b) = two("A", "B")?;
            if prompt.contains("exact length") {
                C::ExactRoot { a, b }
            } else {
                C::Dist { a, b }
            }
        }
        ("distance_midpoint", "M = ?") => {
            let (a, b) = two("A", "B")?;
            C::Mid { a, b }
        }
        ("distance_midpoint", "B = ?") => {
            let (a, m) = two("A", "M")?;
            C::End { a, m }
        }
        ("line_equations", "m = ?") => {
            let (a, b) = two("A", "B")?;
            C::Slope { a, b }
        }
        ("line_equations", "b = ?" | "y = ?") => {
            let line = asked == "y = ?";
            if let Some(m) = given.strip_prefix("m = ") {
                let (m, p) = m.split_once(", ")?;
                C::Intercept {
                    m: Ratio::new(int_tok(m)? as i128, 1)?,
                    p: named(p, "A")?,
                    line,
                }
            } else {
                let (a, b) = two("A", "B")?;
                C::Intercept {
                    m: Ratio::new((b.1 - a.1) as i128, (b.0 - a.0) as i128)?,
                    p: a,
                    line,
                }
            }
        }
        ("line_equations", "m∥ = ?") => C::Parallel { m: line(given)?.0 },
        ("line_equations", "m⊥ = ?") => C::Perpendicular { m: line(given)?.0 },
        ("circles_plane", "C = ?") => {
            let (a, b, _) = circle(given)?;
            C::Centre { a, b }
        }
        ("circles_plane", "r = ?") => {
            if given.starts_with("C(") {
                let (c, p) = two("C", "P")?;
                C::RadiusPoint { c, p }
            } else {
                C::Radius {
                    k: circle(given)?.2,
                }
            }
        }
        ("circles_plane", "?") => {
            if given.starts_with("C(") {
                let (c, r) = given.rsplit_once(", r = ")?;
                let c = named(c, "C")?;
                C::CircleEq {
                    a: c.0,
                    b: c.1,
                    r: int_tok(r)?,
                }
            } else {
                let (eq, p) = given.rsplit_once(", P")?;
                let (a, b, k) = circle(eq)?;
                C::Position {
                    a,
                    b,
                    k,
                    p: pair(p)?,
                }
            }
        }
        ("vectors_basic", "AB = ?") => {
            let (a, b) = two("A", "B")?;
            C::Ab { a, b }
        }
        ("vectors_basic", "v = ?") => {
            let (u, w) = given.split_once("), u + v = ")?;
            C::FindV {
                u: vector(&format!("{u})"), "u")?,
                w: pair(w)?,
            }
        }
        ("vectors_basic", a) => {
            let (ka, kb) = combo(a.strip_suffix(" = ?")?)?;
            let u = vector(&given[..given.find(')')? + 1], "u")?;
            let v = if kb != 0 {
                vector(&given[given.find("), ")? + 3..], "v")?
            } else {
                (0, 0)
            };
            C::Combo { ka, kb, u, v }
        }
        ("vector_length_dot", "|u| = ?") => C::Length {
            u: vector(given, "u")?,
        },
        ("vector_length_dot", "|AB| = ?") => {
            let (a, b) = two("A", "B")?;
            C::Dist { a, b }
        }
        ("vector_length_dot", "u · v = ?") => {
            let i = given.find("), v = ")?;
            C::Dot {
                u: vector(&given[..=i], "u")?,
                v: vector(&given[i + 3..], "v")?,
            }
        }
        ("vector_length_dot", "k = ?") => {
            let i = given.find("), v = (k, ")?;
            let c = given[i + 11..].split(')').next()?;
            C::PerpK {
                u: vector(&given[..=i], "u")?,
                c: int_tok(c)?,
            }
        }
        ("vector_length_dot", "v = ?") => {
            (parts.len() == 3 && parts[2] == "v ⊥ u").then_some(())?;
            C::PerpTo {
                u: vector(&given[..given.find(')')? + 1], "u")?,
            }
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------ answers

fn pt_text(p: P) -> String {
    format!("({}, {})", p.0, p.1)
}

/// `(3, −2)` for messages.
fn pt_show(p: P) -> String {
    format!("({}, {})", n(p.0), n(p.1))
}

fn int(v: i64) -> Ans {
    Ans::Num(Ratio {
        num: v as i128,
        den: 1,
    })
}

fn sq(a: P, b: P) -> i64 {
    (b.0 - a.0).pow(2) + (b.1 - a.1).pow(2)
}

fn line_text(m: Ratio, b: Ratio) -> Option<String> {
    (m.den == 1 && b.den == 1).then_some(())?;
    let (m, b) = (m.num as i64, b.num as i64);
    Some(crate::generators::world13::line_text(m, b))
}

fn circle_text(a: i64, b: i64, k: i64) -> String {
    crate::generators::world13::circle_text(a, b, k)
}

fn ratio(n: i64, d: i64) -> Option<Ratio> {
    Ratio::new(n as i128, d as i128)
}

/// b = y − m·x.
fn intercept(m: Ratio, p: P) -> Ratio {
    let num = p.1 as i128 * m.den - m.num * p.0 as i128;
    Ratio::new(num, m.den).unwrap_or(Ratio { num: 0, den: 1 })
}

impl Coord {
    /// The tolerance of a rounded length (0.05), `None` for exact answers.
    pub fn tolerance(&self) -> Option<Ratio> {
        use Coord as C;
        let s = match self {
            C::Dist { a, b } | C::RadiusPoint { c: a, p: b } => sq(*a, *b),
            C::Length { u } => sq((0, 0), *u),
            _ => return None,
        };
        sqrt_rounded(s)?.1
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        use Coord as C;
        Some(match self {
            C::Dist { a, b } | C::RadiusPoint { c: a, p: b } => {
                let (v, _) = sqrt_rounded(sq(*a, *b))?;
                Ans::Num(v)
            }
            C::Length { u } => Ans::Num(sqrt_rounded(sq((0, 0), *u))?.0),
            C::ExactRoot { a, b } => Ans::Text(format!("√{}", sq(*a, *b))),
            C::Mid { a, b } => {
                ((a.0 + b.0) % 2 == 0 && (a.1 + b.1) % 2 == 0).then_some(())?;
                Ans::Text(pt_text(((a.0 + b.0) / 2, (a.1 + b.1) / 2)))
            }
            C::End { a, m } => Ans::Text(pt_text((2 * m.0 - a.0, 2 * m.1 - a.1))),
            C::Slope { a, b } => Ans::Num(ratio(b.1 - a.1, b.0 - a.0)?),
            C::Intercept { m, p, line } => {
                let b = intercept(*m, *p);
                if *line {
                    Ans::Text(line_text(*m, b)?)
                } else {
                    Ans::Num(b)
                }
            }
            C::Parallel { m } => int(*m),
            C::Perpendicular { m } => Ans::Num(ratio(-1, *m)?),
            C::Centre { a, b } => Ans::Text(pt_text((*a, *b))),
            C::Radius { k } => {
                let (v, tol) = sqrt_rounded(*k)?;
                tol.is_none().then_some(())?;
                Ans::Num(v)
            }
            C::Position { a, b, k, p } => {
                let d = sq((*a, *b), *p);
                Ans::Text(
                    match d.cmp(k) {
                        std::cmp::Ordering::Less => "inside",
                        std::cmp::Ordering::Equal => "on",
                        std::cmp::Ordering::Greater => "outside",
                    }
                    .into(),
                )
            }
            C::CircleEq { a, b, r } => Ans::Text(circle_text(*a, *b, r * r)),
            C::Combo { ka, kb, u, v } => {
                Ans::Text(pt_text((ka * u.0 + kb * v.0, ka * u.1 + kb * v.1)))
            }
            C::Ab { a, b } => Ans::Text(pt_text((b.0 - a.0, b.1 - a.1))),
            C::FindV { u, w } => Ans::Text(pt_text((w.0 - u.0, w.1 - u.1))),
            C::Dot { u, v } => int(u.0 * v.0 + u.1 * v.1),
            C::PerpK { u, c } => {
                (u.0 != 0 && (u.1 * c) % u.0 == 0).then_some(())?;
                int(-u.1 * c / u.0)
            }
            // The generator's right choice: u turned a quarter turn anticlockwise.
            C::PerpTo { u } => Ans::Text(pt_text((-u.1, u.0))),
        })
    }
}

// ------------------------------------------------------------------ heuristics

fn len_cands(a: P, b: P, name: &str, out: &mut Vec<Cand>) {
    let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let s = dx * dx + dy * dy;
    if dx == 0 || dy == 0 {
        return;
    }
    let chain = format!(
        "{name} = √({dx}^2 + {dy}^2) = √({} + {}) = √{s}",
        dx * dx,
        dy * dy
    );
    let sum = dx + dy;
    out.push(Cand::int(
        "added_legs",
        sum,
        l5!(
            "Do not add the steps ({dx} + {dy} = {sum}): square them, add the squares and take the square root: {chain}.",
            "No sumes los pasos ({dx} + {dy} = {sum}): elévalos al cuadrado, suma los cuadrados y haz la raíz cuadrada: {chain}.",
            "Ez batu urratsak ({dx} + {dy} = {sum}): egin karratuak, batu karratuak eta atera erro karratua: {chain}.",
            "No sumis els passos ({dx} + {dy} = {sum}): eleva’ls al quadrat, suma els quadrats i fes l’arrel quadrada: {chain}.",
            "Non sumes os pasos ({dx} + {dy} = {sum}): elévaos ao cadrado, suma os cadrados e fai a raíz cadrada: {chain}.",
        ),
    ));
    out.push(Cand::int(
        "forgot_square_root",
        s,
        l5!(
            "{s} is the square of the length. Take the square root: {chain}.",
            "{s} es el cuadrado de la longitud. Haz la raíz cuadrada: {chain}.",
            "{s} luzeraren karratua da. Atera erro karratua: {chain}.",
            "{s} és el quadrat de la longitud. Fes l’arrel quadrada: {chain}.",
            "{s} é o cadrado da lonxitude. Fai a raíz cadrada: {chain}.",
        ),
    ));
}

fn swapped(p: P, out: &mut Vec<Cand>) {
    if p.0 == p.1 {
        return;
    }
    let (r, w) = (pt_show(p), pt_show((p.1, p.0)));
    out.push(Cand::text(
        "coordinates_swapped",
        pt_text((p.1, p.0)),
        l5!(
            "The x-coordinate comes first, then the y-coordinate: {r}, not {w}.",
            "Primero va la coordenada x y después la y: {r}, no {w}.",
            "Lehenengo x koordenatua doa eta gero y: {r}, ez {w}.",
            "Primer va la coordenada x i després la y: {r}, no {w}.",
            "Primeiro vai a coordenada x e despois a y: {r}, non {w}.",
        ),
    ));
}

fn reversed(right: P, line: &str, out: &mut Vec<Cand>) {
    let (r, w) = (pt_show(right), pt_show((-right.0, -right.1)));
    out.push(Cand::text(
        "vector_reversed",
        pt_text((-right.0, -right.1)),
        l5!(
            "You subtracted the wrong way round, so every sign is flipped: {line} = {r}, not {w}.",
            "Has restado al revés, así que todos los signos cambian: {line} = {r}, no {w}.",
            "Alderantziz kendu duzu; beraz, zeinu guztiak aldatu dira: {line} = {r}, ez {w}.",
            "Has restat al revés, així que tots els signes canvien: {line} = {r}, no {w}.",
            "Restaches ao revés, así que todos os signos cambian: {line} = {r}, non {w}.",
        ),
    ));
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Coords(c) = p else {
        return;
    };
    use Coord as C;
    match c {
        C::Dist { a, b } | C::ExactRoot { a, b } => len_cands(*a, *b, "AB", out),
        C::RadiusPoint { c, p } => len_cands(*c, *p, "r", out),
        C::Length { u } => len_cands((0, 0), *u, "|u|", out),
        C::Mid { a, b } => {
            let m = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            let s = (a.0 + b.0, a.1 + b.1);
            let (ms, ss) = (pt_show(m), pt_show(s));
            out.push(Cand::text(
                "midpoint_not_halved",
                pt_text(s),
                l5!(
                    "You added the coordinates but did not divide by 2: {ss} ÷ 2 → M = {ms}.",
                    "Has sumado las coordenadas pero no has dividido entre 2: {ss} ÷ 2 → M = {ms}.",
                    "Koordenatuak batu dituzu, baina ez duzu 2z zatitu: {ss} ÷ 2 → M = {ms}.",
                    "Has sumat les coordenades però no has dividit entre 2: {ss} ÷ 2 → M = {ms}.",
                    "Sumaches as coordenadas pero non dividiches entre 2: {ss} ÷ 2 → M = {ms}.",
                ),
            ));
            let h = ((b.0 - a.0) / 2, (b.1 - a.1) / 2);
            let hs = pt_show(h);
            out.push(Cand::text(
                "midpoint_half_difference",
                pt_text(h),
                l5!(
                    "{hs} is half of the step from A to B. The midpoint is the average: add the coordinates and halve, M = {ms}.",
                    "{hs} es la mitad del paso de A a B. El punto medio es la media: suma las coordenadas y divide entre 2, M = {ms}.",
                    "{hs} A-tik B-rako urratsaren erdia da. Erdiko puntua batez bestekoa da: batu koordenatuak eta zatitu 2z, M = {ms}.",
                    "{hs} és la meitat del pas d’A a B. El punt mitjà és la mitjana: suma les coordenades i divideix entre 2, M = {ms}.",
                    "{hs} é a metade do paso de A a B. O punto medio é a media: suma as coordenadas e divide entre 2, M = {ms}.",
                ),
            ));
            swapped(m, out);
        }
        C::End { a, m } => {
            let b = (2 * m.0 - a.0, 2 * m.1 - a.1);
            let bs = pt_show(b);
            let ms = pt_show(*m);
            if (a.0 + m.0) % 2 == 0 && (a.1 + m.1) % 2 == 0 {
                let w = ((a.0 + m.0) / 2, (a.1 + m.1) / 2);
                let ws = pt_show(w);
                out.push(Cand::text(
                    "endpoint_as_midpoint",
                    pt_text(w),
                    l5!(
                        "{ws} is the midpoint of A and M, but M is the midpoint: B is as far past M as A is before it, B = 2M − A = {bs}.",
                        "{ws} es el punto medio de A y M, pero M ya es el punto medio: B está tan lejos de M como A, B = 2M − A = {bs}.",
                        "{ws} A eta M-ren erdiko puntua da, baina M da erdiko puntua: B M-tik A bezain urrun dago, B = 2M − A = {bs}.",
                        "{ws} és el punt mitjà d’A i M, però M ja és el punt mitjà: B és tan lluny de M com A, B = 2M − A = {bs}.",
                        "{ws} é o punto medio de A e M, pero M xa é o punto medio: B está tan lonxe de M coma A, B = 2M − A = {bs}.",
                    ),
                ));
            }
            // M itself given as B.
            out.push(Cand::text(
                "endpoint_as_midpoint",
                pt_text(*m),
                l5!(
                    "{ms} is the midpoint M, not the endpoint B: B is as far past M as A is before it, B = 2M − A = {bs}.",
                    "{ms} es el punto medio M, no el extremo B: B está tan lejos de M como A, B = 2M − A = {bs}.",
                    "{ms} M erdiko puntua da, ez B muturra: B M-tik A bezain urrun dago, B = 2M − A = {bs}.",
                    "{ms} és el punt mitjà M, no l’extrem B: B és tan lluny de M com A, B = 2M − A = {bs}.",
                    "{ms} é o punto medio M, non o extremo B: B está tan lonxe de M coma A, B = 2M − A = {bs}.",
                ),
            ));
            // Only half the step from A to M added to M.
            let (dx, dy) = (m.0 - a.0, m.1 - a.1);
            if dx % 2 == 0 && dy % 2 == 0 {
                let h = (m.0 + dx / 2, m.1 + dy / 2);
                let hs = pt_show(h);
                out.push(Cand::text(
                    "endpoint_half_step",
                    pt_text(h),
                    l5!(
                        "{hs} goes only half the step from A to M past M. Go the whole step: B = M + (M − A) = {bs}.",
                        "{hs} avanza solo la mitad del paso de A a M después de M. Avanza el paso entero: B = M + (M − A) = {bs}.",
                        "{hs} A-tik M-rako urratsaren erdia bakarrik egiten du M-tik haratago. Egin urrats osoa: B = M + (M − A) = {bs}.",
                        "{hs} només avança la meitat del pas d’A a M més enllà de M. Avança el pas sencer: B = M + (M − A) = {bs}.",
                        "{hs} só avanza a metade do paso de A a M máis alá de M. Avanza o paso enteiro: B = M + (M − A) = {bs}.",
                    ),
                ));
            }
            swapped(b, out);
        }
        C::Slope { a, b } => {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let Some(m) = ratio(dy, dx) else { return };
            let chain = format!("m = {} ÷ {} = {}", n(dy), par(dx), rs(m));
            if let Some(w) = ratio(dx, dy) {
                out.push(Cand::num(
                    "rise_run_swapped",
                    w,
                    l5!(
                        "The slope is the change in y divided by the change in x (up ÷ across): {chain}.",
                        "La pendiente es el cambio en y dividido entre el cambio en x (subida ÷ avance): {chain}.",
                        "Malda y-ren aldaketa zati x-ren aldaketa da (igoera ÷ aurrerapena): {chain}.",
                        "El pendent és el canvi en y dividit entre el canvi en x (pujada ÷ avanç): {chain}.",
                        "A pendente é o cambio en y dividido entre o cambio en x (subida ÷ avance): {chain}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "wrong_sign",
                Ratio {
                    num: -m.num,
                    den: m.den,
                },
                l5!(
                    "Watch the signs: subtract in the same order on top and below. {chain}.",
                    "Cuidado con los signos: resta en el mismo orden arriba y abajo. {chain}.",
                    "Kontuz zeinuekin: kendu ordena berean goian eta behean. {chain}.",
                    "Compte amb els signes: resta en el mateix ordre a dalt i a baix. {chain}.",
                    "Coidado cos signos: resta na mesma orde arriba e abaixo. {chain}.",
                ),
            ));
        }
        C::Intercept { m, p, line } => {
            let b = intercept(*m, *p);
            let wrong = Ratio::new(p.1 as i128 * m.den + m.num * p.0 as i128, m.den).unwrap_or(b);
            let chain = format!("b = {} − {} × {} = {}", n(p.1), par_r(*m), par(p.0), rs(b));
            let msg = l5!(
                "b = y − m·x, not y + m·x: {chain}.",
                "b = y − m·x, no y + m·x: {chain}.",
                "b = y − m·x, ez y + m·x: {chain}.",
                "b = y − m·x, no y + m·x: {chain}.",
                "b = y − m·x, non y + m·x: {chain}.",
            );
            let ms = rs(*m);
            let msg2 = l5!(
                "{ms} is the slope m; b is where the line crosses the y-axis: {chain}.",
                "{ms} es la pendiente m; b es donde la recta corta el eje y: {chain}.",
                "{ms} m malda da; b zuzenak y ardatza ebakitzen duen tokia da: {chain}.",
                "{ms} és el pendent m; b és on la recta talla l’eix y: {chain}.",
                "{ms} é a pendente m; b é onde a recta corta o eixe y: {chain}.",
            );
            if *line {
                if let Some(t) = line_text(*m, wrong) {
                    out.push(Cand::text("intercept_sign_error", t, msg));
                }
                if let Some(t) = line_text(b, *m) {
                    out.push(Cand::text("slope_intercept_confused", t, msg2));
                }
            } else {
                out.push(Cand::num("intercept_sign_error", wrong, msg));
                out.push(Cand::num("slope_intercept_confused", *m, msg2));
            }
        }
        C::Parallel { m } => {
            let Some(w) = ratio(-1, *m) else { return };
            let ms = n(*m);
            out.push(Cand::num(
                "parallel_perpendicular_confused",
                w,
                l5!(
                    "That is the perpendicular slope. Parallel lines have the same slope: m∥ = {ms}.",
                    "Esa es la pendiente perpendicular. Las rectas paralelas tienen la misma pendiente: m∥ = {ms}.",
                    "Hori malda perpendikularra da. Zuzen paraleloek malda bera dute: m∥ = {ms}.",
                    "Aquest és el pendent perpendicular. Les rectes paral·leles tenen el mateix pendent: m∥ = {ms}.",
                    "Esa é a pendente perpendicular. As rectas paralelas teñen a mesma pendente: m∥ = {ms}.",
                ),
            ));
        }
        C::Perpendicular { m } => {
            let (Some(right), Some(inv)) = (ratio(-1, *m), ratio(1, *m)) else {
                return;
            };
            let chain = format!("m⊥ = −1 ÷ {} = {}", par(*m), rs(right));
            out.push(Cand::int(
                "perpendicular_not_reciprocal",
                -m,
                l5!(
                    "Changing the sign is not enough: also turn it upside down, {chain}.",
                    "No basta con cambiar el signo: también hay que darle la vuelta, {chain}.",
                    "Ez da nahikoa zeinua aldatzea: alderantzikatu ere egin behar da, {chain}.",
                    "No n’hi ha prou de canviar el signe: també cal girar-lo, {chain}.",
                    "Non abonda con cambiar o signo: tamén hai que darlle a volta, {chain}.",
                ),
            ));
            out.push(Cand::num(
                "perpendicular_not_negated",
                inv,
                l5!(
                    "Turning it upside down is not enough: also change the sign, {chain}.",
                    "No basta con darle la vuelta: también hay que cambiar el signo, {chain}.",
                    "Ez da nahikoa alderantzikatzea: zeinua ere aldatu behar da, {chain}.",
                    "No n’hi ha prou de girar-lo: també cal canviar el signe, {chain}.",
                    "Non abonda con darlle a volta: tamén hai que cambiar o signo, {chain}.",
                ),
            ));
            out.push(Cand::int(
                "parallel_perpendicular_confused",
                *m,
                l5!(
                    "That is the slope of a parallel line. Perpendicular slopes multiply to −1: {chain}.",
                    "Esa es la pendiente de una recta paralela. Las pendientes perpendiculares multiplicadas dan −1: {chain}.",
                    "Hori zuzen paralelo baten malda da. Malda perpendikularren biderkadura −1 da: {chain}.",
                    "Aquest és el pendent d’una recta paral·lela. Els pendents perpendiculars multiplicats donen −1: {chain}.",
                    "Esa é a pendente dunha recta paralela. As pendentes perpendiculares multiplicadas dan −1: {chain}.",
                ),
            ));
        }
        C::Centre { a, b } => {
            let (r, w) = (pt_show((*a, *b)), pt_show((-a, -b)));
            out.push(Cand::text(
                "centre_sign_flipped",
                pt_text((-a, -b)),
                l5!(
                    "(x − a)^2 has its centre at x = a: the sign in the bracket is the opposite. C = {r}, not {w}.",
                    "(x − a)^2 tiene el centro en x = a: el signo del paréntesis es el contrario. C = {r}, no {w}.",
                    "(x − a)^2 zirkunferentziaren zentroa x = a da: parentesiko zeinua alderantzizkoa da. C = {r}, ez {w}.",
                    "(x − a)^2 té el centre a x = a: el signe del parèntesi és el contrari. C = {r}, no {w}.",
                    "(x − a)^2 ten o centro en x = a: o signo da paréntese é o contrario. C = {r}, non {w}.",
                ),
            ));
            swapped((*a, *b), out);
        }
        C::Radius { k } => {
            let Some((r, None)) = sqrt_rounded(*k) else {
                return;
            };
            let rr = rs(r);
            out.push(Cand::int(
                "radius_squared",
                *k,
                l5!(
                    "The number on the right is r^2, the radius squared: r = √{k} = {rr}.",
                    "El número de la derecha es r^2, el radio al cuadrado: r = √{k} = {rr}.",
                    "Eskuineko zenbakia r^2 da, erradioaren karratua: r = √{k} = {rr}.",
                    "El nombre de la dreta és r^2, el radi al quadrat: r = √{k} = {rr}.",
                    "O número da dereita é r^2, o raio ao cadrado: r = √{k} = {rr}.",
                ),
            ));
        }
        C::CircleEq { a, b, r } => {
            let right = circle_text(*a, *b, r * r);
            out.push(Cand::text(
                "centre_sign_flipped",
                circle_text(-a, -b, r * r),
                l5!(
                    "With centre (a, b) the brackets are (x − a) and (y − b), opposite signs to the centre: {right}.",
                    "Con centro (a, b) los paréntesis son (x − a) e (y − b), con el signo contrario al del centro: {right}.",
                    "(a, b) zentroarekin parentesiak (x − a) eta (y − b) dira, zentroaren aurkako zeinuarekin: {right}.",
                    "Amb centre (a, b) els parèntesis són (x − a) i (y − b), amb el signe contrari al del centre: {right}.",
                    "Con centro (a, b) as parénteses son (x − a) e (y − b), co signo contrario ao do centro: {right}.",
                ),
            ));
        }
        C::Combo { ka, kb, u, v } => {
            let r = (ka * u.0 + kb * v.0, ka * u.1 + kb * v.1);
            if (*ka, *kb) == (1, -1) || (*ka, *kb) == (-1, 1) {
                let what = crate::generators::world13::combo_text(*ka, *kb);
                reversed(r, &what, out);
            }
            swapped(r, out);
        }
        C::Ab { a, b } => {
            reversed((b.0 - a.0, b.1 - a.1), "AB = B − A", out);
            swapped((b.0 - a.0, b.1 - a.1), out);
        }
        C::FindV { u, w } => reversed((w.0 - u.0, w.1 - u.1), "v = (u + v) − u", out),
        C::Dot { u, v } => {
            let d = u.0 * v.0 + u.1 * v.1;
            let w = u.0 * v.1 + u.1 * v.0;
            let chain = format!(
                "u · v = {} × {} + {} × {} = {}",
                n(u.0),
                par(v.0),
                par(u.1),
                par(v.1),
                n(d)
            );
            out.push(Cand::int(
                "dot_cross_multiplied",
                w,
                l5!(
                    "Multiply x by x and y by y, then add: {chain}.",
                    "Multiplica x por x e y por y, y luego suma: {chain}.",
                    "Biderkatu x bider x eta y bider y, eta gero batu: {chain}.",
                    "Multiplica x per x i y per y, i després suma: {chain}.",
                    "Multiplica x por x e y por y, e despois suma: {chain}.",
                ),
            ));
        }
        C::PerpK { u, c } => {
            if u.0 == 0 || (u.1 * c) % u.0 != 0 {
                return;
            }
            let k = -u.1 * c / u.0;
            let chain = format!(
                "{} × k + {} × {} = 0 → k = {}",
                n(u.0),
                par(u.1),
                par(*c),
                n(k)
            );
            out.push(Cand::int(
                "wrong_sign",
                -k,
                l5!(
                    "Right size, wrong sign: the dot product must be 0, {chain}.",
                    "El valor es correcto pero el signo no: el producto escalar debe ser 0, {chain}.",
                    "Balioa zuzena da, baina zeinua ez: biderkadura eskalarrak 0 izan behar du, {chain}.",
                    "El valor és correcte però el signe no: el producte escalar ha de ser 0, {chain}.",
                    "O valor é correcto pero o signo non: o produto escalar debe ser 0, {chain}.",
                ),
            ));
        }
        C::Position { .. } | C::PerpTo { .. } => {}
    }
}

/// A slope as a second operand: negatives and fractions in brackets.
fn par_r(m: Ratio) -> String {
    if m.den == 1 {
        par(m.num as i64)
    } else {
        format!("({})", rs(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ans(key: &str, e: &str, p: &str) -> String {
        parse(key, e, p)
            .unwrap_or_else(|| panic!("{key}: {e}"))
            .answer()
            .unwrap_or_else(|| panic!("{key}: no answer {e}"))
            .to_answer_string()
    }

    #[test]
    fn parses_every_documented_shape() {
        let d = "distance_midpoint";
        assert_eq!(
            ans(d, "A(1, 2), B(4, 6) → AB = ?", "Find the length of AB."),
            "5"
        );
        assert_eq!(
            ans(
                d,
                "A(1, 2), B(4, 7) → AB = ?",
                "Find the length of AB. Round to 1 decimal place."
            ),
            "29/5"
        );
        assert_eq!(
            ans(
                d,
                "A(1, 2), B(4, 7) → AB = ?",
                "Find the exact length of AB."
            ),
            "√34"
        );
        assert_eq!(ans(d, "A(2, 3), B(6, −1) → M = ?", ""), "(4, 1)");
        assert_eq!(ans(d, "A(1, 2), M(3, 5) → B = ?", ""), "(5, 8)");
        let l = "line_equations";
        assert_eq!(ans(l, "A(1, 2), B(3, 8) → m = ?", ""), "3");
        assert_eq!(ans(l, "A(1, 2), B(5, 4) → m = ?", ""), "1/2");
        assert_eq!(ans(l, "A(1, 5), B(3, 9) → b = ?", ""), "3");
        assert_eq!(ans(l, "m = 3, A(2, 1) → b = ?", ""), "-5");
        assert_eq!(ans(l, "A(1, 5), B(3, 9) → y = ?", ""), "y = 2x + 3");
        assert_eq!(ans(l, "m = −1, A(2, 1) → y = ?", ""), "y = −x + 3");
        assert_eq!(ans(l, "y = 2x + 1 → m⊥ = ?", ""), "-1/2");
        assert_eq!(ans(l, "y = −x + 4 → m∥ = ?", ""), "-1");
        assert_eq!(ans(l, "y = 3x → m∥ = ?", ""), "3");
        let c = "circles_plane";
        assert_eq!(ans(c, "(x − 2)^2 + (y + 3)^2 = 25 → C = ?", ""), "(2, -3)");
        assert_eq!(ans(c, "x^2 + (y − 1)^2 = 16 → r = ?", ""), "4");
        assert_eq!(ans(c, "(x − 1)^2 + (y − 2)^2 = 25, P(4, 6) → ?", ""), "on");
        assert_eq!(
            ans(c, "(x − 1)^2 + (y − 2)^2 = 25, P(7, 2) → ?", ""),
            "outside"
        );
        assert_eq!(ans(c, "C(1, 2), P(4, 6) → r = ?", ""), "5");
        assert_eq!(
            ans(c, "C(2, −3), r = 5 → ?", ""),
            "(x − 2)^2 + (y + 3)^2 = 25"
        );
        let v = "vectors_basic";
        assert_eq!(ans(v, "u = (3, −1), v = (2, 4) → u + v = ?", ""), "(5, 3)");
        assert_eq!(
            ans(v, "u = (3, −1), v = (2, 4) → 2u − 3v = ?", ""),
            "(0, -14)"
        );
        assert_eq!(ans(v, "u = (3, −1), v = (2, 4) → v − u = ?", ""), "(-1, 5)");
        assert_eq!(ans(v, "u = (3, −1) → −2u = ?", ""), "(-6, 2)");
        assert_eq!(ans(v, "A(1, 2), B(4, −1) → AB = ?", ""), "(3, -3)");
        assert_eq!(ans(v, "u = (3, 1), u + v = (5, −2) → v = ?", ""), "(2, -3)");
        let k = "vector_length_dot";
        assert_eq!(ans(k, "u = (3, 4) → |u| = ?", ""), "5");
        assert_eq!(ans(k, "A(1, 2), B(4, 6) → |AB| = ?", ""), "5");
        assert_eq!(ans(k, "u = (2, 3), v = (4, −1) → u · v = ?", ""), "5");
        assert_eq!(ans(k, "u = (2, 3), v = (k, −4), u ⊥ v → k = ?", ""), "6");
        assert!(parse(k, "u = (2, 3), v ⊥ u → v = ?", "").is_some());
    }

    #[test]
    fn rejects_garbage() {
        for (k, e) in [
            ("distance_midpoint", "A(1, 2) → AB = ?"),
            ("line_equations", "y = 2z + 1 → m∥ = ?"),
            ("circles_plane", "(x − 2)^3 + (y + 3)^2 = 25 → C = ?"),
            ("vectors_basic", "u = (3, −1) → 2w = ?"),
            ("vector_length_dot", "u = (2, 3) → |w| = ?"),
            ("pythagoras", "A(1, 2), B(4, 6) → AB = ?"),
        ] {
            assert!(
                parse(k, e, "").and_then(|c| c.answer()).is_none(),
                "{k}: {e}"
            );
        }
    }
}
