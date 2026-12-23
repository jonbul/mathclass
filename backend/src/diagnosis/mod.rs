//! Mistake diagnosis: for a wrong answer, find the most likely typical error (forgot to carry,
//! added the denominators, wrong sign, …) and explain it with the question's own numbers.
//!
//! How it works: the question is parsed back into a [`problem::Problem`]; per-skill heuristics
//! produce *candidates* = (code, the value that mistake would give, message). The first
//! candidate whose value equals the given answer wins. A candidate equal to the correct answer
//! is never used, and nothing is said about a correct answer, so a diagnosis is only claimed
//! when the wrong answer is exactly what that mistake produces.

pub mod adv;
pub mod advcalc;
pub mod algebra;
pub mod algebra3;
pub mod coords;
pub mod eval;
pub mod explog;
pub mod extra;
mod fractions;
pub mod functions;
pub mod geometry;
mod integers;
pub mod linprog;
pub mod logicmat;
mod numbers;
mod percent;
pub mod poly;
pub mod problem;
pub mod problems;
pub mod stats;
pub mod triangles;
mod world10;
mod world11;
mod world7;
mod world8;
mod world9;

use crate::answer::{check_answer_tol, within, Input, Ratio};
use crate::figure::Figure;
use crate::l10n::L10n;
use problem::{gcd, given_value, Ans, Problem};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnosis {
    pub code: &'static str,
    /// Decimals follow the language (cycle 15).
    #[serde(serialize_with = "crate::l10n::ser_locale_decimals")]
    pub message: L10n,
}

/// What the heuristics need to know about a stored question.
pub struct QuestionView<'a> {
    pub skill_key: &'a str,
    pub expression: &'a str,
    /// English prompt (disambiguates e.g. "remainder" vs "quotient").
    pub prompt_en: &'a str,
    pub answer: &'a str,
    pub input: Input,
    pub lowest_terms: bool,
    pub choices: Option<&'a [String]>,
    /// The question's drawing (world 8 questions are parsed from it).
    pub figure: Option<&'a Figure>,
    /// Numeric tolerance (decimal string), if the question has one.
    pub tolerance: Option<&'a str>,
}

/// The value a mistake would produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Val {
    Num(Ratio),
    Text(String),
    /// A value and how far from it an answer may be (rounded decimals).
    Approx(Ratio, Ratio),
}

pub(crate) struct Cand {
    pub code: &'static str,
    pub val: Val,
    pub msg: L10n,
}

impl Cand {
    pub fn int(code: &'static str, v: i64, msg: L10n) -> Self {
        Self {
            code,
            val: Val::Num(eval::int(v)),
            msg,
        }
    }
    pub fn num(code: &'static str, v: Ratio, msg: L10n) -> Self {
        Self {
            code,
            val: Val::Num(v),
            msg,
        }
    }
    pub fn approx(code: &'static str, v: Ratio, tol: Ratio, msg: L10n) -> Self {
        Self {
            code,
            val: Val::Approx(v, tol),
            msg,
        }
    }
    pub fn text(code: &'static str, v: impl Into<String>, msg: L10n) -> Self {
        Self {
            code,
            val: Val::Text(v.into()),
            msg,
        }
    }
}

/// The answer as given, ready to compare.
pub(crate) struct Given {
    pub value: Option<Ratio>,
    pub text: String,
    pub raw: String,
}

impl Given {
    fn new(s: &str) -> Self {
        Self {
            value: given_value(s),
            text: s.trim().to_lowercase(),
            raw: s.trim().to_string(),
        }
    }

    fn matches(&self, v: &Val) -> bool {
        match v {
            Val::Num(r) => self.value == Some(*r),
            Val::Approx(r, tol) => self.value.is_some_and(|g| within(g, *r, *tol)),
            Val::Text(t) => norm_text(&self.text) == norm_text(&t.trim().to_lowercase()),
        }
    }

    /// Whole-number value, if the answer is one.
    pub fn int(&self) -> Option<i64> {
        self.value
            .filter(|r| r.den == 1)
            .and_then(|r| i64::try_from(r.num).ok())
    }
}

/// Text answers compared by the diagnosis: U+2212 → `-`, and clock times / points in their
/// canonical form (cycle 26: `15:05` = `3:05`, `(3,−2)` = `(3, -2)`).
pub(crate) fn norm_text(s: &str) -> String {
    let s = s.replace('\u{2212}', "-");
    if let Some(m) = crate::answer::parse_time(&s) {
        return crate::answer::time_str(m);
    }
    if let Some((x, y)) = crate::answer::parse_point(&s) {
        return crate::answer::point_str(x, y);
    }
    // World 16 matrices: `[[1,-2],[3/5,4]]` and `[[1, −2], [0.6, 4]]` read the same.
    if s.contains(['[', ';']) {
        if let Some(m) = crate::answer::parse_matrix(&s) {
            return crate::answer::matrix_str(&m);
        }
    }
    s
}

/// Five-language message from format strings (variables captured by name).
macro_rules! l5 {
    ($en:literal, $es:literal, $eu:literal, $ca:literal, $gl:literal $(,)?) => {
        $crate::l10n::L10n::new(
            format!($en),
            format!($es),
            format!($eu),
            format!($ca),
            format!($gl),
        )
    };
}
pub(crate) use l5;

/// Concatenate two messages language by language.
pub(crate) fn join(a: &L10n, b: &L10n) -> L10n {
    L10n::new(
        format!("{}{}", a.en, b.en),
        format!("{}{}", a.es, b.es),
        format!("{}{}", a.eu, b.eu),
        format!("{}{}", a.ca, b.ca),
        format!("{}{}", a.gl, b.gl),
    )
}

/// Integer for display, real minus sign (−5).
pub(crate) fn n(v: i64) -> String {
    if v < 0 {
        format!("\u{2212}{}", -v)
    } else {
        v.to_string()
    }
}

/// Second operand: negatives in brackets, "(−5)".
pub(crate) fn par(v: i64) -> String {
    if v < 0 {
        format!("({})", n(v))
    } else {
        v.to_string()
    }
}

/// Ratio for display: whole number or `a/b`, real minus sign.
pub(crate) fn rs(r: Ratio) -> String {
    let s = if r.den == 1 {
        r.num.abs().to_string()
    } else {
        format!("{}/{}", r.num.abs(), r.den)
    };
    if r.num < 0 {
        format!("\u{2212}{s}")
    } else {
        s
    }
}

/// Ratio for display as a decimal when it terminates (0.75), else as [`rs`].
pub(crate) fn ds(r: Ratio) -> String {
    match problem::decimal(r) {
        Some(d) => d.replace('-', "\u{2212}"),
        None => rs(r),
    }
}

/// Catalan "de" before a number: "d’1", "d’11", otherwise "de 8".
pub(crate) fn cde(v: i64) -> String {
    if v == 1 || v == 11 {
        format!("d’{v}")
    } else {
        format!("de {}", n(v))
    }
}

/// Localized percentage: 25% (en), 25 % (es, ca, gl), % 25 (eu).
pub(crate) fn pct(p: i64) -> L10n {
    L10n::new(
        format!("{p}%"),
        format!("{p} %"),
        format!("% {p}"),
        format!("{p} %"),
        format!("{p} %"),
    )
}

/// "You added" etc. for the wrong-operation message.
#[derive(Clone, Copy)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
}

pub(crate) fn wrong_op(did: Op, wrong: &str, sign: &str, right: &str) -> L10n {
    let d = match did {
        Op::Add => [
            "You added",
            "Has sumado",
            "Batu egin duzu",
            "Has sumat",
            "Sumaches",
        ],
        Op::Sub => [
            "You subtracted",
            "Has restado",
            "Kendu egin duzu",
            "Has restat",
            "Restaches",
        ],
        Op::Mul => [
            "You multiplied",
            "Has multiplicado",
            "Biderkatu egin duzu",
            "Has multiplicat",
            "Multiplicaches",
        ],
    };
    let (en, es, eu, ca, gl) = (d[0], d[1], d[2], d[3], d[4]);
    l5!(
        "{en} ({wrong}), but the sign is {sign}: {right}.",
        "{es} ({wrong}), pero el signo es {sign}: {right}.",
        "{eu} ({wrong}), baina ikurra {sign} da: {right}.",
        "{ca} ({wrong}), però el signe és {sign}: {right}.",
        "{gl} ({wrong}), pero o signo é {sign}: {right}.",
    )
}

/// Worked steps in order: "first 6 ÷ 6 = 1, then 3 − 1 = 2".
pub(crate) fn in_order(steps: &[String]) -> L10n {
    let words: [(&str, &str); 5] = [
        ("first", "then"),
        ("primero", "después"),
        ("lehenik", "gero"),
        ("primer", "després"),
        ("primeiro", "despois"),
    ];
    let mut out = words.map(|(first, then)| {
        let mut s = String::new();
        for (i, st) in steps.iter().enumerate() {
            if i == 0 {
                if steps.len() > 1 {
                    s.push_str(first);
                    s.push(' ');
                }
            } else {
                s.push_str(", ");
                s.push_str(then);
                s.push(' ');
            }
            s.push_str(st);
        }
        s
    });
    let [en, es, eu, ca, gl] = std::mem::take(&mut out);
    L10n::new(en, es, eu, ca, gl)
}

pub(crate) fn off_by_one(chain: &str) -> L10n {
    l5!(
        "Almost! You are 1 away. Count again carefully: {chain}.",
        "¡Casi! Hay 1 de diferencia. Vuelve a contar con cuidado: {chain}.",
        "Ia-ia! 1eko aldea dago. Zenbatu berriro, arretaz: {chain}.",
        "Gairebé! Hi ha 1 de diferència. Torna a comptar amb compte: {chain}.",
        "Case! Hai 1 de diferenza. Volve contar con coidado: {chain}.",
    )
}

pub(crate) fn off_by_ten(g: &str, chain: &str) -> L10n {
    l5!(
        "Look at the tens again: {g} is 10 away from the answer. {chain}.",
        "Revisa las decenas: {g} está a 10 del resultado. {chain}.",
        "Begiratu berriro hamarrekoei: {g} eta emaitzaren artean 10eko aldea dago. {chain}.",
        "Revisa les desenes: {g} és a 10 del resultat. {chain}.",
        "Revisa as decenas: {g} está a 10 do resultado. {chain}.",
    )
}

pub(crate) fn transposed(a: &str, g: &str) -> L10n {
    l5!(
        "The digits are right but in the wrong order: it is {a}, not {g}. Check which digit goes in each place.",
        "Las cifras están bien, pero en otro orden: es {a}, no {g}. Revisa qué cifra va en cada lugar.",
        "Zifrak zuzenak dira, baina beste ordena batean: {a} da, ez {g}. Begiratu zifra bakoitza zein tokitan doan.",
        "Les xifres són bones, però en un altre ordre: és {a}, no {g}. Revisa quina xifra va a cada lloc.",
        "As cifras están ben, pero noutra orde: é {a}, non {g}. Revisa que cifra vai en cada lugar.",
    )
}

pub(crate) fn decimal_place(chain: &str) -> L10n {
    l5!(
        "The digits are right, but the decimal point is in the wrong place. {chain}.",
        "Las cifras están bien, pero la coma decimal está en otro lugar. {chain}.",
        "Zifrak zuzenak dira, baina koma hamartarra beste toki batean dago. {chain}.",
        "Les xifres són bones, però la coma decimal és en un altre lloc. {chain}.",
        "As cifras están ben, pero a coma decimal está noutro lugar. {chain}.",
    )
}

pub(crate) fn inverted(chain: &str) -> L10n {
    l5!(
        "Numerator and denominator are swapped: {chain}.",
        "Has cambiado el numerador y el denominador: {chain}.",
        "Zenbakitzailea eta izendatzailea trukatu dituzu: {chain}.",
        "Has canviat el numerador i el denominador: {chain}.",
        "Cambiaches o numerador e o denominador: {chain}.",
    )
}

/// Digits of `v` reversed (only for numbers with at least two digits).
pub(crate) fn reversed(v: i64) -> Option<i64> {
    if v < 10 || v % 10 == 0 {
        return None;
    }
    v.to_string().chars().rev().collect::<String>().parse().ok()
}

/// Generic integer slips: off by one, off by ten, swapped digits.
pub(crate) fn slips(out: &mut Vec<Cand>, ans: i64, chain: &str) {
    for d in [1, -1] {
        out.push(Cand::int("off_by_one", ans + d, off_by_one(chain)));
    }
    if ans.abs() >= 10 {
        for d in [10, -10] {
            out.push(Cand::int(
                "off_by_ten",
                ans + d,
                off_by_ten(&n(ans + d), chain),
            ));
        }
    }
    if let Some(r) = reversed(ans) {
        out.push(Cand::int(
            "digit_transposition",
            r,
            transposed(&n(ans), &n(r)),
        ));
    }
}

/// The "right value, not in lowest terms" message (the separate lowest-terms rule).
fn not_lowest(given: &Given, answer: &str) -> L10n {
    let g = given.raw.replace('-', "\u{2212}");
    let a = answer.replace('-', "\u{2212}");
    if given.raw.contains(['.', ',']) {
        return l5!(
            "{g} has the right value, but the question asks for a fraction in lowest terms: {a}.",
            "{g} tiene el valor correcto, pero se pide una fracción irreducible: {a}.",
            "{g} balio zuzena da, baina zatiki laburtezin bat eskatzen da: {a}.",
            "{g} té el valor correcte, però es demana una fracció irreductible: {a}.",
            "{g} ten o valor correcto, pero pídese unha fracción irredutible: {a}.",
        );
    }
    let parts: Vec<i64> = given
        .raw
        .replace('\u{2212}', "-")
        .split(['/', ':'])
        .filter_map(|p| p.trim().trim_start_matches(['-', '+']).parse().ok())
        .collect();
    match parts.as_slice() {
        [x, y] if gcd(*x, *y) > 1 => {
            let f = gcd(*x, *y);
            l5!(
                "{g} has the right value, but it can still be simplified: {x} and {y} can both be divided by {f}. Keep going until no number divides both: {a}.",
                "{g} tiene el valor correcto, pero todavía se puede simplificar: {x} y {y} se pueden dividir entre {f}. Sigue hasta que ningún número divida a los dos: {a}.",
                "{g} balio zuzena da, baina oraindik sinplifika daiteke: {x} eta {y} zenbakiek zatitzaile komun bat dute oraindik, {f}. Jarraitu, zatitzaile komunik geratzen ez den arte: {a}.",
                "{g} té el valor correcte, però encara es pot simplificar: {x} i {y} es poden dividir entre {f}. Continua fins que cap nombre no els divideixi tots dos: {a}.",
                "{g} ten o valor correcto, pero aínda se pode simplificar: {x} e {y} pódense dividir entre {f}. Continúa ata que ningún número divida os dous: {a}.",
            )
        }
        _ => l5!(
            "{g} has the right value, but it is not in lowest terms: {a}.",
            "{g} tiene el valor correcto, pero no es irreducible: {a}.",
            "{g} balio zuzena da, baina ez da laburtezina: {a}.",
            "{g} té el valor correcte, però no és irreductible: {a}.",
            "{g} ten o valor correcto, pero non é irredutible: {a}.",
        ),
    }
}

/// Candidates for a problem, most specific first.
fn candidates(skill_key: &str, p: &Problem, given: &Given) -> Vec<Cand> {
    let mut out = Vec::new();
    numbers::candidates(skill_key, p, given, &mut out);
    fractions::candidates(p, given, &mut out);
    percent::candidates(p, given, &mut out);
    integers::candidates(p, given, &mut out);
    world7::candidates(p, given, &mut out);
    world8::candidates(p, given, &mut out);
    world9::candidates(p, given, &mut out);
    world10::candidates(p, given, &mut out);
    world11::candidates(p, given, &mut out);
    stats::candidates(p, given, &mut out);
    extra::candidates(p, given, &mut out);
    triangles::candidates(p, given, &mut out);
    problems::candidates(p, given, &mut out);
    coords::candidates(p, given, &mut out);
    explog::candidates(p, given, &mut out);
    advcalc::candidates(p, given, &mut out);
    logicmat::candidates(p, given, &mut out);
    algebra3::candidates(p, given, &mut out);
    functions::candidates(p, given, &mut out);
    linprog::candidates(p, given, &mut out);
    out
}

/// Diagnose a wrong answer. `None` when the answer is correct, malformed, or no heuristic fits.
pub fn diagnose(q: &QuestionView, given: &str) -> Option<Diagnosis> {
    // Interactive questions (cycle 21) have no mistake heuristics.
    if q.input.is_interactive() {
        return None;
    }
    if check_answer_tol(
        q.input,
        q.lowest_terms,
        q.answer,
        given,
        q.choices,
        q.tolerance,
    ) != Ok(false)
    {
        return None;
    }
    let problem = problem::parse_full(q.skill_key, q.expression, q.prompt_en, q.figure)?;
    let correct = problem.answer_among(q.choices)?;
    // Only trust the parse if it reproduces the stored answer.
    let stored_ok = match &correct {
        Ans::Text(t) => {
            norm_text(&t.trim().to_lowercase()) == norm_text(&q.answer.trim().to_lowercase())
        }
        _ => correct.value().is_some() && correct.value() == given_value(q.answer),
    };
    if !stored_ok {
        return None;
    }
    let g = Given::new(given);
    if q.lowest_terms && g.value.is_some() && g.value == correct.value() {
        return Some(Diagnosis {
            code: "not_lowest_terms",
            message: not_lowest(&g, q.answer),
        });
    }
    let correct_val = match &correct {
        Ans::Text(t) => Val::Text(t.clone()),
        other => Val::Num(other.value()?),
    };
    // A mistake that gives (about) the right answer is no mistake.
    let same_as_correct = |v: &Val| match (v, &correct_val) {
        (Val::Approx(r, tol), Val::Num(c)) => within(*c, *r, *tol),
        (a, b) => a == b,
    };
    candidates(q.skill_key, &problem, &g)
        .into_iter()
        .find(|c| !same_as_correct(&c.val) && g.matches(&c.val))
        .map(|c| Diagnosis {
            code: c.code,
            message: c.msg,
        })
}

/// Codes of the mistakes a (new) question makes possible — best effort, for "Fix my mistakes"
/// (cycle 16). Choice questions: the codes of their wrong choices' diagnoses. Typed questions:
/// the codes of the heuristics' candidates (computed without an answer) whose value differs
/// from the right one, plus `not_lowest_terms` when lowest terms are required.
pub fn possible_codes(q: &QuestionView) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if q.input.is_interactive() {
        return out;
    }
    if q.input == Input::Choice {
        for c in q.choices.unwrap_or_default() {
            if let Some(d) = diagnose(q, c) {
                out.push(d.code);
            }
        }
    } else if let Some(problem) =
        problem::parse_full(q.skill_key, q.expression, q.prompt_en, q.figure)
    {
        let correct = problem.answer().and_then(|a| match a {
            Ans::Text(t) => Some(Val::Text(t)),
            other => other.value().map(Val::Num),
        });
        if q.lowest_terms {
            out.push("not_lowest_terms");
        }
        for c in candidates(q.skill_key, &problem, &Given::new("")) {
            let same = match (&c.val, &correct) {
                (Val::Approx(r, tol), Some(Val::Num(v))) => within(*v, *r, *tol),
                (v, Some(k)) => v == k,
                (_, None) => false,
            };
            if !same {
                out.push(c.code);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Every diagnosis code the heuristics can produce (documented in docs/API.md).
#[cfg_attr(not(test), allow(dead_code))]
pub const CODES: &[&str] = &[
    "off_by_one",
    "off_by_ten",
    "wrong_direction",
    "counted_by_ones",
    "skipped_step",
    "sign_reversed",
    "biggest_smallest_swapped",
    "ignored_sign",
    "place_confused",
    "whole_number_not_digit",
    "wrong_operation",
    "forgot_carry",
    "carry_written",
    "smaller_from_larger",
    "forgot_borrow",
    "digit_transposition",
    "times_off_by_one",
    "partial_product",
    "remainder_quotient_swapped",
    "remainder_too_big",
    "fraction_inverted",
    "shaded_unshaded_swapped",
    "part_over_part",
    "added_instead_of_multiplying",
    "divided_one_term",
    "not_lowest_terms",
    "compared_numerators_only",
    "bigger_denominator_bigger",
    "added_numerators_and_denominators",
    "no_common_denominator",
    "fraction_bar_as_point",
    "decimal_place",
    "wrong_power_of_ten",
    "percent_as_number",
    "complement",
    "only_the_change",
    "wrong_base",
    "ratio_reversed",
    "divided_wrong_way",
    "wrong_sign",
    "subtracting_negative",
    "left_to_right",
    "ignored_brackets",
    "multiplied_base_exponent",
    "power_zero_or_one",
    "exponent_off_by_one",
    "halved_instead_of_root",
    "juxtaposed_digits",
    "squared_negative",
    "combined_unlike_terms",
    "moved_without_sign_change",
    "divided_one_side",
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
    "sum_product_confused",
    "forgot_middle_term",
    "forgot_negative_root",
    "root_sign_flipped",
    "rise_run_swapped",
    "slope_intercept_confused",
    "intercept_sign_error",
    "composition_order",
    "solved_for_other_variable",
    "sin_cos_swapped",
    "wrong_trig_ratio",
    "degrees_radians_confused",
    "multiply_divide_swapped",
    "cosine_rule_sign",
    "sine_rule_inverted",
    "zero_over_zero",
    "exponent_not_reduced",
    "forgot_power_factor",
    "constant_not_dropped",
    "function_not_derivative",
    "max_min_swapped",
    "forgot_lower_limit",
    "limits_swapped",
    "antiderivative_not_divided",
    "differentiated_instead",
    "median_not_sorted",
    "mean_wrong_count",
    "mode_median_confused",
    "range_is_max",
    "probability_as_count",
    "added_not_multiplied",
    "replacement_ignored",
    "used_angle",
    "counted_coins",
    "cents_not_carried",
    "hour_hand_rounded",
    "clock_hands_swapped",
    "hour_not_changed",
    "time_as_decimal",
    "wrong_conversion_factor",
    "converted_wrong_way",
    "reflected_wrong_axis",
    "translated_wrong_way",
    "rotated_wrong_way",
    "coordinates_swapped",
    "geometric_as_arithmetic",
    "first_term_as_coefficient",
    "midpoint_not_halved",
    "midpoint_half_difference",
    "endpoint_as_midpoint",
    "endpoint_half_step",
    "perpendicular_not_reciprocal",
    "perpendicular_not_negated",
    "parallel_perpendicular_confused",
    "centre_sign_flipped",
    "radius_squared",
    "vector_reversed",
    "dot_cross_multiplied",
    "exponents_multiplied",
    "exponents_divided",
    "power_exponents_added",
    "negative_exponent_negated",
    "log_as_quotient",
    "log_base_argument_swapped",
    "log_product_added",
    "log_quotient_subtracted",
    "exponent_equation_divided",
    "base_not_rewritten",
    "log_equation_multiplied",
    "linear_instead_of_exponential",
    "simple_instead_of_compound",
    "factor_as_rate",
    "sum_not_halved",
    "nth_term_as_sum",
    "terms_miscounted",
    "infinite_sum_plus_r",
    "derivatives_multiplied",
    "product_rule_term_missing",
    "product_rule_subtracted",
    "quotient_numerator_added",
    "quotient_numerator_reversed",
    "denominator_not_squared",
    "derivatives_divided",
    "chain_inner_missing",
    "root_half_missing",
    "root_derived_like_log",
    "power_rule_on_exponential",
    "integrated_instead",
    "infeasible_root",
    "optimum_x_value_confused",
    "wall_side_fenced",
    "signed_area_net",
    "negative_area",
    "only_one_curve",
    "constant_of_integration_missing",
    "initial_value_as_constant",
    "exponent_coefficient_swapped",
    "union_intersection_swapped",
    "difference_reversed",
    "complement_not_taken",
    "overlap_double_counted",
    "triple_overlap_missed",
    "neither_confused",
    "region_not_subtracted",
    "implication_false_antecedent",
    "or_as_exclusive",
    "negation_ignored",
    "biconditional_as_implication",
    "de_morgan_not_flipped",
    "converse_confused",
    "inverse_confused",
    "subtraction_reversed",
    "scalar_added",
    "entry_indices_swapped",
    "transpose_index_kept",
    "scalar_missed",
    "entrywise_product",
    "factors_commuted",
    "row_times_row",
    "product_size_inner",
    "product_defined_confused",
    "det_diagonals_added",
    "det_sign_reversed",
    "cofactor_signs_ignored",
    "inverse_not_divided",
    "inverse_swap_missing",
    "inverse_signs_missing",
    "cramer_unknowns_swapped",
    "cramer_inverted",
    // Cycle 37: triangle angle sum.
    "subtracted_one_angle",
    "known_angles_added",
    "isosceles_apex_base_confused",
    "interior_for_exterior",
    "angle_instead_of_x",
    "angle_sum_check",
    // Cycle 45: everyday word problems.
    "stopped_early",
    "extra_number_used",
    "other_part",
    "doubled_sum_given",
    "equations_subtracted",
    "right_side_missed",
    "ruffini_root_sign",
    "ruffini_subtracted",
    "quotient_degree_kept",
    "not_a_root",
    "zero_root_missed",
    "degree_as_count",
    "negative_square_counted",
    "t_instead_of_x",
    "x_instead_of_t",
    "substitution_wrong_power",
    "numerator_for_denominator",
    "one_denominator_only",
    "denominators_added",
    "excluded_value_kept",
    "valid_solution_given",
    "bracket_not_distributed",
    "inner_value_given",
    "false_solution_kept",
    "forgot_to_square",
    "root_not_isolated",
    "condition_ignored",
    // Cycle 48: the study of functions.
    "domain_denominator",
    "one_condition_only",
    "domain_end_point",
    "inequality_reversed",
    "axes_confused",
    "denominator_for_numerator",
    "infinity_sign",
    "side_limit_finite",
    "degrees_misread",
    "constant_terms_divided",
    "hole_as_asymptote",
    "asymptotes_swapped",
    "oblique_constant_missed",
    "quotient_not_divided",
    "growth_reversed",
    "stationary_confused",
    "wrong_interval",
    "curvature_reversed",
    "no_sign_change",
    "first_derivative_for_second",
    "graph_feature_missed",
    "statement_false",
    "limits_not_crossings",
    "integral_order_reversed",
    "curves_added",
    // Cycle 49: linear programming.
    "half_plane_side",
    "border_forgotten",
    "border_line_wrong",
    "border_misplaced",
    "solution_given",
    "one_inequality_missed",
    "vertex_not_checked",
    "not_a_vertex",
    "not_best_vertex",
    "constraint_reversed",
    "coefficients_swapped",
    "coefficients_ignored",
];

/// Parse helper for answers like "4 < √20 < 5": the lower bound.
pub(crate) fn between_low(text: &str) -> Option<i64> {
    let (lo, _) = text.split_once('<')?;
    lo.trim().parse().ok()
}

#[cfg(test)]
mod tests;
