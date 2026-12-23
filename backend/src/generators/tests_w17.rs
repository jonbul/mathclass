//! World 17 (cycle 46): every generated answer checked independently of the generators and of
//! `diagnosis::algebra3`, by substituting it into the equations the client receives (with
//! `crate::testmath::fval`), and that no other choice and no other solution fits the prompt; plus
//! the shapes, the notation and the difficulty of the questions.

use super::{generate, Kind, Question};
use crate::diagnosis::algebra3::KEYS;
use crate::figure::Figure;
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};
use std::collections::BTreeMap;

fn num(s: &str) -> Option<f64> {
    s.trim().replace('−', "-").parse().ok()
}

fn at(s: &str, x: f64) -> f64 {
    fval(s, Some(x)).unwrap_or_else(|| panic!("cannot evaluate {s:?}"))
}

/// Left minus right side of an equation in x (not finite where it is not defined).
fn gap(eq: &str, x: f64) -> f64 {
    let (l, r) = eq
        .split_once(" = ")
        .unwrap_or_else(|| panic!("no equation {eq:?}"));
    // (`fval` gives nothing for a division by 0 or the root of a negative number.)
    let side = |t: &str| fval(t, Some(x)).unwrap_or(f64::NAN);
    side(l) - side(r)
}

/// Every real solution between −45 and 45: exact at the quarters, sign changes between them.
fn solutions(eq: &str) -> Vec<f64> {
    thread_local! {
        /// The choices of a question ask for the same equation again.
        static LAST: std::cell::RefCell<(String, Vec<f64>)> = Default::default();
    }
    if let Some(v) = LAST.with_borrow(|l| (l.0 == eq).then(|| l.1.clone())) {
        return v;
    }
    let out = find_solutions(eq);
    LAST.set((eq.to_string(), out.clone()));
    out
}

fn find_solutions(eq: &str) -> Vec<f64> {
    let f = |x: f64| gap(eq, x);
    let xs: Vec<f64> = (-180..=180).map(|k| k as f64 / 4.0).collect();
    let mut out: Vec<f64> = xs.iter().copied().filter(|x| f(*x).abs() < 1e-9).collect();
    for w in xs.windows(2) {
        let (mut lo, mut hi) = (w[0], w[1]);
        let (a, b) = (f(lo), f(hi));
        if !(a.is_finite() && b.is_finite()) || a.abs() < 1e-9 || b.abs() < 1e-9 || a * b > 0.0 {
            continue;
        }
        for _ in 0..60 {
            let m = (lo + hi) / 2.0;
            if f(lo) * f(m) <= 0.0 {
                hi = m;
            } else {
                lo = m;
            }
        }
        // A pole changes sign too, but is never near 0.
        if f(lo).abs() < 1e-6 {
            out.push(lo);
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// Values of x (whole) where a side is not defined.
fn undefined(eq: &str) -> Vec<f64> {
    (-30..=30)
        .map(f64::from)
        .filter(|x| !gap(eq, *x).is_finite())
        .collect()
}

/// An expression in x, y, z at a point: `2x − y + 3z`, `xy`, `x^2 − y^2`.
fn many(s: &str, v: [f64; 3]) -> f64 {
    let mut s = s.replace("xy", "x×y");
    for (l, v) in ["y", "z"].iter().zip(&v[1..]) {
        let val = format!("({})", v.to_string().replace('-', "−"));
        s = s.replace(l, &val);
    }
    // A number right before a bracket multiplies it.
    at(&s, v[0])
}

/// `l = r`, `l > r` or `l < r` in x and y as a quadratic form read by trying six points, so that
/// thousands of pairs can be tried.
struct Rel {
    c: [f64; 6],
    sign: std::cmp::Ordering,
}

impl Rel {
    fn new(rel: &str) -> Self {
        use std::cmp::Ordering::*;
        let (l, r, sign) = [(" = ", Equal), (" > ", Greater), (" < ", Less)]
            .into_iter()
            .find_map(|(op, o)| rel.split_once(op).map(|(l, r)| (l, r, o)))
            .unwrap();
        let g = |x: f64, y: f64| many(l, [x, y, 0.0]) - many(r, [x, y, 0.0]);
        let f = g(0.0, 0.0);
        let (xp, xm, yp, ym) = (g(1.0, 0.0), g(-1.0, 0.0), g(0.0, 1.0), g(0.0, -1.0));
        let (a, d) = ((xp + xm) / 2.0 - f, (xp - xm) / 2.0);
        let (b, e) = ((yp + ym) / 2.0 - f, (yp - ym) / 2.0);
        let c = g(1.0, 1.0) - a - b - d - e - f;
        Self {
            c: [a, b, c, d, e, f],
            sign,
        }
    }

    fn holds(&self, x: f64, y: f64) -> bool {
        let [a, b, c, d, e, f] = self.c;
        let v = a * x * x + b * y * y + c * x * y + d * x + e * y + f;
        v.partial_cmp(&0.0) == Some(self.sign)
    }
}

const XS: [f64; 6] = [-3.7, -1.3, 0.6, 1.9, 4.2, 7.1];

/// Two expressions in x are the same function.
fn same(a: &str, b: &str) -> bool {
    XS.iter().all(|x| close(at(a, *x), at(b, *x), 1e-9))
}

/// Coefficients of x, y, z and the right side, read by trying values.
fn row(eq: &str) -> [f64; 4] {
    let (l, r) = eq.split_once(" = ").unwrap();
    let c = many(l, [0.0; 3]);
    [
        many(l, [1.0, 0.0, 0.0]) - c,
        many(l, [0.0, 1.0, 0.0]) - c,
        many(l, [0.0, 0.0, 1.0]) - c,
        num(r).unwrap() - c,
    ]
}

/// Is `s` a right answer? Everything is read from what the client receives.
fn right(key: &str, q: &Question, s: &str) -> bool {
    let e = q.expression.as_str();
    let p = q.prompt.en.as_str();
    let v = num(s);
    let (given, asked) = match e.split_once(" → ") {
        Some((g, a)) => (g, Some(a.strip_suffix(" = ?").unwrap())),
        None => (e, None),
    };
    // The two values an "Which of the two…" prompt names.
    let named = || -> Vec<f64> {
        p.split("x = ")
            .skip(1)
            .map(|t| num(t.split(['.', ',', ' ']).next().unwrap()).unwrap())
            .collect()
    };
    match key {
        "linear_systems_three" => {
            let rows: Vec<[f64; 4]> = given.split(", ").map(row).collect();
            if p.contains("Add the two equations") {
                let got = row(s);
                let gone = p
                    .split("eliminate ")
                    .nth(1)
                    .unwrap()
                    .chars()
                    .next()
                    .unwrap();
                return !s.contains(gone) && (0..4).all(|k| got[k] == rows[0][k] + rows[1][k]);
            }
            let m = |r: usize, k: usize| rows[r][k];
            let det = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
                - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
                + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
            assert!(det != 0.0, "{e}: more than one solution");
            let mut found = Vec::new();
            for x in -12..=12 {
                for y in -12..=12 {
                    // z from the last equation that has it.
                    let r = rows.iter().rev().find(|r| r[2] != 0.0).unwrap();
                    let (x, y) = (f64::from(x), f64::from(y));
                    let z = (r[3] - r[0] * x - r[1] * y) / r[2];
                    if rows
                        .iter()
                        .all(|r| close(r[0] * x + r[1] * y + r[2] * z, r[3], 1e-9))
                    {
                        found.push([x, y, z]);
                    }
                }
            }
            assert_eq!(found.len(), 1, "{e}");
            assert!(found[0].iter().all(|c| c.fract() == 0.0));
            v == Some(many(asked.unwrap(), found[0]))
        }
        "ruffini_division" => {
            if let Some(poly) = e.strip_prefix("P(x) = ") {
                return at(poly, v.unwrap()).abs() < 1e-9;
            }
            let (dividend, d) = e.split_once(" ÷ ").unwrap();
            let a = -at(d, 0.0);
            if p.contains("value of k") {
                let k = format!("({s})").replace('-', "−");
                let with = dividend.replace("kx", &format!("{k}×x")).replace('k', &k);
                return at(&with, a).abs() < 1e-9;
            }
            if p.contains("on the left") {
                return v == Some(a);
            }
            if p.contains("quotient") {
                let r = at(dividend, a);
                return XS
                    .iter()
                    .all(|x| close(at(dividend, *x), at(d, *x) * at(s, *x) + r, 1e-9));
            }
            if p.contains("“?”") {
                let Some(Figure::Ruffini { root, rows }) = &q.figure else {
                    panic!("no table: {q:?}");
                };
                assert_eq!(f64::from(*root as i32), a);
                return table_right(dividend, a, rows, v.unwrap());
            }
            v == Some(at(dividend, a))
        }
        "nonlinear_systems" => {
            let rels: Vec<&str> = given.split(", ").collect();
            if p.contains("Which equation in x") {
                let line = rels[0].strip_prefix("y = ").unwrap();
                let (l, r) = rels[1].split_once(" = ").unwrap();
                let left = s.strip_suffix(" = 0").unwrap();
                // The same equation, maybe with all its signs changed.
                let ok = |sign: f64| {
                    XS.iter().all(|x| {
                        let w = [*x, at(line, *x), 0.0];
                        close(many(l, w) - many(r, w), sign * at(left, *x), 1e-9)
                    })
                };
                return ok(1.0) || ok(-1.0);
            }
            if p.contains("How many") {
                let y = |k: usize| rels[k].strip_prefix("y = ").unwrap();
                let eq = format!("{} = {}", y(1), y(0));
                // Touching at one point: the vertex of the difference, maybe between quarters.
                let n = solutions(&eq).len();
                return v == Some(n as f64);
            }
            let rels: Vec<Rel> = rels.iter().map(|r| Rel::new(r)).collect();
            let mut found = Vec::new();
            for x in -20..=20 {
                for y in -40..=40 {
                    let (x, y) = (f64::from(x), f64::from(y));
                    if rels.iter().all(|r| r.holds(x, y)) {
                        found.push([x, y, 0.0]);
                    }
                }
            }
            assert_eq!(found.len(), 1, "{e}: {found:?}");
            v == Some(many(asked.unwrap(), found[0]))
        }
        _ => {
            if p.contains("Which equation do you get") {
                if key == "biquadratic_equations" {
                    let back = s.replace('t', "(x^2)");
                    let (l, _) = back.split_once(" = ").unwrap();
                    let (orig, _) = e.split_once(" = ").unwrap();
                    return same(l, orig);
                }
                let ((l, r), (sl, sr)) =
                    (e.split_once(" = ").unwrap(), s.split_once(" = ").unwrap());
                let inner = l.strip_prefix('√').unwrap();
                return same(inner, sl) && same(&format!("({r})^2"), sr);
            }
            if p.contains("is a solution. Divide") {
                let (poly, r) = (e.strip_suffix(" = 0").unwrap(), named()[0]);
                assert!(at(poly, r).abs() < 1e-9);
                let left = s.strip_suffix(" = 0").unwrap();
                return XS
                    .iter()
                    .all(|x| close(at(poly, *x), (x - r) * at(left, *x), 1e-9));
            }
            if p.contains("common denominator") {
                let l = e.split_once(" = ").unwrap().0;
                let whole: Vec<&str> = l
                    .split('/')
                    .skip(1)
                    .map(|t| &t[..=t.find(if t.starts_with('(') { ')' } else { 'x' }).unwrap()])
                    .collect();
                assert_eq!(whole.len(), 2, "{e}");
                return XS
                    .iter()
                    .all(|x| close(at(whole[0], *x) * at(whole[1], *x), at(s, *x), 1e-9));
            }
            if p.contains("can x not take") {
                let bad = undefined(e);
                return if p.contains("values") {
                    set(s) == bad
                } else {
                    v.is_some() && bad == vec![v.unwrap()]
                };
            }
            if asked == Some("t") {
                let eq = given.replace("x^2", "x").replace("x^4", "x^2");
                let ts = solutions(&eq);
                assert_eq!(ts.len(), 2, "{e}");
                return v == Some(if p.contains("larger") { ts[1] } else { ts[0] });
            }
            let sols = solutions(e);
            let one = |x: Option<&f64>| v.is_some() && v.unwrap() == *x.unwrap();
            if p.contains("How many") {
                v == Some(sols.len() as f64)
            } else if p.contains("largest") {
                assert!(sols.len() > 1, "{e}");
                one(sols.last())
            } else if p.contains("smallest") {
                one(sols.first())
            } else if p.contains("all its real solutions") {
                set(s) == sols
            } else if p.contains("Which of the two values") {
                let two = named();
                assert_eq!(two.len(), 2, "{p}");
                let no: Vec<&f64> = two.iter().filter(|x| !sols.contains(x)).collect();
                assert_eq!((no.len(), sols.len()), (1, 1), "{e} {p}");
                one(Some(no[0]))
            } else {
                assert!(
                    p == "Solve the equation" && sols.len() == 1,
                    "{e}: {sols:?}"
                );
                one(sols.first())
            }
        }
    }
}

fn set(s: &str) -> Vec<f64> {
    s.trim_matches(['{', '}'])
        .split(", ")
        .map(|x| num(x).unwrap())
        .collect()
}

/// The table filled in with `v` in place of "?" follows the two rules everywhere it is written,
/// and its first row is the dividend.
fn table_right(dividend: &str, a: f64, rows: &[Vec<String>], v: f64) -> bool {
    let cell = |r: usize, k: usize| match rows[r][k].as_str() {
        "" => None,
        "?" => Some(v),
        s => num(s),
    };
    let n = rows[0].len();
    let poly = |x: f64| (0..n).fold(0.0, |acc, k| acc * x + cell(0, k).unwrap());
    assert!(XS.iter().all(|x| close(poly(*x), at(dividend, *x), 1e-9)));
    assert_eq!(rows.iter().flatten().filter(|c| *c == "?").count(), 1);
    assert_eq!((rows[1][0].as_str(), &rows[2][0]), ("", &rows[0][0]));
    (1..n).all(|k| {
        let product = cell(1, k).is_none_or(|p| Some(p) == cell(2, k - 1).map(|s| s * a));
        let sum = cell(2, k).is_none_or(|s| Some(s) == cell(1, k).map(|p| p + cell(0, k).unwrap()));
        product && sum
    })
}

fn sessions(key: &str, seeds: u64) -> Vec<Vec<Question>> {
    (0..seeds)
        .map(|s| generate(key, &mut StdRng::seed_from_u64(s), 10).unwrap())
        .collect()
}

fn plain(key: &str, seeds: u64) -> Vec<Question> {
    sessions(key, seeds)
        .into_iter()
        .flatten()
        .filter(|q| q.kind != Kind::Match)
        .collect()
}

/// Thousands of questions per skill: the stored answer is right, and no other choice is.
#[test]
fn world_17_answers_are_independently_right() {
    for key in KEYS {
        let qs = plain(key, 300);
        assert!(qs.len() >= 2000, "{key}: {}", qs.len());
        for q in qs {
            assert!(right(key, &q, &q.answer), "{key}: {q:?}");
            let Some(ch) = &q.choices else {
                let slip = (num(&q.answer).unwrap() + 1.0).to_string();
                assert!(!right(key, &q, &slip), "{key}: {q:?}");
                continue;
            };
            assert_eq!(ch.len(), 4, "{key}: {q:?}");
            assert_eq!(
                ch.iter().filter(|c| right(key, &q, c)).count(),
                1,
                "{key}: {q:?}"
            );
        }
    }
}

/// What a question asks, for the coverage and difficulty tests.
fn kind(key: &str, q: &Question) -> &'static str {
    let (e, p) = (q.expression.as_str(), q.prompt.en.as_str());
    let has = |s: &str| p.contains(s);
    if q.kind == Kind::Match {
        return "match";
    }
    match key {
        "linear_systems_three" if has("Add the two") => "eliminate",
        "linear_systems_three" if has("sum of the three") => "sum",
        "linear_systems_three" => {
            let rows: Vec<[f64; 4]> = e
                .split(" → ")
                .next()
                .unwrap()
                .split(", ")
                .map(row)
                .collect();
            let zeros = rows.iter().flat_map(|r| &r[..3]).filter(|c| **c == 0.0);
            match (
                zeros.count(),
                rows.iter().any(|r| r[0] == 0.0 && r[1] == 0.0),
            ) {
                (0, _) => "full",
                (3, true) => "triangular",
                (3, false) => "pairs",
                _ => "?",
            }
        }
        "ruffini_division" if has("“?”") => "table",
        "ruffini_division" if has("remainder?") => "remainder",
        "ruffini_division" if has("quotient") => "quotient",
        "ruffini_division" if has("on the left") => "left number",
        "ruffini_division" if has("value of k") => "k",
        "ruffini_division" if has("root of P") => "root",
        "nonlinear_systems" if has("Which equation in x") => "substitute",
        "nonlinear_systems" if has("How many") => "count",
        "nonlinear_systems" if e.contains("y > 0") => "squares",
        "nonlinear_systems" if e.contains("x^2 − y^2") => "difference",
        "nonlinear_systems" if e.contains("x^2 + y^2") => "sum of squares",
        "nonlinear_systems" if e.contains("xy") => "sum and product",
        "nonlinear_systems" => "line and parabola",
        _ if has("Which equation do you get") => "method",
        _ if has("is a solution. Divide") => "equation left",
        _ if has("common denominator") => "common denominator",
        _ if has("values can x not") => "two excluded",
        _ if has("value can x not") => "excluded",
        _ if has("value of t") => "t",
        _ if has("How many") => "count",
        _ if has("all its real") => "set",
        _ if has("Which of the two") => "false one",
        _ if has("largest") || has("smallest") => match (key, e) {
            ("higher_degree_equations", e) if e.contains('(') => "factorised",
            ("higher_degree_equations", e) if e.starts_with("x^4") => "degree 4",
            ("higher_degree_equations", _) => "degree 3",
            ("rational_equations", e) if e.contains("x + ") && e.contains("/(") => "two fractions",
            _ => "one of two",
        },
        "rational_equations" if e.contains("x^2") => "excluded solution",
        "rational_equations" if e.matches('/').count() == 2 => "cross-multiply",
        "rational_equations" => "one fraction",
        _ if e.matches('√').count() == 2 => "two roots",
        _ if e.ends_with('x') || e.split(" = ").nth(1).unwrap().contains('x') => "false solution",
        _ if e.split(" = ").next().unwrap().contains(") ") => "isolate",
        _ => "root = number",
    }
}

#[test]
fn every_question_type_is_generated_and_difficulty_grows() {
    let mut want: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    want.insert(
        "linear_systems_three",
        vec!["triangular", "pairs", "sum", "eliminate", "full"],
    );
    want.insert(
        "ruffini_division",
        vec!["table", "remainder", "quotient", "left number", "k", "root"],
    );
    want.insert(
        "higher_degree_equations",
        vec![
            "match",
            "factorised",
            "degree 3",
            "degree 4",
            "count",
            "equation left",
            "set",
        ],
    );
    want.insert(
        "biquadratic_equations",
        vec!["match", "method", "t", "one of two", "count", "set"],
    );
    want.insert(
        "rational_equations",
        vec![
            "match",
            "excluded",
            "two excluded",
            "common denominator",
            "one fraction",
            "cross-multiply",
            "one of two",
            "two fractions",
            "excluded solution",
            "false one",
        ],
    );
    want.insert(
        "irrational_equations",
        vec![
            "root = number",
            "isolate",
            "two roots",
            "false solution",
            "false one",
            "one of two",
            "count",
            "method",
        ],
    );
    want.insert(
        "nonlinear_systems",
        vec![
            "sum and product",
            "difference",
            "sum of squares",
            "line and parabola",
            "squares",
            "substitute",
            "count",
        ],
    );
    // Kinds that only come later in a session, and the easy ones that only start it.
    let late = [
        "full",
        "k",
        "degree 4",
        "two fractions",
        "excluded solution",
        "squares",
        "false one",
        "two roots",
    ];
    let early = [
        "left number",
        "factorised",
        "excluded",
        "root = number",
        "difference",
    ];
    for key in KEYS {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for s in sessions(key, 300) {
            for (i, q) in s.iter().enumerate() {
                let k = kind(key, q);
                *seen.entry(k).or_default() += 1;
                // (Position 4 is the first of the middle third; a tiny drift is allowed by the
                // session rules only when a pool runs out, which never happens here.)
                assert!(!(late.contains(&k) && i < 4), "{key}: {k} at {i}");
                assert!(!(early.contains(&k) && i > 3), "{key}: {k} at {i}");
            }
        }
        for k in &want[key] {
            assert!(
                seen.get(k).is_some_and(|n| *n >= 20),
                "{key}: {k} in {seen:?}"
            );
        }
        assert_eq!(seen.len(), want[key].len(), "{key}: {seen:?}");
    }
}

/// No `1x`, `0x`, `+ −3`, `− −3`, `x^1` or empty sides in any text the player reads.
#[test]
fn notation_is_clean_in_every_text() {
    let bad = |t: &str| -> Option<&'static str> {
        for w in [
            "+ −", "− −", "+ 0 ", "^1 ", "0x", "0t", "0k", "--", "{}", "  ", "+-",
        ] {
            // (10x and x^10 are fine)
            for (i, _) in t.match_indices(w) {
                let digit = t[..i]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_digit());
                if !(w.starts_with('0') && digit) {
                    return Some(w);
                }
            }
        }
        let c: Vec<char> = t.chars().collect();
        for i in 0..c.len().saturating_sub(1) {
            let before = i.checked_sub(1).map(|j| c[j]);
            let alone = !before.is_some_and(|b| b.is_ascii_digit() || b == '.' || b == ',');
            if c[i] == '1' && alone && matches!(c[i + 1], 'x' | 'y' | 'z' | 't' | 'k' | '(') {
                return Some("1x");
            }
        }
        // ASCII minus before a number.
        t.char_indices()
            .any(|(i, ch)| ch == '-' && t[i + 1..].starts_with(|x: char| x.is_ascii_digit()))
            .then_some("-")
    };
    assert_eq!(bad("x + −3"), Some("+ −"));
    assert_eq!(bad("−1x + 2"), Some("1x"));
    assert_eq!(bad("10x + 11y"), None);
    for key in KEYS {
        for q in sessions(key, 300).into_iter().flatten() {
            let ex = q.explanation.as_ref().unwrap();
            let shown = q.choices.iter().flatten().map(String::as_str);
            let langs = q.prompt.all().into_iter().chain(ex.all());
            // (A known value 0 written into an equation is fine in an explanation.)
            let langs = langs.map(|t| t.replace("+ 0 ", "+ 3 "));
            for t in shown
                .chain([q.expression.as_str()])
                .map(String::from)
                .chain(langs)
            {
                assert_eq!(bad(&t), None, "{key}: {t:?}");
            }
            for l in [&q.prompt, ex] {
                assert!(!l.ca.contains('\''), "{}", l.ca);
                assert!(l.all().iter().all(|t| !t.trim().is_empty()));
                assert!(l.es != l.eu, "{l:?}");
            }
            // Everything on paper stays small, and the line fits a phone (the client stacks
            // systems and breaks long lines at their signs).
            let longest = q
                .expression
                .split([',', '→', '÷'])
                .map(|p| p.trim().chars().count())
                .max()
                .unwrap();
            assert!(longest <= 36, "{key}: {longest} {}", q.expression);
        }
    }
}

/// The equations inside the explanations hold: each `a = b` without letters is true.
#[test]
fn plain_sums_in_the_explanations_are_true() {
    let mut checked = 0;
    for key in KEYS {
        for q in plain(key, 60) {
            for part in q.explanation.unwrap().en.split([';', ',', ':']) {
                let part = part.trim().trim_end_matches('.');
                if part.contains(". ") {
                    continue;
                }
                if let Some((l, r)) = part.split_once(" = ") {
                    if let (Some(a), Some(b)) = (fval(l, None), fval(r, None)) {
                        assert!(close(a, b, 1e-9), "{key}: {part}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 500, "{checked}");
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): questions of
/// every kind as the client receives them, one JSON object per line. Run with
/// `MC_DUMP=/path/file cargo test dump_world_17_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_17_solver_cases() {
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out = String::new();
    for key in KEYS {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for q in sessions(key, 80).into_iter().flatten() {
            let n = seen
                .entry(format!("{} {}", q.kind.as_str(), kind(key, &q)))
                .or_default();
            *n += 1;
            if *n > 3 {
                continue;
            }
            let (choices, ia) =
                crate::interactive::payload(q.kind.as_str(), q.input.as_str(), q.choices.clone());
            let mut v = serde_json::json!({
                "skill": key, "kind": q.kind.as_str(), "input": q.input.as_str(),
                "expression": q.expression, "prompt": {"en": q.prompt.en}, "answer": q.answer,
            });
            if let Some(c) = choices {
                v["choices"] = serde_json::json!(c);
            }
            if let Some(f) = &q.figure {
                v["figure"] = serde_json::to_value(f).unwrap();
            }
            for (k, x) in serde_json::to_value(&ia).unwrap().as_object().unwrap() {
                v[k] = x.clone();
            }
            out.push_str(&v.to_string());
            out.push('\n');
        }
    }
    std::fs::write(path, out).unwrap();
}
