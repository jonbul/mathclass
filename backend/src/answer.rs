//! Parsing and comparison of user answers.
//!
//! Accepted numeric forms: integers (`12`, `-3`, `+4`), decimals with `.` or `,`
//! (`1.5`, `-0,25`), and fractions `a/b` (`3/4`, `-6/8`, `6/-8`), compared by value.
//! Non-numeric answers (e.g. `<`, `>`, `=`) are compared as trimmed, case-insensitive text.
//! Ratio answers are `a:b` (positive whole numbers), compared in lowest terms.
//! Clock times are `h:mm` (compared on a 12-hour face) and points `(x, y)` (cycle 26).
//! `check_answer` applies the per-question rules (input type, lowest-terms flag, choices).

/// An exact rational number in lowest terms with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    pub num: i128,
    pub den: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Ratio {
    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let g = gcd(num, den).max(1);
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 {
            n = -n;
            d = -d;
        }
        Some(Self { num: n, den: d })
    }
}

/// Max significant characters in a number; keeps everything far away from i128 overflow.
const MAX_DIGITS: usize = 18;

/// Parse an integer or decimal (`.` or `,` as separator), with optional sign.
fn parse_decimal(s: &str) -> Option<Ratio> {
    let s = s.trim();
    let (neg, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let body = body.trim_start();
    if body.is_empty() {
        return None;
    }
    let (int_part, frac_part) = match body.find(['.', ',']) {
        Some(i) => (&body[..i], &body[i + 1..]),
        None => (body, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        return None;
    }
    let all_digits = |p: &str| p.chars().all(|c| c.is_ascii_digit());
    if !all_digits(int_part) || !all_digits(frac_part) {
        return None;
    }
    let int_part = int_part.trim_start_matches('0');
    let frac_part = frac_part.trim_end_matches('0');
    if int_part.len() + frac_part.len() > MAX_DIGITS {
        return None;
    }
    let digits = format!("{int_part}{frac_part}");
    let mut num: i128 = if digits.is_empty() {
        0
    } else {
        digits.parse().ok()?
    };
    if neg {
        num = -num;
    }
    let den = 10i128.pow(frac_part.len() as u32);
    Ratio::new(num, den)
}

/// Parse a numeric answer into an exact rational.
pub fn parse_number(input: &str) -> Option<Ratio> {
    let s = input.trim();
    if s.is_empty() || s.len() > 64 {
        return None;
    }
    // Unicode minus sign → ASCII.
    let s = s.replace('\u{2212}', "-");
    match s.split_once('/') {
        Some((a, b)) => {
            let a = parse_decimal(a)?;
            let b = parse_decimal(b)?;
            if b.num == 0 {
                return None;
            }
            // (a.num/a.den) / (b.num/b.den)
            Ratio::new(a.num.checked_mul(b.den)?, a.den.checked_mul(b.num)?)
        }
        None => parse_decimal(&s),
    }
}

fn normalize_text(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Whether `given` is an acceptable answer for `expected`.
pub fn answers_match(expected: &str, given: &str) -> bool {
    match (parse_number(expected), parse_number(given)) {
        (Some(a), Some(b)) => a == b,
        _ => {
            let g = normalize_text(given);
            !g.is_empty() && normalize_text(expected) == g
        }
    }
}

/// What kind of answer a question expects (sent to the UI as `input`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Integer,
    Decimal,
    Fraction,
    Ratio,
    /// A clock time `h:mm` (cycle 26), see [`parse_time`].
    Time,
    /// Coordinates `(x, y)` (cycle 26), see [`parse_point`].
    Point,
    /// A whole matrix `[[a, b], [c, d]]` (cycle 30), see [`parse_matrix`].
    Matrix,
    Choice,
    /// Interactive kinds (cycle 21): `input` = `kind`, see `crate::interactive`.
    Match,
    Order,
    NumberLine,
}

impl Input {
    pub fn as_str(self) -> &'static str {
        match self {
            Input::Integer => "integer",
            Input::Decimal => "decimal",
            Input::Fraction => "fraction",
            Input::Ratio => "ratio",
            Input::Time => "time",
            Input::Point => "point",
            Input::Matrix => "matrix",
            Input::Choice => "choice",
            Input::Match => "match",
            Input::Order => "order",
            Input::NumberLine => "number_line",
        }
    }

    /// One of the interactive kinds (cycle 21).
    pub fn is_interactive(self) -> bool {
        matches!(self, Input::Match | Input::Order | Input::NumberLine)
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "integer" => Input::Integer,
            "decimal" => Input::Decimal,
            "fraction" => Input::Fraction,
            "ratio" => Input::Ratio,
            "time" => Input::Time,
            "point" => Input::Point,
            "matrix" => Input::Matrix,
            "choice" => Input::Choice,
            "match" => Input::Match,
            "order" => Input::Order,
            "number_line" => Input::NumberLine,
            _ => return None,
        })
    }
}

/// A whole number written only with ASCII digits (no sign, no separator).
fn parse_whole(s: &str) -> Option<i128> {
    let s = s.trim();
    if s.is_empty() || s.len() > MAX_DIGITS || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Parse a ratio `a:b` of positive whole numbers (spaces around the parts are allowed).
pub fn parse_ratio(input: &str) -> Option<(i128, i128)> {
    let (a, b) = input.trim().split_once(':')?;
    let (a, b) = (parse_whole(a)?, parse_whole(b)?);
    (a > 0 && b > 0).then_some((a, b))
}

/// Parse a clock time `h:mm` / `hh:mm` (hours 0–23, exactly two minute digits 00–59, spaces
/// around allowed) into minutes past 12 o'clock on a 12-hour face (0..720): `3:05`, `03:05` and
/// `15:05` are all 185; `12:10` and `0:10` are 10.
pub fn parse_time(input: &str) -> Option<i64> {
    let (h, m) = input.trim().split_once(':')?;
    let (h, m) = (h.trim(), m.trim());
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !digits(h) || h.len() > 2 || !digits(m) || m.len() != 2 {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some((h % 12) * 60 + m)
}

/// A clock time `h:mm` (h = 1–12) from minutes past 12 o'clock (wraps around the face).
pub fn time_str(minutes: i64) -> String {
    let m = minutes.rem_euclid(720);
    let h = m / 60;
    format!("{}:{:02}", if h == 0 { 12 } else { h }, m % 60)
}

/// One whole number of a point: digits with an optional `-`/`−`/`+` sign.
fn coord(s: &str) -> Option<i64> {
    let s = s.trim().replace('\u{2212}', "-");
    let (neg, body) = match s.strip_prefix('-') {
        Some(r) => (true, r.trim_start().to_string()),
        None => (false, s.strip_prefix('+').unwrap_or(&s).to_string()),
    };
    if body.is_empty() || body.len() > 6 || !body.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = body.parse().ok()?;
    Some(if neg { -v } else { v })
}

/// Parse coordinates `(x, y)`: two whole numbers separated by `,` or `;`, optionally in
/// brackets, spaces allowed, `-` or `−` for negatives.
pub fn parse_point(input: &str) -> Option<(i64, i64)> {
    let s = input.trim();
    let inner = match (s.strip_prefix('('), s.ends_with(')')) {
        (Some(rest), true) => rest.strip_suffix(')')?,
        (None, false) => s,
        _ => return None,
    };
    let (a, b) = inner.split_once([',', ';'])?;
    Some((coord(a)?, coord(b)?))
}

/// `(x, y)` in ASCII (the form of `correct_answer`).
pub fn point_str(x: i64, y: i64) -> String {
    format!("({x}, {y})")
}

/// Largest matrix side accepted (world 16 uses 2 × 2 up to 3 × 3).
pub const MAX_MATRIX_SIDE: usize = 3;

/// A matrix of exact values, row by row.
pub type Matrix = Vec<Vec<Ratio>>;

/// The 400 `validation_error` message for a matrix cell written as a fraction with denominator 0
/// (`1/0`); documented in docs/API.md, "Matrix answers".
pub const MATRIX_ZERO_DENOMINATOR: &str =
    "a matrix cell has a zero denominator: a fraction cannot have 0 at the bottom";

/// Whether a matrix answer contains a fraction `a/0` (a zero denominator).
pub fn matrix_zero_denominator(input: &str) -> bool {
    input
        .replace('\u{2212}', "-")
        .split(|c: char| "[],;".contains(c))
        .any(|tok| {
            let tok: String = tok.split_whitespace().collect();
            tok.split_once('/').is_some_and(|(_, d)| {
                !d.is_empty()
                    && d.chars().all(|c| c.is_ascii_digit() || c == '.')
                    && d.chars().any(|c| c.is_ascii_digit())
                    && d.chars().all(|c| c == '0' || c == '.')
            })
        })
}

/// One matrix cell: a whole number, a fraction `a/b` or a decimal with `.` (never `,`).
fn matrix_cell(s: &str) -> Option<Ratio> {
    let s = s.trim();
    if s.is_empty() || s.contains(',') {
        return None;
    }
    parse_number(s)
}

/// Parse a matrix answer (cycle 30, docs/API.md "Matrix answers"). Canonical form
/// `[[1, -2], [3/5, 4]]`; lenient: spaces anywhere, U+2212 minus, outer brackets optional, rows
/// also separated by `;`, cells by spaces when a row has no comma. Every row must have the same
/// length (at most [`MAX_MATRIX_SIDE`] rows and columns). A single row is returned as written
/// (see [`reshape`]).
pub fn parse_matrix(input: &str) -> Option<Matrix> {
    let s = input.trim().replace('\u{2212}', "-");
    if s.is_empty() || s.len() > 64 {
        return None;
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_digit() || " \t[],;/.-+".contains(c))
    {
        return None;
    }
    // Brackets must balance and nest at most two deep.
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        if !(0..=2).contains(&depth) {
            return None;
        }
    }
    if depth != 0 {
        return None;
    }
    // A closing bracket ends a row; `;` too.
    let flat = s.replace(']', ";").replace('[', "");
    let rows: Vec<&str> = flat
        .split(';')
        .map(|r| {
            r.trim()
                .trim_matches(|c: char| c == ',' || c.is_whitespace())
        })
        .filter(|r| !r.is_empty())
        .collect();
    if rows.is_empty() || rows.len() > MAX_MATRIX_SIDE * MAX_MATRIX_SIDE {
        return None;
    }
    let mut out: Matrix = Vec::new();
    for r in rows {
        let cells: Vec<&str> = if r.contains(',') {
            r.split(',').collect()
        } else {
            r.split_whitespace().collect()
        };
        let row: Option<Vec<Ratio>> = cells.into_iter().map(matrix_cell).collect();
        out.push(row?);
    }
    let cols = out[0].len();
    if cols == 0 || out.iter().any(|r| r.len() != cols) {
        return None;
    }
    Some(out)
}

/// `m` read as a `rows × cols` matrix: as it is, or a single row of `rows × cols` cells read row
/// by row. `None` for any other size.
pub fn reshape(m: Matrix, rows: usize, cols: usize) -> Option<Matrix> {
    if m.len() == rows && m.iter().all(|r| r.len() == cols) {
        return Some(m);
    }
    if m.len() == 1 && m[0].len() == rows * cols && rows > 1 {
        return Some(m[0].chunks(cols).map(<[Ratio]>::to_vec).collect());
    }
    None
}

/// A cell in ASCII (`-7/10`, `3`).
fn cell_str(r: Ratio) -> String {
    if r.den == 1 {
        r.num.to_string()
    } else {
        format!("{}/{}", r.num, r.den)
    }
}

/// The canonical matrix string `[[1, -2], [3/5, 4]]` (ASCII minus, lowest terms).
pub fn matrix_str(m: &[Vec<Ratio>]) -> String {
    let rows: Vec<String> = m
        .iter()
        .map(|r| {
            let c: Vec<String> = r.iter().map(|v| cell_str(*v)).collect();
            format!("[{}]", c.join(", "))
        })
        .collect();
    format!("[{}]", rows.join(", "))
}

/// Whether a numeric answer is written in lowest terms: a whole number (`3`, `-2`) or a
/// fraction of whole numbers with no common factor (`2/3`, `-5/4`, `2/1`). Decimals and
/// reducible fractions (`4/6`) are not.
pub fn is_lowest_terms(given: &str) -> bool {
    let s = given.trim().replace('\u{2212}', "-");
    let unsigned = |p: &str| {
        let p = p.trim();
        let p = p
            .strip_prefix('-')
            .or_else(|| p.strip_prefix('+'))
            .unwrap_or(p);
        parse_whole(p)
    };
    match s.split_once('/') {
        Some((a, b)) => match (unsigned(a), unsigned(b)) {
            (Some(a), Some(b)) => b != 0 && gcd(a, b) == 1,
            _ => false,
        },
        None => unsigned(&s).is_some(),
    }
}

/// Validate `given` for a question and say whether it is correct.
///
/// `Err(message)` means the answer is malformed for this question (the API returns 400 and the
/// question is not consumed):
/// * choice: must be one of `choices`;
/// * ratio: must be `a:b` with positive whole numbers;
/// * decimal: a number without `/`;
/// * integer / fraction: any number (fractions and decimals are compared by value).
///
/// With `lowest_terms`, a correct value must also be fully reduced (`4/6` is wrong for 2/3,
/// `6:4` is wrong for 3:2).
#[cfg(test)]
pub fn check_answer(
    input: Input,
    lowest_terms: bool,
    expected: &str,
    given: &str,
    choices: Option<&[String]>,
) -> Result<bool, &'static str> {
    check_answer_tol(input, lowest_terms, expected, given, choices, None)
}

/// Whether `a` and `b` differ by at most `tol` (exact rational arithmetic).
pub fn within(a: Ratio, b: Ratio, tol: Ratio) -> bool {
    // |a − b| ≤ tol  ⇔  |a.num·b.den − b.num·a.den| · tol.den ≤ tol.num · a.den · b.den
    let diff = a.num * b.den - b.num * a.den;
    let lhs = diff.abs().checked_mul(tol.den);
    let rhs = tol
        .num
        .checked_mul(a.den)
        .and_then(|x| x.checked_mul(b.den));
    matches!((lhs, rhs), (Some(l), Some(r)) if l <= r)
}

/// [`check_answer`] with an optional numeric `tolerance` (a decimal string such as `"0.05"`):
/// a number within `tolerance` of `expected` is correct (see docs/API.md, "Rounding and
/// tolerance"). Choice and ratio questions ignore it.
pub fn check_answer_tol(
    input: Input,
    lowest_terms: bool,
    expected: &str,
    given: &str,
    choices: Option<&[String]>,
    tolerance: Option<&str>,
) -> Result<bool, &'static str> {
    match input {
        // Dispatched before any numeric parsing: index lists such as "1,0" are not numbers.
        Input::Match | Input::Order | Input::NumberLine => {
            crate::interactive::check(input.as_str(), choices, expected, given)
        }
        Input::Choice => {
            let valid = choices.is_some_and(|c| c.iter().any(|c| answers_match(c, given)));
            if !valid {
                return Err("answer must be one of the choices");
            }
            Ok(answers_match(expected, given))
        }
        Input::Time => {
            let g = parse_time(given).ok_or("answer must be a time like 3:05")?;
            Ok(parse_time(expected) == Some(g))
        }
        Input::Point => {
            let g = parse_point(given).ok_or("answer must be coordinates like (3, -2)")?;
            Ok(parse_point(expected) == Some(g))
        }
        Input::Matrix => {
            let Some(e) = parse_matrix(expected) else {
                return Ok(false);
            };
            let (rows, cols) = (e.len(), e[0].len());
            let g = parse_matrix(given)
                .and_then(|m| reshape(m, rows, cols))
                .ok_or(if matrix_zero_denominator(given) {
                    MATRIX_ZERO_DENOMINATOR
                } else {
                    match (rows, cols) {
                        (2, 2) => "answer must be a 2 × 2 matrix like [[1, 2], [3, 4]]",
                        (2, 3) => "answer must be a 2 × 3 matrix like [[1, 2, 3], [4, 5, 6]]",
                        (3, 2) => "answer must be a 3 × 2 matrix like [[1, 2], [3, 4], [5, 6]]",
                        (3, 3) => {
                            "answer must be a 3 × 3 matrix like [[1, 2, 3], [4, 5, 6], [7, 8, 9]]"
                        }
                        _ => "answer must be a matrix like [[1, 2], [3, 4]]",
                    }
                })?;
            Ok(g == e)
        }
        Input::Ratio => {
            let (a, b) = parse_ratio(given).ok_or("answer must be a ratio like 3:2")?;
            let Some((c, d)) = parse_ratio(expected) else {
                return Ok(false);
            };
            let same = a
                .checked_mul(d)
                .is_some_and(|x| Some(x) == b.checked_mul(c));
            Ok(same && (!lowest_terms || gcd(a, b) == 1))
        }
        Input::Integer | Input::Decimal | Input::Fraction => {
            let value = parse_number(given).ok_or("answer must be a number")?;
            if input == Input::Decimal && given.contains('/') {
                return Err("answer must be a decimal number");
            }
            let same = match (parse_number(expected), tolerance.and_then(parse_number)) {
                (Some(e), Some(t)) => within(value, e, t),
                (e, _) => e == Some(value),
            };
            Ok(same && (!lowest_terms || is_lowest_terms(given)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Option<Ratio> {
        Ratio::new(n, d)
    }

    #[test]
    fn integers() {
        assert_eq!(parse_number("12"), r(12, 1));
        assert_eq!(parse_number("  12 "), r(12, 1));
        assert_eq!(parse_number("-3"), r(-3, 1));
        assert_eq!(parse_number("+4"), r(4, 1));
        assert_eq!(parse_number("007"), r(7, 1));
        assert_eq!(parse_number("0"), r(0, 1));
        assert_eq!(parse_number("−5"), r(-5, 1));
    }

    #[test]
    fn decimals() {
        assert_eq!(parse_number("1.5"), r(3, 2));
        assert_eq!(parse_number("1,5"), r(3, 2));
        assert_eq!(parse_number("-0,25"), r(-1, 4));
        assert_eq!(parse_number(".5"), r(1, 2));
        assert_eq!(parse_number("2."), r(2, 1));
        assert_eq!(parse_number("2.50"), r(5, 2));
    }

    #[test]
    fn fractions() {
        assert_eq!(parse_number("3/4"), r(3, 4));
        assert_eq!(parse_number("6/8"), r(3, 4));
        assert_eq!(parse_number("-6/8"), r(-3, 4));
        assert_eq!(parse_number("6/-8"), r(-3, 4));
        assert_eq!(parse_number(" 10 / 5 "), r(2, 1));
        assert_eq!(parse_number("1/0"), None);
    }

    #[test]
    fn invalid() {
        for s in [
            "", " ", "abc", "1a", "1.2.3", "--1", "1/2/3", "/", "-", ".", "1e5", "1 000",
        ] {
            assert_eq!(parse_number(s), None, "{s:?} should not parse");
        }
        // Huge numbers are rejected rather than overflowing.
        assert_eq!(parse_number(&"9".repeat(40)), None);
        assert_eq!(
            parse_number("999999999999999999/0.000000000000000001"),
            r(999999999999999999i128 * 1_000_000_000_000_000_000i128, 1)
        );
    }

    #[test]
    fn comparison() {
        assert!(answers_match("12", "12"));
        assert!(answers_match("12", " 12.0 "));
        assert!(answers_match("0.5", "1/2"));
        assert!(answers_match("1/2", "0,5"));
        assert!(answers_match("3/4", "6/8"));
        assert!(answers_match("-3", "-3"));
        assert!(!answers_match("-3", "3"));
        assert!(!answers_match("12", "13"));
        assert!(!answers_match("12", "twelve"));
        assert!(answers_match("<", " < "));
        assert!(!answers_match("<", ">"));
        assert!(!answers_match("<", ""));
        assert!(answers_match("Yes", "yes"));
    }

    #[test]
    fn input_names_roundtrip() {
        for i in [
            Input::Integer,
            Input::Decimal,
            Input::Fraction,
            Input::Ratio,
            Input::Time,
            Input::Point,
            Input::Matrix,
            Input::Choice,
        ] {
            assert_eq!(Input::parse(i.as_str()), Some(i));
            assert!(!i.is_interactive());
        }
        assert_eq!(Input::parse("numeric"), None);
        assert_eq!(Input::Time.as_str(), "time");
        assert_eq!(Input::Point.as_str(), "point");
    }

    #[test]
    fn times_parse_on_a_12_hour_face() {
        assert_eq!(parse_time("3:05"), Some(185));
        assert_eq!(parse_time(" 03:05 "), Some(185));
        assert_eq!(parse_time("15:05"), Some(185));
        assert_eq!(parse_time("12:10"), Some(10));
        assert_eq!(parse_time("0:10"), Some(10));
        assert_eq!(parse_time("3 : 05"), Some(185));
        for bad in [
            "3.05", "3:5", "3:65", "305", "24:00", ":05", "3:", "-3:05", "3:055", "a:bc", "",
            "123:00", "3,05",
        ] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
        assert_eq!(time_str(185), "3:05");
        assert_eq!(time_str(10), "12:10");
        assert_eq!(time_str(720 + 70), "1:10");
        assert_eq!(time_str(-20), "11:40");
        for m in 0..720 {
            assert_eq!(parse_time(&time_str(m)), Some(m));
        }
        let t = |e: &str, g: &str| check_answer(Input::Time, false, e, g, None);
        assert_eq!(t("3:05", "15:05"), Ok(true));
        assert_eq!(t("3:05", "3:05"), Ok(true));
        assert_eq!(t("12:10", "0:10"), Ok(true));
        assert_eq!(t("3:05", "3:50"), Ok(false));
        assert_eq!(t("3:05", "4:05"), Ok(false));
        assert!(t("3:05", "3.05").is_err());
        assert!(t("3:05", "").is_err());
        assert!(t("3:05", "185").is_err());
    }

    #[test]
    fn points_parse() {
        assert_eq!(parse_point("(3, -2)"), Some((3, -2)));
        assert_eq!(parse_point("(3,-2)"), Some((3, -2)));
        assert_eq!(parse_point("3, -2"), Some((3, -2)));
        assert_eq!(parse_point(" ( −3 ; 2 ) "), Some((-3, 2)));
        assert_eq!(parse_point("(+4, 0)"), Some((4, 0)));
        assert_eq!(parse_point("(- 4, 0)"), Some((-4, 0)));
        for bad in [
            "(3, -2",
            "3, -2)",
            "(3 -2)",
            "(3, 2, 1)",
            "(1.5, 2)",
            "(a, 2)",
            "",
            "()",
            "(,2)",
            "3",
            "((3, 2))",
        ] {
            assert_eq!(parse_point(bad), None, "{bad}");
        }
        assert_eq!(point_str(3, -2), "(3, -2)");
        let p = |e: &str, g: &str| check_answer(Input::Point, false, e, g, None);
        assert_eq!(p("(3, -2)", "(3,−2)"), Ok(true));
        assert_eq!(p("(3, -2)", "(-2, 3)"), Ok(false));
        assert!(p("(3, -2)", "3").is_err());
        assert!(p("(3, -2)", "").is_err());
        // Choice questions with coordinates compare the choice strings.
        let ch: Vec<String> = ["(3, −2)", "(−2, 3)"].map(String::from).to_vec();
        assert_eq!(
            check_answer(Input::Choice, false, "(3, −2)", "(3, −2)", Some(&ch)),
            Ok(true)
        );
    }

    /// Cycle 30: matrix answers (docs/API.md "Matrix answers").
    #[test]
    fn matrices_parse_leniently_and_compare_by_value() {
        let r = |n, d| Ratio::new(n, d).unwrap();
        let m = parse_matrix("[[1, -2], [3/5, 4]]").unwrap();
        assert_eq!(m, vec![vec![r(1, 1), r(-2, 1)], vec![r(3, 5), r(4, 1)]]);
        assert_eq!(matrix_str(&m), "[[1, -2], [3/5, 4]]");
        for same in [
            "[[1,-2],[3/5,4]]",
            " [ [ 1 , −2 ] , [ 6/10 , 4 ] ] ",
            "1, -2; 0.6, 4",
            "1 -2; 3/5 4",
            "[1, -2; 3/5, 4]",
            "[[1, -2]; [3/5, 4]]",
            "[[+1, -2], [3/5, 4.0]]",
        ] {
            assert_eq!(parse_matrix(same).as_ref(), Some(&m), "{same}");
        }
        for bad in [
            "",
            "[[1, 2], [3]]",
            "[[1, 2], [3, x]]",
            "[[1, 2], [3, 4]",
            "[[[1, 2]]]",
            "[[1, 2],, [3, ]]",
            "1,5 2",
            "[[1/0, 2], [3, 4]]",
            "(1, 2)",
        ] {
            assert!(parse_matrix(bad).is_none(), "{bad}");
        }
        let c = |g: &str| check_answer(Input::Matrix, false, "[[1, -2], [3/5, 4]]", g, None);
        assert_eq!(c("[[1, -2], [3/5, 4]]"), Ok(true));
        assert_eq!(
            c("1, −2, 0.6, 4"),
            Ok(true),
            "a single row is read row by row"
        );
        assert_eq!(c("[[1, 2], [3/5, 4]]"), Ok(false));
        assert_eq!(c("[[1, 3/5], [-2, 4]]"), Ok(false));
        assert!(c("[[1, -2, 0], [3/5, 4, 0]]").is_err());
        assert!(c("[[1, -2], [3/5, ]]").is_err());
        assert!(c("5").is_err());
        assert!(c("abc").is_err());
        let w = check_answer(Input::Matrix, false, "[[1, 2, 3], [4, 5, 6]]", "1", None);
        assert_eq!(
            w,
            Err("answer must be a 2 × 3 matrix like [[1, 2, 3], [4, 5, 6]]")
        );
        assert!(!Input::Matrix.is_interactive());
        for bad in [
            "[[1/0, 2], [3, 4]]",
            "1, 2; 3, 4/0",
            "[[1, 2], [3, 4/ 0.0]]",
            "1/0",
        ] {
            assert_eq!(
                check_answer(Input::Matrix, false, "[[1, 2], [3, 4]]", bad, None),
                Err(MATRIX_ZERO_DENOMINATOR),
                "{bad}"
            );
        }
        assert_eq!(
            check_answer(
                Input::Matrix,
                false,
                "[[1, 2], [3, 4]]",
                "[[1/10, 2], [3, 4]]",
                None
            ),
            Ok(false)
        );
    }

    #[test]
    fn ratios_parse() {
        assert_eq!(parse_ratio("3:2"), Some((3, 2)));
        assert_eq!(parse_ratio(" 12 : 8 "), Some((12, 8)));
        for s in [
            "3", "3/2", "3:", ":2", "0:2", "2:0", "-3:2", "1.5:2", "3:2:1", "a:b", "",
        ] {
            assert_eq!(parse_ratio(s), None, "{s:?}");
        }
    }

    #[test]
    fn lowest_terms_forms() {
        for s in ["2/3", "-2/3", "−5/4", "3", "-7", "2/1", " 1 / 2 "] {
            assert!(is_lowest_terms(s), "{s:?}");
        }
        for s in ["4/6", "0.5", "1,5", "6/3", "2/0", "abc", "1/2/3", ""] {
            assert!(!is_lowest_terms(s), "{s:?}");
        }
    }

    #[test]
    fn check_lowest_terms_fraction() {
        let ok = |g| check_answer(Input::Fraction, true, "2/3", g, None);
        assert_eq!(ok("2/3"), Ok(true));
        assert_eq!(ok("4/6"), Ok(false), "equivalent but not reduced");
        assert_eq!(ok("8/12"), Ok(false));
        assert_eq!(ok("0.6666"), Ok(false));
        assert_eq!(ok("3/2"), Ok(false));
        assert!(ok("abc").is_err());
        // Without the flag any equivalent value is accepted.
        let any = |g| check_answer(Input::Fraction, false, "5/6", g, None);
        assert_eq!(any("10/12"), Ok(true));
        assert_eq!(any("5/6"), Ok(true));
        assert_eq!(
            check_answer(Input::Fraction, false, "1/2", "0.5", None),
            Ok(true)
        );
        // Lowest-terms decimal → fraction: the decimal itself is not accepted.
        assert_eq!(
            check_answer(Input::Fraction, true, "3/4", "0.75", None),
            Ok(false)
        );
        assert_eq!(
            check_answer(Input::Fraction, true, "3/4", "3/4", None),
            Ok(true)
        );
    }

    #[test]
    fn check_ratio() {
        let simp = |g| check_answer(Input::Ratio, true, "3:2", g, None);
        assert_eq!(simp("3:2"), Ok(true));
        assert_eq!(simp(" 3 : 2 "), Ok(true));
        assert_eq!(simp("6:4"), Ok(false), "not in lowest terms");
        assert_eq!(simp("2:3"), Ok(false));
        assert!(simp("3/2").is_err());
        assert!(simp("1.5").is_err());
        assert!(simp("0:1").is_err());
        let equiv = |g| check_answer(Input::Ratio, false, "3:2", g, None);
        assert_eq!(equiv("6:4"), Ok(true));
        assert_eq!(equiv("4:6"), Ok(false));
    }

    #[test]
    fn tolerance_accepts_only_close_answers() {
        let t = |g| check_answer_tol(Input::Decimal, false, "50.2", g, None, Some("0.1"));
        for ok in ["50.2", "50,24", "50.3", "50.1", "50.30"] {
            assert_eq!(t(ok), Ok(true), "{ok}");
        }
        for bad in ["50", "50.31", "50.09", "201", "-50.2"] {
            assert_eq!(t(bad), Ok(false), "{bad}");
        }
        assert!(t("abc").is_err());
        assert!(t("1/2").is_err());
        let p = |g| check_answer_tol(Input::Decimal, false, "7.2", g, None, Some("0.05"));
        assert_eq!(p("7.21"), Ok(true));
        assert_eq!(p("7.25"), Ok(true));
        assert_eq!(p("7.26"), Ok(false));
        assert_eq!(p("7.3"), Ok(false));
        // No tolerance: exact.
        assert_eq!(
            check_answer_tol(Input::Decimal, false, "7.2", "7.21", None, None),
            Ok(false)
        );
        assert!(within(
            Ratio::new(-1, 2).unwrap(),
            Ratio::new(-1, 2).unwrap(),
            Ratio::new(0, 1).unwrap()
        ));
    }

    #[test]
    fn check_decimal_integer_and_choice() {
        assert_eq!(
            check_answer(Input::Decimal, false, "0.75", "0,75", None),
            Ok(true)
        );
        assert_eq!(
            check_answer(Input::Decimal, false, "0.75", ".75", None),
            Ok(true)
        );
        assert_eq!(
            check_answer(Input::Decimal, false, "0.75", "0.7", None),
            Ok(false)
        );
        assert!(check_answer(Input::Decimal, false, "0.75", "3/4", None).is_err());
        assert_eq!(
            check_answer(Input::Integer, false, "-5", "−5", None),
            Ok(true)
        );
        assert_eq!(
            check_answer(Input::Integer, false, "-5", "5", None),
            Ok(false)
        );
        assert!(check_answer(Input::Integer, false, "5", "five", None).is_err());
        let ch = vec!["<".to_string(), "=".to_string(), ">".to_string()];
        assert_eq!(
            check_answer(Input::Choice, false, "<", "<", Some(&ch)),
            Ok(true)
        );
        assert_eq!(
            check_answer(Input::Choice, false, "<", ">", Some(&ch)),
            Ok(false)
        );
        assert!(check_answer(Input::Choice, false, "<", "x", Some(&ch)).is_err());
        assert!(check_answer(Input::Choice, false, "<", "<", None).is_err());
        let roots = vec!["4 < √20 < 5".to_string(), "3 < √20 < 4".to_string()];
        assert_eq!(
            check_answer(
                Input::Choice,
                false,
                "4 < √20 < 5",
                "4 < √20 < 5",
                Some(&roots)
            ),
            Ok(true)
        );
    }

    /// Cycle 21: interactive inputs are dispatched before any numeric parsing.
    #[test]
    fn interactive_inputs_dispatch_first() {
        let m: Vec<String> = ["a", "b", "x", "y"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            check_answer(Input::Match, false, "1,0", "1,0", Some(&m)),
            Ok(true)
        );
        // As a number "1,0" would equal "1.0" and "1"; as a match answer it does not.
        assert!(check_answer(Input::Match, false, "1,0", "1", Some(&m)).is_err());
        assert!(check_answer(Input::Match, false, "1,0", "1.0", Some(&m)).is_err());
        let o: Vec<String> = ["asc", "5", "2"].iter().map(|s| s.to_string()).collect();
        assert_eq!(
            check_answer(Input::Order, false, "1,0", "1,0", Some(&o)),
            Ok(true)
        );
        assert_eq!(
            check_answer(Input::Order, false, "1,0", "0,1", Some(&o)),
            Ok(false)
        );
        let n: Vec<String> = ["0", "1", "1/4", "0", "1"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            check_answer(Input::NumberLine, false, "3/4", "0.75", Some(&n)),
            Ok(true)
        );
        assert!(check_answer(Input::NumberLine, false, "3/4", "0.7", Some(&n)).is_err());
        for i in [Input::Match, Input::Order, Input::NumberLine] {
            assert_eq!(Input::parse(i.as_str()), Some(i));
            assert!(i.is_interactive());
        }
        assert!(!Input::Choice.is_interactive());
    }
}
