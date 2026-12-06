//! World 7 notation: expressions in `x` (`2x + 5`, `x/4`, `3(x − 2)`, `x^2 − 4`).
//!
//! Two independent tools: [`terms`] reads a *linear* expression into its terms (brackets
//! expanded, or — to predict the classic mistake — only the first term multiplied), and
//! [`substitute`] turns any expression into plain arithmetic for a value of `x`, which the exact
//! evaluator then works out.

use super::eval;
use crate::answer::{parse_number, Ratio};

/// One term: `coef · x` or the number `coef`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Term {
    pub coef: Ratio,
    pub x: bool,
}

/// `a·x + b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lin {
    pub a: Ratio,
    pub b: Ratio,
}

impl Lin {
    pub fn of(ts: &[Term]) -> Option<Lin> {
        let mut a = eval::int(0);
        let mut b = eval::int(0);
        for t in ts {
            if t.x {
                a = eval::add(a, t.coef)?;
            } else {
                b = eval::add(b, t.coef)?;
            }
        }
        Some(Lin { a, b })
    }
}

struct P<'a> {
    c: &'a [char],
    i: usize,
    ignore_brackets: bool,
}

impl P<'_> {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn number(&mut self) -> Option<Ratio> {
        let st = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.i += 1;
        }
        if st == self.i || self.i - st > 9 {
            return None;
        }
        parse_number(&self.c[st..self.i].iter().collect::<String>())
    }

    fn expr(&mut self) -> Option<Vec<Term>> {
        let mut out = Vec::new();
        let mut neg = false;
        if self.peek() == Some('\u{2212}') {
            self.i += 1;
            neg = true;
        }
        loop {
            let mut ts = self.term()?;
            if neg {
                for t in &mut ts {
                    t.coef = eval::neg(t.coef);
                }
            }
            out.extend(ts);
            match self.peek() {
                Some('+') => neg = false,
                Some('\u{2212}') => neg = true,
                _ => return Some(out),
            }
            self.i += 1;
        }
    }

    /// `x/d` or a plain `x` after a coefficient.
    fn x_term(&mut self, k: Ratio) -> Option<Vec<Term>> {
        self.i += 1; // the x
        let mut coef = k;
        match self.peek() {
            Some('/') => {
                self.i += 1;
                coef = eval::div(coef, self.number()?)?;
            }
            Some('^') => return None,
            _ => {}
        }
        Some(vec![Term { coef, x: true }])
    }

    fn bracket(&mut self, k: Ratio) -> Option<Vec<Term>> {
        self.i += 1; // (
        let inner = self.expr()?;
        (self.peek()? == ')').then_some(())?;
        self.i += 1;
        let mut out = Vec::new();
        for (j, t) in inner.into_iter().enumerate() {
            let coef = if self.ignore_brackets && j > 0 {
                t.coef
            } else {
                eval::mul(t.coef, k)?
            };
            out.push(Term { coef, x: t.x });
        }
        Some(out)
    }

    fn term(&mut self) -> Option<Vec<Term>> {
        match self.peek()? {
            'x' => self.x_term(eval::int(1)),
            '(' => self.bracket(eval::int(1)),
            c if c.is_ascii_digit() => {
                let k = self.number()?;
                match self.peek() {
                    Some('x') => self.x_term(k),
                    Some('(') => self.bracket(k),
                    _ => Some(vec![Term { coef: k, x: false }]),
                }
            }
            _ => None,
        }
    }
}

/// Terms of a linear expression in `x`. `None` for anything else (powers of x, `?`, …).
pub fn terms(s: &str, ignore_brackets: bool) -> Option<Vec<Term>> {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut p = P {
        c: &c,
        i: 0,
        ignore_brackets,
    };
    let ts = p.expr()?;
    (p.i == c.len() && !ts.is_empty()).then_some(ts)
}

pub fn lin(s: &str) -> Option<Lin> {
    Lin::of(&terms(s, false)?)
}

/// The expression as plain arithmetic for `x = v`: `2x + 5` → `2 × 3 + 5`,
/// `x^2 − 4` with v = −3 → `(−3)^2 − 4`, `3(x + 2)` → `3 × (3 + 2)`.
pub fn substitute(s: &str, v: i64) -> Option<String> {
    let val = super::par(v);
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in s.chars() {
        match c {
            'x' => {
                if prev.is_some_and(|p| p.is_ascii_digit()) {
                    out.push_str(" × ");
                }
                out.push_str(&val);
            }
            '(' if prev.is_some_and(|p| p.is_ascii_digit()) => out.push_str(" × ("),
            c if c.is_alphabetic() => return None,
            c => out.push(c),
        }
        prev = Some(c);
    }
    Some(out)
}

/// Value of an expression in `x` for `x = v`.
pub fn value_at(s: &str, v: i64) -> Option<Ratio> {
    eval::eval(&substitute(s, v)?)
}

/// Solution of a linear equation `lhs = rhs` (exactly one).
pub fn solve(lhs: &str, rhs: &str) -> Option<Ratio> {
    let (l, r) = (lin(lhs)?, lin(rhs)?);
    let a = eval::sub(l.a, r.a)?;
    eval::div(eval::sub(r.b, l.b)?, a)
}

/// `a·x + b` written like the choices: `5x − 4`, `x`, `−x + 3`, `−2x`, `7` (whole coefficients).
pub fn lin_text(l: Lin) -> Option<String> {
    let whole = |r: Ratio| (r.den == 1).then_some(r.num as i64);
    let (a, b) = (whole(l.a)?, whole(l.b)?);
    let mut s = match a {
        0 => String::new(),
        1 => "x".to_string(),
        -1 => "\u{2212}x".to_string(),
        a => format!("{}x", super::n(a)),
    };
    if s.is_empty() {
        return Some(super::n(b));
    }
    if b > 0 {
        s.push_str(&format!(" + {b}"));
    } else if b < 0 {
        s.push_str(&format!(" \u{2212} {}", -b));
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: i128, d: i128) -> Ratio {
        Ratio::new(n, d).unwrap()
    }

    #[test]
    fn linear_terms() {
        let l = lin("3x + 2x − 4").unwrap();
        assert_eq!((l.a, l.b), (q(5, 1), q(-4, 1)));
        let l = lin("−x + 7").unwrap();
        assert_eq!((l.a, l.b), (q(-1, 1), q(7, 1)));
        let l = lin("x/4").unwrap();
        assert_eq!((l.a, l.b), (q(1, 4), q(0, 1)));
        let l = lin("3(x − 2) + x").unwrap();
        assert_eq!((l.a, l.b), (q(4, 1), q(-6, 1)));
        let wrong = Lin::of(&terms("3(x − 2)", true).unwrap()).unwrap();
        assert_eq!((wrong.a, wrong.b), (q(3, 1), q(-2, 1)));
        assert!(lin("x^2 + 1").is_none());
        assert!(lin("?x + 1").is_none());
        assert!(lin("2y").is_none());
        assert!(lin("").is_none());
        let t = |a, b| {
            lin_text(Lin {
                a: q(a, 1),
                b: q(b, 1),
            })
            .unwrap()
        };
        assert_eq!(t(5, -4), "5x \u{2212} 4");
        assert_eq!(t(1, 0), "x");
        assert_eq!(t(-1, 3), "\u{2212}x + 3");
        assert_eq!(t(0, 7), "7");
        assert_eq!(t(-2, 0), "\u{2212}2x");
    }

    #[test]
    fn substitution() {
        assert_eq!(substitute("2x + 5", 3).unwrap(), "2 × 3 + 5");
        assert_eq!(value_at("2x + 5", 3), Some(q(11, 1)));
        assert_eq!(substitute("x^2 − 4", -3).unwrap(), "(−3)^2 − 4");
        assert_eq!(value_at("x^2 − 4", -3), Some(q(5, 1)));
        assert_eq!(value_at("3(x + 2)", 4), Some(q(18, 1)));
        assert_eq!(value_at("10 − 2x", -3), Some(q(16, 1)));
        assert!(substitute("2y", 1).is_none());
    }

    #[test]
    fn equations() {
        assert_eq!(solve("x + 7", "12"), Some(q(5, 1)));
        assert_eq!(solve("x/4", "5"), Some(q(20, 1)));
        assert_eq!(solve("4x", "6"), Some(q(3, 2)));
        assert_eq!(solve("5x + 2", "2x − 7"), Some(q(-3, 1)));
        assert_eq!(solve("20", "3x + 2"), Some(q(6, 1)));
        assert_eq!(solve("2(x + 3)", "5"), Some(q(-1, 2)));
        assert_eq!(solve("x + 1", "x + 2"), None);
    }
}
