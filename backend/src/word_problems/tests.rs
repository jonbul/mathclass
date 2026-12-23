//! Every situation, thousands of times: the answer recomputed from the numbers of the text by a
//! formula written here (not the table's), the same numbers in the five languages, no "1 …",
//! lengths, one right choice, mistakes and sessions.

use super::*;
use crate::answer::{answers_match, check_answer, parse_number};
use crate::diagnosis::{diagnose, possible_codes, QuestionView, CODES};
use crate::generators::{generate as session, generate_at, Kind};
use rand::{rngs::StdRng, SeedableRng};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Longest story allowed (the spec asks for about 200 characters).
const MAX_CHARS: usize = 215;

/// The answer from the numbers of the English text, in reading order; for a "which
/// calculation" question, the value the right calculation must have.
fn expected(id: &str, n: &[f64]) -> f64 {
    match id {
        // world 2
        "bus_get_on" | "older_brother" | "cars_before" => n[0] + n[1],
        "stickers_given" | "apples_pears" | "pages_to_read" | "saving_for_game" => n[0] - n[1],
        "book_and_notebook" => n[0] - n[1] - n[2],
        "train_carriage" => n[0] - n[1] + n[2],
        "team_wins_by" => n[0] + n[1] - n[2],
        "swimming_club" => n[0] + n[1],
        "money_at_fair" => n[1] - n[2],
        // world 3
        "pencil_boxes" | "cinema_rows" => n[0] * n[1],
        "strawberries" | "tournament_teams" => n[0] / n[1],
        "cars_needed" => (n[0] / n[1]).ceil(),
        "biscuits_left_over" => n[0] % n[1],
        "tickets_change" => n[2] - n[0] * n[1],
        "card_packs" => n[0] * n[1] + n[2],
        "orange_crates" => n[0] * n[1] - n[2],
        "shared_present" => (n[1] + n[2]) / n[0],
        "school_footballs" => n[1] * n[2],
        "bakery_bags" => n[0] / n[1] * n[2],
        // world 4 (a fraction counts as two numbers)
        "pizza_left" => (n[0] - n[1]) / n[0],
        "walk_to_school" | "rope_used" => n[0] * n[1] / n[2],
        "cake_together" | "flour_and_sugar" => n[0] / n[1] + n[2] / n[3],
        "music_lesson" => 60.0 * n[0] / n[1],
        "money_left_book" => n[0] * (1.0 - n[1] / n[2]),
        "juice_glasses" => n[0] / (n[1] / n[2]),
        "vegetable_garden" => 1.0 - n[0] / n[1] - n[2] / n[3],
        "fruit_shop" => n[0] * (1.0 - n[1] / n[2]) - n[3],
        "mountain_walk" => n[0] * (1.0 - n[2] / n[3]),
        "whole_book" => n[0] / (n[1] / n[2]),
        // world 5
        "sports_team" | "jacket_discount" => n[0] * n[1] / 100.0,
        "recipe_eggs" | "green_paint" => n[1] * n[2] / n[0],
        "trainers_price" | "bike_sale" => n[0] * (1.0 - n[1] / 100.0),
        "town_grows" => n[0] * (1.0 + n[1] / 100.0),
        "ribbon_pieces" => 100.0 * n[0] / n[1],
        "game_price_drop" => 100.0 * (1.0 - n[1] / n[0]),
        "car_petrol" => n[3] / n[1] * n[0] * n[2],
        "club_card" => n[1] * (1.0 - n[2] / 100.0),
        "saving_together" => n[2] * n[0] / (n[0] + n[1]),
        // world 7
        "think_add" => n[1] - n[0],
        "cinema_tickets" => n[1] / n[0],
        "biscuit_tin" => n[0] + n[1],
        "crayons_tables" => n[0] * n[1],
        "taxi_ride" | "weekly_savings" => (n[2] - n[0]) / n[1],
        "think_times" => (n[2] + n[1]) / n[0],
        "notebooks_and_pen" => (n[2] - n[1]) / n[0],
        "mother_daughter" => n[1] / (n[0] + 1.0),
        "stickers_between_two" => (n[0] - n[1]) / 2.0,
        "climbing_club" => (n[3] - n[0]) / n[1],
        "bike_rental" => n[0] / (n[2] - n[1]),
        // world 8
        "garden_fence" | "poster_ribbon" => 2.0 * (n[0] + n[1]),
        "room_carpet" => n[0] * n[1],
        "box_of_cubes" => n[0] * n[1] * n[2],
        "pizza_angle" => 360.0 / n[0],
        "park_shortcut" => n[0].hypot(n[1]),
        "mast_cable" => (n[0] * n[0] - n[1] * n[1]).sqrt(),
        "paint_tins" => n[0] * n[1] / n[2],
        "bike_wheel" => 2.0 * n[0] * n[1],
        "garden_pool" => n[0] * n[1] - n[2] * n[2],
        "field_fence_cost" => 4.0 * n[0] * n[1],
        "fish_tank" => n[1] * n[2] * n[3],
        "house_roof" => (180.0 - n[0]) / 2.0,
        _ => panic!("{id}: write its formula here"),
    }
}

/// The numbers of a text in reading order (`3,14` and `3.14` are the same number).
fn numbers(text: &str) -> Vec<f64> {
    let c: Vec<char> = text.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        let mut s = String::new();
        while digit(i) || (matches!(c.get(i), Some('.' | ',')) && digit(i + 1)) {
            s.push(if c[i] == ',' { '.' } else { c[i] });
            i += 1;
        }
        out.push(s.parse().unwrap());
    }
    out
}

fn ratio_f(r: Ratio) -> f64 {
    r.num as f64 / r.den as f64
}

/// `lhs = rhs` in x, both sides linear: its solution.
fn solve_equation(e: &str) -> f64 {
    let (l, r) = e.split_once(" = ").unwrap();
    let at = |s: &str, x: i64| ratio_f(crate::diagnosis::algebra::value_at(s, x).unwrap());
    let f = |x: i64| at(l, x) - at(r, x);
    let (f0, f60) = (f(0), f(60));
    60.0 * f0 / (f0 - f60)
}

fn value_of(expr: &str) -> f64 {
    if expr.contains('x') {
        solve_equation(expr)
    } else {
        ratio_f(eval::eval(expr).unwrap_or_else(|| panic!("{expr}")))
    }
}

fn view<'a>(key: &'a str, q: &'a Question) -> QuestionView<'a> {
    QuestionView {
        skill_key: key,
        expression: &q.expression,
        prompt_en: &q.prompt.en,
        answer: &q.answer,
        input: q.input,
        lowest_terms: q.lowest_terms,
        choices: q.choices.as_deref(),
        figure: None,
        tolerance: None,
    }
}

/// `n` questions of every situation: `(skill, situation, numbers, question)`.
fn each(n: usize, mut f: impl FnMut(&'static str, &'static Situation, &Slots, &Question)) {
    let mut rng = StdRng::seed_from_u64(45);
    for (key, all) in SKILLS {
        for s in *all {
            for _ in 0..n {
                let slots = s.draw(&mut rng);
                let q = s.question(&slots, &mut rng);
                f(key, s, &slots, &q);
            }
        }
    }
}

// ------------------------------------------------------------------ the tables

#[test]
fn tables_are_complete() {
    assert_eq!(SKILLS.iter().map(|(k, _)| *k).collect::<Vec<_>>(), KEYS);
    let mut ids = HashSet::new();
    for (key, all) in SKILLS {
        assert!(all.len() >= 8, "{key}: {} situations", all.len());
        // A 10-question session asks 4, 3 and 3 at each level without repeating a story.
        for (level, need) in [(0, 4), (1, 3), (2, 3)] {
            let n = all.iter().filter(|s| s.level == level).count();
            assert!(n >= need, "{key}: {n} situations at level {level}");
        }
        let two_steps = all.iter().filter(|s| s.steps.len() >= 2).count();
        let need = if *key == "problems_add_sub" { 2 } else { 3 };
        assert!(two_steps >= need, "{key}: {two_steps} with two steps");
        assert!(all.iter().any(|s| matches!(s.ask, Ask::Plan(..))), "{key}");
        let plans = all.iter().filter(|s| matches!(s.ask, Ask::Plan(..)));
        assert!(plans.count() * 4 <= all.len(), "{key}: mostly typed");
        assert!(all.iter().any(|s| s.extra.is_some()), "{key}");
        for s in *all {
            assert!(ids.insert(s.id), "{} twice", s.id);
            assert!(!s.steps.is_empty());
            assert!(s.extra.is_none() || s.level == 2, "{}: extra number", s.id);
            assert_eq!(s.equation.is_some(), *key == "problems_equations");
            // Every language uses exactly the same slots.
            let slots = |t: &str| -> Vec<char> {
                let mut v: Vec<char> = pieces(t)
                    .iter()
                    .filter_map(|p| match p {
                        Piece::Slot(c, _) => Some(*c),
                        _ => None,
                    })
                    .collect();
                v.sort_unstable();
                v
            };
            let mut en = slots(s.text[0]);
            for t in &s.text[1..] {
                // (a denominator may be written once or twice)
                let mut a = slots(t);
                a.dedup();
                let mut b = en.clone();
                b.dedup();
                assert_eq!(a, b, "{}: {t}", s.id);
            }
            // The extra slot is in no step; every other one is used.
            let used: String = s
                .steps
                .iter()
                .map(|st| match st {
                    Step::Calc(_, c) => c.to_string(),
                    Step::DivRem(a, b) => format!("{{{a}}}{{{b}}}"),
                })
                .collect();
            en.dedup();
            for c in en {
                let is_used = used.contains(&format!("{{{c}}}"));
                assert_eq!(is_used, s.extra != Some(c), "{}: slot {c}", s.id);
            }
            let codes: Vec<&str> = match &s.ask {
                Ask::Plan(_, w) => w.iter().map(|x| x.0).collect(),
                _ => s.slips.iter().map(|x| x.0).collect(),
            };
            assert!(!codes.is_empty(), "{}: no mistakes", s.id);
            for c in codes {
                assert!(CODES.contains(&c), "{}: {c}", s.id);
                assert!(crate::mistakes::labels::has_label(c), "{c}");
            }
            if s.extra.is_some() {
                assert!(s.slips.iter().any(|x| x.0 == "extra_number_used"));
            }
            // Spanish questions open with ¿; the last sentence is the question or an
            // instruction about it.
            assert!(s.text[1].contains('¿') && s.text.iter().all(|t| t.contains('?')));
            assert!(!s.text[3].contains('\''), "{}: ca apostrophe", s.id);
        }
    }
}

#[test]
fn basque_and_catalan_forms() {
    for (n, w) in [
        (2, "2ko"),
        (5, "5eko"),
        (10, "10eko"),
        (11, "11ko"),
        (15, "15eko"),
        (20, "20ko"),
        (21, "21eko"),
        (25, "25eko"),
        (30, "30eko"),
        (35, "35eko"),
        (40, "40ko"),
        (45, "45eko"),
        (50, "50eko"),
        (60, "60ko"),
        (100, "100eko"),
        (120, "120ko"),
        (1000, "1000ko"),
    ] {
        assert_eq!(eu_ko(n), w);
    }
    assert_eq!((ca_de(11), ca_de(12)), ("d’11".into(), "de 12".into()));
}

#[test]
fn templates_read_back() {
    let s = &whole::ALL[0];
    let q = s.text[0].replace("{a}", "12").replace("{b}", "5");
    let (r, slots) = read("problems_add_sub", &q).unwrap();
    assert_eq!((r.id, slots[&'a'], slots[&'b']), (s.id, 12, 5));
    assert_eq!(situation_id(&q), Some("bus_get_on"));
    assert!(read("problems_mul_div", &q).is_none());
    assert!(read("problems_add_sub", &format!("{q} ")).is_none());
    assert!(situation_id("Solve").is_none());
    assert_eq!(unfill("{a} de {a}", "3 de 4"), None);
}

// ------------------------------------------------------------------ generated questions

#[test]
fn answers_recomputed_from_the_text_in_five_languages() {
    let mut longest = 0;
    each(600, |key, s, slots, q| {
        let ctx = format!("{} {slots:?} {:?}", s.id, q.prompt);
        let n = numbers(&q.prompt.en);
        let want = expected(s.id, &n);
        // The answer, and for a choice question exactly one right calculation.
        if let Some(choices) = &q.choices {
            assert_eq!(q.kind, Kind::Choice, "{ctx}");
            assert_eq!(choices.len(), 4, "{ctx}");
            let right: Vec<&String> = choices
                .iter()
                .filter(|c| (value_of(c) - want).abs() < 1e-9)
                .collect();
            assert_eq!(right, [&q.answer], "{ctx}: {choices:?}");
        } else {
            let got = ratio_f(parse_number(&q.answer).unwrap());
            assert!((got - want).abs() < 1e-9, "{ctx}: {} ≠ {want}", q.answer);
            assert!(want > 0.0, "{ctx}");
            assert_eq!(
                check_answer(q.input, false, &q.answer, &q.answer, None),
                Ok(true)
            );
            match q.input {
                Input::Integer => assert!(q.answer.parse::<i64>().unwrap() >= 2, "{ctx}"),
                Input::Fraction => assert!(q.answer.len() <= 6, "{ctx}"),
                Input::Decimal => assert_eq!(s.id, "bike_wheel"),
                _ => panic!("{ctx}"),
            }
        }
        assert!(q.expression.is_empty() && q.figure.is_none());
        // The same numbers in every language, and each language is its own template.
        let sorted = |t: &str| {
            let mut v = numbers(t);
            v.sort_by(f64::total_cmp);
            v
        };
        for (lang, t) in q.prompt.all().into_iter().enumerate() {
            assert_eq!(sorted(t), sorted(&q.prompt.en), "{ctx} [{lang}]");
            assert_eq!(unfill(s.text[lang], t).as_ref().map(|m| m.len()), {
                read(key, &q.prompt.en).map(|(_, m)| m.len())
            });
            let len = t.chars().count();
            longest = longest.max(len);
            assert!(len <= MAX_CHARS, "{ctx} [{lang}]: {len} characters");
            for bad in ["{", "}", "  ", " .", " ,", " ?", "..", "*"] {
                assert!(!t.contains(bad), "{ctx} [{lang}]: {bad:?}");
            }
            // Nothing is counted as "1 apples": a loose 1 is only the side of a unit cube, the
            // litre of the fish tank or the top of a fraction.
            let c: Vec<char> = t.chars().collect();
            for i in 0..c.len() {
                let d = |j: usize| c.get(j).is_some_and(|x| x.is_ascii_digit());
                if c[i] == '1' && !d(i + 1) && (i == 0 || !(d(i - 1) || c[i - 1] == ',')) {
                    let rest: String = c[i + 1..].iter().collect();
                    assert!(
                        rest.starts_with('/')
                            || (s.id == "box_of_cubes" && rest.starts_with(" cm"))
                            || (s.id == "fish_tank"
                                && (rest.starts_with(" dm³ =") || rest.starts_with(" lit"))),
                        "{ctx} [{lang}]: a lone 1"
                    );
                }
            }
        }
    });
    assert!(longest > 150, "{longest}");
}

/// The steps shown are true, reach the answer, and every language says why.
#[test]
fn explanations_show_the_operations() {
    each(60, |_, s, slots, q| {
        let e = q.explanation.as_ref().unwrap();
        let sol = s.solve(slots).unwrap();
        for l in &sol.lines {
            let t = l.en.split(" (").next().unwrap();
            if !l.en.contains("remainder") {
                assert_eq!(eval::check_line(t), Some(true), "{}: {t}", s.id);
            }
        }
        if !matches!(s.ask, Ask::Plan(..)) {
            assert!(
                sol.lines.last().unwrap().en.ends_with(&q.answer),
                "{}",
                s.id
            );
        }
        for (lang, t) in e.all().into_iter().enumerate() {
            assert!(t.contains(sol.lines.last().unwrap().all()[lang]), "{t}");
            assert!(!t.contains('{') && !t.contains('}'), "{t}");
            assert!(t.ends_with('.') && t.chars().count() <= 260, "{t}");
        }
        if let Some(eq) = s.equation_line(slots) {
            let x = ratio_f(sol.value());
            assert!((solve_equation(&eq) - x).abs() < 1e-9, "{}: {eq}", s.id);
            assert!(e
                .all()
                .iter()
                .all(|t| t.contains(&eq) && t.contains("x = ")));
        }
    });
}

#[test]
fn fraction_sums_show_the_common_denominator() {
    assert_eq!(
        common_denominator("1/2 + 1/3", "5/6").as_deref(),
        Some("3/6 + 2/6")
    );
    assert_eq!(
        common_denominator("3/8 + 1/8", "1/2").as_deref(),
        Some("4/8")
    );
    assert_eq!(common_denominator("1/5 + 2/5", "3/5"), None);
    assert_eq!(common_denominator("12 − 7", "5"), None);
    assert_eq!(
        common_denominator("1 − 1/4", "3/4").as_deref(),
        Some("4/4 − 1/4")
    );
}

/// Each listed mistake (and stopping half way) is recognised, with its message; the right
/// answer never is.
#[test]
fn mistakes_are_diagnosed() {
    let mut seen: HashMap<&str, HashSet<&str>> = HashMap::new();
    each(60, |key, s, slots, q| {
        let v = view(key, q);
        assert!(diagnose(&v, &q.answer).is_none(), "{}", s.id);
        assert!(!possible_codes(&v).is_empty(), "{}", s.id);
        let sol = s.solve(slots).unwrap();
        let mut wrong: Vec<(&str, String)> = sol.wrong.clone();
        for (code, calc) in s.slips {
            let Some(r) = s.slip_value(calc, slots) else {
                continue;
            };
            if r != sol.value() {
                wrong.push((code, s.show(r).replace('−', "-")));
            }
        }
        if sol.wrong.is_empty() {
            for r in &sol.values[..sol.values.len() - 1] {
                if *r != sol.value() {
                    wrong.push(("stopped_early", s.show(*r)));
                }
            }
        }
        for (code, given) in wrong {
            // (typed whole numbers only accept whole numbers or fractions by value)
            let Some(d) = diagnose(&v, &given) else {
                panic!("{} {slots:?}: {code} ({given}) not recognised", s.id)
            };
            for t in d.message.all() {
                assert!(!t.contains('{') && t.ends_with('.'), "{t}");
            }
            assert!(!d.message.es.contains("cálculo no encaja") || d.code == "wrong_operation");
            if d.code == code {
                seen.entry(s.id).or_default().insert(code);
            }
        }
    });
    // Every code a situation lists is really given at least once.
    for (_, all) in SKILLS {
        for s in *all {
            let codes: Vec<&str> = match &s.ask {
                Ask::Plan(_, w) => w.iter().map(|x| x.0).collect(),
                _ => s.slips.iter().map(|x| x.0).collect(),
            };
            for c in codes {
                assert!(seen[s.id].contains(c), "{}: {c} never recognised", s.id);
            }
        }
    }
}

#[test]
fn diagnosis_messages_use_the_story_numbers() {
    let s = whole::ALL
        .iter()
        .find(|s| s.id == "train_carriage")
        .unwrap();
    let slots: Slots = [('a', 45), ('b', 18), ('c', 12)].into();
    let q = s.question(&slots, &mut StdRng::seed_from_u64(1));
    assert_eq!(q.answer, "39");
    let d = diagnose(&view("problems_add_sub", &q), "27").unwrap();
    assert_eq!(d.code, "stopped_early");
    assert_eq!(
        d.message.es,
        "27 es solo una parte del camino: la pregunta pide algo más. 45 − 18 = 27; 27 + 12 = 39."
    );
    let e = q.explanation.unwrap();
    assert_eq!(e.eu, "Geratzen dena: 45 − 18 = 27. Guztira: 27 + 12 = 39.");
    let s = times::ALL.iter().find(|s| s.id == "cars_needed").unwrap();
    let q = s.question(&[('t', 23), ('n', 5)].into(), &mut StdRng::seed_from_u64(1));
    assert_eq!(q.answer, "5");
    assert_eq!(
        q.explanation.unwrap().ca,
        "Quants grups surten: 23 ÷ 5 = 4 (residu 3). Un més per a la resta: 4 + 1 = 5."
    );
}

// ------------------------------------------------------------------ sessions

/// Practice sessions: every situation is reachable, none is told twice, the level only grows,
/// and unneeded numbers stay out of the first half and under one in four.
#[test]
fn sessions_vary_and_grow() {
    for (key, all) in SKILLS {
        let mut seen = BTreeMap::new();
        for seed in 0..150u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let qs = session(key, &mut rng, 10).unwrap();
            let told: Vec<&Situation> = qs
                .iter()
                .map(|q| read(key, &q.prompt.en).unwrap().0)
                .collect();
            let ids: HashSet<&str> = told.iter().map(|s| s.id).collect();
            assert_eq!(ids.len(), 10, "{key} seed {seed}: a story twice");
            assert!(told.windows(2).all(|w| w[0].level <= w[1].level), "{key}");
            let extra: Vec<usize> = (0..10).filter(|i| told[*i].extra.is_some()).collect();
            assert!(extra.len() * 4 <= 10, "{key} seed {seed}: {extra:?}");
            assert!(
                extra.iter().all(|i| *i >= 5),
                "{key} seed {seed}: {extra:?}"
            );
            for id in ids {
                *seen.entry(id).or_insert(0) += 1;
            }
        }
        assert_eq!(seen.len(), all.len(), "{key}: {seen:?}");
        // A 20-question worksheet only tells a story again when its level has no other left.
        for seed in 0..40u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let qs = session(key, &mut rng, 20).unwrap();
            let told: Vec<&str> = qs
                .iter()
                .map(|q| read(key, &q.prompt.en).unwrap().0.id)
                .collect();
            assert_eq!(
                told.iter().collect::<HashSet<_>>().len(),
                all.len(),
                "{key}"
            );
            let extra = |i: &usize| all.iter().any(|s| s.id == told[*i] && s.extra.is_some());
            assert!((0..10).filter(extra).count() == 0, "{key} seed {seed}");
            assert!((0..20).filter(extra).count() <= 5, "{key} seed {seed}");
        }
    }
}

/// Each situation has plenty of different numbers (repeated practice stays fresh).
#[test]
fn situations_have_many_versions() {
    let mut rng = StdRng::seed_from_u64(9);
    for (_, all) in SKILLS {
        for s in *all {
            let n = (0..400)
                .map(|_| format!("{:?}", s.draw(&mut rng)))
                .collect::<HashSet<_>>()
                .len();
            assert!(n >= 6, "{}: only {n} versions", s.id);
        }
    }
}

/// Only these skills have stories; everything else is untouched by the new session wish.
#[test]
fn other_skills_have_no_situation() {
    let mut rng = StdRng::seed_from_u64(2);
    for key in crate::generators::GENERATOR_KEYS {
        let q = generate_at(key, &mut rng, 0, 10).unwrap();
        assert_eq!(
            situation_id(&q.prompt.en).is_some(),
            KEYS.contains(key),
            "{key}"
        );
    }
}

/// The lessons' worked examples are situations of the skill, told alike in five languages.
#[test]
fn lesson_examples_are_situations() {
    for key in KEYS {
        let ex = &crate::lessons::find(key).unwrap().example;
        let (s, slots) = read(key, ex.prompt[0]).unwrap_or_else(|| panic!("{key}"));
        for lang in 0..5 {
            assert_eq!(fill(s.text[lang], &slots, &[]), ex.prompt[lang], "{key}");
        }
        let sol = s.solve(&slots).unwrap();
        assert!(answers_match(&sol.answer, ex.answer), "{key}");
        assert!(sol.lines.len() >= 2, "{key}: a two-step example");
    }
}
