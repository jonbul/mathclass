//! World 12 (cycle 24): every generated answer re-solved independently of the generators and
//! of `diagnosis::stats`, from what the client receives (expression, English prompt, figure).
//! Probabilities are found by listing the equally likely outcomes.

use super::{generate, Question};
use crate::figure::Figure;
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};

const KEYS: &[&str] = &[
    "mean_median_mode",
    "range_spread",
    "read_charts",
    "pie_charts",
    "probability_basic",
    "combined_events",
];

fn num(s: &str) -> Option<f64> {
    fval(&s.replace('-', "−"), None)
}

fn data(s: &str) -> Vec<f64> {
    s.split(", ")
        .filter(|p| *p != "?")
        .map(|p| num(p).unwrap())
        .collect()
}

fn after(text: &str, marker: &str) -> f64 {
    let rest = &text[text.find(marker).unwrap() + marker.len()..];
    let n: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '−')
        .collect();
    num(&n).unwrap()
}

fn between<'a>(t: &'a str, a: &str, b: &str) -> &'a str {
    let i = t.find(a).unwrap_or_else(|| panic!("{a:?} not in {t:?}")) + a.len();
    &t[i..i + t[i..].find(b).unwrap()]
}

/// The asked event of "… probability of getting X?" / "How likely is it to get X?".
fn event(en: &str) -> &str {
    if en.contains("probability of getting ") {
        between(en, "probability of getting ", "?")
    } else {
        between(en, "likely is it to get ", "?")
    }
}

/// One die face satisfies the English event.
fn face_ok(ev: &str, f: i64) -> bool {
    let n = |p: &str| ev.strip_prefix(p).map(|r| r.parse::<i64>().unwrap());
    match ev {
        "an even number" => f % 2 == 0,
        "an odd number" => f % 2 == 1,
        "a multiple of 3" => f % 3 == 0,
        "a number from 1 to 6" => true,
        _ => {
            if let Some(k) = n("a number greater than ") {
                f > k
            } else if let Some(k) = n("a number less than ") {
                f < k
            } else if let Some(k) = n("a number that is not ") {
                f != k
            } else if let Some(k) = n("a ") {
                f == k
            } else {
                panic!("event {ev:?}")
            }
        }
    }
}

/// `3 🔴, 5 🟦` → one entry per counter.
fn counters(bag: &str) -> Vec<String> {
    bag.split(", ")
        .flat_map(|p| {
            let (k, c) = p.split_once(' ').unwrap();
            std::iter::repeat_n(c.to_string(), k.parse().unwrap())
        })
        .collect()
}

/// Fraction of `outcomes` that hold.
fn share<T>(outcomes: &[T], ok: impl Fn(&T) -> bool) -> f64 {
    outcomes.iter().filter(|o| ok(o)).count() as f64 / outcomes.len() as f64
}

enum Want {
    Num(f64),
    Text(String),
}

/// docs/API.md "Likelihood words": 0, 1/2, 1 or 0.1–0.4 or 0.6–0.9.
fn likelihood_band(p: f64) -> bool {
    p == 0.0
        || close(p, 1.0, 1e-12)
        || close(p, 0.5, 1e-12)
        || (0.1 - 1e-12..=0.4 + 1e-12).contains(&p)
        || (0.6 - 1e-12..=0.9 + 1e-12).contains(&p)
}

fn likelihood(p: f64) -> &'static str {
    if p == 0.0 {
        "impossible"
    } else if close(p, 1.0, 1e-12) {
        "certain"
    } else if close(p, 0.5, 1e-12) {
        "even_chance"
    } else if p < 0.5 {
        "unlikely"
    } else {
        "likely"
    }
}

/// A probability in the asked form (`?%` → percent, "How likely" → a word).
fn prob(e: &str, en: &str, p: f64) -> Want {
    if en.contains("How likely") {
        assert!(
            likelihood_band(p),
            "{e}: p = {p} is ambiguous for a likelihood word"
        );
        Want::Text(likelihood(p).into())
    } else if e.ends_with("?%") {
        Want::Num(p * 100.0)
    } else {
        Want::Num(p)
    }
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.as_str();
    let en = q.prompt.en.as_str();
    let fig = q.figure.as_ref();
    let n = Want::Num;
    match key {
        "mean_median_mode" => {
            let v = data(e);
            if en.contains("mean of these numbers is ") {
                let m = after(en, "mean of these numbers is ");
                return n(m * (v.len() + 1) as f64 - v.iter().sum::<f64>());
            }
            let mut s = v.clone();
            s.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if en.contains("the mean") {
                n(v.iter().sum::<f64>() / v.len() as f64)
            } else if en.contains("the median") {
                let k = s.len();
                n(if k % 2 == 1 {
                    s[k / 2]
                } else {
                    (s[k / 2 - 1] + s[k / 2]) / 2.0
                })
            } else {
                // The mode: the single most frequent value.
                let freq = |x: f64| v.iter().filter(|y| **y == x).count();
                let top = v.iter().map(|x| freq(*x)).max().unwrap();
                let mut tops: Vec<f64> = v.iter().copied().filter(|x| freq(*x) == top).collect();
                tops.dedup_by(|a, b| a == b);
                tops.sort_by(|a, b| a.partial_cmp(b).unwrap());
                tops.dedup();
                assert!(top >= 2 && tops.len() == 1, "no single mode: {e}");
                n(tops[0])
            }
        }
        "range_spread" => {
            let range = |v: &[f64]| {
                v.iter().cloned().fold(f64::MIN, f64::max)
                    - v.iter().cloned().fold(f64::MAX, f64::min)
            };
            if e.contains(": ") {
                let sets: Vec<(String, f64)> = e
                    .split("; ")
                    .map(|s| {
                        let (name, d) = s.split_once(": ").unwrap();
                        (name.to_string(), range(&data(d)))
                    })
                    .collect();
                let most = en.contains("most spread");
                let best = sets.iter().map(|s| s.1).fold(
                    if most { f64::MIN } else { f64::MAX },
                    |a, b| {
                        if most {
                            a.max(b)
                        } else {
                            a.min(b)
                        }
                    },
                );
                let hits: Vec<&(String, f64)> = sets.iter().filter(|s| s.1 == best).collect();
                assert_eq!(hits.len(), 1, "tie: {e}");
                Want::Text(hits[0].0.clone())
            } else if e.contains('?') {
                let v = data(e);
                let r = after(en, "range of the data is ");
                let (mx, mn) = (
                    v.iter().cloned().fold(f64::MIN, f64::max),
                    v.iter().cloned().fold(f64::MAX, f64::min),
                );
                n(if en.contains("is the largest") {
                    mn + r
                } else {
                    mx - r
                })
            } else {
                n(range(&data(e)))
            }
        }
        "read_charts" => {
            let (cats, vals) = match fig.unwrap() {
                Figure::BarChart {
                    categories,
                    values,
                    axis_max,
                    axis_step,
                    glyph_value,
                    ..
                } => {
                    // Readable: on a tick or halfway (pictograms: whole or half glyphs).
                    for v in values {
                        let unit = glyph_value.unwrap_or(*axis_step);
                        assert!(v * 2 % unit == 0 && v <= axis_max, "{v} unreadable");
                    }
                    (categories, values)
                }
                Figure::Table {
                    categories, values, ..
                } => (categories, values),
                f => panic!("{f:?}"),
            };
            let body = e.strip_suffix(" = ?").unwrap();
            let mut sign = 1.0;
            let mut total = 0.0;
            for t in body.split(' ') {
                match t {
                    "+" => sign = 1.0,
                    "−" => sign = -1.0,
                    c => {
                        let j = cats.iter().position(|x| x == c).unwrap();
                        total += sign * vals[j] as f64;
                    }
                }
            }
            n(total)
        }
        "pie_charts" => {
            let Some(Figure::PieChart { sectors, .. }) = fig else {
                panic!()
            };
            assert_eq!(sectors.iter().map(|s| s.angle).sum::<i64>(), 360);
            let (people, rest) = match e.strip_prefix("n = ") {
                Some(r) => {
                    let (p, rest) = r.split_once(" → ").unwrap();
                    (Some(num(p).unwrap()), rest)
                }
                None => (None, e),
            };
            let label = rest.trim_end_matches(" = ?%").trim_end_matches(" = ?");
            for s in sectors.iter().filter(|s| s.label == label) {
                assert!(s.text.is_none(), "asked sector shows its value: {e}");
            }
            let share: f64 = sectors
                .iter()
                .filter(|s| s.label == label)
                .map(|s| s.angle)
                .sum::<i64>() as f64
                / 360.0;
            n(match people {
                Some(p) => share * p,
                None if rest.ends_with("?%") => share * 100.0,
                None => share,
            })
        }
        "probability_basic" => {
            if e.starts_with("🎲 → P") {
                let ev = event(en);
                let faces: Vec<i64> = (1..=6).collect();
                prob(e, en, share(&faces, |f| face_ok(ev, *f)))
            } else if e.starts_with("🪙 → P") {
                let ev = event(en);
                let sides = ["heads", "tails"];
                prob(e, en, share(&sides, |s| *s == ev))
            } else if let Some((bag, asked)) = e.split_once(" → P(") {
                let c = asked.split_once(')').unwrap().0;
                prob(e, en, share(&counters(bag), |x| x == c))
            } else {
                let c = between(e, "P(", ")");
                let Some(Figure::PieChart { sectors, spinner }) = fig else {
                    panic!()
                };
                assert!(*spinner);
                // Each degree of the spinner is equally likely.
                let degrees: Vec<&str> = sectors
                    .iter()
                    .flat_map(|s| std::iter::repeat_n(s.label.as_str(), s.angle as usize))
                    .collect();
                prob(e, en, share(&degrees, |d| *d == c))
            }
        }
        "combined_events" => {
            let (exp, asked) = e.split_once(" → ").unwrap();
            // Every outcome of each part, listed.
            let parts: Option<Vec<Vec<String>>> = exp
                .split(' ')
                .map(|p| match p {
                    "🪙" => Some(vec!["heads".into(), "tails".into()]),
                    "🎲" => Some((1..=6).map(|f| f.to_string()).collect()),
                    _ => None,
                })
                .collect();
            if let Some(parts) = parts {
                let mut all: Vec<Vec<String>> = vec![vec![]];
                for p in &parts {
                    all = all
                        .iter()
                        .flat_map(|o| p.iter().map(move |x| [o.clone(), vec![x.clone()]].concat()))
                        .collect();
                }
                if asked == "n = ?" {
                    return n(all.len() as f64);
                }
                let ev = event(en);
                let heads = |o: &Vec<String>| o.iter().filter(|x| *x == "heads").count();
                let die = |o: &Vec<String>, i: usize| o[i].parse::<i64>().unwrap();
                let p = match exp {
                    "🪙 🎲" => {
                        let (face, d) = ev.split_once(" and ").unwrap();
                        share(&all, |o| o[0] == face && face_ok(d, die(o, 1)))
                    }
                    "🎲 🎲" => {
                        if ev == "the same number on both dice" {
                            share(&all, |o| o[0] == o[1])
                        } else if let Some(t) = ev.strip_prefix("a total of ") {
                            let t: i64 = t.parse().unwrap();
                            share(&all, |o| die(o, 0) + die(o, 1) == t)
                        } else {
                            let one = ev.strip_suffix(" on both dice").unwrap();
                            share(&all, |o| face_ok(one, die(o, 0)) && face_ok(one, die(o, 1)))
                        }
                    }
                    _ => match ev {
                        "two heads" => share(&all, |o| heads(o) == 2),
                        "two tails" => share(&all, |o| heads(o) == 0),
                        "one head and one tail" => share(&all, |o| heads(o) == 1),
                        "three heads" => share(&all, |o| heads(o) == 3),
                        _ => panic!("{ev}"),
                    },
                };
                return n(p);
            }
            let bag = counters(exp);
            if en.contains("both are ") {
                let c = between(en, "both are ", "?");
                let with = !en.contains("without");
                // Ordered pairs of draws (the same counter twice only when it is put back).
                let mut pairs = Vec::new();
                for i in 0..bag.len() {
                    for j in 0..bag.len() {
                        if with || i != j {
                            pairs.push((i, j));
                        }
                    }
                }
                n(share(&pairs, |(i, j)| bag[*i] == c && bag[*j] == c))
            } else {
                let ev = between(en, "that it is ", "?");
                let (a, b) = ev.split_once(" or ").unwrap();
                n(share(&bag, |x| x == a || x == b))
            }
        }
        k => panic!("{k}"),
    }
}

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(v) => num(s).is_some_and(|g| close(g, *v, 1e-9)),
        Want::Text(t) => s == t,
    }
}

#[test]
fn world_12_answers_are_independently_right() {
    let mut forms = std::collections::BTreeSet::new();
    for key in KEYS {
        for seed in 0..80 {
            let mut rng = StdRng::seed_from_u64(seed);
            for q in generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap() {
                // Interactive questions: re-solved in `interactive::tests`.
                if q.input.is_interactive() {
                    continue;
                }
                let want = solve(key, &q);
                assert!(
                    is_right(&want, &q.answer),
                    "{key}: {:?} / {:?} → {:?}",
                    q.prompt.en,
                    q.expression,
                    q.answer
                );
                if let Some(ch) = &q.choices {
                    let right: Vec<&String> = ch.iter().filter(|c| is_right(&want, c)).collect();
                    assert_eq!(right.len(), 1, "{key}: {:?} choices {ch:?}", q.expression);
                }
                assert!(q.tolerance.is_none(), "{key}: world 12 is exact");
                forms.insert((key.to_string(), q.input.as_str().to_string()));
            }
        }
    }
    // Every skill has typed and choice questions.
    for key in KEYS {
        assert!(
            forms.contains(&(key.to_string(), "choice".into())),
            "{key} {forms:?}"
        );
        assert!(
            forms.iter().any(|(k, i)| k == key && i != "choice"),
            "{key}"
        );
    }
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): world 12
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_world_12_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_12_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashSet::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..40 {
            let mut rng = StdRng::seed_from_u64(1000 + seed);
            for q in generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap() {
                // One case per (kind, input, prompt shape, expression shape), a few of each.
                let shape: String = q
                    .expression
                    .chars()
                    .map(|c| if c.is_ascii_digit() { '9' } else { c })
                    .collect();
                let prompt: String = q
                    .prompt
                    .en
                    .chars()
                    .map(|c| if c.is_ascii_digit() { '9' } else { c })
                    .collect();
                let n = per_kind.entry(q.kind.as_str()).or_insert(0);
                if !seen.insert((q.kind.as_str(), q.input.as_str(), prompt, shape)) || *n >= 40 {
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
                if q.lowest_terms {
                    m.insert("lowest_terms".into(), json!(true));
                }
                out.push(v);
            }
        }
    }
    std::fs::write(path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
}

// ---------------------------------------------------------------- cycle 24b QA fixes

fn all_questions(key: &str, seeds: u64) -> Vec<Question> {
    (0..seeds)
        .flat_map(|seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
        })
        .collect()
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// A fraction written `a/b` (lowest terms) as its value; a whole number as itself.
fn frac(s: &str) -> f64 {
    match s.split_once('/') {
        Some((a, b)) => {
            let (a, b): (i64, i64) = (a.parse().unwrap(), b.parse().unwrap());
            assert!(gcd(a, b) == 1 && b > 1, "{s} is not in lowest terms");
            a as f64 / b as f64
        }
        None => s.parse().unwrap(),
    }
}

#[test]
fn likelihood_bands_are_unambiguous() {
    use super::world12::{likelihood_of, likelihood_ok};
    use crate::diagnosis::problem::q;
    // 4/7 is neither "even chance" nor clearly "likely": never asked.
    for (n, d, ok) in [
        (0, 5, true),
        (5, 5, true),
        (1, 2, true),
        (4, 7, false),
        (3, 7, false),
        (5, 11, false),
        (2, 5, true),
        (3, 5, true),
        (1, 10, true),
        (1, 12, false),
        (11, 12, false),
        (9, 10, true),
        (5, 8, true),
        (3, 8, true),
    ] {
        assert_eq!(likelihood_ok(q(n, d)), ok, "{n}/{d}");
    }
    assert_eq!(likelihood_of(q(2, 5)), "unlikely");
    assert_eq!(likelihood_of(q(3, 5)), "likely");
    let mut asked = 0;
    for key in ["probability_basic", "combined_events"] {
        for question in all_questions(key, 400) {
            if question
                .choices
                .as_deref()
                .is_some_and(|c| c.len() == 5 && c[0] == "impossible" && c[4] == "certain")
            {
                asked += 1;
                // `prob` (in `solve`) asserts the band while re-solving.
                let want = solve(key, &question);
                assert!(
                    is_right(&want, &question.answer),
                    "{:?}",
                    question.expression
                );
            }
        }
    }
    assert!(asked > 100, "{asked} likelihood questions");
}

/// The choices of a pie-chart question, as numbers, with the angle each sector would have.
#[test]
fn pie_distractors_differ_visibly() {
    let mut checked = [0; 3];
    for q in all_questions("pie_charts", 300) {
        let Some(ch) = &q.choices else { continue };
        let e = q.expression.as_str();
        let ans = if e.starts_with("n = ") {
            // A count of people: strictly between 0 and the people asked.
            let people: i64 = between(e, "n = ", " →").parse().unwrap();
            for c in ch {
                let v: i64 = c.parse().unwrap();
                assert!(0 < v && v < people, "{e}: {c} of {people} people");
            }
            checked[2] += 1;
            continue;
        } else if e.ends_with("?%") {
            checked[1] += 1;
            for c in ch {
                let v: f64 = c.parse().unwrap();
                assert!(0.0 < v && v < 100.0, "{e}: {c}%");
            }
            ch.iter()
                .map(|c| c.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        } else {
            checked[0] += 1;
            // Fractions of the circle in lowest terms, as angles.
            ch.iter()
                .map(|c| {
                    let v = frac(c);
                    assert!(0.0 < v && v < 1.0, "{e}: {c}");
                    v * 360.0
                })
                .collect()
        };
        let gap = if e.ends_with("?%") { 6.0 } else { 20.0 };
        for (i, a) in ans.iter().enumerate() {
            for b in &ans[i + 1..] {
                assert!(
                    (a - b).abs() >= gap - 1e-9,
                    "{e}: choices {ch:?} too close to tell apart"
                );
            }
        }
        assert_eq!(ch.len(), 4);
    }
    assert!(checked.iter().all(|n| *n > 50), "{checked:?}");
}

#[test]
fn probability_distractors_are_plausible() {
    let mut kinds = [0; 3];
    for key in ["probability_basic", "combined_events", "pie_charts"] {
        for q in all_questions(key, 300) {
            let Some(ch) = &q.choices else { continue };
            if q.input.is_interactive()
                || ch.iter().any(|c| c == "impossible")
                || q.expression.contains("n = ?")
                || q.expression.contains("n = ")
            {
                continue;
            }
            let e = q.expression.as_str();
            let a = q.answer.as_str();
            let pct = e.ends_with("?%");
            for c in ch {
                if pct {
                    let v: i64 = c.parse().unwrap_or_else(|_| panic!("{e}: {c}"));
                    assert!((0..=100).contains(&v), "{e}: {c}% as a percentage");
                    kinds[0] += 1;
                } else if a.contains('.') {
                    let v: f64 = c.parse().unwrap_or_else(|_| panic!("{e}: {c}"));
                    assert!((0.0..=1.0).contains(&v), "{e}: {c} as a probability");
                    kinds[1] += 1;
                } else if a.contains('/') || key != "pie_charts" {
                    let v = frac(c);
                    assert!((0.0..=1.0).contains(&v), "{e}: {c} as a probability");
                    kinds[2] += 1;
                }
            }
            assert_eq!(ch.len(), 4, "{e}: {ch:?}");
        }
    }
    assert!(kinds.iter().all(|n| *n > 100), "{kinds:?}");
}

#[test]
fn bar_chart_axes_are_ticks_of_their_step() {
    let mut seen = 0;
    for q in all_questions("read_charts", 300) {
        let Some(Figure::BarChart {
            values,
            axis_max,
            axis_step,
            glyph_value,
            ..
        }) = &q.figure
        else {
            continue;
        };
        seen += 1;
        let top = *values.iter().max().unwrap();
        assert!(
            *axis_step > 0 && axis_max % axis_step == 0,
            "{axis_max} / {axis_step}"
        );
        assert!(axis_max > &top, "{axis_max} cuts off {top}");
        assert!(axis_max / axis_step <= 10, "{} ticks", axis_max / axis_step);
        // The labelled ticks 0, step, 2·step … reach exactly axis_max, and every value is on a
        // tick or halfway (pictogram: whole or half glyphs).
        for v in values {
            assert!(
                v * 2 % glyph_value.unwrap_or(*axis_step) == 0,
                "{v} unreadable"
            );
        }
    }
    assert!(seen > 100);
}

#[test]
fn chart_categories_have_names_in_five_languages() {
    let mut seen = [0; 3];
    for key in ["read_charts", "pie_charts", "probability_basic"] {
        for q in all_questions(key, 200) {
            let check = |n: &crate::l10n::L10n| {
                for t in [&n.en, &n.es, &n.eu, &n.ca, &n.gl] {
                    assert!(!t.is_empty() && !t.contains('\''), "{n:?}");
                }
            };
            match &q.figure {
                Some(Figure::BarChart {
                    categories,
                    category_names,
                    ..
                })
                | Some(Figure::Table {
                    categories,
                    category_names,
                    ..
                }) => {
                    assert_eq!(categories.len(), category_names.len());
                    category_names.iter().for_each(check);
                    // Distinct categories have distinct names.
                    let ens: std::collections::HashSet<_> =
                        category_names.iter().map(|n| &n.en).collect();
                    assert_eq!(ens.len(), categories.len());
                    seen[0] += 1;
                }
                Some(Figure::PieChart { sectors, spinner }) => {
                    for s in sectors {
                        let number = s.label.chars().all(|c| c.is_ascii_digit());
                        assert_eq!(s.name.is_none(), number, "{s:?}");
                        s.name.iter().for_each(check);
                    }
                    seen[1 + usize::from(*spinner)] += 1;
                }
                _ => {}
            }
        }
    }
    assert!(seen.iter().all(|n| *n > 20), "{seen:?}");
}
