//! Cycle 37, `triangle_angle_sum`: every generated question re-solved independently of the
//! generator and of `diagnosis::triangles`, at every position over many seeds, from what the
//! client receives (expression, prompt, choices, figure): the angles add up to 180°, stay in
//! range, the triangle is never degenerate, the figure is drawn with the numbers it shows, the
//! choices are distinct and the answer is right.

use super::{generate, generate_at, Kind, Question, QUESTIONS_PER_SESSION};
use crate::answer::{answers_match, Input};
use crate::figure::Figure;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::{HashMap, HashSet};

const KEY: &str = "triangle_angle_sum";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    Missing,
    Right,
    IsoApex,
    IsoBase,
    Algebra,
    Exterior,
    TrueFalse,
}

/// `kx + b` (with U+2212) evaluated at `x`, written independently of the parsers.
fn eval_lin(s: &str, x: f64) -> f64 {
    let s = s.replace('\u{2212}', "-");
    let w: Vec<&str> = s.split_whitespace().collect();
    let k = |t: &str| -> f64 {
        let c = t.strip_suffix('x').unwrap_or_else(|| panic!("{s:?}"));
        if c.is_empty() {
            1.0
        } else {
            c.parse().unwrap()
        }
    };
    match w.as_slice() {
        [t] => k(t) * x,
        [t, "+", b] => k(t) * x + b.parse::<f64>().unwrap(),
        [t, "-", b] => k(t) * x - b.parse::<f64>().unwrap(),
        _ => panic!("not linear: {s:?}"),
    }
}

/// Interior angles (degrees) at A, B, C of the drawn triangle.
fn drawn_angles(p: &[[f64; 2]; 3]) -> [f64; 3] {
    let at = |i: usize| {
        let (o, a, b) = (p[i], p[(i + 1) % 3], p[(i + 2) % 3]);
        let (ux, uy) = (a[0] - o[0], a[1] - o[1]);
        let (vx, vy) = (b[0] - o[0], b[1] - o[1]);
        let cos = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt());
        cos.clamp(-1.0, 1.0).acos().to_degrees()
    };
    [at(0), at(1), at(2)]
}

/// `∠A = 50°` style pairs of the expression (the `x = ?` / `BC = CA` parts skipped).
fn pairs(e: &str) -> Vec<(String, String)> {
    e.split(", ")
        .filter_map(|p| {
            let (l, r) = p.split_once(" = ")?;
            let v = l.strip_prefix('\u{2220}')?;
            Some((v.to_string(), r.to_string()))
        })
        .collect()
}

fn vname(v: &str) -> &'static str {
    match v {
        "A" => "A",
        "B" => "B",
        "C" => "C",
        _ => panic!("vertex {v:?}"),
    }
}

fn deg(s: &str) -> i64 {
    s.strip_suffix('°')
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("not degrees: {s:?}"))
}

fn shape(q: &Question) -> Shape {
    let e = &q.expression;
    if q.choices.as_deref() == Some(&["T".to_string(), "F".to_string()][..]) {
        Shape::TrueFalse
    } else if e.ends_with("x = ?") {
        Shape::Algebra
    } else if e.ends_with("\u{2220}CBD = ?") {
        Shape::Exterior
    } else if e.starts_with("BC = CA") {
        if e.ends_with("\u{2220}C = ?") {
            Shape::IsoBase
        } else {
            Shape::IsoApex
        }
    } else if e.contains("= 90°") {
        Shape::Right
    } else {
        Shape::Missing
    }
}

/// Checks one question; returns its shape.
fn check(q: &Question, ctx: &str) -> Shape {
    let sh = shape(q);
    // Prompt / explanation in 5 languages, typographic Catalan apostrophe, real minus signs.
    for t in std::iter::once(&q.prompt).chain(q.explanation.as_ref()) {
        for s in t.all() {
            assert!(!s.trim().is_empty(), "{ctx}");
            assert!(!s.contains(" - "), "{ctx}: ASCII minus in {s:?}");
        }
        assert!(!t.ca.contains('\''), "{ctx}: {}", t.ca);
    }
    assert!(q.explanation.is_some(), "{ctx}");
    assert!(!q.expression.contains('-'), "{ctx}: ASCII minus");
    // Choices: distinct, exactly one right.
    match q.kind {
        Kind::Choice => {
            let ch = q.choices.as_ref().unwrap();
            assert_eq!(
                ch.iter().filter(|c| answers_match(&q.answer, c)).count(),
                1,
                "{ctx}"
            );
            let set: HashSet<&String> = ch.iter().collect();
            assert_eq!(set.len(), ch.len(), "{ctx}: duplicate choices");
            if sh != Shape::TrueFalse {
                assert_eq!(ch.len(), 4, "{ctx}");
                for c in ch {
                    let v: i64 = c.parse().unwrap_or_else(|_| panic!("{ctx}: {c}"));
                    assert!(v > 0, "{ctx}: {ch:?}");
                }
            }
        }
        Kind::Numeric => assert_eq!(q.input, Input::Integer, "{ctx}"),
        _ => panic!("{ctx}: unexpected kind"),
    }
    let ps = pairs(&q.expression);
    if sh == Shape::TrueFalse {
        assert!(q.figure.is_none(), "{ctx}");
        assert_eq!(ps.len(), 3, "{ctx}");
        let vs: Vec<i64> = ps.iter().map(|p| deg(&p.1)).collect();
        let names: HashSet<&str> = ps.iter().map(|p| p.0.as_str()).collect();
        assert_eq!(names, HashSet::from(["A", "B", "C"]), "{ctx}");
        for v in &vs {
            assert!((5..=170).contains(v), "{ctx}: {vs:?}");
        }
        let sum: i64 = vs.iter().sum();
        assert_eq!(q.answer, if sum == 180 { "T" } else { "F" }, "{ctx}");
        assert!((150..=210).contains(&sum), "{ctx}: a plausible set");
        return sh;
    }
    let ans: i64 = q
        .answer
        .parse()
        .unwrap_or_else(|_| panic!("{ctx}: {}", q.answer));
    assert!(ans > 0, "{ctx}");
    let Some(Figure::Triangle {
        points,
        right_angle,
        height,
        labels,
        angles,
        names,
        equal_sides,
        exterior,
        ..
    }) = &q.figure
    else {
        panic!("{ctx}: no triangle figure");
    };
    // Layout: A = (0, 0), B on y = 0, C above, A and B acute (0 < C.x < B.x), names shown.
    assert_eq!(points[0], [0.0, 0.0], "{ctx}");
    assert_eq!(points[1][1], 0.0, "{ctx}");
    assert!(points[1][0] > 0.0 && points[2][1] > 0.0, "{ctx}");
    assert!(points[2][0] > 0.0 && points[2][0] < points[1][0], "{ctx}");
    assert!(*names && !*height && labels.is_empty(), "{ctx}");
    let drawn = drawn_angles(points);
    // Never degenerate: every drawn angle at least 10°, a real area.
    let area = points[1][0] * points[2][1] / 2.0;
    assert!(area > 2.0, "{ctx}: flat triangle {points:?}");
    for d in drawn {
        assert!((10.0..=160.0).contains(&d), "{ctx}: {drawn:?}");
    }
    // The three true angles (whole degrees) of the question.
    let mut truth: HashMap<&str, i64> = HashMap::new();
    match sh {
        Shape::Algebra => {
            let x = ans as f64;
            let mut sum = 0.0;
            for (v, t) in &ps {
                let a = eval_lin(t, x);
                assert_eq!(a, a.round(), "{ctx}");
                truth.insert(vname(v), a as i64);
                sum += a;
                // The figure shows the same expression at the same vertex.
                assert_eq!(angles.get(v.as_str()), Some(t), "{ctx}");
            }
            assert_eq!(sum, 180.0, "{ctx}: x = {x}");
            assert_eq!(ps.len(), 3, "{ctx}");
        }
        Shape::Exterior => {
            assert_eq!(
                exterior.as_ref().map(|e| (e.at.as_str(), e.label.as_str())),
                Some(("B", "?")),
                "{ctx}"
            );
            assert!(!angles.contains_key("B"), "{ctx}");
            let (a, c) = (deg(&ps[0].1), deg(&ps[1].1));
            assert_eq!((ps[0].0.as_str(), ps[1].0.as_str()), ("A", "C"), "{ctx}");
            assert_eq!(
                ans,
                a + c,
                "{ctx}: exterior = sum of the opposite interior angles"
            );
            // The exterior angle drawn: 180° minus the interior angle at B.
            assert!(
                (180.0 - drawn[1] - ans as f64).abs() < 1.0,
                "{ctx}: {drawn:?}"
            );
            truth.extend([("A", a), ("B", 180 - a - c), ("C", c)]);
        }
        _ => {
            assert!(exterior.is_none(), "{ctx}");
            let iso = matches!(sh, Shape::IsoApex | Shape::IsoBase);
            assert_eq!(
                equal_sides.clone(),
                if iso {
                    vec!["BC".to_string(), "CA".to_string()]
                } else {
                    vec![]
                },
                "{ctx}"
            );
            let last = q.expression.rsplit(", ").next().unwrap();
            let asked = last
                .strip_prefix('\u{2220}')
                .and_then(|s| s.strip_suffix(" = ?"))
                .unwrap_or_else(|| panic!("{ctx}"));
            let known: Vec<(String, i64)> = ps
                .iter()
                .filter(|(v, _)| v != asked)
                .map(|(v, t)| (v.clone(), deg(t)))
                .collect();
            for (v, k) in &known {
                truth.insert(vname(v), *k);
            }
            let asked = vname(asked);
            truth.insert(asked, ans);
            if iso {
                // Isosceles with apex C: base angles A and B are equal.
                assert_eq!(known.len(), 1, "{ctx}");
                let k = known[0].1;
                let (a, b, c) = if sh == Shape::IsoApex {
                    assert_eq!(known[0].0, "C", "{ctx}");
                    assert!(asked == "A" || asked == "B", "{ctx}");
                    (ans, ans, k)
                } else {
                    assert_eq!(asked, "C", "{ctx}");
                    (k, k, ans)
                };
                truth.extend([("A", a), ("B", b), ("C", c)]);
                assert!((drawn[0] - drawn[1]).abs() < 0.5, "{ctx}: {drawn:?}");
            } else {
                assert_eq!(known.len(), 2, "{ctx}");
            }
            if sh == Shape::Right {
                assert_eq!(truth.get("C"), Some(&90), "{ctx}");
                assert_eq!(right_angle.as_deref(), Some("C"), "{ctx}");
            }
            // The figure marks exactly the given angles (right angle by its square) and the
            // asked one with "?".
            for (v, t) in angles {
                if t == "?" {
                    assert!(v == asked || (sh == Shape::IsoApex && v != "C"), "{ctx}");
                } else {
                    assert_eq!(deg(t), truth[v.as_str()], "{ctx}");
                }
            }
            assert_eq!(angles.get(asked).map(String::as_str), Some("?"), "{ctx}");
        }
    }
    // Whole angles in range, adding up to 180°, drawn to scale (within 1°).
    assert_eq!(truth.len(), 3, "{ctx}");
    let sum: i64 = truth.values().sum();
    assert_eq!(sum, 180, "{ctx}: {truth:?}");
    for (i, v) in ["A", "B", "C"].iter().enumerate() {
        let t = truth[v];
        assert!((10..=160).contains(&t), "{ctx}: {truth:?}");
        assert!(
            (drawn[i] - t as f64).abs() < 1.0,
            "{ctx}: {v} {t} drawn {drawn:?}"
        );
    }
    // A right angle is marked exactly when there is one (at C), never labelled.
    if truth["C"] == 90 {
        assert_eq!(right_angle.as_deref(), Some("C"), "{ctx}");
        assert!(!angles.contains_key("C"), "{ctx}");
    } else {
        assert!(right_angle.is_none(), "{ctx}");
    }
    assert!(truth["A"] < 90 && truth["B"] < 90, "{ctx}: A and B acute");
    sh
}

#[test]
fn every_position_over_many_seeds() {
    let n = QUESTIONS_PER_SESSION;
    let mut by_pos: Vec<HashSet<Shape>> = vec![HashSet::new(); n];
    let mut count = 0;
    for seed in 0..600u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        for (i, seen) in by_pos.iter_mut().enumerate() {
            let q = generate_at(KEY, &mut rng, i, n).unwrap();
            let sh = check(&q, &format!("seed {seed} pos {i}: {:?}", q.expression));
            seen.insert(sh);
            // Every third question is a choice (the true/false ones always are).
            if sh != Shape::TrueFalse {
                assert_eq!(q.kind == Kind::Choice, i % 3 == 1, "seed {seed} pos {i}");
            }
            count += 1;
        }
    }
    assert_eq!(count, 6000);
    use Shape::*;
    // Easy positions: missing angles and right triangles; algebra and exterior angles only at
    // the top positions (7–9); true/false in the middle and at the top.
    for (i, s) in by_pos.iter().enumerate() {
        match i {
            0..=3 => assert_eq!(*s, HashSet::from([Missing, Right]), "pos {i}"),
            4..=6 => assert_eq!(
                *s,
                HashSet::from([Missing, Right, IsoApex, IsoBase, TrueFalse]),
                "pos {i}"
            ),
            _ => assert_eq!(*s, HashSet::from([Algebra, Exterior, TrueFalse]), "pos {i}"),
        }
    }
}

/// Other session lengths (exams and duels call positions of other counts) stay valid.
#[test]
fn other_session_lengths_and_whole_sessions() {
    for n in [1, 3, 5, 12] {
        for seed in 0..80u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for i in 0..n {
                let q = generate_at(KEY, &mut rng, i, n).unwrap();
                check(&q, &format!("n {n} seed {seed} pos {i}"));
            }
        }
    }
    // Whole sessions keep the session rules and mix typed, choice and true/false questions.
    let mut tf = 0;
    for seed in 0..200u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let qs = generate(KEY, &mut rng, QUESTIONS_PER_SESSION).unwrap();
        assert_eq!(qs.len(), QUESTIONS_PER_SESSION);
        assert!(qs.iter().any(|q| q.kind == Kind::Choice));
        assert!(qs.iter().any(|q| q.kind == Kind::Numeric));
        tf += qs.iter().filter(|q| shape(q) == Shape::TrueFalse).count();
        for w in qs.windows(2) {
            assert_ne!(w[0].answer, w[1].answer, "seed {seed}");
        }
    }
    assert!(tf > 50, "{tf}");
}

/// True/false questions: both answers occur, the false sets are near misses (not 180°), and
/// a true set is never degenerate.
#[test]
fn true_false_sets_are_balanced_and_plausible() {
    let (mut t, mut f) = (0, 0);
    for seed in 0..800u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        for i in 4..10 {
            let q = generate_at(KEY, &mut rng, i, 10).unwrap();
            if shape(&q) != Shape::TrueFalse {
                continue;
            }
            match q.answer.as_str() {
                "T" => t += 1,
                "F" => f += 1,
                a => panic!("{a}"),
            }
            assert_eq!(q.input, Input::Choice);
        }
    }
    assert!(t > 100 && f > 100, "T {t}, F {f}");
}

/// The choice distractors are the typical mistakes (diagnosed by the server) more often than
/// not, and every diagnosis code of the skill shows up among them.
#[test]
fn choice_distractors_are_typical_mistakes() {
    use crate::diagnosis::{diagnose, QuestionView};
    let mut seen: HashSet<&str> = HashSet::new();
    let (mut wrong, mut diagnosed) = (0, 0);
    for seed in 0..500u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        for i in 0..10 {
            let q = generate_at(KEY, &mut rng, i, 10).unwrap();
            let Some(ch) = &q.choices else { continue };
            let v = QuestionView {
                skill_key: KEY,
                expression: &q.expression,
                prompt_en: &q.prompt.en,
                answer: &q.answer,
                input: q.input,
                lowest_terms: q.lowest_terms,
                choices: q.choices.as_deref(),
                figure: q.figure.as_ref(),
                tolerance: q.tolerance.as_deref(),
            };
            assert!(diagnose(&v, &q.answer).is_none());
            for c in ch.iter().filter(|c| **c != q.answer) {
                wrong += 1;
                if let Some(d) = diagnose(&v, c) {
                    diagnosed += 1;
                    seen.insert(d.code);
                }
            }
        }
    }
    assert!(diagnosed * 10 >= wrong * 6, "{diagnosed}/{wrong}");
    for c in [
        "subtracted_one_angle",
        "known_angles_added",
        "wrong_angle_total",
        "forgot_to_halve",
        "isosceles_apex_base_confused",
        "interior_for_exterior",
        "angle_instead_of_x",
        "angle_sum_check",
        "off_by_ten",
    ] {
        assert!(seen.contains(c), "{c} never offered (saw {seen:?})");
    }
}
