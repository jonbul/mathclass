use super::*;
use crate::answer::{answers_match, parse_number, parse_ratio};
use crate::generators::{generate, Question, GENERATOR_KEYS, QUESTIONS_PER_SESSION};
use rand::{rngs::StdRng, Rng, SeedableRng};

fn view<'a>(key: &'a str, q: &'a Question) -> QuestionView<'a> {
    QuestionView {
        skill_key: key,
        expression: &q.expression,
        prompt_en: &q.prompt.en,
        answer: &q.answer,
        input: q.input,
        lowest_terms: q.lowest_terms,
        choices: q.choices.as_deref(),
        figure: q.figure.as_ref(),
        tolerance: q.tolerance.as_deref(),
    }
}

fn sessions(key: &str, seeds: u64) -> Vec<Question> {
    (0..seeds)
        .flat_map(|s| {
            let mut rng = StdRng::seed_from_u64(s);
            generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap()
        })
        // Interactive questions (cycle 21) have no diagnosis.
        .filter(|q| !q.input.is_interactive())
        .collect()
}

#[test]
fn every_generated_question_parses_back_to_its_answer() {
    for key in GENERATOR_KEYS {
        for q in sessions(key, 150) {
            let p = problem::parse_full(key, &q.expression, &q.prompt.en, q.figure.as_ref())
                .unwrap_or_else(|| panic!("{key}: cannot parse {:?}", q.expression));
            // The parsed tolerance is the stored one (choices are matched exactly: none).
            assert_eq!(
                p.tolerance().map(ds).filter(|_| q.input != Input::Choice),
                q.tolerance.clone(),
                "{key}: {:?} tolerance",
                q.expression
            );
            let a = p
                .answer_among(q.choices.as_deref())
                .unwrap_or_else(|| panic!("{key}: no answer {p:?}"));
            let solved = a.to_answer_string();
            let ok = match q.input {
                Input::Ratio => {
                    parse_ratio(&solved).is_some() && {
                        let (x, y) = parse_ratio(&solved).unwrap();
                        let (u, v) = parse_ratio(&q.answer).unwrap();
                        x * v == y * u
                    }
                }
                // Cycle 26: times and points compare in canonical form, choices keep U+2212.
                _ => {
                    answers_match(&q.answer, &solved)
                        || super::norm_text(&q.answer) == super::norm_text(&solved)
                }
            };
            assert!(
                ok,
                "{key}: {:?} solved {solved}, stored {}",
                q.expression, q.answer
            );
        }
    }
}

fn case(
    key: &str,
    expression: &str,
    prompt_en: &str,
    answer: &str,
    input: Input,
    lowest: bool,
    given: &str,
) -> Option<Diagnosis> {
    let choices: Vec<String> = if expression.contains(" ? ") {
        vec!["<".into(), "=".into(), ">".into()]
    } else {
        expression.split_whitespace().map(String::from).collect()
    };
    diagnose(
        &QuestionView {
            skill_key: key,
            expression,
            prompt_en,
            answer,
            input,
            lowest_terms: lowest,
            choices: (input == Input::Choice).then_some(&choices[..]),
            figure: None,
            tolerance: None,
        },
        given,
    )
}

fn code(
    key: &str,
    expr: &str,
    prompt: &str,
    answer: &str,
    input: Input,
    given: &str,
) -> Option<&'static str> {
    case(key, expr, prompt, answer, input, false, given).map(|d| d.code)
}

#[test]
fn constructed_wrong_answers_get_the_expected_code() {
    use Input::*;
    let cases: &[(&str, &str, &str, &str, Input, &str, &str)] = &[
        (
            "count_to_20",
            "★★★★★ ★★",
            "",
            "7",
            Integer,
            "8",
            "off_by_one",
        ),
        (
            "before_after",
            "34, ?",
            "",
            "35",
            Integer,
            "33",
            "wrong_direction",
        ),
        (
            "before_after",
            "?, 35",
            "",
            "34",
            Integer,
            "36",
            "wrong_direction",
        ),
        (
            "place_value",
            "47",
            "How many tens does this number have?",
            "4",
            Integer,
            "7",
            "place_confused",
        ),
        (
            "place_value",
            "345",
            "What is the tens digit of 345?",
            "4",
            Integer,
            "34",
            "whole_number_not_digit",
        ),
        (
            "place_value",
            "345",
            "How many hundreds does this number have?",
            "3",
            Integer,
            "5",
            "place_confused",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "95",
            "off_by_ten",
        ),
        (
            "skip_counting",
            "5, 10, ?, 20, 25",
            "",
            "15",
            Integer,
            "11",
            "counted_by_ones",
        ),
        (
            "skip_counting",
            "5, 10, ?, 20, 25",
            "",
            "15",
            Integer,
            "20",
            "skipped_step",
        ),
        (
            "skip_counting",
            "20, 15, ?, 5, 0",
            "",
            "10",
            Integer,
            "20",
            "wrong_direction",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "75",
            "forgot_carry",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "715",
            "carry_written",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "9",
            "wrong_operation",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "86",
            "off_by_one",
        ),
        (
            "add_within_100",
            "47 + 38 = ?",
            "",
            "85",
            Integer,
            "58",
            "digit_transposition",
        ),
        (
            "add_within_20",
            "8 + 7 = ?",
            "",
            "15",
            Integer,
            "5",
            "forgot_carry",
        ),
        (
            "sub_within_100",
            "52 − 27 = ?",
            "",
            "25",
            Integer,
            "35",
            "smaller_from_larger",
        ),
        (
            "sub_within_100",
            "53 − 27 = ?",
            "",
            "26",
            Integer,
            "34",
            "smaller_from_larger",
        ),
        (
            "sub_within_100",
            "53 − 27 = ?",
            "",
            "26",
            Integer,
            "36",
            "forgot_borrow",
        ),
        (
            "sub_within_100",
            "53 − 27 = ?",
            "",
            "26",
            Integer,
            "80",
            "wrong_operation",
        ),
        (
            "sub_within_20",
            "15 − 7 = ?",
            "",
            "8",
            Integer,
            "12",
            "smaller_from_larger",
        ),
        (
            "missing_number",
            "6 + ? = 14",
            "",
            "8",
            Integer,
            "20",
            "wrong_operation",
        ),
        (
            "missing_number",
            "? − 4 = 9",
            "",
            "13",
            Integer,
            "5",
            "wrong_operation",
        ),
        (
            "times_tables",
            "7 × 6 = ?",
            "",
            "42",
            Integer,
            "49",
            "times_off_by_one",
        ),
        (
            "times_tables",
            "7 × 6 = ?",
            "",
            "42",
            Integer,
            "13",
            "wrong_operation",
        ),
        (
            "division_facts",
            "42 ÷ 6 = ?",
            "",
            "7",
            Integer,
            "8",
            "off_by_one",
        ),
        (
            "division_facts",
            "42 ÷ 6 = ?",
            "",
            "7",
            Integer,
            "252",
            "wrong_operation",
        ),
        (
            "multiply_one_digit",
            "47 × 3 = ?",
            "",
            "141",
            Integer,
            "121",
            "forgot_carry",
        ),
        (
            "multiply_one_digit",
            "43 × 3 = ?",
            "",
            "129",
            Integer,
            "21",
            "partial_product",
        ),
        (
            "multiply_one_digit",
            "43 × 3 = ?",
            "",
            "129",
            Integer,
            "49",
            "partial_product",
        ),
        (
            "division_remainder",
            "23 ÷ 4",
            "What is the remainder?",
            "3",
            Integer,
            "5",
            "remainder_quotient_swapped",
        ),
        (
            "division_remainder",
            "23 ÷ 4",
            "What is the remainder?",
            "3",
            Integer,
            "7",
            "remainder_too_big",
        ),
        (
            "division_remainder",
            "23 ÷ 4",
            "What is the whole-number quotient (ignore the remainder)?",
            "5",
            Integer,
            "3",
            "remainder_quotient_swapped",
        ),
        (
            "division_remainder",
            "23 ÷ 4",
            "What is the whole-number quotient (ignore the remainder)?",
            "5",
            Integer,
            "6",
            "off_by_one",
        ),
        (
            "fraction_of_shape",
            "■■■□□",
            "What fraction of the bar is shaded?",
            "3/5",
            Fraction,
            "5/3",
            "fraction_inverted",
        ),
        (
            "fraction_of_shape",
            "■■■□□",
            "What fraction of the bar is shaded?",
            "3/5",
            Fraction,
            "2/5",
            "shaded_unshaded_swapped",
        ),
        (
            "fraction_of_shape",
            "■■■□□",
            "What fraction of the bar is shaded?",
            "3/5",
            Fraction,
            "3/2",
            "part_over_part",
        ),
        (
            "equivalent_fractions",
            "2/3 = ?/12",
            "",
            "8",
            Integer,
            "11",
            "added_instead_of_multiplying",
        ),
        (
            "equivalent_fractions",
            "8/12 = 2/?",
            "",
            "3",
            Integer,
            "6",
            "added_instead_of_multiplying",
        ),
        (
            "simplify_fractions",
            "8/12 = ?",
            "",
            "2/3",
            Fraction,
            "3/2",
            "fraction_inverted",
        ),
        (
            "simplify_fractions",
            "8/12 = ?",
            "",
            "2/3",
            Fraction,
            "2/12",
            "divided_one_term",
        ),
        (
            "compare_fractions",
            "3/4 ? 3/5",
            "",
            ">",
            Choice,
            "<",
            "bigger_denominator_bigger",
        ),
        (
            "compare_fractions",
            "2/3 ? 3/5",
            "",
            ">",
            Choice,
            "<",
            "compared_numerators_only",
        ),
        (
            "compare_fractions",
            "1/4 ? 3/4",
            "",
            "<",
            Choice,
            ">",
            "sign_reversed",
        ),
        (
            "add_sub_fractions",
            "1/2 + 1/3 = ?",
            "",
            "5/6",
            Fraction,
            "2/5",
            "added_numerators_and_denominators",
        ),
        (
            "add_sub_fractions",
            "1/4 + 2/4 = ?",
            "",
            "3/4",
            Fraction,
            "3/8",
            "added_numerators_and_denominators",
        ),
        (
            "add_sub_fractions",
            "1/2 + 1/3 = ?",
            "",
            "5/6",
            Fraction,
            "2/6",
            "no_common_denominator",
        ),
        (
            "add_sub_fractions",
            "3/4 − 1/2 = ?",
            "",
            "1/4",
            Fraction,
            "5/4",
            "wrong_operation",
        ),
        (
            "decimals_fractions",
            "3/4 = ?",
            "",
            "0.75",
            Decimal,
            "3.4",
            "fraction_bar_as_point",
        ),
        (
            "decimals_fractions",
            "3/4 = ?",
            "",
            "0.75",
            Decimal,
            "7.5",
            "decimal_place",
        ),
        (
            "decimals_fractions",
            "0.25 = ?",
            "",
            "1/4",
            Fraction,
            "25/10",
            "wrong_power_of_ten",
        ),
        (
            "percent_to_fraction_decimal",
            "35% = ?",
            "Write the percentage as a decimal",
            "0.35",
            Decimal,
            "35",
            "percent_as_number",
        ),
        (
            "percent_to_fraction_decimal",
            "35% = ?",
            "Write the percentage as a decimal",
            "0.35",
            Decimal,
            "3.5",
            "decimal_place",
        ),
        (
            "percent_to_fraction_decimal",
            "0.35 = ?%",
            "Write it as a percentage",
            "35",
            Integer,
            "0.35",
            "percent_as_number",
        ),
        (
            "percent_to_fraction_decimal",
            "3/4 = ?%",
            "Write it as a percentage",
            "75",
            Integer,
            "3",
            "percent_as_number",
        ),
        (
            "percent_to_fraction_decimal",
            "25% = ?",
            "Write the percentage as a fraction in lowest terms",
            "1/4",
            Fraction,
            "25/10",
            "wrong_power_of_ten",
        ),
        (
            "percent_of_number",
            "25% × 80 = ?",
            "",
            "20",
            Integer,
            "55",
            "percent_as_number",
        ),
        (
            "percent_of_number",
            "25% × 80 = ?",
            "",
            "20",
            Integer,
            "60",
            "complement",
        ),
        (
            "percent_of_number",
            "25% × 80 = ?",
            "",
            "20",
            Integer,
            "2",
            "decimal_place",
        ),
        (
            "percent_change",
            "80 € − 25% = ?",
            "",
            "60",
            Integer,
            "20",
            "only_the_change",
        ),
        (
            "percent_change",
            "80 € − 25% = ?",
            "",
            "60",
            Integer,
            "100",
            "wrong_direction",
        ),
        (
            "percent_change",
            "80 € − 25% = ?",
            "",
            "60",
            Integer,
            "55",
            "percent_as_number",
        ),
        (
            "percent_change",
            "80 € → 60 €",
            "",
            "25",
            Integer,
            "20",
            "only_the_change",
        ),
        (
            "percent_change",
            "80 € → 100 €",
            "",
            "25",
            Integer,
            "20",
            "only_the_change",
        ),
        (
            "percent_change",
            "60 € → 75 €",
            "",
            "25",
            Integer,
            "20",
            "wrong_base",
        ),
        (
            "ratios",
            "12:8 = ?",
            "",
            "3:2",
            Ratio,
            "2:3",
            "ratio_reversed",
        ),
        (
            "ratios",
            "2:3 = 8:?",
            "",
            "12",
            Integer,
            "9",
            "added_instead_of_multiplying",
        ),
        (
            "proportions",
            "3 → 12, 5 → ?",
            "",
            "20",
            Integer,
            "14",
            "added_instead_of_multiplying",
        ),
        (
            "proportions",
            "4 → 12, 2 → ?",
            "",
            "6",
            Integer,
            "24",
            "divided_wrong_way",
        ),
        (
            "compare_integers",
            "−8 ? −3",
            "",
            "<",
            Choice,
            ">",
            "ignored_sign",
        ),
        (
            "compare_integers",
            "−8   −3   2   5",
            "Which number is the biggest?",
            "5",
            Choice,
            "−8",
            "ignored_sign",
        ),
        (
            "compare_integers",
            "−8   −3   2   1",
            "Which number is the smallest?",
            "-8",
            Choice,
            "2",
            "biggest_smallest_swapped",
        ),
        (
            "add_sub_integers",
            "−7 + 3 = ?",
            "",
            "-4",
            Integer,
            "4",
            "wrong_sign",
        ),
        (
            "add_sub_integers",
            "5 − (−3) = ?",
            "",
            "8",
            Integer,
            "2",
            "subtracting_negative",
        ),
        (
            "add_sub_integers",
            "5 + (−3) = ?",
            "",
            "2",
            Integer,
            "8",
            "ignored_sign",
        ),
        (
            "add_sub_integers",
            "−7 + 3 = ?",
            "",
            "-4",
            Integer,
            "10",
            "ignored_sign",
        ),
        (
            "mul_div_integers",
            "−4 × 6 = ?",
            "",
            "-24",
            Integer,
            "24",
            "wrong_sign",
        ),
        (
            "mul_div_integers",
            "−24 ÷ (−6) = ?",
            "",
            "4",
            Integer,
            "−4",
            "wrong_sign",
        ),
        (
            "order_of_operations",
            "3 + 4 × 2 = ?",
            "",
            "11",
            Integer,
            "14",
            "left_to_right",
        ),
        (
            "order_of_operations",
            "2 × (3 + 4) = ?",
            "",
            "14",
            Integer,
            "10",
            "ignored_brackets",
        ),
        (
            "powers",
            "2^3 = ?",
            "",
            "8",
            Integer,
            "6",
            "multiplied_base_exponent",
        ),
        (
            "powers",
            "2^3 = ?",
            "",
            "8",
            Integer,
            "16",
            "exponent_off_by_one",
        ),
        (
            "powers",
            "7^0 = ?",
            "",
            "1",
            Integer,
            "0",
            "power_zero_or_one",
        ),
        (
            "powers",
            "7^1 = ?",
            "",
            "7",
            Integer,
            "1",
            "power_zero_or_one",
        ),
        (
            "powers",
            "2^? = 16",
            "",
            "4",
            Integer,
            "8",
            "multiplied_base_exponent",
        ),
        (
            "square_roots",
            "√36 = ?",
            "",
            "6",
            Integer,
            "18",
            "halved_instead_of_root",
        ),
        (
            "square_roots",
            "√36 = ?",
            "",
            "6",
            Integer,
            "7",
            "off_by_one",
        ),
    ];
    for (key, expr, prompt, answer, input, given, want) in cases {
        let got = code(key, expr, prompt, answer, *input, given);
        assert_eq!(got, Some(*want), "{key} {expr} answered {given}");
    }
    // Every documented code has at least one constructed case (not_lowest_terms is tested in
    // messages_use_the_question_numbers; halved_instead_of_root in the choice case below).
    let covered: std::collections::HashSet<&str> = cases
        .iter()
        .map(|c| c.6)
        .chain(["halved_instead_of_root", "not_lowest_terms"])
        // Worlds 7–8: world_7_constructed_cases and world_8_constructed_cases.
        .chain(
            super::CODES[super::CODES
                .iter()
                .position(|c| *c == "juxtaposed_digits")
                .unwrap()..]
                .iter()
                .copied(),
        )
        .collect();
    for c in super::CODES {
        assert!(covered.contains(c), "no constructed case for {c}");
    }
    // Choice: the sqrt-between question.
    let choices: Vec<String> = ["4 < √20 < 5", "10 < √20 < 11", "5 < √20 < 6", "3 < √20 < 4"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let v = QuestionView {
        skill_key: "square_roots",
        expression: "√20",
        prompt_en: "Between which two whole numbers is this square root?",
        answer: "4 < √20 < 5",
        input: Input::Choice,
        lowest_terms: false,
        choices: Some(&choices),
        figure: None,
        tolerance: None,
    };
    assert_eq!(
        diagnose(&v, "10 < √20 < 11").unwrap().code,
        "halved_instead_of_root"
    );
    assert_eq!(diagnose(&v, "5 < √20 < 6").unwrap().code, "off_by_one");
    assert!(diagnose(&v, "4 < √20 < 5").is_none());
}

#[test]
fn messages_use_the_question_numbers() {
    let d = case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "85",
        Input::Integer,
        false,
        "75",
    )
    .unwrap();
    assert!(
        d.message.en.contains("7 + 8 = 15") && d.message.en.contains("85"),
        "{d:?}"
    );
    assert!(d.message.es.contains("decena") && d.message.eu.contains("hamarreko"));
    assert!(d.message.ca.contains("desena") && d.message.gl.contains("decena"));
    let d = case(
        "simplify_fractions",
        "8/12 = ?",
        "",
        "2/3",
        Input::Fraction,
        true,
        "4/6",
    )
    .unwrap();
    assert_eq!(d.code, "not_lowest_terms");
    assert!(
        d.message.en.contains("4 and 6") && d.message.en.contains("2/3"),
        "{d:?}"
    );
    let d = case(
        "decimals_fractions",
        "0.75 = ?",
        "",
        "3/4",
        Input::Fraction,
        true,
        "0.75",
    )
    .unwrap();
    assert_eq!(d.code, "not_lowest_terms");
    let d = case("ratios", "12:8 = ?", "", "3:2", Input::Ratio, true, "6:4").unwrap();
    assert_eq!(d.code, "not_lowest_terms");
    let d = case(
        "add_sub_integers",
        "−7 + 3 = ?",
        "",
        "-4",
        Input::Integer,
        false,
        "4",
    )
    .unwrap();
    assert!(d.message.en.contains("\u{2212}4"), "{d:?}");
}

#[test]
fn no_diagnosis_for_correct_or_unexplained_answers() {
    assert!(case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "85",
        Input::Integer,
        false,
        "85"
    )
    .is_none());
    assert!(case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "85",
        Input::Integer,
        false,
        "85.0"
    )
    .is_none());
    // Far away: nothing to say.
    assert!(case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "85",
        Input::Integer,
        false,
        "3"
    )
    .is_none());
    // Malformed answers (would be a 400) never get one.
    assert!(case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "85",
        Input::Integer,
        false,
        "abc"
    )
    .is_none());
    // Unknown skill or a question that doesn't parse.
    assert!(case("nope", "47 + 38 = ?", "", "85", Input::Integer, false, "75").is_none());
    // A stored answer the parser disagrees with: no claims.
    assert!(case(
        "add_within_100",
        "47 + 38 = ?",
        "",
        "86",
        Input::Integer,
        false,
        "75"
    )
    .is_none());
    // Equivalent fraction where lowest terms is not required = correct.
    assert!(case(
        "add_sub_fractions",
        "1/2 + 1/3 = ?",
        "",
        "5/6",
        Input::Fraction,
        false,
        "10/12"
    )
    .is_none());
}

/// Independent checks that a code really describes the answer (not just "some code").
/// Cycle 45: the given answer is what the story's numbers give with that mistake (or a middle
/// step, or an arithmetic slip of 1 or 10), and the right answer never is.
fn plausible_story(
    key: &str,
    q: &Question,
    given: &str,
    code: &str,
    diff: Option<i128>,
) -> Option<bool> {
    let (s, slots) = crate::word_problems::read(key, &q.prompt.en)?;
    let sol = s.solve(&slots).unwrap();
    if q.input == Input::Choice {
        return Some(given != q.answer && sol.wrong.iter().any(|(c, w)| *c == code && w == given));
    }
    let gv = problem::given_value(given)?;
    Some(
        gv != sol.value()
            && match code {
                "off_by_one" => diff.map(i128::abs) == Some(1),
                "off_by_ten" => diff.map(i128::abs) == Some(10),
                _ => {
                    let slip = s
                        .slips
                        .iter()
                        .any(|(c, calc)| *c == code && s.slip_value(calc, &slots) == Some(gv));
                    slip || (code == "stopped_early" && sol.values.contains(&gv))
                }
            },
    )
}

fn plausible(key: &str, q: &Question, given: &str, d: &Diagnosis) -> bool {
    let gv = problem::given_value(given);
    let av = problem::given_value(&q.answer);
    let diff = match (gv, av) {
        (Some(g), Some(a)) if g.den == 1 && a.den == 1 => Some(g.num - a.num),
        _ => None,
    };
    let p = problem::parse_full(key, &q.expression, &q.prompt.en, q.figure.as_ref()).unwrap();
    if let Some(ok) = plausible_w78(&p, given, gv, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_w911(q, &p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_w12(q, &p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_extra(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_coords(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_explog(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_advcalc(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_logicmat(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_alg3(q, &p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_func(q, &p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_lp(q, &p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_tri(&p, given, d.code) {
        return ok;
    }
    if let Some(ok) = plausible_story(key, q, given, d.code, diff) {
        return ok;
    }
    match d.code {
        "not_lowest_terms" => q.lowest_terms && gv.is_some() && gv == av,
        // "You are 1 away" must be literally true, for every skill.
        "off_by_one" => match p {
            Problem::SqrtBetween(_) => match (between_low(given), between_low(&q.answer)) {
                (Some(g), Some(a)) => (g - a).abs() == 1,
                _ => false,
            },
            _ => diff.map(|x| x.abs()) == Some(1),
        },
        "times_off_by_one" => match p {
            Problem::Mul(a, b) => {
                diff.is_some_and(|x| x.abs() == a as i128 || x.abs() == b as i128)
            }
            _ => false,
        },
        "wrong_base" => match (p, gv) {
            (Problem::PctChange { a, b }, Some(g)) => {
                let c = (b - a).abs() as i128;
                let b = b as i128;
                g == problem::q((c * 100) as i64, b as i64)
                    || (g.den == 1 && (g.num == c * 100 / b || g.num == (c * 200 + b) / (2 * b)))
            }
            _ => false,
        },
        "off_by_ten" => diff.map(|x| x.abs()) == Some(10),
        "wrong_sign" => gv.is_some() && av.is_some() && gv.unwrap().num == -av.unwrap().num,
        "forgot_carry" => match p {
            Problem::Add(a, b) => a % 10 + b % 10 >= 10 && diff == Some(-10),
            Problem::Mul(..) => diff.is_some_and(|x| x < 0),
            _ => false,
        },
        "smaller_from_larger" | "forgot_borrow" => {
            matches!(p, Problem::Sub(a, b) if b % 10 > a % 10)
        }
        "digit_transposition" => {
            let mut x: Vec<char> = q.answer.chars().collect();
            let mut y: Vec<char> = match gv {
                Some(g) if g.den == 1 => g.num.to_string().chars().collect(),
                _ => return false,
            };
            x.sort_unstable();
            y.sort_unstable();
            x == y
        }
        "remainder_quotient_swapped" => matches!(p, Problem::DivRem { a, d, remainder }
            if diff.is_some() && gv.unwrap().num as i64 == if remainder { a / d } else { a % d }),
        "remainder_too_big" => matches!(p, Problem::DivRem { d, remainder: true, .. }
            if gv.is_some_and(|g| g.num as i64 >= d)),
        "fraction_inverted" => match (gv, av) {
            (Some(g), Some(a)) => g.num * a.num == g.den * a.den,
            _ => false,
        },
        "ratio_reversed" => match (gv, av) {
            (Some(g), Some(a)) => g.num * a.num == g.den * a.den,
            _ => false,
        },
        "sign_reversed" | "bigger_denominator_bigger" | "compared_numerators_only" => {
            ["<", ">"].contains(&given.trim()) && given.trim() != q.answer
        }
        "biggest_smallest_swapped" => matches!(&p, Problem::Extreme { nums, biggest }
            if gv.is_some_and(|g| g.num as i64 == if *biggest { *nums.iter().min().unwrap() } else { *nums.iter().max().unwrap() })),
        "ignored_sign" => key.contains("integers"),
        "wrong_power_of_ten" | "decimal_place" => match (gv, av) {
            (Some(g), Some(a)) => {
                let r = eval::div(g, a).unwrap();
                [10, 100, 1000]
                    .iter()
                    .any(|k| r == eval::int(*k) || r == problem::q(1, *k))
            }
            _ => false,
        },
        "halved_instead_of_root" => match p {
            Problem::Sqrt(m) => gv == Some(eval::int(m / 2)),
            Problem::SqrtBetween(m) => between_low(given) == Some(m / 2),
            _ => false,
        },
        "power_zero_or_one" => matches!(p, Problem::Power(_, e) if e <= 1),
        "multiplied_base_exponent" => matches!(p, Problem::Power(..) | Problem::PowerExp { .. }),
        "exponent_off_by_one" => matches!(p, Problem::Power(..) | Problem::PowerExp { .. }),
        "left_to_right" | "ignored_brackets" => match &p {
            Problem::Ops(e) => {
                let mode = if d.code == "left_to_right" {
                    eval::Mode::LeftToRight
                } else {
                    eval::Mode::IgnoreBrackets
                };
                let t = problem::ops_tokens(e).unwrap();
                gv.is_some() && eval::eval_tokens(&t, mode) == gv
            }
            _ => false,
        },
        "subtracting_negative" => matches!(p, Problem::IntAddSub { b, sub: true, .. } if b < 0),
        c => CODES.contains(&c),
    }
}

#[test]
fn sweep_random_wrong_answers() {
    let mut rng = StdRng::seed_from_u64(42);
    let mut seen = std::collections::HashSet::new();
    let mut fired = 0usize;
    for key in GENERATOR_KEYS {
        for q in sessions(key, 60) {
            let v = view(key, &q);
            // Never anything for the right answer (in its stored and in other accepted forms).
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            let mut tries: Vec<String> = Vec::new();
            if let Some(ch) = &q.choices {
                tries.extend(ch.iter().cloned());
            } else if q.input == Input::Ratio {
                for _ in 0..30 {
                    tries.push(format!("{}:{}", rng.gen_range(1..40), rng.gen_range(1..40)));
                }
            } else {
                let base = parse_number(&q.answer)
                    .map(|r| (r.num / r.den) as i64)
                    .unwrap_or(0);
                for _ in 0..30 {
                    tries.push((base + rng.gen_range(-30..=30)).to_string());
                }
                for k in [1, 10, 100] {
                    tries.push((base * k).to_string());
                }
                for _ in 0..10 {
                    tries.push(format!(
                        "{}/{}",
                        rng.gen_range(-20..40),
                        rng.gen_range(1..40)
                    ));
                    tries.push(format!(
                        "{}.{}",
                        rng.gen_range(0..20),
                        rng.gen_range(0..100)
                    ));
                }
                tries.push(format!("−{base}"));
                tries.extend(geometry_tries(&q, &mut rng));
            }
            for g in tries {
                if let Some(d) = diagnose(&v, &g) {
                    fired += 1;
                    assert!(CODES.contains(&d.code), "{key}: unknown code {}", d.code);
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    for t in d.message.all() {
                        assert!(!t.trim().is_empty());
                        // World 16 sets are written in braces (`{1, 3}`); a placeholder is a
                        // brace around a name or nothing.
                        let unfilled = t.char_indices().any(|(i, c)| {
                            c == '{'
                                && t[i + 1..].chars().next().is_some_and(|n| {
                                    n.is_ascii_alphabetic() || n == '}' || n == '_'
                                })
                        });
                        assert!(!unfilled, "unfilled placeholder: {t}");
                    }
                    assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
    }
    assert!(fired > 1000, "only {fired} diagnoses");
    // Most codes show up in the sweep on real questions.
    assert!(seen.len() >= 30, "{seen:?}");
}

#[test]
fn messages_never_use_ascii_minus_for_numbers() {
    for key in GENERATOR_KEYS {
        for q in sessions(key, 20) {
            let v = view(key, &q);
            let base = parse_number(&q.answer)
                .map(|r| (r.num / r.den) as i64)
                .unwrap_or(0);
            for g in (base - 12..=base + 12).map(|x| x.to_string()) {
                if let Some(d) = diagnose(&v, &g) {
                    for t in d.message.all() {
                        let bad = t.char_indices().any(|(i, c)| {
                            c == '-' && t[i + 1..].starts_with(|x: char| x.is_ascii_digit())
                        });
                        assert!(!bad, "{key}: {t}");
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ QA cycle 7, round 1

#[test]
fn between_only_the_neighbours_are_off_by_one() {
    let c = |g| code("before_after", "12, ?, 14", "", "13", Input::Integer, g);
    assert_eq!(c("12"), Some("off_by_one"));
    assert_eq!(c("14"), Some("off_by_one"));
    // 11 and 15 are 2 away: "you are 1 away" would be false.
    assert_ne!(c("11"), Some("off_by_one"));
    assert_ne!(c("15"), Some("off_by_one"));
}

#[test]
fn count_message_grammar_and_groups_hint() {
    let msg = |expr: &str, ans: &str, g: &str| {
        case("count_to_20", expr, "", ans, Input::Integer, false, g)
            .unwrap_or_else(|| panic!("{expr} {g}"))
            .message
    };
    let one = msg("★", "1", "2");
    assert!(one.en.contains("There is 1 star, not 2."), "{}", one.en);
    assert!(one.es.contains("Hay 1 estrella,"), "{}", one.es);
    assert!(one.eu.contains("Izar 1 dago,"), "{}", one.eu);
    assert!(one.ca.contains("Hi ha 1 estrella,"), "{}", one.ca);
    assert!(one.gl.contains("Hai 1 estrela,"), "{}", one.gl);
    let few = msg("★★★", "3", "4");
    assert!(few.en.contains("There are 3 stars"), "{}", few.en);
    for t in few.all() {
        assert!(!t.contains('5'), "no groups of 5 with 3 stars: {t}");
    }
    let many = msg("★★★★★ ★★", "7", "8");
    assert!(many.en.contains("There are 7 stars") && many.en.contains("groups of 5"));
    for t in many.all() {
        assert!(t.contains('5'), "{t}");
    }
}

#[test]
fn basque_place_message_starts_sentences_with_capitals() {
    let d = case(
        "place_value",
        "47",
        "How many tens does this number have?",
        "4",
        Input::Integer,
        false,
        "7",
    )
    .unwrap();
    assert!(
        d.message.eu.contains(". Hamarrekoen zifra 4 da."),
        "{}",
        d.message.eu
    );
}

#[test]
fn catalan_multiplication_carry_wording() {
    // 47 × 3: 7 × 3 = 21, carry 2; without the carry 4 × 3 = 12 → 121.
    let d = case(
        "multiply_one_digit",
        "47 × 3 = ?",
        "",
        "141",
        Input::Integer,
        false,
        "121",
    )
    .unwrap();
    assert_eq!(d.code, "forgot_carry");
    assert!(d.message.ca.contains("te n’emportes 2"), "{}", d.message.ca);
    assert!(!d.message.ca.contains("en portes"));
}

#[test]
fn likelier_mistake_wins_and_no_odd_group_messages() {
    // 4 × 2 answered 6: "you added" beats "2 × 3".
    assert_eq!(
        code("times_tables", "4 × 2 = ?", "", "8", Input::Integer, "6"),
        Some("wrong_operation")
    );
    // 123 × 4 answered 488 (= 4 × 122): "one 4 too few" is no help, so not said.
    assert_ne!(
        code(
            "multiply_one_digit",
            "123 × 4 = ?",
            "",
            "492",
            Input::Integer,
            "488"
        ),
        Some("times_off_by_one")
    );
    // One group of 123 too few is still explained.
    assert_eq!(
        code(
            "multiply_one_digit",
            "123 × 4 = ?",
            "",
            "492",
            Input::Integer,
            "369"
        ),
        Some("times_off_by_one")
    );
}

#[test]
fn order_messages_show_the_correct_steps() {
    let d = case(
        "order_of_operations",
        "3 + 4 × 2 = ?",
        "",
        "11",
        Input::Integer,
        false,
        "14",
    )
    .unwrap();
    assert_eq!(d.code, "left_to_right");
    assert!(
        d.message.en.contains("first 4 × 2 = 8, then 3 + 8 = 11"),
        "{}",
        d.message.en
    );
    assert!(d
        .message
        .es
        .contains("primero 4 × 2 = 8, después 3 + 8 = 11"));
    assert!(d.message.eu.contains("lehenik 4 × 2 = 8, gero 3 + 8 = 11"));
    let d = case(
        "order_of_operations",
        "2 × (3 + 4) = ?",
        "",
        "14",
        Input::Integer,
        false,
        "10",
    )
    .unwrap();
    assert_eq!(d.code, "ignored_brackets");
    assert!(
        d.message.en.contains("first 3 + 4 = 7, then 2 × 7 = 14"),
        "{}",
        d.message.en
    );
    assert!(d
        .message
        .gl
        .contains("primeiro 3 + 4 = 7, despois 2 × 7 = 14"));
}

#[test]
fn worked_steps_follow_the_order_of_operations() {
    let steps = |e: &str| eval::worked_steps(&eval::tokenize(e).unwrap()).unwrap().1;
    assert_eq!(steps("3 − 6 ÷ 6"), ["6 ÷ 6 = 1", "3 − 1 = 2"]);
    assert_eq!(
        steps("3 + 4 × (6 − 1)"),
        ["6 − 1 = 5", "4 × 5 = 20", "3 + 20 = 23"]
    );
    assert_eq!(steps("2^3 − √9"), ["2^3 = 8", "√9 = 3", "8 − 3 = 5"]);
    assert_eq!(steps("5 − (−2) × 3"), ["−2 × 3 = −6", "5 − (−6) = 11"]);
}

#[test]
fn wrong_base_matches_rounded_whole_number() {
    // 100 € → 150 €: the change 50 € over the new price is 33.3…%.
    let c = |g| {
        code(
            "percent_change",
            "100 € → 150 €",
            "",
            "50",
            Input::Integer,
            g,
        )
    };
    assert_eq!(c("33"), Some("wrong_base"));
    assert_ne!(c("34"), Some("wrong_base"));
    // 2/3 of 100 = 66.6…: rounded 67 and cut 66 both match.
    let c = |g| {
        code(
            "percent_change",
            "100 € → 300 €",
            "",
            "200",
            Input::Integer,
            g,
        )
    };
    assert_eq!(c("67"), Some("wrong_base"));
    assert_eq!(c("66"), Some("wrong_base"));
}

// ------------------------------------------------------------------ QA cycle 7, round 2

/// A number token as written in a message ("−5", "13,", "3/4."), if it is one.
fn num_tok(t: &str) -> Option<Ratio> {
    let t = t
        .trim_matches(|c: char| matches!(c, ',' | '.' | ':' | ';' | '(' | ')' | '!' | '?'))
        .replace('\u{2212}', "-");
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '/')
    {
        return None;
    }
    parse_number(&t)
}

/// Every comparison a message makes about concrete numbers must be true:
/// "X … more/bigger/greater than Y" → X > Y, "X … smaller/less/fewer than Y" → X < Y (X = the
/// last number before the phrase in the same clause), and "A + B makes 10" → A + B = 10.
/// Also the translations make the same kind of claim as the English text.
fn comparisons_hold(m: &L10n) {
    let words: Vec<&str> = m.en.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        if *w != "than" || i == 0 {
            continue;
        }
        let Some(y) = words.get(i + 1).and_then(|t| num_tok(t)) else {
            continue;
        };
        let bigger = match words[i - 1] {
            "more" | "bigger" | "greater" | "larger" => true,
            "smaller" | "less" | "fewer" => false,
            _ => continue,
        };
        // Last number before the phrase, within the clause.
        let x = words[..i - 1]
            .iter()
            .rev()
            .take_while(|t| !t.ends_with('.') && !t.ends_with(':'))
            .find_map(|t| num_tok(t))
            .or_else(|| {
                // "13, more than 10": the number closes the previous token.
                words[..i - 1].iter().rev().find_map(|t| num_tok(t))
            });
        let Some(x) = x else { continue };
        let ok = if bigger {
            x.num * y.den > y.num * x.den
        } else {
            x.num * y.den < y.num * x.den
        };
        assert!(ok, "false comparison in {:?}", m.en);
    }
    if let Some(i) = m.en.find(" makes 10") {
        let before: Vec<&str> = m.en[..i].split_whitespace().collect();
        let k = before.len();
        assert!(k >= 3 && before[k - 2] == "+", "{:?}", m.en);
        let (a, b) = (
            num_tok(before[k - 3]).unwrap(),
            num_tok(before[k - 1]).unwrap(),
        );
        assert_eq!(eval::add(a, b), Some(eval::int(10)), "{:?}", m.en);
    }
    // Same claim in every language.
    let more = m.en.contains("more than 10:");
    for (t, w) in [
        (&m.es, "más de 10:"),
        (&m.eu, "10 baino gehiago:"),
        (&m.ca, "més de 10:"),
        (&m.gl, "máis de 10:"),
    ] {
        assert_eq!(t.contains(w), more, "{:?} vs {:?}", m.en, t);
    }
}

/// No equation repeats itself ("50/100 = 50/100").
fn no_repeated_equation(m: &L10n) {
    for t in m.all() {
        for clause in t.split([',', ';', ':', '(', ')']) {
            let sides: Vec<&str> = clause
                .split('=')
                .map(|s| s.trim().trim_end_matches('.'))
                .collect();
            for w in sides.windows(2) {
                if let (Some(a), Some(b)) = (
                    w[0].split_whitespace().last(),
                    w[1].split_whitespace().next(),
                ) {
                    // Only whole sides that are plain numbers/fractions.
                    if w[0].split_whitespace().count() == 1
                        && w[1].split_whitespace().count() == 1
                        && num_tok(a).is_some()
                    {
                        assert_ne!(a, b, "repeated equation in {t:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn forgot_carry_says_makes_10_for_exactly_ten() {
    for (expr, ans, given) in [
        ("9 + 1 = ?", "10", "0"),
        ("5 + 5 = ?", "10", "0"),
        ("13 + 7 = ?", "20", "10"),
        ("1 + 9 = ?", "10", "0"),
    ] {
        let key = if ans == "20" {
            "add_within_100"
        } else {
            "add_within_20"
        };
        let d = case(key, expr, "", ans, Input::Integer, false, given)
            .unwrap_or_else(|| panic!("{expr} {given}"));
        assert_eq!(d.code, "forgot_carry", "{expr}");
        assert!(d.message.en.contains("makes 10"), "{}", d.message.en);
        assert!(!d.message.en.contains("more than"), "{}", d.message.en);
        assert!(d.message.es.contains("son 10"), "{}", d.message.es);
        assert!(d.message.eu.contains("10 dira"), "{}", d.message.eu);
        assert!(d.message.ca.contains("fan 10"), "{}", d.message.ca);
        assert!(d.message.gl.contains("son 10"), "{}", d.message.gl);
        comparisons_hold(&d.message);
    }
    // Just above the boundary: 11 is more than 10.
    for (key, expr, ans, given, os) in [
        ("add_within_20", "9 + 2 = ?", "11", "1", "11"),
        ("add_within_100", "18 + 5 = ?", "23", "13", "13"),
    ] {
        let d = case(key, expr, "", ans, Input::Integer, false, given).unwrap();
        assert_eq!(d.code, "forgot_carry");
        assert!(
            d.message.en.contains(&format!("= {os}, more than 10")),
            "{}",
            d.message.en
        );
        assert!(
            d.message.es.contains(&format!("= {os}, más de 10")),
            "{}",
            d.message.es
        );
        comparisons_hold(&d.message);
    }
}

#[test]
fn comparison_checker_catches_false_claims() {
    let bad = |en: &str| {
        let m = L10n::same(en);
        std::panic::catch_unwind(|| comparisons_hold(&m)).is_err()
    };
    assert!(bad("9 + 1 = 10, more than 10: you forgot the ten."));
    assert!(bad("4 × 3 = 12, which is more than 12."));
    assert!(bad("the remainder 4 is smaller than 4."));
    assert!(bad("9 + 2 makes 10."));
    assert!(!bad("4 × 4 = 16, which is more than 15."));
    assert!(!bad("the remainder 3 is smaller than 4."));
}

#[test]
fn comparisons_hold_at_the_boundaries() {
    // Quotient one too big: d × (q + 1) is more than a, even when a is one below it.
    for (expr, ans, given) in [
        ("23 ÷ 4", "5", "6"),
        ("23 ÷ 4", "5", "4"),
        ("8 ÷ 4", "2", "3"),
    ] {
        let d = case(
            "division_remainder",
            expr,
            "What is the quotient?",
            ans,
            Input::Integer,
            false,
            given,
        )
        .unwrap_or_else(|| panic!("{expr} {given}"));
        comparisons_hold(&d.message);
    }
    // Remainder equal to the divisor (the boundary) is "too big".
    let d = case(
        "division_remainder",
        "23 ÷ 4",
        "What is the remainder?",
        "3",
        Input::Integer,
        false,
        "4",
    )
    .unwrap();
    assert_eq!(d.code, "remainder_too_big");
    comparisons_hold(&d.message);
    // More digits → bigger, at 99 / 100 and 9 / 10.
    for (expr, ans, given, big) in [("99 ? 100", "<", ">", "100"), ("10 ? 9", ">", "<", "10")] {
        let d = case(
            "compare_numbers",
            expr,
            "",
            ans,
            Input::Choice,
            false,
            given,
        )
        .unwrap();
        assert!(
            d.message.en.contains(&format!("{big} has more digits")),
            "{}",
            d.message.en
        );
    }
}

#[test]
fn wrong_base_does_not_repeat_out_of_100() {
    let d = case(
        "percent_change",
        "100 € → 150 €",
        "",
        "50",
        Input::Integer,
        false,
        "33",
    )
    .unwrap();
    assert_eq!(d.code, "wrong_base");
    for t in d.message.all() {
        assert!(!t.contains("50/100 = 50/100"), "{t}");
        assert!(t.contains("50/100"), "{t}");
    }
    no_repeated_equation(&d.message);
    // Not out of 100: the conversion is still shown.
    let d = case(
        "percent_change",
        "60 € → 75 €",
        "",
        "25",
        Input::Integer,
        false,
        "20",
    )
    .unwrap();
    assert!(d.message.en.contains("15/60 = 25/100"), "{}", d.message.en);
}

#[test]
fn compare_fractions_does_not_convert_a_fraction_to_itself() {
    let d = case(
        "compare_fractions",
        "8/15 ? 4/5",
        "",
        "<",
        Input::Choice,
        false,
        ">",
    )
    .unwrap();
    assert_eq!(d.code, "compared_numerators_only");
    for t in d.message.all() {
        assert!(!t.contains("8/15 = 8/15"), "{t}");
        assert!(t.contains("4/5 = 12/15"), "{t}");
    }
    no_repeated_equation(&d.message);
}

// ------------------------------------------------------------------ cycle 10: worlds 7–8

/// The documented school value of π (3.14), written so clippy accepts it.
const ROUGH_PI: f64 = 314.0 / 100.0;

/// A world 8 constructed case: key, expression, prompt, answer, input, figure, given, code.
type GeoCase = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Input,
    crate::figure::Figure,
    &'static str,
    &'static str,
);

/// Extra wrong answers for the geometry questions: π-multiples of the circle's numbers and
/// rounded square roots, so the decimal mistakes are tried too.
fn geometry_tries(q: &Question, rng: &mut StdRng) -> Vec<String> {
    let mut out = Vec::new();
    match &q.figure {
        Some(crate::figure::Figure::Circle { r, .. }) => {
            for k in [*r, 2 * r, 4 * r, r * r, 4 * r * r, 2 * r * r] {
                out.push(k.to_string());
                out.push(format!("{:.1}", ROUGH_PI * k as f64));
                out.push(format!("{:.2}", ROUGH_PI * k as f64));
            }
        }
        Some(crate::figure::Figure::Triangle { .. }) => {
            for _ in 0..15 {
                out.push(format!("{:.1}", (rng.gen_range(2..700) as f64).sqrt()));
            }
        }
        _ => {}
    }
    out
}

/// `a` within `t` of `b` (floating point, for the independent checks).
fn near(a: f64, b: f64, t: f64) -> bool {
    (a - b).abs() <= t + 1e-9
}

/// `k` written as a π-multiple (`"16π"`) or, as a number, an approximation of `π·k` in the
/// documented rounding (3.14·k to 1 dp, or the true π·k).
fn is_pi_multiple(given: &str, g: Option<f64>, k: i64) -> bool {
    if let Some(m) = given.strip_suffix('π') {
        let m = m.trim();
        return if m.is_empty() {
            k == 1
        } else {
            m.parse::<i64>() == Ok(k)
        };
    }
    let Some(g) = g else { return false };
    let k = k as f64;
    let r1 = |v: f64| (v * 10.0).round() / 10.0;
    let (rough, exact) = (r1(ROUGH_PI * k), r1(std::f64::consts::PI * k));
    let t = (exact - rough).abs().max(0.05);
    near(g, rough, t) || near(g, ROUGH_PI * k, 0.051) || near(g, std::f64::consts::PI * k, 0.051)
}

/// Value of an expression in x where `kx` is read as the digits `k` and `x` side by side.
fn juxtaposed(expr: &str, x: i64) -> Option<Ratio> {
    let mut s = String::new();
    let mut prev = ' ';
    for c in expr.chars() {
        if c == 'x' {
            if !prev.is_ascii_digit() {
                // A plain x keeps its value: only `kx` is mis-read.
                s.push_str(&super::par(x));
            } else {
                s.push_str(&x.to_string());
            }
        } else {
            s.push(c);
        }
        prev = c;
    }
    eval::eval(&s)
}

/// Independent checks for worlds 7–8: is the claimed mistake really what produces `given`?
/// `None` for codes judged by the generic rules (off by ten, wrong sign, …).
fn plausible_w78(p: &Problem, given: &str, gv: Option<Ratio>, code: &str) -> Option<bool> {
    use crate::diagnosis::algebra::{lin, terms, value_at, Lin};
    use crate::figure::AngleKind;
    let gf = gv.map(|r| r.num as f64 / r.den as f64);
    let is = |v: i64| gv == Some(eval::int(v));
    let isr = |v: Option<Ratio>| v.is_some() && gv == v;
    let r = |a: i64, b: i64| problem::q(a, b);
    Some(match p {
        Problem::Evaluate { x, expr } => match code {
            "juxtaposed_digits" => *x > 0 && isr(juxtaposed(expr, *x)),
            "multiplied_base_exponent" => {
                expr.contains('^') && isr(value_at(&expr.replace('^', " × "), *x))
            }
            "squared_negative" => *x < 0 && isr(value_at(&expr.replace("x^2", "(0 − x × x)"), *x)),
            "ignored_brackets" => {
                let tokens = problem::ops_tokens(&crate::diagnosis::algebra::substitute(expr, *x)?);
                let a = tokens.and_then(|t| eval::eval_tokens(&t, eval::Mode::IgnoreBrackets));
                let b = terms(expr, true)
                    .and_then(|t| Lin::of(&t))
                    .and_then(|l| eval::add(eval::mul(l.a, eval::int(*x))?, l.b));
                isr(a) || isr(b)
            }
            "ignored_sign" => *x < 0 && isr(value_at(expr, -x)),
            _ => return None,
        },
        Problem::LikeTerms { lhs, ask_x } => {
            let ts = terms(lhs, false)?;
            let part = |t: &&crate::diagnosis::algebra::Term| t.x == *ask_x;
            match code {
                "combined_unlike_terms" => {
                    let all = ts
                        .iter()
                        .try_fold(eval::int(0), |a, t| eval::add(a, t.coef));
                    isr(all)
                }
                "ignored_sign" => {
                    let abs = ts.iter().filter(part).try_fold(eval::int(0), |a, t| {
                        eval::add(a, eval::int((t.coef.num as i64).abs()))
                    });
                    isr(abs)
                }
                "ignored_brackets" => {
                    let l = Lin::of(&terms(lhs, true)?)?;
                    isr(Some(if *ask_x { l.a } else { l.b }))
                }
                _ => return None,
            }
        }
        Problem::LikeChoice(lhs) => {
            let right = lin(lhs)?;
            let g = lin(given)?;
            g != right
                && match code {
                    "combined_unlike_terms" => {
                        g.a == eval::int(0)
                            || g.b == eval::int(0)
                            || g.a == eval::add(right.a, right.b)?
                    }
                    "ignored_sign" | "wrong_sign" | "ignored_brackets" => true,
                    _ => return None,
                }
        }
        Problem::Equation { lhs, rhs } => {
            let (l, rr) = (lin(lhs)?, lin(rhs)?);
            let a = eval::sub(l.a, rr.a)?; // x coefficient after collecting
            let c = eval::sub(rr.b, l.b)?; // number side after collecting
            let s = eval::div(c, a)?;
            let one = eval::int(1);
            let mut plus_b = eval::add(rr.b, l.b)?;
            let mut plus_x = eval::add(l.a, rr.a)?;
            // x collected on the right (`40 = 3x + 13`, or the larger x term on the right):
            // the same steps with the sides swapped.
            let zero = eval::int(0);
            let swapped = l.a == zero || (rr.a != zero && l.a.num * rr.a.den < rr.a.num * l.a.den);
            let (a, c) = if swapped {
                plus_b = eval::neg(plus_b);
                plus_x = eval::neg(plus_x);
                (eval::neg(a), eval::neg(c))
            } else {
                (a, c)
            };
            match code {
                "moved_without_sign_change" => {
                    isr(eval::div(plus_b, a))
                        || isr(eval::div(c, plus_x))
                        || isr(eval::div(plus_b, plus_x))
                }
                // x side not divided: ±(coefficient × solution), the number side as collected.
                "divided_one_side" => isr(eval::mul(s, a)),
                "wrong_operation" => [
                    eval::sub(c, a),
                    eval::add(c, a),
                    eval::mul(c, a),
                    eval::div(one, a).and_then(|ia| eval::sub(c, ia)),
                    eval::div(one, a).and_then(|ia| eval::add(c, ia)),
                    eval::div(c, eval::div(one, a)?),
                ]
                .into_iter()
                .any(isr),
                "fraction_inverted" => isr(eval::div(one, s)),
                "ignored_brackets" => {
                    let l2 = Lin::of(&terms(lhs, true)?)?;
                    let r2 = Lin::of(&terms(rhs, true)?)?;
                    isr(eval::div(eval::sub(r2.b, l2.b)?, eval::sub(l2.a, r2.a)?))
                }
                _ => return None,
            }
        }
        Problem::RectPerimeter { w, h, lw, lh, .. } => match code {
            "perimeter_area_confused" => is(w * h),
            "two_sides_only" => is(w + h),
            "unit_confusion" => {
                let both = eval::mul(eval::add(*lw, *lh)?, eval::int(2));
                let tenfold = lw.den == 10 && is(2 * (lw.num as i64 + h));
                isr(both) || tenfold
            }
            _ => return None,
        },
        Problem::LPerimeter { w, h, cw, ch } => match code {
            "missing_sides" => is(w + h + cw + ch) || is(2 * (w + h) - cw - ch),
            "perimeter_area_confused" => is(w * h - cw * ch),
            _ => return None,
        },
        Problem::RectArea { w, h, .. } => match code {
            "perimeter_area_confused" => is(2 * (w + h)),
            "wrong_operation" => is(w + h),
            _ => return None,
        },
        Problem::TriArea {
            base,
            height,
            slant,
        } => match code {
            "forgot_to_halve" => is(base * height),
            "used_slant_side" => slant.is_some_and(|s| s != *height && isr(Some(r(base * s, 2)))),
            _ => return None,
        },
        Problem::LArea { w, h, cw, ch } => match code {
            "forgot_cut_out" => is(w * h) || is(w * h + cw * ch),
            "perimeter_area_confused" => is(2 * (w + h)),
            _ => return None,
        },
        Problem::MissingSide {
            total,
            perimeter,
            square,
            other,
        } => match code {
            "two_sides_only" => {
                *perimeter && (isr(Some(r(*total, 2))) || (!square && is(total - other)))
            }
            "wrong_operation" => !perimeter && is(total - other),
            _ => return None,
        },
        Problem::Circle {
            r: rad,
            d_shown,
            area,
            ..
        } => {
            let (rad, d) = (*rad, 2 * rad);
            match code {
                "diameter_for_radius" => {
                    *d_shown && is_pi_multiple(given, gf, if *area { d * d } else { 2 * d })
                }
                "radius_for_diameter" => !area && !d_shown && is_pi_multiple(given, gf, rad),
                "area_circumference_confused" => {
                    is_pi_multiple(given, gf, if *area { 2 * rad } else { rad * rad })
                }
                "forgot_pi" => {
                    let k = if *area { rad * rad } else { d };
                    gf.is_some_and(|g| near(g, k as f64, 0.05)) || given.trim() == k.to_string()
                }
                _ => return None,
            }
        }
        Problem::Angle {
            kind,
            known,
            opposite,
        } => {
            let sum: i64 = known.iter().sum();
            match code {
                "wrong_angle_total" => match kind {
                    AngleKind::Straight | AngleKind::Triangle => is(360 - sum),
                    AngleKind::Point => is(180 - sum),
                    AngleKind::Vertical => false,
                },
                "opposite_adjacent_confused" => {
                    *kind == AngleKind::Vertical
                        && if *opposite {
                            is(180 - known[0])
                        } else {
                            is(known[0])
                        }
                }
                _ => return None,
            }
        }
        Problem::Pyth { a, b, hyp_asked } => match code {
            "added_legs" => *hyp_asked && is(a + b),
            "forgot_square_root" => is(if *hyp_asked {
                a * a + b * b
            } else {
                a * a - b * b
            }),
            "added_squares_for_leg" => {
                !hyp_asked
                    && gf.is_some_and(|g| {
                        let root = ((a * a + b * b) as f64).sqrt();
                        near(g, (root * 10.0).round() / 10.0, 0.05) || near(g, root, 0.051)
                    })
            }
            _ => return None,
        },
        Problem::Volume { l, w, h } => match code {
            "multiplied_base_exponent" => l == w && w == h && is(3 * l),
            "forgot_dimension" => is(l * w) || is(l * h) || is(w * h),
            "wrong_operation" => is(l + w + h),
            _ => return None,
        },
        Problem::VolumeMissing { v, p: a, q: b } => match code {
            "forgot_dimension" => isr(Some(r(*v, *a))) || isr(Some(r(*v, *b))),
            "wrong_operation" => is(v - a * b),
            _ => return None,
        },
        _ => return None,
    })
}

/// A world 8 case: the question with its figure.
fn geo_code(
    key: &str,
    expr: &str,
    prompt: &str,
    answer: &str,
    input: Input,
    fig: crate::figure::Figure,
    given: &str,
) -> Option<&'static str> {
    let p = problem::parse_full(key, expr, prompt, Some(&fig))?;
    let tol = p.tolerance().map(ds);
    let choices: Vec<String> = Vec::new();
    diagnose(
        &QuestionView {
            skill_key: key,
            expression: expr,
            prompt_en: prompt,
            answer,
            input,
            lowest_terms: false,
            choices: (input == Input::Choice).then_some(&choices[..]),
            figure: Some(&fig),
            tolerance: tol.as_deref(),
        },
        given,
    )
    .map(|d| d.code)
}

#[test]
fn world_7_constructed_cases() {
    use Input::*;
    let cases: &[(&str, &str, &str, &str, &str)] = &[
        (
            "evaluate_expressions",
            "x = 3 → 4x − 5 = ?",
            "7",
            "38",
            "juxtaposed_digits",
        ),
        (
            "evaluate_expressions",
            "x = 3 → x^2 + 1 = ?",
            "10",
            "7",
            "multiplied_base_exponent",
        ),
        (
            "evaluate_expressions",
            "x = −3 → x^2 + 1 = ?",
            "10",
            "−8",
            "squared_negative",
        ),
        (
            "evaluate_expressions",
            "x = 4 → 3(x + 7) = ?",
            "33",
            "19",
            "ignored_brackets",
        ),
        (
            "simplify_like_terms",
            "3x + 5 + 4x = ?x + 5",
            "7",
            "12",
            "combined_unlike_terms",
        ),
        (
            "simplify_like_terms",
            "4x − 6x = ?x",
            "-2",
            "10",
            "ignored_sign",
        ),
        (
            "one_step_equations",
            "x + 7 = 12",
            "5",
            "19",
            "moved_without_sign_change",
        ),
        (
            "one_step_equations",
            "3x = 21",
            "7",
            "18",
            "wrong_operation",
        ),
        (
            "one_step_equations",
            "x/4 = 5",
            "20",
            "1.25",
            "wrong_operation",
        ),
        (
            "two_step_equations",
            "2x + 3 = 11",
            "4",
            "8",
            "divided_one_side",
        ),
        (
            "two_step_equations",
            "2x + 3 = 11",
            "4",
            "7",
            "moved_without_sign_change",
        ),
        (
            "two_step_equations",
            "3(x − 2) = 12",
            "6",
            "14/3",
            "ignored_brackets",
        ),
        (
            "equations_negatives_fractions",
            "4x = 6",
            "3/2",
            "2/3",
            "fraction_inverted",
        ),
        (
            "equations_negatives_fractions",
            "5x + 2 = 2x − 7",
            "-3",
            "3",
            "wrong_sign",
        ),
    ];
    for (key, expr, answer, given, want) in cases {
        let input = if answer.contains('/') {
            Fraction
        } else {
            Integer
        };
        let got = code(key, expr, "", answer, input, given);
        assert_eq!(got, Some(*want), "{key} {expr} answered {given}");
        // And the independent check agrees.
        let p = problem::parse(key, expr, "").unwrap();
        if let Some(ok) = plausible_w78(&p, given, problem::given_value(given), want) {
            assert!(ok, "{key} {expr} {given}: not plausible");
        }
    }
    // The right answer in another form is never a mistake.
    assert_eq!(
        code(
            "equations_negatives_fractions",
            "4x = 6",
            "",
            "3/2",
            Fraction,
            "6/4"
        ),
        None
    );
    assert_eq!(
        code(
            "equations_negatives_fractions",
            "4x = 6",
            "",
            "3/2",
            Fraction,
            "1.5"
        ),
        None
    );
}

#[test]
fn world_8_constructed_cases() {
    use crate::figure::{labels, AngleKind, Figure, Position};
    use Input::*;
    let rect = |w: i64, h: i64, lw: &str, lh: &str| Figure::Rect {
        w,
        h,
        equal_sides: false,
        highlight: None,
        labels: labels([("w", lw.into()), ("h", lh.into())]),
        wall: None,
    };
    let circle = |r: i64, key: &str, label: &str| Figure::Circle {
        r,
        highlight: None,
        labels: labels([(key, label.into())]),
    };
    let lshape = || Figure::Lshape {
        w: 10,
        h: 8,
        cut_w: 4,
        cut_h: 3,
        highlight: None,
        labels: labels([
            ("bottom", "10 cm".into()),
            ("left", "8 cm".into()),
            ("step_h", "4 cm".into()),
            ("step_v", "3 cm".into()),
        ]),
    };
    let tri_h = Figure::Triangle {
        points: [[0.0, 0.0], [12.0, 0.0], [8.0, 6.0]],
        right_angle: None,
        height: true,
        highlight: None,
        labels: labels([
            ("AB", "12 cm".into()),
            ("h", "6 cm".into()),
            ("CA", "10 cm".into()),
        ]),
        angles: Default::default(),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    };
    let pyth = |ab: &str, ca: &str, bc: &str| Figure::Triangle {
        points: [[0.0, 0.0], [8.0, 0.0], [0.0, 6.0]],
        right_angle: Some("A".into()),
        height: false,
        highlight: None,
        labels: labels([("AB", ab.into()), ("CA", ca.into()), ("BC", bc.into())]),
        angles: Default::default(),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    };
    let angles = |kind, known: Vec<i64>, position| Figure::Angles {
        kind,
        known,
        unknown: "x".into(),
        position,
    };
    let cuboid = |l, w, h, ll: &str, lw: &str, lh: &str| Figure::Cuboid {
        l,
        w,
        h,
        labels: labels([("l", ll.into()), ("w", lw.into()), ("h", lh.into())]),
    };
    let circ_area = "Find the area of the circle. Use π ≈ 3.14 and round to 1 decimal place.";
    let circ_len = "Find the circumference. Use π ≈ 3.14 and round to 1 decimal place.";
    let cases: Vec<GeoCase> = vec![
        (
            "perimeter",
            "P = ?",
            "",
            "26",
            Integer,
            rect(8, 5, "8 cm", "5 cm"),
            "40",
            "perimeter_area_confused",
        ),
        (
            "perimeter",
            "P = ?",
            "",
            "26",
            Integer,
            rect(8, 5, "8 cm", "5 cm"),
            "13",
            "two_sides_only",
        ),
        (
            "perimeter",
            "P = ?",
            "",
            "26",
            Integer,
            rect(8, 5, "8 cm", "5 cm"),
            "36",
            "off_by_ten",
        ),
        (
            "perimeter",
            "P = ?",
            "",
            "340",
            Integer,
            rect(120, 50, "1.2 m", "50 cm"),
            "102.4",
            "unit_confusion",
        ),
        (
            "perimeter",
            "P = ?",
            "",
            "36",
            Integer,
            lshape(),
            "25",
            "missing_sides",
        ),
        (
            "perimeter",
            "P = 36 cm, x = ?",
            "",
            "13",
            Integer,
            rect(13, 5, "x", "5 cm"),
            "31",
            "two_sides_only",
        ),
        (
            "area_rect_triangle",
            "A = ?",
            "",
            "40",
            Integer,
            rect(8, 5, "8 cm", "5 cm"),
            "26",
            "perimeter_area_confused",
        ),
        (
            "area_rect_triangle",
            "A = ?",
            "",
            "40",
            Integer,
            rect(8, 5, "8 cm", "5 cm"),
            "13",
            "wrong_operation",
        ),
        (
            "area_rect_triangle",
            "A = ?",
            "",
            "36",
            Integer,
            tri_h.clone(),
            "72",
            "forgot_to_halve",
        ),
        (
            "area_rect_triangle",
            "A = ?",
            "",
            "36",
            Integer,
            tri_h,
            "60",
            "used_slant_side",
        ),
        (
            "area_rect_triangle",
            "A = ?",
            "",
            "68",
            Integer,
            lshape(),
            "80",
            "forgot_cut_out",
        ),
        (
            "area_circle_circumference",
            "A = ?",
            circ_area,
            "50.2",
            Decimal,
            circle(4, "d", "8 cm"),
            "201",
            "diameter_for_radius",
        ),
        (
            "area_circle_circumference",
            "C = ?",
            circ_len,
            "25.1",
            Decimal,
            circle(4, "r", "4 cm"),
            "12.6",
            "radius_for_diameter",
        ),
        (
            "area_circle_circumference",
            "A = ?",
            circ_area,
            "50.2",
            Decimal,
            circle(4, "r", "4 cm"),
            "25.1",
            "area_circumference_confused",
        ),
        (
            "area_circle_circumference",
            "A = ?",
            circ_area,
            "50.2",
            Decimal,
            circle(4, "r", "4 cm"),
            "16",
            "forgot_pi",
        ),
        (
            "angles",
            "x = ?",
            "",
            "50",
            Integer,
            angles(AngleKind::Straight, vec![130], None),
            "230",
            "wrong_angle_total",
        ),
        (
            "angles",
            "x = ?",
            "",
            "70",
            Integer,
            angles(AngleKind::Vertical, vec![70], Some(Position::Opposite)),
            "110",
            "opposite_adjacent_confused",
        ),
        (
            "pythagoras",
            "x = ?",
            "",
            "10",
            Integer,
            pyth("8 cm", "6 cm", "x"),
            "14",
            "added_legs",
        ),
        (
            "pythagoras",
            "x = ?",
            "",
            "10",
            Integer,
            pyth("8 cm", "6 cm", "x"),
            "100",
            "forgot_square_root",
        ),
        (
            "pythagoras",
            "x = ?",
            "",
            "8",
            Integer,
            pyth("x", "6 cm", "10 cm"),
            "11.7",
            "added_squares_for_leg",
        ),
        (
            "volume_cuboid",
            "V = ?",
            "",
            "64",
            Integer,
            cuboid(4, 4, 4, "4 cm", "4 cm", "4 cm"),
            "12",
            "multiplied_base_exponent",
        ),
        (
            "volume_cuboid",
            "V = ?",
            "",
            "72",
            Integer,
            cuboid(6, 4, 3, "6 cm", "4 cm", "3 cm"),
            "24",
            "forgot_dimension",
        ),
        (
            "volume_cuboid",
            "V = ?",
            "",
            "72",
            Integer,
            cuboid(6, 4, 3, "6 cm", "4 cm", "3 cm"),
            "13",
            "wrong_operation",
        ),
    ];
    let mut covered: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for (key, expr, prompt, answer, input, fig, given, want) in cases {
        let p = problem::parse_full(key, expr, prompt, Some(&fig))
            .unwrap_or_else(|| panic!("{key} {expr}: does not parse"));
        assert!(
            answers_match(answer, &p.answer().unwrap().to_answer_string())
                || p.tolerance().is_some(),
            "{key} {expr}: answer {answer}"
        );
        let got = geo_code(key, expr, prompt, answer, input, fig, given);
        assert_eq!(got, Some(want), "{key} {expr} answered {given}");
        if let Some(ok) = plausible_w78(&p, given, problem::given_value(given), want) {
            assert!(ok, "{key} {expr} {given}: not plausible");
        }
        covered.insert(want);
    }
    // Close enough to the rounded answer is right; a clearly wrong one is not.
    let c = || circle(4, "r", "4 cm");
    assert_eq!(
        geo_code(
            "area_circle_circumference",
            "A = ?",
            circ_area,
            "50.2",
            Decimal,
            c(),
            "50.3"
        ),
        None
    );
    assert_eq!(
        geo_code(
            "area_circle_circumference",
            "A = ?",
            circ_area,
            "50.2",
            Decimal,
            c(),
            "50.24"
        ),
        None
    );
    let p =
        problem::parse_full("pythagoras", "x = ?", "", Some(&pyth("6 cm", "4 cm", "x"))).unwrap();
    assert!(answers_match(
        "7.2",
        &p.answer().unwrap().to_answer_string()
    ));
    // Every new geometry code has a constructed case.
    for c in [
        "perimeter_area_confused",
        "two_sides_only",
        "missing_sides",
        "unit_confusion",
        "forgot_to_halve",
        "used_slant_side",
        "forgot_cut_out",
        "diameter_for_radius",
        "radius_for_diameter",
        "area_circumference_confused",
        "forgot_pi",
        "wrong_angle_total",
        "opposite_adjacent_confused",
        "added_legs",
        "forgot_square_root",
        "added_squares_for_leg",
        "forgot_dimension",
    ] {
        assert!(covered.contains(c), "no constructed case for {c}");
    }
}

/// Cycle 11: in es/ca/gl the like-terms summary that follows a full stop starts with a capital
/// ("... entre sí. Términos con x: ...").
#[test]
fn like_terms_sentences_start_with_capitals() {
    let mut checked = 0;
    for q in sessions("simplify_like_terms", 150) {
        let tries: Vec<String> = match &q.choices {
            Some(c) => c.clone(),
            None => (-40..=40).map(|v| v.to_string()).collect(),
        };
        for given in tries {
            if given == q.answer {
                continue;
            }
            let Some(d) = diagnose(&view("simplify_like_terms", &q), &given) else {
                continue;
            };
            for t in [&d.message.es, &d.message.ca, &d.message.gl] {
                for (i, _) in t.match_indices(". ") {
                    let next = t[i + 2..].chars().next().unwrap();
                    assert!(!next.is_lowercase(), "lowercase after full stop: {t}");
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
    // The summary keeps its lowercase after a colon (brackets message).
    let q = sessions("simplify_like_terms", 300)
        .into_iter()
        .find(|q| q.expression.contains('(') && q.choices.is_none());
    if let Some(q) = q {
        for v in -60..=60 {
            if let Some(d) = diagnose(&view("simplify_like_terms", &q), &v.to_string()) {
                if d.code == "ignored_brackets" {
                    assert!(
                        d.message.es.contains(": términos con x"),
                        "{}",
                        d.message.es
                    );
                }
            }
        }
    }
}

/// Cycle 11: the Basque `radius_for_diameter` message says the radius was used (it used to
/// claim "π × 7 is the radius").
#[test]
fn basque_radius_for_diameter_message_is_true() {
    use crate::figure::Figure;
    let fig = Figure::Circle {
        r: 7,
        highlight: None,
        labels: crate::figure::labels([("r", "7 cm".to_string())]),
    };
    let prompt =
        "Find the circumference of the circle. Use π ≈ 3.14 and round to 1 decimal place. (in cm)";
    let tol = "0.1";
    let d = diagnose(
        &QuestionView {
            skill_key: "area_circle_circumference",
            expression: "C = ?",
            prompt_en: prompt,
            answer: "44",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: Some(&fig),
            tolerance: Some(tol),
        },
        "22",
    )
    .expect("diagnosis");
    assert_eq!(d.code, "radius_for_diameter");
    assert!(
        !d.message.eu.contains("π × 7 erradioa da"),
        "{}",
        d.message.eu
    );
    assert!(
        d.message
            .eu
            .starts_with("π × 7 egitean erradioa erabili duzu."),
        "{}",
        d.message.eu
    );
}

/// Cycle 11: "in terms of π" diagnoses write `π`, never `1π` (r = 1: wrong answer `π` for
/// C = 2π is the radius used instead of the diameter).
#[test]
fn pi_term_diagnosis_matches_plain_pi() {
    use crate::figure::Figure;
    let fig = Figure::Circle {
        r: 1,
        highlight: None,
        labels: crate::figure::labels([("r", "1 cm".to_string())]),
    };
    let choices = vec!["2π".to_string(), "π".to_string(), "4π".to_string()];
    let d = diagnose(
        &QuestionView {
            skill_key: "area_circle_circumference",
            expression: "C = ?",
            prompt_en: "What is the circumference of the circle in terms of π? (in cm)",
            answer: "2π",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(&choices),
            figure: Some(&fig),
            tolerance: None,
        },
        "π",
    )
    .expect("diagnosis for π");
    for t in d.message.all() {
        assert!(!t.contains(" 1π"), "{t}");
    }
}

// ------------------------------------------------------------------ worlds 9–11

/// The `f(x) = …` definitions of a world 9/11 expression: name → body text.
fn fn_defs(e: &str) -> Vec<(char, String)> {
    let left = e.split(" → ").next().unwrap_or("");
    left.split(", ")
        .filter_map(|d| {
            let (head, body) = d.split_once(" = ")?;
            let name = head.strip_suffix("(x)")?;
            (name.chars().count() == 1).then(|| (name.chars().next().unwrap(), body.to_string()))
        })
        .collect()
}

/// Independent (floating-point, text-based) re-check of every world 9–11 diagnosis claim.
/// `None` for other worlds.
fn plausible_w911(q: &Question, p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::adv::{Adv, DerivAsk, Role, Trig, Which};
    use crate::testmath::{close, deriv, func, fval, simpson};
    let Problem::Adv(a) = p else { return None };
    let e = q.expression.as_str();
    let g = fval(&given.replace('-', "−"), None);
    let ans = fval(&q.answer.replace('-', "−"), None);
    let is = |v: f64| g.is_some_and(|g| close(g, v, 1e-6));
    // Rounded (world 10) answers: within the 0.1 tolerance of the claimed value rounded to
    // 1 decimal place (so at most 0.15 from the exact value).
    let near = |v: f64| g.is_some_and(|g| (g - v).abs() <= 0.15 + 1e-9);
    let neg_ans = ans.is_some_and(|x| x != 0.0) && is(-ans.unwrap());
    let rad = |d: f64| d.to_radians();
    Some(match a {
        Adv::Identity { lhs, .. } => {
            let (l, r) = e.split_once(" = ")?;
            let lf = func(lhs);
            match code {
                "wrong_sign" => neg_ans,
                // The product a·b (for ?x) or the sum a + b (for the number term).
                "sum_product_confused" => {
                    if r.contains("?x") {
                        is(lf(0.0))
                    } else {
                        is((lf(1.0) - lf(-1.0)) / 2.0)
                    }
                }
                "forgot_middle_term" => is(0.0) && l.ends_with("^2"),
                _ => false,
            }
        }
        Adv::FactorChoice(_) => {
            let f = func(e.split(" = ").next()?);
            let Some(gf) = (0..3)
                .map(|k| fval(&given.replace('-', "−"), Some(k as f64)))
                .collect::<Option<Vec<_>>>()
            else {
                return Some(false);
            };
            let same = (0..3).all(|k| close(gf[k], f(k as f64), 1e-9));
            match code {
                // g(x) = f(−x): every sign of the x-term flipped.
                "wrong_sign" => !same && (0..3).all(|k| close(gf[k], f(-(k as f64)), 1e-9)),
                // Same number term, different x-term.
                "sum_product_confused" => !same && close(gf[0], f(0.0), 1e-9),
                _ => false,
            }
        }
        Adv::Quadratic { which, .. } => {
            let (l, r) = e.split_once(" = ")?;
            let pf = |x: f64| fval(l, Some(x)).unwrap() - fval(r, Some(x)).unwrap();
            let root = |x: f64| pf(x).abs() < 1e-6;
            match code {
                "biggest_smallest_swapped" => g.is_some_and(root) && !is(ans?),
                "forgot_negative_root" => {
                    *which == Which::Smaller && g.is_some_and(|g| root(g) && g > 0.0)
                }
                "root_sign_flipped" => {
                    if *which == Which::Both {
                        let inner = given.trim().strip_prefix('{')?.strip_suffix('}')?;
                        let vs: Vec<f64> = inner
                            .split(", ")
                            .filter_map(|t| fval(&t.replace('-', "−"), None))
                            .collect();
                        vs.len() == 2 && vs.iter().all(|v| root(-v)) && vs.iter().any(|v| !root(*v))
                    } else {
                        g.is_some_and(|g| root(-g) && !root(g))
                    }
                }
                _ => false,
            }
        }
        Adv::Line { p1, p2, ask_b } => {
            let (x1, y1, x2, y2) = (p1.0 as f64, p1.1 as f64, p2.0 as f64, p2.1 as f64);
            let m = (y2 - y1) / (x2 - x1);
            let b = y1 - m * x1;
            // The answer must be the line through both points.
            assert!(close(if *ask_b { b } else { m }, ans?, 1e-9), "{e}");
            match code {
                "slope_intercept_confused" => is(if *ask_b { m } else { b }),
                "intercept_sign_error" => *ask_b && (is(y1 + m * x1) || is(y2 + m * x2)),
                "rise_run_swapped" => !ask_b && is((x2 - x1) / (y2 - y1)),
                "wrong_sign" => !ask_b && is(-m),
                _ => false,
            }
        }
        Adv::FnValue { .. } => {
            let defs = fn_defs(e);
            let call = e.split(" → ").nth(1)?.strip_suffix(" = ?")?;
            let names: Vec<char> = call.chars().filter(|c| c.is_ascii_lowercase()).collect();
            let arg = fval(
                call.trim_start_matches(|c: char| c.is_ascii_lowercase() || c == '(')
                    .trim_end_matches(')'),
                None,
            )?;
            let body = |n: char| defs.iter().find(|d| d.0 == n).map(|d| d.1.clone()).unwrap();
            let run = |order: &[char]| order.iter().rev().fold(arg, |v, n| func(&body(*n))(v));
            assert!(close(run(&names), ans?, 1e-9), "{e}");
            match code {
                "composition_order" => {
                    let rev: Vec<char> = names.iter().rev().copied().collect();
                    names.len() == 2 && is(run(&rev))
                }
                // (−3)^2 taken as −9.
                "squared_negative" => {
                    let b = body(names[0]).replace("x^2", "(0 − x × x)");
                    names.len() == 1 && arg < 0.0 && is(func(&b)(arg))
                }
                // The minus of the input dropped.
                "ignored_sign" => names.len() == 1 && arg < 0.0 && is(func(&body(names[0]))(-arg)),
                _ => false,
            }
        }
        Adv::Simul { eqs, ask_y } => {
            let [[a1, b1, c1], [a2, b2, c2]] = eqs.map(|r| r.map(|v| v as f64));
            let det = a1 * b2 - a2 * b1;
            let (x, y) = ((c1 * b2 - c2 * b1) / det, (a1 * c2 - a2 * c1) / det);
            assert!(close(a1 * x + b1 * y, c1, 1e-9) && close(a2 * x + b2 * y, c2, 1e-9));
            match code {
                "solved_for_other_variable" => is(if *ask_y { x } else { y }),
                "wrong_sign" => neg_ans,
                _ => false,
            }
        }
        Adv::TrigRatio { f, opp, adj, hyp } => {
            let (o, d, h) = (*opp as f64, *adj as f64, *hyp as f64);
            assert!(
                close(o * o + d * d, h * h, 1e-9),
                "{e}: not a right triangle"
            );
            let right = match f {
                Trig::Sin => o / h,
                Trig::Cos => d / h,
                Trig::Tan => o / d,
            };
            match code {
                "fraction_inverted" => is(1.0 / right),
                "sin_cos_swapped" => match f {
                    Trig::Sin => is(d / h),
                    Trig::Cos => is(o / h),
                    Trig::Tan => false,
                },
                "wrong_trig_ratio" => {
                    !is(right)
                        && [o, d, h]
                            .iter()
                            .any(|x| [o, d, h].iter().any(|y| x != y && is(x / y)))
                }
                _ => false,
            }
        }
        Adv::RightSide { deg, known, want } => {
            // Solve the triangle from the hypotenuse, with sin/cos as given functions.
            let solve = |s: f64, c: f64| {
                let hyp = match known.0 {
                    Role::Opp => known.1 as f64 / s,
                    Role::Adj => known.1 as f64 / c,
                    Role::Hyp => known.1 as f64,
                };
                match want {
                    Role::Opp => hyp * s,
                    Role::Adj => hyp * c,
                    Role::Hyp => hyp,
                }
            };
            let d = *deg as f64;
            let v = solve(rad(d).sin(), rad(d).cos());
            assert!((v - ans?).abs() <= 0.05 + 1e-9, "{e}: {v}");
            let k = known.1 as f64;
            match code {
                "sin_cos_swapped" => near(solve(rad(d).cos(), rad(d).sin())),
                "multiply_divide_swapped" => near(k * k / v),
                // Radians: the calculator's value, or that value without its sign (a length).
                "degrees_radians_confused" => {
                    let r = solve(d.sin(), d.cos());
                    near(r) || near(r.abs())
                }
                _ => false,
            }
        }
        Adv::RightAngle { a: s1, b: s2 } => {
            let side = |r: Role| [s1, s2].iter().find(|s| s.0 == r).map(|s| s.1 as f64);
            let v = match (side(Role::Opp), side(Role::Adj), side(Role::Hyp)) {
                (Some(o), Some(d), _) => o.atan2(d),
                (Some(o), _, Some(h)) => (o / h).asin(),
                (_, Some(d), Some(h)) => (d / h).acos(),
                _ => return Some(false),
            }
            .to_degrees();
            assert!((v - ans?).abs() <= 0.05 + 1e-9, "{e}: {v}");
            let r = s1.1 as f64 / s2.1 as f64;
            match code {
                "sin_cos_swapped" => near(90.0 - v),
                "degrees_radians_confused" => near(rad(v)),
                "wrong_trig_ratio" => [r.atan(), r.asin(), r.acos()]
                    .iter()
                    .any(|w| near(w.to_degrees())),
                _ => false,
            }
        }
        Adv::Special { f, deg } => {
            let d = rad(*deg as f64);
            let (s, c, t) = (d.sin(), d.cos(), d.tan());
            assert!(
                ans.is_some_and(|x| close(x, [s, c, t][*f as usize], 1e-9))
                    || q.answer.contains('√')
            );
            match code {
                "fraction_inverted" => *f == Trig::Tan && is(1.0 / t),
                "sin_cos_swapped" => match f {
                    Trig::Sin => is(c),
                    Trig::Cos => is(s),
                    Trig::Tan => false,
                },
                _ => false,
            }
        }
        Adv::SpecialInverse { f, .. } => {
            let x = ans?;
            code == "sin_cos_swapped" && *f != Trig::Tan && is(90.0 - x)
        }
        Adv::General {
            sides,
            angles,
            unknown,
        } => {
            let (u, j, k) = (unknown.1, (unknown.1 + 1) % 3, (unknown.1 + 2) % 3);
            let sd = |i: usize| sides[i].map(|v| v as f64);
            let ag = |i: usize| angles[i].map(|v| v as f64);
            let third = 180.0 - angles.iter().flatten().sum::<i64>() as f64;
            let au = ag(u).unwrap_or(third);
            match code {
                "cosine_rule_sign" => match (sd(j), sd(k), ag(u)) {
                    (Some(b), Some(c), Some(x)) => {
                        near((b * b + c * c + 2.0 * b * c * rad(x).cos()).sqrt())
                    }
                    _ => false,
                },
                "forgot_square_root" => match (sd(j), sd(k), ag(u)) {
                    (Some(b), Some(c), Some(x)) => near(b * b + c * c - 2.0 * b * c * rad(x).cos()),
                    _ => false,
                },
                "sine_rule_inverted" => [j, k].iter().any(|o| match (sd(*o), ag(*o)) {
                    (Some(s), Some(x)) => near(s * rad(x).sin() / rad(au).sin()),
                    _ => false,
                }),
                "degrees_radians_confused" => {
                    near(rad(ans?))
                        || match (sd(j), sd(k), ag(u)) {
                            (Some(b), Some(c), Some(x)) => {
                                near((b * b + c * c - 2.0 * b * c * x.cos()).sqrt())
                            }
                            _ => false,
                        }
                        || [j, k].iter().any(|o| match (sd(*o), ag(*o)) {
                            (Some(s), Some(x)) => near(s * au.sin() / x.sin()),
                            _ => false,
                        })
                }
                _ => false,
            }
        }
        Adv::Limit { .. } => {
            let a: f64 = fval(e.strip_prefix("lim x→")?.split(' ').next()?, None)?;
            let rest = e
                .split_once(' ')?
                .1
                .split_once(' ')?
                .1
                .strip_suffix(" = ?")?;
            let den = rest.split_once(")/(").map(|(_, d)| format!("({d}"));
            code == "zero_over_zero"
                && is(0.0)
                && den.is_some_and(|d| fval(&d, Some(a)).is_some_and(|v| v.abs() < 1e-9))
        }
        Adv::Deriv { ask, .. } => {
            let body = e.strip_prefix("f(x) = ")?.split(" → ").next()?;
            let f = func(body);
            match (code, ask) {
                ("forgot_power_factor", DerivAsk::Coef(n)) => is(ans? / (*n as f64 + 1.0)),
                ("exponent_not_reduced", DerivAsk::Exp(_)) => is(ans? + 1.0),
                ("exponent_not_reduced", DerivAsk::At(a)) => {
                    let a = *a as f64;
                    is(a * deriv(&f, a))
                }
                ("forgot_power_factor", DerivAsk::At(a)) => {
                    let a = *a as f64;
                    is(if a == 0.0 {
                        deriv(&f, 0.0)
                    } else {
                        (f(a) - f(0.0)) / a
                    })
                }
                ("constant_not_dropped", DerivAsk::At(a)) => {
                    is(deriv(&f, *a as f64) + f(0.0)) && f(0.0) != 0.0
                }
                ("function_not_derivative", DerivAsk::At(a)) => is(f(*a as f64)),
                _ => false,
            }
        }
        Adv::Tangent { ask_b, .. } => {
            let (left, _) = e.split_once(" → ")?;
            let (body, at) = left.strip_prefix("f(x) = ")?.rsplit_once(", x = ")?;
            let (f, a) = (func(body), fval(at, None)?);
            let (m, fa) = (deriv(&f, a), f(a));
            assert!(
                close(if *ask_b { fa - m * a } else { m }, ans?, 1e-6),
                "{e}"
            );
            match code {
                "intercept_sign_error" => *ask_b && is(fa + m * a),
                "slope_intercept_confused" => *ask_b && is(m),
                "function_not_derivative" => !ask_b && is(fa),
                "exponent_not_reduced" => !ask_b && is(a * m),
                _ => false,
            }
        }
        Adv::Stationary { f: _, max } => {
            let body = e.strip_prefix("f(x) = ")?.split(" → ").next()?;
            let f = func(body);
            let x = ans?;
            let second = deriv(&|t| deriv(&f, t), x);
            assert!(deriv(&f, x).abs() < 1e-6 && (second < 0.0) == *max, "{e}");
            match code {
                "max_min_swapped" => {
                    g.is_some_and(|g| deriv(&f, g).abs() < 1e-6 && !close(g, x, 1e-9))
                }
                "forgot_power_factor" => {
                    let (a2, b1) = (
                        (f(1.0) + f(-1.0) - 2.0 * f(0.0)) / 2.0,
                        (f(1.0) - f(-1.0)) / 2.0,
                    );
                    is(-b1 / a2)
                }
                "wrong_sign" => neg_ans,
                _ => false,
            }
        }
        Adv::Integral { .. } => {
            let rest = e.strip_prefix("∫_")?;
            let (lo, rest) = rest.split_once('^')?;
            let (hi, rest) = rest.split_once(' ')?;
            let body = rest.strip_suffix(" dx = ?")?;
            let (f, a, b) = (func(body), fval(lo, None)?, fval(hi, None)?);
            assert!(close(simpson(&f, a, b), ans?, 1e-9), "{e}");
            match code {
                "forgot_lower_limit" => is(simpson(&f, 0.0, b)),
                "limits_swapped" => neg_ans,
                "antiderivative_not_divided" => is(b * f(b) - a * f(a)),
                "differentiated_instead" => is(deriv(&f, b) - deriv(&f, a)),
                _ => false,
            }
        }
    })
}

/// Every world 9–11 code is reachable from generated questions, and every diagnosis fired
/// on a dense grid of wrong answers passes the independent re-check.
#[test]
fn worlds_9_to_11_codes_are_reachable_and_true() {
    let expected: &[(&str, &[&str])] = &[
        (
            "expand_factorise",
            &["sum_product_confused", "forgot_middle_term", "wrong_sign"],
        ),
        (
            "quadratic_equations",
            &[
                "forgot_negative_root",
                "biggest_smallest_swapped",
                "root_sign_flipped",
            ],
        ),
        (
            "linear_functions",
            &[
                "slope_intercept_confused",
                "intercept_sign_error",
                "rise_run_swapped",
                "wrong_sign",
            ],
        ),
        (
            "function_values",
            &["composition_order", "squared_negative", "ignored_sign"],
        ),
        (
            "simultaneous_equations",
            &["solved_for_other_variable", "wrong_sign"],
        ),
        (
            "trig_ratios_right_triangle",
            &["fraction_inverted", "sin_cos_swapped", "wrong_trig_ratio"],
        ),
        (
            "find_side",
            &[
                "sin_cos_swapped",
                "multiply_divide_swapped",
                "degrees_radians_confused",
            ],
        ),
        (
            "find_angle",
            &[
                "sin_cos_swapped",
                "degrees_radians_confused",
                "wrong_trig_ratio",
            ],
        ),
        ("special_angles", &["fraction_inverted", "sin_cos_swapped"]),
        (
            "sine_cosine_rule",
            &[
                "cosine_rule_sign",
                "forgot_square_root",
                "degrees_radians_confused",
                "sine_rule_inverted",
            ],
        ),
        ("limits_basic", &["zero_over_zero"]),
        (
            "derivative_power_rule",
            &[
                "forgot_power_factor",
                "exponent_not_reduced",
                "constant_not_dropped",
                "function_not_derivative",
            ],
        ),
        (
            "tangent_slope",
            &[
                "intercept_sign_error",
                "slope_intercept_confused",
                "function_not_derivative",
                "exponent_not_reduced",
            ],
        ),
        (
            "stationary_points",
            &["max_min_swapped", "forgot_power_factor", "wrong_sign"],
        ),
        (
            "integral_basic",
            &[
                "forgot_lower_limit",
                "limits_swapped",
                "antiderivative_not_divided",
                "differentiated_instead",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::adv::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 4) {
            let v = view(key, &q);
            let mut tries: Vec<String> = Vec::new();
            if let Some(ch) = &q.choices {
                tries.extend(ch.iter().cloned());
            } else if q.input == Input::Decimal {
                let a = parse_number(&q.answer)
                    .map(|r| r.num as f64 / r.den as f64)
                    .unwrap();
                let top = (a * 25.0 + 60.0) as i64;
                tries.extend((0..top).map(|k| format!("{}.{}", k / 10, k % 10)));
            } else {
                tries.extend((-120..=120).map(|k: i64| k.to_string()));
                for d in 2..=6 {
                    tries.extend((-40..=40).map(|k| format!("{k}/{d}")));
                }
            }
            for g in tries {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

/// Cycle 14 leftover: a calculator in radians usually gives a *negative* side in `find_side`
/// (e.g. 10 × sin 35 rad ≈ −4.3); pupils type it as it is or without the sign. Both must be
/// diagnosed as `degrees_radians_confused` (before, only positive results were).
#[test]
fn find_side_diagnoses_the_calculator_in_radians() {
    use super::adv::{right_side, Adv};
    let (mut cases, mut hits, mut negative) = (0, 0, 0);
    for q in sessions("find_side", 60) {
        if q.choices.is_some() {
            continue;
        }
        let Some(Problem::Adv(Adv::RightSide { deg, known, want })) =
            problem::parse_full("find_side", &q.expression, &q.prompt.en, q.figure.as_ref())
        else {
            panic!("unparsed {}", q.expression);
        };
        let rad = right_side((deg as f64).to_degrees(), (known.0, known.1 as f64), want);
        let right: f64 = q.answer.parse().unwrap();
        for v in [rad, rad.abs()] {
            if !v.is_finite() || v.abs() > 10_000.0 || (v - right).abs() <= 0.15 {
                continue;
            }
            let given = format!("{:.1}", v);
            cases += 1;
            if rad < 0.0 {
                negative += 1;
            }
            match diagnose(&view("find_side", &q), &given) {
                Some(d) if d.code == "degrees_radians_confused" => {
                    hits += 1;
                    assert!(d.message.en.contains(&q.answer), "{}", d.message.en);
                }
                other => {
                    // Another mistake may give the same number by chance; never nothing.
                    assert!(other.is_some(), "{} → {given}: no diagnosis", q.expression);
                }
            }
        }
    }
    assert!(negative > 20, "{negative}");
    assert!(hits * 10 >= cases * 9, "{hits}/{cases}");
}

/// Cycle 14 leftover: worlds 9–11 explanations (trigonometry included) never repeat an equal
/// side (`sin θ = 4/5 = 4/5`). Earlier worlds are excluded: `6 = 6` is a real answer there
/// (comparisons).
#[test]
fn explanations_never_repeat_an_equal_side() {
    for key in crate::diagnosis::adv::KEYS {
        for q in sessions(key, 25) {
            if let Some(e) = &q.explanation {
                no_repeated_equation(e);
            }
        }
    }
}

/// Cycle 14 leftover: power-rule / integral explanations and diagnosis messages write symbolic
/// powers in the forms MathText renders (`x^n`, `x^(n − 1)`, `x^(n + 1)`).
#[test]
fn symbolic_powers_in_explanations_render() {
    for key in GENERATOR_KEYS {
        for q in sessions(key, 10) {
            for t in q.explanation.iter().flat_map(|e| e.all()) {
                if let Err(e) = crate::testmath::symbolic_powers_ok(t) {
                    panic!("{key}: {e} in {t:?}");
                }
            }
        }
    }
    for key in ["derivative_power_rule", "integral_basic", "tangent_slope"] {
        let mut checked = 0;
        for q in sessions(key, 20) {
            for given in ["1", "2", "7", "-3", "100", "1/2"] {
                if let Some(d) = diagnose(&view(key, &q), given) {
                    checked += 1;
                    for t in d.message.all() {
                        if let Err(e) = crate::testmath::symbolic_powers_ok(t) {
                            panic!("{key}: {e} in {t:?}");
                        }
                    }
                }
            }
        }
        assert!(checked > 0, "{key}");
    }
}

/// Cycle 16: `10 − ? = 5` — the working (10 − 5 = 5) and the check (10 − 5 = 5) are the same
/// equation; the messages print it once.
#[test]
fn repeated_equation_is_printed_once() {
    let d = |given: &str| {
        diagnose(
            &QuestionView {
                skill_key: "missing_number",
                expression: "10 − ? = 5",
                prompt_en: "",
                answer: "5",
                input: Input::Integer,
                lowest_terms: false,
                choices: None,
                figure: None,
                tolerance: None,
            },
            given,
        )
        .unwrap()
    };
    let off = d("6");
    assert_eq!(off.code, "off_by_one");
    for text in off.message.all() {
        assert_eq!(text.matches("10 − 5 = 5").count(), 1, "{text}");
    }
    let op = d("15");
    assert_eq!(op.code, "wrong_operation");
    for text in op.message.all() {
        assert_eq!(text.matches("10 − 5 = 5").count(), 1, "{text}");
    }
    // Different working and check are both still shown.
    let d2 = diagnose(
        &QuestionView {
            skill_key: "missing_number",
            expression: "12 − ? = 5",
            prompt_en: "",
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
            tolerance: None,
        },
        "8",
    )
    .unwrap();
    assert_eq!(d2.code, "off_by_one");
    assert!(
        d2.message.en.contains("12 − 5 = 7; 12 − 7 = 5"),
        "{}",
        d2.message.en
    );
}

/// Cycle 16: "Fix my mistakes" — which mistakes a question makes possible.
#[test]
fn possible_codes_follow_the_question() {
    let v = |expression: &'static str, answer: &'static str| QuestionView {
        skill_key: "add_within_100",
        expression,
        prompt_en: "",
        answer,
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
        tolerance: None,
    };
    let carry = possible_codes(&v("47 + 38 = ?", "85"));
    assert!(carry.contains(&"forgot_carry"), "{carry:?}");
    let no_carry = possible_codes(&v("42 + 31 = ?", "73"));
    assert!(!no_carry.contains(&"forgot_carry"), "{no_carry:?}");
    assert!(no_carry.contains(&"off_by_one"), "{no_carry:?}");
    // Choice questions: only the mistakes one of the wrong choices shows.
    let choices = vec!["85".to_string(), "75".to_string(), "86".to_string()];
    let c = possible_codes(&QuestionView {
        input: Input::Choice,
        choices: Some(&choices),
        ..v("47 + 38 = ?", "85")
    });
    assert!(
        c.contains(&"forgot_carry") && c.contains(&"off_by_one"),
        "{c:?}"
    );
    assert!(!c.contains(&"off_by_ten"), "{c:?}");
    // Unparseable → nothing claimed.
    assert!(possible_codes(&v("blob", "1")).is_empty());
}

/// World 12: the value each code claims, recomputed from the parsed data (whose answers are
/// checked independently in `generators::tests_w12`).
fn plausible_w12(q: &Question, p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::stats::{PForm, Stats as S};
    let Problem::Stats(st) = p else { return None };
    let g = crate::testmath::fval(&given.replace('-', "−"), None);
    let is = |v: f64| g.is_some_and(|g| (g - v).abs() < 1e-9);
    let fsum = |v: &[i64]| v.iter().sum::<i64>() as f64;
    let sorted = |v: &[i64]| {
        let mut s = v.to_vec();
        s.sort_unstable();
        s
    };
    let median = |s: &[i64]| {
        let k = s.len();
        if k % 2 == 1 {
            s[k / 2] as f64
        } else {
            (s[k / 2 - 1] + s[k / 2]) as f64 / 2.0
        }
    };
    let mode = |v: &[i64]| {
        let f = |x: i64| v.iter().filter(|y| **y == x).count();
        let top = v.iter().map(|x| f(*x)).max().unwrap();
        v.iter().copied().find(|x| f(*x) == top).map(|x| x as f64)
    };
    Some(match (code, st) {
        ("not_lowest_terms", _) => {
            q.lowest_terms && problem::given_value(given) == problem::given_value(&q.answer)
        }
        ("mean_wrong_count", S::Mean(v)) => {
            let k = v.len() as f64;
            is(fsum(v) / (k - 1.0)) || is(fsum(v) / (k + 1.0))
        }
        ("mean_wrong_count", S::MissingMean { known, mean }) => {
            is((*mean * known.len() as i64) as f64 - fsum(known))
        }
        ("median_not_sorted", S::Median(v)) => {
            // The middle of the list as written, and the list was not sorted.
            v != &sorted(v) && is(median(v))
        }
        ("mode_median_confused", S::Mean(v) | S::Median(v) | S::Mode(v)) => {
            let s = sorted(v);
            let mean = fsum(v) / v.len() as f64;
            match st {
                S::Mean(_) => is(median(&s)) || mode(v).is_some_and(is),
                S::Median(_) => is(mean) || mode(v).is_some_and(is),
                _ => is(median(&s)) || is(mean),
            }
        }
        ("range_is_max", S::Range(v)) => is(*v.iter().max().unwrap() as f64),
        ("range_is_max", S::Spread { sets, most }) => {
            // The set with the largest value (not the largest range).
            let best = sets
                .iter()
                .map(|(_, v)| *v.iter().max().unwrap())
                .max()
                .unwrap();
            *most
                && sets
                    .iter()
                    .any(|(n, v)| n == given && *v.iter().max().unwrap() == best)
        }
        ("wrong_operation", S::ChartSum(t)) => {
            t.len() == 2 && t[1].0 == -1 && is((t[0].1 + t[1].1) as f64)
        }
        ("wrong_operation", S::Or { a, b, total }) => {
            let t = *total as f64;
            is((*a as f64 / t) * (*b as f64 / t))
        }
        ("used_angle", S::Pie { angle, .. }) => is(*angle as f64),
        ("complement", S::Pie { angle, percent, .. }) => {
            let rest = (360 - angle) as f64 / 360.0;
            if *percent {
                is(rest * 100.0)
            } else {
                is(rest)
            }
        }
        ("part_over_part", S::Pie { angle, .. }) => is(*angle as f64 / (360 - angle) as f64),
        ("probability_as_count", S::Prob { fav, total, .. }) => *total != 360 && is(*fav as f64),
        ("part_over_part", S::Prob { fav, total, .. }) => is(*fav as f64 / (total - fav) as f64),
        ("fraction_inverted", S::Prob { fav, total, .. }) => is(*total as f64 / *fav as f64),
        ("complement", S::Prob { fav, total, form }) => {
            *form != PForm::Percent && is((total - fav) as f64 / *total as f64)
        }
        ("added_not_multiplied", S::Outcomes(parts)) => is(parts.iter().sum::<i64>() as f64),
        ("added_not_multiplied", S::Both { p1, p2 }) => {
            let f = |r: &crate::answer::Ratio| r.num as f64 / r.den as f64;
            is(f(p1) + f(p2))
        }
        ("replacement_ignored", S::Draw2 { k, total, with }) => {
            let (k, t) = (*k as f64, *total as f64);
            if *with {
                is(k * (k - 1.0) / (t * (t - 1.0)))
            } else {
                is(k * k / (t * t))
            }
        }
        _ => false,
    })
}

/// Tries for world 12: whole numbers, fractions, decimals and the choices.
fn tries_w12(q: &Question) -> Vec<String> {
    if let Some(ch) = &q.choices {
        return ch.clone();
    }
    let mut t: Vec<String> = (-40..=400).map(|k: i64| k.to_string()).collect();
    let mut dens: Vec<i64> = (2..=40).collect();
    dens.extend((7..=20).map(|n| n * n));
    dens.extend((7..=21).map(|n| n * (n - 1)));
    for d in dens {
        for k in 0..=(2 * d).min(120) {
            t.push(format!("{k}/{d}"));
        }
    }
    t.extend((0..1000).map(|k| format!("{}.{}", k / 10, k % 10)));
    t.extend((0..100).map(|k| format!("0.{k:02}")));
    t
}

#[test]
fn world_12_codes_are_reachable_and_true() {
    let expected: &[(&str, &[&str])] = &[
        (
            "mean_median_mode",
            &[
                "median_not_sorted",
                "mean_wrong_count",
                "mode_median_confused",
            ],
        ),
        ("range_spread", &["range_is_max"]),
        ("read_charts", &["wrong_operation"]),
        (
            "pie_charts",
            &["used_angle", "complement", "part_over_part"],
        ),
        (
            "probability_basic",
            &[
                "probability_as_count",
                "part_over_part",
                "fraction_inverted",
                "complement",
                "not_lowest_terms",
            ],
        ),
        (
            "combined_events",
            &[
                "added_not_multiplied",
                "replacement_ignored",
                "wrong_operation",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::stats::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 6) {
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            for g in tries_w12(&q) {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

/// Cycle 26 skills: every code's wrong answer recomputed from the problem, independently of
/// `extra::candidates`.
fn plausible_extra(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::answer::{parse_point, parse_time};
    use crate::diagnosis::extra::{Extra as X, Move};
    let Problem::Extra(x) = p else { return None };
    let g = problem::given_value(&given.replace('\u{2212}', "-"));
    let is = |num: i128, den: i128| g.is_some_and(|g| g.num * den == num * g.den);
    let time = parse_time(given);
    let at = |m: i64| time == Some(m.rem_euclid(720));
    let pt = parse_point(given);
    let right = p.answer();
    let right_pt = match &right {
        Some(problem::Ans::Text(t)) => parse_point(t),
        _ => None,
    };
    Some(match (x, code) {
        (X::Coins(v), "counted_coins") => is(v.len() as i128, 1),
        (X::MoneySum(v), "cents_not_carried") => {
            v.iter().map(|c| c % 100).sum::<i64>() >= 100
                && is((v.iter().sum::<i64>() - 100) as i128, 100)
        }
        (X::MoneySum(v), "wrong_operation") => v.len() == 2 && is((v[0] - v[1]).abs() as i128, 100),
        (X::Change { paid, price }, "wrong_operation") => is((paid + price) as i128, 100),
        (X::Change { paid, price }, "forgot_borrow") => {
            // Cents done as 100 − cents without taking the euro: euros and cents apart.
            price % 100 != 0
                && is(
                    ((paid / 100 - price / 100) * 100 + 100 - price % 100) as i128,
                    100,
                )
        }
        (X::CoinCount { total, coin }, "decimal_place") => {
            let k = (total / coin) as i128;
            is(k * 10, 1) || is(k, 10)
        }
        (X::ReadClock(m), "clock_hands_swapped") => {
            let (h, mm) = (m / 60, m % 60);
            mm % 5 == 0 && at((mm / 5) * 60 + (if h == 0 { 12 } else { h } * 5) % 60)
        }
        (X::ReadClock(m), "hour_hand_rounded") => m % 60 >= 30 && at(m + 60),
        (X::Shift { start, d, later }, "hour_not_changed") => {
            let s = if *later { 1 } else { -1 };
            let r = start + s * d;
            r.div_euclid(60) != start / 60 + s * (d / 60) && at(r - s * 60)
        }
        (X::Shift { start, d, later }, "wrong_operation") => {
            at(if *later { start - d } else { start + d })
        }
        (X::Duration { a, b }, "time_as_decimal") => {
            let dec = |m: i64| if m / 60 == 0 { 1200 } else { m / 60 * 100 } + m % 60;
            is((dec(*b) - dec(*a)) as i128, 1)
        }
        (X::HoursMinutes { h, m }, "time_as_decimal") => is((h * 100 + m) as i128, 1),
        (X::Convert { v, from, to }, c) => {
            let base = (v.num, v.den * *from as i128);
            let f = (*from.max(to) / *from.min(to)) as i128;
            let right = (v.num, v.den * *to as i128);
            let times = |k: i128| is(base.0 * k, base.1);
            let over = |k: i128| is(base.0, base.1 * k);
            let wrong = !is(right.0, right.1);
            wrong
                && match c {
                    "converted_wrong_way" => {
                        if from > to {
                            over(f)
                        } else {
                            times(f)
                        }
                    }
                    "wrong_conversion_factor" => [10, 100, 1000]
                        .iter()
                        .any(|k| *k != f && if from > to { times(*k) } else { over(*k) }),
                    "time_as_decimal" => f == 60 && (from > to && times(100) || from < to),
                    _ => false,
                }
        }
        (
            X::Mixed {
                a_shown,
                b_shown,
                add,
                ..
            },
            "unit_confusion",
        ) => {
            let s = if *add { 1 } else { -1 };
            is(
                a_shown.num * b_shown.den + s * b_shown.num * a_shown.den,
                a_shown.den * b_shown.den,
            )
        }
        (X::Next(v), c) => {
            let k = v.len();
            let (last, d) = (v[k - 1] as i128, (v[k - 1] - v[k - 2]) as i128);
            let arith = v.windows(2).all(|w| w[1] - w[0] == v[1] - v[0]);
            match c {
                "counted_by_ones" => arith && d.abs() != 1 && is(last + d.signum(), 1),
                "wrong_direction" => arith && is(last - d, 1),
                "skipped_step" => arith && is(last + 2 * d, 1),
                "geometric_as_arithmetic" => !arith && is(last + (v[1] - v[0]) as i128, 1),
                _ => false,
            }
        }
        (X::Missing(v), "wrong_direction") => {
            let h = v.iter().position(|t| t.is_none()).unwrap();
            let r = match right {
                Some(problem::Ans::Num(r)) => r.num,
                _ => return Some(false),
            };
            h > 0 && v[h - 1].is_some_and(|prev| is(2 * prev as i128 - r, 1))
        }
        (X::Nth { d, c, n }, "skipped_step") => {
            is((d * (n - 1) + c) as i128, 1) || is((d * (n + 1) + c) as i128, 1)
        }
        (X::Nth { d, c, n }, "juxtaposed_digits") => {
            *d > 0 && is(format!("{d}{n}").parse::<i128>().unwrap() + *c as i128, 1)
        }
        (X::Which { d, c, val }, "moved_without_sign_change") => {
            *c != 0 && is((val + c) as i128, *d as i128)
        }
        (X::Rule(v), "first_term_as_coefficient") => {
            let d = v[1] - v[0];
            let t = given.replace(' ', "");
            let want = crate::diagnosis::extra::rule_text(v[0], d).replace(' ', "");
            t == want
        }
        (
            X::Image {
                mv, p: (x0, y0), ..
            },
            c,
        ) => {
            let (Some(g), Some(r)) = (pt, right_pt) else {
                return Some(false);
            };
            g != r
                && match (c, mv) {
                    ("coordinates_swapped", _) => g == (r.1, r.0),
                    ("reflected_wrong_axis", Move::ReflectX) => g == (-x0, *y0),
                    ("reflected_wrong_axis", Move::ReflectY) => g == (*x0, -y0),
                    ("reflected_wrong_axis", Move::LineX(k)) => g == (*x0, 2 * k - y0),
                    ("reflected_wrong_axis", Move::LineY(k)) => g == (2 * k - x0, *y0),
                    ("translated_wrong_way", Move::Translate(a, b)) => {
                        // Some sign or the two shifts swapped, never the right one.
                        [
                            (x0 - a, y0 - b),
                            (x0 + b, y0 + a),
                            (x0 - a, y0 + b),
                            (x0 + a, y0 - b),
                        ]
                        .contains(&g)
                    }
                    ("rotated_wrong_way", Move::Cw) => g == (-y0, *x0),
                    ("rotated_wrong_way", Move::Acw) => g == (*y0, -x0),
                    _ => false,
                }
        }
        _ => false,
    })
}

/// Wrong answers to try on a cycle 26 question: its choices, or a wide net of numbers, clock
/// times or grid points around the answer.
fn tries_extra(q: &Question) -> Vec<String> {
    if let Some(ch) = &q.choices {
        return ch.clone();
    }
    match q.input {
        Input::Time => (0..720).map(crate::answer::time_str).collect(),
        Input::Point => (-12..=12)
            .flat_map(|x| (-12..=12).map(move |y| crate::answer::point_str(x, y)))
            .collect(),
        _ => {
            let a = parse_number(&q.answer).unwrap();
            let mut v: Vec<Ratio> = Vec::new();
            for j in 0..=4 {
                let p = 10i128.pow(j);
                v.push(Ratio {
                    num: a.num * p,
                    den: a.den,
                });
                v.push(Ratio {
                    num: a.num,
                    den: a.den * p,
                });
            }
            v.push(Ratio {
                num: a.num * 100,
                den: a.den * 60,
            });
            v.extend((-300..=1500).map(|i| Ratio { num: i, den: 1 }));
            // Near every whole number of the expression (2, 20, 200, 2000 → 2018).
            for tok in q.expression.replace('\u{2212}', "-").split([' ', ',']) {
                if let Ok(t) = tok.parse::<i128>() {
                    v.extend((-300..=300).map(|k| Ratio { num: t + k, den: 1 }));
                }
            }
            // Eighths and the like (8n − 6 = 186 with the sign kept: n = 180 ÷ 8).
            v.extend((1..=9).flat_map(|d| (-300..=300).map(move |k| Ratio { num: k, den: d })));
            if q.input != Input::Integer {
                // Tenths (mixed-unit sums written as plain numbers: 1.2 + 350 = 351.2).
                v.extend((-500..=6000).map(|i| Ratio { num: i, den: 10 }));
                // Euros and cents around the answer, in 5-cent steps.
                v.extend((-400..=400).map(|k| Ratio {
                    num: a.num * 20 + k * a.den,
                    den: a.den * 20,
                }));
            }
            v.into_iter()
                .filter_map(|r| Ratio::new(r.num, r.den))
                .map(|r| ds(r).replace('\u{2212}', "-"))
                .collect()
        }
    }
}

#[test]
fn cycle_26_codes_fire_on_generated_questions() {
    let expected: &[(&str, &[&str])] = &[
        (
            "money_change",
            &[
                "counted_coins",
                "cents_not_carried",
                "forgot_borrow",
                "wrong_operation",
                "decimal_place",
            ],
        ),
        (
            "time_clock",
            &[
                "clock_hands_swapped",
                "hour_hand_rounded",
                "hour_not_changed",
                "wrong_operation",
                "time_as_decimal",
            ],
        ),
        (
            "measurement_units",
            &[
                "converted_wrong_way",
                "wrong_conversion_factor",
                "time_as_decimal",
                "unit_confusion",
            ],
        ),
        (
            "sequences",
            &[
                "counted_by_ones",
                "wrong_direction",
                "skipped_step",
                "geometric_as_arithmetic",
                "juxtaposed_digits",
                "moved_without_sign_change",
                "first_term_as_coefficient",
            ],
        ),
        (
            "transformations",
            &[
                "coordinates_swapped",
                "reflected_wrong_axis",
                "translated_wrong_way",
                "rotated_wrong_way",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::extra::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 8) {
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            for g in tries_extra(&q) {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

#[test]
fn cycle_26_right_answers_in_other_forms_are_not_mistakes() {
    use Input::*;
    for (key, expr, ans, input, given) in [
        ("time_clock", "3:40 + 25 min = ?", "4:05", Time, "16:05"),
        ("time_clock", "3:40 + 25 min = ?", "4:05", Time, "04:05"),
        (
            "transformations",
            "A(2, 3) → A′ = ?",
            "(3, -2)",
            Point,
            "(3,−2)",
        ),
    ] {
        let p = "Rotate A 90° clockwise about the origin. What are the coordinates of A′?";
        assert!(
            case(key, expr, p, ans, input, false, given).is_none(),
            "{given}"
        );
    }
    let c = code(
        "time_clock",
        "3:40 + 25 min = ?",
        "",
        "4:05",
        Input::Time,
        "3:05",
    );
    assert_eq!(c, Some("hour_not_changed"));
    let c = code(
        "transformations",
        "A(2, 3) → A′ = ?",
        "Rotate A 90° clockwise about the origin. What are the coordinates of A′?",
        "(3, -2)",
        Input::Point,
        "(-3, 2)",
    );
    assert_eq!(c, Some("rotated_wrong_way"));
}

// ------------------------------------------------------------------ world 13 (cycle 27)

/// Truth check of a World 13 diagnosis: the given answer really is what the named mistake
/// produces, computed from the question's numbers here (not with the heuristics' code).
fn plausible_coords(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::answer::parse_point;
    use crate::diagnosis::coords::Coord as C;
    use crate::testmath::fval;
    let Problem::Coords(c) = p else { return None };
    let g = problem::given_value(&given.replace('\u{2212}', "-"));
    let is = |num: i128, den: i128| g.is_some_and(|g| g.num * den == num * g.den);
    let pt = parse_point(given);
    let at = |x: i64, y: i64| pt == Some((x, y));
    // `y = …` as (slope, intercept), evaluated at x = 0 and 1.
    let line = |t: &str| -> Option<(f64, f64)> {
        let r = t.strip_prefix("y = ")?;
        let b = fval(r, Some(0.0))?;
        Some((fval(r, Some(1.0))? - b, b))
    };
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // The circle equation holds at (x, y) with right side k.
    let circle_at = |x: i64, y: i64, k: i64| -> bool {
        let Some((lhs, rhs)) = given.split_once(" = ") else {
            return false;
        };
        let sub = lhs
            .replace('x', &format!("({x})"))
            .replace('y', &format!("({y})"));
        fval(&sub.replace('-', "\u{2212}"), None).is_some_and(|v| close(v, 0.0))
            && rhs.trim().parse::<i64>() == Ok(k)
    };
    let sq = |a: (i64, i64), b: (i64, i64)| (b.0 - a.0).pow(2) + (b.1 - a.1).pow(2);
    Some(match (c, code) {
        (C::Dist { a, b } | C::ExactRoot { a, b }, "added_legs")
        | (C::RadiusPoint { c: a, p: b }, "added_legs") => {
            is(((b.0 - a.0).abs() + (b.1 - a.1).abs()) as i128, 1)
        }
        (C::Length { u }, "added_legs") => is((u.0.abs() + u.1.abs()) as i128, 1),
        (C::Dist { a, b } | C::ExactRoot { a, b }, "forgot_square_root")
        | (C::RadiusPoint { c: a, p: b }, "forgot_square_root") => is(sq(*a, *b) as i128, 1),
        (C::Length { u }, "forgot_square_root") => is(sq((0, 0), *u) as i128, 1),
        (C::Mid { a, b }, "midpoint_not_halved") => at(a.0 + b.0, a.1 + b.1),
        (C::Mid { a, b }, "midpoint_half_difference") => {
            at((b.0 - a.0) / 2, (b.1 - a.1) / 2) || at((a.0 - b.0) / 2, (a.1 - b.1) / 2)
        }
        (C::Mid { a, b }, "coordinates_swapped") => at((a.1 + b.1) / 2, (a.0 + b.0) / 2),
        (C::End { a, m }, "endpoint_as_midpoint") => {
            at(m.0, m.1) || pt.is_some_and(|q| 2 * q.0 == a.0 + m.0 && 2 * q.1 == a.1 + m.1)
        }
        (C::End { a, m }, "endpoint_half_step") => {
            pt.is_some_and(|q| 2 * (q.0 - m.0) == m.0 - a.0 && 2 * (q.1 - m.1) == m.1 - a.1)
        }
        (C::End { a, m }, "coordinates_swapped") => at(2 * m.1 - a.1, 2 * m.0 - a.0),
        (C::Slope { a, b }, "rise_run_swapped") => is((b.0 - a.0) as i128, (b.1 - a.1) as i128),
        (C::Slope { a, b }, "wrong_sign") => is((a.1 - b.1) as i128, (b.0 - a.0) as i128),
        (C::Intercept { m, p, line: l }, "intercept_sign_error" | "slope_intercept_confused") => {
            let mf = m.num as f64 / m.den as f64;
            let right_b = p.1 as f64 - mf * p.0 as f64;
            let wrong_b = p.1 as f64 + mf * p.0 as f64;
            match (*l, code) {
                (true, "intercept_sign_error") => {
                    line(given).is_some_and(|(s, b)| close(s, mf) && close(b, wrong_b))
                }
                (true, _) => line(given).is_some_and(|(s, b)| close(s, right_b) && close(b, mf)),
                (false, "intercept_sign_error") => {
                    g.is_some_and(|g| close(g.num as f64 / g.den as f64, wrong_b))
                }
                (false, _) => is(m.num, m.den),
            }
        }
        (C::Parallel { m }, "parallel_perpendicular_confused") => is(-1, *m as i128),
        (C::Perpendicular { m }, "perpendicular_not_reciprocal") => is(-(*m as i128), 1),
        (C::Perpendicular { m }, "perpendicular_not_negated") => is(1, *m as i128),
        (C::Perpendicular { m }, "parallel_perpendicular_confused") => is(*m as i128, 1),
        (C::Centre { a, b }, "centre_sign_flipped") => at(-a, -b),
        (C::Centre { a, b }, "coordinates_swapped") => at(*b, *a),
        (C::Radius { k }, "radius_squared") => is(*k as i128, 1),
        (C::CircleEq { a, b, r }, "centre_sign_flipped") => circle_at(-a, -b, r * r),
        (C::Combo { ka, kb, u, v }, "vector_reversed") => {
            at(-(ka * u.0 + kb * v.0), -(ka * u.1 + kb * v.1))
        }
        (C::Combo { ka, kb, u, v }, "coordinates_swapped") => {
            at(ka * u.1 + kb * v.1, ka * u.0 + kb * v.0)
        }
        (C::Ab { a, b }, "vector_reversed") => at(a.0 - b.0, a.1 - b.1),
        (C::Ab { a, b }, "coordinates_swapped") => at(b.1 - a.1, b.0 - a.0),
        (C::FindV { u, w }, "vector_reversed") => at(u.0 - w.0, u.1 - w.1),
        (C::Dot { u, v }, "dot_cross_multiplied") => is((u.0 * v.1 + u.1 * v.0) as i128, 1),
        // u.0·k + u.1·c = 0 → k = −u.1·c / u.0; the sign error gives +u.1·c / u.0.
        (C::PerpK { u, c }, "wrong_sign") => is((u.1 * c) as i128, u.0 as i128),
        _ => return Some(false),
    })
}

#[test]
fn cycle_27_codes_fire_on_generated_questions() {
    let expected: &[(&str, &[&str])] = &[
        (
            "distance_midpoint",
            &[
                "added_legs",
                "forgot_square_root",
                "midpoint_not_halved",
                "midpoint_half_difference",
                "endpoint_as_midpoint",
                "endpoint_half_step",
                "coordinates_swapped",
            ],
        ),
        (
            "line_equations",
            &[
                "rise_run_swapped",
                "wrong_sign",
                "intercept_sign_error",
                "slope_intercept_confused",
                "perpendicular_not_reciprocal",
                "perpendicular_not_negated",
                "parallel_perpendicular_confused",
            ],
        ),
        (
            "circles_plane",
            &["centre_sign_flipped", "radius_squared", "added_legs"],
        ),
        ("vectors_basic", &["vector_reversed", "coordinates_swapped"]),
        (
            "vector_length_dot",
            &[
                "added_legs",
                "forgot_square_root",
                "dot_cross_multiplied",
                "wrong_sign",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::coords::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 10) {
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            for g in tries_extra(&q) {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

#[test]
fn cycle_27_right_answers_in_other_forms_are_not_mistakes() {
    use Input::*;
    for (key, expr, prompt, ans, input, given) in [
        (
            "distance_midpoint",
            "A(2, 3), B(6, −1) → M = ?",
            "Find the midpoint M of AB.",
            "(4, 1)",
            Point,
            "(4,1)",
        ),
        (
            "line_equations",
            "A(1, 2), B(5, 4) → m = ?",
            "Find the slope of the line AB.",
            "1/2",
            Fraction,
            "2/4",
        ),
        (
            "line_equations",
            "A(1, 2), B(5, 4) → m = ?",
            "Find the slope of the line AB.",
            "1/2",
            Fraction,
            "0.5",
        ),
        (
            "vectors_basic",
            "u = (3, −1), v = (2, 4) → u + v = ?",
            "Work out the vector u + v.",
            "(5, 3)",
            Point,
            "(5 , 3)",
        ),
    ] {
        assert!(
            case(key, expr, prompt, ans, input, false, given).is_none(),
            "{key}: {given}"
        );
    }
}

#[test]
fn coords_diagnoses_bracket_negatives_and_catch_endpoint_slips() {
    let (mut perp, mut as_m, mut half) = (0, 0, 0);
    for key in ["vector_length_dot", "distance_midpoint"] {
        for q in sessions(key, 10) {
            let v = view(key, &q);
            for g in tries_extra(&q) {
                let Some(d) = diagnose(&v, &g) else { continue };
                for t in [&d.message.en, &d.message.es, &d.message.ca, &d.message.gl] {
                    for op in ["+ \u{2212}", "\u{2212} \u{2212}", "\u{d7} \u{2212}"] {
                        assert!(!t.contains(op), "{key}: {t}");
                    }
                }
                perp += (d.code == "wrong_sign" && d.message.en.contains("k + ")) as i32;
                if key == "distance_midpoint"
                    && q.expression.ends_with("B = ?")
                    && q.expression.contains("M(")
                {
                    let m = crate::generators::world13::point_in(&q.expression, "M");
                    if d.code == "endpoint_as_midpoint" && g == crate::answer::point_str(m.0, m.1) {
                        as_m += 1;
                    }
                    half += (d.code == "endpoint_half_step") as i32;
                }
            }
        }
    }
    assert!(perp > 0 && as_m > 0 && half > 0, "{perp} {as_m} {half}");
}

// ------------------------------------------------------------------ world 14 (cycle 28)

/// Truth check of a World 14 diagnosis: the given answer really is what the named mistake
/// produces, recomputed here in floating point from the question's numbers.
fn plausible_explog(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::explog::{ExpLog as E, LogKind};
    use crate::testmath::fval;
    let Problem::ExpLog(c) = p else { return None };
    let g =
        problem::given_value(&given.replace('\u{2212}', "-")).map(|r| r.num as f64 / r.den as f64);
    let is = |v: f64| g.is_some_and(|g| (g - v).abs() < 1e-9 * v.abs().max(1.0));
    let fv = |r: crate::answer::Ratio| r.num as f64 / r.den as f64;
    let text = given.trim();
    Some(match (c, code) {
        (E::Product { m, n }, "exponents_multiplied") => is((m * n) as f64),
        (E::Combo { m, n, k }, "exponents_multiplied") => is((m * n * k) as f64),
        (E::Quotient { m, n }, "exponents_divided") => is(*m as f64 / *n as f64),
        (E::Power { m, n }, "power_exponents_added") => is((m + n) as f64),
        (E::Combo { m, n, k }, "power_exponents_added") => is((m + n + k) as f64),
        (E::Value { base, e }, "negative_exponent_negated") => {
            fv(*e) < 0.0 && is(-fv(*base).powf(-fv(*e)))
        }
        (E::Value { base, e }, "fraction_inverted") => fv(*e) < 0.0 && is(fv(*base).powf(-fv(*e))),
        (E::Value { base, e }, "multiplied_base_exponent") => is(fv(*base) * fv(*e)),
        (
            E::Log {
                b,
                x,
                kind: LogKind::Plain,
            },
            "log_as_quotient",
        ) => is(fv(*x) / *b as f64),
        (
            E::Log {
                b,
                x,
                kind: LogKind::Plain,
            },
            "log_base_argument_swapped",
        ) => is((*b as f64).ln() / fv(*x).ln()),
        (
            E::Log {
                b,
                x,
                kind: LogKind::Plain,
            },
            "wrong_sign",
        ) => fv(*x) < 1.0 && is(-(fv(*x).ln() / (*b as f64).ln())),
        (E::ProductArg { x, y }, "log_product_added") => is((x + y) as f64),
        (E::QuotientArg { x, y }, "log_quotient_subtracted") => is((x - y) as f64),
        (E::ChangeBase { b, c }, "log_base_argument_swapped") => {
            fval(text, None).is_some_and(|v| (v - (*b as f64).ln() / (*c as f64).ln()).abs() < 1e-9)
        }
        (E::ChangeBase { b, c }, "log_as_quotient") => {
            fval(text, None).is_some_and(|v| (v - *c as f64 / *b as f64).abs() < 1e-9)
        }
        (E::ExpEq { b, s: 0, c }, "exponent_equation_divided") => is(fv(*c) / *b as f64),
        (E::ExpEqChoice { b, c }, "exponent_equation_divided") => is(*c as f64 / *b as f64),
        (E::ExpEqChoice { b, c }, "log_base_argument_swapped") => {
            fval(text, None).is_some_and(|v| (v - (*b as f64).ln() / (*c as f64).ln()).abs() < 1e-9)
        }
        (E::Time { a, f, target }, "exponent_equation_divided") => {
            is(*target as f64 / *a as f64 / fv(*f))
        }
        // b = g^i, c = g^j: the answer j/i given as j (i > 1).
        (E::ExpEq { b, s: 0, c }, "base_not_rewritten") => g.is_some_and(|j| {
            (2..=*b).any(|base| {
                let i = (*b as f64).ln() / (base as f64).ln();
                (i - i.round()).abs() < 1e-9
                    && i.round() > 1.0
                    && ((base as f64).powf(j) - fv(*c)).abs() < 1e-9
            })
        }),
        (E::ExpEq { b, s, c }, "moved_without_sign_change") => {
            is(fv(*c).ln() / (*b as f64).ln() + *s as f64)
        }
        (E::ExpEq { b, s, c }, "wrong_sign") => {
            let x = fv(*c).ln() / (*b as f64).ln() - *s as f64;
            x.abs() > 1e-9 && is(-x)
        }
        (E::ExpEq { b, s: 0, c }, "fraction_inverted") => {
            let x = fv(*c).ln() / (*b as f64).ln();
            (x - x.round()).abs() > 1e-9 && is(1.0 / x)
        }
        (E::LogEq { b, s, k }, "log_equation_multiplied") => is((b * k - s) as f64),
        (E::LogEq { b, s, k }, "moved_without_sign_change") => {
            is((*b as f64).powi(*k as i32) + *s as f64)
        }
        (E::Growth { a, f, t, .. }, "linear_instead_of_exponential") => {
            is(*a as f64 * fv(*f) * *t as f64)
        }
        (E::Growth { a, f, t, .. }, "simple_instead_of_compound") => {
            is(*a as f64 * (1.0 + *t as f64 * (fv(*f) - 1.0)))
        }
        (E::Rate { f }, "factor_as_rate") => is(100.0 * fv(*f)),
        (E::Arith { a, d, n }, "sum_not_halved") => is((n * (2 * a + (n - 1) * d)) as f64),
        (E::Written { a, d, l }, "sum_not_halved") => is((((l - a) / d + 1) * (a + l)) as f64),
        (E::Written { a, d, l }, "terms_miscounted") => is((((l - a) / d) * (a + l)) as f64 / 2.0),
        (E::Arith { a, d, n }, "nth_term_as_sum") => is((a + (n - 1) * d) as f64),
        (E::Geo { a, r, n }, "nth_term_as_sum") => is((a * r.pow(*n as u32 - 1)) as f64),
        (E::Infinite { a, r }, "infinite_sum_plus_r") => is(*a as f64 / (1.0 + fv(*r))),
        _ => return Some(false),
    })
}

#[test]
fn cycle_28_codes_fire_on_generated_questions() {
    let expected: &[(&str, &[&str])] = &[
        (
            "powers_exponent_rules",
            &[
                "exponents_multiplied",
                "exponents_divided",
                "power_exponents_added",
                "negative_exponent_negated",
                "fraction_inverted",
                "multiplied_base_exponent",
            ],
        ),
        (
            "log_basics",
            &[
                "log_as_quotient",
                "log_base_argument_swapped",
                "wrong_sign",
                "log_product_added",
                "log_quotient_subtracted",
            ],
        ),
        (
            "exponential_equations",
            &[
                "exponent_equation_divided",
                "base_not_rewritten",
                "log_equation_multiplied",
                "moved_without_sign_change",
                "log_base_argument_swapped",
                "wrong_sign",
                "fraction_inverted",
            ],
        ),
        (
            "growth_decay",
            &[
                "linear_instead_of_exponential",
                "simple_instead_of_compound",
                "factor_as_rate",
                "exponent_equation_divided",
            ],
        ),
        (
            "series_sums",
            &[
                "sum_not_halved",
                "nth_term_as_sum",
                "terms_miscounted",
                "infinite_sum_plus_r",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::explog::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 12) {
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            for g in tries_extra(&q) {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    for t in d.message.all() {
                        assert!(!t.contains('\''), "{t}");
                        for op in [
                            "+ \u{2212}",
                            "\u{2212} \u{2212}",
                            "\u{d7} \u{2212}",
                            "\u{f7} \u{2212}",
                        ] {
                            assert!(!t.contains(op), "{key}: {t}");
                        }
                        assert!(!t.contains("{}"), "{t}");
                    }
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

#[test]
fn cycle_28_right_answers_in_other_forms_are_not_mistakes() {
    use Input::*;
    for (key, expr, prompt, ans, input, given) in [
        (
            "exponential_equations",
            "4^x = 8 → x = ?",
            "Solve the equation for x.",
            "3/2",
            Fraction,
            "6/4",
        ),
        (
            "exponential_equations",
            "4^x = 8 → x = ?",
            "Solve the equation for x.",
            "3/2",
            Fraction,
            "1.5",
        ),
        (
            "log_basics",
            "log₉ 3 = ?",
            "Work out the logarithm.",
            "1/2",
            Fraction,
            "0.5",
        ),
        (
            "series_sums",
            "9, −3, 1, … → S(∞) = ?",
            "Find the sum to infinity.",
            "27/4",
            Fraction,
            "6.75",
        ),
    ] {
        assert!(
            case(key, expr, prompt, ans, input, false, given).is_none(),
            "{key}: {given}"
        );
    }
    // A constructed mistake of each family.
    let d = case(
        "log_basics",
        "log₂ 4 + log₂ 8 = log₂ ?",
        "",
        "32",
        Integer,
        false,
        "12",
    )
    .unwrap();
    assert_eq!(d.code, "log_product_added");
    let d = case(
        "powers_exponent_rules",
        "2^3 × 2^4 = 2^?",
        "",
        "7",
        Integer,
        false,
        "12",
    )
    .unwrap();
    assert_eq!(d.code, "exponents_multiplied");
    let d = case(
        "series_sums",
        "3, 7, 11, … → S(10) = ?",
        "",
        "210",
        Integer,
        false,
        "420",
    )
    .unwrap();
    assert_eq!(d.code, "sum_not_halved");
    assert!(d.message.en.contains("210"), "{}", d.message.en);
}

#[test]
fn cycle_28_exponential_equation_sign_and_fraction_mistakes() {
    use Input::*;
    let code = |expr: &str, ans: &str, given: &str| {
        case(
            "exponential_equations",
            expr,
            "Solve the equation for x.",
            ans,
            Fraction,
            false,
            given,
        )
        .map(|d| d.code)
    };
    assert_eq!(code("8^x = 32 → x = ?", "5/3", "-5/3"), Some("wrong_sign"));
    assert_eq!(
        code("8^x = 1/32 → x = ?", "-5/3", "5/3"),
        Some("wrong_sign")
    );
    assert_eq!(
        code("4^x = 8 → x = ?", "3/2", "2/3"),
        Some("fraction_inverted")
    );
    assert_eq!(code("4^x = 8 → x = ?", "3/2", "3/2"), None);
    let _ = Integer;
}

#[test]
fn cycle_28_explanations_use_equals_for_exact_values_and_read_naturally() {
    use Input::*;
    let d = case(
        "growth_decay",
        "N(t) = 150 × 3^t → N(2) = ?",
        "Find N(2).",
        "1350",
        Integer,
        false,
        "900",
    )
    .unwrap();
    assert_eq!(d.code, "linear_instead_of_exponential");
    for t in d.message.all() {
        assert!(t.contains("= 1350") && !t.contains('≈'), "{t}");
    }
    for (expr, ans, given) in [
        ("10^(−2) = ?", "1/100", "100"),
        ("(2/3)^(−2) = ?", "9/4", "4/9"),
    ] {
        let d = case(
            "powers_exponent_rules",
            expr,
            "Work out the value.",
            ans,
            Fraction,
            false,
            given,
        )
        .unwrap();
        assert_eq!(d.code, "fraction_inverted", "{expr}");
        for t in d.message.all() {
            assert!(!t.contains("is the power with"), "{t}");
            assert!(!t.contains("es la potencia con"), "{t}");
        }
        assert!(d.message.en.contains("With the positive exponent"));
    }
}

// ------------------------------------------------------------------ cycle 29 (world 15)

/// Every world 15 diagnosis claims a concrete wrong method; check numerically that the given
/// answer is what that method gives (floats, independent of the candidate code).
fn plausible_advcalc(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::advcalc::AdvCalc as A;
    use crate::diagnosis::poly::Poly;
    use crate::testmath::fval;
    let Problem::AdvCalc(c) = p else { return None };
    let fv = |r: Ratio| r.num as f64 / r.den as f64;
    let pf = |p: &Poly, x: f64| p.0.iter().rev().fold(0.0, |acc, c| acc * x + fv(*c));
    let dp = |p: &Poly, x: f64| pf(&p.deriv(), x);
    let g =
        problem::given_value(&given.replace('\u{2212}', "-")).map(|r| r.num as f64 / r.den as f64);
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9 * a.abs().max(b.abs()).max(1.0);
    let is = |v: f64| g.is_some_and(|g| near(g, v));
    let text = given
        .trim()
        .strip_prefix("y = ")
        .unwrap_or(given.trim())
        .to_string();
    // The given text is this function of x (at several points where both are defined).
    let same = |f: &dyn Fn(f64) -> f64| {
        let mut n = 0;
        for x in [-2.3, -1.1, -0.4, 0.3, 0.9, 1.7, 2.6, 3.4, 4.2, 5.1, 6.3] {
            let want = f(x);
            if !want.is_finite() {
                continue;
            }
            match fval(&text, Some(x)) {
                Some(v) if v.is_finite() && near(v, want) => n += 1,
                _ => return false,
            }
        }
        n >= 3
    };
    let area_int = |f: &dyn Fn(f64) -> f64, a: f64, b: f64| {
        let n = 20_000;
        let h = (b - a) / n as f64;
        (0..n).map(|i| f(a + (i as f64 + 0.5) * h)).sum::<f64>() * h
    };
    // ∫ |f| split at sign changes.
    let abs_int = |f: &dyn Fn(f64) -> f64, a: f64, b: f64| {
        let mut cuts = vec![a];
        let n = 2000;
        for i in 1..n {
            let (x0, x1) = (
                a + (b - a) * (i - 1) as f64 / n as f64,
                a + (b - a) * i as f64 / n as f64,
            );
            if f(x0) * f(x1) < 0.0 || (f(x1) == 0.0 && i < n) {
                cuts.push(x1);
            }
        }
        cuts.push(b);
        cuts.windows(2)
            .map(|w| area_int(f, w[0], w[1]).abs())
            .sum::<f64>()
    };
    let close = |a: f64, b: f64| (a - b).abs() < 1e-6 * a.abs().max(b.abs()).max(1.0);
    let isf = |v: f64| g.is_some_and(|g| close(g, v));
    Some(match (c, code) {
        (A::ProdVal { u, v, a }, _) => {
            let a = *a as f64;
            let (ua, va, dua, dva) = (pf(u, a), pf(v, a), dp(u, a), dp(v, a));
            match code {
                "derivatives_multiplied" => is(dua * dva),
                "product_rule_subtracted" => is(dua * va - ua * dva),
                "product_rule_term_missing" => is(dua * va) || is(ua * dva),
                "function_not_derivative" => is(ua * va),
                _ => false,
            }
        }
        (A::QuotVal { u, v, a }, _) => {
            let a = *a as f64;
            let (ua, va, dua, dva) = (pf(u, a), pf(v, a), dp(u, a), dp(v, a));
            let top = dua * va - ua * dva;
            match code {
                "quotient_numerator_reversed" => is(-top / (va * va)),
                "quotient_numerator_added" => is((dua * va + ua * dva) / (va * va)),
                "denominator_not_squared" => is(top / va) || is(-top / va),
                "derivatives_divided" => is(dua / dva),
                "function_not_derivative" => is(ua / va),
                _ => false,
            }
        }
        (A::ProdExpr { u, v }, _) => match code {
            "derivatives_multiplied" => same(&|x| dp(u, x) * dp(v, x)),
            "product_rule_subtracted" => same(&|x| dp(u, x) * pf(v, x) - pf(u, x) * dp(v, x)),
            "product_rule_term_missing" => {
                same(&|x| dp(u, x) * pf(v, x)) || same(&|x| pf(u, x) * dp(v, x))
            }
            "function_not_derivative" => same(&|x| pf(u, x) * pf(v, x)),
            _ => false,
        },
        (A::QuotExpr { u, v }, _) => {
            let top = |x: f64| dp(u, x) * pf(v, x) - pf(u, x) * dp(v, x);
            match code {
                "quotient_numerator_reversed" => same(&|x| -top(x) / pf(v, x).powi(2)),
                "denominator_not_squared" => same(&|x| top(x) / pf(v, x)),
                "derivatives_divided" => same(&|x| dp(u, x) / dp(v, x)),
                _ => false,
            }
        }
        (A::PowVal { inner, k, a }, _) => {
            let (i, di, k) = (pf(inner, *a as f64), dp(inner, *a as f64), *k as i32);
            match code {
                "chain_inner_missing" => is(k as f64 * i.powi(k - 1)),
                "exponent_not_reduced" => is(k as f64 * di * i.powi(k)),
                "forgot_power_factor" => is(di * i.powi(k - 1)),
                "function_not_derivative" => is(i.powi(k)),
                _ => false,
            }
        }
        (A::RootVal { inner, a }, _) => {
            let (i, di) = (pf(inner, *a as f64), dp(inner, *a as f64));
            match code {
                "root_half_missing" => is(di / i.sqrt()),
                "root_derived_like_log" => is(di / i),
                "chain_inner_missing" => is(1.0 / (2.0 * i.sqrt())),
                "function_not_derivative" => is(i.sqrt()),
                "fraction_inverted" => is(2.0 * i.sqrt() / di),
                _ => false,
            }
        }
        (A::PowExpr { inner, k }, _) => {
            let k = *k as i32;
            match code {
                "chain_inner_missing" => same(&|x| k as f64 * pf(inner, x).powi(k - 1)),
                "exponent_not_reduced" => same(&|x| k as f64 * dp(inner, x) * pf(inner, x).powi(k)),
                "forgot_power_factor" => same(&|x| dp(inner, x) * pf(inner, x).powi(k - 1)),
                _ => false,
            }
        }
        (A::ExpExpr { k }, _) => {
            let k = *k as f64;
            match code {
                "chain_inner_missing" => same(&|x| (k * x).exp()),
                "integrated_instead" => same(&|x| (k * x).exp() / k),
                "power_rule_on_exponential" => same(&|x| k * (k * x - 1.0).exp()),
                _ => false,
            }
        }
        (A::LnExpr { inner }, _) => match code {
            "chain_inner_missing" => same(&|x| 1.0 / pf(inner, x)),
            "fraction_inverted" => same(&|x| pf(inner, x) / dp(inner, x)),
            _ => false,
        },
        (
            A::Opt {
                f,
                hi2,
                max,
                ask_x,
                wall,
                ..
            },
            _,
        ) => {
            let hi = hi2.map(|h| h as f64 / 2.0).unwrap_or(500.0);
            // Stationary points by sign changes of f′ on a grid, on a wide window.
            let mut st: Vec<f64> = Vec::new();
            let mut prev = dp(f, -50.0);
            for i in 1..=60_000 {
                let x = -50.0 + i as f64 * 0.01;
                let v = dp(f, x);
                if prev == 0.0 || prev * v < 0.0 || v == 0.0 {
                    st.push(x.round());
                }
                prev = v;
            }
            st.dedup();
            let inside = |x: f64| x > 0.0 && x < hi;
            let best = st
                .iter()
                .copied()
                .filter(|x| inside(*x))
                .filter(|x| (pf(&f.deriv().deriv(), *x) < 0.0) == *max)
                .collect::<Vec<_>>();
            let [best] = best[..] else { return Some(false) };
            match code {
                "optimum_x_value_confused" => {
                    if *ask_x {
                        is(pf(f, best))
                    } else {
                        is(best)
                    }
                }
                "wall_side_fenced" => {
                    // A(x) = Lx − 2x^2: a square of side L/4.
                    let l = fv(f.coef(1));
                    *wall && !*ask_x && is((l / 4.0).powi(2))
                }
                "infeasible_root" => *ask_x && st.iter().any(|x| !inside(*x) && is(*x)),
                "max_min_swapped" => st.iter().any(|x| {
                    inside(*x) && *x != best && if *ask_x { is(*x) } else { is(pf(f, *x)) }
                }),
                _ => false,
            }
        }
        (A::Area { f, a, b }, _) => {
            let (a, b) = (*a as f64, *b as f64);
            let ff = |x: f64| pf(f, x);
            let area = abs_int(&ff, a, b);
            let net = area_int(&ff, a, b);
            let anti = f.antideriv().unwrap();
            let samples: Vec<f64> = (1..1000)
                .map(|i| ff(a + (b - a) * i as f64 / 1000.0))
                .collect();
            let crosses = samples.iter().any(|v| *v > 1e-9) && samples.iter().any(|v| *v < -1e-9);
            match code {
                "negative_area" => isf(-area),
                "signed_area_net" => crosses && (isf(net) || isf(net.abs())),
                "forgot_lower_limit" => isf(pf(&anti, b)) || isf(pf(&anti, b).abs()),
                "antiderivative_not_divided" => {
                    let nd =
                        f.0.iter()
                            .enumerate()
                            .map(|(k, c)| fv(*c) * (b.powi(k as i32 + 1) - a.powi(k as i32 + 1)))
                            .sum::<f64>();
                    isf(nd) || isf(nd.abs())
                }
                "differentiated_instead" => isf(dp(f, b) - dp(f, a)),
                _ => false,
            }
        }
        (A::Between { f, g: g2 }, _) => {
            let h = |x: f64| pf(f, x) - pf(g2, x);
            let mut xs = Vec::new();
            for i in 0..4000 {
                let (x0, x1) = (-20.0 + i as f64 * 0.01, -20.0 + (i + 1) as f64 * 0.01);
                if h(x0) == 0.0 || h(x0) * h(x1) < 0.0 {
                    xs.push(x0.round());
                }
            }
            xs.dedup();
            let [r, s] = xs[..] else { return Some(false) };
            let area = area_int(&h, r, s).abs();
            match code {
                "negative_area" => isf(-area),
                "only_one_curve" => [f, g2].iter().any(|p| {
                    let pp = |x: f64| pf(p, x);
                    isf(area_int(&pp, r, s))
                        || isf(area_int(&pp, r, s).abs())
                        || isf(abs_int(&pp, r, s))
                }),
                _ => false,
            }
        }
        (A::DeVal { p, x0, y0, b }, _) => {
            let (x0f, y0f, bf) = (*x0 as f64, *y0 as f64, *b as f64);
            let anti = p.antideriv().unwrap();
            let fb = pf(&anti, bf);
            match code {
                "constant_of_integration_missing" => isf(fb),
                "initial_value_as_constant" => *x0 != 0 && isf(fb + y0f),
                "antiderivative_not_divided" => {
                    let g1 = |x: f64| {
                        p.0.iter()
                            .enumerate()
                            .map(|(k, c)| fv(*c) * x.powi(k as i32 + 1))
                            .sum::<f64>()
                    };
                    isf(g1(bf) - g1(x0f) + y0f)
                }
                "differentiated_instead" => isf(dp(p, bf) - dp(p, x0f) + y0f),
                _ => false,
            }
        }
        (A::DeExp { k, a }, _) => {
            let (k, a) = (*k as f64, *a as f64);
            match code {
                "exponent_coefficient_swapped" => same(&|x| k * (a * x).exp()),
                "linear_instead_of_exponential" => same(&|x| a + k * x),
                _ => false,
            }
        }
        (A::DePoly { p }, _) => match code {
            "antiderivative_not_divided" => same(&|x| {
                p.0.iter()
                    .enumerate()
                    .map(|(k, c)| fv(*c) * x.powi(k as i32 + 1))
                    .sum::<f64>()
            }),
            "differentiated_instead" => same(&|x| dp(p, x)),
            _ => false,
        },
    })
}

#[test]
fn cycle_29_codes_fire_on_generated_questions() {
    let expected: &[(&str, &[&str])] = &[
        (
            "product_quotient_rule",
            &[
                "derivatives_multiplied",
                "product_rule_term_missing",
                "function_not_derivative",
                "product_rule_subtracted",
                "quotient_numerator_reversed",
                "quotient_numerator_added",
                "denominator_not_squared",
                "derivatives_divided",
            ],
        ),
        (
            "chain_rule",
            &[
                "chain_inner_missing",
                "exponent_not_reduced",
                "forgot_power_factor",
                "function_not_derivative",
                "root_half_missing",
                "root_derived_like_log",
                "fraction_inverted",
                "integrated_instead",
                "power_rule_on_exponential",
            ],
        ),
        (
            "optimisation",
            &[
                "optimum_x_value_confused",
                "wall_side_fenced",
                "infeasible_root",
                "max_min_swapped",
            ],
        ),
        (
            "area_under_curve",
            &[
                "negative_area",
                "signed_area_net",
                "forgot_lower_limit",
                "antiderivative_not_divided",
                "differentiated_instead",
                "only_one_curve",
            ],
        ),
        (
            "differential_equations_intro",
            &[
                "constant_of_integration_missing",
                "initial_value_as_constant",
                "antiderivative_not_divided",
                "differentiated_instead",
                "exponent_coefficient_swapped",
                "linear_instead_of_exponential",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::advcalc::KEYS.len());
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 16) {
            if q.input.is_interactive() {
                continue;
            }
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            let mut tries = tries_extra(&q);
            if q.choices.is_none() {
                for d in 2..=10 {
                    for n in -40..=40 {
                        tries.push(format!("{n}/{d}"));
                    }
                }
            }
            for g in tries {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    for t in d.message.all() {
                        assert!(!t.contains('\''), "{t}");
                        for op in [
                            "+ \u{2212}",
                            "\u{2212} \u{2212}",
                            "\u{d7} \u{2212}",
                            "\u{f7} \u{2212}",
                        ] {
                            assert!(!t.contains(op), "{key}: {t}");
                        }
                        assert!(!t.contains("{}"), "{t}");
                    }
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
    }
}

#[test]
fn cycle_29_constructed_cases() {
    let pq = "product_quotient_rule";
    let ch = "chain_rule";
    let ar = "area_under_curve";
    let de = "differential_equations_intro";
    let op = "optimisation";
    let big = "A farmer fences a rectangular field against a long wall with 60 m of fence. What is the largest possible area, in m²?";
    for (key, expr, prompt, ans, input, given, code) in [
        (
            pq,
            "f(x) = (2x + 1)(x − 3) → f′(2) = ?",
            "",
            "3",
            Input::Fraction,
            "2",
            "derivatives_multiplied",
        ),
        (
            pq,
            "f(x) = (2x + 1)(x − 3) → f′(2) = ?",
            "",
            "3",
            Input::Fraction,
            "-5",
            "function_not_derivative",
        ),
        (
            pq,
            "f(x) = (2x + 1)/(x − 3) → f′(4) = ?",
            "",
            "-7",
            Input::Fraction,
            "7",
            "quotient_numerator_reversed",
        ),
        (
            ch,
            "f(x) = (3x + 1)^4 → f′(0) = ?",
            "",
            "12",
            Input::Fraction,
            "4",
            "chain_inner_missing",
        ),
        (
            ch,
            "f(x) = √(2x + 1) → f′(4) = ?",
            "",
            "1/3",
            Input::Fraction,
            "2/3",
            "root_half_missing",
        ),
        (
            ar,
            "y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?",
            "",
            "23/3",
            Input::Fraction,
            "-3",
            "signed_area_net",
        ),
        (
            ar,
            "y = x^2 − 4x, 0 ≤ x ≤ 4 → A = ?",
            "",
            "32/3",
            Input::Fraction,
            "-32/3",
            "negative_area",
        ),
        (
            de,
            "dy/dx = 6x^2, y(0) = 5 → y(2) = ?",
            "",
            "21",
            Input::Fraction,
            "16",
            "constant_of_integration_missing",
        ),
        (
            de,
            "dy/dx = 3x^2 − 4x, y(1) = 2 → y(3) = ?",
            "",
            "12",
            Input::Fraction,
            "11",
            "initial_value_as_constant",
        ),
        (
            op,
            "A(x) = x(60 − 2x), 0 < x < 30 → A = ?",
            big,
            "450",
            Input::Integer,
            "225",
            "wall_side_fenced",
        ),
        (
            op,
            "A(x) = x(60 − 2x), 0 < x < 30 → A = ?",
            big,
            "450",
            Input::Integer,
            "15",
            "optimum_x_value_confused",
        ),
    ] {
        let d = case(key, expr, prompt, ans, input, false, given)
            .unwrap_or_else(|| panic!("{expr} {given}: no diagnosis"));
        assert_eq!(d.code, code, "{expr} {given}");
    }
}

// ------------------------------------------------------------------ cycle 30: world 16

/// Truth checks for world 16 diagnoses: the given answer is what the named slip produces,
/// recomputed here from the parsed problem with plain arithmetic.
fn plausible_logicmat(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::logicmat::{self as lm, Lf, Mex, Op, SOp, Se, Sem, W16};
    let Problem::LogicMat(w) = p else { return None };
    let gv = problem::given_value(given);
    let gi = |v: i64| gv == Some(eval::int(v));
    let gt = |t: &str| norm_text(&given.trim().to_lowercase()) == norm_text(&t.to_lowercase());
    let i = |r: Ratio| r.num as i64;
    Some(match (w, code) {
        (W16::SetOp { sets, u, e } | W16::SetCount { sets, u, e }, _) => {
            let uni = u
                .clone()
                .unwrap_or_else(|| sets.values().flatten().copied().collect());
            let env = |c: char| sets.get(&c).cloned();
            let v = |x: &Se| x.eval(&env, &uni).unwrap();
            let count = matches!(w, W16::SetCount { .. });
            let is = |s: lm::Set| {
                if count {
                    gi(s.len() as i64)
                } else {
                    gt(&lm::set_text(&s))
                }
            };
            match (code, e) {
                ("union_intersection_swapped", _) => is(v(&e.swapped())),
                ("difference_reversed", Se::Bin(SOp::Diff, a, b)) => {
                    !is(v(a).difference(&v(b)).copied().collect::<lm::Set>())
                        && is(v(b).difference(&v(a)).copied().collect())
                }
                ("complement_not_taken", Se::Comp(x)) => is(v(x)),
                ("de_morgan_not_flipped", Se::Comp(x)) => match &**x {
                    Se::Bin(op, a, b) => is(v(&Se::bin(
                        *op,
                        Se::comp((**a).clone()),
                        Se::comp((**b).clone()),
                    ))),
                    _ => false,
                },
                ("overlap_double_counted", Se::Bin(SOp::Union, a, b)) => {
                    count && gi((v(a).len() + v(b).len()) as i64)
                }
                _ => false,
            }
        }
        (
            W16::Region {
                names,
                counts,
                asked,
                given: g,
                total,
            },
            _,
        ) => {
            let inside = g.regions(names)?;
            let others: Vec<i64> = inside
                .iter()
                .filter(|k| *k != asked)
                .map(|k| counts[k])
                .collect();
            let right = total - others.iter().sum::<i64>();
            match code {
                "region_not_subtracted" => gi(*total) || others.iter().any(|o| gi(right + o)),
                "neither_confused" => *g == Se::s('U') && gi(total - right),
                _ => false,
            }
        }
        (W16::Incl { facts, .. }, "overlap_double_counted") => {
            let f = |k: &str| facts.get(k).copied().unwrap_or(0);
            let singles = f("A") + f("B") + f("C");
            gi(singles) || gi(f("U") - singles)
        }
        (W16::Incl { facts, .. }, "triple_overlap_missed") => {
            let f = |k: &str| facts.get(k).copied().unwrap_or(0);
            let pairs = f("A ∩ B") + f("A ∩ C") + f("B ∩ C");
            let no_triple = f("A") + f("B") + f("C") - pairs;
            let minus_triple = no_triple - f("A ∩ B ∩ C");
            gi(no_triple) || gi(minus_triple) || gi(f("U") - no_triple)
        }
        (W16::Incl { facts, .. }, "neither_confused") => {
            let f = |k: &str| facts.get(k).copied().unwrap_or(0);
            let union = if facts.contains_key("C") {
                f("A") + f("B") + f("C") - f("A ∩ B") - f("A ∩ C") - f("B ∩ C") + f("A ∩ B ∩ C")
            } else {
                f("A") + f("B") - f("A ∩ B")
            };
            gi(union)
        }
        (W16::Shaded { names, shaded }, _) => {
            // The chosen expression describes other regions, related to the right one by the
            // named slip.
            let g = lm::parse_se(given.trim())?;
            let gr = g.regions(names)?;
            let right = lm::SHADED_2
                .iter()
                .chain(lm::SHADED_3.iter())
                .filter_map(|t| lm::parse_se(t))
                .find(|e| e.regions(names).as_ref() == Some(shaded))?;
            gr != *shaded
                && match code {
                    "union_intersection_swapped" => g == right.swapped(),
                    "difference_reversed" => {
                        matches!((&g, &right), (Se::Bin(SOp::Diff, a, b), Se::Bin(SOp::Diff, c, d)) if a == d && b == c)
                    }
                    "complement_not_taken" => matches!(&right, Se::Comp(x) if **x == g),
                    _ => false,
                }
        }
        (W16::Eval { vals, f }, _) => {
            let val = |c: char| vals.iter().any(|(v, b)| *v == c && *b);
            let right = f.eval(&val, Sem::default());
            let g = match given.trim() {
                "T" | "t" => true,
                "F" | "f" => false,
                _ => return Some(false),
            };
            let op_used = match code {
                "implication_false_antecedent" => f.has(Op::Imp),
                "or_as_exclusive" => f.has(Op::Or),
                "biconditional_as_implication" => f.has(Op::Iff),
                "negation_ignored" => f.has_not(),
                _ => false,
            };
            op_used && g != right
        }
        (W16::Count { f }, _) => {
            let vars = f.vars();
            let right = f
                .column(&vars, Sem::default())
                .iter()
                .filter(|b| **b)
                .count() as i64;
            let sem = match code {
                "implication_false_antecedent" => Sem {
                    imp_and: true,
                    ..Sem::default()
                },
                "or_as_exclusive" => Sem {
                    or_xor: true,
                    ..Sem::default()
                },
                "biconditional_as_implication" => Sem {
                    iff_imp: true,
                    ..Sem::default()
                },
                "negation_ignored" => Sem {
                    no_not: true,
                    ..Sem::default()
                },
                _ => return Some(false),
            };
            let slip = f.column(&vars, sem).iter().filter(|b| **b).count() as i64;
            slip != right && gi(slip)
        }
        (W16::Equiv { f }, _) => {
            let g = lm::parse_lf(given.trim())?;
            let vars = f.vars();
            // Not equivalent, and the named relation holds.
            g.column(&vars, Sem::default()) != f.column(&vars, Sem::default())
                && match (code, f) {
                    ("converse_confused", Lf::Bin(Op::Imp, a, b)) => {
                        g == Lf::bin(Op::Imp, (**b).clone(), (**a).clone())
                    }
                    ("inverse_confused", Lf::Bin(Op::Imp, a, b)) => {
                        g == Lf::bin(Op::Imp, Lf::not((**a).clone()), Lf::not((**b).clone()))
                    }
                    ("biconditional_as_implication", Lf::Bin(Op::Iff, a, b)) => {
                        g == Lf::bin(Op::Imp, (**a).clone(), (**b).clone())
                    }
                    ("de_morgan_not_flipped" | "negation_ignored", Lf::Not(x)) => match &**x {
                        Lf::Bin(op, a, b) => {
                            g == Lf::bin(*op, Lf::not((**a).clone()), Lf::not((**b).clone()))
                                || g == Lf::bin(*op, (**a).clone(), (**b).clone())
                        }
                        _ => false,
                    },
                    _ => false,
                }
        }
        (W16::Entry { .. } | W16::Whole { .. }, _) => {
            let (a, b, e, at) = match w {
                W16::Entry { a, b, e, i, j } => (a, b.as_ref(), *e, Some((*i - 1, *j - 1))),
                W16::Whole { a, b, e } => (a, b.as_ref(), *e, None),
                _ => unreachable!(),
            };
            // Recompute entry by entry with plain loops.
            let rows = a.len();
            let cols = a[0].len();
            let get = |m: &Vec<Vec<Ratio>>, r: usize, c: usize| i(m[r][c]);
            let lin = |ka: i64, kb: i64, r: usize, c: usize| {
                ka * get(a, r, c) + b.map(|b| kb * get(b, r, c)).unwrap_or(0)
            };
            let build = |f: &dyn Fn(usize, usize) -> i64, rr: usize, cc: usize| -> Vec<Vec<i64>> {
                (0..rr)
                    .map(|r| (0..cc).map(|c| f(r, c)).collect())
                    .collect()
            };
            let right: Vec<Vec<i64>> = match e {
                Mex::Lin(ka, kb) => build(&|r, c| lin(ka, kb, r, c), rows, cols),
                Mex::Trans => build(&|r, c| get(a, c, r), cols, rows),
                Mex::Prod { ab } => {
                    let (x, y) = if ab { (a, b?) } else { (b?, a) };
                    build(
                        &|r, c| (0..y.len()).map(|k| get(x, r, k) * get(y, k, c)).sum(),
                        x.len(),
                        y[0].len(),
                    )
                }
            };
            let check = |m: Vec<Vec<i64>>| -> bool {
                match at {
                    Some((r, c)) => m.get(r).and_then(|row| row.get(c)).is_some_and(|v| gi(*v)),
                    None => {
                        let txt = format!(
                            "[{}]",
                            m.iter()
                                .map(|r| format!(
                                    "[{}]",
                                    r.iter()
                                        .map(|v| v.to_string())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ))
                                .collect::<Vec<_>>()
                                .join(", ")
                        );
                        gt(&txt)
                    }
                }
            };
            match (code, e) {
                ("subtraction_reversed", Mex::Lin(ka, kb)) => {
                    kb < 0 && check(build(&|r, c| lin(-ka, -kb, r, c), rows, cols))
                }
                ("scalar_added", Mex::Lin(ka, 0)) => {
                    check(build(&|r, c| get(a, r, c) + ka, rows, cols))
                }
                ("scalar_missed", Mex::Lin(ka, kb)) => {
                    check(build(&|r, c| lin(ka.signum(), kb, r, c), rows, cols))
                        || check(build(&|r, c| lin(ka, kb.signum(), r, c), rows, cols))
                }
                ("transpose_index_kept", Mex::Trans) => {
                    check(build(&|r, c| get(a, r, c), rows, cols))
                }
                ("entrywise_product", Mex::Prod { ab }) => {
                    let (x, y) = if ab { (a, b?) } else { (b?, a) };
                    x.len() == y.len()
                        && x[0].len() == y[0].len()
                        && check(build(
                            &|r, c| get(x, r, c) * get(y, r, c),
                            x.len(),
                            x[0].len(),
                        ))
                }
                ("factors_commuted", Mex::Prod { ab }) => {
                    let (x, y) = if ab { (b?, a) } else { (a, b?) };
                    x[0].len() == y.len()
                        && check(build(
                            &|r, c| (0..y.len()).map(|k| get(x, r, k) * get(y, k, c)).sum(),
                            x.len(),
                            y[0].len(),
                        ))
                }
                ("row_times_row", Mex::Prod { ab }) => {
                    let (x, y) = if ab { (a, b?) } else { (b?, a) };
                    x[0].len() == y[0].len()
                        && check(build(
                            &|r, c| (0..x[0].len()).map(|k| get(x, r, k) * get(y, c, k)).sum(),
                            x.len(),
                            y.len(),
                        ))
                }
                ("entry_indices_swapped", _) => match at {
                    Some((r, c)) => right
                        .get(c)
                        .and_then(|row| row.get(r))
                        .is_some_and(|v| gi(*v)),
                    None => {
                        right.len() == right[0].len()
                            && check(build(&|r, c| right[c][r], right.len(), right.len()))
                    }
                },
                _ => false,
            }
        }
        (W16::Det(a), _) => {
            let g = gv?;
            let v = |r: usize, c: usize| i(a[r][c]);
            if a.len() == 2 {
                let right = v(0, 0) * v(1, 1) - v(0, 1) * v(1, 0);
                match code {
                    "det_diagonals_added" => gi(v(0, 0) * v(1, 1) + v(0, 1) * v(1, 0)),
                    "det_sign_reversed" => gi(-right) && right != 0,
                    _ => false,
                }
            } else {
                // Sarrus for the right value, cofactors without signs for the slip.
                let right = v(0, 0) * v(1, 1) * v(2, 2)
                    + v(0, 1) * v(1, 2) * v(2, 0)
                    + v(0, 2) * v(1, 0) * v(2, 1)
                    - v(0, 2) * v(1, 1) * v(2, 0)
                    - v(0, 0) * v(1, 2) * v(2, 1)
                    - v(0, 1) * v(1, 0) * v(2, 2);
                let m = |c1: usize, c2: usize| v(1, c1) * v(2, c2) - v(1, c2) * v(2, c1);
                let unsigned = v(0, 0) * m(1, 2) + v(0, 1) * m(0, 2) + v(0, 2) * m(0, 1);
                let _ = g;
                match code {
                    "cofactor_signs_ignored" => gi(unsigned),
                    "det_sign_reversed" => gi(-right),
                    _ => false,
                }
            }
        }
        (W16::Singular { b, c, d }, "det_diagonals_added") => gv == Some(problem::q(-b * c, *d)),
        (W16::InvEntry { a, .. } | W16::InvWhole(a), _) => {
            let v = |r: usize, c: usize| i(a[r][c]);
            let d = v(0, 0) * v(1, 1) - v(0, 1) * v(1, 0);
            let at = match w {
                W16::InvEntry { i, j, .. } => Some((*i - 1, *j - 1)),
                _ => None,
            };
            // Numerators (over d, or over 1 when not divided) of the slipped inverse.
            let slipped: [[i64; 2]; 2] = match code {
                "inverse_not_divided" | "inverse_swap_missing" | "inverse_signs_missing" => {
                    match code {
                        "inverse_not_divided" => [[v(1, 1), -v(0, 1)], [-v(1, 0), v(0, 0)]],
                        "inverse_swap_missing" => [[v(0, 0), -v(0, 1)], [-v(1, 0), v(1, 1)]],
                        _ => [[v(1, 1), v(0, 1)], [v(1, 0), v(0, 0)]],
                    }
                }
                _ => return Some(false),
            };
            let den = if code == "inverse_not_divided" { 1 } else { d };
            match at {
                Some((r, c)) => gv == Some(problem::q(slipped[r][c], den)),
                None => {
                    let m: Vec<Vec<Ratio>> = slipped
                        .iter()
                        .map(|row| row.iter().map(|x| problem::q(*x, den)).collect())
                        .collect();
                    gt(&crate::answer::matrix_str(&m))
                }
            }
        }
        (W16::System { eq, ask_x }, _) => {
            let [[a1, b1, c1], [a2, b2, c2]] = *eq;
            let d = a1 * b2 - b1 * a2;
            let (dx, dy) = (c1 * b2 - b1 * c2, a1 * c2 - c1 * a2);
            let (mine, other) = if *ask_x { (dx, dy) } else { (dy, dx) };
            match code {
                "cramer_unknowns_swapped" => gv == Some(problem::q(other, d)),
                "cramer_inverted" => mine != 0 && gv == Some(problem::q(d, mine)),
                "det_sign_reversed" => gv == Some(problem::q(-mine, d)),
                _ => false,
            }
        }
        (W16::Size { m, n, p: pp, q }, _) => match code {
            "product_size_inner" => n == pp && gt(&format!("{n} × {pp}")),
            "product_defined_confused" => {
                (n == pp && gt("not_defined")) || (n != pp && gt(&format!("{m} × {q}")))
            }
            _ => false,
        },
        _ => false,
    })
}

/// Wrong answers worth trying on a world 16 question: its choices, a range of numbers and
/// fractions, or the matrices the heuristics predict (whole-matrix questions).
fn tries_w16(key: &str, q: &Question) -> Vec<String> {
    if let Some(ch) = q.choices.as_ref().filter(|_| q.input == Input::Choice) {
        return ch.clone();
    }
    if q.input == Input::Matrix {
        let p = problem::parse_full(key, &q.expression, &q.prompt.en, q.figure.as_ref()).unwrap();
        return candidates(key, &p, &Given::new(""))
            .into_iter()
            .filter_map(|c| match c.val {
                Val::Text(t) => Some(t),
                _ => None,
            })
            .chain(["[[1, 2], [3, 4]]".to_string()])
            .collect();
    }
    let mut v: Vec<String> = (-200..=200).map(|i| i.to_string()).collect();
    for d in 2..=40 {
        for n in -60..=60 {
            v.push(format!("{n}/{d}"));
        }
    }
    v
}

#[test]
fn cycle_30_codes_fire_on_generated_questions() {
    let expected: &[(&str, &[&str])] = &[
        (
            "sets_venn",
            &[
                "union_intersection_swapped",
                "difference_reversed",
                "complement_not_taken",
                "de_morgan_not_flipped",
                "overlap_double_counted",
                "triple_overlap_missed",
                "neither_confused",
                "region_not_subtracted",
            ],
        ),
        (
            "logic_truth_tables",
            &[
                "implication_false_antecedent",
                "or_as_exclusive",
                "negation_ignored",
                "biconditional_as_implication",
                "de_morgan_not_flipped",
                "converse_confused",
                "inverse_confused",
            ],
        ),
        (
            "matrix_operations",
            &[
                "subtraction_reversed",
                "scalar_added",
                "scalar_missed",
                "transpose_index_kept",
                "entry_indices_swapped",
            ],
        ),
        (
            "matrix_multiplication",
            &[
                "entrywise_product",
                "factors_commuted",
                "row_times_row",
                "product_size_inner",
                "product_defined_confused",
                "entry_indices_swapped",
            ],
        ),
        (
            "determinants_systems",
            &[
                "det_diagonals_added",
                "det_sign_reversed",
                "cofactor_signs_ignored",
                "inverse_not_divided",
                "inverse_swap_missing",
                "inverse_signs_missing",
                "cramer_unknowns_swapped",
                "cramer_inverted",
            ],
        ),
    ];
    assert_eq!(expected.len(), crate::diagnosis::logicmat::KEYS.len());
    let mut all_seen = std::collections::HashSet::new();
    for (key, codes) in expected {
        let mut seen = std::collections::HashSet::new();
        for q in sessions(key, 24) {
            let v = view(key, &q);
            assert!(diagnose(&v, &q.answer).is_none(), "{key}: {q:?}");
            for g in tries_w16(key, &q) {
                if let Some(d) = diagnose(&v, &g) {
                    assert!(
                        plausible(key, &q, &g, &d),
                        "{key}: {:?} answered {g:?} → {d:?}",
                        q.expression
                    );
                    for t in d.message.all() {
                        assert!(!t.contains('\''), "{t}");
                        for op in [
                            "+ \u{2212}",
                            "\u{2212} \u{2212}",
                            "\u{d7} \u{2212}",
                            "\u{f7} \u{2212}",
                        ] {
                            assert!(!t.contains(op), "{key}: {t}");
                        }
                        assert!(!t.contains("{}"), "{t}");
                    }
                    // Truth letters per language in true/false messages.
                    if q.expression.contains(": ") && key == &"logic_truth_tables" {
                        assert!(!d.message.es.ends_with(" T."), "{:?}", d.message);
                    }
                    comparisons_hold(&d.message);
                    no_repeated_equation(&d.message);
                    seen.insert(d.code);
                }
            }
        }
        for c in *codes {
            assert!(seen.contains(c), "{key}: {c} never fired (saw {seen:?})");
        }
        all_seen.extend(seen);
    }
    // Every new code of the cycle is covered above.
    let start = CODES
        .iter()
        .position(|c| *c == "union_intersection_swapped")
        .unwrap();
    // (Cycle 37 codes follow; checked by `cycle_37_codes_fire_on_generated_questions`.)
    let end = CODES
        .iter()
        .position(|c| *c == "subtracted_one_angle")
        .unwrap();
    for c in &CODES[start..end] {
        assert!(all_seen.contains(c), "{c} never fired");
    }
}

#[test]
fn cycle_30_constructed_cases() {
    let venn = |regions: &[(&str, &str)]| Figure::Venn {
        sets: vec!["A".into(), "B".into()],
        regions: regions
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        shaded: vec![],
    };
    let fig = venn(&[("A", "?"), ("AB", "3"), ("B", "4"), ("", "5")]);
    let out = venn(&[("A", "7"), ("AB", "3"), ("B", "4"), ("", "?")]);
    let sh = Figure::Venn {
        sets: vec!["A".into(), "B".into()],
        regions: Default::default(),
        shaded: vec!["AB".into()],
    };
    let sets = "U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, A = {1, 2, 5, 8}, B = {2, 3, 5}";
    let s = "sets_venn";
    let l = "logic_truth_tables";
    let mo = "matrix_operations";
    let mm = "matrix_multiplication";
    let d = "determinants_systems";
    let tf = Some(vec!["T".to_string(), "F".to_string()]);
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&str, String, &str, Option<&Figure>, &str, Input, Option<Vec<String>>, &str, &str)> = vec![
        (s, format!("{sets} → A ∪ B = ?"), "", None, "{1, 2, 3, 5, 8}", Input::Choice,
            Some(vec!["{1, 2, 3, 5, 8}".into(), "{2, 5}".into(), "{1, 8}".into(), "∅".into()]), "{2, 5}", "union_intersection_swapped"),
        (s, format!("{sets} → A ∖ B = ?"), "", None, "{1, 8}", Input::Choice,
            Some(vec!["{1, 8}".into(), "{3}".into(), "{2, 5}".into(), "∅".into()]), "{3}", "difference_reversed"),
        (s, format!("{sets} → (A ∪ B)′ = ?"), "", None, "{4, 6, 7, 9, 10}", Input::Choice,
            Some(vec!["{4, 6, 7, 9, 10}".into(), "{1, 2, 3, 5, 8}".into(), "{1, 3, 4, 6, 7, 8, 9, 10}".into(), "∅".into()]),
            "{1, 2, 3, 5, 8}", "complement_not_taken"),
        (s, format!("{sets} → (A ∪ B)′ = ?"), "", None, "{4, 6, 7, 9, 10}", Input::Choice,
            Some(vec!["{4, 6, 7, 9, 10}".into(), "{1, 2, 3, 5, 8}".into(), "{1, 3, 4, 6, 7, 8, 9, 10}".into(), "∅".into()]),
            "{1, 3, 4, 6, 7, 8, 9, 10}", "de_morgan_not_flipped"),
        (s, "A = {1, 2, 5, 8}, B = {2, 3, 5} → n(A ∪ B) = ?".into(), "", None, "5", Input::Integer, None, "7", "overlap_double_counted"),
        (s, "n(A) = 13 → n(A ∖ B) = ?".into(), "", Some(&fig), "10", Input::Integer, None, "13", "region_not_subtracted"),
        (s, "n(U) = 19 → n((A ∪ B)′) = ?".into(), "", Some(&out), "5", Input::Integer, None, "14", "neither_confused"),
        (s, "n(U) = 30, n(A) = 18, n(B) = 12, n(A ∩ B) = 5 → n((A ∪ B)′) = ?".into(), "", None, "5", Input::Integer, None, "25", "neither_confused"),
        (s, "n(U) = 30, n(A) = 18, n(B) = 12, n(A ∩ B) = 5 → n((A ∪ B)′) = ?".into(), "", None, "5", Input::Integer, None, "0", "overlap_double_counted"),
        (s, "n(A) = 20, n(B) = 18, n(C) = 15, n(A ∩ B) = 7, n(A ∩ C) = 5, n(B ∩ C) = 4, n(A ∩ B ∩ C) = 2 → n(A ∪ B ∪ C) = ?".into(),
            "", None, "39", Input::Integer, None, "37", "triple_overlap_missed"),
        (s, "A, B".into(), "", Some(&sh), "A ∩ B", Input::Choice,
            Some(vec!["A ∩ B".into(), "A ∪ B".into(), "A ∖ B".into(), "B′".into()]), "A ∪ B", "union_intersection_swapped"),
        (l, "p = F, q = F: p → q".into(), "", None, "T", Input::Choice, tf.clone(), "F", "implication_false_antecedent"),
        (l, "p = T, q = T: p ∨ q".into(), "", None, "T", Input::Choice, tf.clone(), "F", "or_as_exclusive"),
        (l, "p = T, q = F: p ∧ ¬q".into(), "", None, "T", Input::Choice, tf.clone(), "F", "negation_ignored"),
        (l, "p = F, q = T: p ↔ q".into(), "", None, "F", Input::Choice, tf.clone(), "T", "biconditional_as_implication"),
        (l, "p → q".into(), "Make its truth table with every combination of p and q (4 rows): in how many rows is it true?", None, "3", Input::Integer, None, "1", "implication_false_antecedent"),
        (l, "¬(p ∧ q) ≡ ?".into(), "", None, "¬p ∨ ¬q", Input::Choice,
            Some(vec!["¬p ∨ ¬q".into(), "¬p ∧ ¬q".into(), "p ∧ q".into(), "p → q".into()]), "¬p ∧ ¬q", "de_morgan_not_flipped"),
        (l, "p → q ≡ ?".into(), "", None, "¬q → ¬p", Input::Choice,
            Some(vec!["¬q → ¬p".into(), "q → p".into(), "¬p → ¬q".into(), "p ∧ q".into()]), "q → p", "converse_confused"),
        (l, "p → q ≡ ?".into(), "", None, "¬q → ¬p", Input::Choice,
            Some(vec!["¬q → ¬p".into(), "q → p".into(), "¬p → ¬q".into(), "p ∧ q".into()]), "¬p → ¬q", "inverse_confused"),
        (mo, "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A − B = ?".into(), "", None, "[[1, -6], [5, 1]]", Input::Matrix,
            Some(crate::interactive::matrix_choices(2, 2)), "[[-1, 6], [-5, -1]]", "subtraction_reversed"),
        (mo, "A = [[2, −1], [3, 4]] → 3A = ?".into(), "", None, "[[6, -3], [9, 12]]", Input::Matrix,
            Some(crate::interactive::matrix_choices(2, 2)), "[[5, 2], [6, 7]]", "scalar_added"),
        (mo, "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → (2A − 3B)₁₂ = ?".into(), "", None, "-17", Input::Integer, None, "-16", "scalar_missed"),
        (mo, "A = [[2, −1], [3, 4]] → (Aᵀ)₁₂ = ?".into(), "", None, "3", Input::Integer, None, "-1", "transpose_index_kept"),
        (mo, "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → (A + B)₂₁ = ?".into(), "", None, "1", Input::Integer, None, "4", "entry_indices_swapped"),
        (mm, "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?".into(), "", None, "[[0, 9], [7, -1]]", Input::Matrix,
            Some(crate::interactive::matrix_choices(2, 2)), "[[2, 2], [-3, -4]]", "entrywise_product"),
        (mm, "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?".into(), "", None, "[[0, 9], [7, -1]]", Input::Matrix,
            Some(crate::interactive::matrix_choices(2, 2)), "[[5, 3], [11, -6]]", "factors_commuted"),
        (mm, "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → (AB)₂₁ = ?".into(), "", None, "7", Input::Integer, None, "5", "row_times_row"),
        (mm, "A: 2 × 3, B: 3 × 4 → AB = ?".into(), "", None, "2 × 4", Input::Choice,
            Some(vec!["2 × 4".into(), "3 × 3".into(), "not_defined".into(), "4 × 2".into()]), "3 × 3", "product_size_inner"),
        (mm, "A: 2 × 3, B: 2 × 4 → AB = ?".into(), "", None, "not_defined", Input::Choice,
            Some(vec!["2 × 4".into(), "3 × 2".into(), "not_defined".into(), "4 × 2".into()]), "2 × 4", "product_defined_confused"),
        (d, "A = [[3, 1], [2, 4]] → det(A) = ?".into(), "", None, "10", Input::Integer, None, "14", "det_diagonals_added"),
        (d, "A = [[3, 1], [2, 4]] → det(A) = ?".into(), "", None, "10", Input::Integer, None, "-10", "det_sign_reversed"),
        (d, "A = [[1, 2, −1], [3, −1, 2], [2, 1, 1]] → det(A) = ?".into(), "", None, "-6", Input::Integer, None, "-10", "cofactor_signs_ignored"),
        (d, "A = [[1, 2, −1], [3, −1, 2], [2, 1, 1]] → det(A) = ?".into(), "", None, "-6", Input::Integer, None, "6", "det_sign_reversed"),
        (d, "A = [[4, 7], [2, 6]] → (A⁻¹)₁₂ = ?".into(), "", None, "-7/10", Input::Fraction, None, "-7", "inverse_not_divided"),
        (d, "A = [[4, 7], [2, 6]] → (A⁻¹)₁₁ = ?".into(), "", None, "3/5", Input::Fraction, None, "2/5", "inverse_swap_missing"),
        (d, "A = [[4, 7], [2, 6]] → (A⁻¹)₁₂ = ?".into(), "", None, "-7/10", Input::Fraction, None, "7/10", "inverse_signs_missing"),
        (d, "A = [[4, 7], [2, 6]] → A⁻¹ = ?".into(), "", None, "[[3/5, -7/10], [-1/5, 2/5]]", Input::Matrix,
            Some(crate::interactive::matrix_choices(2, 2)), "[[6, -7], [-2, 4]]", "inverse_not_divided"),
        (d, "2x + y = 5, x − 3y = −1 → x = ?".into(), "", None, "2", Input::Fraction, None, "1", "cramer_unknowns_swapped"),
        (d, "2x + y = 5, x − 3y = −1 → x = ?".into(), "", None, "2", Input::Fraction, None, "1/2", "cramer_inverted"),
        (d, "A = [[k, 2], [3, 6]] → k = ?".into(), "", None, "1", Input::Integer, None, "-1", "det_diagonals_added"),
        // Cycle 29 carry-over: the quotient rule without squaring (v(a) = −1, and with the
        // top reversed too), and a parabola whose own roots are irrational.
        ("product_quotient_rule", "f(x) = (2x + 1)/(x − 3) → f′(2) = ?".into(), "", None, "-7", Input::Fraction, None, "7", "denominator_not_squared"),
        ("product_quotient_rule", "f(x) = (2x + 1)/(x − 3) → f′(5) = ?".into(), "", None, "-7/4", Input::Fraction, None, "-7/2", "denominator_not_squared"),
        ("product_quotient_rule", "f(x) = (2x + 1)/(x − 3) → f′(5) = ?".into(), "", None, "-7/4", Input::Fraction, None, "7/2", "denominator_not_squared"),
        ("area_under_curve", "y = x^2 − 2, y = x → A = ?".into(), "", None, "9/2", Input::Fraction, None, "3", "only_one_curve"),
        ("area_under_curve", "y = x^2 − 2, y = x → A = ?".into(), "", None, "9/2", Input::Fraction, None, "-3", "only_one_curve"),
    ];
    for (key, expr, prompt, fig, ans, input, choices, given, code) in &cases {
        let v = QuestionView {
            skill_key: key,
            expression: expr,
            prompt_en: prompt,
            answer: ans,
            input: *input,
            lowest_terms: false,
            choices: choices.as_deref(),
            figure: *fig,
            tolerance: None,
        };
        assert!(diagnose(&v, ans).is_none(), "{expr}");
        let dg = diagnose(&v, given).unwrap_or_else(|| panic!("{expr}: {given} not diagnosed"));
        assert_eq!(dg.code, *code, "{expr}: {given}");
    }
    // The truth-value messages use each language's letters.
    let v = QuestionView {
        skill_key: l,
        expression: "p = F, q = F: p → q",
        prompt_en: "",
        answer: "T",
        input: Input::Choice,
        lowest_terms: false,
        choices: tf.as_deref(),
        figure: None,
        tolerance: None,
    };
    let m = diagnose(&v, "F").unwrap().message;
    assert!(m.en.ends_with("The answer is T."), "{}", m.en);
    assert!(m.es.ends_with("La respuesta es V."), "{}", m.es);
    assert!(m.eu.ends_with("Erantzuna E da."), "{}", m.eu);
    assert!(m.ca.ends_with("La resposta és V."), "{}", m.ca);
    assert!(m.gl.ends_with("A resposta é V."), "{}", m.gl);
    // Lenient matrix answers diagnose the same as canonical ones.
    let v = QuestionView {
        skill_key: mm,
        expression: "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?",
        prompt_en: "",
        answer: "[[0, 9], [7, -1]]",
        input: Input::Matrix,
        lowest_terms: false,
        choices: None,
        figure: None,
        tolerance: None,
    };
    assert_eq!(diagnose(&v, "5 3; 11 −6").unwrap().code, "factors_commuted");
}

/// QA cycle 30 (world 16): the messages use the operands and letters of the question itself.
#[test]
fn world16_messages_use_the_questions_own_operands() {
    let mk = |key: &'static str,
              expr: &'static str,
              answer: &'static str,
              input: Input,
              choices: Option<&'static [String]>,
              figure: Option<&'static Figure>| QuestionView {
        skill_key: key,
        expression: expr,
        prompt_en: "",
        answer,
        input,
        lowest_terms: false,
        choices,
        figure,
        tolerance: None,
    };
    // 1. B ∖ A asked, A ∖ B given: every language names B ∖ A as the asked one.
    let sets = "U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, A = {1, 2, 5, 8}, B = {2, 3, 5}";
    let expr: &'static str = Box::leak(format!("{sets} → B ∖ A = ?").into_boxed_str());
    let ch: &'static [String] = Box::leak(
        vec![
            "{3}".to_string(),
            "{1, 8}".into(),
            "{2, 5}".into(),
            "∅".into(),
        ]
        .into_boxed_slice(),
    );
    let dg = diagnose(
        &mk("sets_venn", expr, "{3}", Input::Choice, Some(ch), None),
        "{1, 8}",
    )
    .unwrap();
    assert_eq!(dg.code, "difference_reversed");
    for m in dg.message.all() {
        assert!(m.contains("B ∖ A"), "{m}");
        assert!(
            !m.contains("A ∖ B keeps") && !m.contains("A ∖ B son") && !m.contains("A ∖ B són"),
            "{m}"
        );
    }
    assert!(
        dg.message
            .en
            .starts_with("B ∖ A keeps the elements of B that are not in A; you worked out A ∖ B."),
        "{}",
        dg.message.en
    );
    // 1b. Shaded-region pick: B ∖ A is right, A ∖ B picked.
    let sh: &'static Figure = Box::leak(Box::new(Figure::Venn {
        sets: vec!["A".into(), "B".into()],
        regions: Default::default(),
        shaded: vec!["B".into()],
    }));
    let ch: &'static [String] = Box::leak(
        vec![
            "B ∖ A".to_string(),
            "A ∖ B".into(),
            "A ∩ B".into(),
            "A ∪ B".into(),
        ]
        .into_boxed_slice(),
    );
    let dg = diagnose(
        &mk(
            "sets_venn",
            "A, B",
            "B ∖ A",
            Input::Choice,
            Some(ch),
            Some(sh),
        ),
        "A ∖ B",
    )
    .unwrap();
    assert_eq!(dg.code, "difference_reversed");
    assert!(
        dg.message
            .en
            .starts_with("B ∖ A keeps the elements of B that are not in A;"),
        "{}",
        dg.message.en
    );
    assert!(
        dg.message.gl.starts_with("B ∖ A son os elementos de B"),
        "{}",
        dg.message.gl
    );
    // 2. An entry question names the entry.
    let dg = diagnose(
        &mk(
            "matrix_multiplication",
            "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → (AB)₁₂ = ?",
            "9",
            Input::Integer,
            None,
            None,
        ),
        "3",
    )
    .unwrap();
    assert_eq!(dg.code, "factors_commuted");
    for m in dg.message.all() {
        assert!(m.contains("(AB)₁₂ = 9"), "{m}");
    }
    // 3. Implication explanation in the question's letters.
    let tf: &'static [String] = Box::leak(vec!["T".to_string(), "F".into()].into_boxed_slice());
    let dg = diagnose(
        &mk(
            "logic_truth_tables",
            "q = F, r = F: q → r",
            "T",
            Input::Choice,
            Some(tf),
            None,
        ),
        "F",
    )
    .unwrap();
    assert_eq!(dg.code, "implication_false_antecedent");
    for m in dg.message.all() {
        assert!(
            m.contains("q → r") && !m.contains("p → q") && !m.contains(" p "),
            "{m}"
        );
    }
}

// ------------------------------------------------------------------ cycle 37: triangle angles

/// `triangle_angle_sum`: every code's wrong answer recomputed from the problem, independently
/// of `triangles::candidates`.
fn plausible_tri(p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::triangles::Tri;
    let Problem::Tri(t) = p else { return None };
    let g = problem::given_value(given)
        .filter(|r| r.den == 1)
        .map(|r| r.num as i64);
    let is = |v: i64| g == Some(v);
    let right = match p.answer()? {
        problem::Ans::Num(r) if r.den == 1 => Some(r.num as i64),
        _ => None,
    };
    Some(match (t, code) {
        (_, "off_by_ten") => right.is_some_and(|a| g.is_some_and(|g| (g - a).abs() == 10)),
        (Tri::Missing { k1, k2 }, "subtracted_one_angle") => is(180 - k1) || is(180 - k2),
        (Tri::Missing { k1, k2 }, "known_angles_added") => is(k1 + k2),
        (Tri::Missing { k1, k2 }, "wrong_angle_total") => is(360 - k1 - k2),
        (Tri::Right { acute }, "subtracted_one_angle") => is(180 - acute),
        (Tri::Right { acute }, "known_angles_added") => is(90 + acute),
        (Tri::Right { acute }, "wrong_angle_total") => is(360 - 90 - acute),
        (Tri::IsoApex { apex }, "forgot_to_halve") => is(180 - apex),
        (Tri::IsoApex { apex }, "isosceles_apex_base_confused") => is(180 - 2 * apex),
        (Tri::IsoApex { apex }, "wrong_angle_total") => g.is_some_and(|g| 2 * g + apex == 360),
        (Tri::IsoBase { base }, "subtracted_one_angle") => is(180 - base),
        (Tri::IsoBase { base }, "isosceles_apex_base_confused") => {
            g.is_some_and(|g| 2 * g + base == 180)
        }
        (Tri::IsoBase { base }, "wrong_angle_total") => is(360 - 2 * base),
        (Tri::Algebra { terms }, "angle_instead_of_x") => {
            let x = right?;
            terms.iter().any(|(k, b)| k * x + b != x && is(k * x + b))
        }
        (Tri::Algebra { terms }, "wrong_angle_total") => {
            g.is_some_and(|g| terms.iter().map(|(k, b)| k * g + b).sum::<i64>() == 360)
        }
        (Tri::Exterior { a, c }, "interior_for_exterior") => is(180 - a - c),
        (Tri::Possible { angles }, "angle_sum_check") => {
            let ok = angles.iter().sum::<i64>() == 180;
            given
                .trim()
                .eq_ignore_ascii_case(if ok { "F" } else { "T" })
        }
        _ => false,
    })
}

#[test]
fn cycle_37_codes_fire_on_generated_questions() {
    let key = "triangle_angle_sum";
    let mut seen = std::collections::HashSet::new();
    let mut fired = 0;
    for q in sessions(key, 120) {
        let v = view(key, &q);
        assert!(diagnose(&v, &q.answer).is_none(), "{q:?}");
        let tries: Vec<String> = match &q.choices {
            Some(ch) => ch.clone(),
            None => (1..=400).map(|v| v.to_string()).collect(),
        };
        for g in tries {
            if let Some(d) = diagnose(&v, &g) {
                fired += 1;
                assert!(CODES.contains(&d.code), "{}", d.code);
                assert!(
                    plausible(key, &q, &g, &d),
                    "{:?} answered {g:?} → {d:?}",
                    q.expression
                );
                for t in d.message.all() {
                    assert!(!t.trim().is_empty());
                    assert!(!t.contains('{'), "unfilled placeholder: {t}");
                }
                assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                comparisons_hold(&d.message);
                no_repeated_equation(&d.message);
                // The message works with the question's own numbers (the right answer shows).
                if q.answer.parse::<i64>().is_ok() {
                    assert!(
                        d.message.en.contains(&q.answer),
                        "{:?}: {}",
                        q.expression,
                        d.message.en
                    );
                }
                seen.insert(d.code);
            }
        }
    }
    assert!(fired > 1000, "{fired}");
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
        assert!(seen.contains(c), "{c} never fired (saw {seen:?})");
    }
}

/// Hand-made cases: each typical mistake gets its code, with the question's numbers.
#[test]
fn cycle_37_constructed_cases() {
    use Input::*;
    let key = "triangle_angle_sum";
    let code = |expr: &str, answer: &str, input: Input, choices: &[&str], given: &str| {
        let ch: Vec<String> = choices.iter().map(|c| c.to_string()).collect();
        diagnose(
            &QuestionView {
                skill_key: key,
                expression: expr,
                prompt_en: "",
                answer,
                input,
                lowest_terms: false,
                choices: (input == Choice).then_some(&ch[..]),
                figure: None,
                tolerance: None,
            },
            given,
        )
        .map(|d| (d.code, d.message.en))
    };
    let c = |expr: &str, answer: &str, given: &str| {
        code(expr, answer, Integer, &[], given).map(|d| d.0)
    };
    let m = "\u{2220}A = 50°, \u{2220}B = 60°, \u{2220}C = ?";
    assert_eq!(c(m, "70", "70"), None);
    assert_eq!(c(m, "70", "130"), Some("subtracted_one_angle"));
    assert_eq!(c(m, "70", "120"), Some("subtracted_one_angle"));
    assert_eq!(c(m, "70", "110"), Some("known_angles_added"));
    assert_eq!(c(m, "70", "250"), Some("wrong_angle_total"));
    assert_eq!(c(m, "70", "80"), Some("off_by_ten"));
    assert_eq!(c(m, "70", "71"), None);
    let (_, msg) = code(m, "70", Integer, &[], "130").unwrap();
    assert!(
        msg.contains("50°") && msg.contains("60°") && msg.contains("= 70°"),
        "{msg}"
    );
    // The asked angle may be any vertex.
    let m2 = "\u{2220}A = 35°, \u{2220}C = 105°, \u{2220}B = ?";
    assert_eq!(c(m2, "40", "145"), Some("subtracted_one_angle"));
    // Right triangle.
    let r = "\u{2220}A = 35°, \u{2220}C = 90°, \u{2220}B = ?";
    assert_eq!(c(r, "55", "145"), Some("subtracted_one_angle"));
    assert_eq!(c(r, "55", "125"), Some("known_angles_added"));
    assert_eq!(c(r, "55", "235"), Some("wrong_angle_total"));
    assert_eq!(c(r, "55", "65"), Some("off_by_ten"));
    // Isosceles.
    let ia = "BC = CA, \u{2220}C = 40°, \u{2220}A = ?";
    assert_eq!(c(ia, "70", "140"), Some("forgot_to_halve"));
    assert_eq!(c(ia, "70", "100"), Some("isosceles_apex_base_confused"));
    assert_eq!(c(ia, "70", "160"), Some("wrong_angle_total"));
    let ib = "BC = CA, \u{2220}B = 70°, \u{2220}C = ?";
    assert_eq!(c(ib, "40", "110"), Some("subtracted_one_angle"));
    assert_eq!(c(ib, "40", "55"), Some("isosceles_apex_base_confused"));
    assert_eq!(c(ib, "40", "220"), Some("wrong_angle_total"));
    // Angles with x.
    let al = "\u{2220}A = x, \u{2220}B = 2x, \u{2220}C = 3x, x = ?";
    assert_eq!(c(al, "30", "60"), Some("angle_instead_of_x"));
    assert_eq!(c(al, "30", "90"), Some("angle_instead_of_x"));
    assert_eq!(c(al, "30", "40"), None);
    let al2 = "\u{2220}A = x + 20, \u{2220}B = 2x \u{2212} 20, \u{2220}C = x, x = ?";
    assert_eq!(c(al2, "45", "65"), Some("angle_instead_of_x"));
    assert_eq!(c(al2, "45", "70"), Some("angle_instead_of_x"));
    assert_eq!(c(al2, "45", "90"), Some("wrong_angle_total"));
    // Exterior angle.
    let ex = "\u{2220}A = 50°, \u{2220}C = 60°, \u{2220}CBD = ?";
    assert_eq!(c(ex, "110", "70"), Some("interior_for_exterior"));
    assert_eq!(c(ex, "110", "120"), Some("off_by_ten"));
    assert_eq!(c(ex, "110", "110"), None);
    // True / false.
    let tf = ["T", "F"];
    let yes = "\u{2220}A = 50°, \u{2220}B = 60°, \u{2220}C = 70°";
    let no = "\u{2220}A = 50°, \u{2220}B = 60°, \u{2220}C = 80°";
    assert_eq!(
        code(yes, "T", Choice, &tf, "F").map(|d| d.0),
        Some("angle_sum_check")
    );
    assert_eq!(code(yes, "T", Choice, &tf, "T"), None);
    let (cd, msg) = code(no, "F", Choice, &tf, "T").unwrap();
    assert_eq!(cd, "angle_sum_check");
    assert!(msg.contains("50° + 60° + 80° = 190°"), "{msg}");
    // Parse back and solve independently.
    for (e, a) in [
        (m, "70"),
        (r, "55"),
        (ia, "70"),
        (ib, "40"),
        (al, "30"),
        (al2, "45"),
        (ex, "110"),
        (yes, "T"),
        (no, "F"),
    ] {
        let p = problem::parse_full(key, e, "", None).unwrap_or_else(|| panic!("{e}"));
        assert_eq!(p.answer().unwrap().to_answer_string(), a, "{e}");
    }
    // Malformed or impossible expressions are not parsed (no diagnosis claimed).
    for e in [
        "\u{2220}A = 100°, \u{2220}B = 90°, \u{2220}C = ?",
        "\u{2220}A = 50°, \u{2220}A = 60°, \u{2220}C = ?",
        "\u{2220}A = 50, \u{2220}B = 60°, \u{2220}C = ?",
        "BC = CA, \u{2220}A = 95°, \u{2220}C = ?",
        "\u{2220}A = 2y, \u{2220}B = x, \u{2220}C = x, x = ?",
        "x = ?",
    ] {
        assert!(problem::parse_full(key, e, "", None).is_none(), "{e}");
    }
}

// ------------------------------------------------------------------ cycle 46: world 17

/// Whole and half values of x that make both sides of an equation equal.
fn alg3_roots(eq: &str) -> Vec<f64> {
    use crate::testmath::fval;
    let (l, r) = eq.split_once(" = ").unwrap();
    (-90..=90)
        .map(|k| k as f64 / 2.0)
        .filter(|x| match (fval(l, Some(*x)), fval(r, Some(*x))) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-9,
            _ => false,
        })
        .collect()
}

/// What each world 17 diagnosis claims, worked out again from the question's text.
fn plausible_alg3(q: &Question, p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::diagnosis::algebra3::Alg3 as A;
    use crate::testmath::fval;
    let Problem::Alg3(c) = p else { return None };
    let f = |s: &str| {
        let r = problem::given_value(s)?;
        Some(r.num as f64 / r.den as f64)
    };
    let (g, a) = (f(given), f(&q.answer));
    let near = |x: f64, y: f64| (x - y).abs() < 1e-6;
    let is = |v: f64| g.is_some_and(|g| near(g, v));
    let e = q.expression.as_str();
    let text = |ok: bool| ok && given != q.answer;
    Some(match (code, c) {
        ("wrong_sign", _) => match (g, a) {
            (Some(g), Some(a)) => near(g, -a) && a != 0.0,
            // A set, or an equation, with the signs turned round.
            _ => text(given.replace('−', "").len() == q.answer.replace('−', "").len()),
        },
        ("biggest_smallest_swapped", A::TValue { .. }) => {
            let eq = e.split(" → ").next().unwrap();
            alg3_roots(&eq.replace("x^2", "x").replace("x^4", "x^2"))
                .iter()
                .any(|t| is(*t))
        }
        ("biggest_smallest_swapped", _) => alg3_roots(e).iter().any(|x| is(*x)),
        ("root_sign_flipped", _) if g.is_some() => alg3_roots(e).iter().any(|x| is(-x)),
        ("root_sign_flipped", _) => text(given.starts_with('{')),
        ("zero_root_missed", _) => {
            let r = alg3_roots(e);
            r.contains(&0.0)
                && (is(r.len() as f64 - 1.0) || r.iter().any(|x| is(*x)) || g.is_none())
        }
        ("degree_as_count", A::Meet { .. }) => is(2.0),
        ("degree_as_count", _) => is(if e.starts_with("x^4") { 4.0 } else { 3.0 }),
        ("negative_square_counted", _) => is(4.0) && alg3_roots(e).len() < 4,
        ("t_instead_of_x", _) if g.is_some() => {
            let sq = g.unwrap().sqrt();
            alg3_roots(e).iter().any(|x| near(*x, sq))
        }
        ("x_instead_of_t", _) => near(g.unwrap() * g.unwrap(), a.unwrap()),
        ("forgot_negative_root", _) if g.is_some() => {
            g.unwrap() > 0.0 && alg3_roots(e).iter().any(|x| is(*x))
        }
        ("doubled_sum_given", _) => is(2.0 * a.unwrap()),
        ("solved_for_other_variable", _) => q.explanation.as_ref().is_some_and(|x| {
            x.en.contains(&format!("= {}", rs(problem::given_value(given).unwrap())))
        }),
        ("ruffini_root_sign", A::LeftNumber { a }) => is(-(*a as f64)),
        ("ruffini_root_sign", A::Remainder { a, .. }) => {
            let body = e.split(" ÷ ").next().unwrap();
            is(fval(body, Some(-(*a as f64))).unwrap())
        }
        ("ruffini_root_sign", A::ExactK { a, .. }) => {
            let k = format!("({})", given.replace('-', "−"));
            let body = e.split(" ÷ ").next().unwrap();
            let body = body.replace("kx", &format!("{k}×x")).replace('k', &k);
            // (a fraction as given reads as a division in brackets)
            near(fval(&body, Some(-(*a as f64))).unwrap(), 0.0)
        }
        ("not_a_root", A::Root { .. }) => {
            let body = e.strip_prefix("P(x) = ").unwrap();
            !near(fval(body, g).unwrap(), 0.0)
        }
        ("added_instead_of_multiplying" | "ruffini_subtracted", _) => g != a,
        ("numerator_for_denominator", _) => {
            near(fval(e.split('/').next().unwrap(), g).unwrap(), 0.0)
        }
        ("excluded_value_kept" | "false_solution_kept" | "valid_solution_given", _)
            if g.is_some() && q.input != Input::Choice =>
        {
            let r = alg3_roots(e);
            r.iter().any(|x| is(*x)) == (code == "valid_solution_given") && g != a
        }
        ("false_solution_kept", _) => g > a || g.is_some(),
        ("inner_value_given", A::Irrational { inner, .. }) => {
            is(fval(&poly_text(inner), a).unwrap())
        }
        ("inner_value_given", A::Rational { dens, .. }) => {
            is(fval(&poly_text(&dens[0]), a).unwrap())
        }
        (
            "forgot_to_square",
            A::Irrational {
                inner, c, right, ..
            },
        ) => near(
            fval(&poly_text(inner), g).unwrap(),
            fval(&poly_text(right), Some(0.0)).unwrap() - *c as f64,
        ),
        (
            "root_not_isolated",
            A::Irrational {
                inner, c, right, ..
            },
        ) => {
            let m = fval(&poly_text(right), Some(0.0)).unwrap();
            near(fval(&poly_text(inner), g).unwrap(), m * m - (c * c) as f64)
        }
        ("forgot_square_root", _) => is(a.unwrap() * a.unwrap()),
        ("bracket_not_distributed", _) => !alg3_roots(e).iter().any(|x| is(*x)),
        ("condition_ignored", A::System { conds, .. }) => !conds.is_empty() && g != a,
        // Choices: never the right one, and only where the mistake makes sense.
        _ => q.input == Input::Choice && given != q.answer && CODES.contains(&code),
    })
}

fn poly_text(p: &crate::diagnosis::poly::Poly) -> String {
    crate::diagnosis::poly::text(p).unwrap()
}

/// Every new code of cycle 46 is given on real questions, for the mistake it names; the usual
/// slips of these topics are always explained.
#[test]
fn cycle_46_codes_fire_on_generated_questions() {
    use crate::diagnosis::algebra3::{Alg3 as A, KEYS};
    let mut seen: std::collections::BTreeMap<&str, usize> = Default::default();
    let mut wrong_choices = (0, 0);
    for key in KEYS {
        for q in sessions(key, 25) {
            if q.input.is_interactive() {
                continue;
            }
            let v = view(key, &q);
            let mut tries: Vec<String> = q.choices.clone().unwrap_or_default();
            if q.choices.is_none() {
                tries = (-90..=90).map(|k| k.to_string()).collect();
                tries.extend((-20..=20).map(|k| format!("{k}/2")));
                tries.extend((-20..=20).map(|k| format!("{k}/3")));
            }
            let p = problem::parse_full(key, &q.expression, &q.prompt.en, q.figure.as_ref());
            let Some(Problem::Alg3(p)) = &p else {
                panic!("{key}: {q:?}");
            };
            for g in &tries {
                let Some(d) = diagnose(&v, g) else {
                    if q.choices.is_some() && *g != q.answer.replace('-', "−") {
                        wrong_choices.1 += 1;
                    }
                    continue;
                };
                wrong_choices.0 += usize::from(q.choices.is_some());
                *seen.entry(d.code).or_default() += 1;
                assert!(
                    plausible(key, &q, g, &d),
                    "{key} {:?} {g} {d:?}",
                    q.expression
                );
                no_repeated_equation(&d.message);
                comparisons_hold(&d.message);
            }
            // The sign of a in Ruffini and the false or excluded solution, always named.
            let said = |g: String| diagnose(&v, &g).map(|d| d.code);
            match p {
                A::LeftNumber { a } => {
                    assert_eq!(said((-a).to_string()), Some("ruffini_root_sign"))
                }
                A::Rational { .. } | A::Irrational { .. }
                    if q.prompt.en == "Solve the equation" =>
                {
                    let x = q.explanation.as_ref().unwrap();
                    let named =
                        x.en.split("But x = ")
                            .nth(1)
                            .or(x.en.split(". x = ").nth(1));
                    if let Some(bad) = named {
                        let bad = bad.split(' ').next().unwrap().replace('−', "-");
                        let code = said(bad);
                        assert!(
                            matches!(code, Some("excluded_value_kept" | "false_solution_kept")),
                            "{q:?}: {code:?}"
                        );
                    }
                }
                _ => {}
            }
        }
    }
    let i = CODES
        .iter()
        .position(|c| *c == "doubled_sum_given")
        .unwrap();
    assert_eq!(CODES[i + 24], "domain_denominator");
    for c in &CODES[i..i + 24] {
        assert!(seen.get(c).is_some_and(|n| *n >= 3), "{c} in {seen:?}");
    }
    // Most wrong choices are typical mistakes with their own explanation.
    let (told, silent) = wrong_choices;
    assert!(told > silent, "{told} explained, {silent} not");
}

/// The examples of docs/API.md "World 17 notation", solved by the diagnosis parser.
#[test]
fn cycle_46_constructed_cases() {
    let ans = |key: &str, e: &str, p: &str| {
        problem::parse(key, e, p); // (world 17 is only known to `parse_full`)
        problem::parse_full(key, e, p, None)
            .and_then(|p| p.answer())
            .map(|a| a.to_answer_string())
    };
    let s = |t: &str| Some(t.to_string());
    let solve = "Solve the equation";
    let l3 = "linear_systems_three";
    assert_eq!(
        ans(l3, "x + y + z = 6, y − z = 1, 2z = 4 → x = ?", ""),
        s("1")
    );
    assert_eq!(
        ans(l3, "x + y = 5, y + z = 7, x + z = 6 → x + y + z = ?", ""),
        s("9")
    );
    // No single solution: nothing is claimed.
    assert_eq!(
        ans(l3, "x + y + z = 6, x + y + z = 6, 2z = 4 → x = ?", ""),
        None
    );
    let hd = "higher_degree_equations";
    assert_eq!(ans(hd, "x^3 + 4x = 0", "How many different"), s("1"));
    assert_eq!(
        ans(hd, "x^4 − 5x^3 + 6x^2 = 0", "all its real solutions"),
        s("{0, 2, 3}")
    );
    let bq = "biquadratic_equations";
    assert_eq!(ans(bq, "x^4 − 5x^2 − 36 = 0", "Give the smallest"), s("-3"));
    assert_eq!(ans(bq, "x^4 + 5x^2 + 4 = 0", "How many"), s("0"));
    assert_eq!(ans(bq, "4x^4 − 37x^2 + 9 = 0", "Give the largest"), s("3"));
    let ra = "rational_equations";
    assert_eq!(ans(ra, "(x^2 + x)/(x − 2) = 6/(x − 2)", solve), s("-3"));
    assert_eq!(
        ans(ra, "3/x + 2/(x − 1) = 4", "lowest common denominator"),
        s("x(x − 1)")
    );
    assert_eq!(
        ans(ra, "3/x + 2/(x − 1) = 4", "Which values can x not take"),
        s("{0, 1}")
    );
    let ir = "irrational_equations";
    assert_eq!(ans(ir, "√(x + 6) = x", solve), s("3"));
    assert_eq!(ans(ir, "√(x + 5) − 2 = 1", solve), s("4"));
    assert_eq!(ans(ir, "√(2x + 1) = −3", "How many"), s("0"));
    let nl = "nonlinear_systems";
    assert_eq!(ans(nl, "x + y = 5, xy = 6, x > y → x = ?", ""), s("3"));
    assert_eq!(ans(nl, "y = x + 1, y = x^2 + 5", "How many"), s("0"));
    // Broken expressions give nothing (and never panic).
    for key in crate::diagnosis::algebra3::KEYS {
        for e in [
            "",
            "x",
            "= 0",
            "√",
            "a/b = c",
            "x = 1, → y = ?",
            "() ÷ ()",
            "9^9 = 0",
            "x/0 = 1",
        ] {
            let _ = ans(key, e, solve);
        }
    }
}

// ------------------------------------------------------------------ cycle 48: world 18

/// What each world 18 diagnosis claims, worked out again from the question's text.
fn plausible_func(q: &Question, p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::testmath::{close, deriv, fval};
    let Problem::Func(_) = p else { return None };
    let f = |s: &str| {
        let r = problem::given_value(s)?;
        Some(r.num as f64 / r.den as f64)
    };
    let (g, a) = (f(given), f(&q.answer));
    if given == q.answer {
        return Some(false);
    }
    let (Some(g), Some(a)) = (g, a) else {
        // Words, intervals, sets, lines: a wrong choice of the question.
        return Some(q.input == Input::Choice && CODES.contains(&code));
    };
    let e = q.expression.as_str();
    let body = e.split(" → ").next().unwrap();
    let body = body.split_once(" = ").map_or(body, |b| b.1);
    let at = |x: f64| fval(body, Some(x));
    // Numerator and denominator of `(…)/(…)`.
    let part = |k: usize, x: f64| {
        let t = e
            .trim_start_matches(|c| c != '(')
            .trim_start_matches("(x) = ");
        let t = t.split(" → ").next()?.trim_end_matches(" = ?");
        fval(t.split('/').nth(k)?, Some(x))
    };
    let zero = |v: Option<f64>| v.is_some_and(|v| v.abs() < 1e-6);
    Some(match code {
        "wrong_sign" | "negative_area" => close(g, -a, 1e-9) && a != 0.0,
        "numerator_for_denominator" => zero(part(0, g)) && !zero(part(1, g)),
        "denominator_for_numerator" => zero(part(1, g)) && !zero(part(0, g)),
        "hole_as_asymptote" => zero(part(0, g)) && zero(part(1, g)),
        "axes_confused" => zero(at(g)) || at(0.0).is_some_and(|y| close(y, g, 1e-9)),
        "asymptotes_swapped" => at(g).is_none() || at(1e7).is_some_and(|y| (y - g).abs() < 1e-3),
        "fraction_inverted" => close(g * a, 1.0, 1e-9),
        "degrees_misread" => g == 0.0 || a == 0.0,
        "constant_terms_divided" => close(part(0, 0.0).unwrap(), g * part(1, 0.0).unwrap(), 1e-9),
        "no_sign_change" => zero(at(g)) && at(g + 0.1).unwrap() * at(g - 0.1).unwrap() > 0.0,
        "first_derivative_for_second" => deriv(&|x| at(x).unwrap(), g).abs() < 1e-3,
        "optimum_x_value_confused" => at(g).is_some_and(|y| close(y, a, 1e-9)),
        "max_min_swapped" => g != a,
        "signed_area_net" | "only_one_curve" => g.abs() != a,
        _ => false,
    })
}

/// Every new code of cycle 48 is given on real questions, and most wrong choices are explained.
#[test]
fn cycle_48_codes_fire_on_generated_questions() {
    let mut seen: std::collections::BTreeMap<&str, usize> = Default::default();
    let (mut told, mut silent) = (0, 0);
    for key in crate::diagnosis::functions::KEYS {
        for q in sessions(key, 30) {
            let v = view(key, &q);
            let tries: Vec<String> = match &q.choices {
                Some(ch) => ch.clone(),
                None => {
                    let whole = (-60..=60).map(|k| k.to_string());
                    let parts = (-40..=40).flat_map(|k| [2, 3, 6].map(|d| format!("{k}/{d}")));
                    whole.chain(parts).collect()
                }
            };
            for g in &tries {
                let Some(d) = diagnose(&v, g) else {
                    silent += usize::from(q.choices.is_some() && *g != q.answer);
                    continue;
                };
                told += usize::from(q.choices.is_some());
                *seen.entry(d.code).or_default() += 1;
                assert!(CODES.contains(&d.code), "{}", d.code);
                assert!(
                    plausible(key, &q, g, &d),
                    "{key} {:?} {g} {d:?}",
                    q.expression
                );
                for t in d.message.all() {
                    let left = t.contains('{') && !t.contains("{−") && !t.contains(", ");
                    assert!(!left, "unfilled placeholder: {t}");
                    assert!(!t.contains("  ") && !t.contains("+ −"), "{t}");
                }
                assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                comparisons_hold(&d.message);
                no_repeated_equation(&d.message);
            }
        }
    }
    let i = CODES
        .iter()
        .position(|c| *c == "domain_denominator")
        .unwrap();
    assert_eq!(CODES[i + 25], "half_plane_side");
    for c in &CODES[i..i + 25] {
        assert!(seen.get(c).is_some_and(|n| *n >= 3), "{c} in {seen:?}");
    }
    assert!(told > 4 * silent, "{told} explained, {silent} not");
}

/// The examples of docs/API.md "World 18 notation", solved by the diagnosis parser.
#[test]
fn cycle_48_constructed_cases() {
    let ans = |key: &str, e: &str, p: &str| {
        problem::parse_full(key, e, p, None)
            .and_then(|p| p.answer())
            .map(|a| a.to_answer_string())
    };
    let s = |t: &str| Some(t.to_string());
    let (d, dom) = ("function_domain", "What is the domain of f?");
    assert_eq!(ans(d, "f(x) = √(x − 3)", dom), s("x ≥ 3"));
    assert_eq!(ans(d, "f(x) = ln(−2x + 6)", dom), s("x < 3"));
    assert_eq!(ans(d, "f(x) = 1/√(x + 4)", dom), s("x > −4"));
    assert_eq!(ans(d, "f(x) = (√(x + 2))/(x − 1)", dom), s("x ≥ −2, x ≠ 1"));
    // The other condition already leaves x = −5 out.
    assert_eq!(ans(d, "f(x) = (√(x + 2))/(x + 5)", dom), s("x ≥ −2"));
    assert_eq!(ans(d, "f(x) = (x + 1)/(x^2 + 4)", dom), s("all_reals"));
    assert_eq!(ans(d, "f(x) = (x + 1)/(x^2 − 4)", dom), s("x ≠ −2, x ≠ 2"));
    let l = "limits_infinity";
    let limit = |e: &str| ans(l, e, "Work out the limit");
    assert_eq!(limit("lim x→+∞ (6x^2 − x)/(2x^2 + 5) = ?"), s("3"));
    assert_eq!(limit("lim x→−∞ (−2x^3 + 5x − 1) = ?"), s("+∞"));
    assert_eq!(limit("lim x→−∞ (x^3 + 1)/(2x − 1) = ?"), s("+∞"));
    assert_eq!(limit("lim x→−∞ (x + 1)/(x^2 − 1) = ?"), s("0"));
    assert_eq!(limit("lim x→2⁻ 3/(x − 2) = ?"), s("−∞"));
    assert_eq!(limit("lim x→−1⁻ (x − 3)/(x + 1)^2 = ?"), s("−∞"));
    assert_eq!(limit("lim x→2⁺ (x − 2)/(x − 2) = ?"), None);
    let a = "asymptotes";
    let all = "Which are all the asymptotes of f?";
    assert_eq!(
        ans(a, "f(x) = (3x^2 + 1)/(x^2 − 4)", all),
        s("x = −2, x = 2, y = 3")
    );
    assert_eq!(
        ans(
            a,
            "f(x) = (x^2 + 1)/(x − 1)",
            "Which line is the oblique asymptote of f?"
        ),
        s("y = x + 1")
    );
    assert_eq!(
        ans(
            a,
            "f(x) = (x^2 − 1)/(x^2 − 3x + 2) → x = ?",
            "f has only one vertical asymptote."
        ),
        s("2")
    );
    let g = "growth_intervals";
    assert_eq!(
        ans(
            g,
            "f(x) = x^3 − 3x^2 − 9x",
            "Which is the largest interval where f falls?"
        ),
        s("−1 < x < 3")
    );
    let c = "curvature_inflection";
    let second = "This is the second derivative of f. At which x does f have an inflection point?";
    assert_eq!(ans(c, "f″(x) = (x − 2)^2(x + 1) → x = ?", second), s("-1"));
    let r = "area_between_curves";
    let area = "Work out the area enclosed by the two graphs";
    assert_eq!(ans(r, "y = x^2, y = x + 2 → A = ?", area), s("9/2"));
    assert_eq!(ans(r, "y = x^3 − 4x, y = 0 → A = ?", area), s("8"));
    // "Which statement is true?" is answered from its choices, and only when one alone holds.
    let p = problem::parse_full(
        "complete_graph",
        "f(x) = x^2 − 4x",
        "Which statement about f is true?",
        None,
    );
    let among = |ch: &[&str]| {
        let ch: Vec<String> = ch.iter().map(|c| c.to_string()).collect();
        p.as_ref()
            .unwrap()
            .answer_among(Some(&ch))
            .map(|a| a.to_answer_string())
    };
    assert_eq!(
        among(&["max:2", "min:2", "grows:x < 2", "cuts_y:4"]),
        s("min:2")
    );
    assert_eq!(among(&["min:2", "falls:x < 2"]), None);
    assert_eq!(p.unwrap().answer(), None);
    // Broken expressions give nothing (and never panic).
    for key in crate::diagnosis::functions::KEYS {
        for e in [
            "",
            "f(x) = ",
            "f(x) = 1/0",
            "lim x→",
            "lim x→+∞ ",
            "y = , y = ",
            "f(x) = √",
            "y = f(x)",
            "f(x) = (√(x)/(",
            "f(x) = x^12 − 1",
        ] {
            for p in [
                dom,
                all,
                area,
                second,
                "Which graph is it?",
                "Which function has this graph?",
            ] {
                let _ = ans(key, e, p);
            }
        }
    }
}

// ------------------------------------------------------------------ cycle 49: linear programming

/// What each linear programming diagnosis claims, worked out again from the question's text.
fn plausible_lp(q: &Question, p: &Problem, given: &str, code: &str) -> Option<bool> {
    use crate::answer::parse_point;
    use crate::diagnosis::linprog::{Ineq, Lp};
    let Problem::Lp(p) = p else { return None };
    if given == q.answer {
        return Some(false);
    }
    let point = parse_point(&given.replace('−', "-"));
    let value = problem::given_value(given).map(|v| v.num as i64);
    let wrong = |v: &[Ineq]| point.map(|p| v.iter().any(|i| !i.holds(p)));
    Some(match (p, code) {
        (Lp::Points { v, .. }, "solution_given") => wrong(v) == Some(false),
        (Lp::Points { v, .. }, "one_inequality_missed" | "half_plane_side") => {
            wrong(v) == Some(true)
        }
        (Lp::Points { v, .. }, "coordinates_swapped") => {
            let (x, y) = point.unwrap();
            wrong(v) == Some(true) && v.iter().all(|i| i.holds((y, x)))
        }
        (Lp::Vertex(v), "vertex_not_checked") => wrong(v) == Some(true),
        (Lp::Vertex(v), "not_a_vertex") => wrong(v) == Some(false),
        (Lp::BestPoint { v, amounts, .. }, "vertex_not_checked") => {
            *amounts || wrong(v) == Some(true)
        }
        (Lp::BestPoint { v, amounts, .. }, "max_min_swapped" | "not_best_vertex") => {
            *amounts || wrong(v) == Some(false)
        }
        (Lp::Which(i), "border_forgotten") => {
            let j = Ineq::parse(given).unwrap();
            i.op.strict() != j.op.strict() && i.canon().2 == j.canon().2
        }
        (Lp::Which(i), "half_plane_side") => {
            let j = Ineq::parse(given).unwrap();
            i.holds((0, 0)) != j.holds((0, 0)) && i.canon().2 == -j.canon().2
        }
        (Lp::Status(..), "border_forgotten") => {
            given.ends_with("border") && q.answer.ends_with("border")
        }
        (Lp::Status(..), "border_misplaced") => {
            given.ends_with("border") != q.answer.ends_with("border")
        }
        (Lp::HowDrawn(_), "half_plane_side") => given[..5] == q.answer[..5],
        (Lp::HowDrawn(_), "border_forgotten") => given[..5] != q.answer[..5],
        (Lp::Cut(i, x), "axes_confused") => {
            let v = value.unwrap();
            i.on_border(if *x { (0, v) } else { (v, 0) })
        }
        (Lp::Cut(i, _), "divided_one_side") => value == Some(i.c),
        (_, "wrong_sign") if value.is_some() => match p {
            Lp::Cut(..) => value.map(|v| -v) == q.answer.parse().ok(),
            _ => true,
        },
        // Values of z, and choices that are texts, are compared with the messages below.
        _ => CODES.contains(&code),
    })
}

/// Every new code of cycle 49 is given on real questions, and most wrong choices are explained.
#[test]
fn cycle_49_codes_fire_on_generated_questions() {
    let mut seen: std::collections::BTreeMap<&str, usize> = Default::default();
    let (mut told, mut silent) = (0, 0);
    for key in crate::diagnosis::linprog::KEYS {
        for q in sessions(key, 60) {
            let v = view(key, &q);
            let tries: Vec<String> = match (&q.choices, q.input) {
                (Some(ch), _) => ch.clone(),
                (_, Input::Point) => (0..=8)
                    .flat_map(|x| (0..=8).map(move |y| format!("({x}, {y})")))
                    .collect(),
                _ => (-60..=700).map(|k| k.to_string()).collect(),
            };
            for g in &tries {
                let Some(d) = diagnose(&v, g) else {
                    silent += usize::from(q.choices.is_some() && *g != q.answer);
                    continue;
                };
                told += usize::from(q.choices.is_some());
                *seen.entry(d.code).or_default() += 1;
                assert!(CODES.contains(&d.code), "{}", d.code);
                assert!(
                    plausible(key, &q, g, &d),
                    "{key} {:?} {} {g} {d:?}",
                    q.expression,
                    q.prompt.en
                );
                for t in d.message.all() {
                    assert!(
                        !t.contains('{') && !t.contains("  ") && !t.contains("+ −"),
                        "{t}"
                    );
                    assert!(t.ends_with('.') && !t.contains(".."), "{t}");
                }
                assert!(!d.message.ca.contains('\''), "{}", d.message.ca);
                comparisons_hold(&d.message);
                no_repeated_equation(&d.message);
            }
        }
    }
    let i = CODES.iter().position(|c| *c == "half_plane_side").unwrap();
    assert_eq!(CODES.len() - i, 12);
    for c in &CODES[i..] {
        assert!(seen.get(c).is_some_and(|n| *n >= 3), "{c} in {seen:?}");
    }
    for c in ["max_min_swapped", "coordinates_swapped", "axes_confused"] {
        assert!(seen.get(c).is_some_and(|n| *n >= 3), "{c} in {seen:?}");
    }
    assert!(told > 10 * silent, "{told} explained, {silent} not");
}

/// The examples of docs/API.md "Linear programming notation", solved by the diagnosis parser.
#[test]
fn cycle_49_constructed_cases() {
    let among = |key: &str, e: &str, p: &str, ch: &[&str]| {
        let ch: Vec<String> = ch.iter().map(|c| c.to_string()).collect();
        problem::parse_full(key, e, p, None)
            .and_then(|p| p.answer_among(Some(&ch)))
            .map(|a| a.to_answer_string())
    };
    let s = |t: &str| Some(t.to_string());
    let (h, r, l) = (
        "linear_inequalities_plane",
        "feasible_region",
        "linear_programming",
    );
    let sol = "Which of these points is a solution of the inequality?";
    assert_eq!(
        among(h, "2x + 3y < 12", sol, &["(3, 2)", "(4, 1)"]),
        s("(4, 1)")
    );
    assert_eq!(among(h, "2x + 3y ≤ 12", sol, &["(3, 2)", "(4, 1)"]), None);
    let is = "Is the point (3, 2) a solution of the inequality?";
    assert_eq!(among(h, "2x + 3y ≤ 12", is, &[]), s("yes_border"));
    assert_eq!(among(h, "2x + 3y < 12", is, &[]), s("no_border"));
    assert_eq!(among(h, "y > 2x − 1", is, &[]), s("no_outside"));
    let how = "How is this inequality drawn?";
    assert_eq!(among(h, "x − 2y > 4", how, &[]), s("dashed_without"));
    assert_eq!(among(h, "x − 2y ≤ 0", how, &[]), None);
    let cut = "At which value of x does the border of the inequality cut the x-axis?";
    assert_eq!(among(h, "2x − 3y ≥ −6 → x = ?", cut, &[]), s("-3"));
    let sys = "x ≥ 0, y ≥ 0, x + y ≤ 6, 2x + y ≤ 8";
    let vertex = "Which of these points is a vertex of the region?";
    assert_eq!(
        among(r, sys, vertex, &["(6, 0)", "(0, 8)", "(2, 4)", "(1, 1)"]),
        s("(2, 4)")
    );
    let fails = "The point (4, 1) is not in the region. Which inequality does it not meet?";
    assert_eq!(among(r, sys, fails, &[]), s("2x + y ≤ 8"));
    let z = "At which point of the feasible region is z greatest?";
    assert_eq!(
        among(l, &format!("{sys}, z = 3x + 2y"), z, &[]),
        s("(2, 4)")
    );
    // A tie has no answer.
    assert_eq!(among(l, &format!("{sys}, z = x + y"), z, &[]), None);
    let value = "What is the greatest possible profit, in euros?";
    let e = format!("{sys}, z = 30x + 20y → z = ?");
    assert_eq!(among(l, &e, value, &[]), s("140"));
    // The same inequality twice is not a system of two sides.
    let v = |t: &str| crate::diagnosis::linprog::parse_system(t).unwrap();
    let same = crate::diagnosis::linprog::same_system;
    assert!(!same(&v("x ≤ 4, x ≤ 4"), &v("y ≤ 4, x ≤ 4")));
    assert!(same(&v("x ≤ 4, 2x + 2y ≥ 6"), &v("x + y ≥ 3, x ≤ 4")));
    // Broken expressions give nothing (and never panic).
    for key in crate::diagnosis::linprog::KEYS {
        for e in [
            "",
            "?",
            "x",
            "x ≤",
            "≤ 3",
            "0x + 0y ≤ 1",
            "z = ",
            "z = x, (",
            "x ≥ 0, ?",
        ] {
            for p in [
                sol,
                is,
                how,
                cut,
                vertex,
                fails,
                z,
                value,
                "Which graph shows it?",
            ] {
                let _ = among(key, e, p, &[]);
            }
        }
    }
}
