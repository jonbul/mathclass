//! Hand-written lessons, one per skill (en, es, eu, ca, gl): the method step by step, one fully
//! worked example in the practice notation, tips and common mistakes.
//!
//! Text arrays are `[en, es, eu, ca, gl]`. The example's answer is checked in tests with the
//! same answer checker as practice questions, against an answer computed independently by the
//! diagnosis parser; every step expression is checked for notation and (when it is plain
//! arithmetic) for correctness.

mod extra;
mod linprog;
pub mod real_life;
mod stories;
mod world1;
mod world10;
mod world11;
mod world12;
mod world13;
mod world14;
mod world15;
mod world16;
mod world17;
mod world18;
mod world2;
mod world3;
mod world4;
mod world5;
mod world6;
mod world7;
mod world8;
mod world9;

use crate::answer::Input;
use crate::figure::Figure;
use crate::l10n::L10n;
use serde::Serialize;

pub type T = [&'static str; 5];

pub struct StepDef {
    pub text: T,
    pub expression: Option<&'static str>,
}

/// `input`, `lowest_terms` and `choices` are only read by the tests (answer checking).
#[cfg_attr(not(test), allow(dead_code))]
pub struct ExampleDef {
    pub prompt: T,
    pub expression: &'static str,
    pub steps: &'static [StepDef],
    pub answer: &'static str,
    /// How the answer is checked (like a practice question; not sent).
    pub input: Input,
    pub lowest_terms: bool,
    pub choices: Option<&'static [&'static str]>,
    /// The example's drawing (world 8).
    pub figure: Option<fn() -> Figure>,
}

pub struct LessonDef {
    pub key: &'static str,
    pub intro: T,
    pub steps: &'static [T],
    pub example: ExampleDef,
    pub tips: &'static [T],
    pub mistakes: &'static [T],
}

/// Choices for "<, > or =" examples.
pub const SIGNS: &[&str] = &["<", "=", ">"];

fn l(t: &T) -> L10n {
    L10n::new(t[0], t[1], t[2], t[3], t[4])
}

/// All lessons, curriculum order.
pub fn all() -> impl Iterator<Item = &'static LessonDef> {
    [
        world1::LESSONS,
        world2::LESSONS,
        extra::WORLD2,
        stories::WORLD2,
        world3::LESSONS,
        extra::WORLD3,
        stories::WORLD3,
        world4::LESSONS,
        stories::WORLD4,
        world5::LESSONS,
        extra::WORLD5,
        stories::WORLD5,
        world6::LESSONS,
        world7::LESSONS,
        extra::WORLD7,
        stories::WORLD7,
        world8::LESSONS,
        extra::WORLD8,
        stories::WORLD8,
        world9::LESSONS,
        world10::LESSONS,
        world11::LESSONS,
        world12::LESSONS,
        world13::LESSONS,
        world14::LESSONS,
        world15::LESSONS,
        world16::LESSONS,
        world17::LESSONS,
        linprog::LESSONS,
        world18::LESSONS,
    ]
    .into_iter()
    .flatten()
}

pub fn find(key: &str) -> Option<&'static LessonDef> {
    all().find(|l| l.key == key)
}

/// Other lessons a lesson links to (cycle 37, the lesson's `related`), by skill key: the World
/// 10 `find_angle` lesson reminds that a triangle's angles add up to 180° and links to the
/// `triangle_angle_sum` lesson. Cycle 43 (suggestion 21): the World 13 distance and circle
/// lessons are Pythagoras on the grid and link to it.
pub fn related(key: &str) -> &'static [&'static str] {
    match key {
        "find_angle" => &["triangle_angle_sum"],
        "distance_midpoint" | "circles_plane" => &["pythagoras"],
        // Cycle 53 (suggestion 22): adding d and multiplying by r come from there.
        "series_sums" => &["sequences"],
        // Cycle 46: what world 17 builds on.
        "linear_systems_three" => &["simultaneous_equations"],
        "ruffini_division" => &["expand_factorise"],
        "higher_degree_equations" => &["ruffini_division", "quadratic_equations"],
        "biquadratic_equations" | "rational_equations" | "irrational_equations" => {
            &["quadratic_equations"]
        }
        "nonlinear_systems" => &["simultaneous_equations", "quadratic_equations"],
        // Cycle 49: what linear programming builds on.
        "linear_inequalities_plane" => &["line_equations", "linear_functions"],
        "feasible_region" => &["linear_inequalities_plane", "simultaneous_equations"],
        "linear_programming" => &["feasible_region", "linear_inequalities_plane"],
        // Cycle 48: what world 18 builds on.
        "function_domain" => &["function_values", "rational_equations"],
        "limits_infinity" => &["limits_basic", "function_domain"],
        "asymptotes" => &["limits_infinity", "ruffini_division"],
        "growth_intervals" => &["derivative_power_rule", "stationary_points"],
        "curvature_inflection" => &["growth_intervals"],
        "complete_graph" => &["asymptotes", "growth_intervals", "curvature_inflection"],
        "area_between_curves" => &["integral_basic", "area_under_curve"],
        _ => &[],
    }
}

#[derive(Debug, Serialize)]
pub struct StepOut {
    text: L10n,
    expression: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct ExampleOut {
    prompt: L10n,
    expression: &'static str,
    figure: Option<Figure>,
    steps: Vec<StepOut>,
    answer: &'static str,
}

#[derive(Debug, Serialize)]
pub struct LessonOut {
    skill_id: i32,
    title: L10n,
    intro: L10n,
    steps: Vec<L10n>,
    example: ExampleOut,
    tips: Vec<L10n>,
    common_mistakes: Vec<L10n>,
    /// "In real life" (cycle 39): 1 or 2 situations, and the card's icon key.
    real_life: Vec<real_life::RealLifeOut>,
    real_life_icon: &'static str,
}

impl LessonDef {
    pub fn to_out(&self, skill_id: i32, title: L10n) -> LessonOut {
        let (real_life, real_life_icon) = real_life::out(self.key);
        LessonOut {
            skill_id,
            title,
            intro: l(&self.intro),
            steps: self.steps.iter().map(l).collect(),
            example: ExampleOut {
                prompt: l(&self.example.prompt),
                expression: self.example.expression,
                figure: self.example.figure.map(|f| f()),
                steps: self
                    .example
                    .steps
                    .iter()
                    .map(|s| StepOut {
                        text: l(&s.text),
                        expression: s.expression,
                    })
                    .collect(),
                answer: self.example.answer,
            },
            tips: self.tips.iter().map(l).collect(),
            common_mistakes: self.mistakes.iter().map(l).collect(),
            real_life,
            real_life_icon,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::check_answer_tol;
    use crate::curriculum::WORLDS;
    use crate::diagnosis::{eval, problem};
    use std::collections::HashSet;

    fn all_texts(ls: &LessonDef) -> Vec<&T> {
        let mut v = vec![&ls.intro, &ls.example.prompt];
        v.extend(ls.steps.iter());
        v.extend(ls.example.steps.iter().map(|s| &s.text));
        v.extend(ls.tips.iter());
        v.extend(ls.mistakes.iter());
        v
    }

    #[test]
    fn every_skill_has_exactly_one_lesson() {
        let skills: Vec<&str> = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter().map(|s| s.key))
            .collect();
        let lessons: Vec<&str> = all().map(|l| l.key).collect();
        assert_eq!(skills, lessons, "lessons must follow curriculum order");
        assert_eq!(lessons.iter().collect::<HashSet<_>>().len(), 113);
        for k in skills {
            assert!(find(k).is_some(), "{k}");
        }
        assert!(find("nope").is_none());
    }

    /// Suggestion 21 (cycle 43): the circle lesson starts from Pythagoras, in every language, and
    /// its drawing shows the 3-4-5 triangle from the centre to a point of the circle.
    #[test]
    fn circle_lesson_starts_from_pythagoras() {
        let ls = find("circles_plane").unwrap();
        for (lang, name) in [
            "Pythagoras",
            "Pitágoras",
            "Pitagoras",
            "Pitàgores",
            "Pitágoras",
        ]
        .iter()
        .enumerate()
        {
            assert!(ls.intro[lang].contains(name), "{lang}");
            assert!(ls.steps[0][lang].contains(name), "{lang}");
            assert!(
                ls.steps[0][lang].contains("(x − a)^2 + (y − b)^2 = r^2"),
                "{lang}"
            );
        }
        assert_eq!(related("circles_plane"), ["pythagoras"]);
        assert_eq!(related("distance_midpoint"), ["pythagoras"]);
        let Some(Figure::Graph {
            polygons, circles, ..
        }) = ls.example.figure.map(|f| f())
        else {
            panic!("no graph");
        };
        let (c, t) = (&circles[0], &polygons[0].points);
        assert_eq!((t[0].x, t[0].y), (c.cx, c.cy));
        let (legs, hyp) = (
            (t[1].x - t[0].x, t[2].y - t[1].y),
            (t[2].x - c.cx).hypot(t[2].y - c.cy),
        );
        assert_eq!(legs, (3.0, 4.0));
        assert_eq!(hyp, c.r);
    }

    /// Cycle 53 (suggestion 22: "what is r, or n?"): the series lesson names every letter it uses
    /// and says what a sum to infinity is, before the formula, in every language.
    #[test]
    fn series_lesson_explains_its_letters_and_infinity() {
        let ls = find("series_sums").unwrap();
        assert_eq!(related("series_sums"), ["sequences"]);
        assert!(ls.example.expression.starts_with("2, 6, 18"), "geometric");
        let ratio = ["ratio", "razón", "arrazoia", "raó", "razón"];
        for (lang, ratio) in ratio.iter().enumerate() {
            let step = |i: usize| ls.steps[i][lang];
            assert!(step(0).contains(ratio) && step(0).contains("r = 6 ÷ 2 = 3"));
            assert!(step(2).contains("a × (r^n − 1) ÷ (r − 1)"));
            assert!(step(3).contains("8, 12, 14, 15") && step(3).contains("S(∞) = 16"));
            assert!(step(4).contains("a ÷ (1 − r)") && step(4).contains("1/2"));
        }
    }

    #[test]
    fn all_fields_present_in_five_languages() {
        for ls in all() {
            assert!((2..=5).contains(&ls.steps.len()), "{}: steps", ls.key);
            assert!(
                (2..=6).contains(&ls.example.steps.len()),
                "{}: example",
                ls.key
            );
            assert!((1..=3).contains(&ls.tips.len()), "{}: tips", ls.key);
            assert!((1..=3).contains(&ls.mistakes.len()), "{}: mistakes", ls.key);
            for t in all_texts(ls) {
                for (i, s) in t.iter().enumerate() {
                    assert!(!s.trim().is_empty(), "{}: empty lang {i}: {t:?}", ls.key);
                    assert_eq!(s.trim(), *s, "{}: padded {s:?}", ls.key);
                }
                // Real translations: Basque and Catalan never copy the Spanish text (short
                // formula-only texts aside). Galician may legitimately coincide with Spanish
                // ("Multiplica cada parte por 3."), but not English.
                if t[1].chars().filter(|c| c.is_alphabetic()).count() > 12 {
                    assert_ne!(t[3], t[1], "{}: ca = es {t:?}", ls.key);
                    assert_ne!(t[2], t[1], "{}: eu = es {t:?}", ls.key);
                    assert_ne!(t[4], t[0], "{}: gl = en {t:?}", ls.key);
                }
                assert!(
                    !t[3].contains('\''),
                    "{}: ca ASCII apostrophe: {}",
                    ls.key,
                    t[3]
                );
                for s in t {
                    let ascii_minus = s.char_indices().any(|(i, c)| {
                        c == '-' && s[i + 1..].starts_with(|x: char| x.is_ascii_digit())
                    });
                    assert!(!ascii_minus, "{}: ASCII minus in {s:?}", ls.key);
                    assert!(!s.contains('*'), "{}: {s:?}", ls.key);
                }
            }
        }
    }

    /// Characters of the documented expression notation (with `x`, `π`, `≈` and the
    /// geometry letters P, A, C, V since cycle 10).
    fn notation_ok(s: &str) -> bool {
        s.chars()
            .all(|c| c.is_ascii_digit() || " +−×÷=^√%()/.:,?→€■□★<>xπ≈PACV".contains(c))
    }

    /// Worlds 9–11 add lower-case letters (f, g, m, b, sin, lim, dx), θ, °, ′, ∫ and _.
    fn notation_ok_adv(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || c.is_ascii_lowercase() || "θ°′∫_{}".contains(c))
    }

    /// World 12 adds the language-neutral emoji of charts, counters, dice and coins.
    fn notation_ok_stats(s: &str) -> bool {
        s.chars().all(|c| {
            notation_ok_adv(&c.to_string())
                || c as u32 >= 0x1F000
                || ['⭐', '\u{FE0F}', ';'].contains(&c)
        })
    }

    /// The value of one side of a step line: plain arithmetic, or an expression in x
    /// evaluated at `x` (when known). `None` when it is not plain maths.
    fn side_value(side: &str, x: Option<i64>) -> Option<crate::answer::Ratio> {
        let side = side.trim();
        if side.contains('x') {
            crate::diagnosis::algebra::value_at(side, x?)
        } else {
            eval::eval(side)
        }
    }

    /// Check a step line of worlds 7–8: `P = …`, `A ≈ …` prefixes dropped, every `=` side
    /// equal (expressions in x at the example's solution), and every `≈` within 0.05.
    fn check_w78_line(line: &str, x: Option<i64>) -> Option<bool> {
        let mut line = line.trim();
        for p in ["P = ", "A = ", "V = ", "C = ", "A ≈ ", "C ≈ "] {
            if let Some(rest) = line.strip_prefix(p) {
                line = rest;
            }
        }
        let mut checked = false;
        let mut prev: Option<crate::answer::Ratio> = None;
        for (i, approx) in line.split(" ≈ ").enumerate() {
            let vals: Option<Vec<_>> = approx.split(" = ").map(|s| side_value(s, x)).collect();
            let vals = vals?;
            if vals.windows(2).any(|w| w[0] != w[1]) {
                return Some(false);
            }
            if i > 0 {
                let a = prev?;
                let b = vals[0];
                if !crate::answer::within(a, b, crate::answer::Ratio::new(5, 100).unwrap()) {
                    return Some(false);
                }
            }
            prev = vals.last().copied();
            checked = true;
        }
        checked.then_some(true)
    }

    /// Cycle 26 skills add units and `min`/`h` (lower-case letters), `n` and the prime `′`.
    fn notation_ok_extra(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || c.is_ascii_lowercase() || "′B".contains(c))
    }

    /// World 13 adds point and vector names, `|u|`, `·`, `⊥` and `∥` (cycle 27).
    fn notation_ok_coords(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || c.is_ascii_alphabetic() || "|·⊥∥".contains(c))
    }

    /// World 14 adds letters, log subscripts, `…` and `∞` (cycle 28).
    fn notation_ok_explog(s: &str) -> bool {
        s.chars().all(|c| {
            notation_ok(&c.to_string())
                || c.is_ascii_alphabetic()
                || ('\u{2080}'..='\u{2089}').contains(&c)
                || "…∞".contains(c)
        })
    }

    /// World 15 adds letters, primes, `∫`, `_`, `≤` and `<` (cycle 29).
    /// Cycle 30: world 16 (sets, statements, matrices, subscripts, ᵀ and ⁻¹).
    fn notation_ok_logicmat(s: &str) -> bool {
        s.chars().all(|c| {
            notation_ok(&c.to_string())
                || c.is_ascii_alphabetic()
                || "∪∩∖′∅{}[]¬∧∨↔≡ᵀ⁻¹₁₂₃".contains(c)
        })
    }

    /// Cycle 37 (`triangle_angle_sum`) adds the angle sign `∠`, `°` and the vertex letters.
    fn notation_ok_tri(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || "∠°ABCD".contains(c))
    }

    /// World 17 (cycle 46) adds the letters y, z and k.
    fn notation_ok_alg3(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || "yzk".contains(c))
    }

    fn notation_ok_advcalc(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok(&c.to_string()) || c.is_ascii_alphabetic() || "′″∫_≤".contains(c))
    }

    /// World 18 (cycle 48): limits, too.
    fn notation_ok_func(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok_advcalc(&c.to_string()) || "→∞?".contains(c))
    }

    /// Linear programming (cycle 49): inequalities.
    fn notation_ok_linprog(s: &str) -> bool {
        s.chars()
            .all(|c| notation_ok_alg3(&c.to_string()) || "≤≥<>→?".contains(c))
    }

    #[test]
    fn examples_are_correct_and_use_the_practice_notation() {
        for ls in all() {
            let ex = &ls.example;
            let adv = crate::diagnosis::adv::KEYS.contains(&ls.key);
            let stats = crate::diagnosis::stats::KEYS.contains(&ls.key);
            let extra = crate::diagnosis::extra::KEYS.contains(&ls.key);
            let coords = crate::diagnosis::coords::KEYS.contains(&ls.key);
            let explog = crate::diagnosis::explog::KEYS.contains(&ls.key);
            let advcalc = crate::diagnosis::advcalc::KEYS.contains(&ls.key);
            let logicmat = crate::diagnosis::logicmat::KEYS.contains(&ls.key);
            let alg3 = crate::diagnosis::algebra3::KEYS.contains(&ls.key);
            let func = crate::diagnosis::functions::KEYS.contains(&ls.key);
            let lp = crate::diagnosis::linprog::KEYS.contains(&ls.key);
            let tri = crate::diagnosis::triangles::KEYS.contains(&ls.key);
            assert!(
                notation_ok(ex.expression)
                    || (adv && notation_ok_adv(ex.expression))
                    || (stats && notation_ok_stats(ex.expression))
                    || (extra && notation_ok_extra(ex.expression))
                    || (coords && notation_ok_coords(ex.expression))
                    || (explog && notation_ok_explog(ex.expression))
                    || (advcalc && notation_ok_advcalc(ex.expression))
                    || (logicmat && notation_ok_logicmat(ex.expression))
                    || (alg3 && notation_ok_alg3(ex.expression))
                    || (func && notation_ok_func(ex.expression))
                    || (lp && notation_ok_linprog(ex.expression))
                    || (tri && notation_ok_tri(ex.expression)),
                "{}: {}",
                ls.key,
                ex.expression
            );
            let fig = ex.figure.map(|f| f());
            let p = problem::parse_full(ls.key, ex.expression, ex.prompt[0], fig.as_ref())
                .unwrap_or_else(|| panic!("{}: example does not parse: {}", ls.key, ex.expression));
            let tol = p.tolerance().map(crate::diagnosis::ds);
            let choices: Option<Vec<String>> = ex
                .choices
                .map(|c| c.iter().map(|s| s.to_string()).collect());
            let solved = p.answer_among(choices.as_deref()).unwrap();
            let solved = solved.to_answer_string();
            assert_eq!(
                check_answer_tol(
                    ex.input,
                    ex.lowest_terms,
                    &solved,
                    ex.answer,
                    choices.as_deref(),
                    tol.as_deref(),
                ),
                Ok(true),
                "{}: example answer {} but the problem gives {solved}",
                ls.key,
                ex.answer
            );
            // The answer is shown at the end of the worked example.
            let shown = ex.answer.replace('-', "\u{2212}");
            let last = ex.steps.last().unwrap();
            assert!(
                last.expression.is_some_and(|e| e.contains(&shown))
                    || last.text[0].contains(&shown),
                "{}: last step does not show {shown}",
                ls.key
            );
            // Cycle 45: only a story, whose prompt is the whole question, has no expression.
            assert_eq!(
                ex.expression.is_empty(),
                crate::curriculum::STORY_SKILLS.contains(&ls.key),
                "{}",
                ls.key
            );
        }
    }

    #[test]
    fn step_expressions_are_true_maths() {
        let mut checked = 0;
        let mut w78 = 0;
        let new: Vec<&str> = WORLDS[6..8]
            .iter()
            .flat_map(|w| w.skills.iter().map(|s| s.key))
            .collect();
        for ls in all() {
            if crate::curriculum::EXTRA_SKILLS.contains(&ls.key) {
                // Cycle 26: checked by `extra_lesson_steps_are_true`.
                continue;
            }
            if WORLDS[8..]
                .iter()
                .any(|w| w.skills.iter().any(|s| s.key == ls.key))
            {
                // Worlds 9–11: checked by `worlds_9_to_11_step_expressions_are_true`.
                continue;
            }
            if new.contains(&ls.key) || crate::curriculum::STORY_SKILLS.contains(&ls.key) {
                // Worlds 7–8 (and the cycle 45 stories): x is the example's answer (equations, angles, Pythagoras), or
                // any value for identities (like terms are checked at x = 2 and x = 5).
                let ans = crate::answer::parse_number(ls.example.answer)
                    .filter(|r| r.den == 1)
                    .map(|r| r.num as i64);
                let xs: Vec<Option<i64>> = if ls.key == "simplify_like_terms" {
                    vec![Some(2), Some(5)]
                } else {
                    vec![ans]
                };
                for s in ls.example.steps {
                    let Some(e) = s.expression else { continue };
                    assert!(
                        notation_ok(&e.replace(';', ",")),
                        "{}: bad notation {e:?}",
                        ls.key
                    );
                    assert!(!e.contains('-'), "{}: ASCII minus {e:?}", ls.key);
                    for part in e.split([';', '→']) {
                        for x in &xs {
                            match check_w78_line(part, *x) {
                                Some(false) => panic!("{}: false maths {part:?}", ls.key),
                                Some(true) => w78 += 1,
                                None => {}
                            }
                        }
                    }
                }
                continue;
            }
            for s in ls.example.steps {
                let Some(e) = s.expression else { continue };
                // ';' separates two lines of maths in one step.
                assert!(
                    notation_ok(&e.replace(';', ",")),
                    "{}: bad notation {e:?}",
                    ls.key
                );
                assert!(!e.contains('-'), "{}: ASCII minus {e:?}", ls.key);
                // Each part between ';', ',' or '→' that is plain arithmetic must be true.
                for part in e.split([';', ',', '→']) {
                    match eval::check_line(part) {
                        Some(false) => panic!("{}: false maths {part:?}", ls.key),
                        Some(true) => checked += 1,
                        None => {}
                    }
                }
            }
        }
        assert!(checked >= 60, "only {checked} lines verified");
        assert!(w78 >= 25, "only {w78} world 7–8 lines verified");
    }

    /// Cycle 37: the `triangle_angle_sum` lesson comes right after `angles`, explains why the
    /// sum is 180° (corners torn off make a straight line), the special triangles and the
    /// exterior angle, and its example figure is drawn with its numbers.
    #[test]
    fn triangle_angle_sum_lesson() {
        let keys: Vec<&str> = all().map(|l| l.key).collect();
        let i = keys
            .iter()
            .position(|k| *k == "triangle_angle_sum")
            .unwrap();
        assert_eq!((keys[i - 1], keys[i + 1]), ("angles", "pythagoras"));
        let ls = find("triangle_angle_sum").unwrap();
        let text: Vec<&str> = ls.steps.iter().map(|t| t[0]).collect();
        let en = text.join(" ");
        for w in [
            "180°",
            "straight line",
            "equilateral",
            "60°",
            "isosceles",
            "base angles",
            "right triangle",
            "90°",
            "Exterior angle",
            "sum of the two opposite",
        ] {
            assert!(en.contains(w), "{w} missing in {en}");
        }
        // Every language mentions 180° in the intro and 60° / 90° in the special cases.
        for lang in 0..5 {
            assert!(ls.intro[lang].contains("180°"), "{lang}");
            let st = ls
                .steps
                .iter()
                .map(|t| t[lang])
                .collect::<Vec<_>>()
                .join(" ");
            assert!(st.contains("60°") && st.contains("90°"), "{lang}");
        }
        let Some(Figure::Triangle {
            points,
            angles,
            names,
            ..
        }) = ls.example.figure.map(|f| f())
        else {
            panic!("no triangle figure");
        };
        assert!(names);
        assert_eq!(angles.get("A").map(String::as_str), Some("45°"));
        assert_eq!(angles.get("B").map(String::as_str), Some("65°"));
        assert_eq!(angles.get("C").map(String::as_str), Some("?"));
        // Drawn to scale: the angle at C is the answer, 70°.
        let (c, a, b) = (points[2], points[0], points[1]);
        let ang = |o: [f64; 2], p: [f64; 2], q: [f64; 2]| {
            let (u, v) = ([p[0] - o[0], p[1] - o[1]], [q[0] - o[0], q[1] - o[1]]);
            ((u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1])))
                .acos()
                .to_degrees()
        };
        assert!((ang(c, a, b) - 70.0).abs() < 0.5);
        assert!((ang(a, b, c) - 45.0).abs() < 0.5);
        assert_eq!(related("find_angle"), ["triangle_angle_sum"]);
        assert!(related("triangle_angle_sum").is_empty());
        // The World 10 reminder: find_angle's tip names the 180° sum and the 90° of the acute
        // angles in every language.
        let fa = find("find_angle").unwrap();
        for lang in 0..5 {
            assert!(
                fa.tips
                    .iter()
                    .any(|t| t[lang].contains("180°") && t[lang].contains("90°")),
                "{lang}"
            );
        }
    }

    /// Proofreading fixes from QA (cycle 7, round 1) stay fixed.
    #[test]
    fn proofread_phrases_stay_fixed() {
        let banned = [
            (2, "Kentzea kentzea"),
            (2, "10etik beherako"),
            (2, "Behin batean"),
            (2, "plus bat"),
            (2, "ahoa dela"),
            (3, "Això és!"),
            (3, "en portes"),
        ];
        for ls in all() {
            for t in all_texts(ls) {
                for (lang, b) in banned {
                    assert!(!t[lang].contains(b), "{}: {:?}", ls.key, t[lang]);
                }
                // Basque: two percentages in a row ("% 30 % 10 …") or a percentage followed
                // straight by another number ("% 35 100etik") read badly.
                let w: Vec<&str> = t[2].split_whitespace().collect();
                for i in 0..w.len().saturating_sub(2) {
                    let num = |s: &str| s.starts_with(|c: char| c.is_ascii_digit());
                    // "% 40, 3/4" is a list, fine; "% 30 % 10" is not.
                    let bare = w[i + 1].chars().all(|c| c.is_ascii_digit());
                    if w[i] == "%" && bare {
                        let next = w[i + 2];
                        assert!(
                            next != "%" && !num(next),
                            "{}: awkward percentages in {:?}",
                            ls.key,
                            t[2]
                        );
                    }
                }
            }
        }
    }

    /// Cycle 14 leftover: decimals in es/eu/ca/gl prose use the decimal comma (`35,5`).
    /// Step *expressions* keep the documented practice notation (`35.5`), which the checker
    /// and the client's MathText read.
    #[test]
    fn prose_decimals_use_the_locale_comma() {
        for ls in all() {
            for t in all_texts(ls) {
                for (lang, text) in t.iter().enumerate().skip(1) {
                    let c: Vec<char> = text.chars().collect();
                    for w in c.windows(3) {
                        assert!(
                            !(w[0].is_ascii_digit() && w[1] == '.' && w[2].is_ascii_digit()),
                            "{} [{lang}]: decimal point in prose {text:?}",
                            ls.key
                        );
                    }
                }
            }
        }
    }

    /// Cycle 14 leftover: the find_angle mistake is about mixing up the sides (that is what
    /// gives the other acute angle, 90° − x), not about "using sin or cos".
    #[test]
    fn find_angle_mistake_wording() {
        let ls = find("find_angle").unwrap();
        let m = &ls.mistakes[0];
        assert!(m[0].contains("90° − x"), "{}", m[0]);
        assert!(m[0].contains("sides"), "{}", m[0]);
        assert!(!m[0].contains("with sin or cos"), "{}", m[0]);
        for t in m.iter() {
            assert!(t.contains("90° − x"), "{t}");
        }
    }

    /// Cycle 14 leftover: symbolic powers in lesson prose use the forms MathText renders.
    #[test]
    fn symbolic_powers_in_lessons_render() {
        for ls in all() {
            for t in all_texts(ls) {
                for text in t.iter() {
                    if let Err(e) = crate::testmath::symbolic_powers_ok(text) {
                        panic!("{}: {e} in {text:?}", ls.key);
                    }
                }
            }
        }
    }

    #[test]
    fn serializes_contract_shape() {
        let ls = find("add_within_100").unwrap();
        let v = serde_json::to_value(ls.to_out(8, L10n::same("T"))).unwrap();
        assert_eq!(v["skill_id"], 8);
        for k in ["title", "intro"] {
            assert_eq!(v[k].as_object().unwrap().len(), 5, "{k}");
        }
        assert!(v["steps"].as_array().unwrap().len() >= 2);
        assert_eq!(v["example"]["expression"], "47 + 38 = ?");
        assert_eq!(v["example"]["answer"], "85");
        assert!(v["example"]["prompt"]["eu"].is_string());
        let st = &v["example"]["steps"][0];
        assert!(st["text"]["gl"].is_string());
        assert!(st.get("expression").is_some());
        assert!(v["tips"].is_array() && v["common_mistakes"].is_array());
        // Cycle 39: plus `real_life` and `real_life_icon`.
        assert_eq!(v.as_object().unwrap().len(), 9);
        assert_eq!(v["real_life_icon"], "sport");
        let rl = v["real_life"].as_array().unwrap();
        assert!((1..=2).contains(&rl.len()));
        assert!(rl[0]["text"]["ca"].is_string());
        assert!(rl[0]["example"]["answer"]["eu"].is_string());
        assert!(v["example"]["figure"].is_null());
        let ls = find("pythagoras").unwrap();
        let v = serde_json::to_value(ls.to_out(40, L10n::same("T"))).unwrap();
        assert_eq!(v["example"]["figure"]["type"], "triangle");
        assert_eq!(v["example"]["figure"]["labels"]["BC"], "x");
    }

    /// Cycle 46: Ruffini's table in the lesson is the real one of its example, and every world 17
    /// lesson links to what it builds on (existing lessons, never itself).
    #[test]
    fn world_17_lessons() {
        let ls = find("ruffini_division").unwrap();
        let Some(Figure::Ruffini { root, rows }) = ls.example.figure.map(|f| f()) else {
            panic!("no table");
        };
        let (a, b, c) = crate::generators::world17::ruffini(&[8, -5, -2, 1], root);
        let text = |v: &[i64]| {
            v.iter()
                .map(|x| crate::diagnosis::n(*x))
                .collect::<Vec<_>>()
        };
        assert_eq!(rows[0], text(&a));
        assert_eq!(rows[1][1..], text(&b)[1..]);
        assert_eq!((rows[1][0].as_str(), &rows[2]), ("", &text(&c)));
        assert_eq!(rows[2].last().unwrap(), ls.example.answer);
        let w18 = crate::diagnosis::functions::KEYS;
        let lp = crate::diagnosis::linprog::KEYS;
        for k in crate::diagnosis::algebra3::KEYS.iter().chain(w18).chain(lp) {
            assert!(!related(k).is_empty(), "{k}");
            for r in related(k) {
                assert!(r != k && find(r).is_some(), "{k} -> {r}");
            }
        }
    }

    /// Every world 8 and 10 lesson has a figure (world 10 triangles with angle labels, except
    /// special angles), plus the two graph lessons and the two world 12 chart lessons; the
    /// others none.
    #[test]
    fn world_8_lessons_have_figures() {
        for ls in all() {
            let in_world = |i: usize| WORLDS[i].skills.iter().any(|s| s.key == ls.key);
            let expected = (in_world(7) && ls.key != "problems_geometry")
                || (in_world(9) && ls.key != "special_angles")
                || [
                    "linear_functions",
                    "tangent_slope",
                    "read_charts",
                    "pie_charts",
                    "money_change",
                    "time_clock",
                ]
                .contains(&ls.key)
                || in_world(12)
                || ls.key == "growth_decay"
                || ls.key == "area_under_curve"
                || ls.key == "sets_venn"
                || ls.key == "ruffini_division"
                || crate::curriculum::LINPROG_SKILLS.contains(&ls.key)
                || (in_world(17) && !matches!(ls.key, "function_domain" | "limits_infinity"));
            assert_eq!(ls.example.figure.is_some(), expected, "{}", ls.key);
            if let Some(f) = ls.example.figure {
                match f() {
                    Figure::Triangle { angles, .. } => {
                        // World 10, and the cycle 37 triangle angle sum (world 8).
                        assert_eq!(
                            !angles.is_empty(),
                            in_world(9) || ls.key == "triangle_angle_sum",
                            "{}",
                            ls.key
                        )
                    }
                    Figure::Graph { .. } => assert!(
                        in_world(8)
                            || in_world(10)
                            || in_world(12)
                            || in_world(17)
                            || crate::curriculum::LINPROG_SKILLS.contains(&ls.key)
                            || ls.key == "transformations"
                            || ls.key == "growth_decay"
                            || ls.key == "area_under_curve",
                        "{}",
                        ls.key
                    ),
                    Figure::Clock { .. } => assert_eq!(ls.key, "time_clock"),
                    Figure::Coins { .. } => assert_eq!(ls.key, "money_change"),
                    Figure::BarChart { .. } => assert_eq!(ls.key, "read_charts"),
                    Figure::Venn { .. } => assert_eq!(ls.key, "sets_venn"),
                    Figure::Ruffini { .. } => assert_eq!(ls.key, "ruffini_division"),
                    Figure::PieChart { spinner, .. } => {
                        assert!(!spinner);
                        assert_eq!(ls.key, "pie_charts")
                    }
                    _ => assert!(in_world(7), "{}", ls.key),
                }
            }
        }
    }

    /// One `a = b ≈ c` line: evaluable consecutive sides must be equal (`=`, 1e-9) or close
    /// (`≈`, 0.05). `Some(true)` when at least one comparison was made and all hold.
    fn line_holds(line: &str, x: Option<f64>) -> Option<bool> {
        let mut sides: Vec<(bool, &str)> = Vec::new();
        for (k, part) in line.split(" ≈ ").enumerate() {
            for (j, side) in part.split(" = ").enumerate() {
                sides.push((k > 0 && j == 0, side));
            }
        }
        let mut prev: Option<f64> = None;
        let mut approx_since = false;
        let mut compared = false;
        for (approx, side) in sides {
            approx_since |= approx;
            match crate::testmath::fval(side, x) {
                Some(v) => {
                    if let Some(p) = prev {
                        let tol = if approx_since {
                            0.05
                        } else {
                            1e-9 * p.abs().max(1.0)
                        };
                        if (v - p).abs() > tol {
                            return Some(false);
                        }
                        compared = true;
                    }
                    prev = Some(v);
                    approx_since = false;
                }
                None => {
                    // A side that is not plain maths (m, f′(2), F(x), …) breaks the chain.
                    prev = None;
                    approx_since = false;
                }
            }
        }
        compared.then_some(true)
    }

    #[test]
    fn worlds_9_to_11_step_expressions_are_true() {
        assert_eq!(line_holds("2 + 2 = 5", None), Some(false));
        assert_eq!(line_holds("x = 10 × sin 35° ≈ 5.7", None), Some(true));
        let mut verified = 0;
        for w in &WORLDS[8..] {
            for s in w.skills {
                let ls = find(s.key).unwrap();
                let ans = crate::answer::parse_number(ls.example.answer)
                    .map(|r| r.num as f64 / r.den as f64);
                for st in ls.example.steps {
                    let Some(e) = st.expression else { continue };
                    assert!(!e.contains('-') && !e.contains('\''), "{}: {e:?}", ls.key);
                    for part in e.split("; ") {
                        // True as an identity in x (two values), or at the example's answer.
                        let id = [1.3, 2.7]
                            .iter()
                            .all(|v| line_holds(part, Some(*v)) != Some(false));
                        let at_ans = line_holds(part, ans) != Some(false);
                        assert!(id || at_ans, "{}: false maths {part:?}", ls.key);
                        if line_holds(part, Some(1.3)) == Some(true)
                            || line_holds(part, ans) == Some(true)
                        {
                            verified += 1;
                        }
                    }
                }
            }
        }
        assert!(verified >= 20, "only {verified} world 9–11 lines verified");
    }

    /// One step line of a cycle 26 lesson: euros, clock times plus/minus minutes, unit
    /// equalities, or plain arithmetic. `None` when the line is not checkable.
    fn extra_line(line: &str) -> Option<bool> {
        use crate::answer::{parse_number, parse_time};
        let line = line.trim();
        let sides: Vec<&str> = line.split(" = ").collect();
        if sides.len() < 2 {
            return None;
        }
        // Clock: `3:40 + 20 min = 4:00`.
        if line.contains(':') {
            let (lhs, rhs) = (sides[0], sides[1]);
            let (t, rest) = lhs.split_once(' ')?;
            let (op, d) = rest.split_once(' ')?;
            let d: i64 = d.strip_suffix(" min")?.parse().ok()?;
            let (a, b) = (parse_time(t)?, parse_time(rhs)?);
            let r = if op == "+" { a + d } else { a - d };
            return Some(r.rem_euclid(720) == b);
        }
        // Units: every side `number unit` in the same quantity, compared in base units.
        let size = |u: &str| match u {
            "mm" | "g" | "ml" | "min" => Some(1i128),
            "cm" => Some(10),
            "m" | "kg" | "l" => Some(1000),
            "km" => Some(1_000_000),
            "h" => Some(60),
            _ => None,
        };
        let unit_val = |s: &str| {
            let (n, u) = s.trim().split_once(' ')?;
            let v = parse_number(n)?;
            Some(v.num * size(u)? * 1000 / v.den)
        };
        if sides.iter().all(|s| unit_val(s).is_some()) && !line.contains('€') {
            let v: Vec<i128> = sides.iter().map(|s| unit_val(s).unwrap()).collect();
            return Some(v.windows(2).all(|w| w[0] == w[1]));
        }
        eval::check_line(&line.replace(" €", ""))
    }

    #[test]
    fn extra_lesson_steps_are_true() {
        let mut checked = 0;
        for ls in all().filter(|l| crate::curriculum::EXTRA_SKILLS.contains(&l.key)) {
            for s in ls.example.steps {
                let Some(e) = s.expression else { continue };
                assert!(notation_ok_extra(e), "{}: bad notation {e:?}", ls.key);
                assert!(!e.contains('-'), "{}: ASCII minus {e:?}", ls.key);
                for part in e.split([';', '→']) {
                    match extra_line(part) {
                        Some(false) => panic!("{}: false maths {part:?}", ls.key),
                        Some(true) => checked += 1,
                        None => {}
                    }
                }
            }
        }
        assert!(checked >= 12, "only {checked} cycle 26 lines verified");
        // The checker does reject wrong lines.
        assert_eq!(extra_line("3:40 + 20 min = 4:05"), Some(false));
        assert_eq!(extra_line("3.5 m = 35 cm"), Some(false));
        assert_eq!(extra_line("3.65 € + 0.35 € = 4.10 €"), Some(false));
    }
}
