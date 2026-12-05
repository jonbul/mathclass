//! Parsing and comparison of user answers.
//!
//! Accepted numeric forms: integers (`12`, `-3`, `+4`), decimals with `.` or `,`
//! (`1.5`, `-0,25`), and fractions `a/b` (`3/4`, `-6/8`, `6/-8`), compared by value.
//! Non-numeric answers (e.g. `<`, `>`, `=`) are compared as trimmed, case-insensitive text.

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
}
