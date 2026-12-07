//! Worlds 9–11: exact polynomials in `x` read from the practice notation (`x^2 − 5x + 6`,
//! `(x + 3)(x − 5)`, `2x^3`, `(x + 4)^2`, `x/2`). Used to recover and solve stored questions
//! (identities with a `?`, quadratics, limits, derivatives, integrals). Division only by
//! constants; everything is exact (`Ratio`).

use super::eval;
use crate::answer::{parse_number, Ratio};

/// Coefficients in ascending powers, no trailing zeros (the zero polynomial is empty).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Poly(pub Vec<Ratio>);

fn zero() -> Ratio {
    eval::int(0)
}

impl Poly {
    pub fn constant(c: Ratio) -> Poly {
        Poly(vec![c]).norm()
    }

    pub fn from_ints(cs: &[i64]) -> Poly {
        Poly(cs.iter().map(|c| eval::int(*c)).collect()).norm()
    }

    fn norm(mut self) -> Poly {
        while self.0.last().is_some_and(|c| c.num == 0) {
            self.0.pop();
        }
        self
    }

    /// Degree (0 for constants, also for the zero polynomial).
    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// Coefficient of x^k.
    pub fn coef(&self, k: usize) -> Ratio {
        self.0.get(k).copied().unwrap_or(zero())
    }

    pub fn add(&self, o: &Poly) -> Option<Poly> {
        let n = self.0.len().max(o.0.len());
        let mut v = Vec::with_capacity(n);
        for k in 0..n {
            v.push(eval::add(self.coef(k), o.coef(k))?);
        }
        Some(Poly(v).norm())
    }

    pub fn neg(&self) -> Poly {
        Poly(self.0.iter().map(|c| eval::neg(*c)).collect())
    }

    pub fn sub(&self, o: &Poly) -> Option<Poly> {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Poly) -> Option<Poly> {
        if self.is_zero() || o.is_zero() {
            return Some(Poly::default());
        }
        let mut v = vec![zero(); self.0.len() + o.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in o.0.iter().enumerate() {
                v[i + j] = eval::add(v[i + j], eval::mul(*a, *b)?)?;
            }
        }
        Some(Poly(v).norm())
    }

    pub fn scale(&self, k: Ratio) -> Option<Poly> {
        let v: Option<Vec<Ratio>> = self.0.iter().map(|c| eval::mul(*c, k)).collect();
        Some(Poly(v?).norm())
    }

    pub fn pow(&self, e: u32) -> Option<Poly> {
        let mut out = Poly::constant(eval::int(1));
        for _ in 0..e {
            out = out.mul(self)?;
        }
        Some(out)
    }

    /// Value at `x` (Horner).
    pub fn at(&self, x: Ratio) -> Option<Ratio> {
        let mut v = zero();
        for c in self.0.iter().rev() {
            v = eval::add(eval::mul(v, x)?, *c)?;
        }
        Some(v)
    }

    pub fn at_int(&self, x: i64) -> Option<Ratio> {
        self.at(eval::int(x))
    }

    /// The derivative.
    pub fn deriv(&self) -> Poly {
        let v: Vec<Ratio> = self
            .0
            .iter()
            .enumerate()
            .skip(1)
            .map(|(k, c)| eval::mul(*c, eval::int(k as i64)).unwrap_or(zero()))
            .collect();
        Poly(v).norm()
    }

    /// The antiderivative with constant 0.
    pub fn antideriv(&self) -> Option<Poly> {
        let mut v = vec![zero()];
        for (k, c) in self.0.iter().enumerate() {
            v.push(eval::div(*c, eval::int(k as i64 + 1))?);
        }
        Some(Poly(v).norm())
    }

    /// Divide by (x − a), if it divides exactly.
    pub fn div_root(&self, a: Ratio) -> Option<Poly> {
        if self.is_zero() {
            return Some(Poly::default());
        }
        // Synthetic division from the top.
        let n = self.0.len();
        let mut q = vec![zero(); n - 1];
        let mut carry = zero();
        for k in (0..n).rev() {
            let v = eval::add(self.0[k], eval::mul(carry, a)?)?;
            if k == 0 {
                return (v.num == 0).then(|| Poly(q).norm());
            }
            q[k - 1] = v;
            carry = v;
        }
        None
    }

    /// Integer coefficients, if they all are.
    pub fn ints(&self) -> Option<Vec<i64>> {
        self.0
            .iter()
            .map(|c| (c.den == 1).then(|| i64::try_from(c.num).ok()).flatten())
            .collect()
    }
}

struct P<'a> {
    c: &'a [char],
    i: usize,
}

impl P<'_> {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn eat(&mut self, ch: char) -> bool {
        if self.peek() == Some(ch) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn is_minus(c: char) -> bool {
        c == '\u{2212}' || c == '-'
    }

    fn expr(&mut self) -> Option<Poly> {
        let mut v = if self.peek().is_some_and(P::is_minus) {
            self.i += 1;
            self.term()?.neg()
        } else {
            self.term()?
        };
        loop {
            match self.peek() {
                Some('+') => {
                    self.i += 1;
                    v = v.add(&self.term()?)?;
                }
                Some(c) if P::is_minus(c) => {
                    self.i += 1;
                    v = v.sub(&self.term()?)?;
                }
                _ => return Some(v),
            }
        }
    }

    fn term(&mut self) -> Option<Poly> {
        let mut v = self.factor()?;
        loop {
            match self.peek() {
                Some('×') => {
                    self.i += 1;
                    v = v.mul(&self.factor()?)?;
                }
                Some('÷') | Some('/') => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d.degree() > 0 || d.is_zero() {
                        return None;
                    }
                    v = v.scale(eval::div(eval::int(1), d.coef(0))?)?;
                }
                // Juxtaposition: 2x, 3(…), (…)(…), x(…).
                Some('x') | Some('(') => v = v.mul(&self.factor()?)?,
                _ => return Some(v),
            }
        }
    }

    fn factor(&mut self) -> Option<Poly> {
        let b = self.atom()?;
        if self.eat('^') {
            let st = self.i;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.i += 1;
            }
            if st == self.i || self.i - st > 2 {
                return None;
            }
            let e: u32 = self.c[st..self.i].iter().collect::<String>().parse().ok()?;
            if e > 12 {
                return None;
            }
            return b.pow(e);
        }
        Some(b)
    }

    fn atom(&mut self) -> Option<Poly> {
        match self.peek()? {
            'x' => {
                self.i += 1;
                Some(Poly(vec![zero(), eval::int(1)]))
            }
            '(' => {
                self.i += 1;
                let v = self.expr()?;
                self.eat(')').then_some(v)
            }
            c if c.is_ascii_digit() => {
                let st = self.i;
                while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                    self.i += 1;
                }
                if self.i - st > 9 {
                    return None;
                }
                let t: String = self.c[st..self.i].iter().collect();
                Some(Poly::constant(parse_number(&t)?))
            }
            _ => None,
        }
    }
}

/// Read a polynomial in `x`. `None` for anything else.
pub fn parse(s: &str) -> Option<Poly> {
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if c.is_empty() {
        return None;
    }
    let mut p = P { c: &c, i: 0 };
    let v = p.expr()?;
    (p.i == c.len()).then_some(v)
}

/// Write a polynomial like the generators do: `2x^3 − x^2 + 5x − 4` (integer coefficients;
/// `0` for the zero polynomial). `None` for fractional coefficients.
pub fn text(p: &Poly) -> Option<String> {
    let cs = p.ints()?;
    let mut s = String::new();
    for k in (0..cs.len()).rev() {
        let c = cs[k];
        if c == 0 {
            continue;
        }
        let body = match (c.abs(), k) {
            (a, 0) => a.to_string(),
            (1, 1) => "x".to_string(),
            (a, 1) => format!("{a}x"),
            (1, k) => format!("x^{k}"),
            (a, k) => format!("{a}x^{k}"),
        };
        if s.is_empty() {
            if c < 0 {
                s.push('\u{2212}');
            }
        } else {
            s.push_str(if c < 0 { " \u{2212} " } else { " + " });
        }
        s.push_str(&body);
    }
    if s.is_empty() {
        s.push('0');
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Poly {
        parse(s).unwrap_or_else(|| panic!("no parse: {s}"))
    }

    #[test]
    fn parses_the_notation() {
        assert_eq!(p("x^2 − 5x + 6"), Poly::from_ints(&[6, -5, 1]));
        assert_eq!(p("(x + 3)(x − 5)"), Poly::from_ints(&[-15, -2, 1]));
        assert_eq!(p("(2x + 1)(x − 3)"), Poly::from_ints(&[-3, -5, 2]));
        assert_eq!(p("(x + 4)^2"), Poly::from_ints(&[16, 8, 1]));
        assert_eq!(p("−x^2 + 4"), Poly::from_ints(&[4, 0, -1]));
        assert_eq!(p("3(2x + 5)"), Poly::from_ints(&[15, 6]));
        assert_eq!(p("2x^3 − 9x^2 + 12x"), Poly::from_ints(&[0, 12, -9, 2]));
        assert_eq!(p("x/2 + 1").coef(1), Ratio::new(1, 2).unwrap());
        assert_eq!(p("0"), Poly::default());
        for bad in ["", "x^", "2 +", "(x + 1", "x^2/x", "y + 1", "x ? 2", "x^99"] {
            assert!(parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn arithmetic() {
        let f = p("x^3 − 2x^2 + 5");
        assert_eq!(f.deriv(), p("3x^2 − 4x"));
        assert_eq!(f.at_int(2), Some(eval::int(5)));
        assert_eq!(p("3x^2 + 1").antideriv(), Some(p("x^3 + x")));
        assert_eq!(p("x^2 − 9").div_root(eval::int(3)), Some(p("x + 3")));
        assert_eq!(p("x^2 − 9").div_root(eval::int(2)), None);
        assert_eq!(p("x^3 − 8").div_root(eval::int(2)), Some(p("x^2 + 2x + 4")));
        assert_eq!(
            text(&p("2x^3 − x^2 + 5x − 4")).unwrap(),
            "2x^3 − x^2 + 5x − 4"
        );
        assert_eq!(text(&p("−x^2 + 4")).unwrap(), "−x^2 + 4");
        assert_eq!(text(&Poly::default()).unwrap(), "0");
    }
}
