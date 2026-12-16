//! World 14 (cycle 28): every generated answer re-solved independently of the generators and of
//! `diagnosis::explog`, from what the client receives (expression, English prompt, choices), with
//! the floating-point evaluator of `crate::testmath` (powers, `log₂ 8`, `ln 7`), plus the figure
//! and wording invariants (docs/API.md "World 14 notation", "Figures").

use super::{generate, Question};
use crate::figure::Figure;
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};

const KEYS: [&str; 5] = [
    "powers_exponent_rules",
    "log_basics",
    "exponential_equations",
    "growth_decay",
    "series_sums",
];

#[derive(Debug)]
enum Want {
    Num(f64),
    /// Rounded to 1 decimal place (tolerance 0.05).
    Approx(f64),
    /// A value of x (or t) that makes `lhs = rhs` true, with the letter.
    Root(String, String, char),
    /// A choice whose value is this number.
    Expr(f64),
}

fn value(s: &str) -> Option<f64> {
    let r = crate::answer::parse_number(&s.replace('−', "-"))?;
    Some(r.num as f64 / r.den as f64)
}

fn ev(s: &str) -> f64 {
    fval(s, None).unwrap_or_else(|| panic!("cannot evaluate {s:?}"))
}

/// The base written as subscript digits after `log`.
fn log_base(s: &str) -> f64 {
    let d: String = s
        .trim_start_matches("log")
        .chars()
        .take_while(|c| ('₀'..='₉').contains(c))
        .map(|c| char::from_digit(c as u32 - '₀' as u32, 10).unwrap())
        .collect();
    d.parse().unwrap()
}

fn ints(s: &str) -> Vec<i64> {
    s.split(", ")
        .map(|t| t.trim().replace('−', "-").parse().unwrap())
        .collect()
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.trim();
    let en = &q.prompt.en;
    match key {
        "powers_exponent_rules" => {
            let (lhs, rhs) = e.rsplit_once(" = ").unwrap();
            let lhs = lhs.replace('a', "2");
            if rhs == "?" {
                return Want::Num(ev(&lhs));
            }
            let base = ev(&rhs.strip_suffix("^?").unwrap().replace('a', "2"));
            Want::Num(ev(&lhs).ln() / base.ln())
        }
        "log_basics" => {
            let (lhs, rhs) = e.rsplit_once(" = ").unwrap();
            if rhs == "?" {
                let v = ev(lhs);
                return if en.contains("Which expression") {
                    Want::Expr(v)
                } else {
                    Want::Num(v)
                };
            }
            assert!(rhs.ends_with(" ?"), "{e}");
            Want::Num(log_base(rhs).powf(ev(lhs)))
        }
        "exponential_equations" => {
            let eq = e.strip_suffix(" → x = ?").unwrap();
            let (l, r) = eq.split_once(" = ").unwrap();
            Want::Root(l.into(), r.into(), 'x')
        }
        "growth_decay" => {
            let (given, asked) = e.rsplit_once(" → ").unwrap();
            let rhs = |f: &str| f.split_once(" = ").unwrap().1.to_string();
            if asked == "?%" {
                let f = rhs(given);
                let factor = ev(f.split(" × ").nth(1).unwrap().trim_end_matches("^t"));
                return Want::Num(((factor - 1.0) * 100.0).abs());
            }
            if asked == "t = ?" {
                let (f1, f2) = given.split_once(", ").unwrap();
                return Want::Root(rhs(f1), rhs(f2), 't');
            }
            let t = asked.split_once('(').unwrap().1.split_once(')').unwrap().0;
            let v = ev(&rhs(given).replace('t', &format!("({t})")));
            if en.contains("Round to 1 decimal place") {
                Want::Approx(v)
            } else {
                Want::Num(v)
            }
        }
        "series_sums" => {
            if let Some((given, asked)) = e.rsplit_once(" → ") {
                let ts = ints(given.strip_suffix(", …").unwrap());
                let (a, b, c) = (ts[0] as f64, ts[1] as f64, ts[2] as f64);
                let arith = b - a == c - b;
                let next = |x: f64| if arith { x + (b - a) } else { x * b / a };
                let n: usize = if asked == "S(∞) = ?" {
                    assert!(!arith && (b / a).abs() < 1.0, "{e}");
                    3000
                } else {
                    asked[2..asked.find(')').unwrap()].parse().unwrap()
                };
                let (mut s, mut x) = (0.0, a);
                for _ in 0..n {
                    s += x;
                    x = next(x);
                }
                Want::Num(s)
            } else {
                let lhs = e.strip_suffix(" = ?").unwrap();
                let (first, last) = lhs.split_once(" + … + ").unwrap();
                let ts: Vec<i64> = first.split(" + ").map(|t| t.parse().unwrap()).collect();
                let last: i64 = last.parse().unwrap();
                let d = ts[1] - ts[0];
                assert_eq!(ts[2] - ts[1], d);
                Want::Num((ts[0]..=last).step_by(d as usize).sum::<i64>() as f64)
            }
        }
        _ => unreachable!(),
    }
}

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(v) => value(s).is_some_and(|g| close(g, *v, 1e-9)),
        Want::Approx(v) => value(s).is_some_and(|g| (g - v).abs() <= 0.05 + 1e-9),
        Want::Expr(v) => fval(s, None).is_some_and(|g| close(g, *v, 1e-9)),
        Want::Root(l, r, var) => {
            let x = value(s).or_else(|| fval(s, None));
            let Some(x) = x else { return false };
            let sub = |t: &str| {
                if *var == 'x' {
                    fval(t, Some(x))
                } else {
                    fval(&t.replace('t', &format!("({x})")), None)
                }
            };
            match (sub(l), sub(r)) {
                (Some(a), Some(b)) => close(a, b, 1e-9),
                _ => false,
            }
        }
    }
}

fn session(key: &str, seed: u64) -> Vec<Question> {
    let mut rng = StdRng::seed_from_u64(seed);
    generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
}

fn asked_shape(q: &Question) -> String {
    let e = &q.expression;
    let core = e.rsplit_once(" → ").map(|p| p.1).unwrap_or(e);
    let mut s: String = core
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
    if e.contains(" + … + ") {
        s = "written".into();
    }
    if e.starts_with("log") && e.contains(" + ") {
        s = format!("sum {s}");
    }
    if e.starts_with("log") && e.contains(" − ") && !e.contains("(x") {
        s = format!("diff {s}");
    }
    s
}

/// Every part of an explanation that is plain maths holds (`=` sides equal, `≈` within 0.05).
fn explanation_holds(key: &str, q: &Question) -> usize {
    let mut checked = 0;
    let e = &q.explanation.as_ref().unwrap().en;
    let maths = e.rsplit_once(": ").map(|p| p.1).unwrap_or(e);
    for part in maths.split(['→', ';']) {
        for (k, chunk) in part.split(" ≈ ").enumerate() {
            let vals: Vec<Option<f64>> = chunk
                .split(" = ")
                .map(|s| {
                    let s = s.trim().trim_end_matches('%');
                    if s.contains(['x', 't', 'a', 'S', 'N', 'm', 'A', 'V', 'r', 'n'])
                        && !s.contains("log")
                        && !s.contains("ln")
                    {
                        None
                    } else {
                        fval(s, None)
                    }
                })
                .collect();
            for w in vals.windows(2) {
                if let (Some(a), Some(b)) = (w[0], w[1]) {
                    assert!(
                        close(a, b, 1e-6),
                        "{key}: {a} ≠ {b} in {e:?} ({})",
                        q.expression
                    );
                    checked += 1;
                }
            }
            let _ = k;
        }
        if let Some((a, b)) = part.split_once(" ≈ ") {
            let a = a.rsplit(" = ").next().unwrap().trim();
            let a = a.split_once(" = ").map(|p| p.1).unwrap_or(a);
            if let (Some(x), Some(y)) = (fval(a, None), fval(b.trim(), None)) {
                assert!((x - y).abs() <= 0.05 + 1e-9, "{key}: {e}");
                checked += 1;
            }
        }
    }
    checked
}

#[test]
fn world_14_answers_are_independently_right() {
    let mut forms = std::collections::BTreeSet::new();
    let mut verified_lines = 0;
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
                    assert!(ch.iter().all(|c| !c.contains('-')), "{key}: {ch:?}");
                    let vals: Vec<f64> = ch.iter().filter_map(|c| value(c)).collect();
                    for (a, x) in vals.iter().enumerate() {
                        for y in &vals[a + 1..] {
                            assert!(!close(*x, *y, 1e-9), "{key}: equal values {ch:?}");
                        }
                    }
                }
                let rounded = matches!(want, Want::Approx(_)) && q.input.as_str() != "choice";
                assert_eq!(
                    q.tolerance.as_deref(),
                    rounded.then_some("0.05"),
                    "{key}: {q:?}"
                );
                let typed_ok = match key {
                    "powers_exponent_rules" | "log_basics" => {
                        ["integer", "fraction"].contains(&q.input.as_str())
                    }
                    "exponential_equations" => q.input.as_str() == "fraction",
                    "growth_decay" => ["integer", "decimal"].contains(&q.input.as_str()),
                    _ => ["integer", "fraction"].contains(&q.input.as_str()),
                };
                assert!(q.input.as_str() == "choice" || typed_ok, "{key}: {q:?}");
                assert!(!q.lowest_terms, "{key}");
                for t in q
                    .prompt
                    .all()
                    .into_iter()
                    .chain(q.explanation.as_ref().unwrap().all())
                {
                    assert!(!t.trim().is_empty() && !t.contains('\''), "{key}: {t}");
                    let c: Vec<char> = t.chars().collect();
                    assert!(
                        !c.windows(2).any(|w| w[0] == '-' && w[1].is_ascii_digit()),
                        "{key}: ASCII minus in {t}"
                    );
                }
                verified_lines += explanation_holds(key, &q);
                distinct.insert(q.expression.clone() + &q.prompt.en);
                forms.insert((key, q.input.as_str(), asked_shape(&q)));
            }
        }
        assert!(
            distinct.len() >= 80,
            "{key}: only {} distinct",
            distinct.len()
        );
    }
    assert!(
        verified_lines > 3000,
        "only {verified_lines} explanation lines checked"
    );
    for want in [
        ("powers_exponent_rules", "integer", "9^?"),
        ("powers_exponent_rules", "fraction", "?"),
        ("powers_exponent_rules", "choice", "?"),
        ("log_basics", "fraction", "?"),
        ("log_basics", "integer", "log₂ ?"),
        ("log_basics", "fraction", "sum ?"),
        ("log_basics", "fraction", "diff ?"),
        ("log_basics", "choice", "?"),
        ("exponential_equations", "fraction", "x = ?"),
        ("exponential_equations", "choice", "x = ?"),
        ("growth_decay", "integer", "N(9) = ?"),
        ("growth_decay", "integer", "m(9) = ?"),
        ("growth_decay", "integer", "A(9) = ?"),
        ("growth_decay", "integer", "V(9) = ?"),
        ("growth_decay", "decimal", "A(9) = ?"),
        ("growth_decay", "decimal", "m(9) = ?"),
        ("growth_decay", "choice", "m(9) = ?"),
        ("growth_decay", "integer", "?%"),
        ("growth_decay", "integer", "t = ?"),
        ("series_sums", "integer", "S(9) = ?"),
        ("series_sums", "integer", "written"),
        ("series_sums", "fraction", "S(∞) = ?"),
        ("series_sums", "choice", "S(∞) = ?"),
    ] {
        let found = forms.iter().any(|(k, i, s)| {
            let (pre, end) = match want.2.split_once(' ') {
                Some((p @ ("sum" | "diff"), e)) => (p, e),
                _ => ("", want.2),
            };
            *k == want.0 && *i == want.1 && s.starts_with(pre) && s.ends_with(end)
        });
        assert!(found, "{want:?} never generated");
    }
}

#[test]
fn every_question_shape_of_the_contract_is_generated() {
    let mut seen = std::collections::HashSet::new();
    for key in KEYS {
        for seed in 0..200 {
            for q in session(key, seed) {
                let e = &q.expression;
                for (name, hit) in [
                    (
                        "product",
                        e.contains(" × ") && e.ends_with("^?") && !e.starts_with('('),
                    ),
                    ("quotient", e.contains(" ÷ ") && e.ends_with("^?")),
                    (
                        "power",
                        e.starts_with('(') && e.ends_with("^?") && !e.contains(" × "),
                    ),
                    (
                        "combo",
                        e.starts_with('(') && e.contains(" × ") && e.ends_with("^?"),
                    ),
                    (
                        "negative",
                        e.contains("^(−") && e.ends_with(" = ?") && key == "powers_exponent_rules",
                    ),
                    (
                        "fractional",
                        e.contains('/')
                            && e.contains("^(")
                            && key == "powers_exponent_rules"
                            && !e.starts_with('('),
                    ),
                    ("log fraction", e.starts_with("log") && e.contains("(1/")),
                    (
                        "log power",
                        e.contains("^") && e.starts_with("log") && key == "log_basics",
                    ),
                    (
                        "change of base",
                        q.choices
                            .as_ref()
                            .is_some_and(|c| c.iter().any(|x| x.starts_with("ln"))),
                    ),
                    (
                        "same base",
                        key == "exponential_equations"
                            && ["4^", "9^", "27^", "8^"].iter().any(|b| e.starts_with(b))
                            && !e.contains("^("),
                    ),
                    ("shift", e.contains("^(x ")),
                    (
                        "both",
                        e.matches('^').count() == 2 && key == "exponential_equations",
                    ),
                    (
                        "log eq",
                        e.starts_with("log") && e.contains("x = ?") && !e.contains('('),
                    ),
                    ("log eq shift", e.starts_with("log") && e.contains("(x")),
                    (
                        "exact log choice",
                        q.choices
                            .as_ref()
                            .is_some_and(|c| c.iter().any(|x| x.starts_with("log"))),
                    ),
                    (
                        "geometric",
                        key == "series_sums" && e.contains("S(") && !e.contains("∞") && {
                            let t = ints(e.split(", …").next().unwrap());
                            t[1] - t[0] != t[2] - t[1]
                        },
                    ),
                ] {
                    if hit {
                        seen.insert(name);
                    }
                }
            }
        }
    }
    for n in [
        "product",
        "quotient",
        "power",
        "combo",
        "negative",
        "fractional",
        "log fraction",
        "log power",
        "change of base",
        "same base",
        "shift",
        "both",
        "log eq",
        "log eq shift",
        "exact log choice",
        "geometric",
    ] {
        assert!(seen.contains(n), "{n} never generated");
    }
}

#[test]
fn growth_figures_draw_the_curve_but_no_answer() {
    let mut graphs = 0;
    for seed in 0..150 {
        for q in session("growth_decay", seed) {
            let exact_value = !q.expression.ends_with("?%")
                && !q.expression.ends_with("t = ?")
                && !q.prompt.en.contains("Round");
            match &q.figure {
                Some(Figure::Graph {
                    x_range,
                    y_range,
                    y_step,
                    points,
                    curves,
                    ..
                }) => {
                    assert!(exact_value, "{q:?}");
                    graphs += 1;
                    assert_eq!(x_range[0], 0);
                    assert_eq!(y_range[0], 0);
                    assert!(y_range[1] / y_step <= 10 && y_range[1] % y_step == 0);
                    assert_eq!(points.len(), 1);
                    assert!(points[0].label.is_none() && points[0].x == 0.0);
                    assert_eq!(curves.len(), 1);
                    let c = &curves[0].points;
                    assert!(c.len() >= 2 && c.len() <= 81);
                    assert_eq!(c[0][1], points[0].y);
                    for w in c.windows(2) {
                        assert!(w[1][0] > w[0][0]);
                    }
                    for p in c {
                        assert!(
                            p[0] <= x_range[1] as f64 && p[1] >= 0.0 && p[1] <= y_range[1] as f64
                        );
                    }
                    // The asked value is never a drawn point.
                    let a: f64 = value(&q.answer).unwrap();
                    assert!(points.iter().all(|p| p.y != a));
                }
                Some(other) => panic!("unexpected figure {other:?}"),
                None => assert!(!exact_value, "{q:?}"),
            }
        }
    }
    assert!(graphs > 100, "{graphs}");
    for key in [
        "powers_exponent_rules",
        "log_basics",
        "exponential_equations",
        "series_sums",
    ] {
        for seed in 0..30 {
            assert!(
                session(key, seed).iter().all(|q| q.figure.is_none()),
                "{key}"
            );
        }
    }
}

#[test]
fn explanations_bracket_negatives_and_galician_contracts() {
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
    for key in KEYS {
        for seed in 0..150 {
            for q in session(key, seed) {
                let e = q.explanation.as_ref().unwrap();
                for t in e.all() {
                    for op in ["+ −", "− −", "× −", "÷ −"] {
                        assert!(!t.contains(op), "{key}: {} → {t}", q.expression);
                    }
                    // No dropped zero terms: no `+ )` or a bare `= +`.
                    assert!(!t.contains("+ )") && !t.contains("= +"), "{t}");
                }
                let gl = format!(" {} ", q.prompt.gl);
                for b in bad_gl {
                    assert!(!gl.contains(b), "{key}: {gl}");
                }
            }
        }
    }
}

#[test]
fn prompts_write_decimals_per_locale() {
    let re_dot = |s: &str| {
        let c: Vec<char> = s.chars().collect();
        c.windows(3)
            .any(|w| w[0].is_ascii_digit() && w[1] == '.' && w[2].is_ascii_digit())
    };
    let mut decimals = 0;
    for seed in 0..100 {
        let mut rng = StdRng::seed_from_u64(seed);
        for i in 0..10 {
            let q = super::generate_at("growth_decay", &mut rng, i, 10).unwrap();
            for t in [&q.prompt.es, &q.prompt.eu, &q.prompt.ca, &q.prompt.gl] {
                assert!(!re_dot(t), "{t}");
            }
            decimals += q.expression.contains('.') as i32;
        }
    }
    assert!(decimals > 0);
}

#[test]
fn independent_solver_reads_the_documented_examples() {
    let base = session("powers_exponent_rules", 0)[0].clone();
    let q = |e: &str, en: &str| Question {
        expression: e.into(),
        prompt: crate::l10n::L10n::same(en),
        figure: None,
        ..base.clone()
    };
    let r = |k: &str, q: &Question, a: &str| assert!(is_right(&solve(k, q), a), "{k}: {a}");
    let w = |k: &str, q: &Question, a: &str| assert!(!is_right(&solve(k, q), a), "{k}: {a}");
    let p = "powers_exponent_rules";
    r(p, &q("2^3 × 2^4 = 2^?", ""), "7");
    w(p, &q("2^3 × 2^4 = 2^?", ""), "12");
    r(p, &q("5^8 ÷ 5^2 = 5^?", ""), "6");
    r(p, &q("(3^2)^3 = 3^?", ""), "6");
    r(p, &q("(a^2)^3 × a^(−4) = a^?", ""), "2");
    r(p, &q("a^3 × a^(−5) = a^?", ""), "-2");
    r(p, &q("2^(−3) = ?", ""), "1/8");
    w(p, &q("2^(−3) = ?", ""), "-8");
    r(p, &q("(2/3)^(−2) = ?", ""), "9/4");
    r(p, &q("27^(2/3) = ?", ""), "9");
    r(p, &q("16^(−3/4) = ?", ""), "1/8");
    let l = "log_basics";
    r(l, &q("log₂ 8 = ?", ""), "3");
    r(l, &q("log₁₀ 1000 = ?", ""), "3");
    r(l, &q("log₂ (1/8) = ?", ""), "-3");
    r(l, &q("log₉ 3 = ?", ""), "1/2");
    r(l, &q("log₃ (9^4) = ?", ""), "8");
    r(l, &q("log₂ 4 + log₂ 8 = log₂ ?", ""), "32");
    w(l, &q("log₂ 4 + log₂ 8 = log₂ ?", ""), "12");
    r(l, &q("log₂ 40 − log₂ 5 = log₂ ?", ""), "8");
    r(l, &q("log₆ 4 + log₆ 9 = ?", ""), "2");
    r(l, &q("log₈ 32 = ?", ""), "5/3");
    r(
        l,
        &q("log₂ 7 = ?", "Which expression is equal to log₂ 7?"),
        "ln 7 ÷ ln 2",
    );
    w(
        l,
        &q("log₂ 7 = ?", "Which expression is equal to log₂ 7?"),
        "ln 2 ÷ ln 7",
    );
    let x = "exponential_equations";
    r(x, &q("2^x = 32 → x = ?", ""), "5");
    r(x, &q("4^x = 8 → x = ?", ""), "3/2");
    r(x, &q("9^x = 1/27 → x = ?", ""), "-3/2");
    r(x, &q("2^(x + 1) = 16 → x = ?", ""), "3");
    r(x, &q("log₂ x = 5 → x = ?", ""), "32");
    r(x, &q("log₃ x = −2 → x = ?", ""), "1/9");
    r(x, &q("8^x = 4^(x + 1) → x = ?", ""), "2");
    r(x, &q("log₂ (x − 1) = 3 → x = ?", ""), "9");
    r(x, &q("3^x = 7 → x = ?", ""), "log₃ 7");
    w(x, &q("3^x = 7 → x = ?", ""), "log₇ 3");
    let g = "growth_decay";
    r(g, &q("N(t) = 300 × 2^t → N(4) = ?", ""), "4800");
    r(g, &q("m(t) = 640 × (1/2)^t → m(3) = ?", ""), "80");
    r(g, &q("A(t) = 2000 × 1.1^t → A(2) = ?", ""), "2420");
    r(
        g,
        &q("m(t) = 200 × 0.9^t → m(5) = ?", "Round to 1 decimal place."),
        "118.1",
    );
    w(
        g,
        &q("m(t) = 200 × 0.9^t → m(5) = ?", "Round to 1 decimal place."),
        "118.2",
    );
    r(g, &q("A(t) = 500 × 1.08^t → ?%", ""), "8");
    r(g, &q("A(t) = 500 × 0.85^t → ?%", ""), "15");
    r(g, &q("N(t) = 300 × 2^t, N(t) = 4800 → t = ?", ""), "4");
    let s = "series_sums";
    r(s, &q("3, 7, 11, … → S(10) = ?", ""), "210");
    r(s, &q("20, 17, 14, … → S(12) = ?", ""), "42");
    r(s, &q("5 + 8 + 11 + … + 50 = ?", ""), "440");
    r(s, &q("2, 6, 18, … → S(5) = ?", ""), "242");
    r(s, &q("8, 4, 2, … → S(∞) = ?", ""), "16");
    r(s, &q("9, −3, 1, … → S(∞) = ?", ""), "27/4");
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): world 14
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_world_14_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_14_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashMap::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..80 {
            for q in session(key, 4000 + seed) {
                let shape = (q.kind.as_str(), q.input.as_str(), asked_shape(&q));
                let k = per_kind.entry(q.kind.as_str()).or_insert(0);
                let n = seen.entry(shape).or_insert(0);
                *n += 1;
                if *n > 4 || *k >= 25 {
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
                if let Some(t) = &q.tolerance {
                    m.insert("tolerance".into(), json!(t));
                }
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

/// Every number a figure carries, for "the answer is nowhere in it".
fn figure_numbers(f: &Figure) -> Vec<f64> {
    let Figure::Graph {
        x_range,
        y_range,
        x_step,
        y_step,
        points,
        curves,
        ..
    } = f
    else {
        panic!("not a graph")
    };
    let mut v: Vec<f64> = x_range.iter().chain(y_range).map(|n| *n as f64).collect();
    v.extend([*x_step as f64, *y_step as f64]);
    for p in points {
        v.extend([p.x, p.y]);
    }
    for c in curves {
        for p in &c.points {
            v.extend([p[0], p[1]]);
        }
    }
    v
}

#[test]
fn growth_curve_stops_before_the_asked_time_and_hides_the_answer() {
    let mut graphs = 0;
    for seed in 0..300 {
        for q in session("growth_decay", seed) {
            let Some(fig) = &q.figure else { continue };
            graphs += 1;
            let k: f64 = q
                .expression
                .rsplit_once(" → ")
                .and_then(|(_, r)| r.split(['(', ')']).nth(1))
                .unwrap()
                .parse()
                .unwrap();
            let ans = value(&q.answer).unwrap();
            let Figure::Graph {
                x_range,
                y_range,
                y_step,
                curves,
                ..
            } = fig
            else {
                panic!()
            };
            // The window ends before the asked time.
            assert!((x_range[1] as f64) <= k - 1.0, "{}", q.expression);
            for c in curves {
                for p in &c.points {
                    assert!(p[0] < k - 0.5, "{}: {p:?}", q.expression);
                }
            }
            for n in figure_numbers(fig) {
                assert!((n - ans).abs() > 1e-9, "{}: {n}", q.expression);
            }
            // No y tick is the answer, and the window top does not bracket it closely.
            let top = y_range[1] as f64;
            assert!(ans > top * 1.3 || ans < top * 0.75, "{}", q.expression);
            if ans <= top {
                assert!(
                    (ans / *y_step as f64).fract().abs() > 1e-6,
                    "{}",
                    q.expression
                );
            }
        }
    }
    assert!(graphs > 200, "{graphs}");
    // Without a curve before k there is only the start point.
    for k in [1, 2] {
        let Figure::Graph { curves, points, .. } = super::world14::question_graph(300, (2, 1), k)
        else {
            panic!()
        };
        assert_eq!(points.len(), 1);
        assert_eq!(curves.len(), usize::from(k >= 2));
    }
    // A lesson may still show the full curve.
    let Figure::Graph {
        curves, x_range, ..
    } = super::world14::curve_graph(300, (2, 1), 4)
    else {
        panic!()
    };
    assert!(curves[0].points.last().unwrap()[0] >= (x_range[1] - 1) as f64);
}

#[test]
fn rate_explanations_write_percent_like_the_prompts() {
    let mut seen = 0;
    for seed in 0..100 {
        for q in session("growth_decay", seed) {
            if !q.expression.ends_with("?%") {
                continue;
            }
            seen += 1;
            let p = &q.answer;
            let e = q.explanation.as_ref().unwrap();
            assert!(e.en.ends_with(&format!("{p}%")), "{}", e.en);
            assert!(e.eu.ends_with(&format!("% {p}")), "{}", e.eu);
            for t in [&e.es, &e.ca, &e.gl] {
                assert!(t.ends_with(&format!("{p} %")), "{t}");
            }
        }
    }
    assert!(seen > 20);
}
