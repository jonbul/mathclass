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
    }
}

fn sessions(key: &str, seeds: u64) -> Vec<Question> {
    (0..seeds)
        .flat_map(|s| {
            let mut rng = StdRng::seed_from_u64(s);
            generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap()
        })
        .collect()
}

#[test]
fn every_generated_question_parses_back_to_its_answer() {
    for key in GENERATOR_KEYS {
        for q in sessions(key, 150) {
            let p = problem::parse(key, &q.expression, &q.prompt.en)
                .unwrap_or_else(|| panic!("{key}: cannot parse {:?}", q.expression));
            let a = p
                .answer()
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
                _ => answers_match(&q.answer, &solved),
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
fn plausible(key: &str, q: &Question, given: &str, d: &Diagnosis) -> bool {
    let gv = problem::given_value(given);
    let av = problem::given_value(&q.answer);
    let diff = match (gv, av) {
        (Some(g), Some(a)) if g.den == 1 && a.den == 1 => Some(g.num - a.num),
        _ => None,
    };
    let p = problem::parse(key, &q.expression, &q.prompt.en).unwrap();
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
                        assert!(!t.contains("{"), "unfilled placeholder: {t}");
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
