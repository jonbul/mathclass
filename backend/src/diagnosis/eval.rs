//! Exact evaluation of arithmetic written in the practice notation: whole numbers, decimals with
//! `.`, fractions `3/4` (the bar binds tightest), U+2212 minus `−`, `×`, `÷`, `+`, powers `2^3`,
//! square roots `√49`, percentages `25%` and brackets.
//!
//! Three modes: the real order of operations, "strictly left to right" (brackets and powers
//! still first — the classic mistake) and "brackets ignored". The last two only exist to predict
//! wrong answers.

use crate::answer::{parse_number, Ratio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    Num(Ratio),
    /// `+`, `-` (U+2212), `*` (×), `/` (÷), `f` (fraction bar), `^`.
    Op(char),
    L,
    R,
    Sqrt,
    Pct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Correct,
    LeftToRight,
    IgnoreBrackets,
}

pub fn ratio(n: i128, d: i128) -> Option<Ratio> {
    Ratio::new(n, d)
}

pub fn int(n: i64) -> Ratio {
    Ratio {
        num: n as i128,
        den: 1,
    }
}

pub fn add(a: Ratio, b: Ratio) -> Option<Ratio> {
    ratio(
        a.num
            .checked_mul(b.den)?
            .checked_add(b.num.checked_mul(a.den)?)?,
        a.den.checked_mul(b.den)?,
    )
}

pub fn neg(a: Ratio) -> Ratio {
    Ratio {
        num: -a.num,
        den: a.den,
    }
}

pub fn sub(a: Ratio, b: Ratio) -> Option<Ratio> {
    add(a, neg(b))
}

pub fn mul(a: Ratio, b: Ratio) -> Option<Ratio> {
    ratio(a.num.checked_mul(b.num)?, a.den.checked_mul(b.den)?)
}

pub fn div(a: Ratio, b: Ratio) -> Option<Ratio> {
    if b.num == 0 {
        return None;
    }
    ratio(a.num.checked_mul(b.den)?, a.den.checked_mul(b.num)?)
}

fn pow(a: Ratio, e: Ratio) -> Option<Ratio> {
    if e.den != 1 || !(0..=20).contains(&e.num) {
        return None;
    }
    let mut r = int(1);
    for _ in 0..e.num {
        r = mul(r, a)?;
    }
    Some(r)
}

fn isqrt(v: i128) -> Option<i128> {
    if v < 0 {
        return None;
    }
    let mut k = (v as f64).sqrt() as i128;
    while k * k > v {
        k -= 1;
    }
    while (k + 1) * (k + 1) <= v {
        k += 1;
    }
    (k * k == v).then_some(k)
}

fn sqrt(a: Ratio) -> Option<Ratio> {
    ratio(isqrt(a.num)?, isqrt(a.den)?)
}

/// Tokens of an arithmetic expression; `None` for anything outside the notation (letters, `?`,
/// ASCII `-`, `*`, …).
pub fn tokenize(s: &str) -> Option<Vec<Tok>> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        match c {
            ' ' => i += 1,
            '0'..='9' => {
                let st = i;
                while i < cs.len()
                    && (cs[i].is_ascii_digit()
                        || (cs[i] == '.' && cs.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
                {
                    i += 1;
                }
                let lit: String = cs[st..i].iter().collect();
                if lit.len() > 12 {
                    return None;
                }
                out.push(Tok::Num(parse_number(&lit)?));
            }
            _ => {
                out.push(match c {
                    '+' => Tok::Op('+'),
                    '\u{2212}' => Tok::Op('-'),
                    '×' => Tok::Op('*'),
                    '÷' => Tok::Op('/'),
                    '/' => Tok::Op('f'),
                    '^' => Tok::Op('^'),
                    '(' => Tok::L,
                    ')' => Tok::R,
                    '√' => Tok::Sqrt,
                    '%' => Tok::Pct,
                    _ => return None,
                });
                i += 1;
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
    mode: Mode,
    /// Each operation as it is worked out ("6 ÷ 6 = 1"), in evaluation order.
    trace: Vec<String>,
}

/// Number for a worked step; a negative second operand goes in brackets.
fn show(v: Ratio, second: bool) -> String {
    let s = super::rs(v);
    if second && v.num < 0 {
        format!("({s})")
    } else {
        s
    }
}

impl Parser<'_> {
    fn peek(&self) -> Option<Tok> {
        self.t.get(self.i).copied()
    }

    fn eat_op(&mut self, ops: &[char]) -> Option<char> {
        match self.peek() {
            Some(Tok::Op(c)) if ops.contains(&c) => {
                self.i += 1;
                Some(c)
            }
            _ => None,
        }
    }

    fn apply(&mut self, op: char, a: Ratio, b: Ratio) -> Option<Ratio> {
        let (r, sym) = match op {
            '+' => (add(a, b)?, "+"),
            '-' => (sub(a, b)?, "\u{2212}"),
            '*' => (mul(a, b)?, "×"),
            '/' => (div(a, b)?, "÷"),
            _ => return None,
        };
        self.trace.push(format!(
            "{} {sym} {} = {}",
            show(a, false),
            show(b, true),
            show(r, false)
        ));
        Some(r)
    }

    /// Whole expression at the current bracket level.
    fn expr(&mut self) -> Option<Ratio> {
        if self.mode == Mode::LeftToRight {
            let mut v = self.unary()?;
            while let Some(op) = self.eat_op(&['+', '-', '*', '/']) {
                let b = self.unary()?;
                v = self.apply(op, v, b)?;
            }
            return Some(v);
        }
        let mut v = self.term()?;
        while let Some(op) = self.eat_op(&['+', '-']) {
            let b = self.term()?;
            v = self.apply(op, v, b)?;
        }
        Some(v)
    }

    fn term(&mut self) -> Option<Ratio> {
        let mut v = self.unary()?;
        while let Some(op) = self.eat_op(&['*', '/']) {
            let b = self.unary()?;
            v = self.apply(op, v, b)?;
        }
        Some(v)
    }

    fn unary(&mut self) -> Option<Ratio> {
        if self.eat_op(&['-']).is_some() {
            return Some(neg(self.unary()?));
        }
        self.power()
    }

    fn power(&mut self) -> Option<Ratio> {
        let base = self.postfix()?;
        if self.eat_op(&['^']).is_some() {
            let e = self.unary()?;
            let r = pow(base, e)?;
            self.trace.push(format!(
                "{}^{} = {}",
                show(base, true),
                show(e, false),
                show(r, false)
            ));
            return Some(r);
        }
        Some(base)
    }

    fn postfix(&mut self) -> Option<Ratio> {
        let v = self.atom()?;
        if self.peek() == Some(Tok::Pct) {
            self.i += 1;
            return div(v, int(100));
        }
        Some(v)
    }

    fn atom(&mut self) -> Option<Ratio> {
        match self.peek()? {
            Tok::Num(n) => {
                self.i += 1;
                if self.eat_op(&['f']).is_some() {
                    match self.peek()? {
                        Tok::Num(d) => {
                            self.i += 1;
                            div(n, d)
                        }
                        _ => None,
                    }
                } else {
                    Some(n)
                }
            }
            Tok::L => {
                self.i += 1;
                let v = self.expr()?;
                (self.peek()? == Tok::R).then_some(())?;
                self.i += 1;
                Some(v)
            }
            Tok::Sqrt => {
                self.i += 1;
                let a = self.atom()?;
                let r = sqrt(a)?;
                self.trace
                    .push(format!("√{} = {}", show(a, false), show(r, false)));
                Some(r)
            }
            _ => None,
        }
    }
}

/// Evaluate tokens in the given mode. `None` if malformed or not exact.
pub fn eval_tokens(tokens: &[Tok], mode: Mode) -> Option<Ratio> {
    let owned: Vec<Tok>;
    let t = if mode == Mode::IgnoreBrackets {
        owned = tokens
            .iter()
            .copied()
            .filter(|t| !matches!(t, Tok::L | Tok::R))
            .collect();
        &owned[..]
    } else {
        tokens
    };
    eval_traced(t, mode).map(|(v, _)| v)
}

fn eval_traced(t: &[Tok], mode: Mode) -> Option<(Ratio, Vec<String>)> {
    let mut p = Parser {
        t,
        i: 0,
        mode,
        trace: Vec::new(),
    };
    let v = p.expr()?;
    (p.i == t.len()).then_some((v, p.trace))
}

/// The correct value and every operation in the order it is worked out, e.g.
/// `3 − 6 ÷ 6` → `["6 ÷ 6 = 1", "3 − 1 = 2"]`.
pub fn worked_steps(tokens: &[Tok]) -> Option<(Ratio, Vec<String>)> {
    eval_traced(tokens, Mode::Correct)
}

pub fn eval(s: &str) -> Option<Ratio> {
    eval_tokens(&tokenize(s)?, Mode::Correct)
}

/// Check a line of maths: every side of `=` has the same value, or a single `<` / `>`
/// comparison holds. `None` when some side is not plain arithmetic (e.g. contains `?`, `→`,
/// `:`, `■`), `Some(true/false)` otherwise.
#[cfg_attr(not(test), allow(dead_code))]
pub fn check_line(line: &str) -> Option<bool> {
    let line = line.trim();
    if line.contains('=') {
        let vals: Option<Vec<Ratio>> = line.split('=').map(eval).collect();
        let vals = vals?;
        return Some(vals.windows(2).all(|w| w[0] == w[1]));
    }
    let lt = line.matches('<').count();
    let gt = line.matches('>').count();
    if lt + gt == 0 {
        return eval(line).map(|_| true);
    }
    let parts: Vec<&str> = line.split(['<', '>']).collect();
    let vals: Option<Vec<Ratio>> = parts.iter().map(|p| eval(p)).collect();
    let vals = vals?;
    let ops: Vec<char> = line.chars().filter(|c| *c == '<' || *c == '>').collect();
    let less = |a: Ratio, b: Ratio| a.num * b.den < b.num * a.den;
    Some(ops.iter().enumerate().all(|(i, op)| {
        if *op == '<' {
            less(vals[i], vals[i + 1])
        } else {
            less(vals[i + 1], vals[i])
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Option<Ratio> {
        eval(s)
    }

    #[test]
    fn precedence_and_notation() {
        assert_eq!(v("3 + 4 × 2"), Some(int(11)));
        assert_eq!(v("(3 + 4) × 2"), Some(int(14)));
        assert_eq!(v("(5 − 2)^2 + 1"), Some(int(10)));
        assert_eq!(v("2^3"), Some(int(8)));
        assert_eq!(v("√49"), Some(int(7)));
        assert_eq!(v("√20"), None);
        assert_eq!(v("3/4 + 1/4"), Some(int(1)));
        assert_eq!(v("1/2 ÷ 1/4"), Some(int(2)));
        assert_eq!(v("25% × 80"), Some(int(20)));
        assert_eq!(v("0.75"), ratio(3, 4));
        assert_eq!(v("−7 + (−3)"), Some(int(-10)));
        assert_eq!(v("4 × (−2)"), Some(int(-8)));
        assert_eq!(v("8 ÷ 0"), None);
        assert_eq!(v("3 - 1"), None, "ASCII minus is not the notation");
        assert_eq!(v("3 * 1"), None);
        assert_eq!(v("? + 3"), None);
        assert_eq!(v("(3 + 4"), None);
    }

    #[test]
    fn mistaken_modes() {
        let t = tokenize("3 + 4 × 2").unwrap();
        assert_eq!(eval_tokens(&t, Mode::LeftToRight), Some(int(14)));
        let t = tokenize("(2 + 3) × 4").unwrap();
        assert_eq!(eval_tokens(&t, Mode::IgnoreBrackets), Some(int(14)));
        assert_eq!(eval_tokens(&t, Mode::LeftToRight), Some(int(20)));
        let t = tokenize("2 + 3^2 × 2").unwrap();
        assert_eq!(eval_tokens(&t, Mode::Correct), Some(int(20)));
        assert_eq!(eval_tokens(&t, Mode::LeftToRight), Some(int(22)));
    }

    #[test]
    fn lines() {
        assert_eq!(check_line("47 + 38 = 85"), Some(true));
        assert_eq!(check_line("47 + 38 = 75"), Some(false));
        assert_eq!(check_line("6/8 = 3/4 = 0.75"), Some(true));
        assert_eq!(check_line("4 < √20 < 5"), None, "√20 is not exact");
        assert_eq!(check_line("16 < 20 < 25"), Some(true));
        assert_eq!(check_line("3/4 > 2/3"), Some(true));
        assert_eq!(check_line("3/4 < 2/3"), Some(false));
        assert_eq!(check_line("12:8 = 3:2"), None);
        assert_eq!(check_line("47 + ? = 85"), None);
    }
}
