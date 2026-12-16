//! Cycle 26 skills: every generated answer re-solved independently of the generators and of
//! `diagnosis::extra`, from what the client receives (expression, English prompt, figure),
//! plus the figure invariants (docs/API.md "Figures", "Cycle 26 skills notation").

use super::{generate, Question};
use crate::answer::{parse_point, parse_time};
use crate::figure::{Figure, LineKind, EURO_ITEMS};
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};

const KEYS: [&str; 5] = [
    "money_change",
    "time_clock",
    "measurement_units",
    "sequences",
    "transformations",
];

#[derive(Debug)]
enum Want {
    Num(f64),
    /// Minutes past 12 on a 12-hour face.
    Time(i64),
    Point(i64, i64),
    Text(String),
    /// A formula `a(n)` that must give these terms for n = 1, 2, …
    Rule(Vec<f64>),
}

fn num(s: &str) -> f64 {
    fval(s.trim(), None).unwrap_or_else(|| panic!("not a number: {s:?}"))
}

fn euros(s: &str) -> f64 {
    num(s
        .trim()
        .strip_suffix('€')
        .unwrap_or_else(|| panic!("{s:?}"))
        .trim())
}

/// `3:40` → minutes past 12.
fn clock(s: &str) -> i64 {
    let (h, m) = s.trim().split_once(':').unwrap();
    let h: i64 = h.parse().unwrap();
    assert!((1..=12).contains(&h), "{s}");
    (h % 12) * 60 + m.parse::<i64>().unwrap()
}

/// `25 min`, `2 h`, `1 h 35 min` → minutes.
fn minutes(s: &str) -> f64 {
    let mut total = 0.0;
    let w: Vec<&str> = s.split_whitespace().collect();
    for pair in w.chunks(2) {
        let v = num(pair[0]);
        total += match pair[1] {
            "h" => v * 60.0,
            "min" => v,
            u => panic!("unit {u:?} in {s:?}"),
        };
    }
    total
}

/// One measurement in grams, millimetres, millilitres or minutes, with its kind.
fn measure(s: &str) -> (f64, char) {
    let s = s.trim();
    if s.ends_with(" min") && s.contains(" h ") {
        return (minutes(s), 't');
    }
    let (v, u) = s.rsplit_once(' ').unwrap();
    let (f, kind) = match u {
        "mm" => (1.0, 'l'),
        "cm" => (10.0, 'l'),
        "m" => (1000.0, 'l'),
        "km" => (1e6, 'l'),
        "g" => (1.0, 'm'),
        "kg" => (1000.0, 'm'),
        "ml" => (1.0, 'v'),
        "l" => (1000.0, 'v'),
        "min" => (1.0, 't'),
        "h" => (60.0, 't'),
        _ => panic!("unit {u:?}"),
    };
    (num(v) * f, kind)
}

fn unit_factor(u: &str) -> f64 {
    measure(&format!("1 {u}")).0
}

fn ints(s: &str) -> Vec<f64> {
    s.split(", ").map(num).collect()
}

/// `a(n)` written `3n + 2`, `n − 4`, `−2n + 20` at n = k.
fn rule_at(rule: &str, k: f64) -> Option<f64> {
    let (coef, rest) = rule.trim().split_once('n')?;
    let coef = match coef {
        "" => "1",
        "−" => "(0 − 1)",
        c => c,
    };
    fval(&format!("{coef} × {k}{rest}"), None)
}

/// The image of p under the transformation the English prompt describes. Read by words, not by
/// the shapes the generator writes.
fn transform(en: &str, (x, y): (i64, i64)) -> (i64, i64) {
    let words: Vec<String> = en
        .split(|c: char| c.is_whitespace() || c == ',' || c == '.' || c == '?')
        .filter(|w| !w.is_empty())
        .map(|w| w.replace('−', "-"))
        .collect();
    let w: Vec<&str> = words.iter().map(String::as_str).collect();
    let n_before = |i: usize| -> i64 { w[i - 2].parse().unwrap() };
    match w[0] {
        "Translate" => {
            let (mut dx, mut dy) = (0, 0);
            for (i, word) in w.iter().enumerate() {
                match *word {
                    "right" => dx += n_before(i),
                    "left" => dx -= n_before(i),
                    "up" => dy += n_before(i),
                    "down" => dy -= n_before(i),
                    _ => {}
                }
            }
            (x + dx, y + dy)
        }
        "Reflect" => {
            let i = w.iter().position(|s| *s == "in").unwrap();
            match (w[i + 1], w[i + 2]) {
                ("the", "x-axis") => (x, -y),
                ("the", "y-axis") => (-x, y),
                ("the", "line") => {
                    let k: i64 = w[i + 5].parse().unwrap();
                    assert_eq!(w[i + 4], "=");
                    if w[i + 3] == "x" {
                        (2 * k - x, y)
                    } else {
                        (x, 2 * k - y)
                    }
                }
                other => panic!("reflection {other:?}: {en}"),
            }
        }
        "Rotate" => {
            assert!(en.contains("about the origin"), "{en}");
            if en.contains("180°") {
                (-x, -y)
            } else if en.contains("90° clockwise") {
                (y, -x)
            } else if en.contains("90° anticlockwise") {
                (-y, x)
            } else {
                panic!("rotation: {en}")
            }
        }
        _ => panic!("transformation: {en}"),
    }
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.trim();
    let en = q.prompt.en.as_str();
    match key {
        "money_change" => {
            if e == "? €" {
                let Some(Figure::Coins { items }) = &q.figure else {
                    panic!("{e}: no coins")
                };
                return Want::Num(items.iter().sum::<i64>() as f64 / 100.0);
            }
            let body = e.strip_suffix("= ?").unwrap().trim();
            if let Some((a, b)) = body.split_once(" ÷ ") {
                let k = euros(a) / euros(b);
                assert!(close(k, k.round(), 1e-9), "{e}");
                return Want::Num(k.round());
            }
            if let Some((a, b)) = body.split_once(" − ") {
                return Want::Num(euros(a) - euros(b));
            }
            Want::Num(body.split(" + ").map(euros).sum())
        }
        "time_clock" => {
            if let Some((a, b)) = e.split_once(" → ") {
                let b = b.strip_suffix(" = ? min").unwrap();
                return Want::Num((clock(b) - clock(a)) as f64);
            }
            let start = match &q.figure {
                Some(Figure::Clock { hour, minute }) => (hour % 12) * 60 + minute,
                _ => clock(e.split(' ').next().unwrap()),
            };
            if e == "?" {
                return Want::Time(start);
            }
            let body = e.strip_suffix(" = ?").unwrap();
            let (op, d) = if let Some(i) = body.find("+ ") {
                (1, &body[i + 2..])
            } else {
                let i = body.find("− ").unwrap();
                (-1, &body[i + 3..])
            };
            Want::Time((start + op * minutes(d) as i64).rem_euclid(720))
        }
        "measurement_units" => {
            if let Some((lhs, unit)) = e.split_once(" = ? ") {
                let f = unit_factor(unit);
                let v = if let Some((a, b)) = lhs.split_once(" + ") {
                    measure(a).0 + measure(b).0
                } else if let Some((a, b)) = lhs.split_once(" − ") {
                    measure(a).0 - measure(b).0
                } else {
                    measure(lhs).0
                };
                return Want::Num(v / f);
            }
            let items: Vec<&str> = e.split(", ").collect();
            let vals: Vec<(f64, char)> = items.iter().map(|s| measure(s)).collect();
            assert!(vals.iter().all(|v| v.1 == vals[0].1), "{e}: mixed kinds");
            let most = ["longest", "heaviest"].iter().any(|w| en.contains(w));
            assert!(
                most || ["shortest", "lightest"].iter().any(|w| en.contains(w)),
                "{en}"
            );
            let best =
                vals.iter()
                    .map(|v| v.0)
                    .fold(if most { f64::MIN } else { f64::MAX }, |a, b| {
                        if most {
                            a.max(b)
                        } else {
                            a.min(b)
                        }
                    });
            let hits: Vec<&&str> = items
                .iter()
                .zip(&vals)
                .filter(|(_, v)| close(v.0, best, 1e-9))
                .map(|(s, _)| s)
                .collect();
            assert_eq!(hits.len(), 1, "{e}: tie");
            Want::Text(hits[0].to_string())
        }
        "sequences" => {
            if let Some(t) = e.strip_suffix(" → a(n) = ?") {
                return Want::Rule(ints(t));
            }
            if let Some(rest) = e.strip_prefix("a(n) = ") {
                let (rule, tail) = rest.split_once(" → ").unwrap();
                if let Some(k) = tail.strip_prefix("a(") {
                    let k = num(k.strip_suffix(") = ?").unwrap());
                    return Want::Num(rule_at(rule, k).unwrap());
                }
                // `3n + 2 = 47 → n = ?`: try n = 1, 2, …
                let (rule, val) = rule.rsplit_once(" = ").unwrap();
                let val = num(val);
                let k = (1..=1000)
                    .find(|k| close(rule_at(rule, *k as f64).unwrap(), val, 1e-9))
                    .unwrap_or_else(|| panic!("{e}: no n"));
                return Want::Num(k as f64);
            }
            let parts: Vec<&str> = e.split(", ").collect();
            let hole = parts.iter().position(|p| *p == "?").unwrap();
            let known: Vec<(usize, f64)> = parts
                .iter()
                .enumerate()
                .filter(|(_, p)| **p != "?")
                .map(|(i, p)| (i, num(p)))
                .collect();
            // Arithmetic (same differences) or geometric (same ratios), checked on all terms.
            let (i0, a0) = known[0];
            let (i1, a1) = known[1];
            let d = (a1 - a0) / (i1 - i0) as f64;
            if known
                .iter()
                .all(|(i, a)| close(*a, a0 + d * (*i - i0) as f64, 1e-9))
            {
                return Want::Num(a0 + d * (hole as f64 - i0 as f64));
            }
            assert_eq!(hole, parts.len() - 1, "{e}");
            let r = a1 / a0;
            assert!(
                known.windows(2).all(|w| close(w[1].1, w[0].1 * r, 1e-9)),
                "{e}"
            );
            Want::Num(known.last().unwrap().1 * r)
        }
        "transformations" => {
            let (pts, asked) = e.split_once(" → ").unwrap();
            let name = asked.strip_suffix("′ = ?").unwrap();
            let i = pts.find(&format!("{name}(")).unwrap();
            let rest = &pts[i + name.len()..];
            let p = parse_point(&rest[..=rest.find(')').unwrap()].replace('−', "-")).unwrap();
            let (x, y) = transform(en, p);
            Want::Point(x, y)
        }
        _ => unreachable!(),
    }
}

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(v) => fval(&s.replace('-', "−"), None).is_some_and(|g| close(g, *v, 1e-9)),
        Want::Time(m) => parse_time(s) == Some(*m),
        Want::Point(x, y) => parse_point(&s.replace('−', "-")) == Some((*x, *y)),
        Want::Text(t) => s == t,
        Want::Rule(terms) => terms
            .iter()
            .enumerate()
            .all(|(i, t)| rule_at(s, (i + 1) as f64).is_some_and(|v| close(v, *t, 1e-9))),
    }
}

/// Figure invariants: clock hands on the face, euro coins and notes largest first, the grid
/// window fixed and never showing the image asked for.
fn check_figure(key: &str, q: &Question, want: &Want) {
    let ctx = format!("{key}: {:?} {:?}", q.expression, q.figure);
    match (&q.figure, key) {
        (Some(Figure::Clock { hour, minute }), "time_clock") => {
            assert!((1..=12).contains(hour) && (0..60).contains(minute), "{ctx}");
            assert!(
                q.expression == "?" || q.expression.starts_with(['+', '−']),
                "{ctx}"
            );
        }
        (None, "time_clock") => assert!(q.expression.contains(':'), "{ctx}"),
        (Some(Figure::Coins { items }), "money_change") => {
            assert_eq!(q.expression, "? €", "{ctx}");
            assert!((1..=10).contains(&items.len()), "{ctx}");
            assert!(items.iter().all(|c| EURO_ITEMS.contains(c)), "{ctx}");
            assert!(items.windows(2).all(|w| w[0] >= w[1]), "{ctx}");
        }
        (None, "money_change") => assert_ne!(q.expression, "? €", "{ctx}"),
        (
            Some(Figure::Graph {
                x_range,
                y_range,
                points,
                lines,
                polygons,
                poly,
                ..
            }),
            "transformations",
        ) => {
            assert_eq!((*x_range, *y_range), ([-6, 6], [-6, 6]), "{ctx}");
            assert!(poly.is_none(), "{ctx}");
            let Want::Point(ax, ay) = want else {
                unreachable!()
            };
            assert!(ax.abs() <= 6 && ay.abs() <= 6, "image off the grid {ctx}");
            for p in points {
                assert!(p.x.abs() <= 6.0 && p.y.abs() <= 6.0, "{ctx}");
                assert!(
                    !p.label.as_deref().unwrap_or("").contains('′'),
                    "image drawn {ctx}"
                );
            }
            // The mirror line of "in the line x = k" is drawn; no other line.
            let en = &q.prompt.en;
            match en.find("in the line ") {
                Some(i) => {
                    let s = &en[i + 12..];
                    let kind = if s.starts_with('x') {
                        LineKind::Vertical
                    } else {
                        LineKind::Horizontal
                    };
                    let k = num(s[4..].split(['.', ' ']).next().unwrap());
                    assert_eq!(lines.len(), 1, "{ctx}");
                    assert_eq!(lines[0].kind, kind, "{ctx}");
                    assert!(close(lines[0].at as f64, k, 1e-9), "{ctx}");
                }
                None => assert!(lines.is_empty(), "{ctx}"),
            }
            // A triangle question draws its triangle with the named vertices.
            let tri = q.expression.matches('(').count() == 3;
            assert_eq!(polygons.len(), usize::from(tri), "{ctx}");
            if tri {
                assert_eq!(polygons[0].points.len(), 3, "{ctx}");
            }
        }
        (None, "measurement_units" | "sequences") => {}
        _ => panic!("unexpected figure {ctx}"),
    }
}

fn session(key: &str, seed: u64) -> Vec<Question> {
    let mut rng = StdRng::seed_from_u64(seed);
    generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
}

#[test]
fn cycle_26_answers_are_independently_right() {
    let mut forms = std::collections::BTreeSet::new();
    for key in KEYS {
        let mut distinct = std::collections::HashSet::new();
        for seed in 0..120 {
            for q in session(key, seed) {
                // Interactive questions: re-solved in `interactive::tests`.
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
                }
                assert!(q.tolerance.is_none(), "{key}: cycle 26 is exact");
                check_figure(key, &q, &want);
                // Typed inputs per skill (docs/API.md).
                let typed_ok = match key {
                    "money_change" | "measurement_units" => {
                        ["decimal", "integer"].contains(&q.input.as_str())
                    }
                    "time_clock" => ["time", "integer"].contains(&q.input.as_str()),
                    "sequences" => q.input.as_str() == "integer",
                    _ => q.input.as_str() == "point",
                };
                assert!(q.input.as_str() == "choice" || typed_ok, "{key}: {q:?}");
                if q.input.as_str() == "point" {
                    // The stored answer is `(x, y)` with ASCII minus.
                    let Want::Point(x, y) = want else {
                        unreachable!()
                    };
                    assert_eq!(q.answer, format!("({x}, {y})"));
                }
                distinct.insert(q.expression.clone() + &q.prompt.en);
                forms.insert((key, q.input.as_str()));
            }
        }
        assert!(
            distinct.len() >= 60,
            "{key}: only {} distinct questions",
            distinct.len()
        );
    }
    // Every skill has typed and choice questions.
    for key in KEYS {
        assert!(forms.contains(&(key, "choice")), "{key} {forms:?}");
        assert!(
            forms.iter().any(|(k, i)| *k == key && *i != "choice"),
            "{key}"
        );
    }
    for want in [(("time_clock"), "time"), ("transformations", "point")] {
        assert!(forms.contains(&want), "{want:?}");
    }
}

#[test]
fn independent_solver_reads_the_documented_examples() {
    let q = |e: &str, en: &str, fig: Option<Figure>| Question {
        expression: e.into(),
        prompt: crate::l10n::L10n::same(en),
        figure: fig,
        ..session("sequences", 0)[0].clone()
    };
    let r = |k: &str, q: &Question, a: &str| assert!(is_right(&solve(k, q), a), "{k}: {a}");
    r("money_change", &q("1.25 € + 0.80 € = ?", "", None), "2.05");
    r("money_change", &q("5.00 € − 3.65 € = ?", "", None), "1.35");
    r("money_change", &q("1.40 € ÷ 0.20 € = ?", "", None), "7");
    r(
        "money_change",
        &q(
            "? €",
            "",
            Some(Figure::Coins {
                items: vec![200, 50, 5],
            }),
        ),
        "2.55",
    );
    let clock = Some(Figure::Clock {
        hour: 3,
        minute: 40,
    });
    r("time_clock", &q("?", "", clock.clone()), "3:40");
    r("time_clock", &q("+ 25 min = ?", "", clock), "4:05");
    r("time_clock", &q("4:10 − 50 min = ?", "", None), "3:20");
    r("time_clock", &q("12:20 − 30 min = ?", "", None), "11:50");
    r("time_clock", &q("2:45 → 4:10 = ? min", "", None), "85");
    r(
        "measurement_units",
        &q("2 h 15 min = ? min", "", None),
        "135",
    );
    r(
        "measurement_units",
        &q("1.2 kg + 350 g = ? g", "", None),
        "1550",
    );
    r(
        "measurement_units",
        &q("1.2 m, 115 cm, 1050 mm", "Which is the shortest?", None),
        "1050 mm",
    );
    r(
        "sequences",
        &q("a(n) = 3n + 2 = 47 → n = ?", "", None),
        "15",
    );
    r(
        "sequences",
        &q("18, 16, 14, 12 → a(n) = ?", "", None),
        "−2n + 20",
    );
    r("sequences", &q("2, 6, 18, ?", "", None), "54");
    r(
        "transformations",
        &q(
            "A(1, 1), B(4, 1), C(1, 3) → B′ = ?",
            "Reflect triangle ABC in the line y = −1. What are the coordinates of B′?",
            None,
        ),
        "(4, −3)",
    );
    r(
        "transformations",
        &q(
            "A(2, 3) → A′ = ?",
            "Translate A 4 units left and 2 units up. What are the coordinates of A′?",
            None,
        ),
        "(-2, 5)",
    );
    assert!(!is_right(
        &solve("sequences", &q("5, 8, 11, 14 → a(n) = ?", "", None)),
        "5n + 3"
    ));
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): cycle 26
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_cycle_26_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_cycle_26_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashSet::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..60 {
            for q in session(key, 2000 + seed) {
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

/// Cycle 26 QA: prompts are localized prose (decimal comma in es/eu/ca/gl, point in en), while
/// expression, choices and answer keep the canonical `.`; the image prime is U+2032 everywhere.
#[test]
fn prompts_use_locale_decimals_and_prime_is_u2032() {
    let ascii_decimal = |s: &str| {
        let c: Vec<char> = s.chars().collect();
        (1..c.len().saturating_sub(1))
            .any(|i| c[i] == '.' && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit())
    };
    let mut commas = 0;
    let mut primes = 0;
    let keys = KEYS.iter().chain(
        [
            "mean_median_mode",
            "range_spread",
            "read_charts",
            "pie_charts",
        ]
        .iter(),
    );
    for key in keys {
        for seed in 0..120u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for q in generate(key, &mut rng, 10).unwrap() {
                for (loc, t) in [
                    ("es", &q.prompt.es),
                    ("eu", &q.prompt.eu),
                    ("ca", &q.prompt.ca),
                    ("gl", &q.prompt.gl),
                ] {
                    assert!(!ascii_decimal(t), "{key} {loc}: {t}");
                    if t.contains(|c: char| c.is_ascii_digit()) && t.contains(',') {
                        commas += 1;
                    }
                }
                let mut all = vec![
                    q.prompt.en.clone(),
                    q.prompt.es.clone(),
                    q.expression.clone(),
                    q.choices.clone().unwrap_or_default().join("|"),
                ];
                if let Some(e) = &q.explanation {
                    all.extend(e.all().map(String::from));
                }
                if let Some(f) = &q.figure {
                    all.push(serde_json::to_string(f).unwrap());
                }
                for t in &all {
                    assert!(
                        !t.contains('´')
                            && !t.contains("A'")
                            && !t.contains("B'")
                            && !t.contains("C'"),
                        "{key}: {t}"
                    );
                    primes += t.matches('′').count();
                }
            }
        }
    }
    assert!(commas > 0 && primes > 0);
}

#[test]
fn sequences_which_position_wording() {
    let mut seen = false;
    for seed in 0..200u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        for q in generate("sequences", &mut rng, 10).unwrap() {
            assert!(!q.prompt.en.contains("Find n"), "{}", q.prompt.en);
            if q.prompt.en.starts_with("For which position n is a(n)") {
                seen = true;
                assert!(q.prompt.es.starts_with("¿Para qué posición n"));
            }
        }
    }
    assert!(seen);
}
