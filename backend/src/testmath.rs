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
        // World 14 (cycle 28, docs/API.md "World 14 notation"): a number (or a bracketed
        // fraction) to the power x or t: `2^x`, `(1/2)^t`, `1.1^t`, `2^(x + 1)`, `2^(3x)`.
        if i >= 1 && (c[i - 1].is_ascii_digit() || c[i - 1] == ')') {
            let rest: String = c[i + 1..].iter().collect();
            let ok = if let Some(r) = rest.strip_prefix('(') {
                let inner: String = r.chars().take_while(|x| *x != ')').collect();
                r.len() > inner.len()
                    && inner.chars().any(|x| x == 'x' || x == 't')
                    && inner
                        .chars()
                        .all(|x| x.is_ascii_digit() || "xt +−".contains(x))
            } else {
                let after = c.get(i + 2).copied();
                matches!(next, Some('x' | 't'))
                    && !after.is_some_and(|a| a.is_alphanumeric() || a == '(' || a == '^')
            };
            if ok {
                continue;
            }
        }
        // World 15 (cycle 29, docs/API.md "World 15 notation"): `e^(3x)`, `e^(−2x)`,
        // `e^(3x − 1)`, `e^(kx)` (Euler's number to a bracketed exponent in x), and a power of a
        // bracket to the n (`(ax + b)^n`).
        if i >= 1 && c[i - 1] == 'e' && (i < 2 || !c[i - 2].is_alphabetic()) {
            let rest: String = c[i + 1..].iter().collect();
            if let Some(r) = rest.strip_prefix('(') {
                let inner: String = r.chars().take_while(|x| *x != ')').collect();
                if r.len() > inner.len()
                    && inner.contains('x')
                    && inner
                        .chars()
                        .all(|x| x.is_ascii_digit() || "xk +−.".contains(x))
                {
                    continue;
                }
            }
        }
        if i >= 1 && c[i - 1] == ')' {
            let rest: String = c[i + 1..].iter().collect();
            let after = c.get(i + 2).copied();
            let bare_n = next == Some('n')
                && !after.is_some_and(|a| a.is_alphanumeric() || a == '(' || a == '^');
            if bare_n || rest.starts_with("(n − 1)") {
                continue;
            }
        }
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
                    // Cycle 29: also `3e^(3x)` and `2√(2x + 1)`.
                    Some('x') | Some('(') | Some('e') | Some('√') => v *= self.pow()?,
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
            // Cycle 28: `log₂ 8` (base in subscript digits) and `ln 7`.
            if self.starts("log") {
                self.i += 3;
                let mut b = 0u32;
                let mut digits = 0;
                while let Some(d) = self.peek().filter(|c| ('₀'..='₉').contains(c)) {
                    b = b * 10 + (d as u32 - '₀' as u32);
                    self.i += 1;
                    digits += 1;
                }
                (digits > 0).then_some(())?;
                let v = self.atom()?;
                return Some(v.ln() / (b as f64).ln());
            }
            if self.starts("ln") {
                self.i += 2;
                return Some(self.atom()?.ln());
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
                    // Cycle 29: `√(2x + 1)` covers the bracket.
                    if self.peek() == Some('(') {
                        return Some(self.atom()?.sqrt());
                    }
                    Some(self.number()?.sqrt())
                }
                // Cycle 29: Euler's number (`e^(3x)`).
                'e' => {
                    self.i += 1;
                    Some(std::f64::consts::E)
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

// ------------------------------------------------------------------ interactive kinds (cycle 21)

/// Value of a display item in the practice notation (`3/4`, `0.75`, `2^5`, `√30`, `√3/2`,
/// `sin 30°`, `25%`, `−5`, ASCII `-5`), independent of the exact parsers.
pub fn item_value(s: &str) -> Option<f64> {
    let s = s.trim().replace('-', "−");
    match s.strip_suffix('%') {
        Some(p) => fval(p, None).map(|v| v / 100.0),
        None => fval(&s, None),
    }
}

/// The solution of an order question from the items' values: indices smallest first (`desc`:
/// largest first). `None` if two values tie (the order would not be unique).
pub fn solve_order(values: &[f64], desc: bool) -> Option<Vec<usize>> {
    let mut idx: Vec<usize> = (0..values.len()).collect();
    idx.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
    if idx
        .windows(2)
        .any(|w| close(values[w[0]], values[w[1]], 1e-9))
    {
        return None;
    }
    if desc {
        idx.reverse();
    }
    Some(idx)
}

/// The solution of a match question from keys (the value each left item has, the value each
/// right item has): for each left index, the only right index with the same key. `None` if a
/// left item has no partner or more than one (the matching would not be unique).
pub fn solve_match(left: &[f64], right: &[f64]) -> Option<Vec<usize>> {
    let mut out = Vec::with_capacity(left.len());
    for l in left {
        let hits: Vec<usize> = (0..right.len())
            .filter(|&j| close(*l, right[j], 1e-9))
            .collect();
        if hits.len() != 1 {
            return None;
        }
        out.push(hits[0]);
    }
    let mut seen = out.clone();
    seen.sort_unstable();
    seen.dedup();
    (seen.len() == right.len() && out.len() == right.len()).then_some(out)
}

/// The tick index of `v` on a line from `min` in steps of `step` with `ticks` ticks.
pub fn tick_of(min: f64, step: f64, ticks: usize, v: f64) -> Option<usize> {
    let k = (v - min) / step;
    let r = k.round();
    (close(k, r, 1e-9) && r >= 0.0 && (r as usize) < ticks).then_some(r as usize)
}

/// Solves a one-step (linear) equation `lhs = rhs` in x numerically.
pub fn solve_linear(eq: &str) -> Option<f64> {
    let (l, r) = eq.split_once(" = ")?;
    let g = |x: f64| Some(fval(l, Some(x))? - fval(r, Some(x))?);
    let (g0, g1) = (g(0.0)?, g(1.0)?);
    let slope = g1 - g0;
    (slope.abs() > 1e-12).then_some(-g0 / slope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_solvers() {
        assert_eq!(item_value("25%"), Some(0.25));
        assert_eq!(item_value("-3"), Some(-3.0));
        assert!(close(item_value("√3/2").unwrap(), 3f64.sqrt() / 2.0, 1e-12));
        assert!(close(item_value("sin 30°").unwrap(), 0.5, 1e-12));
        assert_eq!(item_value("2^5"), Some(32.0));
        assert_eq!(solve_order(&[3.0, 1.0, 2.0], false), Some(vec![1, 2, 0]));
        assert_eq!(solve_order(&[3.0, 1.0, 2.0], true), Some(vec![0, 2, 1]));
        assert_eq!(solve_order(&[1.0, 1.0, 2.0], false), None);
        assert_eq!(
            solve_match(&[1.0, 2.0, 3.0], &[3.0, 1.0, 2.0]),
            Some(vec![1, 2, 0])
        );
        assert_eq!(solve_match(&[1.0, 2.0], &[1.0, 1.0]), None);
        assert_eq!(tick_of(-10.0, 1.0, 21, 2.0), Some(12));
        assert_eq!(tick_of(0.0, 0.25, 5, 0.6), None);
        assert_eq!(solve_linear("x/4 = 5"), Some(20.0));
        assert_eq!(solve_linear("3x = 21"), Some(7.0));
        assert_eq!(solve_linear("x − 4 = 9"), Some(13.0));
    }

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
        // Cycle 29: roots of brackets, Euler's number, natural logarithms of brackets.
        assert!(close(fval("√(2x + 1)", Some(4.0)).unwrap(), 3.0, 1e-12));
        assert!(close(
            fval("2 ÷ (2√(2x + 1))", Some(4.0)).unwrap(),
            1.0 / 3.0,
            1e-12
        ));
        assert!(close(fval("3e^(3x)", Some(0.0)).unwrap(), 3.0, 1e-12));
        assert!(close(fval("ln(2x + 1)", Some(0.0)).unwrap(), 0.0, 1e-12));
        assert!(close(fval("−e^(−2x)/2", Some(0.0)).unwrap(), -0.5, 1e-12));
        assert!(close(fval("12(3x + 1)^3", Some(0.0)).unwrap(), 12.0, 1e-12));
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
        "f′(x) = 3e^(3x), e^(−2x), e^(3x − 1), e^(kx), e^x, e^u",
        "(ax + b)^n → n(ax + b)^(n − 1)",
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
