//! World 16 (cycle 30): every generated answer re-solved independently of the generators and of
//! `diagnosis::logicmat`, from what the client receives (expression, English prompt, choices,
//! figure): sets as bit masks, statements by their own little evaluator, matrices in `f64`.
//! Plus the figure and wording invariants (docs/API.md "World 16 notation", "Figures").

use super::{generate, Question};
use crate::figure::Figure;
use crate::testmath::{close, fval};
use rand::{rngs::StdRng, SeedableRng};
use std::collections::HashMap;

const KEYS: [&str; 5] = [
    "sets_venn",
    "logic_truth_tables",
    "matrix_operations",
    "matrix_multiplication",
    "determinants_systems",
];

fn session(key: &str, seed: u64) -> Vec<Question> {
    let mut rng = StdRng::seed_from_u64(seed);
    generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap()
}

fn num(s: &str) -> f64 {
    let s = s.trim().replace('−', "-");
    match s.split_once('/') {
        Some((a, b)) => a.trim().parse::<f64>().unwrap() / b.trim().parse::<f64>().unwrap(),
        None => s.parse().unwrap_or_else(|_| panic!("{s:?}")),
    }
}

// ------------------------------------------------------------------ sets (bit masks)

/// `{1, 3, 5}` / `∅` → mask.
fn set_mask(s: &str) -> u64 {
    let s = s.trim();
    if s == "∅" {
        return 0;
    }
    s.trim_matches(['{', '}'])
        .split(", ")
        .map(|x| 1u64 << x.parse::<u64>().unwrap())
        .fold(0, |a, b| a | b)
}

/// A set expression over masks: `env` names, `u` the universe.
fn set_eval(s: &str, env: &HashMap<char, u64>, u: u64) -> u64 {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    fn expr(c: &[char], i: &mut usize, env: &HashMap<char, u64>, u: u64) -> u64 {
        let mut a = post(c, i, env, u);
        while *i < c.len() && "∪∩∖".contains(c[*i]) {
            let op = c[*i];
            *i += 1;
            let b = post(c, i, env, u);
            a = match op {
                '∪' => a | b,
                '∩' => a & b,
                _ => a & !b,
            };
        }
        a
    }
    fn post(c: &[char], i: &mut usize, env: &HashMap<char, u64>, u: u64) -> u64 {
        let mut a = if c[*i] == '(' {
            *i += 1;
            let v = expr(c, i, env, u);
            assert_eq!(c[*i], ')');
            *i += 1;
            v
        } else {
            let v = if c[*i] == 'U' { u } else { env[&c[*i]] };
            *i += 1;
            v
        };
        while *i < c.len() && c[*i] == '′' {
            a = u & !a;
            *i += 1;
        }
        a
    }
    let mut i = 0;
    let v = expr(&c, &mut i, env, u);
    assert_eq!(i, c.len(), "{s}");
    v
}

/// Region masks of a Venn diagram: bit k = region with key `keys[k]`.
fn venn_env(names: &[String]) -> (Vec<String>, HashMap<char, u64>, u64) {
    let keys = crate::figure::venn_regions(names);
    let mut env = HashMap::new();
    for nm in names {
        let c = nm.chars().next().unwrap();
        let m = keys
            .iter()
            .enumerate()
            .filter(|(_, k)| k.contains(c))
            .map(|(i, _)| 1u64 << i)
            .fold(0, |a, b| a | b);
        env.insert(c, m);
    }
    let u = (1u64 << keys.len()) - 1;
    (keys, env, u)
}

// ------------------------------------------------------------------ statements

fn stmt_eval(s: &str, val: &HashMap<char, bool>) -> bool {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    fn expr(c: &[char], i: &mut usize, val: &HashMap<char, bool>) -> bool {
        let a = un(c, i, val);
        if *i < c.len() && "∧∨→↔".contains(c[*i]) {
            let op = c[*i];
            *i += 1;
            let b = un(c, i, val);
            return match op {
                '∧' => a && b,
                '∨' => a || b,
                '→' => !a || b,
                _ => a == b,
            };
        }
        a
    }
    fn un(c: &[char], i: &mut usize, val: &HashMap<char, bool>) -> bool {
        match c[*i] {
            '¬' => {
                *i += 1;
                !un(c, i, val)
            }
            '(' => {
                *i += 1;
                let v = expr(c, i, val);
                *i += 1;
                v
            }
            x => {
                *i += 1;
                val[&x]
            }
        }
    }
    let mut i = 0;
    let v = expr(&c, &mut i, val);
    assert_eq!(i, c.len(), "{s}");
    v
}

fn letters_of(s: &str) -> Vec<char> {
    let mut v: Vec<char> = s.chars().filter(|c| "pqr".contains(*c)).collect();
    v.sort();
    v.dedup();
    v
}

/// The truth column over the letters `vars` (TT… first).
fn column(s: &str, vars: &[char]) -> Vec<bool> {
    let k = vars.len();
    (0..1usize << k)
        .map(|r| {
            let val: HashMap<char, bool> = vars
                .iter()
                .enumerate()
                .map(|(i, c)| (*c, (r >> (k - 1 - i)) & 1 == 0))
                .collect();
            stmt_eval(s, &val)
        })
        .collect()
}

// ------------------------------------------------------------------ matrices (f64)

type M = Vec<Vec<f64>>;

fn mat(s: &str) -> M {
    let inner = s
        .trim()
        .strip_prefix("[[")
        .unwrap()
        .strip_suffix("]]")
        .unwrap();
    inner
        .split("], [")
        .map(|r| r.split(", ").map(num).collect())
        .collect()
}

fn mats(defs: &str) -> HashMap<char, M> {
    let mut out = HashMap::new();
    for part in defs.split("]], ") {
        let (name, m) = part.split_once(" = ").unwrap();
        let m = if m.ends_with("]]") {
            m.to_string()
        } else {
            format!("{m}]]")
        };
        out.insert(name.chars().next().unwrap(), mat(&m));
    }
    out
}

fn mul(a: &M, b: &M) -> M {
    (0..a.len())
        .map(|i| {
            (0..b[0].len())
                .map(|j| (0..b.len()).map(|k| a[i][k] * b[k][j]).sum())
                .collect()
        })
        .collect()
}

/// `A + B`, `2A − 3B`, `−3A`, `Aᵀ`, `AB`, `BA`.
fn mat_expr(e: &str, env: &HashMap<char, M>) -> M {
    let a = &env[&'A'];
    match e {
        "Aᵀ" => (0..a[0].len())
            .map(|j| a.iter().map(|r| r[j]).collect())
            .collect(),
        "AB" => mul(a, &env[&'B']),
        "BA" => mul(&env[&'B'], a),
        _ => {
            // Terms `kX` joined by ` + ` / ` − `.
            let mut out = vec![vec![0.0; a[0].len()]; a.len()];
            let mut sign = 1.0;
            for tok in e.split(' ') {
                match tok {
                    "+" => sign = 1.0,
                    "−" => sign = -1.0,
                    t => {
                        let name = t.chars().last().unwrap();
                        let k = &t[..t.len() - name.len_utf8()];
                        let k = match k {
                            "" => 1.0,
                            "−" => -1.0,
                            k => num(k),
                        };
                        let m = &env[&name];
                        for i in 0..out.len() {
                            for j in 0..out[0].len() {
                                out[i][j] += sign * k * m[i][j];
                            }
                        }
                        sign = 1.0;
                    }
                }
            }
            out
        }
    }
}

fn det(m: &M) -> f64 {
    if m.len() == 2 {
        return m[0][0] * m[1][1] - m[0][1] * m[1][0];
    }
    // Rule of Sarrus (not cofactors, unlike the generator).
    m[0][0] * m[1][1] * m[2][2] + m[0][1] * m[1][2] * m[2][0] + m[0][2] * m[1][0] * m[2][1]
        - m[0][2] * m[1][1] * m[2][0]
        - m[0][0] * m[1][2] * m[2][1]
        - m[0][1] * m[1][0] * m[2][2]
}

fn sub_idx(s: &str) -> (usize, usize) {
    let d: Vec<usize> = s.chars().map(|c| c as usize - 0x2080).collect();
    (d[0] - 1, d[1] - 1)
}

// ------------------------------------------------------------------ the solver

#[derive(Debug)]
enum Want {
    Num(f64),
    /// A text that must match exactly (sets, statements, sizes, truth values).
    Text(String),
    /// A choice set expression whose regions are this mask.
    Regions(Vec<String>, u64),
    /// A statement with this truth column over these letters.
    Column(Vec<char>, Vec<bool>),
    Matrix(M),
}

fn solve(key: &str, q: &Question) -> Want {
    let e = q.expression.as_str();
    match key {
        "sets_venn" => {
            if let Some(Figure::Venn {
                sets,
                regions,
                shaded,
            }) = &q.figure
            {
                let (keys, env, u) = venn_env(sets);
                if !shaded.is_empty() {
                    let m = keys
                        .iter()
                        .enumerate()
                        .filter(|(_, k)| shaded.contains(k))
                        .map(|(i, _)| 1u64 << i)
                        .fold(0, |a, b| a | b);
                    let _ = (env, u);
                    return Want::Regions(sets.clone(), m);
                }
                let (given, _) = e.split_once(" → ").unwrap();
                let (gs, total) = given.split_once(") = ").unwrap();
                let gset = &gs[2..];
                let gm = set_eval(gset, &env, u);
                let printed: f64 = keys
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| gm & (1 << i) != 0)
                    .filter_map(|(_, k)| regions.get(k).filter(|v| *v != "?").map(|v| num(v)))
                    .sum();
                return Want::Num(num(total) - printed);
            }
            let (lhs, asked) = e.split_once(" → ").unwrap();
            let asked = asked.strip_suffix(" = ?").unwrap();
            if lhs.starts_with("n(") {
                // Inclusion–exclusion by brute force over region counts: solve for the
                // asked count from the facts (2 or 3 sets).
                let facts: HashMap<String, f64> = lhs
                    .split(", ")
                    .map(|f| {
                        let (k, v) = f.split_once(") = ").unwrap();
                        (k[2..].to_string(), num(v))
                    })
                    .collect();
                let g = |k: &str| facts.get(k).copied();
                let asked = &asked[2..asked.len() - 1];
                let three = g("C").is_some();
                let union = if three {
                    g("A").unwrap() + g("B").unwrap() + g("C").unwrap()
                        - g("A ∩ B").unwrap()
                        - g("A ∩ C").unwrap()
                        - g("B ∩ C").unwrap()
                        + g("A ∩ B ∩ C").unwrap()
                } else {
                    g("A ∪ B")
                        .unwrap_or_else(|| g("A").unwrap() + g("B").unwrap() - g("A ∩ B").unwrap())
                };
                return Want::Num(match asked {
                    "A ∩ B" => g("A").unwrap() + g("B").unwrap() - union,
                    a if a.ends_with('′') => g("U").unwrap() - union,
                    _ => union,
                });
            }
            let mut env = HashMap::new();
            let mut u = 0;
            for part in lhs.split("}, ") {
                let (nm, s) = part.split_once(" = ").unwrap();
                let s = if s.ends_with('}') {
                    s.to_string()
                } else {
                    format!("{s}}}")
                };
                let m = set_mask(&s);
                if nm == "U" {
                    u = m;
                } else {
                    env.insert(nm.chars().next().unwrap(), m);
                }
            }
            if let Some(inner) = asked.strip_prefix("n(") {
                let m = set_eval(&inner[..inner.len() - 1], &env, u);
                return Want::Num(m.count_ones() as f64);
            }
            assert!(u != 0 || !asked.contains('′'), "{e}");
            let m = set_eval(asked, &env, u);
            let items: Vec<String> = (0..64)
                .filter(|i| m & (1 << i) != 0)
                .map(|i| i.to_string())
                .collect();
            Want::Text(if items.is_empty() {
                "∅".into()
            } else {
                format!("{{{}}}", items.join(", "))
            })
        }
        "logic_truth_tables" => {
            if let Some(f) = e.strip_suffix(" ≡ ?") {
                let vars = letters_of(f);
                return Want::Column(vars.clone(), column(f, &vars));
            }
            if let Some((vals, f)) = e.split_once(": ") {
                let val: HashMap<char, bool> = vals
                    .split(", ")
                    .map(|v| {
                        let (l, r) = v.split_once(" = ").unwrap();
                        (l.chars().next().unwrap(), r == "T")
                    })
                    .collect();
                return Want::Text(if stmt_eval(f, &val) { "T" } else { "F" }.into());
            }
            let vars = letters_of(e);
            let rows = if q.prompt.en.contains("8 rows") { 3 } else { 2 };
            assert_eq!(vars.len(), rows, "{e}");
            Want::Num(column(e, &vars).iter().filter(|b| **b).count() as f64)
        }
        _ => {
            let (lhs, asked) = e.split_once(" → ").unwrap();
            let asked = asked.strip_suffix(" = ?").unwrap();
            if lhs.starts_with("A: ") {
                let d: Vec<&str> = lhs
                    .split([':', ',', '×'])
                    .map(str::trim)
                    .filter(|t| t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty())
                    .collect();
                return Want::Text(if d[1] == d[2] {
                    format!("{} × {}", d[0], d[3])
                } else {
                    "not_defined".into()
                });
            }
            if !lhs.contains('[') {
                // Cramer from scratch: parse `ax + by = c` with f64 coefficients.
                let eqs: Vec<[f64; 3]> = lhs
                    .split(", ")
                    .map(|eq| {
                        let (l, r) = eq.split_once(" = ").unwrap();
                        let l = l.replace(" − ", " + −");
                        let (xs, ys) = l.split_once(" + ").unwrap();
                        let co = |t: &str, v: char| {
                            let c = t.trim().strip_suffix(v).unwrap();
                            match c {
                                "" => 1.0,
                                "−" => -1.0,
                                c => num(c),
                            }
                        };
                        [co(xs, 'x'), co(ys, 'y'), num(r)]
                    })
                    .collect();
                // Elimination (not Cramer).
                let [a1, b1, c1] = eqs[0];
                let [a2, b2, c2] = eqs[1];
                let y = (c2 - a2 * c1 / a1) / (b2 - a2 * b1 / a1);
                let x = (c1 - b1 * y) / a1;
                return Want::Num(if asked == "x" { x } else { y });
            }
            if let Some(rest) = lhs.strip_prefix("A = [[k, ") {
                let v: Vec<f64> = rest
                    .trim_end_matches("]]")
                    .split([',', '[', ']'])
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(num)
                    .collect();
                // det = k·d − b·c = 0.
                return Want::Num(v[0] * v[1] / v[2]);
            }
            let env = mats(lhs);
            if asked == "det(A)" {
                return Want::Num(det(&env[&'A']));
            }
            let inv = |a: &M| -> M {
                let d = det(a);
                vec![
                    vec![a[1][1] / d, -a[0][1] / d],
                    vec![-a[1][0] / d, a[0][0] / d],
                ]
            };
            if asked == "A⁻¹" {
                return Want::Matrix(inv(&env[&'A']));
            }
            if let Some(s) = asked.strip_prefix("(A⁻¹)") {
                let (i, j) = sub_idx(s);
                return Want::Num(inv(&env[&'A'])[i][j]);
            }
            if let Some(inner) = asked.strip_prefix('(') {
                let (x, s) = inner.rsplit_once(')').unwrap();
                let (i, j) = sub_idx(s);
                return Want::Num(mat_expr(x, &env)[i][j]);
            }
            Want::Matrix(mat_expr(asked, &env))
        }
    }
}

fn is_right(want: &Want, s: &str) -> bool {
    match want {
        Want::Num(v) => crate::answer::parse_number(&s.replace('−', "-"))
            .is_some_and(|r| close(r.num as f64 / r.den as f64, *v, 1e-9)),
        Want::Text(t) => t == s,
        Want::Regions(names, m) => {
            let (_, env, u) = venn_env(names);
            set_eval(s, &env, u) == *m
        }
        Want::Column(vars, col) => {
            letters_of(s).iter().all(|c| vars.contains(c)) && column(s, vars) == *col
        }
        Want::Matrix(m) => {
            let g = mat(s);
            g.len() == m.len()
                && g.iter().zip(m).all(|(r, w)| {
                    r.len() == w.len() && r.iter().zip(w).all(|(a, b)| close(*a, *b, 1e-9))
                })
        }
    }
}

/// The shape of what is asked, digits folded.
fn shape(q: &Question) -> String {
    let mut s: String = q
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
    while s.contains("99") {
        s = s.replace("99", "9");
    }
    format!("{} {} {s}", q.kind.as_str(), q.input.as_str())
}

#[test]
fn world_16_answers_are_independently_right() {
    let mut shapes = std::collections::BTreeSet::new();
    for key in KEYS {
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
                if let Some(ch) = q
                    .choices
                    .as_ref()
                    .filter(|_| q.input == crate::answer::Input::Choice)
                {
                    let right = ch.iter().filter(|c| is_right(&want, c)).count();
                    assert_eq!(right, 1, "{key}: {} {ch:?}", q.expression);
                    assert!(ch.len() == 4 || ch == &["T", "F"], "{key}: {ch:?}");
                }
                assert!(q.tolerance.is_none());
                shapes.insert(shape(&q));
            }
        }
    }
    assert!(shapes.len() > 60, "{}", shapes.len());
}

#[test]
fn every_question_shape_of_the_contract_is_generated() {
    use crate::answer::Input;
    let mut seen = std::collections::HashSet::new();
    for key in KEYS {
        for seed in 0..200 {
            for q in session(key, seed) {
                let e = &q.expression;
                let tag = match key {
                    _ if q.input.is_interactive() => "match",
                    "sets_venn" => match &q.figure {
                        Some(Figure::Venn { shaded, sets, .. }) if !shaded.is_empty() => {
                            if sets.len() == 3 {
                                "shaded 3"
                            } else {
                                "shaded 2"
                            }
                        }
                        Some(Figure::Venn { sets, .. }) => {
                            if sets.len() == 3 {
                                "region 3"
                            } else {
                                "region 2"
                            }
                        }
                        _ if e.contains("n(C)") => "counting 3",
                        _ if e.starts_with("n(") => "counting 2",
                        _ if e.contains("→ n(") => "set count",
                        _ if e.contains('′') => "complement",
                        _ => "set operation",
                    },
                    "logic_truth_tables" if e.ends_with('?') => "equivalence",
                    "logic_truth_tables" if e.contains("r = ") => "evaluate 3",
                    "logic_truth_tables" if e.contains(": ") => "evaluate 2",
                    "logic_truth_tables" if e.contains('r') => "count 3",
                    "logic_truth_tables" => "count 2",
                    "matrix_operations" if q.input == Input::Matrix && e.contains('ᵀ') => {
                        "transpose matrix"
                    }
                    "matrix_operations" if q.input == Input::Matrix => "combination matrix",
                    "matrix_operations"
                        if q.input == Input::Choice && e.ends_with(")₁₁ = ?")
                            || e.contains(")₁")
                            || e.contains(")₂")
                            || e.contains(")₃") =>
                    {
                        if q.input == Input::Choice {
                            "entry choice"
                        } else {
                            "entry"
                        }
                    }
                    "matrix_operations" => "matrix choice",
                    "matrix_multiplication" if e.starts_with("A: ") => "size",
                    "matrix_multiplication"
                        if q.input == Input::Matrix
                            && e.contains("], [")
                            && e.matches("], [").count() >= 3 =>
                    {
                        "rect product"
                    }
                    "matrix_multiplication" if q.input == Input::Matrix => "product",
                    "matrix_multiplication"
                        if q.input == Input::Choice && e.ends_with("AB = ?")
                            || e.ends_with("BA = ?") =>
                    {
                        "product choice"
                    }
                    "matrix_multiplication" => "product entry",
                    "determinants_systems" if e.contains("[[k") => "singular",
                    "determinants_systems" if e.contains("A⁻¹ = ?") => "inverse",
                    "determinants_systems" if e.contains("(A⁻¹)") => "inverse entry",
                    "determinants_systems"
                        if e.contains("det(A)") && e.matches("], [").count() == 2 =>
                    {
                        "det 3"
                    }
                    "determinants_systems" if e.contains("det(A)") => "det 2",
                    "determinants_systems" => "system",
                    _ => unreachable!(),
                };
                seen.insert(format!("{key} {tag}"));
            }
        }
    }
    let want = [
        "sets_venn set operation",
        "sets_venn complement",
        "sets_venn set count",
        "sets_venn region 2",
        "sets_venn region 3",
        "sets_venn counting 2",
        "sets_venn counting 3",
        "sets_venn shaded 2",
        "sets_venn shaded 3",
        "sets_venn match",
        "logic_truth_tables evaluate 2",
        "logic_truth_tables evaluate 3",
        "logic_truth_tables equivalence",
        "logic_truth_tables count 2",
        "logic_truth_tables count 3",
        "logic_truth_tables match",
        "matrix_operations transpose matrix",
        "matrix_operations combination matrix",
        "matrix_operations entry",
        "matrix_operations entry choice",
        "matrix_operations matrix choice",
        "matrix_operations match",
        "matrix_multiplication size",
        "matrix_multiplication product",
        "matrix_multiplication rect product",
        "matrix_multiplication product choice",
        "matrix_multiplication product entry",
        "matrix_multiplication match",
        "determinants_systems singular",
        "determinants_systems inverse",
        "determinants_systems inverse entry",
        "determinants_systems det 2",
        "determinants_systems det 3",
        "determinants_systems system",
        "determinants_systems match",
    ];
    for w in want {
        assert!(seen.contains(w), "{w} never generated (saw {seen:?})");
    }
}

#[test]
fn venn_figures_mark_the_asked_region_but_never_number_it() {
    let mut n = 0;
    for seed in 0..400 {
        for q in session("sets_venn", seed) {
            let Some(Figure::Venn {
                sets,
                regions,
                shaded,
            }) = &q.figure
            else {
                continue;
            };
            n += 1;
            let keys = crate::figure::venn_regions(sets);
            if !shaded.is_empty() {
                // Shaded questions: no counts, every shaded key a real region.
                assert!(regions.is_empty(), "{q:?}");
                assert!(shaded.iter().all(|s| keys.contains(s)), "{q:?}");
                continue;
            }
            // Every region labelled, exactly one "?", and the answer appears nowhere else as
            // that region's label.
            assert_eq!(regions.len(), keys.len(), "{q:?}");
            assert_eq!(regions.values().filter(|v| *v == "?").count(), 1, "{q:?}");
            assert!(regions
                .values()
                .all(|v| v == "?" || v.parse::<u32>().unwrap() > 0));
            assert!(!q.expression.contains(&format!("= {} ", q.answer)));
            // The JSON is as documented.
            let v = serde_json::to_value(q.figure.as_ref().unwrap()).unwrap();
            assert_eq!(v["type"], "venn");
            assert!(v.get("shaded").is_none());
        }
    }
    assert!(n > 300, "{n}");
}

#[test]
fn texts_hold_the_world_16_conventions() {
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
                for t in e.all().into_iter().chain(q.prompt.all()) {
                    for op in ["+ −", "− −", "× −", "÷ −", "+ 0 ", "+ 0;", "+ 0.", "/−"]
                    {
                        assert!(!t.contains(op), "{key}: {} → {t}", q.expression);
                    }
                    assert!(!t.contains('\''), "{t}");
                    assert!(
                        !t.contains(" -") && !t.contains("(-") && !t.contains("[-"),
                        "{t}"
                    );
                }
                let t = &q.expression;
                assert!(!t.contains('-') && !t.contains('\''), "{t}");
                let gl = format!(" {} ", q.prompt.gl);
                for b in bad_gl {
                    assert!(!gl.contains(b), "{key}: {gl}");
                    assert!(!format!(" {} ", e.gl).contains(b), "{key}: {}", e.gl);
                }
                // Truth letters: one notation per language (es/ca/gl V, eu E for true).
                if key == "logic_truth_tables" && !q.input.is_interactive() {
                    let alone = |t: &str, c: char| {
                        let v: Vec<char> = t.chars().collect();
                        (0..v.len()).any(|i| {
                            v[i] == c
                                && !(i > 0 && v[i - 1].is_alphanumeric())
                                && !v.get(i + 1).is_some_and(|x| x.is_alphanumeric())
                        })
                    };
                    for t in [&e.es, &e.ca, &e.gl, &e.eu] {
                        assert!(!alone(t, 'T'), "{key}: {t}");
                    }
                    assert!(!alone(&e.en, 'V') && !alone(&e.en, 'E'), "{}", e.en);
                }
                // Plain-number equalities in the explanation are true.
                for part in e.en.split(['→', ';', ':']) {
                    let sides: Vec<Option<f64>> = part
                        .split(" = ")
                        .map(|s| {
                            let s = s.trim().trim_end_matches('.');
                            if s.chars().any(|c| c.is_alphabetic() || "[{∅".contains(c)) {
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
fn matrix_questions_send_their_size_and_true_false_their_labels() {
    use crate::answer::Input;
    let mut matrices = 0;
    let mut tf = 0;
    for key in KEYS {
        for seed in 0..60 {
            for q in session(key, seed) {
                let (choices, out) = crate::interactive::payload(
                    q.kind.as_str(),
                    q.input.as_str(),
                    q.choices.clone(),
                );
                let v = serde_json::to_value(&out).unwrap();
                if q.input == Input::Matrix {
                    matrices += 1;
                    assert!(choices.is_none());
                    let m = crate::answer::parse_matrix(&q.answer).unwrap();
                    assert_eq!(v["matrix"]["rows"], m.len());
                    assert_eq!(v["matrix"]["cols"], m[0].len());
                    // The canonical answer is accepted, a wrong size is a validation error.
                    assert_eq!(
                        crate::answer::check_answer(
                            Input::Matrix,
                            false,
                            &q.answer,
                            &q.answer,
                            None
                        ),
                        Ok(true)
                    );
                    assert!(crate::answer::check_answer(
                        Input::Matrix,
                        false,
                        &q.answer,
                        "[[1]]",
                        None
                    )
                    .is_err());
                } else {
                    assert!(v.get("matrix").is_none());
                }
                if choices.as_deref() == Some(&["T".to_string(), "F".to_string()][..]) {
                    tf += 1;
                    assert_eq!(v["choice_labels"][0]["es"], "Verdadero (V)");
                }
                if choices
                    .as_ref()
                    .is_some_and(|c| c.iter().any(|x| x == "not_defined"))
                {
                    assert_eq!(v["choice_labels"].as_array().unwrap().len(), 4);
                }
            }
        }
    }
    assert!(matrices > 50 && tf > 50, "{matrices} {tf}");
}

/// Fixture capture for the e2e solver (e2e/tests/deep/fixtures/solver-cases.json): world 16
/// questions as the client receives them, with the stored answer. Run with
/// `MC_DUMP=/path/file.json cargo test dump_world_16_solver_cases -- --ignored`.
#[test]
#[ignore]
fn dump_world_16_solver_cases() {
    use serde_json::{json, Value};
    let path = std::env::var("MC_DUMP").expect("MC_DUMP");
    let mut out: Vec<Value> = Vec::new();
    for key in KEYS {
        let mut seen = std::collections::HashMap::new();
        let mut per_kind = std::collections::HashMap::new();
        for seed in 0..80 {
            for q in session(key, 6000 + seed) {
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
