//! Cycle 21: invariants of the interactive variants, checked against an independent re-solver
//! (`crate::testmath`) for every eligible skill, every position and many seeds.

use super::*;
use crate::answer::check_answer_tol;
use crate::curriculum::WORLDS;
use crate::generators::{
    generate, generate_at, has_interactive, GENERATOR_KEYS, QUESTIONS_PER_SESSION,
};
use crate::interactive::{self as ia, decode, line_ticks};
use crate::session_rules::{question_fingerprint, same_answer, SessionRules};
use crate::testmath::{
    close, deriv, func, fval, item_value, solve_linear, solve_match, solve_order, tick_of,
};
use rand::{rngs::StdRng, SeedableRng};

type Variant = fn(&mut StdRng, usize, usize) -> Question;

/// The final skill → kinds mapping (docs/API.md "Interactive questions").
const MAPPING: &[(&str, &[&str])] = &[
    ("count_to_20", &["number_line"]),
    ("before_after", &["number_line"]),
    ("compare_numbers", &["order"]),
    ("place_value", &["order"]),
    ("times_tables_2_5_10", &["match"]),
    ("times_tables", &["match"]),
    ("division_facts", &["match"]),
    ("fraction_of_shape", &["number_line"]),
    ("equivalent_fractions", &["match"]),
    ("compare_fractions", &["order"]),
    ("decimals_fractions", &["order", "number_line"]),
    ("percent_to_fraction_decimal", &["match"]),
    ("compare_integers", &["order"]),
    ("add_sub_integers", &["number_line"]),
    ("powers", &["order"]),
    ("square_roots", &["order"]),
    ("evaluate_expressions", &["match"]),
    ("one_step_equations", &["match"]),
    ("function_values", &["match"]),
    ("special_angles", &["match"]),
    ("derivative_power_rule", &["match"]),
    ("mean_median_mode", &["order"]),
    ("probability_basic", &["match", "order", "number_line"]),
    ("combined_events", &["match"]),
    ("money_change", &["match", "order"]),
    ("time_clock", &["match", "order"]),
    ("measurement_units", &["match", "order"]),
    ("sequences", &["match", "number_line"]),
    ("transformations", &["match"]),
    ("line_equations", &["match"]),
    ("vectors_basic", &["match"]),
    ("vector_length_dot", &["match"]),
    ("powers_exponent_rules", &["match"]),
    ("log_basics", &["match"]),
    ("exponential_equations", &["match"]),
    ("product_quotient_rule", &["match"]),
    ("chain_rule", &["match"]),
    ("area_under_curve", &["match"]),
    ("sets_venn", &["match"]),
    ("logic_truth_tables", &["match"]),
    ("matrix_operations", &["match"]),
    ("matrix_multiplication", &["match"]),
    ("determinants_systems", &["match"]),
    ("higher_degree_equations", &["match"]),
    ("biquadratic_equations", &["match"]),
    ("rational_equations", &["match"]),
    ("function_domain", &["match"]),
    ("limits_infinity", &["match"]),
    ("asymptotes", &["match"]),
    ("linear_programming", &["match"]),
];

fn variant(key: &str) -> Variant {
    match key {
        "count_to_20" => count_to_20,
        "before_after" => before_after,
        "compare_numbers" => compare_numbers,
        "place_value" => place_value,
        "times_tables_2_5_10" => times_tables_2_5_10,
        "times_tables" => times_tables,
        "division_facts" => division_facts,
        "fraction_of_shape" => fraction_of_shape,
        "equivalent_fractions" => equivalent_fractions,
        "compare_fractions" => compare_fractions,
        "decimals_fractions" => decimals_fractions,
        "percent_to_fraction_decimal" => percent_to_fraction_decimal,
        "compare_integers" => compare_integers,
        "add_sub_integers" => add_sub_integers,
        "powers" => powers,
        "square_roots" => square_roots,
        "evaluate_expressions" => evaluate_expressions,
        "one_step_equations" => one_step_equations,
        "function_values" => function_values,
        "special_angles" => special_angles,
        "derivative_power_rule" => derivative_power_rule,
        "mean_median_mode" => stats_mean_median_mode,
        "probability_basic" => stats_probability_basic,
        "combined_events" => stats_combined_events,
        "money_change" => extra_money_change,
        "time_clock" => extra_time_clock,
        "measurement_units" => extra_measurement_units,
        "sequences" => extra_sequences,
        "transformations" => extra_transformations,
        "line_equations" => coord_line_equations,
        "vectors_basic" => coord_vectors_basic,
        "vector_length_dot" => coord_vector_length_dot,
        "powers_exponent_rules" => exp_powers,
        "log_basics" => exp_logs,
        "exponential_equations" => exp_equations,
        "product_quotient_rule" => calc_products,
        "chain_rule" => calc_chain,
        "area_under_curve" => calc_integrals,
        "sets_venn" => lm_sets,
        "logic_truth_tables" => lm_logic,
        "matrix_operations" => lm_matrix_operations,
        "matrix_multiplication" => lm_matrix_multiplication,
        "determinants_systems" => lm_determinants,
        "higher_degree_equations" => alg3_solutions,
        "biquadratic_equations" => alg3_counts,
        "rational_equations" => alg3_excluded,
        "function_domain" => fun_domains,
        "limits_infinity" => fun_limits,
        "asymptotes" => fun_asymptotes,
        "linear_programming" => lp_values,
        _ => panic!("no variant for {key}"),
    }
}

/// Every interactive question of every eligible skill: `(key, position, question)`.
fn all_variants(seeds: u64) -> Vec<(&'static str, usize, Question)> {
    let mut out = Vec::new();
    for (key, _) in MAPPING {
        let f = variant(key);
        for seed in 0..seeds {
            let mut rng = StdRng::seed_from_u64(seed);
            for i in 0..QUESTIONS_PER_SESSION {
                out.push((*key, i, f(&mut rng, i, QUESTIONS_PER_SESSION)));
            }
        }
    }
    out
}

#[test]
fn mapping_matches_the_generator_table() {
    for key in GENERATOR_KEYS {
        assert_eq!(
            has_interactive(key),
            MAPPING.iter().any(|(k, _)| k == key),
            "{key}"
        );
    }
    for (key, _) in MAPPING {
        assert!(
            WORLDS.iter().flat_map(|w| w.skills).any(|s| s.key == *key),
            "{key}"
        );
    }
}

#[test]
fn every_variant_makes_its_kinds() {
    let qs = all_variants(60);
    for (key, kinds) in MAPPING {
        for k in *kinds {
            assert!(
                qs.iter()
                    .any(|(kk, _, q)| kk == key && q.kind.as_str() == *k),
                "{key}: never {k}"
            );
        }
        assert!(qs
            .iter()
            .filter(|(kk, _, _)| kk == key)
            .all(|(_, _, q)| kinds.contains(&q.kind.as_str())));
    }
}

/// World 12: the counts of a bag `3 🔴, 5 🟦` (independent reading of the expression).
fn bag_counts(e: &str) -> Vec<(String, f64)> {
    e.split(", ")
        .map(|p| {
            let (k, c) = p.split_once(' ').unwrap();
            (c.to_string(), k.parse().unwrap())
        })
        .collect()
}

/// World 12: the value of an emoji item (a counter of the bag in `expression`, or an
/// experiment of coins and dice = its number of outcomes).
fn stats_item(key: &str, q: &Question, item: &str) -> f64 {
    if key == "combined_events" {
        return item
            .split(' ')
            .map(|p| match p {
                "🪙" => 2.0,
                "🎲" => 6.0,
                _ => panic!("{p:?}"),
            })
            .product();
    }
    let bag = bag_counts(q.expression.split(" → ").next().unwrap());
    let total: f64 = bag.iter().map(|b| b.1).sum();
    bag.iter().find(|b| b.0 == item).unwrap().1 / total
}

/// Cycle 26: an independent reading of one item (cents, minutes, base units, the first two
/// terms of a sequence, a point as `100x + y`).
fn extra_item(key: &str, q: &Question, s: &str) -> f64 {
    let num = |t: &str| item_value(t).unwrap_or_else(|| panic!("{key}: {t:?}"));
    let minutes = |t: &str| -> f64 {
        match t.split(' ').collect::<Vec<_>>().as_slice() {
            [m, "min"] => num(m),
            [h, "h"] => num(h) * 60.0,
            [h, "h", m, "min"] => num(h) * 60.0 + num(m),
            _ => panic!("{key}: duration {t:?}"),
        }
    };
    let clock = |t: &str| crate::answer::parse_time(t).unwrap_or_else(|| panic!("{t:?}")) as f64;
    match key {
        "money_change" => s
            .split(" + ")
            .map(|c| (num(c.strip_suffix(" €").unwrap()) * 100.0).round())
            .sum(),
        "time_clock" => {
            if let Some((t, d)) = s.split_once(" + ") {
                (clock(t) + minutes(d)).rem_euclid(720.0)
            } else if let Some((t, d)) = s.split_once(" − ") {
                (clock(t) - minutes(d)).rem_euclid(720.0)
            } else if s.contains(':') {
                clock(s)
            } else {
                minutes(s)
            }
        }
        "measurement_units" => {
            let (n, u) = s.split_once(' ').unwrap();
            let size = match u {
                "mm" | "g" | "ml" | "min" => 1.0,
                "cm" => 10.0,
                "m" | "kg" | "l" => 1000.0,
                "km" => 1e6,
                "h" => 60.0,
                _ => panic!("{key}: unit {u:?}"),
            };
            num(n) * size
        }
        "sequences" => {
            // `5, 8, 11` or `3n + 2`: encoded by the first two terms.
            if s.contains('n') {
                // Substitute n: `3n + 2` → `3 × 1 + 2` (a bare `n` / `−n` gets coefficient 1).
                let a = |k: i64| {
                    let (coef, rest) = s.split_once('n').unwrap();
                    let coef = match coef {
                        "" => "1",
                        "−" => "−1",
                        c => c,
                    };
                    let e = format!("{coef} × {k}{rest}").replace("−1 ×", "0 − 1 ×");
                    fval(&e, None).unwrap_or_else(|| panic!("{key}: {s:?} → {e:?}"))
                };
                a(1) * 1e4 + a(2)
            } else {
                let t: Vec<f64> = s.split(", ").map(num).collect();
                t[0] * 1e4 + t[1]
            }
        }
        "transformations" => {
            let p = if let Some(rest) = s.strip_prefix(|c: char| c.is_ascii_uppercase()) {
                // `A(2, 3)`: its image under the prompt's transformation (diagnosis parser).
                let e = format!("A{rest} → A′ = ?");
                match crate::diagnosis::extra::parse("transformations", &e, &q.prompt.en, None)
                    .and_then(|x| x.answer())
                {
                    Some(crate::diagnosis::problem::Ans::Text(t)) => {
                        crate::answer::parse_point(&t).unwrap()
                    }
                    _ => panic!("{key}: {e} / {}", q.prompt.en),
                }
            } else {
                crate::answer::parse_point(s).unwrap_or_else(|| panic!("{key}: {s:?}"))
            };
            (p.0 * 100 + p.1) as f64
        }
        _ => panic!("{key}"),
    }
}

/// World 13: an independent reading of one item (a line → its slope, a vector or a
/// calculation with the expression's u and v → `100x + y`, a vector → its length when matched
/// with lengths).
fn coord_item(key: &str, q: &Question, s: &str, left: bool) -> f64 {
    let pair = |t: &str| -> (f64, f64) {
        let (a, b) = t
            .strip_prefix('(')
            .and_then(|r| r.strip_suffix(')'))
            .and_then(|r| r.split_once(", "))
            .unwrap_or_else(|| panic!("{key}: {t:?}"));
        let n = |x: &str| -> f64 {
            x.trim()
                .replace('−', "-")
                .parse()
                .unwrap_or_else(|_| panic!("{key}: {t:?}"))
        };
        (n(a), n(b))
    };
    match key {
        "line_equations" if left => {
            let rhs = s.strip_prefix("y = ").unwrap();
            fval(rhs, Some(1.0)).unwrap() - fval(rhs, Some(0.0)).unwrap()
        }
        "vectors_basic" if left => {
            let (u, v) = q.expression.split_once("), v = ").unwrap();
            let u = pair(&format!("{})", u.strip_prefix("u = ").unwrap()));
            let v = pair(v);
            let t = s.replace(" − ", " + −");
            let (mut x, mut y) = (0.0, 0.0);
            for term in t.split(" + ") {
                let (c, var) = term.split_at(term.len() - 1);
                let k = match c {
                    "" => 1.0,
                    "−" => -1.0,
                    c => item_value(c).unwrap(),
                };
                let w = if var == "u" { u } else { v };
                x += k * w.0;
                y += k * w.1;
            }
            x * 100.0 + y
        }
        "vectors_basic" => {
            let p = pair(s);
            p.0 * 100.0 + p.1
        }
        "vector_length_dot" if left => {
            let p = pair(s);
            (p.0 * p.0 + p.1 * p.1).sqrt()
        }
        _ => item_value(s).unwrap_or_else(|| panic!("{key}: {s:?}")),
    }
}

/// World 14 left items: a power or a logarithm evaluated, or `2^x = 8` solved by bisection
/// (both sides increase or decrease with x at different rates, one crossing in [−20, 20]).
fn explog_item(key: &str, s: &str) -> f64 {
    if key != "exponential_equations" {
        return fval(s, None).unwrap_or_else(|| panic!("{key}: {s:?}"));
    }
    let (l, r) = s.split_once(" = ").unwrap();
    let f = |x: f64| fval(l, Some(x)).unwrap() - fval(r, Some(x)).unwrap();
    let (mut lo, mut hi) = (-20.0, 20.0);
    assert!(f(lo) * f(hi) < 0.0, "{s}");
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if f(lo) * f(mid) <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let x = (lo + hi) / 2.0;
    // Snap to the nearest fraction with a small denominator.
    (1..=12)
        .map(|d| (x * d as f64).round() / d as f64)
        .find(|v| (v - x).abs() < 1e-9)
        .unwrap_or(x)
}

/// Independent value of each match item: (left values, right values, tolerance).
fn match_keys(key: &str, q: &Question, m: &ia::MatchData) -> (Vec<f64>, Vec<f64>, f64) {
    if crate::diagnosis::coords::KEYS.contains(&key) {
        let left = m.left.iter().map(|s| coord_item(key, q, s, true)).collect();
        let right = m
            .right
            .iter()
            .map(|s| coord_item(key, q, s, false))
            .collect();
        return (left, right, 1e-6);
    }
    if crate::diagnosis::explog::KEYS.contains(&key) {
        let right = m.right.iter().map(|s| item_value(s).unwrap()).collect();
        let left = m.left.iter().map(|s| explog_item(key, s)).collect();
        return (left, right, 1e-9);
    }
    if crate::curriculum::EXTRA_SKILLS.contains(&key) {
        let f = |v: &Vec<String>| v.iter().map(|s| extra_item(key, q, s)).collect();
        return (f(&m.left), f(&m.right), 1e-6);
    }
    if crate::diagnosis::algebra3::KEYS.contains(&key) {
        return (
            m.left.iter().map(|s| alg3_item(key, s)).collect(),
            m.right.iter().map(|s| alg3_item(key, s)).collect(),
            1e-9,
        );
    }
    if crate::diagnosis::functions::KEYS.contains(&key) {
        let f = |v: &Vec<String>| v.iter().map(|s| function_item(key, s)).collect();
        return (f(&m.left), f(&m.right), 1e-3);
    }
    if key == "linear_programming" {
        // z = px + qy at each point.
        let z = q.expression.strip_prefix("z = ").unwrap();
        let at = |s: &String| {
            let (x, y) = crate::answer::parse_point(s).unwrap();
            let e = z
                .replace('x', &format!(" × {x}"))
                .replace('y', &format!(" × {y}"));
            let e: Vec<String> = e
                .split(" + ")
                .map(|t| t.trim_start_matches(" × ").to_string())
                .collect();
            crate::testmath::fval(&e.join(" + "), None).unwrap()
        };
        let right = m.right.iter().map(|s| s.parse().unwrap()).collect();
        return (m.left.iter().map(at).collect(), right, 1e-9);
    }
    if crate::diagnosis::logicmat::KEYS.contains(&key) {
        return w16_keys(key, q, m);
    }
    let v = |s: &String| item_value(s).unwrap_or_else(|| panic!("{key}: cannot read {s:?}"));
    if key == "area_under_curve" {
        // `∫_0^2 (3x^2) dx`: integrated numerically (Simpson is exact for cubics).
        let right: Vec<f64> = m.right.iter().map(v).collect();
        let left = m
            .left
            .iter()
            .map(|it| {
                let rest = it.strip_prefix("∫_").unwrap();
                let (a, rest) = rest.split_once('^').unwrap();
                let (b, rest) = rest.split_once(' ').unwrap();
                let body = rest
                    .strip_prefix('(')
                    .unwrap()
                    .strip_suffix(") dx")
                    .unwrap();
                crate::testmath::simpson(
                    &func(body),
                    item_value(a).unwrap(),
                    item_value(b).unwrap(),
                )
            })
            .collect();
        return (left, right, 1e-9);
    }
    if key == "derivative_power_rule" || key == "product_quotient_rule" || key == "chain_rule" {
        // f′ at a sample point vs the right function there.
        let t = 1.37;
        let right: Vec<f64> = m.right.iter().map(|g| func(g)(t)).collect();
        let left = m.left.iter().map(|f| deriv(&func(f), t)).collect();
        // Central differences of 5th powers of brackets are only good to about 1e-6.
        let tol = if key == "derivative_power_rule" {
            1e-6
        } else {
            1e-4
        };
        return (left, right, tol);
    }
    let right: Vec<f64> = m.right.iter().map(v).collect();
    let left: Vec<f64> = match key {
        "evaluate_expressions" => {
            let x = item_value(q.expression.strip_prefix("x = ").unwrap()).unwrap();
            m.left.iter().map(|e| fval(e, Some(x)).unwrap()).collect()
        }
        "one_step_equations" => m.left.iter().map(|e| solve_linear(e).unwrap()).collect(),
        "probability_basic" | "combined_events" => {
            m.left.iter().map(|e| stats_item(key, q, e)).collect()
        }
        "function_values" => {
            let body = q.expression.strip_prefix("f(x) = ").unwrap();
            m.left
                .iter()
                .map(|c| {
                    let a = item_value(c.strip_prefix("f(").unwrap().strip_suffix(')').unwrap());
                    fval(body, a).unwrap()
                })
                .collect()
        }
        _ => m.left.iter().map(v).collect(),
    };
    (left, right, 1e-9)
}

fn solve_match_tol(left: &[f64], right: &[f64], tol: f64) -> Option<Vec<usize>> {
    let snap: Vec<f64> = left
        .iter()
        .map(|l| {
            right
                .iter()
                .copied()
                .find(|r| close(*l, *r, tol))
                .unwrap_or(*l)
        })
        .collect();
    solve_match(&snap, right)
}

/// Independent value to place on the number line.
fn line_target(key: &str, q: &Question) -> f64 {
    let e = &q.expression;
    match key {
        "count_to_20" => e.chars().filter(|c| *c == '★').count() as f64,
        "before_after" => {
            if let Some(x) = e.strip_suffix(", ?") {
                item_value(x).unwrap() + 1.0
            } else {
                item_value(e.strip_prefix("?, ").unwrap()).unwrap() - 1.0
            }
        }
        "fraction_of_shape" => {
            let k = e.chars().filter(|c| *c == '■').count() as f64;
            k / e.chars().count() as f64
        }
        "probability_basic" => {
            let (bag, asked) = e.split_once(" → P(").unwrap();
            let q2 = Question {
                expression: bag.to_string(),
                ..q.clone()
            };
            stats_item(key, &q2, asked.strip_suffix(')').unwrap())
        }
        "sequences" => {
            // `5, 8, 11, 14, ?`: the next term of an arithmetic sequence.
            let t: Vec<f64> = e
                .strip_suffix(", ?")
                .unwrap()
                .split(", ")
                .map(|x| item_value(x).unwrap())
                .collect();
            let d = t[1] - t[0];
            assert!(t.windows(2).all(|w| close(w[1] - w[0], d, 1e-9)), "{e}");
            t[t.len() - 1] + d
        }
        _ => item_value(e).unwrap_or_else(|| panic!("{key}: cannot read {e:?}")),
    }
}

fn idx(s: &str) -> Vec<usize> {
    s.split(',').map(|p| p.parse().unwrap()).collect()
}

#[test]
fn interactive_questions_are_valid_and_solved_independently() {
    for (key, i, q) in all_variants(150) {
        let ctx = format!("{key} #{i}: {q:?}");
        assert_eq!(q.input.as_str(), q.kind.as_str(), "{ctx}");
        assert!(
            q.figure.is_none() && q.tolerance.is_none() && !q.lowest_terms,
            "{ctx}"
        );
        let choices = q.choices.as_deref().unwrap();
        let data = decode(q.kind.as_str(), choices).unwrap_or_else(|| panic!("{ctx}"));
        // The stored answer is right, by the same check the API runs.
        assert_eq!(
            check_answer_tol(q.input, false, &q.answer, &q.answer, Some(choices), None),
            Ok(true),
            "{ctx}"
        );
        // Explanation in all 5 languages; Catalan apostrophes are typographic.
        let ex = q.explanation.as_ref().unwrap();
        for t in ex.all().into_iter().chain(q.prompt.all()) {
            assert!(!t.trim().is_empty(), "{ctx}");
        }
        assert!(
            !ex.ca.contains('\'') && !q.prompt.ca.contains('\''),
            "{ctx}"
        );
        match data {
            Interactive::Match(m) => {
                let n = m.left.len();
                assert!((3..=4).contains(&n) && m.right.len() == n, "{ctx}");
                let mut l = m.left.clone();
                l.sort();
                l.dedup();
                let mut r = m.right.clone();
                r.sort();
                r.dedup();
                assert!(l.len() == n && r.len() == n, "duplicate items {ctx}");
                let (lv, rv, tol) = match_keys(key, &q, &m);
                // One solution, and it is the stored one.
                let sol = solve_match_tol(&lv, &rv, tol)
                    .unwrap_or_else(|| panic!("not unique {ctx} {lv:?} {rv:?}"));
                assert_eq!(idx(&q.answer), sol, "{ctx}");
                // No two right items with the same value.
                for a in 0..n {
                    for b in a + 1..n {
                        assert!(!close(rv[a], rv[b], 1e-9), "equal right values {ctx}");
                    }
                }
                // Right never in partner order.
                assert_ne!(sol, (0..n).collect::<Vec<_>>(), "identity {ctx}");
                // Another arrangement is wrong, a malformed one is rejected.
                let mut other = sol.clone();
                other.swap(0, 1);
                let other: Vec<String> = other.iter().map(usize::to_string).collect();
                assert_eq!(
                    ia::check(ia::MATCH, Some(choices), &q.answer, &other.join(",")),
                    Ok(false)
                );
                assert!(ia::check(ia::MATCH, Some(choices), &q.answer, "0").is_err());
            }
            Interactive::Order(o) => {
                let n = o.items.len();
                assert!((3..=5).contains(&n), "{ctx}");
                let vals: Vec<f64> = o
                    .items
                    .iter()
                    .map(|s| {
                        if key == "probability_basic" {
                            stats_item(key, &q, s)
                        } else if crate::curriculum::EXTRA_SKILLS.contains(&key) {
                            extra_item(key, &q, s)
                        } else {
                            item_value(s).unwrap_or_else(|| panic!("{s:?} {ctx}"))
                        }
                    })
                    .collect();
                let desc = o.direction == "desc";
                assert!(desc || o.direction == "asc");
                let sol = solve_order(&vals, desc).unwrap_or_else(|| panic!("tie {ctx}"));
                assert_eq!(idx(&q.answer), sol, "{ctx}");
                // Not already sorted (either way).
                assert_ne!(sol, (0..n).collect::<Vec<_>>(), "sorted {ctx}");
                assert_ne!(sol, (0..n).rev().collect::<Vec<_>>(), "sorted {ctx}");
                if key == "probability_basic" {
                    assert!(!desc);
                    assert_eq!(q.prompt, super::world12::likely_order_prompt());
                } else if key == "money_change" {
                    assert!(!desc);
                    assert_eq!(q.prompt, super::extra::prices_order_prompt());
                } else if key == "time_clock" {
                    assert!(!desc);
                    assert_eq!(q.prompt, super::extra::durations_order_prompt());
                } else {
                    assert_eq!(q.prompt, order_prompt(desc));
                }
                let mut rev = sol.clone();
                rev.reverse();
                let rev: Vec<String> = rev.iter().map(usize::to_string).collect();
                assert_eq!(
                    ia::check(ia::ORDER, Some(choices), &q.answer, &rev.join(",")),
                    Ok(false)
                );
            }
            Interactive::NumberLine(nl) => {
                let (_, _, ticks) = line_ticks(&nl).unwrap_or_else(|| panic!("bad line {ctx}"));
                assert!(ticks <= ia::MAX_TICKS, "{ctx}");
                let (min, step) = (item_value(&nl.min).unwrap(), item_value(&nl.step).unwrap());
                let max = item_value(&nl.max).unwrap();
                let target = line_target(key, &q);
                assert!(close(item_value(&q.answer).unwrap(), target, 1e-9), "{ctx}");
                let k = tick_of(min, step, ticks as usize, target)
                    .unwrap_or_else(|| panic!("off tick {ctx}"));
                assert!(k < ticks as usize);
                // Labels: min and max always, never the target, each on a tick.
                assert!(
                    nl.labels.contains(&nl.min) && nl.labels.contains(&nl.max),
                    "{ctx}"
                );
                for l in &nl.labels {
                    let v = item_value(l).unwrap();
                    assert!(!close(v, target, 1e-9), "target is a label {ctx}");
                    assert!(tick_of(min, step, ticks as usize, v).is_some(), "{ctx}");
                }
                assert!(min < target && target < max, "{ctx}");
                // Equivalent writings of the target are right; a label is wrong.
                assert_eq!(
                    ia::check(ia::NUMBER_LINE, Some(choices), &q.answer, &nl.min),
                    Ok(false)
                );
                assert!(ia::check(ia::NUMBER_LINE, Some(choices), &q.answer, "1/1000").is_err());
            }
        }
    }
}

/// The answer is not leaked by the shuffle: every partner position / first item position shows
/// up, none dominates.
#[test]
fn shuffles_do_not_leak_the_answer() {
    let qs = all_variants(200);
    let mut first = [0usize; 5];
    let mut total = 0;
    for (_, _, q) in &qs {
        if q.kind == Kind::Match || q.kind == Kind::Order {
            first[idx(&q.answer)[0]] += 1;
            total += 1;
        }
    }
    assert!(total > 1000);
    for c in first.iter().take(3) {
        let share = *c as f64 / total as f64;
        assert!(share > 0.15 && share < 0.5, "{first:?}");
    }
}

#[test]
fn sessions_mix_interactive_questions() {
    for key in GENERATOR_KEYS {
        let mut count = 0;
        let mut total = 0;
        for seed in 0..300u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let qs = generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap();
            let inter: Vec<bool> = qs
                .iter()
                .map(|q| ia::is_interactive(q.kind.as_str()))
                .collect();
            let n = inter.iter().filter(|b| **b).count();
            if has_interactive(key) {
                assert!(n >= 1, "{key} seed {seed}: no interactive question");
                // Never more than 2 in a row (in fact never 2).
                assert!(
                    !inter.windows(3).any(|w| w.iter().all(|b| *b)),
                    "{key} seed {seed}: 3 in a row"
                );
            } else {
                assert_eq!(n, 0, "{key}");
            }
            count += n;
            total += qs.len();
        }
        if has_interactive(key) {
            let share = count as f64 / total as f64;
            assert!((0.2..=0.35).contains(&share), "{key}: {share}");
        }
    }
}

#[test]
fn slot_positions() {
    let mut rng = StdRng::seed_from_u64(3);
    for _ in 0..200 {
        assert!(slot(&mut rng, 2) && slot(&mut rng, 6) && slot(&mut rng, 10));
        for i in [1, 3, 5, 7, 9] {
            assert!(!slot(&mut rng, i));
        }
    }
    let hits = (0..4000).filter(|_| slot(&mut rng, 4)).count();
    assert!((800..1200).contains(&hits), "{hits}");
}

/// Session rules: a match/order answer is never "the same" as a numeric one (`1,0` is not 1),
/// identity includes the items regardless of their shuffled order.
#[test]
fn session_rules_treat_index_answers_as_opaque() {
    assert!(!same_answer("match", "1,0", "numeric", "1"));
    assert!(!same_answer("numeric", "1.0", "order", "1,0"));
    assert!(!same_answer("match", "1,0", "order", "1,0"));
    assert!(same_answer("match", "2,0,1", "match", "2,0,1"));
    assert!(!same_answer("match", "2,0,1", "match", "1,2,0"));
    // Number-line answers are numbers: 3/4 and 0.75 are the same answer.
    assert!(same_answer("number_line", "3/4", "numeric", "0.75"));
    assert!(same_answer("numeric", "1/2", "numeric", "0.5"));

    let mut rng = StdRng::seed_from_u64(1);
    let m = times_tables(&mut rng, 2, 10);
    let mut numeric = generate_at("count_to_20", &mut rng, 1, 10).unwrap();
    // A numeric answer that a decimal-comma reading of the match answer would equal.
    let first: String = m.answer.split(',').next().unwrap().to_string();
    numeric.answer = format!("{first}.{}", m.answer.split(',').nth(1).unwrap());
    let mut rules = SessionRules::new();
    rules.accept(&m);
    assert!(
        !rules.repeats_last_answer(&numeric),
        "{} vs {}",
        m.answer,
        numeric.answer
    );
    let mut rules = SessionRules::new();
    rules.accept(&numeric);
    assert!(!rules.repeats_last_answer(&m));
    // Same items in another shuffle = the same question; same answer = a repeat answer.
    let mut shuffled = m.clone();
    let Some(Interactive::Match(md)) = decode("match", m.choices.as_deref().unwrap()) else {
        panic!()
    };
    let rev = Interactive::Match(ia::MatchData {
        left: md.left.iter().rev().cloned().collect(),
        right: md.right.iter().rev().cloned().collect(),
    });
    shuffled.choices = Some(rev.encode());
    assert_eq!(question_fingerprint(&m), question_fingerprint(&shuffled));
    let mut rules = SessionRules::new();
    rules.accept(&m);
    assert!(rules.is_repeat(&shuffled));
    assert!(rules.repeats_last_answer(&m));
    // Other items: a different question even with the same prompt and empty expression.
    let other = times_tables(&mut StdRng::seed_from_u64(99), 2, 10);
    assert_eq!(other.expression, m.expression);
    assert_ne!(question_fingerprint(&m), question_fingerprint(&other));
}

/// Daily challenges and duels store what was generated once; the same seed gives the same
/// interactive questions (identical data for both duel players / a resumed challenge).
#[test]
fn generation_is_deterministic_per_seed() {
    for (key, _) in MAPPING {
        for seed in 0..20u64 {
            let a = generate(key, &mut StdRng::seed_from_u64(seed), 10).unwrap();
            let b = generate(key, &mut StdRng::seed_from_u64(seed), 10).unwrap();
            for (x, y) in a.iter().zip(&b) {
                assert_eq!(
                    (x.kind, &x.choices, &x.answer, &x.expression, &x.prompt),
                    (y.kind, &y.choices, &y.answer, &y.expression, &y.prompt)
                );
            }
        }
    }
}

/// Exams, daily challenges and mistakes sessions pick questions at chosen positions: the
/// interactive kinds reach them.
#[test]
fn interactive_questions_reach_every_session_kind() {
    use crate::daily::{self, SkillInfo};
    use crate::mistakes::{self, Topic, TopicKey};
    use chrono::Utc;
    let mut exam = false;
    for seed in 0..100u64 {
        let skills: Vec<(i32, String)> = WORLDS[2]
            .skills
            .iter()
            .enumerate()
            .map(|(i, s)| (i as i32, s.key.to_string()))
            .collect();
        let qs = crate::exam::generate_exam(&skills, &mut StdRng::seed_from_u64(seed)).unwrap();
        exam |= qs.iter().any(|(_, q)| ia::is_interactive(q.kind.as_str()));
    }
    assert!(exam, "no interactive exam question");
    let pool = vec![SkillInfo {
        id: 1,
        key: "times_tables".into(),
        world_index: 2,
        stars: 1,
        last_practised: None,
        exam_world: false,
    }];
    let daily = (0..100u64).any(|seed| {
        daily::generate(&pool, Utc::now(), &mut StdRng::seed_from_u64(seed))
            .unwrap()
            .iter()
            .any(|(_, q)| q.kind == Kind::Match)
    });
    assert!(daily, "no interactive daily question");
    // A wrong interactive answer is a topic with no code at its position: retried with
    // interactive questions.
    let topic = Topic {
        key: TopicKey::new(1, None),
        count: 1,
        last_seen: Utc::now(),
        position: 2,
        seen: vec![],
        order: 0,
        fixed_progress: 0,
    };
    let topics = vec![("compare_integers".to_string(), topic)];
    let retried = (0..50u64).any(|seed| {
        mistakes::generate_session(&topics, &mut StdRng::seed_from_u64(seed))
            .unwrap()
            .iter()
            .any(|p| p.question.kind == Kind::Order)
    });
    assert!(retried, "no interactive mistakes question");
}

/// World 17 (cycle 46): an item reduced to a number by trying every whole x in the equation: the
/// solutions as digits in base 100, how many real solutions, or the value x cannot take.
fn alg3_item(key: &str, s: &str) -> f64 {
    let code = |v: &[i64]| v.iter().fold(0.0, |a, r| a * 100.0 + (*r + 50) as f64);
    let Some((l, r)) = s.split_once(" = ") else {
        return match s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            Some(set) => {
                let v: Vec<i64> = set
                    .split(", ")
                    .map(|x| x.replace('−', "-").parse().unwrap())
                    .collect();
                code(&v)
            }
            None => s.replace('−', "-").parse().unwrap(),
        };
    };
    let f = |x: i64| {
        let at = |t: &str| crate::testmath::fval(t, Some(x as f64)).unwrap_or(f64::NAN);
        at(l) - at(r)
    };
    let zeros: Vec<i64> = (-30..=30).filter(|x| f(*x).abs() < 1e-9).collect();
    match key {
        "higher_degree_equations" => code(&zeros),
        "biquadratic_equations" => zeros.len() as f64,
        _ => {
            let bad: Vec<i64> = (-30..=30).filter(|x| !f(*x).is_finite()).collect();
            assert_eq!(bad.len(), 1, "{s}");
            bad[0] as f64
        }
    }
}

/// World 18 (cycle 48): an item reduced to a number by evaluating it: which of the values beside
/// and at every whole x are allowed, the value of a limit far away, or the height far away of the
/// function and of its asymptote.
fn function_item(key: &str, s: &str) -> f64 {
    let at = |t: &str, x: f64| crate::testmath::fval(t, Some(x));
    match key {
        "function_domain" => {
            let ok = |x: f64| match s.strip_prefix("x ") {
                Some(c) => {
                    let (op, v) = c.split_once(' ').unwrap();
                    let v: f64 = v.replace('−', "-").parse().unwrap();
                    match op {
                        "≥" => x >= v,
                        "≤" => x <= v,
                        ">" => x > v,
                        _ => x != v,
                    }
                }
                None => at(s, x).is_some(),
            };
            let count = |xs: std::ops::RangeInclusive<i32>, off: f64| {
                xs.filter(|x| ok(f64::from(*x) + off)).count() as f64
            };
            count(-10..=10, 0.0) * 100.0 + count(-10..=10, 0.5)
        }
        "limits_infinity" => match s {
            "+∞" => 1e9,
            "−∞" => -1e9,
            _ => match s.strip_prefix("lim x→+∞ ") {
                Some(f) => match at(f, 1e6).unwrap() {
                    v if v.abs() > 1e5 => 1e9 * v.signum(),
                    v => v,
                },
                None => s.replace('−', "-").parse().unwrap(),
            },
        },
        _ => at(s.strip_prefix("y = ").unwrap_or(s), 1e6).unwrap(),
    }
}

/// World 16 (cycle 30): every item reduced to a number, worked out here with plain integer code
/// (sets as bit masks, truth columns as bits, matrix entries and determinants as values).
fn w16_keys(key: &str, q: &Question, m: &ia::MatchData) -> (Vec<f64>, Vec<f64>, f64) {
    let ints = |s: &str| -> Vec<i64> {
        s.replace('\u{2212}', "-")
            .split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().unwrap())
            .collect()
    };
    let mask = |v: &[i64]| v.iter().fold(0u64, |acc, x| acc | 1 << x) as f64;
    match key {
        "sets_venn" => {
            let mut sets = std::collections::HashMap::new();
            for part in q.expression.split("}, ") {
                let (name, list) = part.split_once(" = ").unwrap();
                sets.insert(name.to_string(), mask(&ints(list)) as u64);
            }
            let (a, b) = (sets["A"], sets["B"]);
            let u = sets.get("U").copied().unwrap_or(0);
            let left = m
                .left
                .iter()
                .map(|op| {
                    (match op.as_str() {
                        "A ∪ B" => a | b,
                        "A ∩ B" => a & b,
                        "A ∖ B" => a & !b,
                        "B ∖ A" => b & !a,
                        "A′" => u & !a,
                        "B′" => u & !b,
                        other => panic!("{other}"),
                    }) as f64
                })
                .collect();
            let right = m
                .right
                .iter()
                .map(|r| if r == "∅" { 0.0 } else { mask(&ints(r)) })
                .collect();
            (left, right, 1e-9)
        }
        "logic_truth_tables" => {
            assert_eq!(q.expression, "(p, q) = (T, T), (T, F), (F, T), (F, F)");
            let rows = [(true, true), (true, false), (false, true), (false, false)];
            let imp = |x: bool, y: bool| !x || y;
            let left = m
                .left
                .iter()
                .map(|st| {
                    rows.iter().enumerate().fold(0.0, |acc, (k, &(p, q))| {
                        let v = match st.as_str() {
                            "p ∧ q" => p && q,
                            "p ∨ q" => p || q,
                            "p → q" => imp(p, q),
                            "q → p" => imp(q, p),
                            "p ↔ q" => p == q,
                            "¬(p ∨ q)" => !(p || q),
                            "¬(p ∧ q)" => !(p && q),
                            "p ∧ ¬q" => p && !q,
                            "¬p ∨ q" => !p || q,
                            "¬p ∧ q" => !p && q,
                            "¬p → ¬q" => imp(!p, !q),
                            "(p ∨ q) ∧ ¬p" => (p || q) && !p,
                            other => panic!("{other}"),
                        };
                        acc + if v { (1 << k) as f64 } else { 0.0 }
                    })
                })
                .collect();
            let right = m
                .right
                .iter()
                .map(|c| {
                    c.split(", ").enumerate().fold(0.0, |acc, (k, t)| {
                        acc + if t == "T" { (1 << k) as f64 } else { 0.0 }
                    })
                })
                .collect();
            (left, right, 1e-9)
        }
        "determinants_systems" => {
            let left = m
                .left
                .iter()
                .map(|x| {
                    let v = ints(x);
                    (v[0] * v[3] - v[1] * v[2]) as f64
                })
                .collect();
            let right = m.right.iter().map(|r| ints(r)[0] as f64).collect();
            (left, right, 1e-9)
        }
        _ => {
            let (sa, sb) = q.expression.split_once(", B = ").unwrap();
            let a = ints(sa);
            let b = ints(sb);
            let at = |v: &[i64], i: usize, j: usize| v[2 * (i - 1) + (j - 1)];
            let left = m
                .left
                .iter()
                .map(|it| {
                    let (e, sub) = it[1..].rsplit_once(')').unwrap();
                    let d: Vec<usize> = sub.chars().map(|c| c as usize - 0x2080).collect();
                    let (i, j) = (d[0], d[1]);
                    let prod = |x: &[i64], y: &[i64]| {
                        at(x, i, 1) * at(y, 1, j) + at(x, i, 2) * at(y, 2, j)
                    };
                    (match e {
                        "A + B" => at(&a, i, j) + at(&b, i, j),
                        "A − B" => at(&a, i, j) - at(&b, i, j),
                        "2A" => 2 * at(&a, i, j),
                        "3A" => 3 * at(&a, i, j),
                        "Aᵀ" => at(&a, j, i),
                        "AB" => prod(&a, &b),
                        "BA" => prod(&b, &a),
                        other => panic!("{other}"),
                    }) as f64
                })
                .collect();
            let right = m.right.iter().map(|r| ints(r)[0] as f64).collect();
            (left, right, 1e-9)
        }
    }
}

/// World 16 match questions of one skill share a prompt and an (often empty) expression; the
/// session no-repeat rule must still tell them apart through their items, never by prompt alone.
#[test]
fn world16_match_questions_in_a_session_are_never_identical() {
    let mut same_prompt_seen = false;
    for key in ["sets_venn", "logic_truth_tables", "determinants_systems"] {
        for seed in 0..60u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let qs = generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap();
            let matches: Vec<&Question> = qs.iter().filter(|q| q.kind == Kind::Match).collect();
            for (i, a) in matches.iter().enumerate() {
                for b in &matches[i + 1..] {
                    if a.prompt.en == b.prompt.en && a.expression == b.expression {
                        same_prompt_seen = true;
                    }
                    assert_ne!(
                        question_fingerprint(a),
                        question_fingerprint(b),
                        "{key} seed {seed}: two identical match questions in a session"
                    );
                }
            }
        }
    }
    assert!(
        same_prompt_seen,
        "expected match questions sharing prompt and expression"
    );
    // Same prompt and expression, other items: not a repeat. Same items shuffled: a repeat.
    let a = generate_at("determinants_systems", &mut StdRng::seed_from_u64(3), 2, 10).unwrap();
    let mut b = a.clone();
    let Some(Interactive::Match(mut md)) = decode("match", a.choices.as_deref().unwrap()) else {
        panic!("position 2 of determinants_systems is a match question")
    };
    md.left[0].push('7');
    b.choices = Some(Interactive::Match(md).encode());
    let mut rules = SessionRules::new();
    rules.accept(&a);
    assert!(rules.is_repeat(&a));
    assert!(!rules.is_repeat(&b));
}
