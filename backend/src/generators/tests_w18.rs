//! World 18 (cycle 48): every generated answer checked numerically, independently of the
//! generators and of `diagnosis::functions`: the function the client receives is evaluated near
//! the point, far away, or integrated, and the drawn curves are compared with the formulas. No
//! other choice may fit the prompt.

use super::{generate, Kind, Question};
use crate::diagnosis::functions::KEYS;
use crate::figure::{Figure, LineKind};
use crate::testmath::{close, fval, simpson};
use rand::{rngs::StdRng, SeedableRng};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

fn num(s: &str) -> Option<f64> {
    crate::testmath::item_value(s)
}

/// The function written as `s`; NaN where it is not defined. (The four choices of a question ask
/// for the same values: they are kept until another function comes.)
fn func(s: &str) -> impl Fn(f64) -> f64 + '_ {
    thread_local! {
        static KNOWN: RefCell<(String, HashMap<u64, f64>)> = Default::default();
    }
    move |x| {
        KNOWN.with_borrow_mut(|(of, values)| {
            if of != s {
                *of = s.to_string();
                values.clear();
            }
            let new = || fval(s, Some(x)).unwrap_or(f64::NAN);
            *values.entry(x.to_bits()).or_insert_with(new)
        })
    }
}

/// Does `x` meet the conditions `x ≥ −2, x ≠ 1`, `−1 < x < 3`?
fn meets(s: &str, x: f64) -> bool {
    if s == "all_reals" {
        return true;
    }
    s.split(", ").all(|c| {
        let w: Vec<&str> = c.split(' ').collect();
        let val = |t: &str| if t == "x" { x } else { num(t).unwrap() };
        w.windows(3).step_by(2).all(|t| {
            let (a, b) = (val(t[0]), val(t[2]));
            match t[1] {
                ">" => a > b,
                "<" => a < b,
                "≥" => a >= b,
                "≤" => a <= b,
                "≠" => a != b,
                op => panic!("{op} in {s}"),
            }
        })
    })
}

/// −12 to 12 by quarters (every number that matters is smaller).
fn grid() -> impl Iterator<Item = f64> {
    (-48..=48).map(|k| k as f64 / 4.0)
}

fn wholes() -> impl Iterator<Item = f64> {
    (-30..=30).map(f64::from)
}

fn set(s: &str) -> Vec<f64> {
    let s = s.trim_matches(['{', '}']);
    s.split(", ").map(|x| num(x).unwrap()).collect()
}

/// Slope and curvature by differences.
fn slope(f: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-3;
    let v = (f(x + h) - f(x - h)) / (2.0 * h);
    if v.abs() < 1e-4 {
        0.0
    } else {
        v
    }
}

fn bend(f: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-2;
    let v = (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h);
    if v.abs() < 1e-3 {
        0.0
    } else {
        v
    }
}

fn sign(v: f64) -> i32 {
    if v == 0.0 {
        0
    } else {
        v.signum() as i32
    }
}

/// Where `g` changes its sign, among the quarters.
fn changes(g: &dyn Fn(f64) -> f64) -> Vec<f64> {
    grid()
        .filter(|x| sign(g(x - 0.01)) * sign(g(x + 0.01)) < 0)
        .collect()
}

/// Whole x where the function blows up.
fn poles(f: &dyn Fn(f64) -> f64) -> Vec<f64> {
    wholes().filter(|a| f(a + 1e-7).abs() > 1e4).collect()
}

/// The function a graph draws, as points; checks that the drawing is well made.
fn drawn(fig: &Figure) -> Vec<[f64; 2]> {
    let Figure::Graph {
        poly,
        curves,
        lines,
        x_range,
        y_range,
        points,
        ..
    } = fig
    else {
        panic!("not a graph")
    };
    for p in points {
        assert!((x_range[0] as f64..=x_range[1] as f64).contains(&p.x));
        assert!((y_range[0] as f64..=y_range[1] as f64).contains(&p.y));
    }
    if let Some(cs) = poly {
        assert!(curves.is_empty() && lines.is_empty());
        let at = |x: f64| cs.iter().rev().fold(0.0, |v, c| v * x + c);
        for p in points {
            assert!(close(at(p.x), p.y, 1e-9), "dot off the curve");
        }
        return (-20..=20)
            .map(|k| k as f64 / 4.0)
            .map(|x| [x, at(x)])
            .collect();
    }
    // Two branches, one on each side of the vertical asymptote and never across it.
    let v = lines.iter().find(|l| l.kind == LineKind::Vertical).unwrap();
    assert_eq!(v.label, format!("x = {}", crate::diagnosis::n(v.at)));
    let other = lines.iter().find(|l| l.kind != LineKind::Vertical).unwrap();
    assert!(other.label.starts_with("y = "));
    let end = func(&other.label[4..]);
    let m = other.slope.unwrap_or(0) as f64;
    assert!(close(end(2.0), m * 2.0 + other.at as f64, 1e-9));
    assert_eq!((lines.len(), curves.len()), (2, 2));
    let a = v.at as f64;
    assert!(curves[0].points.iter().all(|p| p[0] < a));
    assert!(curves[1].points.iter().all(|p| p[0] > a));
    for c in curves {
        assert!(c.points.len() <= 100);
        assert!(c.points.windows(2).all(|w| w[0][0] < w[1][0]));
        // The end near the asymptote leaves the window, the other one reaches its edge.
        let out = |y: f64| y < y_range[0] as f64 || y > y_range[1] as f64;
        let (first, last) = (c.points[0], c.points[c.points.len() - 1]);
        let (near, far) = if first[0] < a {
            (last, first)
        } else {
            (first, last)
        };
        assert!(out(near[1]), "{near:?}");
        assert!(far[0] == x_range[0] as f64 || far[0] == x_range[1] as f64);
    }
    curves.iter().flat_map(|c| c.points.clone()).collect()
}

/// Is the drawing the graph of `f`?
fn same_graph(fig: &Figure, f: &dyn Fn(f64) -> f64) -> bool {
    // (Points are rounded: near the asymptote a hair in x is much in y.)
    drawn(fig).iter().all(|p| {
        let tol = 0.01 + 0.002 * p[1] * p[1];
        (f(p[0]) - p[1]).abs() < tol
    })
}

/// The polynomial of a drawing.
fn poly_of(fig: &Figure) -> impl Fn(f64) -> f64 + '_ {
    let Figure::Graph { poly: Some(cs), .. } = fig else {
        panic!("no polynomial")
    };
    move |x| cs.iter().rev().fold(0.0, |v, c| v * x + c)
}

/// Is a statement (`max:2`, `falls:−1 < x < 3`…) true of f?
fn is_true(s: &str, f: &dyn Fn(f64) -> f64) -> bool {
    let (kind, arg) = s.split_once(':').unwrap();
    let v = || num(arg).unwrap();
    let all = |g: &dyn Fn(f64) -> bool| {
        grid()
            .filter(|x| meets(arg, *x) && meets(arg, x - 0.1) && meets(arg, x + 0.1))
            .all(g)
    };
    match kind {
        "max" => slope(f, v()) == 0.0 && bend(f, v()) < 0.0,
        "min" => slope(f, v()) == 0.0 && bend(f, v()) > 0.0,
        "inflection" => bend(f, v()) == 0.0 && bend(f, v() + 0.5) * bend(f, v() - 0.5) < 0.0,
        "grows" => all(&|x| slope(f, x) > 0.0),
        "falls" => all(&|x| slope(f, x) < 0.0),
        "up" => all(&|x| bend(f, x) > 0.0),
        "down" => all(&|x| bend(f, x) < 0.0),
        "vertical" => poles(f).contains(&v()),
        "horizontal" => (f(1e6) - v()).abs() < 1e-3,
        "cuts_x" => f(v()).abs() < 1e-9,
        "cuts_y" => (f(0.0) - v()).abs() < 1e-9,
        _ => panic!("{s}"),
    }
}

/// Is `s` a right answer? Everything is read from what the client receives.
fn right(key: &str, q: &Question, s: &str) -> bool {
    let (e, p) = (q.expression.as_str(), q.prompt.en.as_str());
    let has = |t: &str| p.contains(t);
    let v = num(s);
    let is = |x: f64| v.is_some_and(|v| close(v, x, 1e-9));
    if key == "limits_infinity" {
        let (to, body) = e
            .strip_prefix("lim x→")
            .unwrap()
            .strip_suffix(" = ?")
            .unwrap()
            .split_once(' ')
            .unwrap();
        let f = func(body);
        let y = match to {
            "+∞" => f(1e6),
            "−∞" => f(-1e6),
            _ => {
                let side = if to.ends_with('⁺') { 1e-6 } else { -1e-6 };
                assert!(has(if side > 0.0 {
                    "from the right"
                } else {
                    "from the left"
                }));
                f(num(to.trim_end_matches(['⁺', '⁻'])).unwrap() + side)
            }
        };
        return match s {
            "+∞" => y > 1e5,
            "−∞" => y < -1e5,
            _ => (y - v.unwrap()).abs() < 1e-3,
        };
    }
    if key == "area_between_curves" {
        let e = e.strip_suffix(" → A = ?").unwrap_or(e);
        let (a, b) = e.split_once(", ").unwrap();
        let (f, g) = (func(&a[4..]), func(&b[4..]));
        let cuts: Vec<f64> = wholes().filter(|x| (f(*x) - g(*x)).abs() < 1e-9).collect();
        let (lo, hi) = (cuts[0], cuts[cuts.len() - 1]);
        if has("Between which") {
            return s == format!("{} ≤ x ≤ {}", int(lo), int(hi));
        }
        if has("Which integral") {
            let (lim, body) = s.strip_prefix("∫_").unwrap().split_once(" (").unwrap();
            let (a, b) = lim.split_once('^').unwrap();
            let h = func(body.strip_suffix(") dx").unwrap());
            let inside = grid().filter(|x| *x > lo && *x < hi);
            return num(a) == Some(lo)
                && num(b) == Some(hi)
                && inside
                    .into_iter()
                    .all(|x| close(h(x), (f(x) - g(x)).abs(), 1e-9));
        }
        let gap = |x: f64| (f(x) - g(x)).abs();
        let area: f64 = cuts.windows(2).map(|w| simpson(&gap, w[0], w[1])).sum();
        return v.is_some_and(|v| close(v, area, 1e-6));
    }
    let (given, _) = e.split_once(" → ").unwrap_or((e, ""));
    if has("Which function") {
        return same_graph(q.figure.as_ref().unwrap(), &func(s));
    }
    // Without a formula, the function is the one drawn.
    let poly;
    let text;
    let (given, at) = match given.split_once(", x = ") {
        Some((g, a)) => (g, num(a)),
        None => (given, None),
    };
    let (order, f): (usize, &dyn Fn(f64) -> f64) = if given == "y = f(x)" {
        let fig = q.figure.as_ref().unwrap();
        if let Figure::Graph { poly: None, .. } = fig {
            // Asymptotes and cuts, read from the branches themselves.
            let pts = drawn(fig);
            let y = |x: f64| {
                let near = |a: &&[f64; 2]| (a[0] - x).abs();
                let mut v: Vec<&[f64; 2]> = pts.iter().collect();
                v.sort_by(|a, b| near(a).total_cmp(&near(b)));
                let (a, b) = (v[0], v[1]);
                a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
            };
            let Figure::Graph { lines, .. } = fig else {
                unreachable!()
            };
            let (kind, arg) = s.split_once(':').unwrap();
            let arg = num(arg).unwrap();
            return match kind {
                "vertical" => lines[0].at as f64 == arg,
                "horizontal" => lines[1].slope.is_none() && lines[1].at as f64 == arg,
                "cuts_x" => arg != lines[0].at as f64 && y(arg).abs() < 0.06,
                "cuts_y" => (y(0.0) - arg).abs() < 0.06,
                _ => panic!("{s}"),
            };
        }
        poly = poly_of(fig);
        (0, &poly)
    } else {
        let (name, body) = given.split_once(" = ").unwrap();
        text = func(body);
        (
            ["f(x)", "f′(x)", "f″(x)"]
                .iter()
                .position(|n| *n == name)
                .unwrap(),
            &text,
        )
    };
    let sl = |x: f64| slope(f, x);
    let be = |x: f64| bend(f, x);
    // The quarters where a condition holds are exactly those of the interval.
    let whole = |g: &dyn Fn(f64) -> f64, up: bool| {
        grid()
            .filter(|x| g(*x) != 0.0)
            .all(|x| meets(s, x) == ((g(x) > 0.0) == up))
    };
    if has("statement") {
        return is_true(s, f);
    }
    if has("Which graph") {
        let Some(Figure::Graphs { graphs }) = &q.figure else {
            panic!("no graphs")
        };
        assert_eq!(graphs.len(), 4);
        let k = "abcd".find(s.strip_prefix("graph_").unwrap()).unwrap();
        return same_graph(&graphs[k], f);
    }
    if has("not in the domain") {
        let bad: Vec<f64> = wholes().filter(|x| f(*x).is_nan()).collect();
        return if has("Which values") {
            set(s) == bad
        } else {
            bad.len() == 1 && is(bad[0])
        };
    }
    if has("What is the domain") {
        return grid().all(|x| meets(s, x) == !f(x).is_nan());
    }
    if has("cut the x-axis") {
        let zeros: Vec<f64> = wholes().filter(|x| f(*x).abs() < 1e-9).collect();
        return if has("which values") {
            set(s) == zeros
        } else {
            zeros.len() == 1 && is(zeros[0])
        };
    }
    if has("cut the y-axis") {
        return is(f(0.0));
    }
    if has("vertical asymptote") {
        let v = poles(f);
        return v.len() == 1 && is(v[0]);
    }
    if has("horizontal asymptote") {
        return [1e6, -1e6]
            .iter()
            .all(|x| (f(*x) - v.unwrap()).abs() < 1e-3);
    }
    if has("oblique asymptote") {
        let l = func(&s[4..]);
        return [1e5, -1e5].iter().all(|x| (f(*x) - l(*x)).abs() < 1e-2);
    }
    if has("all the asymptotes") {
        let (mut xs, mut ys) = (vec![], vec![]);
        for part in s.split(", ") {
            let list = if part.starts_with('x') {
                &mut xs
            } else {
                &mut ys
            };
            list.push(num(&part[4..]).unwrap());
        }
        return xs == poles(f) && ys.len() == 1 && (f(1e6) - ys[0]).abs() < 1e-3;
    }
    if has("growing or falling") {
        let (d, b) = (sl(at.unwrap()), be(at.unwrap()));
        return s
            == match (sign(d), sign(b)) {
                (1, _) => "grows",
                (-1, _) => "falls",
                (_, -1) => "maximum",
                _ => "minimum",
            };
    }
    if has("interval where f") {
        return whole(&sl, has("grows"));
    }
    if has("interval where the graph opens") {
        return whole(&be, has("upwards"));
    }
    if has("does f have a maximum") || has("does f have a minimum") {
        assert_eq!(order, 1);
        let up = if has("maximum") { 1.0 } else { -1.0 };
        let hits: Vec<f64> = changes(f)
            .into_iter()
            .filter(|x| f(x - 0.1) * up > 0.0)
            .collect();
        return hits.len() == 1 && is(hits[0]);
    }
    if has("y-coordinate") {
        let up = if has("maximum") { 1.0 } else { -1.0 };
        let hits: Vec<f64> = changes(&sl)
            .into_iter()
            .filter(|x| sl(x - 0.1) * up > 0.0)
            .collect();
        return hits.len() == 1 && is(f(hits[0]));
    }
    if has("have an inflection point") {
        assert_eq!(order, 2);
        let c = changes(f);
        return c.len() == 1 && is(c[0]);
    }
    if has("inflection point") {
        let c = changes(&be);
        assert_eq!(c.len(), 1, "{e}");
        if has("At which x") {
            return is(c[0]);
        }
        let (x, y) = s.trim_matches(['(', ')']).split_once(", ").unwrap();
        return num(x) == Some(c[0]) && close(num(y).unwrap(), f(c[0]), 1e-9);
    }
    if has("open at") {
        let a = at.unwrap_or_else(|| {
            let Some(Figure::Graph { points, .. }) = &q.figure else {
                panic!("no point A")
            };
            assert_eq!(points[0].label.as_deref(), Some("A"));
            points[0].x
        });
        return s
            == match sign(be(a)) {
                1 => "opens_up",
                -1 => "opens_down",
                _ => "inflection",
            };
    }
    panic!("{key}: {p}")
}

fn int(v: f64) -> String {
    crate::diagnosis::n(v as i64)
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
fn world_18_answers_are_independently_right() {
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
            let n = if q.prompt.en.contains("open at") {
                3
            } else {
                4
            };
            assert_eq!(ch.len(), n, "{key}: {q:?}");
            let hits = ch.iter().filter(|c| right(key, &q, c)).count();
            assert_eq!(hits, 1, "{key}: {q:?}");
        }
    }
}

/// The drawing never prints the answer of an area question, and shows the shaded region.
#[test]
fn area_drawings_agree_with_the_question() {
    let mut seen = 0;
    for q in plain("area_between_curves", 200) {
        let Some(fig) = &q.figure else {
            assert!(q.prompt.en.contains("Between which"));
            continue;
        };
        let Figure::Graph {
            poly,
            curves,
            areas,
            y_range,
            x_range,
            ..
        } = fig
        else {
            panic!("{q:?}")
        };
        let e = q.expression.split(" → ").next().unwrap();
        let (a, b) = e.split_once(", ").unwrap();
        let (f, g) = (func(&a[4..]), func(&b[4..]));
        let p = poly_of(fig);
        assert!(poly.is_some() && grid().all(|x| close(p(x), f(x), 1e-9)));
        assert_eq!(curves.is_empty(), b == "y = 0");
        for c in curves {
            assert!(
                c.points.iter().all(|p| (g(p[0]) - p[1]).abs() < 0.1),
                "{q:?}"
            );
        }
        for part in areas {
            assert!(x_range[0] as f64 <= part.from && part.to <= x_range[1] as f64);
            // Every corner lies on one of the two graphs.
            for p in &part.points {
                assert!(
                    (f(p[0]) - p[1]).abs().min((g(p[0]) - p[1]).abs()) < 0.15,
                    "{q:?}"
                );
            }
        }
        if let Some(v) = num(&q.answer) {
            assert!(!y_range.iter().any(|y| y.abs() as f64 == v), "{q:?}");
        }
        seen += 1;
    }
    assert!(seen > 1000);
}

/// What a question asks, for the coverage and difficulty tests.
fn kind(q: &Question) -> String {
    let (e, p) = (q.expression.as_str(), q.prompt.en.as_str());
    if q.kind == Kind::Match {
        return "match".into();
    }
    let e = e.split(" → ").next().unwrap();
    if let Some(l) = e.strip_prefix("lim x→") {
        let side = l.contains(['⁺', '⁻']);
        return match (
            side,
            l.contains("/(") || l.contains(")/"),
            q.answer.as_str(),
        ) {
            (true, ..) if l.contains(")^2 ") => "side, square",
            (true, ..) => "side",
            (_, false, _) => "polynomial",
            (_, _, "0") => "zero",
            (_, _, "+∞" | "−∞") => "infinite",
            _ => "equal degrees",
        }
        .into();
    }
    if e.starts_with("y = ") && e != "y = f(x)" {
        return match (
            p.contains("Work out"),
            e.contains("x^3"),
            e.matches("x^2").count(),
        ) {
            (true, true, _) => "two parts",
            (true, _, 2) => "two parabolas",
            (true, ..) if e.ends_with(", y = 0") => "axis",
            (true, ..) => "line",
            _ if p.contains("integral") => "which integral",
            _ => "region",
        }
        .into();
    }
    let what = p.split(" at x = ").next().unwrap();
    let what = if what.starts_with("At x = ") {
        "behaviour"
    } else {
        what
    };
    let more = if e == "y = f(x)" {
        ", drawn"
    } else if e.contains('√') || e.contains("ln(") {
        if e.contains(")/(") {
            ", two conditions"
        } else {
            ", root"
        }
    } else {
        ""
    };
    format!("{what}{more}")
}

/// At least four types per skill, all reachable; the hard ones never start a session.
#[test]
fn every_question_type_is_generated_and_difficulty_grows() {
    let late = [
        "f has only one vertical asymptote. Where is it?",
        "side, square",
        "two parts",
        "two parabolas",
        "What is the domain of f?, two conditions",
    ];
    let early = [
        "axis",
        "region",
        "At which x does the graph cut the x-axis?",
    ];
    for (key, types) in KEYS.iter().zip([9, 7, 7, 9, 7, 4, 6]) {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for s in sessions(key, 300) {
            for (i, q) in s.iter().enumerate() {
                let k = kind(q);
                assert!(!(late.contains(&k.as_str()) && i < 7), "{key}: {k} at {i}");
                assert!(!(early.contains(&k.as_str()) && i > 3), "{key}: {k} at {i}");
                *seen.entry(k).or_default() += 1;
            }
        }
        assert!(seen.values().all(|n| *n >= 20), "{key}: {seen:?}");
        assert_eq!(seen.len(), types, "{key}: {seen:?}");
    }
}

/// No `1x`, `0x`, `+ −3`, `x^1` or empty sides in any text the player reads.
#[test]
fn notation_is_clean_in_every_text() {
    let bad = |t: &str| -> Option<&'static str> {
        for w in [
            "+ −", "− −", "+ 0 ", "x^1 ", "--", "{}", "  ", "+-", "()", ". .", "..", " .",
        ] {
            if t.contains(w) {
                return Some(w);
            }
        }
        let c: Vec<char> = t.chars().collect();
        for i in 0..c.len().saturating_sub(1) {
            let alone = i == 0 || !(c[i - 1].is_ascii_digit() || ".,^_".contains(c[i - 1]));
            if (c[i] == '1' || c[i] == '0') && alone && matches!(c[i + 1], 'x' | '(') {
                return Some("1x");
            }
        }
        t.char_indices()
            .any(|(i, ch)| ch == '-' && t[i + 1..].starts_with(|x: char| x.is_ascii_digit()))
            .then_some("-")
    };
    assert_eq!(bad("−1x + 2"), Some("1x"));
    assert_eq!(bad("10x + 11"), None);
    for key in KEYS {
        for q in sessions(key, 300).into_iter().flatten() {
            let ex = q.explanation.as_ref().unwrap();
            // (Match answers are positions, graphs and words are keys: their labels are read.)
            let ch: Vec<String> = q.choices.clone().unwrap_or_default();
            let labels = super::world18::choice_labels(&ch).unwrap_or_default();
            let shown = ch
                .iter()
                .map(String::as_str)
                .filter(|c| !c.contains([':', '_', '|']));
            let langs = q.prompt.all().into_iter().chain(ex.all());
            let words = labels.iter().flat_map(|l| l.all());
            for t in shown
                .chain([q.expression.as_str()])
                .chain(langs)
                .chain(words)
            {
                assert_eq!(bad(t), None, "{key}: {t:?}");
            }
            for l in [&q.prompt, ex].into_iter().chain(&labels) {
                assert!(!l.ca.contains('\''), "{}", l.ca);
                assert!(l.all().iter().all(|t| !t.trim().is_empty()));
            }
            // "Concave / convex" mean opposite things in different books: never used.
            for l in [&q.prompt, ex] {
                for w in ["conca", "conve", "cóncav", "ganbil", "ahur", "còncav"] {
                    assert!(
                        l.all().iter().all(|t| !t.to_lowercase().contains(w)),
                        "{l:?}"
                    );
                }
            }
            let longest = q.expression.split(", ").map(|p| p.chars().count()).max();
            assert!(longest <= Some(50), "{key}: {}", q.expression);
        }
    }
}

/// Every choice that is a word has a label in the five languages; plain ones keep their text.
#[test]
fn word_choices_have_labels() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let labels = crate::interactive::choice_labels(&s(&["all_reals", "x ≠ 2"])).unwrap();
    assert_eq!(
        (labels[0].es.as_str(), labels[1].eu.as_str()),
        ("Todos los números reales", "x ≠ 2")
    );
    let labels = crate::interactive::choice_labels(&s(&["max:−2", "grows:x > 1"])).unwrap();
    assert_eq!(labels[0].en, "It has a maximum at x = −2");
    assert_eq!(labels[1].eu, "Gorakorra da x > 1 denean");
    assert!(crate::interactive::choice_labels(&s(&["+∞", "0", "3"])).is_none());
    for key in KEYS {
        for q in plain(key, 60) {
            let ch = q.choices.unwrap_or_default();
            let word = |c: &String| c.contains(['_', ':']) && !c.contains('∫') || c == "grows";
            if ch.iter().any(word) {
                let l = crate::interactive::choice_labels(&ch).unwrap();
                assert!(
                    l.iter().zip(&ch).all(|(l, c)| !word(c) || l.en != *c),
                    "{ch:?}"
                );
            }
        }
    }
}

/// The equations inside the explanations hold: each `a = b` without letters is true.
#[test]
fn plain_sums_in_the_explanations_are_true() {
    let mut checked = 0;
    for key in KEYS {
        for q in plain(key, 80) {
            for part in q.explanation.unwrap().en.split([';', ',', ':']) {
                let sides: Vec<&str> = part.trim().trim_end_matches('.').split(" = ").collect();
                for w in sides.windows(2) {
                    if let (Some(a), Some(b)) = (fval(w[0], None), fval(w[1], None)) {
                        assert!(close(a, b, 1e-9), "{key}: {part}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 500, "{checked}");
}

/// Fixture capture for the e2e solver, like `dump_world_17_solver_cases`:
/// `MC_DUMP=/path/file cargo test dump_world_18_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_18_solver_cases() {
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out = String::new();
    for key in KEYS {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for q in sessions(key, 80).into_iter().flatten() {
            let n = seen
                .entry(format!("{} {}", q.kind.as_str(), kind(&q)))
                .or_default();
            *n += 1;
            if *n > 3 {
                continue;
            }
            let (choices, ia) =
                crate::interactive::payload(q.kind.as_str(), q.input.as_str(), q.choices.clone());
            let mut v = serde_json::json!({
                "skill": key, "kind": q.kind.as_str(), "input": q.input.as_str(),
                "expression": q.expression, "prompt": q.prompt, "answer": q.answer,
                "explanation": q.explanation,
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
