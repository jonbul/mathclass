//! Worksheets (cycle 38): seeds, determinism, count, and the paper form of every skill.

use super::*;
use crate::generators::GENERATOR_KEYS;
use std::collections::BTreeSet;

fn sheet(key: &str, seed: &str, count: usize) -> Vec<WorksheetQuestion> {
    questions(key, seed, count).unwrap_or_else(|| panic!("{key}: no sheet"))
}

fn json(qs: &[WorksheetQuestion]) -> String {
    serde_json::to_string(qs).unwrap()
}

#[test]
fn count_is_10_or_20() {
    assert_eq!(parse_count(None), Ok(10));
    assert_eq!(parse_count(Some("")), Ok(10));
    assert_eq!(parse_count(Some(" 20 ")), Ok(20));
    assert_eq!(parse_count(Some("10")), Ok(10));
    for bad in ["0", "5", "11", "15", "21", "-10", "abc", "10.0", "1e1"] {
        assert_eq!(parse_count(Some(bad)), Err(COUNT_RULES), "{bad}");
    }
}

#[test]
fn seeds_are_normalized_and_validated() {
    assert_eq!(parse_seed(None), Ok(None));
    assert_eq!(parse_seed(Some("  ")), Ok(None));
    assert_eq!(parse_seed(Some(" k7p2qx ")), Ok(Some("K7P2QX".into())));
    assert_eq!(parse_seed(Some("1")), Ok(Some("1".into())));
    assert_eq!(
        parse_seed(Some("ABCDEFGHIJKLMNOP")),
        Ok(Some("ABCDEFGHIJKLMNOP".into()))
    );
    for bad in [
        "ABCDEFGHIJKLMNOPQ",
        "AB-CD",
        "AB CD",
        "ñ",
        "a/b",
        "<x>",
        "Ä1",
    ] {
        assert_eq!(parse_seed(Some(bad)), Err(SEED_RULES), "{bad}");
    }
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..200 {
        let s = new_seed(&mut rng);
        assert_eq!(s.len(), NEW_SEED_LEN);
        assert!(s
            .chars()
            .all(|c| crate::classroom::CODE_ALPHABET.contains(c)));
        assert_eq!(parse_seed(Some(&s)), Ok(Some(s.clone())));
    }
}

#[test]
fn same_seed_same_sheet_and_count_respected() {
    for key in [
        "add_within_20",
        "compare_fractions",
        "time_clock",
        "matrix_operations",
    ] {
        for count in COUNTS {
            let a = sheet(key, "K7P2QX", count);
            let b = sheet(key, "K7P2QX", count);
            assert_eq!(a.len(), count, "{key}");
            assert_eq!(json(&a), json(&b), "{key}: same seed, different sheet");
            let numbers: Vec<usize> = a.iter().map(|q| q.number).collect();
            assert_eq!(numbers, (1..=count).collect::<Vec<_>>(), "{key}");
            // Another seed gives another sheet.
            assert_ne!(json(&a), json(&sheet(key, "K7P2QY", count)), "{key}");
        }
        // The seed is per skill and per count.
        assert_ne!(
            json(&sheet(key, "K7P2QX", 10)),
            json(&sheet(key, "K7P2QX", 20)[..10])
        );
    }
    assert_ne!(
        json(&sheet("add_within_20", "ABC", 10)),
        json(&sheet("sub_within_20", "ABC", 10))
    );
    assert!(questions("no_such_skill", "ABC", 10).is_none());
}

#[test]
fn difficulty_spreads_like_a_session() {
    // A 20-question sheet of a skill with interactive variants mixes formats (the interactive
    // positions of a practice session) and keeps the session rules.
    let qs = sheet("times_tables", "SPREAD", 20);
    let formats: BTreeSet<&str> = qs.iter().map(|q| q.format).collect();
    assert!(formats.contains(interactive::MATCH), "{formats:?}");
    assert!(formats.contains(WRITE), "{formats:?}");
    let mut seen = BTreeSet::new();
    for q in &qs {
        let id = serde_json::to_string(&(&q.prompt.en, &q.expression, &q.match_)).unwrap();
        assert!(seen.insert(id), "repeated question {q:?}");
    }
}

/// Every question is answerable with a pen (the invariants of docs/API.md
/// `WorksheetQuestion`).
fn assert_printable(key: &str, q: &WorksheetQuestion) {
    let ctx = format!("{key} #{}: {q:?}", q.number);
    assert!(FORMATS.contains(&q.format), "{ctx}");
    assert!(nonempty(&q.prompt), "{ctx}");
    assert!(!q.answer.text.trim().is_empty(), "{ctx}");
    if let Some(w) = &q.working {
        assert!(nonempty(w), "{ctx}");
    }
    let structures = [
        q.choices.is_some(),
        q.match_.is_some(),
        q.order.is_some(),
        q.number_line.is_some(),
        q.matrix.is_some(),
    ];
    let expected = match q.format {
        WRITE => [false; 5],
        CHOICE => [true, false, false, false, false],
        interactive::MATCH => [false, true, false, false, false],
        interactive::ORDER => [false, false, true, false, false],
        interactive::NUMBER_LINE => [false, false, false, true, false],
        _ => [false, false, false, false, true],
    };
    assert_eq!(structures, expected, "{ctx}");
    if q.format == WRITE {
        // none, or "simplest form" for a lowest-terms answer (cycle 38 QA)
        assert!(
            q.instruction.is_none() || q.instruction == Some(simplest_form()),
            "{ctx}"
        );
    } else {
        assert_eq!(q.instruction, instruction(q.format), "{ctx}");
    }
    let letters = |n: usize| (0..n).map(|i| letter(i).unwrap()).collect::<Vec<_>>();
    match q.format {
        WRITE => {
            assert!(
                !matches!(
                    q.input,
                    "choice" | "match" | "order" | "number_line" | "matrix"
                ),
                "{ctx}"
            );
            assert!(
                q.answer.letter.is_none() && q.answer.letters.is_none(),
                "{ctx}"
            );
        }
        CHOICE => {
            let c = q.choices.as_ref().unwrap();
            assert!((2..=26).contains(&c.len()), "{ctx}");
            assert_eq!(
                c.iter().map(|o| o.letter.clone()).collect::<Vec<_>>(),
                letters(c.len()),
                "{ctx}"
            );
            let l = q.answer.letter.as_ref().expect("choice letter");
            let right = c.iter().find(|o| &o.letter == l).expect("letter exists");
            assert_eq!(right.text, q.answer.text, "{ctx}");
            assert_eq!(right.label, q.answer.label, "{ctx}");
            assert!(c.iter().all(|o| o.label.is_some() == right.label.is_some()));
        }
        interactive::MATCH => {
            let m = q.match_.as_ref().unwrap();
            assert!(m.left.len() >= 2 && m.left.len() == m.right.len(), "{ctx}");
            let ls = q.answer.letters.as_ref().unwrap();
            assert_eq!(ls.len(), m.left.len(), "{ctx}");
            let mut sorted = ls.clone();
            sorted.sort();
            assert_eq!(sorted, letters(m.right.len()), "{ctx}: not a 1-1 pairing");
        }
        interactive::ORDER => {
            let o = q.order.as_ref().unwrap();
            assert!(matches!(o.direction.as_str(), "asc" | "desc"), "{ctx}");
            let ls = q.answer.letters.as_ref().unwrap();
            let mut sorted = ls.clone();
            sorted.sort();
            assert_eq!(sorted, letters(o.items.len()), "{ctx}");
            // Really in the asked order, when the items are plain numbers.
            let vals: Option<Vec<_>> = ls
                .iter()
                .map(|l| {
                    let t = &o.items.iter().find(|i| &i.letter == l).unwrap().text;
                    crate::answer::parse_number(&t.replace('\u{2212}', "-"))
                })
                .collect();
            if let Some(v) = vals {
                let ok = v.windows(2).all(|w| {
                    let lt = w[0].num * w[1].den < w[1].num * w[0].den;
                    lt == (o.direction == "asc")
                });
                assert!(ok, "{ctx}: wrong order");
            }
        }
        interactive::NUMBER_LINE => {
            let n = q.number_line.as_ref().unwrap();
            let (min, step, ticks) = interactive::line_ticks(n).expect("valid line");
            let v = crate::answer::parse_number(&q.answer.text).expect("number");
            assert!(
                interactive::tick_index(v, min, step, ticks).is_some(),
                "{ctx}"
            );
        }
        _ => {
            let size = q.matrix.unwrap();
            let m = crate::answer::parse_matrix(&q.answer.text).expect("matrix answer");
            assert!(
                crate::answer::reshape(m, size.rows, size.cols).is_some(),
                "{ctx}"
            );
        }
    }
    // The question serializes with every key present.
    let v = serde_json::to_value(q).unwrap();
    for k in [
        "number",
        "format",
        "input",
        "prompt",
        "instruction",
        "expression",
        "figure",
        "choices",
        "match",
        "order",
        "number_line",
        "matrix",
        "answer",
        "working",
    ] {
        assert!(v.get(k).is_some(), "{ctx}: missing {k}");
    }
    for k in ["text", "letter", "label", "letters"] {
        assert!(v["answer"].get(k).is_some(), "{ctx}: missing answer.{k}");
    }
}

#[test]
fn every_skill_yields_printable_sheets() {
    let curriculum: Vec<&str> = crate::curriculum::WORLDS
        .iter()
        .flat_map(|w| w.skills.iter().map(|s| s.key))
        .collect();
    assert_eq!(curriculum.len(), 110, "the curriculum has 110 skills");
    let mut formats = BTreeSet::new();
    for key in &curriculum {
        for seed in ["A", "K7P2QX", "ZZ9", "TEACHER1", "42"] {
            for count in COUNTS {
                let qs = sheet(key, seed, count);
                assert_eq!(qs.len(), count, "{key} {seed} {count}");
                for q in &qs {
                    assert_printable(key, q);
                    formats.insert(q.format);
                }
            }
        }
    }
    // Every paper form was exercised.
    assert_eq!(formats, FORMATS.into_iter().collect::<BTreeSet<_>>());
}

/// Stronger than the sheet check: every question the generators make (not only the ones a
/// sheet keeps) has a paper form, so the fallback in `questions` is never needed.
#[test]
fn every_generated_question_has_a_paper_form() {
    for key in GENERATOR_KEYS {
        for seed in 0..40u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for count in COUNTS {
                for q in generators::generate(key, &mut rng, count).unwrap() {
                    let shown = format!("{q:?}");
                    let p =
                        to_paper(1, q).unwrap_or_else(|| panic!("{key}: no paper form {shown}"));
                    assert_printable(key, &p);
                }
            }
        }
    }
}

#[test]
fn paper_forms_of_interactive_kinds() {
    use crate::interactive::{MatchData, OrderData};
    let base = |kind, input, choices: Vec<String>, answer: &str| Question {
        kind,
        prompt: L10n::new("p", "p", "p", "p", "p"),
        expression: String::new(),
        choices: Some(choices),
        answer: answer.into(),
        explanation: None,
        input,
        lowest_terms: false,
        figure: None,
        tolerance: None,
    };
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    // Match: left 0 ↔ right 2, left 1 ↔ right 0, left 2 ↔ right 1.
    let m = Interactive::Match(MatchData {
        left: s(&["7 × 8", "6 × 9", "4 × 7"]),
        right: s(&["54", "28", "56"]),
    });
    let p = to_paper(3, base(Kind::Match, Input::Match, m.encode(), "2,0,1")).unwrap();
    assert_eq!(p.format, "match");
    assert_eq!(p.number, 3);
    assert_eq!(p.answer.letters, Some(s(&["C", "A", "B"])));
    assert_eq!(p.answer.text, "1 → C, 2 → A, 3 → B");
    assert_eq!(p.match_.as_ref().unwrap().right[2].text, "56");
    // Order: the asked order is items 3, 1, 0, 2.
    let o = Interactive::Order(OrderData {
        items: s(&["3/4", "1/2", "5/6", "1/3"]),
        direction: "asc".into(),
    });
    let p = to_paper(1, base(Kind::Order, Input::Order, o.encode(), "3,1,0,2")).unwrap();
    assert_eq!(p.answer.letters, Some(s(&["D", "B", "A", "C"])));
    assert_eq!(p.answer.text, "1/3 < 1/2 < 3/4 < 5/6");
    // Choice: lettered, the answer's letter; a choice not among the options is refused.
    let mut c = base(Kind::Choice, Input::Choice, s(&["10", "12", "13"]), "12");
    let p = to_paper(1, c.clone()).unwrap();
    assert_eq!(p.answer.letter.as_deref(), Some("B"));
    assert_eq!(p.choices.as_ref().unwrap()[2].letter, "C");
    c.answer = "14".into();
    assert!(to_paper(1, c).is_none());
    // A broken match (answer not a permutation) is refused.
    assert!(to_paper(1, base(Kind::Match, Input::Match, m.encode(), "0,0,1")).is_none());
    // Labels: T/F keys carry their localized label.
    let tf = to_paper(1, base(Kind::Choice, Input::Choice, s(&["T", "F"]), "F")).unwrap();
    assert_eq!(tf.answer.letter.as_deref(), Some("B"));
    assert!(tf.answer.label.as_ref().unwrap().en.contains("False"));
}

#[test]
fn lowest_terms_answers_ask_for_the_simplest_form() {
    let q = |prompt: &str, lowest_terms: bool| Question {
        kind: Kind::Numeric,
        prompt: L10n::new(prompt, "p", "p", "p", "p"),
        expression: "1/2 + 1/4 = ?".into(),
        choices: None,
        answer: "3/4".into(),
        explanation: None,
        input: Input::Fraction,
        lowest_terms,
        figure: None,
        tolerance: None,
    };
    let p = to_paper(1, q("Solve", true)).unwrap();
    assert_eq!(p.instruction, Some(simplest_form()));
    for l in [
        &simplest_form().en,
        &simplest_form().es,
        &simplest_form().eu,
        &simplest_form().ca,
        &simplest_form().gl,
    ] {
        assert!(!l.trim().is_empty());
    }
    // not when the prompt already says it, nor for answers that need not be simplified
    assert_eq!(
        to_paper(1, q("Write it as a fraction in lowest terms", true))
            .unwrap()
            .instruction,
        None
    );
    assert_eq!(to_paper(1, q("Solve", false)).unwrap().instruction, None);
}
