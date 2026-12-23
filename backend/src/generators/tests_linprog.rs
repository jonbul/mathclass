//! Linear programming (cycle 49): every generated answer checked independently of the generators
//! and of `diagnosis::linprog`: inequalities are evaluated point by point, drawings are compared
//! with them over a fine grid, and the best values come from trying every whole point of the
//! region. No other choice may fit the prompt.

use super::{generate, Kind, Question};
use crate::diagnosis::linprog::KEYS;
use crate::figure::Figure;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::BTreeMap;

fn num(s: &str) -> f64 {
    s.replace('−', "-")
        .parse()
        .unwrap_or_else(|_| panic!("number {s:?}"))
}

/// `3x − 2y + 1` at a point.
fn at(s: &str, (x, y): (f64, f64)) -> f64 {
    let mut sign = 1.0;
    let mut sum = 0.0;
    for w in s.split(' ') {
        match w {
            "+" => sign = 1.0,
            "−" => sign = -1.0,
            _ => {
                let (k, v) = match w.chars().last().unwrap() {
                    'x' => (w.trim_end_matches('x'), x),
                    'y' => (w.trim_end_matches('y'), y),
                    _ => (w, 1.0),
                };
                let k = match k {
                    "" => 1.0,
                    "−" => -1.0,
                    k => num(k),
                };
                sum += sign * k * v;
            }
        }
    }
    sum
}

/// Left minus right side, and the sign.
fn gap(ineq: &str, p: (f64, f64)) -> (f64, char) {
    let k = ineq.find(['≤', '≥', '<', '>']).unwrap();
    let op = ineq[k..].chars().next().unwrap();
    let (l, r) = (ineq[..k].trim(), ineq[k + op.len_utf8()..].trim());
    (at(l, p) - at(r, p), op)
}

fn holds(ineq: &str, p: (f64, f64)) -> bool {
    match gap(ineq, p) {
        (d, '≤') => d <= 0.0,
        (d, '≥') => d >= 0.0,
        (d, '<') => d < 0.0,
        (d, _) => d > 0.0,
    }
}

fn all_hold(system: &str, p: (f64, f64)) -> bool {
    system.split(", ").all(|i| holds(i, p))
}

fn on_border(ineq: &str, p: (f64, f64)) -> bool {
    gap(ineq, p).0.abs() < 1e-9
}

fn point(s: &str) -> (f64, f64) {
    let s = s.trim_matches(['(', ')']).replace("x = ", "");
    let (x, y) = s.split_once(", ").unwrap();
    (num(x), num(y.trim_start_matches("y = ")))
}

fn wholes(lo: i64, hi: i64) -> impl Iterator<Item = (f64, f64)> {
    (lo..=hi).flat_map(move |x| (lo..=hi).map(move |y| (x as f64, y as f64)))
}

/// A corner of the region: two borders with different directions meet there and nothing fails.
fn corner(system: &str, p: (f64, f64)) -> bool {
    let on: Vec<&str> = system.split(", ").filter(|i| on_border(i, p)).collect();
    let slopes = |i: &str| {
        let d = |q| gap(i, q).0 - gap(i, (0.0, 0.0)).0;
        (d((1.0, 0.0)), d((0.0, 1.0)))
    };
    let crossed = on.iter().any(|i| {
        on.iter().any(|j| {
            let (a, b) = (slopes(i), slopes(j));
            (a.0 * b.1 - a.1 * b.0).abs() > 1e-9
        })
    });
    let meets = system.split(", ").all(|i| holds(i, p) || on_border(i, p));
    crossed && meets
}

fn in_polygon(poly: &[[f64; 2]], (x, y): (f64, f64)) -> bool {
    let mut inside = false;
    for (k, p) in poly.iter().enumerate() {
        let q = poly[(k + 1) % poly.len()];
        if (p[1] > y) != (q[1] > y) && x < p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]) {
            inside = !inside;
        }
    }
    inside
}

/// Is the drawing the one of the system? The shaded points are its solutions and there is a line,
/// solid or dashed as it must be, along each border.
fn draws(fig: &Figure, system: &str) -> bool {
    let Figure::Graph {
        x_range,
        y_range,
        borders,
        areas,
        ..
    } = fig
    else {
        panic!("not a graph")
    };
    let list: Vec<&str> = system.split(", ").collect();
    assert_eq!((areas.len(), x_range), (1, y_range));
    if borders.len() != list.len() {
        return false;
    }
    let (lo, hi) = (x_range[0] as f64, x_range[1] as f64);
    let steps = ((hi - lo) * 2.0) as i32;
    // (Off the grid lines, so never on a border.)
    let grid = (0..steps).flat_map(|i| {
        (0..steps).map(move |j| (lo + 0.13 + i as f64 / 2.0, lo + 0.071 + j as f64 / 2.0))
    });
    let shaded = |p| in_polygon(&areas[0].points, p);
    grid.into_iter().all(|p| shaded(p) == all_hold(system, p))
        && list.iter().all(|i| {
            borders.iter().any(|b| {
                let on = |p: [f64; 2]| gap(i, (p[0], p[1])).0.abs() < 1e-3;
                let edge = |p: [f64; 2]| p.iter().any(|v| *v == lo || *v == hi);
                assert!(edge(b.from) && edge(b.to), "a border from edge to edge");
                on(b.from) && on(b.to) && b.dashed == i.contains(['<', '>'])
            })
        })
}

/// Greatest (least) value of z over the whole points that meet the system, reached once.
fn best(z: &str, system: &str, max: bool) -> (f64, (f64, f64)) {
    let mut all: Vec<(f64, (f64, f64))> = wholes(-2, 26)
        .filter(|p| all_hold(system, *p))
        .map(|p| (at(z, p), p))
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    if !max {
        all.reverse();
    }
    assert!(all[0].0 != all[1].0, "a tie: {z} in {system}");
    all[0]
}

fn is_max(p: &str) -> bool {
    match (
        p.contains("greatest"),
        p.contains("least?") || p.contains("least value") || p.contains("lowest"),
    ) {
        (true, false) => true,
        (false, true) => false,
        _ => panic!("greatest or least? {p}"),
    }
}

fn ints(s: &str) -> Vec<f64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter_map(|w| w.parse().ok())
        .collect()
}

/// Is `s` a right answer? Everything is read from what the client receives.
fn right(q: &Question, s: &str) -> bool {
    let (p, fig) = (q.prompt.en.as_str(), q.figure.as_ref());
    let has = |t: &str| p.contains(t);
    let e = q.expression.split(" → ").next().unwrap();
    let asked = || {
        let (a, b) = (p.find('(').unwrap(), p.find(')').unwrap());
        point(&p[a..=b])
    };
    if has("Which inequality is drawn") {
        return draws(fig.unwrap(), s);
    }
    if has("Which graph") {
        let Some(Figure::Graphs { graphs }) = fig else {
            panic!()
        };
        return draws(&graphs["abcd".find(&s[6..]).unwrap()], e);
    }
    if has("complete the region") {
        return draws(fig.unwrap(), &e.replace('?', s));
    }
    if has("Which inequality says") {
        // True for exactly the amounts that the words allow.
        let v = ints(p);
        return wholes(0, 25).all(|(x, y)| {
            let ok = match v[..] {
                [a, b, c] => a * x + b * y <= c,
                [k] if has("at least") => x + y >= k,
                [k] if has("at most") => x + y <= k,
                _ => panic!("{p}"),
            };
            holds(s, (x, y)) == ok
        });
    }
    if has("objective function") {
        let v = ints(p);
        return wholes(0, 6).all(|(x, y)| at(&s[4..], (x, y)) == v[0] * x + v[1] * y);
    }
    if has("value of z at the point") {
        let (z, xy) = e.split_once(", ").unwrap();
        assert_eq!(asked(), point(xy));
        return num(s) == at(&z[4..], point(xy));
    }
    if let Some(k) = e.find("z = ") {
        let (z, max) = (&e[k + 4..], is_max(p));
        let system = e[..k].trim_end_matches(", ");
        if system.contains(['≤', '≥']) {
            let (v, xy) = best(z, system, max);
            return if q.input == crate::answer::Input::Integer {
                num(s) == v
            } else {
                point(s) == xy
            };
        }
        // Vertices on the drawing, or written.
        let pts: Vec<(String, (f64, f64))> = if system.is_empty() {
            let Some(Figure::Graph { points, areas, .. }) = fig else {
                panic!("no region")
            };
            assert_eq!(points.len(), areas[0].points.len(), "every corner is named");
            let on = |x: f64, y: f64| areas[0].points.contains(&[x, y]);
            assert!(points.iter().all(|p| on(p.x, p.y)));
            points
                .iter()
                .map(|p| (p.label.clone().unwrap(), (p.x, p.y)))
                .collect()
        } else {
            system
                .split("), (")
                .map(|t| (String::new(), point(t)))
                .collect()
        };
        let sign = if max { 1.0 } else { -1.0 };
        let mut v: Vec<f64> = pts.iter().map(|t| sign * at(z, t.1)).collect();
        v.sort_by(|a, b| b.total_cmp(a));
        assert!(v[0] > v[1], "a tie: {q:?}");
        if has("At which vertex") {
            let xy = pts.iter().find(|t| t.0 == s).unwrap().1;
            return sign * at(z, xy) == v[0];
        }
        return num(s) == sign * v[0];
    }
    if has("Is the point") {
        let xy = asked();
        return s
            == match (holds(e, xy), on_border(e, xy)) {
                (true, false) => "yes_inside",
                (true, true) => "yes_border",
                (false, true) => "no_border",
                (false, false) => "no_outside",
            };
    }
    if has("How is this inequality drawn") {
        assert!(!on_border(e, (0.0, 0.0)));
        let line = if e.contains(['<', '>']) {
            "dashed"
        } else {
            "solid"
        };
        let side = if holds(e, (0.0, 0.0)) {
            "with"
        } else {
            "without"
        };
        return s == format!("{line}_{side}");
    }
    if has("cut the x-axis") {
        return on_border(e, (num(s), 0.0));
    }
    if has("cut the y-axis") {
        return on_border(e, (0.0, num(s)));
    }
    if has("do the borders") {
        return e.split(", ").all(|i| on_border(i, point(s)));
    }
    if has("is a vertex") {
        return corner(e, point(s));
    }
    if has("does it not meet") {
        assert!(e.split(", ").all(|i| !on_border(i, asked())));
        return !holds(s, asked());
    }
    if has("of these points") {
        // Never a doubtful point: none is on a border.
        assert!(e.split(", ").all(|i| !on_border(i, point(s))), "{q:?}");
        return all_hold(e, point(s)) != has("is not a solution");
    }
    panic!("{p}")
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
fn answers_are_independently_right() {
    for key in KEYS {
        let qs = plain(key, 400);
        assert!(qs.len() >= 2800, "{key}: {}", qs.len());
        for q in qs {
            assert!(right(&q, &q.answer), "{key}: {q:?}");
            let Some(ch) = &q.choices else {
                let slip = match q.answer.split_once(", ") {
                    Some((a, b)) => format!("{a}, {}", num(b.trim_end_matches(')')) + 1.0),
                    None => (num(&q.answer) + 1.0).to_string(),
                };
                assert!(!right(&q, &slip), "{key}: {slip} {q:?}");
                continue;
            };
            let named = q.prompt.en.contains("At which vertex");
            let n = if named { 3..=4 } else { 4..=4 };
            assert!(n.contains(&ch.len()), "{key}: {q:?}");
            for c in ch {
                let v: std::collections::HashSet<&str> = c.split(", ").collect();
                assert_eq!(v.len(), c.split(", ").count(), "twice the same: {q:?}");
            }
            let hits = ch.iter().filter(|c| right(&q, c)).count();
            assert_eq!(hits, 1, "{key}: {q:?}");
        }
    }
}

/// Every region that is drawn or searched is bounded, with whole vertices, and every inequality is
/// one of its sides; best points and values are at one of its vertices.
#[test]
fn regions_are_bounded_with_whole_vertices() {
    let mut seen = 0;
    for key in &KEYS[1..] {
        for q in plain(key, 200) {
            let e = q.expression.split(" → ").next().unwrap();
            let system: Vec<&str> = e
                .split(", ")
                .filter(|t| t.contains(['≤', '≥', '<', '>']))
                .collect();
            let two = q.prompt.en.contains("two inequalities") || system.len() < 3;
            if two || e.contains('?') {
                continue;
            }
            let s = system.join(", ");
            let at: Vec<(f64, f64)> = wholes(-2, 26).filter(|p| corner(&s, *p)).collect();
            // As many whole corners as sides, two on each side: a closed polygon.
            assert_eq!(at.len(), system.len(), "{q:?}");
            for i in &system {
                assert_eq!(at.iter().filter(|p| on_border(i, **p)).count(), 2, "{q:?}");
            }
            if key == &KEYS[2] && q.input == crate::answer::Input::Choice {
                assert!(at.contains(&point(&q.answer)), "{q:?}");
            }
            if q.prompt.en.contains('€') {
                // Whole things, never negative.
                assert!(at.iter().all(|p| p.0 >= 0.0 && p.1 >= 0.0));
            }
            seen += 1;
        }
    }
    assert!(seen > 1500, "{seen}");
}

/// What a question asks, for the coverage and difficulty tests.
fn kind(q: &Question) -> String {
    if q.kind == Kind::Match {
        return "match".into();
    }
    let p = q.prompt.en.as_str();
    for t in [
        "is not a solution",
        "Which of these points is a solution",
        "Is the point",
        "Which inequality is drawn",
        "Which graph shows the solutions",
        "How is",
        "cut the",
        "belongs to the region",
        "Which graph shows the feasible",
        "complete the region",
        "do the borders",
        "is a vertex",
        "does it not meet",
        "value of z at",
        "At which vertex",
        "These are the vertices",
        "in the shaded region",
        "At which point of the feasible",
        "Which inequality says",
        "objective function",
        "How many of each",
        "greatest possible profit",
        "lowest possible cost",
    ] {
        if p.contains(t) {
            return t.into();
        }
    }
    panic!("{p}")
}

#[test]
fn every_question_type_is_generated_and_difficulty_grows() {
    let late = [
        "is not a solution",
        "How many of each",
        "greatest possible profit",
        "lowest possible cost",
    ];
    let early = ["value of z at", "objective function"];
    for (key, types) in KEYS.iter().zip([7, 6, 11]) {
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

/// No `1x`, `0y`, `+ −3` or empty sides in any text the player reads, five languages, and choices
/// that are words have labels.
#[test]
fn notation_and_languages_are_clean() {
    let bad = |t: &str| -> Option<&'static str> {
        for w in [
            "+ −", "− −", "--", "  ", "+-", "()", ". .", "..", " .", "{", "}", ", .", ": .",
        ] {
            if t.contains(w) {
                return Some(w);
            }
        }
        let c: Vec<char> = t.chars().collect();
        for i in 0..c.len().saturating_sub(1) {
            let alone = i == 0 || !(c[i - 1].is_ascii_digit() || c[i - 1] == '.');
            if (c[i] == '1' || c[i] == '0') && alone && matches!(c[i + 1], 'x' | 'y') {
                return Some("1x");
            }
            if c[i] == '-' && c[i + 1].is_ascii_digit() {
                return Some("-");
            }
        }
        None
    };
    assert_eq!(bad("−1x + 2"), Some("1x"));
    assert_eq!(bad("10x + 11y"), None);
    for key in KEYS {
        for q in sessions(key, 300).into_iter().flatten() {
            let ex = q.explanation.as_ref().unwrap();
            let ch: Vec<String> = q.choices.clone().unwrap_or_default();
            let labels = crate::interactive::choice_labels(&ch).unwrap_or_default();
            assert_eq!(
                labels.is_empty(),
                !ch.iter().any(|c| c.contains('_')),
                "{ch:?}"
            );
            let shown = ch
                .iter()
                .map(String::as_str)
                .filter(|c| !c.contains(['_', '|', '{']));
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
                assert!(l.eu != l.es && l.ca != l.es, "{l:?}");
            }
            // A line of the expression is never wide.
            let longest = q.expression.split(", ").map(|p| p.chars().count()).max();
            assert!(longest <= Some(24), "{key}: {}", q.expression);
        }
    }
}

/// The comparisons of the explanations hold: `2 × 4 + 3 = 11 > 8`.
#[test]
fn comparisons_in_the_explanations_are_true() {
    let mut checked = 0;
    for key in KEYS {
        for q in plain(key, 100) {
            for part in q.explanation.unwrap().en.split(['.', ';', ':']) {
                let mut sides: Vec<(char, String)> = vec![('=', String::new())];
                for w in part.trim().split(' ') {
                    match w {
                        "=" | "<" | ">" => {
                            sides.push((w.chars().next().unwrap(), String::new()));
                        }
                        _ => sides.last_mut().unwrap().1 += &format!("{w} "),
                    }
                }
                for w in sides.windows(2) {
                    let v = |s: &str| crate::testmath::fval(s.trim(), None);
                    if let (Some(a), Some(b)) = (v(&w[0].1), v(&w[1].1)) {
                        let ok = match w[1].0 {
                            '=' => (a - b).abs() < 1e-9,
                            '<' => a < b,
                            _ => a > b,
                        };
                        assert!(ok, "{key}: {part}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 3000, "{checked}");
}

/// Fixture capture for the e2e solver:
/// `MC_DUMP=/path/file cargo test dump_linprog_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_linprog_solver_cases() {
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
