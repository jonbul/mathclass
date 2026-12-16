//! World 13 (cycle 27): every generated answer re-solved independently of the generators and of
//! `diagnosis::coords`, from what the client receives (expression, English prompt, choices,
//! figure), plus the figure invariants (docs/API.md "World 13 notation", "Figures").

use super::{generate, Question};
use crate::answer::parse_point;
use crate::figure::Figure;
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};

const KEYS: [&str; 5] = [
    "distance_midpoint",
    "line_equations",
    "circles_plane",
    "vectors_basic",
    "vector_length_dot",
];

#[derive(Debug)]
enum Want {
    Num(f64),
    /// A length rounded to 1 decimal place (tolerance 0.05).
    Approx(f64),
    Point(i64, i64),
    Text(String),
    /// A line y = mx + b.
    Line(f64, f64),
    /// A circle (x − a)^2 + (y − b)^2 = k.
    Circle(i64, i64, i64),
    /// Any non-zero vector perpendicular to this one.
    Perp(i64, i64),
}

fn int(s: &str) -> i64 {
    s.trim()
        .replace('−', "-")
        .parse()
        .unwrap_or_else(|_| panic!("not a whole number: {s:?}"))
}

/// `(3, −2)` → (3, −2).
fn pair(s: &str) -> (i64, i64) {
    let s = s.trim();
    let inner = s
        .strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .unwrap();
    let (a, b) = inner.split_once(", ").unwrap();
    (int(a), int(b))
}

/// Every `X(a, b)` / `x = (a, b)` of a text: name → coordinates.
fn named(e: &str) -> Vec<(String, (i64, i64))> {
    let mut out = Vec::new();
    let mut rest = e;
    while let Some(open) = rest.find('(') {
        let close = open + rest[open..].find(')').unwrap();
        let head = rest[..open].trim_end();
        let name = head
            .trim_end_matches(" =")
            .rsplit([' ', ','])
            .next()
            .unwrap()
            .to_string();
        let inner = &rest[open..=close];
        if inner.contains(", ")
            && !inner.contains('x')
            && !inner.contains('y')
            && !inner.contains('k')
        {
            out.push((name, pair(inner)));
        }
        rest = &rest[close + 1..];
    }
    out
}

fn get(e: &str, name: &str) -> (i64, i64) {
    named(e)
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no {name} in {e:?}"))
        .1
}

/// A number written as in choices: whole, fraction, decimal or `√n`.
fn value(s: &str) -> Option<f64> {
    let s = s.trim().replace('−', "-");
    if let Some(r) = s.strip_prefix('√') {
        return r.parse::<f64>().ok().map(f64::sqrt);
    }
    if let Some((a, b)) = s.split_once('/') {
        return Some(a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?);
    }
    s.replace(',', ".").parse().ok()
}

/// `y = 2x + 3` → (m, b), evaluated at x = 0 and x = 1.
fn line(s: &str) -> (f64, f64) {
    let rhs = s.trim().strip_prefix("y = ").unwrap();
    let f = |x: f64| fval(rhs, Some(x)).unwrap_or_else(|| panic!("line {s:?}"));
    (f(1.0) - f(0.0), f(0.0))
}

/// `(x − 2)^2 + (y + 3)^2 = 25` → (2, −3, 25).
fn circle(s: &str) -> (i64, i64, i64) {
    let (lhs, k) = s.split_once(" = ").unwrap();
    let (px, py) = lhs.split_once("^2 + ").unwrap();
    let px = &format!("{px}^2");
    let centre = |p: &str, v: char| -> i64 {
        if p == format!("{v}^2") {
            return 0;
        }
        let inner = p
            .strip_prefix('(')
            .and_then(|r| r.strip_suffix(")^2"))
            .unwrap_or_else(|| panic!("{s:?}"));
        let rest = inner.strip_prefix(v).unwrap();
        if let Some(n) = rest.strip_prefix(" − ") {
            int(n)
        } else {
            -int(rest.strip_prefix(" + ").unwrap())
        }
    };
    (centre(px, 'x'), centre(py, 'y'), int(k))
}

/// The value of `2u − 3v`, `v − u`, `3u`, `u + v` for the given u, v.
fn combo(t: &str, u: (i64, i64), v: (i64, i64)) -> (i64, i64) {
    let t = t.replace(" − ", " + −");
    let mut r = (0, 0);
    for term in t.split(" + ") {
        let (coef, var) = term.split_at(term.len() - 1);
        let k = match coef {
            "" => 1,
            "−" => -1,
            c => int(c),
        };
        let w = match var {
            "u" => u,
            "v" => v,
            _ => panic!("term {term:?}"),
        };
        r = (r.0 + k * w.0, r.1 + k * w.1);
    }
    r
}

fn dist(a: (i64, i64), b: (i64, i64)) -> f64 {
    (((b.0 - a.0).pow(2) + (b.1 - a.1).pow(2)) as f64).sqrt()
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.as_str();
    let en = q.prompt.en.as_str();
    let (given, asked) = e.rsplit_once(" → ").unwrap();
    let rounded = |d: f64| {
        if en.contains("Round to 1 decimal place") {
            Want::Approx(d)
        } else {
            Want::Num(d)
        }
    };
    match (key, asked) {
        ("distance_midpoint", "AB = ?") => rounded(dist(get(e, "A"), get(e, "B"))),
        ("distance_midpoint", "M = ?") => {
            let (a, b) = (get(e, "A"), get(e, "B"));
            assert!((a.0 + b.0) % 2 == 0 && (a.1 + b.1) % 2 == 0, "{e}");
            Want::Point((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
        ("distance_midpoint", "B = ?") => {
            let (a, m) = (get(e, "A"), get(e, "M"));
            Want::Point(2 * m.0 - a.0, 2 * m.1 - a.1)
        }
        ("line_equations", "m = ?") => {
            let (a, b) = (get(e, "A"), get(e, "B"));
            Want::Num((b.1 - a.1) as f64 / (b.0 - a.0) as f64)
        }
        ("line_equations", "b = ?" | "y = ?") => {
            let (m, p) = if let Some(rest) = given.strip_prefix("m = ") {
                let m = int(rest.split(',').next().unwrap());
                (m as f64, get(e, "A"))
            } else {
                let (a, b) = (get(e, "A"), get(e, "B"));
                ((b.1 - a.1) as f64 / (b.0 - a.0) as f64, a)
            };
            let b = p.1 as f64 - m * p.0 as f64;
            if asked == "b = ?" {
                Want::Num(b)
            } else {
                Want::Line(m, b)
            }
        }
        ("line_equations", "m∥ = ?") => Want::Num(line(given).0),
        ("line_equations", "m⊥ = ?") => Want::Num(-1.0 / line(given).0),
        ("circles_plane", "C = ?") => {
            let (a, b, _) = circle(given);
            Want::Point(a, b)
        }
        ("circles_plane", "r = ?") => {
            if given.starts_with("C(") {
                Want::Num(dist(get(e, "C"), get(e, "P")))
            } else {
                Want::Num((circle(given).2 as f64).sqrt())
            }
        }
        ("circles_plane", "?") => {
            if given.starts_with("C(") {
                let c = get(e, "C");
                let r = int(given.rsplit_once("r = ").unwrap().1);
                Want::Circle(c.0, c.1, r * r)
            } else {
                let (eq, p) = given.rsplit_once(", P").unwrap();
                let (a, b, k) = circle(eq);
                let p = pair(p);
                let d2 = (p.0 - a).pow(2) + (p.1 - b).pow(2);
                Want::Text(
                    match d2.cmp(&k) {
                        std::cmp::Ordering::Less => "inside",
                        std::cmp::Ordering::Equal => "on",
                        std::cmp::Ordering::Greater => "outside",
                    }
                    .into(),
                )
            }
        }
        ("vectors_basic", "AB = ?") => {
            let (a, b) = (get(e, "A"), get(e, "B"));
            Want::Point(b.0 - a.0, b.1 - a.1)
        }
        ("vectors_basic", "v = ?") => {
            let u = get(e, "u");
            let w = pair(given.split("u + v = ").nth(1).unwrap());
            Want::Point(w.0 - u.0, w.1 - u.1)
        }
        ("vectors_basic", a) => {
            let t = a.strip_suffix(" = ?").unwrap();
            let u = get(e, "u");
            let v = named(e)
                .into_iter()
                .find(|(n, _)| n == "v")
                .map(|x| x.1)
                .unwrap_or((0, 0));
            let r = combo(t, u, v);
            Want::Point(r.0, r.1)
        }
        ("vector_length_dot", "|u| = ?") => rounded(dist((0, 0), get(e, "u"))),
        ("vector_length_dot", "|AB| = ?") => rounded(dist(get(e, "A"), get(e, "B"))),
        ("vector_length_dot", "u · v = ?") => {
            let (u, v) = (get(e, "u"), get(e, "v"));
            Want::Num((u.0 * v.0 + u.1 * v.1) as f64)
        }
        ("vector_length_dot", "k = ?") => {
            // u = (a, b), v = (k, c): a·k + b·c = 0.
            let u = get(e, "u");
            let c = int(given
                .split("(k, ")
                .nth(1)
                .unwrap()
                .split(')')
                .next()
                .unwrap());
            Want::Num(-(u.1 * c) as f64 / u.0 as f64)
        }
        ("vector_length_dot", "v = ?") => {
            let u = get(e, "u");
            Want::Perp(u.0, u.1)
        }
        _ => panic!("{key}: unknown shape {e:?}"),
    }
}

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(x) => value(s).is_some_and(|v| close(v, *x, 1e-9)),
        Want::Approx(x) => value(s).is_some_and(|v| (v - x).abs() <= 0.05 + 1e-9),
        Want::Point(x, y) => parse_point(s) == Some((*x, *y)),
        Want::Text(t) => s == t,
        Want::Line(m, b) => {
            s.starts_with("y = ") && {
                let (m2, b2) = line(s);
                close(m2, *m, 1e-9) && close(b2, *b, 1e-9)
            }
        }
        Want::Circle(a, b, k) => s.contains("^2") && circle(s) == (*a, *b, *k),
        Want::Perp(a, b) => {
            parse_point(s).is_some_and(|(x, y)| (x, y) != (0, 0) && a * x + b * y == 0)
        }
    }
}

/// The drawing shows only what is given, on a square grid that contains it.
fn check_figure(key: &str, q: &Question) {
    let e = &q.expression;
    let ctx = format!("{key}: {e} / {}", q.prompt.en);
    let has_ab = e.contains("A(") && e.contains("B(");
    let expected = match key {
        "distance_midpoint" | "vectors_basic" | "vector_length_dot" => true,
        "line_equations" => has_ab,
        _ => e.starts_with("C("),
    };
    assert_eq!(q.figure.is_some(), expected, "{ctx}");
    let Some(f) = &q.figure else { return };
    let Figure::Graph {
        x_range,
        y_range,
        x_step,
        y_step,
        poly,
        points,
        tangent_at,
        lines,
        polygons,
        circles,
        vectors,
        ..
    } = f
    else {
        panic!("not a graph {ctx}")
    };
    assert_eq!((*x_step, *y_step), (1, 1), "{ctx}");
    assert!(poly.is_none() && tangent_at.is_none() && lines.is_empty() && polygons.is_empty());
    assert!(
        x_range[0] < 0 && x_range[1] > 0 && y_range[0] < 0 && y_range[1] > 0,
        "{ctx}"
    );
    assert!(
        x_range[1] - x_range[0] <= 21 && y_range[1] - y_range[0] <= 21,
        "{ctx}"
    );
    let within = |x: f64, y: f64| {
        x >= x_range[0] as f64
            && x <= x_range[1] as f64
            && y >= y_range[0] as f64
            && y <= y_range[1] as f64
    };
    let given: Vec<(String, (i64, i64))> = named(e.rsplit_once(" → ").unwrap().0);
    for p in points {
        assert!(within(p.x, p.y), "{ctx}");
        let l = p.label.as_deref().unwrap();
        // Every drawn point is a given one, with its coordinates.
        let g = given
            .iter()
            .find(|(n, _)| n == l)
            .unwrap_or_else(|| panic!("{l} {ctx}"));
        assert_eq!((p.x, p.y), (g.1 .0 as f64, g.1 .1 as f64), "{ctx}");
    }
    for c in circles {
        assert!(
            within(c.cx - c.r, c.cy - c.r) && within(c.cx + c.r, c.cy + c.r),
            "{ctx}"
        );
        let cc = given.iter().find(|(n, _)| n == "C").unwrap().1;
        assert_eq!((c.cx, c.cy), (cc.0 as f64, cc.1 as f64), "{ctx}");
        let r = int(e.split("r = ").nth(1).unwrap().split(' ').next().unwrap());
        assert_eq!(c.r, r as f64, "{ctx}");
    }
    let asked = e.rsplit_once(" → ").unwrap().1.trim_end_matches(" = ?");
    for v in vectors {
        assert!(
            within(v.from[0], v.from[1]) && within(v.to[0], v.to[1]),
            "{ctx}"
        );
        match v.label.as_deref() {
            Some(l) => {
                // A labelled arrow is a given vector from the origin, never the asked one.
                assert_ne!(l, asked, "{ctx}");
                assert_eq!(v.from, [0.0, 0.0], "{ctx}");
                let want = if l == "u + v" {
                    pair(
                        e.split("u + v = ")
                            .nth(1)
                            .unwrap()
                            .split(" →")
                            .next()
                            .unwrap(),
                    )
                } else {
                    get(e, l)
                };
                assert_eq!(v.to, [want.0 as f64, want.1 as f64], "{ctx}");
            }
            None => {
                let (a, b) = (get(e, "A"), get(e, "B"));
                assert_eq!(
                    (v.from, v.to),
                    ([a.0 as f64, a.1 as f64], [b.0 as f64, b.1 as f64])
                );
            }
        }
    }
    // The asked point is never drawn.
    assert!(
        !points.iter().any(|p| p.label.as_deref() == Some(asked)),
        "{ctx}"
    );
}

fn session(key: &str, seed: u64) -> Vec<Question> {
    let mut rng = StdRng::seed_from_u64(seed);
    generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
}

#[test]
fn world_13_answers_are_independently_right() {
    let mut forms = std::collections::BTreeSet::new();
    for key in KEYS {
        let mut distinct = std::collections::HashSet::new();
        for seed in 0..150 {
            for q in session(key, seed) {
                if q.input.is_interactive() {
                    continue;
                }
                let want = solve(key, &q);
                assert!(
                    is_right(&want, &q.answer),
                    "{key}: {:?} / {:?} → {:?} (want {want:?})",
                    q.prompt.en,
                    q.expression,
                    q.answer
                );
                if let Some(ch) = &q.choices {
                    let right: Vec<&String> = ch.iter().filter(|c| is_right(&want, c)).collect();
                    assert_eq!(right.len(), 1, "{key}: {:?} choices {ch:?}", q.expression);
                    assert!(
                        ch.iter().all(|c| !c.contains('-')),
                        "{key}: ASCII minus {ch:?}"
                    );
                    // Numeric choices have distinct values.
                    let vals: Vec<f64> = ch.iter().filter_map(|c| value(c)).collect();
                    for (a, x) in vals.iter().enumerate() {
                        for y in &vals[a + 1..] {
                            assert!(!close(*x, *y, 1e-9), "{key}: equal values {ch:?}");
                        }
                    }
                }
                // Rounded lengths and only they carry the tolerance.
                let rounded = matches!(want, Want::Approx(_));
                assert_eq!(
                    q.tolerance.as_deref(),
                    rounded.then_some("0.05"),
                    "{key}: {q:?}"
                );
                if rounded {
                    assert_eq!(q.input.as_str(), "decimal");
                    let Want::Approx(x) = want else {
                        unreachable!()
                    };
                    assert_eq!(q.answer, super::world13::round1(x), "{key}");
                    assert!(!q.lowest_terms);
                }
                check_figure(key, &q);
                let typed_ok = match key {
                    "distance_midpoint" => {
                        ["integer", "decimal", "point"].contains(&q.input.as_str())
                    }
                    "line_equations" => ["fraction", "integer"].contains(&q.input.as_str()),
                    "circles_plane" => ["point", "integer"].contains(&q.input.as_str()),
                    "vectors_basic" => q.input.as_str() == "point",
                    _ => ["integer", "decimal"].contains(&q.input.as_str()),
                };
                assert!(q.input.as_str() == "choice" || typed_ok, "{key}: {q:?}");
                if q.input.as_str() == "point" {
                    let Want::Point(x, y) = want else {
                        unreachable!()
                    };
                    assert_eq!(q.answer, format!("({x}, {y})"));
                }
                if q.input.as_str() == "choice" && q.choices.as_ref().unwrap()[0] == "inside" {
                    assert_eq!(q.choices.as_ref().unwrap(), &["inside", "on", "outside"]);
                }
                // Prompts and explanations in every language; Catalan apostrophes typographic.
                for t in q
                    .prompt
                    .all()
                    .into_iter()
                    .chain(q.explanation.as_ref().unwrap().all())
                {
                    assert!(!t.trim().is_empty() && !t.contains('\''), "{key}: {t}");
                    crate::testmath::symbolic_powers_ok(t)
                        .unwrap_or_else(|m| panic!("{key}: {m} {t}"));
                }
                distinct.insert(q.expression.clone() + &q.prompt.en);
                forms.insert((key, q.input.as_str(), asked_shape(&q.expression)));
            }
        }
        assert!(
            distinct.len() >= 80,
            "{key}: only {} distinct",
            distinct.len()
        );
    }
    // Every documented shape shows up, typed and as a choice where documented.
    for want in [
        ("distance_midpoint", "integer", "AB = ?"),
        ("distance_midpoint", "decimal", "AB = ?"),
        ("distance_midpoint", "choice", "AB = ?"),
        ("distance_midpoint", "point", "M = ?"),
        ("distance_midpoint", "choice", "M = ?"),
        ("distance_midpoint", "point", "B = ?"),
        ("line_equations", "fraction", "m = ?"),
        ("line_equations", "choice", "m = ?"),
        ("line_equations", "integer", "b = ?"),
        ("line_equations", "choice", "y = ?"),
        ("line_equations", "fraction", "m∥ = ?"),
        ("line_equations", "fraction", "m⊥ = ?"),
        ("circles_plane", "point", "C = ?"),
        ("circles_plane", "integer", "r = ?"),
        ("circles_plane", "choice", "?"),
        ("vectors_basic", "point", "AB = ?"),
        ("vectors_basic", "point", "v = ?"),
        ("vectors_basic", "choice", "u + v = ?"),
        ("vectors_basic", "point", "2u − 3v = ?"),
        ("vector_length_dot", "integer", "|u| = ?"),
        ("vector_length_dot", "decimal", "|u| = ?"),
        ("vector_length_dot", "integer", "|AB| = ?"),
        ("vector_length_dot", "integer", "u · v = ?"),
        ("vector_length_dot", "integer", "k = ?"),
        ("vector_length_dot", "choice", "v = ?"),
    ] {
        assert!(
            forms.contains(&(want.0, want.1, want.2.to_string())),
            "{want:?} never generated"
        );
    }
}

fn asked_shape(e: &str) -> String {
    e.rsplit_once(" → ").unwrap().1.to_string()
}

#[test]
fn independent_solver_reads_the_documented_examples() {
    let q = |e: &str, en: &str| Question {
        expression: e.into(),
        prompt: crate::l10n::L10n::same(en),
        figure: None,
        ..session("distance_midpoint", 0)[0].clone()
    };
    let r = |k: &str, q: &Question, a: &str| assert!(is_right(&solve(k, q), a), "{k}: {a}");
    let w = |k: &str, q: &Question, a: &str| assert!(!is_right(&solve(k, q), a), "{k}: {a}");
    r(
        "distance_midpoint",
        &q("A(1, 2), B(4, 6) → AB = ?", ""),
        "5",
    );
    r(
        "distance_midpoint",
        &q("A(1, 2), B(4, 7) → AB = ?", "Find the exact length of AB."),
        "√34",
    );
    r(
        "distance_midpoint",
        &q("A(1, 2), B(4, 7) → AB = ?", "Round to 1 decimal place."),
        "5.83",
    );
    w(
        "distance_midpoint",
        &q("A(1, 2), B(4, 7) → AB = ?", "Round to 1 decimal place."),
        "5.9",
    );
    r(
        "distance_midpoint",
        &q("A(2, 3), B(6, −1) → M = ?", ""),
        "(4, 1)",
    );
    r(
        "distance_midpoint",
        &q("A(1, 2), M(3, 5) → B = ?", ""),
        "(5, 8)",
    );
    r("line_equations", &q("A(1, 2), B(3, 8) → m = ?", ""), "3");
    r("line_equations", &q("A(1, 2), B(5, 4) → m = ?", ""), "2/4");
    r("line_equations", &q("A(1, 5), B(3, 9) → b = ?", ""), "3");
    r("line_equations", &q("m = 3, A(2, 1) → b = ?", ""), "−5");
    r(
        "line_equations",
        &q("A(1, 5), B(3, 9) → y = ?", ""),
        "y = 2x + 3",
    );
    w(
        "line_equations",
        &q("A(1, 5), B(3, 9) → y = ?", ""),
        "y = 3x + 2",
    );
    r("line_equations", &q("y = 2x + 1 → m⊥ = ?", ""), "−1/2");
    r("line_equations", &q("y = −x + 4 → m∥ = ?", ""), "−1");
    r(
        "circles_plane",
        &q("(x − 2)^2 + (y + 3)^2 = 25 → C = ?", ""),
        "(2, -3)",
    );
    r("circles_plane", &q("x^2 + (y − 1)^2 = 16 → r = ?", ""), "4");
    r(
        "circles_plane",
        &q("(x − 1)^2 + (y − 2)^2 = 25, P(4, 6) → ?", ""),
        "on",
    );
    r(
        "circles_plane",
        &q("(x − 1)^2 + (y − 2)^2 = 25, P(4, 5) → ?", ""),
        "inside",
    );
    r("circles_plane", &q("C(1, 2), P(4, 6) → r = ?", ""), "5");
    r(
        "circles_plane",
        &q("C(2, −3), r = 5 → ?", ""),
        "(x − 2)^2 + (y + 3)^2 = 25",
    );
    w(
        "circles_plane",
        &q("C(2, −3), r = 5 → ?", ""),
        "(x + 2)^2 + (y − 3)^2 = 25",
    );
    r(
        "vectors_basic",
        &q("u = (3, −1), v = (2, 4) → u + v = ?", ""),
        "(5, 3)",
    );
    r(
        "vectors_basic",
        &q("u = (3, −1), v = (2, 4) → 2u − 3v = ?", ""),
        "(0, −14)",
    );
    r(
        "vectors_basic",
        &q("u = (3, −1), v = (2, 4) → v − u = ?", ""),
        "(−1, 5)",
    );
    r("vectors_basic", &q("u = (3, −1) → −2u = ?", ""), "(−6, 2)");
    r(
        "vectors_basic",
        &q("A(1, 2), B(4, −1) → AB = ?", ""),
        "(3, −3)",
    );
    r(
        "vectors_basic",
        &q("u = (3, 1), u + v = (5, −2) → v = ?", ""),
        "(2, −3)",
    );
    r("vector_length_dot", &q("u = (3, 4) → |u| = ?", ""), "5");
    r(
        "vector_length_dot",
        &q("u = (2, 3), v = (4, −1) → u · v = ?", ""),
        "5",
    );
    r(
        "vector_length_dot",
        &q("u = (2, 3), v = (k, −4), u ⊥ v → k = ?", ""),
        "6",
    );
    r(
        "vector_length_dot",
        &q("u = (2, 3), v ⊥ u → v = ?", ""),
        "(3, −2)",
    );
    w(
        "vector_length_dot",
        &q("u = (2, 3), v ⊥ u → v = ?", ""),
        "(2, −3)",
    );
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): world 13
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_world_13_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_13_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashSet::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..80 {
            for q in session(key, 3000 + seed) {
                let shape: String = q
                    .expression
                    .chars()
                    .map(|c| {
                        if c.is_ascii_digit() || c == '−' {
                            '9'
                        } else {
                            c
                        }
                    })
                    .collect();
                let prompt: String = q
                    .prompt
                    .en
                    .chars()
                    .map(|c| {
                        if c.is_ascii_digit() || c == '−' {
                            '9'
                        } else {
                            c
                        }
                    })
                    .collect();
                let n = per_kind.entry(q.kind.as_str()).or_insert(0);
                if !seen.insert((q.kind.as_str(), q.input.as_str(), prompt, shape)) || *n >= 25 {
                    continue;
                }
                *n += 1;
                let (choices, inter) = crate::interactive::payload(
                    q.kind.as_str(),
                    q.input.as_str(),
                    q.choices.clone(),
                );
                let mut v = json!({
                    "skill": key,
                    "kind": q.kind.as_str(),
                    "input": q.input.as_str(),
                    "prompt": {"en": q.prompt.en},
                    "expression": q.expression,
                    "answer": q.answer,
                });
                let m = v.as_object_mut().unwrap();
                if let Some(c) = choices {
                    m.insert("choices".into(), json!(c));
                }
                if let Value::Object(extra) = serde_json::to_value(&inter).unwrap() {
                    m.extend(extra);
                }
                if let Some(f) = &q.figure {
                    m.insert("figure".into(), serde_json::to_value(f).unwrap());
                }
                out.push(v);
            }
        }
    }
    std::fs::write(path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
}

#[test]
fn galician_uses_contractions() {
    use super::world13::gl_de;
    assert_eq!(gl_de("a recta"), "da recta");
    assert_eq!(gl_de("o vector"), "do vector");
    assert_eq!(gl_de("A eta"), "de A eta");
    let bad = [
        " de a ", " de o ", " de as ", " de os ", " en a ", " en o ", " a o ", " por o ",
    ];
    let mut line_prompts = 0;
    for key in KEYS {
        for seed in 0..60 {
            for q in session(key, seed) {
                let t = format!(" {} ", q.prompt.gl);
                for b in bad {
                    assert!(!t.contains(b), "{key}: {t}");
                }
                if q.prompt.gl.contains("ecuación da recta") {
                    line_prompts += 1;
                }
            }
        }
    }
    assert!(line_prompts > 0, "no line-equation prompt seen");
}

#[test]
fn explanations_bracket_negative_second_operands() {
    let (mut mid0, mut radius_axis, mut combos) = (0, 0, 0);
    for key in KEYS {
        for seed in 0..150 {
            for q in session(key, seed) {
                let Some(e) = &q.explanation else { continue };
                for t in [&e.en, &e.es, &e.eu, &e.ca, &e.gl] {
                    for op in ["+ −", "− −", "× −", "÷ −"] {
                        assert!(!t.contains(op), "{key}: {} → {t}", q.expression);
                    }
                }
                if q.expression.ends_with("→ M = ?") {
                    // Both terms of each sum are written, even a zero one.
                    assert_eq!(e.en.matches(" + ").count(), 2, "{}", e.en);
                    let (a, b) = (get(&q.expression, "A"), get(&q.expression, "B"));
                    if a.0 == 0 || b.0 == 0 || a.1 == 0 || b.1 == 0 {
                        mid0 += 1;
                    }
                }
                if q.expression.ends_with("→ r = ?") {
                    assert!(
                        !e.en.contains('|') && !e.en.contains('√') || e.en.contains("^2"),
                        "{}",
                        e.en
                    );
                    if !e.en.contains("^2") {
                        radius_axis += 1;
                    }
                }
                if q.expression.contains("u + v = ?") || q.expression.contains("u − v = ?") {
                    combos += 1;
                }
            }
        }
    }
    assert!(
        mid0 > 0 && radius_axis > 0 && combos > 0,
        "{mid0} {radius_axis} {combos}"
    );
}
