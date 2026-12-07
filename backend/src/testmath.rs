//! Test-only floating-point maths, independent of the exact parsers in `diagnosis`: used to
//! re-check generators, lesson steps and diagnosis claims for worlds 9–11.

/// Symbolic powers in prose must use the forms the client's MathText renders (docs/API.md
/// "Symbolic powers in text"): a one-letter base not glued to a word, then `^n` (one letter,
/// not followed by a letter, `-` or `(`) or `^(n − 1)` / `^(n + 1)` (U+2212 minus, spaces).
/// Numeric powers (`x^2`, `2^3`, `x^(−1)`) only need a one-letter base (`side^3` is wrong). `Err` names the first bad one.
pub fn symbolic_powers_ok(t: &str) -> Result<(), String> {
    let c: Vec<char> = t.chars().collect();
    for (i, ch) in c.iter().enumerate() {
        if *ch != '^' {
            continue;
        }
        // Any power (also numeric, `side^3`) needs a one-letter base: MathText can't render a
        // word as the base (cycle 15 leftover).
        if i >= 2 && c[i - 1].is_alphabetic() && c[i - 2].is_alphabetic() {
            let ctx: String = c[i - 2..(i + 4).min(c.len())].iter().collect();
            return Err(format!("word base of {ctx:?}"));
        }
        let next = c.get(i + 1).copied();
        let symbolic = match next {
            Some(n) if n.is_alphabetic() => true,
            Some('(') => c[i + 2..]
                .iter()
                .take_while(|x| **x != ')')
                .any(|x| x.is_alphabetic()),
            _ => false,
        };
        if !symbolic {
            continue;
        }
        let ctx: String = c[i.saturating_sub(6)..(i + 12).min(c.len())]
            .iter()
            .collect();
        let base_ok = i >= 1 && c[i - 1].is_alphabetic() && (i < 2 || !c[i - 2].is_alphabetic());
        if !base_ok {
            return Err(format!("base of {ctx:?}"));
        }
        let rest: String = c[i + 1..].iter().collect();
        let exp_ok = if rest.starts_with('(') {
            rest.starts_with("(n − 1)") || rest.starts_with("(n + 1)")
        } else {
            let after = c.get(i + 2).copied();
            !after.is_some_and(|a| a.is_alphanumeric() || a == '-' || a == '(' || a == '^')
        };
        if !exp_ok {
            return Err(format!("exponent of {ctx:?}"));
        }
    }
    Ok(())
}

/// A small floating-point evaluator for the worlds 9–11 step lines (independent of the
/// exact parsers): numbers, `x`, `+ − × ÷ /`, `^`, brackets, juxtaposition, `√n`,
/// `sin/cos/tan 35°`, `tan⁻¹(…)`. `None` for anything else (letters such as m, b, f(…)).
pub fn fval(s: &str, x: Option<f64>) -> Option<f64> {
    struct E<'a> {
        c: &'a [char],
        i: usize,
        x: Option<f64>,
    }
    impl E<'_> {
        fn peek(&self) -> Option<char> {
            self.c.get(self.i).copied()
        }
        fn starts(&self, w: &str) -> bool {
            let w: Vec<char> = w.chars().collect();
            self.c[self.i..].starts_with(&w)
        }
        fn sum(&mut self) -> Option<f64> {
            let mut v = if self.peek() == Some('−') {
                self.i += 1;
                -self.prod()?
            } else {
                self.prod()?
            };
            loop {
                match self.peek() {
                    Some('+') => {
                        self.i += 1;
                        v += self.prod()?;
                    }
                    Some('−') => {
                        self.i += 1;
                        v -= self.prod()?;
                    }
                    _ => return Some(v),
                }
            }
        }
        fn prod(&mut self) -> Option<f64> {
            let mut v = self.pow()?;
            loop {
                match self.peek() {
                    Some('×') => {
                        self.i += 1;
                        v *= self.pow()?;
                    }
                    Some('÷') | Some('/') => {
                        self.i += 1;
                        v /= self.pow()?;
                    }
                    Some('x') | Some('(') => v *= self.pow()?,
                    _ => return Some(v),
                }
            }
        }
        fn pow(&mut self) -> Option<f64> {
            let b = self.atom()?;
            if self.peek() == Some('^') {
                self.i += 1;
                let e = self.atom()?;
                return Some(b.powf(e));
            }
            Some(b)
        }
        fn atom(&mut self) -> Option<f64> {
            for (name, f) in [
                ("sin", f64::sin as fn(f64) -> f64),
                ("cos", f64::cos),
                ("tan", f64::tan),
            ] {
                if self.starts(&format!("{name}⁻¹(")) {
                    self.i += name.chars().count() + 3;
                    let v = self.sum()?;
                    (self.peek() == Some(')')).then_some(())?;
                    self.i += 1;
                    let inv = match name {
                        "sin" => v.asin(),
                        "cos" => v.acos(),
                        _ => v.atan(),
                    };
                    return Some(inv.to_degrees());
                }
                if self.starts(name) {
                    self.i += 3;
                    let d = self.number()?;
                    (self.peek() == Some('°')).then_some(())?;
                    self.i += 1;
                    return Some(f(d.to_radians()));
                }
            }
            match self.peek()? {
                '(' => {
                    self.i += 1;
                    let v = self.sum()?;
                    (self.peek() == Some(')')).then_some(())?;
                    self.i += 1;
                    Some(v)
                }
                '√' => {
                    self.i += 1;
                    Some(self.number()?.sqrt())
                }
                'x' => {
                    self.i += 1;
                    self.x
                }
                _ => self.number(),
            }
        }
        fn number(&mut self) -> Option<f64> {
            let st = self.i;
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                self.i += 1;
            }
            self.c[st..self.i].iter().collect::<String>().parse().ok()
        }
    }
    let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut e = E { c: &c, i: 0, x };
    let v = e.sum()?;
    (e.i == c.len() && v.is_finite()).then_some(v)
}

/// `a ≈ b` within `tol` (scaled for big values).
pub fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1.0)
}

/// `f′(a)` by a central difference.
pub fn deriv(f: &dyn Fn(f64) -> f64, a: f64) -> f64 {
    let h = 1e-4;
    (f(a + h) - f(a - h)) / (2.0 * h)
}

/// `∫_a^b f` by composite Simpson (exact for cubics).
pub fn simpson(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 200;
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += f(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

/// A function of x from its text (`2x^2 − 3`); panics if it does not evaluate.
pub fn func(text: &str) -> impl Fn(f64) -> f64 + '_ {
    move |x| fval(text, Some(x)).unwrap_or_else(|| panic!("cannot evaluate {text:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluator_basics() {
        assert_eq!(
            fval("10 × sin 35°", None).map(|v| (v * 100.0).round()),
            Some(574.0)
        );
        assert_eq!(
            fval("√3/2", None).map(|v| (v * 1000.0).round()),
            Some(866.0)
        );
        assert_eq!(fval("(x − 3)(x + 3)", Some(4.0)), Some(7.0));
        assert_eq!(fval("tan⁻¹(1)", None).map(f64::round), Some(45.0));
        assert_eq!(fval("−2x^2 + 3", Some(2.0)), Some(-5.0));
        assert_eq!(fval("2(0 − x × x)", Some(3.0)), Some(-18.0));
        assert!(close(simpson(&|x| 3.0 * x * x + 1.0, 0.0, 2.0), 10.0, 1e-9));
        assert!(close(deriv(&|x| x * x * x, 2.0), 12.0, 1e-6));
        assert_eq!(fval("m", None), None);
    }
}

#[test]
fn symbolic_power_forms() {
    for ok in [
        "a·x^n becomes n·a·x^(n − 1).",
        "x^n → x^(n + 1) ÷ (n + 1); k → kx",
        "(x^n)",
        "x^2 + 2^3, x^(−1)",
        "x^n",
        "V = a × a × a = a^3",
        "V = side × side × side = side³",
    ] {
        assert_eq!(symbolic_powers_ok(ok), Ok(()), "{ok}");
    }
    for bad in [
        "a·x^n-ren deribatua",
        "ax^n",
        "x^(n-1)",
        "x^(n−1)",
        "x^nm",
        "x^k(2)",
        "V = side^3",
        "lado^3",
        "px^2",
    ] {
        assert!(symbolic_powers_ok(bad).is_err(), "{bad}");
    }
}
