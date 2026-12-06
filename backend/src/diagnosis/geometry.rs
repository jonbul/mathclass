//! World 8 numbers: rounding to 1 decimal place, circle values with π ≈ 3.14 and their
//! tolerance, square roots rounded to 1 decimal (docs/API.md, "Rounding and tolerance").

use super::eval;
use crate::answer::Ratio;

/// Round a non-negative value to 1 decimal place (halves up).
/// `k·π` as written in choices and explanations: `16π`, but `π` (never `1π`) for k = 1.
pub fn pi_term(k: i64) -> String {
    match k {
        1 => "π".to_string(),
        -1 => "\u{2212}π".to_string(),
        k => format!("{k}π"),
    }
}

pub fn round1(r: Ratio) -> Ratio {
    // floor((20·num + den) / (2·den)) / 10
    let k = (20 * r.num + r.den).div_euclid(2 * r.den);
    Ratio::new(k, 10).unwrap_or(eval::int(0))
}

fn tenths(v: f64) -> Ratio {
    Ratio::new((v * 10.0).round() as i128, 10).unwrap_or(eval::int(0))
}

/// `3.14 × k` rounded to 1 decimal place, and the tolerance
/// `max(0.05, |round₁(π·k) − round₁(3.14·k)|)`.
pub fn circle(k: Ratio) -> (Ratio, Ratio) {
    let exact = eval::mul(k, Ratio::new(314, 100).unwrap()).unwrap_or(eval::int(0));
    let center = round1(exact);
    let with_pi = tenths(std::f64::consts::PI * k.num as f64 / k.den as f64);
    let diff = eval::sub(with_pi, center).unwrap_or(eval::int(0));
    let diff = Ratio::new(diff.num.abs(), diff.den).unwrap_or(eval::int(0));
    let min = Ratio::new(5, 100).unwrap();
    let tol = if diff.num * min.den > min.num * diff.den {
        diff
    } else {
        min
    };
    (center, tol)
}

/// √n: exact when n is a perfect square (no tolerance), else rounded to 1 decimal place with
/// tolerance 0.05. `None` for n ≤ 0.
pub fn sqrt_rounded(n: i64) -> Option<(Ratio, Option<Ratio>)> {
    if n <= 0 {
        return None;
    }
    let k = super::problem::isqrt(n);
    if k * k == n {
        return Some((eval::int(k), None));
    }
    // s = round(√(100 n)): compare (2s + 1)² with 4·100n (never equal: odd vs even).
    let m = 100 * n as i128;
    let mut s = super::problem::isqrt(m as i64) as i128;
    if (2 * s + 1) * (2 * s + 1) < 4 * m {
        s += 1;
    }
    Some((Ratio::new(s, 10)?, Ratio::new(5, 100)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Ratio {
        crate::answer::parse_number(s).unwrap()
    }

    /// The documented school value of π (3.14), written so clippy accepts it.
    const ROUGH_PI: f64 = 314.0 / 100.0;

    #[test]
    fn rounding_and_circles() {
        assert_eq!(round1(d("50.24")), d("50.2"));
        assert_eq!(round1(d("25.12")), d("25.1"));
        assert_eq!(round1(d("12.56")), d("12.6"));
        assert_eq!(round1(d("78.5")), d("78.5"));
        assert_eq!(round1(d("0.05")), d("0.1"));
        // r = 4, area: 3.14 × 16 = 50.24 → 50.2; π × 16 = 50.27 → 50.3.
        assert_eq!(circle(eval::int(16)), (d("50.2"), d("0.1")));
        // r = 10, area: 314 vs 314.16 → 314.2.
        assert_eq!(circle(eval::int(100)), (d("314"), d("0.2")));
        // r = 1, circumference: 6.28 → 6.3; 2π = 6.283 → 6.3.
        assert_eq!(circle(eval::int(2)), (d("6.3"), d("0.05")));
        // Independent check with floats over many sizes.
        for k in 1..=600 {
            let (c, t) = circle(eval::int(k));
            let f = |r: Ratio| r.num as f64 / r.den as f64;
            assert!((f(c) - ROUGH_PI * k as f64).abs() <= 0.05 + 1e-9, "{k}");
            assert!(
                f(t) >= 0.05 && f(t) <= 0.05 + 0.0016 * k as f64 + 0.1,
                "{k}"
            );
            assert!((f(c) - std::f64::consts::PI * k as f64).abs() <= f(t) + 0.05 + 1e-9);
        }
    }

    #[test]
    fn square_roots() {
        assert_eq!(sqrt_rounded(25), Some((eval::int(5), None)));
        assert_eq!(sqrt_rounded(52), Some((d("7.2"), Some(d("0.05")))));
        assert_eq!(sqrt_rounded(2), Some((d("1.4"), Some(d("0.05")))));
        assert_eq!(sqrt_rounded(0), None);
        for n in 1..2000 {
            let (r, _) = sqrt_rounded(n).unwrap();
            let v = r.num as f64 / r.den as f64;
            assert!(((n as f64).sqrt() - v).abs() <= 0.05 + 1e-9, "{n}");
        }
    }
}
