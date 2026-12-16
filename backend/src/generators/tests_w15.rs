//! World 15 (cycle 29): every generated answer re-solved independently of the generators and of
//! `diagnosis::advcalc`, from what the client receives (expression, English prompt, choices),
//! numerically with `crate::testmath` (central differences, fine integration, grid search),
//! plus the figure and wording invariants (docs/API.md "World 15 notation", "Figures").

use super::{generate, generate_at, Question};
use crate::figure::Figure;
use crate::testmath::{close, deriv, fval, simpson};
use rand::{rngs::StdRng, SeedableRng};

const KEYS: [&str; 5] = [
    "product_quotient_rule",
    "chain_rule",
    "optimisation",
    "area_under_curve",
    "differential_equations_intro",
];

#[derive(Debug)]
enum Want {
    /// A number (tolerance relative 1e-6).
    Num(f64),
    /// A choice that is the derivative of f(x).
    Deriv(String),
    /// A choice `y = …` with dy/dx = k·y and y(0) = a.
    Exp(f64, f64),
    /// A choice `y = …` whose derivative is p(x).
    Anti(String),
}

fn value(s: &str) -> Option<f64> {
    let r = crate::answer::parse_number(&s.replace('−', "-"))?;
    Some(r.num as f64 / r.den as f64)
}

fn f_at(text: &str, x: f64) -> Option<f64> {
    fval(text, Some(x)).filter(|v| v.is_finite())
}

/// ∫ |f| from a to b: split where f changes sign (bisection), Simpson on each piece (exact for
/// these polynomials up to rounding).
fn abs_integral(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let mut cuts = vec![a];
    let n = 400;
    for i in 1..=n {
        let (mut lo, mut hi) = (
            a + (b - a) * (i - 1) as f64 / n as f64,
            a + (b - a) * i as f64 / n as f64,
        );
        if f(hi) == 0.0 && i < n {
            cuts.push(hi);
        } else if f(lo) * f(hi) < 0.0 {
            for _ in 0..60 {
                let m = (lo + hi) / 2.0;
                if f(lo) * f(m) <= 0.0 {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            cuts.push((lo + hi) / 2.0);
        }
    }
    cuts.push(b);
    cuts.windows(2).map(|w| simpson(f, w[0], w[1]).abs()).sum()
}

fn integral(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    simpson(f, a, b)
}

fn int(s: &str) -> f64 {
    value(s.trim()).unwrap_or_else(|| panic!("not a number {s:?}"))
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.trim();
    let en = &q.prompt.en;
    let (lhs, asked) = e.split_once(" → ").unwrap();
    let asked = asked.strip_suffix(" = ?").unwrap();
    match key {
        "product_quotient_rule" | "chain_rule" => {
            let f = lhs.strip_prefix("f(x) = ").unwrap().to_string();
            let at = asked
                .strip_prefix("f′(")
                .unwrap()
                .strip_suffix(')')
                .unwrap();
            if at == "x" {
                return Want::Deriv(f);
            }
            let a = int(at);
            let g = |x: f64| f_at(&f, x).unwrap();
            Want::Num(deriv(&g, a))
        }
        "optimisation" => {
            let (_, rest) = lhs.split_once("(x) = ").unwrap();
            let (body, dom) = rest.split_once(", ").unwrap();
            let hi = if dom == "x > 0" {
                200.0
            } else {
                int(dom.strip_prefix("0 < x < ").unwrap())
            };
            let max = en.contains("largest");
            assert!(max || en.contains("smallest"), "{en}");
            // Coarse grid, then a fine one around the best point.
            let better = |v: f64, b: f64| (max && v > b) || (!max && v < b);
            let search = |lo: f64, hi2: f64, n: usize, bx: &mut f64, bv: &mut f64| {
                for i in 1..n {
                    let x = lo + (hi2 - lo) * i as f64 / n as f64;
                    let v = f_at(body, x).unwrap();
                    if better(v, *bv) {
                        *bx = x;
                        *bv = v;
                    }
                }
            };
            let (mut bx, mut bv) = (f64::NAN, if max { f64::MIN } else { f64::MAX });
            search(0.0, hi, 4000, &mut bx, &mut bv);
            let step = hi / 4000.0;
            search(
                (bx - step).max(0.0),
                (bx + step).min(hi),
                4000,
                &mut bx,
                &mut bv,
            );
            // The optimum is strictly inside, not at an end.
            assert!(bx > 1e-3 && bx < hi - 1e-3, "{e}: optimum at an end");
            if asked == "x" {
                Want::Num(bx.round())
            } else {
                Want::Num(f_at(body, bx.round()).unwrap())
            }
        }
        "area_under_curve" => {
            assert_eq!(asked, "A");
            let (a, b) = lhs.split_once(", ").unwrap();
            let f = a.strip_prefix("y = ").unwrap();
            if let Some(g) = b.strip_prefix("y = ") {
                let h = |x: f64| f_at(f, x).unwrap() - f_at(g, x).unwrap();
                // Crossing points by sign changes on a fine grid.
                let mut xs = Vec::new();
                let mut prev = h(-20.0);
                for i in 1..=8_000 {
                    let x = -20.0 + i as f64 * 0.005;
                    let v = h(x);
                    if v == 0.0 || prev * v < 0.0 {
                        xs.push(x);
                    }
                    prev = v;
                }
                xs.dedup_by(|p, q| (*p - *q).abs() < 0.01);
                assert_eq!(xs.len(), 2, "{e}: {xs:?}");
                let (lo, hi) = (xs[0].round(), xs[1].round());
                return Want::Num(abs_integral(&h, lo, hi));
            }
            let (lo, hi) = b.split_once(" ≤ x ≤ ").unwrap();
            let fx = |x: f64| f_at(f, x).unwrap();
            Want::Num(abs_integral(&fx, int(lo), int(hi)))
        }
        "differential_equations_intro" => {
            let rhs = lhs.strip_prefix("dy/dx = ").unwrap();
            match rhs.split_once(", ") {
                None => Want::Anti(rhs.to_string()),
                Some((r, start)) => {
                    let (s, y0) = start.split_once(" = ").unwrap();
                    let x0 = int(s.strip_prefix("y(").unwrap().strip_suffix(')').unwrap());
                    let y0 = int(y0);
                    if let Some(k) = r.strip_suffix('y') {
                        let k = match k {
                            "" => 1.0,
                            "−" => -1.0,
                            k => int(k),
                        };
                        assert_eq!(x0, 0.0);
                        return Want::Exp(k, y0);
                    }
                    let b = int(asked.strip_prefix("y(").unwrap().strip_suffix(')').unwrap());
                    let p = |x: f64| f_at(r, x).unwrap();
                    Want::Num(y0 + integral(&p, x0, b))
                }
            }
        }
        _ => unreachable!(),
    }
}

const XS: [f64; 11] = [-2.3, -1.1, -0.4, 0.3, 0.9, 1.7, 2.6, 3.4, 4.2, 5.1, 6.3];

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(v) => value(s).is_some_and(|g| close(g, *v, 1e-6)),
        Want::Deriv(f) => {
            let mut n = 0;
            for x in XS {
                let (Some(_), Some(c)) = (f_at(f, x), f_at(s, x)) else {
                    continue;
                };
                if f_at(f, x - 1e-4).is_none() || f_at(f, x + 1e-4).is_none() {
                    continue;
                }
                let g = |t: f64| f_at(f, t).unwrap();
                if !close(deriv(&g, x), c, 1e-5) {
                    return false;
                }
                n += 1;
            }
            n >= 3
        }
        Want::Exp(k, a) => {
            let Some(y) = s.strip_prefix("y = ") else {
                return false;
            };
            let g = |t: f64| f_at(y, t).unwrap_or(f64::NAN);
            close(g(0.0), *a, 1e-9)
                && XS
                    .iter()
                    .all(|x| close(deriv(&g, x / 4.0), k * g(x / 4.0), 1e-5))
        }
        Want::Anti(p) => {
            let Some(y) = s.strip_prefix("y = ") else {
                return false;
            };
            let g = |t: f64| f_at(y, t).unwrap_or(f64::NAN);
            XS.iter()
                .all(|x| close(deriv(&g, *x), f_at(p, *x).unwrap(), 1e-5))
        }
    }
}

fn session(key: &str, seed: u64) -> Vec<Question> {
    let mut rng = StdRng::seed_from_u64(seed);
    generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
}

/// The shape of what is asked, digits folded (`f′(9) = ?`).
fn shape(q: &Question) -> String {
    let e = &q.expression;
    let mut s: String = e
        .chars()
        .map(|c| {
            if c.is_ascii_digit() || c == '−' {
                '9'
            } else {
                c
            }
        })
        .collect();
    while s.contains("99") {
        s = s.replace("99", "9");
    }
    format!("{} {s}", q.kind.as_str())
}

#[test]
fn world_15_answers_are_independently_right() {
    let mut shapes = std::collections::BTreeSet::new();
    for key in KEYS {
        for seed in 0..120 {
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
                    let right = ch.iter().filter(|c| is_right(&want, c)).count();
                    assert_eq!(right, 1, "{key}: {} {ch:?}", q.expression);
                    assert_eq!(ch.len(), 4, "{key}: {ch:?}");
                }
                assert!(q.tolerance.is_none());
                shapes.insert(shape(&q));
            }
        }
    }
    assert!(shapes.len() > 40, "{}", shapes.len());
}

#[test]
fn every_question_shape_of_the_contract_is_generated() {
    let mut seen = std::collections::HashSet::new();
    for key in KEYS {
        for seed in 0..200 {
            for q in session(key, seed) {
                let e = &q.expression;
                let tag = match key {
                    "product_quotient_rule" if e.contains(")/(") && e.contains("f′(x)") => {
                        "quotient choice"
                    }
                    "product_quotient_rule" if e.contains(")/(") => "quotient value",
                    "product_quotient_rule" if e.contains("f′(x)") => "product choice",
                    "product_quotient_rule" if e.starts_with("f(x) = x") => "x^n product",
                    "product_quotient_rule" if e.contains("x^2 ") => "square product",
                    "product_quotient_rule" if q.input.is_interactive() => "pq match",
                    "product_quotient_rule" => "linear product",
                    "chain_rule" if q.input.is_interactive() => "chain match",
                    "chain_rule" if e.contains("e^") => "exp choice",
                    "chain_rule" if e.contains("ln(") => "ln choice",
                    "chain_rule" if e.contains("f′(x)") => "power choice",
                    "chain_rule" if e.contains("√(x^2") => "root square",
                    "chain_rule" if e.contains('√') => "root",
                    "chain_rule" if e.contains("(x^2") => "square power",
                    "chain_rule" => "linear power",
                    "optimisation" => match (e.chars().next().unwrap(), e.ends_with("x = ?")) {
                        ('A', true) if e.contains(" − 2x)") => "wall x",
                        ('A', false) if e.contains(" − 2x)") => "wall A",
                        ('A', true) => "fence x",
                        ('A', false) => "fence A",
                        ('V', _) if e.contains(")(") => "rect box",
                        ('V', _) => "square box",
                        ('C', true) => "cost x",
                        ('C', false) => "cost C",
                        ('P', true) => "profit x",
                        ('P', false) => "profit P",
                        _ => panic!("{e}"),
                    },
                    "area_under_curve" if q.input.is_interactive() => "integral match",
                    "area_under_curve" if e.contains(", y = ") => "between",
                    "area_under_curve" => {
                        let fig_parts = match &q.figure {
                            Some(Figure::Graph { areas, .. }) => areas.len(),
                            _ => 0,
                        };
                        if fig_parts > 1 {
                            "crossing"
                        } else {
                            "one side"
                        }
                    }
                    "differential_equations_intro" if e.contains("y, ") => "exp de",
                    "differential_equations_intro" if !e.contains(", ") => "poly de",
                    "differential_equations_intro" if e.contains("y(0)") => "de from 0",
                    "differential_equations_intro" => "de from x0",
                    _ => unreachable!(),
                };
                seen.insert(tag);
            }
        }
    }
    for tag in [
        "quotient choice",
        "quotient value",
        "product choice",
        "x^n product",
        "square product",
        "linear product",
        "pq match",
        "chain match",
        "exp choice",
        "ln choice",
        "power choice",
        "root square",
        "root",
        "square power",
        "linear power",
        "wall x",
        "wall A",
        "fence x",
        "fence A",
        "rect box",
        "square box",
        "cost x",
        "cost C",
        "profit x",
        "profit P",
        "integral match",
        "between",
        "crossing",
        "one side",
        "exp de",
        "poly de",
        "de from 0",
        "de from x0",
    ] {
        assert!(seen.contains(tag), "{tag} never generated");
    }
}

/// Area figures shade the region without a countable grid (at most one y tick on each side of
/// the axis, one x tick per unit), every shaded point inside the window; optimisation figures
/// only carry symbolic labels; the other skills have no figure.
#[test]
fn figures_shade_areas_but_never_give_the_answer() {
    let mut areas_seen = 0;
    for key in KEYS {
        for seed in 0..100 {
            for q in session(key, seed) {
                match (key, &q.figure) {
                    ("area_under_curve", _) if q.input.is_interactive() => {
                        assert!(q.figure.is_none())
                    }
                    (
                        "area_under_curve",
                        Some(Figure::Graph {
                            x_range,
                            y_range,
                            x_step,
                            y_step,
                            poly,
                            areas,
                            curves,
                            points,
                            ..
                        }),
                    ) => {
                        assert!(poly.is_some() && points.is_empty());
                        assert_eq!(*x_step, 1);
                        assert!(
                            *y_step >= y_range[1] && *y_step >= -y_range[0],
                            "{y_range:?}"
                        );
                        assert!(y_range[0] < 0 && y_range[1] > 0);
                        assert!(!areas.is_empty());
                        assert_eq!(curves.len(), q.expression.contains(", y = ") as usize);
                        for a in areas {
                            assert!(a.points.len() <= 100 && a.points.len() >= 3);
                            assert!(a.from < a.to);
                            for p in &a.points {
                                assert!(p[0] >= x_range[0] as f64 && p[0] <= x_range[1] as f64);
                                assert!(
                                    p[1] >= y_range[0] as f64 - 0.01
                                        && p[1] <= y_range[1] as f64 + 0.01,
                                    "{}: {p:?} {y_range:?}",
                                    q.expression
                                );
                                // Rounded to 2 decimals.
                                assert!(close((p[0] * 100.0).round(), p[0] * 100.0, 1e-9));
                            }
                        }
                        areas_seen += 1;
                    }
                    ("area_under_curve", f) => panic!("area without graph: {f:?}"),
                    ("optimisation", Some(Figure::Rect { labels, wall, .. })) => {
                        assert!(labels.values().all(|l| l.contains('x')), "{labels:?}");
                        assert!(q.expression.starts_with("A(x)"));
                        // Cycle 30: the wall side is marked exactly on wall problems.
                        let walled = q.expression.contains(" − 2x)");
                        assert_eq!(
                            *wall,
                            walled.then_some(crate::figure::Side::Top),
                            "{}",
                            q.expression
                        );
                    }
                    ("optimisation", Some(Figure::Cuboid { labels, .. })) => {
                        assert!(labels.values().all(|l| l.contains('x')), "{labels:?}");
                        assert!(
                            q.expression.starts_with("A(x)") || q.expression.starts_with("V(x)")
                        );
                    }
                    ("optimisation", None) => assert!(
                        q.expression.starts_with("C(x)") || q.expression.starts_with("P(x)")
                    ),
                    (_, None) => {}
                    (k, f) => panic!("{k}: unexpected figure {f:?}"),
                }
            }
        }
    }
    assert!(areas_seen > 100);
}

#[test]
fn explanations_hold_bracket_negatives_and_galician_contracts() {
    let bad_gl = [
        " de a ",
        " de o ",
        " de as ",
        " de os ",
        " en a ",
        " en o ",
        " a o ",
        " por o ",
        " de un ",
        " de unha ",
        " en un ",
        " en unha ",
    ];
    let mut checked = 0;
    for key in KEYS {
        for seed in 0..120 {
            for q in session(key, seed) {
                let e = q.explanation.as_ref().unwrap();
                for t in e.all() {
                    for op in ["+ −", "− −", "× −", "÷ −", "+ 0 ", "+ 0;", "+ 0.", " 0x"]
                    {
                        assert!(!t.contains(op), "{key}: {} → {t}", q.expression);
                    }
                    assert!(!t.contains("+ )") && !t.contains("= +"), "{t}");
                    // No ASCII minus (Basque suffixes such as `m-ko` are words, not maths).
                    assert!(
                        !t.contains(" -") && !t.contains("(-") && !t.contains('\''),
                        "{t}"
                    );
                    assert!(
                        !t.contains("-1") && !t.contains("-2") && !t.contains("-3"),
                        "{t}"
                    );
                    assert!(!t.contains("≈"), "exact answers only: {t}");
                }
                for t in [&q.prompt.en, &q.prompt.ca, &q.expression] {
                    assert!(!t.contains('\''), "{t}");
                }
                let gl = format!(" {} ", q.prompt.gl);
                for b in bad_gl {
                    assert!(!gl.contains(b), "{key}: {gl}");
                }
                // Plain-number equalities in the explanation are true.
                for part in e.en.split(['→', ';', ':']) {
                    let sides: Vec<Option<f64>> = part
                        .split(" = ")
                        .map(|s| {
                            let s = s.trim().trim_end_matches('.');
                            if s.chars().any(|c| c.is_alphabetic() || c == '∫') {
                                None
                            } else {
                                fval(s, None)
                            }
                        })
                        .collect();
                    for w in sides.windows(2) {
                        if let (Some(a), Some(b)) = (w[0], w[1]) {
                            assert!(close(a, b, 1e-9), "{key}: {a} ≠ {b} in {:?}", e.en);
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "{checked}");
}

#[test]
fn prompts_differ_per_language_and_write_decimals_per_locale() {
    for key in KEYS {
        for seed in 0..40 {
            let mut rng = StdRng::seed_from_u64(seed);
            for i in 0..10 {
                let q = generate_at(key, &mut rng, i, 10).unwrap();
                assert_ne!(q.prompt.ca, q.prompt.es, "{key}");
                assert_ne!(q.prompt.gl, q.prompt.es, "{key}");
                // `0 < x < 4.5` stays in the expression; prompts carry no dotted decimals.
                for t in [&q.prompt.es, &q.prompt.eu, &q.prompt.ca, &q.prompt.gl] {
                    let c: Vec<char> = t.chars().collect();
                    assert!(
                        !c.windows(3)
                            .any(|w| w[0].is_ascii_digit() && w[1] == '.' && w[2].is_ascii_digit()),
                        "{t}"
                    );
                }
            }
        }
    }
}

#[test]
fn independent_solver_reads_the_documented_examples() {
    let base = session("product_quotient_rule", 0)[0].clone();
    let q = |e: &str, en: &str| Question {
        expression: e.into(),
        prompt: crate::l10n::L10n::same(en),
        figure: None,
        ..base.clone()
    };
    let r = |k: &str, q: &Question, a: &str| assert!(is_right(&solve(k, q), a), "{k}: {a}");
    let w = |k: &str, q: &Question, a: &str| assert!(!is_right(&solve(k, q), a), "{k}: {a}");
    let p = "product_quotient_rule";
    r(p, &q("f(x) = (2x + 1)(x − 3) → f′(2) = ?", ""), "3");
    w(p, &q("f(x) = (2x + 1)(x − 3) → f′(2) = ?", ""), "2");
    r(p, &q("f(x) = x^2(3x − 1) → f′(1) = ?", ""), "7");
    r(p, &q("f(x) = (x^2 + 1)(2x − 3) → f′(−1) = ?", ""), "14");
    r(p, &q("f(x) = (2x + 1)/(x − 3) → f′(4) = ?", ""), "-7");
    r(p, &q("f(x) = (x^2 + 1)/(x + 2) → f′(1) = ?", ""), "4/9");
    r(p, &q("f(x) = x^2(4x + 1) → f′(x) = ?", ""), "12x^2 + 2x");
    w(p, &q("f(x) = x^2(4x + 1) → f′(x) = ?", ""), "8x^2 + 2x");
    r(
        p,
        &q("f(x) = (3x − 1)/(x + 2) → f′(x) = ?", ""),
        "7/(x + 2)^2",
    );
    w(
        p,
        &q("f(x) = (3x − 1)/(x + 2) → f′(x) = ?", ""),
        "−7/(x + 2)^2",
    );
    w(
        p,
        &q("f(x) = (3x − 1)/(x + 2) → f′(x) = ?", ""),
        "7/(x + 2)",
    );
    let c = "chain_rule";
    r(c, &q("f(x) = (3x + 1)^4 → f′(0) = ?", ""), "12");
    r(c, &q("f(x) = (x^2 + 3)^3 → f′(1) = ?", ""), "96");
    r(c, &q("f(x) = √(2x + 1) → f′(4) = ?", ""), "1/3");
    r(c, &q("f(x) = √(x^2 + 9) → f′(4) = ?", ""), "4/5");
    r(c, &q("f(x) = (2x − 5)^3 → f′(x) = ?", ""), "6(2x − 5)^2");
    w(c, &q("f(x) = (2x − 5)^3 → f′(x) = ?", ""), "3(2x − 5)^2");
    r(c, &q("f(x) = e^(3x) → f′(x) = ?", ""), "3e^(3x)");
    w(c, &q("f(x) = e^(3x) → f′(x) = ?", ""), "3e^(3x − 1)");
    w(c, &q("f(x) = e^(3x) → f′(x) = ?", ""), "e^(3x)/3");
    r(c, &q("f(x) = e^(−2x) → f′(x) = ?", ""), "−2e^(−2x)");
    w(c, &q("f(x) = e^(−2x) → f′(x) = ?", ""), "−e^(−2x)/2");
    r(c, &q("f(x) = ln(2x + 1) → f′(x) = ?", ""), "2/(2x + 1)");
    w(c, &q("f(x) = ln(2x + 1) → f′(x) = ?", ""), "2/x");
    let o = "optimisation";
    let big = "Which value of x gives the largest area?";
    r(o, &q("A(x) = x(20 − x), 0 < x < 20 → x = ?", big), "10");
    r(o, &q("A(x) = x(60 − 2x), 0 < x < 30 → A = ?", big), "450");
    r(
        o,
        &q("V(x) = x(30 − 2x)^2, 0 < x < 15 → V = ?", big),
        "2000",
    );
    r(
        o,
        &q("V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5 → x = ?", big),
        "2",
    );
    let small = "smallest cost";
    r(
        o,
        &q("C(x) = 2x^2 − 40x + 500, x > 0 → C = ?", small),
        "300",
    );
    r(
        o,
        &q("P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?", big),
        "8",
    );
    w(
        o,
        &q("P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?", big),
        "2",
    );
    let a = "area_under_curve";
    r(a, &q("y = x^2 + 1, 0 ≤ x ≤ 3 → A = ?", ""), "12");
    r(a, &q("y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?", ""), "23/3");
    w(a, &q("y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?", ""), "-3");
    r(a, &q("y = x^2 − 4x, 0 ≤ x ≤ 4 → A = ?", ""), "32/3");
    r(a, &q("y = x^2, y = 2x → A = ?", ""), "4/3");
    let d = "differential_equations_intro";
    r(d, &q("dy/dx = 6x^2, y(0) = 5 → y(2) = ?", ""), "21");
    r(d, &q("dy/dx = 3x^2 − 4x, y(1) = 2 → y(3) = ?", ""), "12");
    r(d, &q("dy/dx = x^2 + 1, y(0) = 2 → y(2) = ?", ""), "20/3");
    r(d, &q("dy/dx = 3y, y(0) = 5 → y = ?", ""), "y = 5e^(3x)");
    w(d, &q("dy/dx = 3y, y(0) = 5 → y = ?", ""), "y = 3e^(5x)");
    w(d, &q("dy/dx = 3y, y(0) = 5 → y = ?", ""), "y = 5 + 3x");
    r(d, &q("dy/dx = −2y, y(0) = 50 → y = ?", ""), "y = 50e^(−2x)");
    r(d, &q("dy/dx = 2x + 3 → y = ?", ""), "y = x^2 + 3x + 7");
    w(d, &q("dy/dx = 2x + 3 → y = ?", ""), "y = 2x^2 + 3x + 7");
    w(d, &q("dy/dx = 2x + 3 → y = ?", ""), "y = 2");
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): world 15
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_world_15_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_15_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashMap::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..80 {
            for q in session(key, 5000 + seed) {
                let k = per_kind.entry(q.kind.as_str()).or_insert(0);
                let n = seen.entry(shape(&q)).or_insert(0);
                *n += 1;
                if *n > 2 || *k >= 25 {
                    continue;
                }
                *k += 1;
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

/// No number on an area figure (window ends, y tick step) is the answer (many seeds).
#[test]
fn area_figures_never_number_the_answer() {
    let mut n = 0;
    for seed in 0..1500 {
        for q in session("area_under_curve", seed) {
            let Some(Figure::Graph {
                y_range,
                y_step,
                curves,
                ..
            }) = &q.figure
            else {
                continue;
            };
            let ans = crate::answer::parse_number(&q.answer)
                .map(|r| r.num as f64 / r.den as f64)
                .unwrap();
            let mut nums: Vec<f64> = y_range.iter().map(|v| *v as f64).collect();
            nums.extend([*y_step as f64, -*y_step as f64]);
            for c in curves {
                for p in &c.points {
                    nums.push(p[1]);
                }
            }
            for v in nums {
                assert!((v - ans).abs() > 1e-9, "{}: {v} {y_range:?}", q.expression);
            }
            n += 1;
        }
    }
    assert!(n > 1000, "{n}");
}
