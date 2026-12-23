//! World 13 — coordinate geometry & vectors (cycle 27, docs/API.md "World 13 notation"):
//! `distance_midpoint`, `line_equations`, `circles_plane`, `vectors_basic` and
//! `vector_length_dot`. Points and vectors are whole; lengths are exact whole numbers except the
//! hardest level's rounded ones (1 decimal place, tolerance 0.05) and its exact `√n` choices.

use super::{
    choice_q, frac_reduced, int, par, ranked_choices, tier, tr, typed, wants_choice, Input,
    Question, MINUS,
};
use crate::answer::point_str;
use crate::figure::{Figure, GraphCircle, GraphPoint, GraphVector};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

type P = (i64, i64);

// ------------------------------------------------------------------ shared helpers

/// `(3, −2)` as shown in expressions, choices and explanations.
pub(crate) fn pt(p: P) -> String {
    format!("({}, {})", int(p.0), int(p.1))
}

/// `A(3, −2)`.
fn named(name: &str, p: P) -> String {
    format!("{name}{}", pt(p))
}

/// Galician `de` + article: "de a recta" → "da recta", "de o" → "do", "de os" → "dos", "de as" → "das".
pub(crate) fn gl_de(s: &str) -> String {
    let (w, rest) = s.split_once(' ').unwrap_or((s, ""));
    let c = match w {
        "a" => "da",
        "o" => "do",
        "as" => "das",
        "os" => "dos",
        _ => return format!("de {s}"),
    };
    if rest.is_empty() {
        c.to_string()
    } else {
        format!("{c} {rest}")
    }
}

fn l5(en: String, es: String, eu: String, ca: String, gl: String) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

/// Coordinates of the points of world 13 stay within ±`LIM`.
pub(crate) const LIM: i64 = 8;

fn inside(p: P) -> bool {
    p.0.abs() <= LIM && p.1.abs() <= LIM
}

fn rand_pt<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> P {
    (rng.gen_range(lo..=hi), rng.gen_range(lo..=hi))
}

/// Whether `n ≥ 0` is a perfect square.
pub(crate) fn is_square(n: i64) -> bool {
    n >= 0 && {
        let r = (n as f64).sqrt().round() as i64;
        r * r == n
    }
}

/// A length rounded to 1 decimal place, whole results without `.0` (`5.8`, `6`).
pub(crate) fn round1(v: f64) -> String {
    let t = (v * 10.0).round() as i64;
    if t % 10 == 0 {
        (t / 10).to_string()
    } else {
        format!("{}.{}", t / 10, t % 10)
    }
}

/// The drawing: a square grid around everything shown (0 always in view).
fn graph(points: &[(&str, P)], circles: &[(P, i64)], vectors: &[(P, P, Option<&str>)]) -> Figure {
    let (mut x0, mut x1, mut y0, mut y1) = (-1i64, 1i64, -1i64, 1i64);
    let mut grow = |x: i64, y: i64| {
        x0 = x0.min(x - 1);
        x1 = x1.max(x + 1);
        y0 = y0.min(y - 1);
        y1 = y1.max(y + 1);
    };
    for (_, p) in points {
        grow(p.0, p.1);
    }
    for (c, r) in circles {
        grow(c.0 - r, c.1 - r);
        grow(c.0 + r, c.1 + r);
    }
    for (a, b, _) in vectors {
        grow(a.0, a.1);
        grow(b.0, b.1);
    }
    Figure::Graph {
        x_range: [x0, x1],
        y_range: [y0, y1],
        x_step: 1,
        y_step: 1,
        poly: None,
        points: points
            .iter()
            .map(|(l, p)| GraphPoint {
                x: p.0 as f64,
                y: p.1 as f64,
                label: Some(l.to_string()),
            })
            .collect(),
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: circles
            .iter()
            .map(|(c, r)| GraphCircle {
                cx: c.0 as f64,
                cy: c.1 as f64,
                r: *r as f64,
            })
            .collect(),
        vectors: vectors
            .iter()
            .map(|(a, b, l)| GraphVector {
                from: [a.0 as f64, a.1 as f64],
                to: [b.0 as f64, b.1 as f64],
                label: l.map(String::from),
            })
            .collect(),
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

/// A whole-number question: typed `integer`, or a choice among `cands` (typical mistakes first).
fn int_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expr: String,
    ans: i64,
    cands: Vec<i64>,
    expl: L10n,
) -> Question {
    if choice {
        let mut c: Vec<String> = cands.into_iter().map(int).collect();
        c.extend([ans + 1, ans - 1, ans + 2, ans - 2].map(int));
        let choices = ranked_choices(rng, &ans.to_string(), c);
        choice_q(prompt, expr, choices, int(ans), Some(expl))
    } else {
        typed(Input::Integer, prompt, expr, ans.to_string(), Some(expl))
    }
}

/// A point/vector question: typed `point`, or a choice among `cands`.
fn point_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expr: String,
    ans: P,
    cands: Vec<P>,
    expl: L10n,
) -> Question {
    if choice {
        let mut c: Vec<String> = cands.into_iter().filter(|p| *p != ans).map(pt).collect();
        c.extend(
            [
                (ans.0 + 1, ans.1),
                (ans.0, ans.1 - 1),
                (ans.0 - 1, ans.1 + 1),
            ]
            .map(pt),
        );
        let choices = ranked_choices(rng, &pt(ans), c);
        choice_q(prompt, expr, choices, pt(ans), Some(expl))
    } else {
        typed(
            Input::Point,
            prompt,
            expr,
            point_str(ans.0, ans.1),
            Some(expl),
        )
    }
}

/// A fraction/whole number for display with U+2212 (`−1/2`, `3`).
fn fr(n: i64, d: i64) -> String {
    frac_reduced(n, d).replace('-', MINUS)
}

/// A slope question: typed `fraction` (by value, lowest terms not required) or a choice.
fn slope_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expr: String,
    (n, d): P,
    cands: Vec<P>,
    expl: L10n,
) -> Question {
    if choice {
        let mut c: Vec<String> = cands
            .into_iter()
            .filter(|(_, b)| *b != 0)
            .map(|(a, b)| fr(a, b))
            .collect();
        c.extend([(n + d, d), (n - d, d), (2 * n, d)].map(|(a, b)| fr(a, b)));
        let ans = fr(n, d);
        let choices = ranked_choices(rng, &ans, c);
        choice_q(prompt, expr, choices, ans, Some(expl))
    } else {
        typed(
            Input::Fraction,
            prompt,
            expr,
            frac_reduced(n, d),
            Some(expl),
        )
    }
}

// ------------------------------------------------------------------ distance_midpoint

const TRIPLES_EASY: [P; 2] = [(3, 4), (4, 3)];
const TRIPLES_MID: [P; 4] = [(6, 8), (8, 6), (5, 12), (12, 5)];

fn signed<R: Rng + ?Sized>(rng: &mut R, (a, b): P) -> P {
    (
        if rng.gen_bool(0.5) { a } else { -a },
        if rng.gen_bool(0.5) { b } else { -b },
    )
}

/// A displacement for a whole length: a triple or along a grid line.
fn whole_step<R: Rng + ?Sized>(rng: &mut R, t: usize) -> P {
    let base = match (t, rng.gen_range(0..4)) {
        (_, 0) => {
            let k = rng.gen_range(2..=8);
            if rng.gen_bool(0.5) {
                (k, 0)
            } else {
                (0, k)
            }
        }
        (0, _) => *TRIPLES_EASY.choose(rng).unwrap(),
        _ => *[TRIPLES_EASY.as_slice(), TRIPLES_MID.as_slice()]
            .concat()
            .choose(rng)
            .unwrap(),
    };
    if t == 0 {
        base
    } else {
        signed(rng, base)
    }
}

/// Two points `A`, `B = A + d` inside the grid.
fn pair_with<R: Rng + ?Sized>(rng: &mut R, d: P, lo: i64) -> (P, P) {
    loop {
        let a = rand_pt(rng, lo, LIM);
        let b = (a.0 + d.0, a.1 + d.1);
        if inside(b) {
            return (a, b);
        }
    }
}

fn dist_prompt() -> L10n {
    tr(
        "Find the length of AB.",
        "Halla la longitud de AB.",
        "Aurkitu AB-ren luzera.",
        "Troba la longitud d’AB.",
        "Acha a lonxitude de AB.",
    )
}

fn round_note() -> L10n {
    tr(
        " Round to 1 decimal place.",
        " Redondea a 1 decimal.",
        " Biribildu hamartar batera.",
        " Arrodoneix a 1 decimal.",
        " Arredonda a 1 decimal.",
    )
}

fn join2(a: &L10n, b: &L10n) -> L10n {
    super::join(a, "", b)
}

/// `AB = √((4 − 1)^2 + (6 − 2)^2) = √(9 + 16) = √25`.
/// `a + b` with a negative second operand bracketed; no term is ever dropped (`8 + 0`).
fn plus(a: i64, b: i64) -> String {
    format!("{} + {}", int(a), par(b))
}

fn dist_line(name: &str, a: P, b: P) -> String {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if dx == 0 || dy == 0 {
        // Along a grid line: the plain difference, larger coordinate first (the caller adds the
        // result), so no square root is mixed in.
        let (p, q) = if dx == 0 { (b.1, a.1) } else { (b.0, a.0) };
        let (hi, lo) = (p.max(q), p.min(q));
        return format!("{name} = {} − {}", int(hi), par(lo));
    }
    format!(
        "{name} = √(({} − {})^2 + ({} − {})^2) = √({} + {}) = √{}",
        int(b.0),
        par(a.0),
        int(b.1),
        par(a.1),
        dx * dx,
        dy * dy,
        dx * dx + dy * dy
    )
}

fn distance_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let expr_of = |a: P, b: P| format!("{}, {} → AB = ?", named("A", a), named("B", b));
    if t < 2 {
        let d = whole_step(rng, t);
        let (a, b) = pair_with(rng, d, if t == 0 { 0 } else { -LIM });
        let s = d.0 * d.0 + d.1 * d.1;
        let r = (s as f64).sqrt().round() as i64;
        let expl = L10n::same(format!("{} = {r}", dist_line("AB", a, b)));
        let cands = vec![d.0.abs() + d.1.abs(), s, r + 1];
        return int_q(rng, choice, dist_prompt(), expr_of(a, b), r, cands, expl)
            .with_figure(graph(&[("A", a), ("B", b)], &[], &[]));
    }
    let d = loop {
        let raw = (rng.gen_range(1..=7), rng.gen_range(1..=7));
        let d = signed(rng, raw);
        if !is_square(d.0 * d.0 + d.1 * d.1) {
            break d;
        }
    };
    let (a, b) = pair_with(rng, d, -LIM);
    let s = d.0 * d.0 + d.1 * d.1;
    let fig = graph(&[("A", a), ("B", b)], &[], &[]);
    if choice {
        let prompt = tr(
            "Find the exact length of AB.",
            "Halla la longitud exacta de AB.",
            "Aurkitu AB-ren luzera zehatza.",
            "Troba la longitud exacta d’AB.",
            "Acha a lonxitude exacta de AB.",
        );
        let ans = format!("√{s}");
        let mut c = vec![(d.0.abs() + d.1.abs()).to_string(), s.to_string()];
        let diff = (d.0 * d.0 - d.1 * d.1).abs();
        for k in [diff, s + 2, s - 2, s + 4, s - 3] {
            if k > 1 && k != s && !is_square(k) {
                c.push(format!("√{k}"));
            }
        }
        let choices = ranked_choices(rng, &ans, c);
        let expl = L10n::same(dist_line("AB", a, b));
        return choice_q(prompt, expr_of(a, b), choices, ans, Some(expl)).with_figure(fig);
    }
    let v = round1((s as f64).sqrt());
    let expl = L10n::same(format!("{} ≈ {v}", dist_line("AB", a, b)));
    typed(
        Input::Decimal,
        join2(&dist_prompt(), &round_note()),
        expr_of(a, b),
        v,
        Some(expl),
    )
    .with_tolerance("0.05")
    .with_figure(fig)
}

fn midpoint_prompt(of: &str) -> L10n {
    l5(
        format!("M is the midpoint of AB. What are the coordinates of {of}?"),
        format!("M es el punto medio de AB. ¿Cuáles son las coordenadas de {of}?"),
        format!("M AB-ren erdiko puntua da. Zein dira {of} puntuaren koordenatuak?"),
        format!("M és el punt mitjà d’AB. Quines són les coordenades de {of}?"),
        format!("M é o punto medio de AB. Cales son as coordenadas de {of}?"),
    )
}

/// Two points whose midpoint is whole.
fn even_pair<R: Rng + ?Sized>(rng: &mut R, lo: i64) -> (P, P) {
    loop {
        let a = rand_pt(rng, lo, LIM);
        let b = rand_pt(rng, lo, LIM);
        if a != b && (a.0 - b.0) % 2 == 0 && (a.1 - b.1) % 2 == 0 && a.0 != b.0 && a.1 != b.1 {
            return (a, b);
        }
    }
}

fn midpoint_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (a, b) = even_pair(rng, if t == 0 { 0 } else { -LIM });
    let m = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
    let expr = format!("{}, {} → M = ?", named("A", a), named("B", b));
    let expl = L10n::same(format!(
        "M = (({}) ÷ 2, ({}) ÷ 2) = {}",
        plus(a.0, b.0),
        plus(a.1, b.1),
        pt(m)
    ));
    let cands = vec![
        (a.0 + b.0, a.1 + b.1),
        ((b.0 - a.0) / 2, (b.1 - a.1) / 2),
        (m.1, m.0),
    ];
    point_q(rng, choice, midpoint_prompt("M"), expr, m, cands, expl).with_figure(graph(
        &[("A", a), ("B", b)],
        &[],
        &[],
    ))
}

fn endpoint_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b) = even_pair(rng, -LIM);
    let m = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
    let expr = format!("{}, {} → B = ?", named("A", a), named("M", m));
    let expl = L10n::same(format!(
        "B = (2 × {} − {}, 2 × {} − {}) = {}",
        par(m.0),
        par(a.0),
        par(m.1),
        par(a.1),
        pt(b)
    ));
    let mut cands = vec![(m.0 - a.0, m.1 - a.1), (b.1, b.0), (a.0 + m.0, a.1 + m.1)];
    if (a.0 + m.0) % 2 == 0 && (a.1 + m.1) % 2 == 0 {
        cands.insert(0, ((a.0 + m.0) / 2, (a.1 + m.1) / 2));
    }
    point_q(rng, choice, midpoint_prompt("B"), expr, b, cands, expl).with_figure(graph(
        &[("A", a), ("M", m)],
        &[],
        &[],
    ))
}

/// `distance_midpoint`: the length of a segment and its midpoint.
pub(super) fn distance_midpoint<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (2, 2) => endpoint_q(rng, choice),
        (_, 0) | (2, 1) => distance_q(rng, t, choice),
        (_, 1) => midpoint_q(rng, t, choice),
        _ => {
            if rng.gen_bool(0.5) {
                distance_q(rng, t, choice)
            } else {
                midpoint_q(rng, t, choice)
            }
        }
    }
}

// ------------------------------------------------------------------ line_equations

/// `y = 2x + 3`, `y = −x`, `y = 5` (U+2212 minus).
pub(crate) fn line_text(m: i64, b: i64) -> String {
    let lead = match m {
        0 => String::new(),
        1 => "x".to_string(),
        -1 => format!("{MINUS}x"),
        _ => format!("{}x", int(m)),
    };
    let rhs = match (lead.is_empty(), b) {
        (true, _) => int(b),
        (false, 0) => lead,
        (false, b) if b > 0 => format!("{lead} + {b}"),
        (false, b) => format!("{lead} − {}", -b),
    };
    format!("y = {rhs}")
}

/// Two points of the grid on a line through A with slope dy/dx.
fn two_points<R: Rng + ?Sized>(rng: &mut R, t: usize) -> (P, P) {
    loop {
        let a = rand_pt(rng, if t == 0 { 0 } else { -6 }, 6);
        let dx: i64 = rng.gen_range(1..=5);
        let dy = if t == 0 {
            dx * rng.gen_range(1..=3)
        } else {
            *[-7, -6, -5, -4, -3, -2, -1, 1, 2, 3, 4, 5, 6, 7]
                .choose(rng)
                .unwrap()
        };
        let b = (a.0 + dx, a.1 + dy);
        if inside(b) {
            return if rng.gen_bool(0.5) { (a, b) } else { (b, a) };
        }
    }
}

/// Two grid points on y = mx + b with whole m ≠ 0 and b.
fn line_points<R: Rng + ?Sized>(rng: &mut R) -> (i64, i64, P, P) {
    loop {
        let m = *[-3, -2, -1, 1, 2, 3, 4].choose(rng).unwrap();
        let b = rng.gen_range(-6..=6);
        let x1 = rng.gen_range(-4..=4);
        let x2 = rng.gen_range(-4..=4);
        let (p, q) = ((x1, m * x1 + b), (x2, m * x2 + b));
        if x1 != x2 && x1 != 0 && inside(p) && inside(q) {
            return (m, b, p, q);
        }
    }
}

fn slope_line(a: P, b: P) -> String {
    format!(
        "m = ({} − {}) ÷ ({} − {}) = {} ÷ {} = {}",
        int(b.1),
        par(a.1),
        int(b.0),
        par(a.0),
        int(b.1 - a.1),
        par(b.0 - a.0),
        fr(b.1 - a.1, b.0 - a.0)
    )
}

fn b_line(m: i64, p: P) -> String {
    format!(
        "b = {} − {} × {} = {}",
        int(p.1),
        par(m),
        par(p.0),
        int(p.1 - m * p.0)
    )
}

fn line_q<R: Rng + ?Sized>(rng: &mut R, form: usize, choice: bool) -> Question {
    let (m, b, p, q) = line_points(rng);
    let two = form == 0;
    let (expr0, fig, lead) = if two {
        (
            format!("{}, {}", named("A", p), named("B", q)),
            Some(graph(&[("A", p), ("B", q)], &[], &[])),
            format!("{}; ", slope_line(p, q)),
        )
    } else {
        (
            format!("m = {}, {}", int(m), named("A", p)),
            None,
            String::new(),
        )
    };
    let expl = L10n::same(format!("{lead}{}; {}", b_line(m, p), line_text(m, b)));
    let what = if two {
        tr(
            "the line through A and B",
            "la recta que pasa por A y B",
            "A eta B puntuetatik igarotzen den zuzena",
            "la recta que passa per A i B",
            "a recta que pasa por A e B",
        )
    } else {
        let mm = int(m);
        l5(
            format!("the line with slope {mm} through A"),
            format!("la recta de pendiente {mm} que pasa por A"),
            format!("A puntutik igarotzen den {mm} maldako zuzena"),
            format!("la recta de pendent {mm} que passa per A"),
            format!("a recta de pendente {mm} que pasa por A"),
        )
    };
    let q = if choice {
        let prompt = l5(
            format!("Which is the equation of {}?", what.en),
            format!("¿Cuál es la ecuación de {}?", what.es),
            format!(
                "Zein da {} zuzenaren ekuazioa?",
                what.eu.trim_end_matches(" zuzena")
            ),
            format!("Quina és l’equació de {}?", what.ca),
            format!("Cal é a ecuación {}?", gl_de(&what.gl)),
        );
        let ans = line_text(m, b);
        let mut c = vec![
            line_text(m, p.1 + m * p.0),
            line_text(b, m),
            line_text(-m, b),
            line_text(m, -b),
        ];
        c.extend([line_text(m, b + 1), line_text(m + 1, b)]);
        let choices = ranked_choices(rng, &ans, c);
        choice_q(prompt, format!("{expr0} → y = ?"), choices, ans, Some(expl))
    } else {
        let prompt = if two {
            tr(
                "The line through A and B is y = mx + b. Find b.",
                "La recta que pasa por A y B es y = mx + b. Halla b.",
                "A eta B puntuetatik igarotzen den zuzena y = mx + b da. Aurkitu b.",
                "La recta que passa per A i B és y = mx + b. Troba b.",
                "A recta que pasa por A e B é y = mx + b. Acha b.",
            )
        } else {
            let mm = int(m);
            l5(
                format!("A line with slope {mm} passes through A. Its equation is y = mx + b. Find b."),
                format!("Una recta de pendiente {mm} pasa por A. Su ecuación es y = mx + b. Halla b."),
                format!("{mm} maldako zuzen bat A puntutik igarotzen da. Bere ekuazioa y = mx + b da. Aurkitu b."),
                format!("Una recta de pendent {mm} passa per A. La seva equació és y = mx + b. Troba b."),
                format!("Unha recta de pendente {mm} pasa por A. A súa ecuación é y = mx + b. Acha b."),
            )
        };
        typed(
            Input::Integer,
            prompt,
            format!("{expr0} → b = ?"),
            b.to_string(),
            Some(expl),
        )
    };
    match fig {
        Some(f) => q.with_figure(f),
        None => q,
    }
}

fn slope_from_points<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (a, b) = two_points(rng, t);
    let (dy, dx) = (b.1 - a.1, b.0 - a.0);
    let prompt = tr(
        "Find the slope m of the line through A and B.",
        "Halla la pendiente m de la recta que pasa por A y B.",
        "Aurkitu A eta B puntuetatik igarotzen den zuzenaren m malda.",
        "Troba el pendent m de la recta que passa per A i B.",
        "Acha a pendente m da recta que pasa por A e B.",
    );
    let expr = format!("{}, {} → m = ?", named("A", a), named("B", b));
    let expl = L10n::same(slope_line(a, b));
    slope_q(
        rng,
        choice,
        prompt,
        expr,
        (dy, dx),
        vec![(dx, dy), (-dy, dx), (b.1 + a.1, b.0 + a.0)],
        expl,
    )
    .with_figure(graph(&[("A", a), ("B", b)], &[], &[]))
}

fn par_perp_q<R: Rng + ?Sized>(rng: &mut R, perp: bool, choice: bool) -> Question {
    let m = *[-5, -4, -3, -2, -1, 1, 2, 3, 4, 5].choose(rng).unwrap();
    let b = rng.gen_range(-6..=6);
    let line = line_text(m, b);
    let (sym, ans) = if perp {
        ("⊥", (-1, m))
    } else {
        ("∥", (m, 1))
    };
    let prompt = if perp {
        tr(
            "What is the slope of a line perpendicular to this line?",
            "¿Cuál es la pendiente de una recta perpendicular a esta?",
            "Zein da zuzen honekiko perpendikularra den zuzen baten malda?",
            "Quin és el pendent d’una recta perpendicular a aquesta?",
            "Cal é a pendente dunha recta perpendicular a esta?",
        )
    } else {
        tr(
            "What is the slope of a line parallel to this line?",
            "¿Cuál es la pendiente de una recta paralela a esta?",
            "Zein da zuzen honekiko paraleloa den zuzen baten malda?",
            "Quin és el pendent d’una recta paral·lela a aquesta?",
            "Cal é a pendente dunha recta paralela a esta?",
        )
    };
    let mm = int(m);
    let expl = if perp {
        let a = fr(-1, m);
        l5(
            format!(
                "Perpendicular slopes multiply to −1: m⊥ = −1 ÷ {} = {a}.",
                par(m)
            ),
            format!(
                "Las pendientes perpendiculares multiplicadas dan −1: m⊥ = −1 ÷ {} = {a}.",
                par(m)
            ),
            format!(
                "Malda perpendikularren biderkadura −1 da: m⊥ = −1 ÷ {} = {a}.",
                par(m)
            ),
            format!(
                "Els pendents perpendiculars multiplicats donen −1: m⊥ = −1 ÷ {} = {a}.",
                par(m)
            ),
            format!(
                "As pendentes perpendiculares multiplicadas dan −1: m⊥ = −1 ÷ {} = {a}.",
                par(m)
            ),
        )
    } else {
        l5(
            format!("Parallel lines have the same slope: m∥ = {mm}."),
            format!("Las rectas paralelas tienen la misma pendiente: m∥ = {mm}."),
            format!("Zuzen paraleloek malda bera dute: m∥ = {mm}."),
            format!("Les rectes paral·leles tenen el mateix pendent: m∥ = {mm}."),
            format!("As rectas paralelas teñen a mesma pendente: m∥ = {mm}."),
        )
    };
    let cands = vec![(-m, 1), (1, m), (-1, m), (m, 1), (b, 1)];
    slope_q(
        rng,
        choice,
        prompt,
        format!("{line} → m{sym} = ?"),
        ans,
        cands,
        expl,
    )
}

/// `line_equations`: slopes, `y = mx + b`, parallel and perpendicular slopes.
pub(super) fn line_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..4)) {
        (0, 0 | 1) => slope_from_points(rng, 0, choice),
        (0, 2) => line_q(rng, 1, choice),
        (0, _) => par_perp_q(rng, false, choice),
        (1, 0) => slope_from_points(rng, 1, choice),
        (1, 1) => line_q(rng, 0, choice),
        (1, 2) => line_q(rng, 1, choice),
        (1, _) => {
            let perp = rng.gen_bool(0.5);
            par_perp_q(rng, perp, choice)
        }
        (_, 0) => slope_from_points(rng, 2, choice),
        (_, 1) => line_q(rng, 0, choice),
        _ => par_perp_q(rng, true, choice),
    }
}

// ------------------------------------------------------------------ circles_plane

fn sq_part(v: char, a: i64) -> String {
    match a {
        0 => format!("{v}^2"),
        a if a > 0 => format!("({v} − {a})^2"),
        a => format!("({v} + {})^2", -a),
    }
}

/// `(x − 2)^2 + (y + 3)^2 = 25`.
pub(crate) fn circle_text(a: i64, b: i64, k: i64) -> String {
    format!("{} + {} = {k}", sq_part('x', a), sq_part('y', b))
}

/// Circle position keys (choices of "inside, on or outside?").
pub const POSITIONS: [&str; 3] = ["inside", "on", "outside"];

/// Localized label of a position key (`None` for other strings).
pub fn position_label(key: &str) -> Option<L10n> {
    Some(match key {
        "inside" => tr(
            "Inside the circle",
            "Dentro de la circunferencia",
            "Zirkunferentziaren barruan",
            "Dins de la circumferència",
            "Dentro da circunferencia",
        ),
        "on" => tr(
            "On the circle",
            "Sobre la circunferencia",
            "Zirkunferentzian bertan",
            "Sobre la circumferència",
            "Sobre a circunferencia",
        ),
        "outside" => tr(
            "Outside the circle",
            "Fuera de la circunferencia",
            "Zirkunferentziatik kanpo",
            "Fora de la circumferència",
            "Fóra da circunferencia",
        ),
        _ => return None,
    })
}

/// A centre and radius whose circle fits the grid.
fn circle<R: Rng + ?Sized>(rng: &mut R, rmin: i64, rmax: i64) -> (P, i64) {
    loop {
        let r = rng.gen_range(rmin..=rmax);
        let c = rand_pt(rng, -5, 5);
        if c.0.abs() + r <= LIM + 1 && c.1.abs() + r <= LIM + 1 {
            return (c, r);
        }
    }
}

fn centre_radius_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let ((a, b), r) = loop {
        let c = circle(rng, 1, 7);
        if c.0 != (0, 0) {
            break c;
        }
    };
    let eq = circle_text(a, b, r * r);
    if rng.gen_bool(0.5) {
        let prompt = tr(
            "What are the coordinates of the centre C of this circle?",
            "¿Cuáles son las coordenadas del centro C de esta circunferencia?",
            "Zein dira zirkunferentzia honen C zentroaren koordenatuak?",
            "Quines són les coordenades del centre C d’aquesta circumferència?",
            "Cales son as coordenadas do centro C desta circunferencia?",
        );
        let expl = l5(
            format!(
                "(x − a)^2 + (y − b)^2 = r^2 has its centre at (a, b): C = {}.",
                pt((a, b))
            ),
            format!(
                "(x − a)^2 + (y − b)^2 = r^2 tiene el centro en (a, b): C = {}.",
                pt((a, b))
            ),
            format!(
                "(x − a)^2 + (y − b)^2 = r^2 zirkunferentziaren zentroa (a, b) da: C = {}.",
                pt((a, b))
            ),
            format!(
                "(x − a)^2 + (y − b)^2 = r^2 té el centre a (a, b): C = {}.",
                pt((a, b))
            ),
            format!(
                "(x − a)^2 + (y − b)^2 = r^2 ten o centro en (a, b): C = {}.",
                pt((a, b))
            ),
        );
        point_q(
            rng,
            choice,
            prompt,
            format!("{eq} → C = ?"),
            (a, b),
            vec![(-a, -b), (b, a), (a, -b), (-a, b)],
            expl,
        )
    } else {
        let prompt = tr(
            "What is the radius r of this circle?",
            "¿Cuál es el radio r de esta circunferencia?",
            "Zein da zirkunferentzia honen r erradioa?",
            "Quin és el radi r d’aquesta circumferència?",
            "Cal é o raio r desta circunferencia?",
        );
        let k = r * r;
        let expl = L10n::same(format!("r^2 = {k} → r = √{k} = {r}"));
        int_q(
            rng,
            choice,
            prompt,
            format!("{eq} → r = ?"),
            r,
            vec![k, 2 * r, k / 2],
            expl,
        )
    }
}

fn position_q<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let ((a, b), r) = circle(rng, 2, 6);
    let want = rng.gen_range(0..3);
    let p = loop {
        let p = (
            a + rng.gen_range(-r - 2..=r + 2),
            b + rng.gen_range(-r - 2..=r + 2),
        );
        let d2 = (p.0 - a).pow(2) + (p.1 - b).pow(2);
        let k = r * r;
        let near = t == 0 || (d2 - k).abs() <= 2 * r + 1;
        let got = (d2 > k) as usize + (d2 >= k) as usize;
        if got == want && near && inside(p) && p != (a, b) {
            break p;
        }
        if want == 1 {
            // Points exactly on the circle: along an axis or a 3-4-5 step when r = 5.
            let (dx, dy) = if r == 5 && rng.gen_bool(0.6) {
                {
                    let tr3 = *TRIPLES_EASY.choose(rng).unwrap();
                    signed(rng, tr3)
                }
            } else if rng.gen_bool(0.5) {
                (if rng.gen_bool(0.5) { r } else { -r }, 0)
            } else {
                (0, if rng.gen_bool(0.5) { r } else { -r })
            };
            let p = (a + dx, b + dy);
            if inside(p) {
                break p;
            }
        }
    };
    let d2 = (p.0 - a).pow(2) + (p.1 - b).pow(2);
    let k = r * r;
    let ans = POSITIONS[(d2 > k) as usize + (d2 >= k) as usize];
    let sign = match ans {
        "inside" => "<",
        "on" => "=",
        _ => ">",
    };
    let prompt = tr(
        "Is the point P inside, on or outside the circle?",
        "¿El punto P está dentro, sobre o fuera de la circunferencia?",
        "P puntua zirkunferentziaren barruan, gainean ala kanpoan dago?",
        "El punt P és dins, sobre o fora de la circumferència?",
        "O punto P está dentro, sobre ou fóra da circunferencia?",
    );
    let (sx, sy) = ((p.0 - a).pow(2), (p.1 - b).pow(2));
    let sum = if sx == 0 || sy == 0 {
        String::new()
    } else {
        format!(" = {sx} + {sy}")
    };
    let expl = L10n::same(format!(
        "({} − {})^2 + ({} − {})^2{sum} = {d2} {sign} {k}",
        int(p.0),
        par(a),
        int(p.1),
        par(b),
    ));
    choice_q(
        prompt,
        format!("{}, {} → ?", circle_text(a, b, k), named("P", p)),
        POSITIONS.iter().map(|s| s.to_string()).collect(),
        ans.to_string(),
        Some(expl),
    )
}

fn radius_point_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (c, p, r) = loop {
        let d = whole_step(rng, 1);
        let r = (((d.0 * d.0 + d.1 * d.1) as f64).sqrt()).round() as i64;
        if r > 10 {
            continue;
        }
        let c = rand_pt(rng, -5, 5);
        let p = (c.0 + d.0, c.1 + d.1);
        if inside(p) {
            break (c, p, r);
        }
    };
    let prompt = tr(
        "A circle has centre C and passes through P. Find its radius.",
        "Una circunferencia tiene centro C y pasa por P. Halla su radio.",
        "Zirkunferentzia baten zentroa C da eta P puntutik igarotzen da. Aurkitu bere erradioa.",
        "Una circumferència té centre C i passa per P. Troba’n el radi.",
        "Unha circunferencia ten centro C e pasa por P. Acha o seu raio.",
    );
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    let s = dx * dx + dy * dy;
    let expl = L10n::same(format!("{} = {r}", dist_line("r", c, p)));
    int_q(
        rng,
        choice,
        prompt,
        format!("{}, {} → r = ?", named("C", c), named("P", p)),
        r,
        vec![dx.abs() + dy.abs(), s, r + 1],
        expl,
    )
    .with_figure(graph(&[("C", c), ("P", p)], &[], &[]))
}

fn circle_equation_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let ((a, b), r) = loop {
        let c = circle(rng, 2, 6);
        if c.0 .0 != 0 && c.0 .1 != 0 && c.0 .0 != c.0 .1 {
            break c;
        }
    };
    let k = r * r;
    let ans = circle_text(a, b, k);
    let c = vec![
        circle_text(-a, -b, k),
        circle_text(a, b, r),
        circle_text(b, a, k),
        circle_text(a, -b, k),
        circle_text(-a, b, k),
    ];
    let choices = ranked_choices(rng, &ans, c);
    let prompt = tr(
        "Which is the equation of the circle with centre C and radius r?",
        "¿Cuál es la ecuación de la circunferencia de centro C y radio r?",
        "Zein da C zentroa eta r erradioa dituen zirkunferentziaren ekuazioa?",
        "Quina és l’equació de la circumferència de centre C i radi r?",
        "Cal é a ecuación da circunferencia de centro C e raio r?",
    );
    let expl = L10n::same(format!(
        "(x − {})^2 + (y − {})^2 = {r}^2 → {ans}",
        par(a),
        par(b)
    ));
    choice_q(
        prompt,
        format!("{}, r = {r} → ?", named("C", (a, b))),
        choices,
        ans,
        Some(expl),
    )
    .with_figure(graph(&[("C", (a, b))], &[((a, b), r)], &[]))
}

/// `circles_plane`: centre and radius, inside/on/outside, the equation from centre and radius.
pub(super) fn circles_plane<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, 2) => position_q(rng, 0),
        (0, _) => centre_radius_q(rng, choice),
        (1, 0) => centre_radius_q(rng, choice),
        (1, 1) => radius_point_q(rng, choice),
        (1, _) => position_q(rng, 1),
        (_, 0) => {
            if choice {
                circle_equation_q(rng)
            } else {
                radius_point_q(rng, false)
            }
        }
        (_, 1) => position_q(rng, 2),
        _ => circle_equation_q(rng),
    }
}

// ------------------------------------------------------------------ vectors_basic

/// A non-zero vector with components in −`k`..`k`, both non-zero.
fn vec_of<R: Rng + ?Sized>(rng: &mut R, k: i64) -> P {
    loop {
        let v = rand_pt(rng, -k, k);
        if v.0 != 0 && v.1 != 0 {
            return v;
        }
    }
}

/// `2u − 3v` written with its numbers (`a` times u plus `b` times v).
pub(crate) fn combo_text(a: i64, b: i64) -> String {
    let term = |k: i64, v: &str| match k {
        1 => v.to_string(),
        -1 => format!("{MINUS}{v}"),
        k => format!("{}{v}", int(k)),
    };
    match (a, b) {
        (-1, 1) => format!("v {MINUS} u"),
        (a, 0) => term(a, "u"),
        (0, b) => term(b, "v"),
        (a, b) if b > 0 => format!("{} + {}", term(a, "u"), term(b, "v")),
        (a, b) => format!("{} − {}", term(a, "u"), term(-b, "v")),
    }
}

fn combo_line(a: i64, b: i64, u: P, v: P) -> String {
    if (a, b) == (-1, 1) {
        return format!(
            "v − u = ({} − {}, {} − {}) = {}",
            int(v.0),
            par(u.0),
            int(v.1),
            par(u.1),
            pt((v.0 - u.0, v.1 - u.1))
        );
    }
    let comp = |x: i64, y: i64| {
        let part = |k: i64, c: i64, second: bool| {
            if k == 1 {
                if second {
                    par(c)
                } else {
                    int(c)
                }
            } else {
                format!("{} × {}", int(k), par(c))
            }
        };
        match (a, b) {
            (_, 0) => part(a, x, false),
            (0, _) => part(b, y, false),
            _ => format!(
                "{} {} {}",
                part(a, x, false),
                if b > 0 { "+" } else { "−" },
                part(b.abs(), y, true)
            ),
        }
    };
    format!(
        "{} = ({}, {}) = {}",
        combo_text(a, b),
        comp(u.0, v.0),
        comp(u.1, v.1),
        pt((a * u.0 + b * v.0, a * u.1 + b * v.1))
    )
}

fn vector_prompt(what: &str) -> L10n {
    l5(
        format!("Work out the vector {what}."),
        format!("Calcula el vector {what}."),
        format!("Kalkulatu {what} bektorea."),
        format!("Troba el vector {what}."),
        format!("Calcula o vector {what}."),
    )
}

fn combo_q<R: Rng + ?Sized>(rng: &mut R, a: i64, b: i64, choice: bool) -> Question {
    let u = vec_of(rng, 5);
    let v = vec_of(rng, 5);
    let r = (a * u.0 + b * v.0, a * u.1 + b * v.1);
    let what = combo_text(a, b);
    let (expr, vecs) = if b == 0 {
        (
            format!("u = {} → {what} = ?", pt(u)),
            vec![((0, 0), u, Some("u"))],
        )
    } else {
        (
            format!("u = {}, v = {} → {what} = ?", pt(u), pt(v)),
            vec![((0, 0), u, Some("u")), ((0, 0), v, Some("v"))],
        )
    };
    let cands = vec![
        (-r.0, -r.1),
        (a * u.0 - b * v.0, a * u.1 - b * v.1),
        (a * u.0, u.1),
        (r.1, r.0),
        (u.0 + v.0, u.1 + v.1),
    ];
    let expl = L10n::same(combo_line(a, b, u, v));
    point_q(rng, choice, vector_prompt(&what), expr, r, cands, expl).with_figure(graph(
        &[],
        &[],
        &vecs,
    ))
}

fn ab_vector_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b) = loop {
        let a = rand_pt(rng, -6, 6);
        let b = rand_pt(rng, -6, 6);
        if a.0 != b.0 && a.1 != b.1 {
            break (a, b);
        }
    };
    let r = (b.0 - a.0, b.1 - a.1);
    let prompt = tr(
        "Find the vector AB (from A to B).",
        "Halla el vector AB (de A a B).",
        "Aurkitu AB bektorea (A-tik B-ra).",
        "Troba el vector AB (d’A a B).",
        "Acha o vector AB (de A a B).",
    );
    let expl = L10n::same(format!(
        "AB = B − A = ({} − {}, {} − {}) = {}",
        int(b.0),
        par(a.0),
        int(b.1),
        par(a.1),
        pt(r)
    ));
    point_q(
        rng,
        choice,
        prompt,
        format!("{}, {} → AB = ?", named("A", a), named("B", b)),
        r,
        vec![(-r.0, -r.1), (a.0 + b.0, a.1 + b.1), (r.1, r.0)],
        expl,
    )
    .with_figure(graph(&[("A", a), ("B", b)], &[], &[(a, b, None)]))
}

fn find_v_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let u = vec_of(rng, 5);
    let v = vec_of(rng, 5);
    let w = (u.0 + v.0, u.1 + v.1);
    let prompt = vector_prompt("v");
    let expl = L10n::same(format!(
        "v = (u + v) − u = ({} − {}, {} − {}) = {}",
        int(w.0),
        par(u.0),
        int(w.1),
        par(u.1),
        pt(v)
    ));
    point_q(
        rng,
        choice,
        prompt,
        format!("u = {}, u + v = {} → v = ?", pt(u), pt(w)),
        v,
        vec![(u.0 - w.0, u.1 - w.1), (u.0 + w.0, u.1 + w.1), (v.1, v.0)],
        expl,
    )
    .with_figure(graph(
        &[],
        &[],
        &[((0, 0), u, Some("u")), ((0, 0), w, Some("u + v"))],
    ))
}

/// `vectors_basic`: add, subtract and scale vectors; the vector from A to B.
pub(super) fn vectors_basic<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..4)) {
        (0, 0 | 1) => combo_q(rng, 1, 1, choice),
        (0, _) => combo_q(rng, 1, -1, choice),
        (1, 0) => {
            let k = *[2, 3, -2].choose(rng).unwrap();
            combo_q(rng, k, 0, choice)
        }
        (1, 1) => ab_vector_q(rng, choice),
        (1, 2) => combo_q(rng, -1, 1, choice),
        (1, _) => combo_q(rng, 2, 1, choice),
        (_, 0) => combo_q(rng, 2, -3, choice),
        (_, 1) => find_v_q(rng, choice),
        (_, 2) => ab_vector_q(rng, choice),
        _ => combo_q(rng, 3, -2, choice),
    }
}

// ------------------------------------------------------------------ vector_length_dot

fn length_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let from_points = t >= 1 && rng.gen_bool(0.5);
    let exact = t < 2 || choice;
    let d = if exact {
        whole_step(rng, t.min(1))
    } else {
        loop {
            let raw = (rng.gen_range(1..=7), rng.gen_range(1..=7));
            let d = signed(rng, raw);
            if !is_square(d.0 * d.0 + d.1 * d.1) {
                break d;
            }
        }
    };
    let s = d.0 * d.0 + d.1 * d.1;
    let (expr, fig, line) = if from_points {
        let (a, b) = pair_with(rng, d, -LIM);
        (
            format!("{}, {} → |AB| = ?", named("A", a), named("B", b)),
            graph(&[("A", a), ("B", b)], &[], &[]),
            dist_line("|AB|", a, b),
        )
    } else {
        (
            format!("u = {} → |u| = ?", pt(d)),
            graph(&[], &[], &[((0, 0), d, Some("u"))]),
            if d.0 == 0 || d.1 == 0 {
                format!("|u| = |{}|", int(d.0 + d.1))
            } else {
                format!(
                    "|u| = √({}^2 + {}^2) = √({} + {}) = √{s}",
                    par(d.0),
                    par(d.1),
                    d.0 * d.0,
                    d.1 * d.1
                )
            },
        )
    };
    let base = if from_points {
        tr(
            "Find the length of the vector AB.",
            "Halla el módulo del vector AB.",
            "Aurkitu AB bektorearen modulua.",
            "Troba el mòdul del vector AB.",
            "Acha o módulo do vector AB.",
        )
    } else {
        tr(
            "Find the length (magnitude) of the vector u.",
            "Halla el módulo (la longitud) del vector u.",
            "Aurkitu u bektorearen modulua (luzera).",
            "Troba el mòdul (la longitud) del vector u.",
            "Acha o módulo (a lonxitude) do vector u.",
        )
    };
    if exact {
        let r = (s as f64).sqrt().round() as i64;
        let expl = L10n::same(format!("{line} = {r}"));
        let cands = vec![d.0.abs() + d.1.abs(), s, r + 1];
        int_q(rng, choice, base, expr, r, cands, expl).with_figure(fig)
    } else {
        let v = round1((s as f64).sqrt());
        let expl = L10n::same(format!("{line} ≈ {v}"));
        typed(
            Input::Decimal,
            join2(&base, &round_note()),
            expr,
            v,
            Some(expl),
        )
        .with_tolerance("0.05")
        .with_figure(fig)
    }
}

fn dot_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let k = if t == 0 { 4 } else { 6 };
    let (u, v) = loop {
        let (u, v) = if t == 0 {
            (rand_pt(rng, 1, k), rand_pt(rng, 1, k))
        } else {
            (vec_of(rng, k), vec_of(rng, k))
        };
        if u != v {
            break (u, v);
        }
    };
    let d = u.0 * v.0 + u.1 * v.1;
    let prompt = tr(
        "Work out the dot product u · v.",
        "Calcula el producto escalar u · v.",
        "Kalkulatu u · v biderkadura eskalarra.",
        "Calcula el producte escalar u · v.",
        "Calcula o produto escalar u · v.",
    );
    let expl = L10n::same(format!(
        "u · v = {} × {} + {} × {} = {} + {} = {}",
        int(u.0),
        par(v.0),
        par(u.1),
        par(v.1),
        int(u.0 * v.0),
        par(u.1 * v.1),
        int(d)
    ));
    let cands = vec![
        u.0 * v.1 + u.1 * v.0,
        u.0 * v.0 - u.1 * v.1,
        u.0 + v.0 + u.1 + v.1,
        -d,
    ];
    int_q(
        rng,
        choice,
        prompt,
        format!("u = {}, v = {} → u · v = ?", pt(u), pt(v)),
        d,
        cands,
        expl,
    )
    .with_figure(graph(
        &[],
        &[],
        &[((0, 0), u, Some("u")), ((0, 0), v, Some("v"))],
    ))
}

fn perp_k_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (u, k, c) = loop {
        let k: i64 = *[-6, -5, -4, -3, -2, -1, 1, 2, 3, 4, 5, 6]
            .choose(rng)
            .unwrap();
        let c: i64 = *[-6, -5, -4, -3, -2, -1, 1, 2, 3, 4, 5, 6]
            .choose(rng)
            .unwrap();
        let g = super::gcd(k, c);
        let s = *[1, 2, -1, -2].choose(rng).unwrap();
        let u = (s * c / g, -s * k / g);
        if u.0.abs() <= 7 && u.1.abs() <= 7 && u.1 != 0 {
            break (u, k, c);
        }
    };
    let prompt = tr(
        "The vectors u and v are perpendicular. Find k.",
        "Los vectores u y v son perpendiculares. Halla k.",
        "u eta v bektoreak perpendikularrak dira. Aurkitu k.",
        "Els vectors u i v són perpendiculars. Troba k.",
        "Os vectores u e v son perpendiculares. Acha k.",
    );
    let expl = L10n::same(format!(
        "u · v = {} × k + {} × {} = 0 → {}k = {} → k = {}",
        int(u.0),
        par(u.1),
        par(c),
        int(u.0),
        int(-u.1 * c),
        int(k)
    ));
    let mut cands = vec![-k];
    if (u.1 * c) % u.0 == 0 {
        cands.push(u.1 * c / u.0);
    }
    cands.push(u.0 * c);
    int_q(
        rng,
        choice,
        prompt,
        format!("u = {}, v = (k, {}), u ⊥ v → k = ?", pt(u), int(c)),
        k,
        cands,
        expl,
    )
    .with_figure(graph(&[], &[], &[((0, 0), u, Some("u"))]))
}

fn perp_choice_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let u = loop {
        let u = vec_of(rng, 5);
        if u.0.abs() != u.1.abs() {
            break u;
        }
    };
    // Always the quarter turn anticlockwise (the diagnosis reads it back from u alone).
    let ans = (-u.1, u.0);
    let c: Vec<String> = [(u.0, -u.1), (u.1, u.0), (-u.0, -u.1), (-u.1, -u.0)]
        .into_iter()
        .map(pt)
        .collect();
    let choices = ranked_choices(rng, &pt(ans), c);
    let prompt = tr(
        "Which vector is perpendicular to u?",
        "¿Qué vector es perpendicular a u?",
        "Zein bektore da u-rekiko perpendikularra?",
        "Quin vector és perpendicular a u?",
        "Que vector é perpendicular a u?",
    );
    let expl = L10n::same(format!(
        "{} · {} = {} × {} + {} × {} = 0",
        pt(u),
        pt(ans),
        int(u.0),
        par(ans.0),
        par(u.1),
        par(ans.1)
    ));
    choice_q(
        prompt,
        format!("u = {}, v ⊥ u → v = ?", pt(u)),
        choices,
        pt(ans),
        Some(expl),
    )
    .with_figure(graph(&[], &[], &[((0, 0), u, Some("u"))]))
}

/// `vector_length_dot`: lengths, dot products, perpendicular vectors.
pub(super) fn vector_length_dot<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0 | 1, 0 | 1) => length_q(rng, t, choice),
        (0 | 1, _) => dot_q(rng, t, choice),
        (_, 0) => length_q(rng, 2, choice),
        (_, 1) => {
            if choice {
                perp_choice_q(rng)
            } else {
                perp_k_q(rng, false)
            }
        }
        _ => {
            if rng.gen_bool(0.5) {
                perp_k_q(rng, choice)
            } else {
                dot_q(rng, 2, choice)
            }
        }
    }
}

/// Test helper: the named point of a World 13 expression (`M(3, −2)`).
#[cfg(test)]
pub(crate) fn point_in(expr: &str, name: &str) -> P {
    let i = expr.find(&format!("{name}(")).unwrap() + name.len();
    let j = i + expr[i..].find(')').unwrap();
    let (x, y) = expr[i + 1..j].split_once(", ").unwrap();
    let n = |s: &str| s.replace(MINUS, "-").parse().unwrap();
    (n(x), n(y))
}
