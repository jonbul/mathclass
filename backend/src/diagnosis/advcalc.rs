//! World 15 (cycle 29, advanced calculus): a stored question recovered from its expression and
//! English prompt (docs/API.md "World 15 notation"), solved independently of the generators
//! with exact fractions, plus the mistake heuristics.

use super::poly::{self, Poly};
use super::problem::Ans;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::{parse_number, Ratio};
use crate::l10n::L10n;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "product_quotient_rule",
    "chain_rule",
    "optimisation",
    "area_under_curve",
    "differential_equations_intro",
];

type Q = Ratio;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdvCalc {
    /// `f(x) = u·v → f′(a) = ?`.
    ProdVal { u: Poly, v: Poly, a: i64 },
    /// `f(x) = u/v → f′(a) = ?`.
    QuotVal { u: Poly, v: Poly, a: i64 },
    /// `f(x) = u·v → f′(x) = ?` (choice).
    ProdExpr { u: Poly, v: Poly },
    /// `f(x) = (px + q)/(x + d) → f′(x) = ?` (choice).
    QuotExpr { u: Poly, v: Poly },
    /// `f(x) = (inner)^k → f′(a) = ?`.
    PowVal { inner: Poly, k: u32, a: i64 },
    /// `f(x) = √(inner) → f′(a) = ?`.
    RootVal { inner: Poly, a: i64 },
    /// `f(x) = (inner)^k → f′(x) = ?` (choice).
    PowExpr { inner: Poly, k: u32 },
    /// `f(x) = e^(kx) → f′(x) = ?` (choice).
    ExpExpr { k: i64 },
    /// `f(x) = ln(inner) → f′(x) = ?` (choice).
    LnExpr { inner: Poly },
    /// An optimisation model.
    Opt {
        f: Poly,
        letter: char,
        /// Twice the upper end of the domain (None: `x > 0`).
        hi2: Option<i64>,
        max: bool,
        ask_x: bool,
        wall: bool,
    },
    /// `y = f, a ≤ x ≤ b → A = ?`.
    Area { f: Poly, a: i64, b: i64 },
    /// `y = f, y = g → A = ?`.
    Between { f: Poly, g: Poly },
    /// `dy/dx = p, y(x0) = y0 → y(b) = ?`.
    DeVal { p: Poly, x0: i64, y0: i64, b: i64 },
    /// `dy/dx = ky, y(0) = a → y = ?` (choice).
    DeExp { k: i64, a: i64 },
    /// `dy/dx = p → y = ?` (choice; any constant works, the right choice has C = 0).
    DePoly { p: Poly },
}

fn qi(v: i64) -> Q {
    eval::int(v)
}

fn int(s: &str) -> Option<i64> {
    let s = s.trim().replace('\u{2212}', "-");
    s.parse().ok()
}

/// The inside of a leading bracket and the rest: `(2x + 1)(x − 3)` → (`2x + 1`, `(x − 3)`).
fn bracket(s: &str) -> Option<(&str, &str)> {
    let s = s.strip_prefix('(')?;
    let mut depth = 1;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&s[..i], &s[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

/// The whole string is one bracket: its inside.
fn only_bracket(s: &str) -> Option<&str> {
    let (inner, rest) = bracket(s)?;
    rest.is_empty().then_some(inner)
}

fn split_arrow(e: &str) -> Option<(&str, &str)> {
    let (l, r) = e.split_once(" → ")?;
    Some((l.trim(), r.trim().strip_suffix("= ?")?.trim()))
}

/// `f′(2)` → Some(2), `f′(x)` → None.
fn prime_at(r: &str) -> Option<Option<i64>> {
    let inner = r.strip_prefix("f′(")?.strip_suffix(')')?;
    if inner == "x" {
        Some(None)
    } else {
        Some(Some(int(inner)?))
    }
}

/// `x^2(3x − 1)`, `x(2x − 5)`, `(2x + 1)(x − 3)`.
fn product(body: &str) -> Option<(Poly, Poly)> {
    if body.starts_with('(') {
        let (u, rest) = bracket(body)?;
        return Some((poly::parse(u)?, poly::parse(only_bracket(rest)?)?));
    }
    let i = body.find('(')?;
    let u = poly::parse(&body[..i])?;
    Some((u, poly::parse(only_bracket(&body[i..])?)?))
}

/// `(2x + 1)/(x − 3)`.
fn quotient(body: &str) -> Option<(Poly, Poly)> {
    let (u, rest) = bracket(body)?;
    let v = only_bracket(rest.strip_prefix('/')?)?;
    Some((poly::parse(u)?, poly::parse(v)?))
}

/// `(3x + 1)^4`.
fn power(body: &str) -> Option<(Poly, u32)> {
    let (inner, rest) = bracket(body)?;
    let k: u32 = rest.strip_prefix('^')?.parse().ok()?;
    Some((poly::parse(inner)?, k))
}

/// `3x`, `−2x`, `x` → k.
fn kx(s: &str) -> Option<i64> {
    let p = poly::parse(s)?;
    (p.degree() == 1 && p.coef(0).num == 0 && p.coef(1).den == 1).then(|| p.coef(1).num as i64)
}

/// `3y`, `−2y` → k.
fn ky(s: &str) -> Option<i64> {
    let c = s.strip_suffix('y')?;
    match c {
        "" => Some(1),
        "\u{2212}" => Some(-1),
        _ => int(c),
    }
}

/// `y(0) = 5` → (0, 5).
fn start(s: &str) -> Option<(i64, i64)> {
    let (l, r) = s.split_once(" = ")?;
    let x = int(l.strip_prefix("y(")?.strip_suffix(')')?)?;
    Some((x, int(r)?))
}

pub fn parse(key: &str, e: &str, prompt: &str) -> Option<AdvCalc> {
    use AdvCalc as A;
    let (lhs, asked) = split_arrow(e)?;
    match key {
        "product_quotient_rule" => {
            let body = lhs.strip_prefix("f(x) = ")?;
            let at = prime_at(asked)?;
            if body.contains(")/(") {
                let (u, v) = quotient(body)?;
                Some(match at {
                    Some(a) => A::QuotVal { u, v, a },
                    None => A::QuotExpr { u, v },
                })
            } else {
                let (u, v) = product(body)?;
                Some(match at {
                    Some(a) => A::ProdVal { u, v, a },
                    None => A::ProdExpr { u, v },
                })
            }
        }
        "chain_rule" => {
            let body = lhs.strip_prefix("f(x) = ")?;
            let at = prime_at(asked)?;
            if let Some(r) = body.strip_prefix('√') {
                let inner = poly::parse(only_bracket(r)?)?;
                return Some(A::RootVal { inner, a: at? });
            }
            if let Some(r) = body.strip_prefix("e^") {
                at.is_none().then_some(())?;
                let k = if r == "x" { 1 } else { kx(only_bracket(r)?)? };
                return Some(A::ExpExpr { k });
            }
            if let Some(r) = body.strip_prefix("ln") {
                at.is_none().then_some(())?;
                return Some(A::LnExpr {
                    inner: poly::parse(only_bracket(r)?)?,
                });
            }
            let (inner, k) = power(body)?;
            Some(match at {
                Some(a) => A::PowVal { inner, k, a },
                None => A::PowExpr { inner, k },
            })
        }
        "optimisation" => {
            let mut chars = lhs.chars();
            let letter = chars.next()?;
            let rest = chars.as_str().strip_prefix("(x) = ")?;
            let (body, domain) = rest.split_once(", ")?;
            let f = poly::parse(body)?;
            let hi2 = if domain == "x > 0" {
                None
            } else {
                let hi = parse_number(domain.strip_prefix("0 < x < ")?)?;
                let h2 = eval::mul(hi, qi(2))?;
                (h2.den == 1).then_some(())?;
                Some(h2.num as i64)
            };
            let ask_x = match asked {
                "x" => true,
                s if s.chars().eq(std::iter::once(letter)) => false,
                _ => return None,
            };
            let max = if prompt.contains("largest") {
                true
            } else if prompt.contains("smallest") {
                false
            } else {
                return None;
            };
            Some(A::Opt {
                f,
                letter,
                hi2,
                max,
                ask_x,
                wall: prompt.contains("wall"),
            })
        }
        "area_under_curve" => {
            (asked == "A").then_some(())?;
            let (a, b) = lhs.split_once(", ")?;
            let f = poly::parse(a.strip_prefix("y = ")?)?;
            if let Some(g) = b.strip_prefix("y = ") {
                return Some(A::Between {
                    f,
                    g: poly::parse(g)?,
                });
            }
            let (lo, rest) = b.split_once(" ≤ x ≤ ")?;
            Some(A::Area {
                f,
                a: int(lo)?,
                b: int(rest)?,
            })
        }
        "differential_equations_intro" => {
            let rhs = lhs.strip_prefix("dy/dx = ")?;
            match rhs.split_once(", ") {
                Some((r, s)) => {
                    let (x0, y0) = start(s)?;
                    if let Some(k) = ky(r) {
                        (asked == "y" && x0 == 0).then_some(())?;
                        return Some(A::DeExp { k, a: y0 });
                    }
                    let b = int(asked.strip_prefix("y(")?.strip_suffix(')')?)?;
                    Some(A::DeVal {
                        p: poly::parse(r)?,
                        x0,
                        y0,
                        b,
                    })
                }
                None => {
                    (asked == "y").then_some(())?;
                    Some(A::DePoly {
                        p: poly::parse(rhs)?,
                    })
                }
            }
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ solving

fn at(p: &Poly, x: Q) -> Option<Q> {
    p.at(x)
}

fn ai(p: &Poly, x: i64) -> Option<Q> {
    p.at_int(x)
}

fn add(a: Q, b: Q) -> Option<Q> {
    eval::add(a, b)
}

fn sub(a: Q, b: Q) -> Option<Q> {
    eval::sub(a, b)
}

fn mul(a: Q, b: Q) -> Option<Q> {
    eval::mul(a, b)
}

fn div(a: Q, b: Q) -> Option<Q> {
    eval::div(a, b)
}

fn abs(v: Q) -> Q {
    if v.num < 0 {
        eval::neg(v)
    } else {
        v
    }
}

fn qpow(b: Q, k: u32) -> Option<Q> {
    (0..k).try_fold(qi(1), |acc, _| mul(acc, b))
}

fn isqrt(v: i128) -> Option<i128> {
    if v < 0 {
        return None;
    }
    let r = (v as f64).sqrt().round() as i128;
    (r - 1..=r + 1).find(|x| *x >= 0 && x * x == v)
}

fn qsqrt(v: Q) -> Option<Q> {
    eval::div(
        eval::int(isqrt(v.num)? as i64),
        eval::int(isqrt(v.den)? as i64),
    )
}

/// The rational roots of a polynomial of degree 1 or 2, smallest first.
fn roots(p: &Poly) -> Option<Vec<Q>> {
    match p.degree() {
        1 if !p.is_zero() => Some(vec![div(eval::neg(p.coef(0)), p.coef(1))?]),
        2 => {
            let (c, b, a) = (p.coef(0), p.coef(1), p.coef(2));
            let disc = sub(mul(b, b)?, mul(qi(4), mul(a, c)?)?)?;
            if disc.num < 0 {
                return Some(vec![]);
            }
            let d = qsqrt(disc)?;
            let two_a = mul(qi(2), a)?;
            let mut v = vec![
                div(sub(eval::neg(b), d)?, two_a)?,
                div(add(eval::neg(b), d)?, two_a)?,
            ];
            v.sort_by(|x, y| (x.num * y.den).cmp(&(y.num * x.den)));
            v.dedup();
            Some(v)
        }
        _ => None,
    }
}

fn lt(a: Q, b: Q) -> bool {
    a.num * b.den < b.num * a.den
}

/// The definite integral of p from a to b.
fn integral(p: &Poly, a: Q, b: Q) -> Option<Q> {
    let f = p.antideriv()?;
    sub(at(&f, b)?, at(&f, a)?)
}

/// x^n → x^(n + 1) (not divided).
fn not_divided(p: &Poly) -> Poly {
    let mut v = vec![qi(0)];
    v.extend(p.0.iter().copied());
    Poly(v)
}

fn text(p: &Poly) -> Option<String> {
    poly::text(p)
}

/// `(2x + 1)`.
fn br(p: &Poly) -> Option<String> {
    Some(format!("({})", text(p)?))
}

fn pw(base: &str, k: u32) -> String {
    if k == 1 {
        base.to_string()
    } else {
        format!("{base}^{k}")
    }
}

/// A coefficient before a bracket or `e` (1 and −1 as `` and `−`).
fn coef(c: i64) -> String {
    match c {
        1 => String::new(),
        -1 => "\u{2212}".into(),
        _ => n(c),
    }
}

/// `e^(3x)`, `e^(−2x − 1)`, `e^x`.
fn e_pow(k: i64, shift: i64) -> Option<String> {
    if k == 1 && shift == 0 {
        return Some("e^x".into());
    }
    Some(format!("e^({})", text(&Poly::from_ints(&[shift, k]))?))
}

/// The roots of the optimisation model's derivative, all whole numbers.
fn opt_roots(f: &Poly) -> Option<Vec<i64>> {
    roots(&f.deriv())?
        .into_iter()
        .map(|r| (r.den == 1).then_some(r.num as i64))
        .collect()
}

fn inside(hi2: Option<i64>, x: i64) -> bool {
    x > 0 && hi2.is_none_or(|h| 2 * x < h)
}

impl AdvCalc {
    fn opt_best(&self) -> Option<i64> {
        let AdvCalc::Opt { f, hi2, max, .. } = self else {
            return None;
        };
        let d2 = f.deriv().deriv();
        let best: Vec<i64> = opt_roots(f)?
            .into_iter()
            .filter(|x| inside(*hi2, *x))
            .filter(|x| ai(&d2, *x).is_some_and(|v| if *max { v.num < 0 } else { v.num > 0 }))
            .collect();
        (best.len() == 1).then(|| best[0])
    }

    /// The parts of an area (each integral between consecutive cut points).
    fn area_parts(&self) -> Option<Vec<Q>> {
        match self {
            AdvCalc::Area { f, a, b } => {
                let mut cuts = vec![qi(*a)];
                if f.degree() >= 1 {
                    for r in roots(f)? {
                        if lt(qi(*a), r) && lt(r, qi(*b)) {
                            cuts.push(r);
                        }
                    }
                }
                cuts.push(qi(*b));
                cuts.windows(2).map(|w| integral(f, w[0], w[1])).collect()
            }
            AdvCalc::Between { f, g } => {
                let h = f.sub(g)?;
                let rs = roots(&h)?;
                (rs.len() == 2).then_some(())?;
                Some(vec![integral(&h, rs[0], rs[1])?])
            }
            _ => None,
        }
    }

    fn value(&self) -> Option<Q> {
        use AdvCalc as A;
        Some(match self {
            A::ProdVal { u, v, a } => {
                let (du, dv) = (u.deriv(), v.deriv());
                add(
                    mul(ai(&du, *a)?, ai(v, *a)?)?,
                    mul(ai(u, *a)?, ai(&dv, *a)?)?,
                )?
            }
            A::QuotVal { u, v, a } => {
                let (du, dv) = (u.deriv(), v.deriv());
                let va = ai(v, *a)?;
                let top = sub(mul(ai(&du, *a)?, va)?, mul(ai(u, *a)?, ai(&dv, *a)?)?)?;
                div(top, mul(va, va)?)?
            }
            A::PowVal { inner, k, a } => {
                let ia = ai(inner, *a)?;
                let p = qpow(ia, k - 1)?;
                mul(mul(qi(*k as i64), p)?, ai(&inner.deriv(), *a)?)?
            }
            A::RootVal { inner, a } => {
                let root = qsqrt(ai(inner, *a)?)?;
                (root.num != 0).then_some(())?;
                div(ai(&inner.deriv(), *a)?, mul(qi(2), root)?)?
            }
            A::Opt { f, ask_x, .. } => {
                let x = self.opt_best()?;
                if *ask_x {
                    qi(x)
                } else {
                    ai(f, x)?
                }
            }
            A::Area { .. } | A::Between { .. } => self
                .area_parts()?
                .into_iter()
                .try_fold(qi(0), |acc, v| add(acc, abs(v)))?,
            A::DeVal { p, x0, y0, b } => {
                let f = p.antideriv()?;
                let c = sub(qi(*y0), ai(&f, *x0)?)?;
                add(ai(&f, *b)?, c)?
            }
            _ => return None,
        })
    }

    /// No tolerance: every answer is exact.
    pub fn tolerance(&self) -> Option<Ratio> {
        None
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        use AdvCalc as A;
        Some(match self {
            A::ProdExpr { u, v } => Ans::Text(text(&u.mul(v)?.deriv())?),
            A::QuotExpr { u, v } => {
                // (u′v − uv′) is a constant for linear u and v.
                let top = u.deriv().mul(v)?.sub(&u.mul(&v.deriv())?)?;
                (top.degree() == 0 && !top.is_zero()).then_some(())?;
                Ans::Text(format!("{}/{}^2", text(&top)?, br(v)?))
            }
            A::PowExpr { inner, k } => {
                let c = inner.deriv();
                (c.degree() == 0 && c.coef(0).den == 1).then_some(())?;
                let c = c.coef(0).num as i64 * *k as i64;
                Ans::Text(format!("{}{}", coef(c), pw(&br(inner)?, k - 1)))
            }
            A::ExpExpr { k } => Ans::Text(format!("{}{}", coef(*k), e_pow(*k, 0)?)),
            A::LnExpr { inner } => {
                let c = inner.deriv();
                (c.degree() == 0).then_some(())?;
                Ans::Text(format!("{}/{}", text(&c)?, br(inner)?))
            }
            A::DeExp { k, a } => Ans::Text(format!("y = {}{}", n(*a), e_pow(*k, 0)?)),
            A::DePoly { p } => Ans::Text(format!("y = {}", text(&p.antideriv()?)?)),
            other => Ans::Num(other.value()?),
        })
    }
}

// ------------------------------------------------------------------ heuristics

fn product_cands(c: &AdvCalc, out: &mut Vec<Cand>) -> Option<()> {
    use AdvCalc as A;
    match c {
        A::ProdVal { u, v, a } => {
            let (du, dv) = (u.deriv(), v.deriv());
            let (ua, va, dua, dva) = (ai(u, *a)?, ai(v, *a)?, ai(&du, *a)?, ai(&dv, *a)?);
            let ans = c.value()?;
            let (m, s) = (rs(mul(dua, dva)?), rs(ans));
            out.push(Cand::num(
                "derivatives_multiplied",
                mul(dua, dva)?,
                l5!(
                    "The derivative of a product is not the product of the derivatives ({m}): use f′ = u′·v + u·v′, which gives {s}.",
                    "La derivada de un producto no es el producto de las derivadas ({m}): usa f′ = u′·v + u·v′, que da {s}.",
                    "Biderkadura baten deribatua ez da deribatuen biderkadura ({m}): erabili f′ = u′·v + u·v′; {s} ematen du.",
                    "La derivada d’un producte no és el producte de les derivades ({m}): fes servir f′ = u′·v + u·v′, que dona {s}.",
                    "A derivada dun produto non é o produto das derivadas ({m}): usa f′ = u′·v + u·v′, que dá {s}.",
                ),
            ));
            out.push(Cand::num(
                "product_rule_subtracted",
                sub(mul(dua, va)?, mul(ua, dva)?)?,
                product_minus(&s),
            ));
            for part in [mul(dua, va)?, mul(ua, dva)?] {
                out.push(Cand::num(
                    "product_rule_term_missing",
                    part,
                    l5!(
                        "The product rule has two terms, u′·v + u·v′; you kept only one. Add both: {s}.",
                        "La regla del producto tiene dos términos, u′·v + u·v′; solo has usado uno. Suma los dos: {s}.",
                        "Biderkaduraren erregelak bi gai ditu, u′·v + u·v′; bakarra erabili duzu. Batu biak: {s}.",
                        "La regla del producte té dos termes, u′·v + u·v′; només n’has fet servir un. Suma’ls tots dos: {s}.",
                        "A regra do produto ten dous termos, u′·v + u·v′; só usaches un. Suma os dous: {s}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "function_not_derivative",
                mul(ua, va)?,
                not_derivative(*a, &s),
            ));
        }
        A::QuotVal { u, v, a } => {
            let (du, dv) = (u.deriv(), v.deriv());
            let (ua, va, dua, dva) = (ai(u, *a)?, ai(v, *a)?, ai(&du, *a)?, ai(&dv, *a)?);
            let ans = c.value()?;
            let top = sub(mul(dua, va)?, mul(ua, dva)?)?;
            let s = rs(ans);
            let not_squared = l5!(
                "The denominator of the quotient rule is v^2, not v: divide by the square, which gives {s}.",
                "El denominador de la regla del cociente es v^2, no v: divide entre el cuadrado, que da {s}.",
                "Zatiduraren erregelaren izendatzailea v^2 da, ez v: zatitu karratuaz; {s} ematen du.",
                "El denominador de la regla del quocient és v^2, no v: divideix entre el quadrat, que dona {s}.",
                "O denominador da regra do cociente é v^2, non v: divide entre o cadrado, que dá {s}.",
            );
            // Cycle 30 (carry-over): with v(a) = −1 dividing by v instead of v^2 gives −f′(a),
            // the same number as a reversed numerator; the squaring is named first then.
            if va == eval::int(-1) {
                out.push(Cand::num(
                    "denominator_not_squared",
                    div(top, va)?,
                    l5!(
                        "The denominator of the quotient rule is v^2 = (−1)^2 = 1, not v = −1 (and the top is u′·v − u·v′, in that order): the answer is {s}.",
                        "El denominador de la regla del cociente es v^2 = (−1)^2 = 1, no v = −1 (y el numerador es u′·v − u·v′, en ese orden): la respuesta es {s}.",
                        "Zatiduraren erregelaren izendatzailea v^2 = (−1)^2 = 1 da, ez v = −1 (eta zenbakitzailea u′·v − u·v′ da, ordena horretan): erantzuna {s} da.",
                        "El denominador de la regla del quocient és v^2 = (−1)^2 = 1, no v = −1 (i el numerador és u′·v − u·v′, en aquest ordre): la resposta és {s}.",
                        "O denominador da regra do cociente é v^2 = (−1)^2 = 1, non v = −1 (e o numerador é u′·v − u·v′, nesa orde): a resposta é {s}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "quotient_numerator_reversed",
                eval::neg(ans),
                l5!(
                    "Order matters on top of the quotient rule: u′·v − u·v′ (not u·v′ − u′·v), so the answer is {s}.",
                    "El orden importa en el numerador de la regla del cociente: u′·v − u·v′ (no u·v′ − u′·v), así que la respuesta es {s}.",
                    "Ordenak garrantzia du zatiduraren erregelaren zenbakitzailean: u′·v − u·v′ (ez u·v′ − u′·v); beraz, erantzuna {s} da.",
                    "L’ordre importa al numerador de la regla del quocient: u′·v − u·v′ (no u·v′ − u′·v), així que la resposta és {s}.",
                    "A orde importa no numerador da regra do cociente: u′·v − u·v′ (non u·v′ − u′·v), así que a resposta é {s}.",
                ),
            ));
            out.push(Cand::num(
                "quotient_numerator_added",
                div(add(mul(dua, va)?, mul(ua, dva)?)?, mul(va, va)?)?,
                quotient_plus(&s),
            ));
            out.push(Cand::num(
                "denominator_not_squared",
                div(top, va)?,
                not_squared,
            ));
            // Cycle 30 (carry-over): not squared and the top reversed as well.
            out.push(Cand::num(
                "denominator_not_squared",
                div(eval::neg(top), va)?,
                l5!(
                    "Two slips in the quotient rule: the top is u′·v − u·v′ (in that order) and the bottom is v^2, not v. The answer is {s}.",
                    "Dos fallos en la regla del cociente: el numerador es u′·v − u·v′ (en ese orden) y el denominador es v^2, no v. La respuesta es {s}.",
                    "Bi akats zatiduraren erregelan: zenbakitzailea u′·v − u·v′ da (ordena horretan) eta izendatzailea v^2, ez v. Erantzuna {s} da.",
                    "Dues errades a la regla del quocient: el numerador és u′·v − u·v′ (en aquest ordre) i el denominador és v^2, no v. La resposta és {s}.",
                    "Dous erros na regra do cociente: o numerador é u′·v − u·v′ (nesa orde) e o denominador é v^2, non v. A resposta é {s}.",
                ),
            ));
            if dva.num != 0 {
                out.push(Cand::num(
                    "derivatives_divided",
                    div(dua, dva)?,
                    derivatives_divided(&s),
                ));
            }
            if va.num != 0 {
                out.push(Cand::num(
                    "function_not_derivative",
                    div(ua, va)?,
                    not_derivative(*a, &s),
                ));
            }
        }
        A::ProdExpr { u, v } => {
            let (du, dv) = (u.deriv(), v.deriv());
            let right = text(&u.mul(v)?.deriv())?;
            out.push(Cand::text(
                "derivatives_multiplied",
                text(&du.mul(&dv)?)?,
                l5!(
                    "The derivative of a product is not the product of the derivatives: use f′ = u′·v + u·v′, which gives {right}.",
                    "La derivada de un producto no es el producto de las derivadas: usa f′ = u′·v + u·v′, que da {right}.",
                    "Biderkadura baten deribatua ez da deribatuen biderkadura: erabili f′ = u′·v + u·v′; {right} ematen du.",
                    "La derivada d’un producte no és el producte de les derivades: fes servir f′ = u′·v + u·v′, que dona {right}.",
                    "A derivada dun produto non é o produto das derivadas: usa f′ = u′·v + u·v′, que dá {right}.",
                ),
            ));
            out.push(Cand::text(
                "product_rule_subtracted",
                text(&du.mul(v)?.sub(&u.mul(&dv)?)?)?,
                product_minus(&right),
            ));
            for part in [du.mul(v)?, u.mul(&dv)?] {
                out.push(Cand::text(
                    "product_rule_term_missing",
                    text(&part)?,
                    l5!(
                        "The product rule has two terms, u′·v + u·v′; you kept only one. Add both: {right}.",
                        "La regla del producto tiene dos términos, u′·v + u·v′; solo has usado uno. Suma los dos: {right}.",
                        "Biderkaduraren erregelak bi gai ditu, u′·v + u·v′; bakarra erabili duzu. Batu biak: {right}.",
                        "La regla del producte té dos termes, u′·v + u·v′; només n’has fet servir un. Suma’ls tots dos: {right}.",
                        "A regra do produto ten dous termos, u′·v + u·v′; só usaches un. Suma os dous: {right}.",
                    ),
                ));
            }
            out.push(Cand::text(
                "function_not_derivative",
                text(&u.mul(v)?)?,
                l5!(
                    "That is f(x) multiplied out, not its derivative: differentiate with the product rule to get {right}.",
                    "Eso es f(x) desarrollada, no su derivada: deriva con la regla del producto para obtener {right}.",
                    "Hori f(x) garatuta da, ez haren deribatua: deribatu biderkaduraren erregelarekin, eta {right} lortuko duzu.",
                    "Això és f(x) desenvolupada, no la seva derivada: deriva amb la regla del producte per obtenir {right}.",
                    "Iso é f(x) desenvolvida, non a súa derivada: deriva coa regra do produto para obter {right}.",
                ),
            ));
        }
        A::QuotExpr { u, v } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            let top = u.deriv().mul(v)?.sub(&u.mul(&v.deriv())?)?;
            let k = top.coef(0);
            let den = br(v)?;
            out.push(Cand::text(
                "quotient_numerator_reversed",
                format!("{}/{den}^2", rs(eval::neg(k))),
                l5!(
                    "Order matters on top of the quotient rule: u′·v − u·v′ (not u·v′ − u′·v), so the derivative is {right}.",
                    "El orden importa en el numerador de la regla del cociente: u′·v − u·v′ (no u·v′ − u′·v), así que la derivada es {right}.",
                    "Ordenak garrantzia du zatiduraren erregelaren zenbakitzailean: u′·v − u·v′ (ez u·v′ − u′·v); beraz, deribatua {right} da.",
                    "L’ordre importa al numerador de la regla del quocient: u′·v − u·v′ (no u·v′ − u′·v), així que la derivada és {right}.",
                    "A orde importa no numerador da regra do cociente: u′·v − u·v′ (non u·v′ − u′·v), así que a derivada é {right}.",
                ),
            ));
            out.push(Cand::text(
                "denominator_not_squared",
                format!("{}/{den}", rs(k)),
                l5!(
                    "The denominator of the quotient rule is v^2, not v: the derivative is {right}.",
                    "El denominador de la regla del cociente es v^2, no v: la derivada es {right}.",
                    "Zatiduraren erregelaren izendatzailea v^2 da, ez v: deribatua {right} da.",
                    "El denominador de la regla del quocient és v^2, no v: la derivada és {right}.",
                    "O denominador da regra do cociente é v^2, non v: a derivada é {right}.",
                ),
            ));
            let (du, dv) = (u.deriv(), v.deriv());
            if du.degree() == 0 && dv.degree() == 0 && !dv.is_zero() {
                out.push(Cand::text(
                    "derivatives_divided",
                    rs(div(du.coef(0), dv.coef(0))?),
                    derivatives_divided(&right),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

fn product_minus(s: &str) -> L10n {
    l5!(
        "The two terms of the product rule are added: u′·v + u·v′ (not u′·v − u·v′). The answer is {s}.",
        "Los dos términos de la regla del producto se suman: u′·v + u·v′ (no u′·v − u·v′). La respuesta es {s}.",
        "Biderkaduraren erregelaren bi gaiak batu egiten dira: u′·v + u·v′ (ez u′·v − u·v′). Erantzuna {s} da.",
        "Els dos termes de la regla del producte se sumen: u′·v + u·v′ (no u′·v − u·v′). La resposta és {s}.",
        "Os dous termos da regra do produto suman: u′·v + u·v′ (non u′·v − u·v′). A resposta é {s}.",
    )
}

fn quotient_plus(s: &str) -> L10n {
    l5!(
        "The top of the quotient rule is a subtraction: u′·v − u·v′ (not u′·v + u·v′). The answer is {s}.",
        "El numerador de la regla del cociente es una resta: u′·v − u·v′ (no u′·v + u·v′). La respuesta es {s}.",
        "Zatiduraren erregelaren zenbakitzailea kenketa bat da: u′·v − u·v′ (ez u′·v + u·v′). Erantzuna {s} da.",
        "El numerador de la regla del quocient és una resta: u′·v − u·v′ (no u′·v + u·v′). La resposta és {s}.",
        "O numerador da regra do cociente é unha resta: u′·v − u·v′ (non u′·v + u·v′). A resposta é {s}.",
    )
}

fn not_derivative(a: i64, s: &str) -> L10n {
    let a = n(a);
    l5!(
        "That is f({a}), the value of the function, not of its derivative: f′({a}) = {s}.",
        "Eso es f({a}), el valor de la función, no de su derivada: f′({a}) = {s}.",
        "Hori f({a}) da, funtzioaren balioa, ez haren deribatuarena: f′({a}) = {s}.",
        "Això és f({a}), el valor de la funció, no de la seva derivada: f′({a}) = {s}.",
        "Iso é f({a}), o valor da función, non da súa derivada: f′({a}) = {s}.",
    )
}

fn derivatives_divided(s: &str) -> L10n {
    l5!(
        "The derivative of a quotient is not u′ ÷ v′: use f′ = (u′·v − u·v′) ÷ v^2, which gives {s}.",
        "La derivada de un cociente no es u′ ÷ v′: usa f′ = (u′·v − u·v′) ÷ v^2, que da {s}.",
        "Zatidura baten deribatua ez da u′ ÷ v′: erabili f′ = (u′·v − u·v′) ÷ v^2; {s} ematen du.",
        "La derivada d’un quocient no és u′ ÷ v′: fes servir f′ = (u′·v − u·v′) ÷ v^2, que dona {s}.",
        "A derivada dun cociente non é u′ ÷ v′: usa f′ = (u′·v − u·v′) ÷ v^2, que dá {s}.",
    )
}

fn inner_missing(s: &str) -> L10n {
    l5!(
        "Chain rule: you also have to multiply by the derivative of the inside. The answer is {s}.",
        "Regla de la cadena: también hay que multiplicar por la derivada de lo de dentro. La respuesta es {s}.",
        "Katearen erregela: barrukoaren deribatuaz ere biderkatu behar da. Erantzuna {s} da.",
        "Regla de la cadena: també cal multiplicar per la derivada del de dins. La resposta és {s}.",
        "Regra da cadea: tamén hai que multiplicar pola derivada do de dentro. A resposta é {s}.",
    )
}

fn exponent_kept(s: &str) -> L10n {
    l5!(
        "When you differentiate a power, the exponent goes down by 1: the answer is {s}.",
        "Al derivar una potencia, el exponente baja en 1: la respuesta es {s}.",
        "Berretura bat deribatzean, berretzailea 1 jaisten da: erantzuna {s} da.",
        "En derivar una potència, l’exponent baixa 1: la resposta és {s}.",
        "Ao derivar unha potencia, o expoñente baixa en 1: a resposta é {s}.",
    )
}

fn power_factor(s: &str) -> L10n {
    l5!(
        "The old exponent comes down as a factor in front: the answer is {s}.",
        "El exponente de antes baja delante como factor: la respuesta es {s}.",
        "Lehengo berretzailea aurrera jaisten da biderkagai gisa: erantzuna {s} da.",
        "L’exponent d’abans baixa al davant com a factor: la resposta és {s}.",
        "O expoñente de antes baixa diante como factor: a resposta é {s}.",
    )
}

fn chain_cands(c: &AdvCalc, out: &mut Vec<Cand>) -> Option<()> {
    use AdvCalc as A;
    match c {
        A::PowVal { inner, k, a } => {
            let ia = ai(inner, *a)?;
            let d = ai(&inner.deriv(), *a)?;
            let kq = qi(*k as i64);
            let s = rs(c.value()?);
            let lower = qpow(ia, k - 1)?;
            out.push(Cand::num(
                "chain_inner_missing",
                mul(kq, lower)?,
                inner_missing(&s),
            ));
            out.push(Cand::num(
                "exponent_not_reduced",
                mul(mul(kq, d)?, qpow(ia, *k)?)?,
                exponent_kept(&s),
            ));
            out.push(Cand::num(
                "forgot_power_factor",
                mul(d, lower)?,
                power_factor(&s),
            ));
            out.push(Cand::num(
                "function_not_derivative",
                qpow(ia, *k)?,
                not_derivative(*a, &s),
            ));
        }
        A::RootVal { inner, a } => {
            let root = qsqrt(ai(inner, *a)?)?;
            let d = ai(&inner.deriv(), *a)?;
            let ans = c.value()?;
            let s = rs(ans);
            out.push(Cand::num(
                "root_half_missing",
                div(d, root)?,
                l5!(
                    "√u = u^(1/2): the 1/2 comes down, so the derivative is u′ ÷ (2√u), not u′ ÷ √u. The answer is {s}.",
                    "√u = u^(1/2): el 1/2 baja delante, así que la derivada es u′ ÷ (2√u), no u′ ÷ √u. La respuesta es {s}.",
                    "√u = u^(1/2): 1/2 aurrera jaisten da; beraz, deribatua u′ ÷ (2√u) da, ez u′ ÷ √u. Erantzuna {s} da.",
                    "√u = u^(1/2): l’1/2 baixa al davant, així que la derivada és u′ ÷ (2√u), no u′ ÷ √u. La resposta és {s}.",
                    "√u = u^(1/2): o 1/2 baixa diante, así que a derivada é u′ ÷ (2√u), non u′ ÷ √u. A resposta é {s}.",
                ),
            ));
            if root.num != 0 {
                out.push(Cand::num(
                    "root_derived_like_log",
                    div(d, mul(root, root)?)?,
                    l5!(
                        "u′ ÷ u is the derivative of ln u, not of √u: the derivative of √u is u′ ÷ (2√u). The answer is {s}.",
                        "u′ ÷ u es la derivada de ln u, no de √u: la derivada de √u es u′ ÷ (2√u). La respuesta es {s}.",
                        "u′ ÷ u ln u-ren deribatua da, ez √u-rena: √u-ren deribatua u′ ÷ (2√u) da. Erantzuna {s} da.",
                        "u′ ÷ u és la derivada de ln u, no de √u: la derivada de √u és u′ ÷ (2√u). La resposta és {s}.",
                        "u′ ÷ u é a derivada de ln u, non de √u: a derivada de √u é u′ ÷ (2√u). A resposta é {s}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "chain_inner_missing",
                div(qi(1), mul(qi(2), root)?)?,
                inner_missing(&s),
            ));
            out.push(Cand::num(
                "function_not_derivative",
                root,
                not_derivative(*a, &s),
            ));
            if ans.num != 0 {
                out.push(Cand::num(
                    "fraction_inverted",
                    div(qi(1), ans)?,
                    l5!(
                        "The fraction is upside down: the derivative of the inside goes on top, 2√u underneath. The answer is {s}.",
                        "La fracción está al revés: la derivada de lo de dentro va arriba y 2√u abajo. La respuesta es {s}.",
                        "Zatikia alderantziz dago: barrukoaren deribatua goian doa, eta 2√u behean. Erantzuna {s} da.",
                        "La fracció és al revés: la derivada del de dins va a dalt i 2√u a baix. La resposta és {s}.",
                        "A fracción está ao revés: a derivada do de dentro vai arriba e 2√u abaixo. A resposta é {s}.",
                    ),
                ));
            }
        }
        A::PowExpr { inner, k } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            let b = br(inner)?;
            let d = inner.deriv().coef(0);
            (d.den == 1).then_some(())?;
            let d = d.num as i64;
            let kk = *k as i64;
            out.push(Cand::text(
                "chain_inner_missing",
                format!("{}{}", coef(kk), pw(&b, k - 1)),
                inner_missing(&right),
            ));
            out.push(Cand::text(
                "exponent_not_reduced",
                format!("{}{}", coef(kk * d), pw(&b, *k)),
                exponent_kept(&right),
            ));
            out.push(Cand::text(
                "forgot_power_factor",
                format!("{}{}", coef(d), pw(&b, k - 1)),
                power_factor(&right),
            ));
        }
        A::ExpExpr { k } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            let e = e_pow(*k, 0)?;
            out.push(Cand::text(
                "chain_inner_missing",
                e.clone(),
                inner_missing(&right),
            ));
            let integrated = if *k < 0 {
                format!("\u{2212}{e}/{}", -k)
            } else {
                format!("{e}/{k}")
            };
            out.push(Cand::text(
                "integrated_instead",
                integrated,
                l5!(
                    "Dividing by the number in the exponent integrates e^u; to differentiate, multiply by it: {right}.",
                    "Dividir entre el número del exponente integra e^u; para derivar, multiplica por él: {right}.",
                    "Berretzaileko zenbakiaz zatitzeak e^u integratzen du; deribatzeko, biderkatu haren bidez: {right}.",
                    "Dividir entre el nombre de l’exponent integra e^u; per derivar, multiplica-hi: {right}.",
                    "Dividir entre o número do expoñente integra e^u; para derivar, multiplica por el: {right}.",
                ),
            ));
            out.push(Cand::text(
                "power_rule_on_exponential",
                format!("{}{}", coef(*k), e_pow(*k, -1)?),
                l5!(
                    "e^u is not a power of x: its exponent does not go down by 1. The derivative of e^u is e^u × u′: {right}.",
                    "e^u no es una potencia de x: su exponente no baja en 1. La derivada de e^u es e^u × u′: {right}.",
                    "e^u ez da x-ren berretura bat: haren berretzailea ez da 1 jaisten. e^u funtzioaren deribatua e^u × u′ da: {right}.",
                    "e^u no és una potència de x: el seu exponent no baixa 1. La derivada de e^u és e^u × u′: {right}.",
                    "e^u non é unha potencia de x: o seu expoñente non baixa en 1. A derivada de e^u é e^u × u′: {right}.",
                ),
            ));
        }
        A::LnExpr { inner } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            let b = br(inner)?;
            let d = text(&inner.deriv())?;
            out.push(Cand::text(
                "chain_inner_missing",
                format!("1/{b}"),
                inner_missing(&right),
            ));
            out.push(Cand::text(
                "fraction_inverted",
                format!("{b}/{d}"),
                l5!(
                    "The fraction is upside down: the derivative of ln u is u′ ÷ u, so {right}.",
                    "La fracción está al revés: la derivada de ln u es u′ ÷ u, así que {right}.",
                    "Zatikia alderantziz dago: ln u-ren deribatua u′ ÷ u da; beraz, {right}.",
                    "La fracció és al revés: la derivada de ln u és u′ ÷ u, així que {right}.",
                    "A fracción está ao revés: a derivada de ln u é u′ ÷ u, así que {right}.",
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

fn opt_cands(c: &AdvCalc, out: &mut Vec<Cand>) -> Option<()> {
    let AdvCalc::Opt {
        f,
        letter,
        hi2,
        ask_x,
        wall,
        ..
    } = c
    else {
        return None;
    };
    let x = c.opt_best()?;
    let v = ai(f, x)?;
    let (xs, vs) = (n(x), rs(v));
    let l = letter;
    if *ask_x {
        out.push(Cand::num(
            "optimum_x_value_confused",
            v,
            l5!(
                "{vs} is the best value {l}({xs}) itself; the question asks for x, which is {xs}.",
                "{vs} es el mejor valor, {l}({xs}); la pregunta pide x, que es {xs}.",
                "{vs} balio onena da, {l}({xs}); galderak x eskatzen du, hau da, {xs}.",
                "{vs} és el millor valor, {l}({xs}); la pregunta demana x, que és {xs}.",
                "{vs} é o mellor valor, {l}({xs}); a pregunta pide x, que é {xs}.",
            ),
        ));
    } else {
        out.push(Cand::num(
            "optimum_x_value_confused",
            qi(x),
            l5!(
                "x = {xs} is where the best value is; the question asks for the value itself: {l}({xs}) = {vs}.",
                "x = {xs} es donde está el mejor valor; la pregunta pide el valor mismo: {l}({xs}) = {vs}.",
                "x = {xs} da balio onena dagoen lekua; galderak balioa bera eskatzen du: {l}({xs}) = {vs}.",
                "x = {xs} és on hi ha el millor valor; la pregunta demana el valor mateix: {l}({xs}) = {vs}.",
                "x = {xs} é onde está o mellor valor; a pregunta pide o valor mesmo: {l}({xs}) = {vs}.",
            ),
        ));
        if *wall && f.degree() == 2 {
            // A(x) = Lx − 2x^2: a square of side L/4.
            let big_l = f.coef(1);
            let sq = div(mul(big_l, big_l)?, qi(16))?;
            out.push(Cand::num(
                "wall_side_fenced",
                sq,
                l5!(
                    "The side along the wall needs no fence, so the field is not a square: the largest area is {l}({xs}) = {vs}.",
                    "El lado del muro no necesita valla, así que el campo no es un cuadrado: el área más grande es {l}({xs}) = {vs}.",
                    "Hormaren aldeak ez du hesirik behar; beraz, landa ez da karratua: azalerarik handiena {l}({xs}) = {vs} da.",
                    "El costat del mur no necessita tanca, així que el camp no és un quadrat: l’àrea més gran és {l}({xs}) = {vs}.",
                    "O lado do muro non precisa valado, así que o campo non é un cadrado: a área máis grande é {l}({xs}) = {vs}.",
                ),
            ));
        }
    }
    for r in opt_roots(f)? {
        if r == x {
            continue;
        }
        let rn = n(r);
        if !inside(*hi2, r) {
            if *ask_x {
                out.push(Cand::num(
                    "infeasible_root",
                    qi(r),
                    l5!(
                        "x = {rn} also makes the derivative 0, but it is outside the domain (the shape would be impossible): the answer is x = {xs}.",
                        "x = {rn} también anula la derivada, pero está fuera del dominio (la figura sería imposible): la respuesta es x = {xs}.",
                        "x = {rn} balioak ere deribatua anulatzen du, baina eremutik kanpo dago (irudia ezinezkoa litzateke): erantzuna x = {xs} da.",
                        "x = {rn} també anul·la la derivada, però és fora del domini (la figura seria impossible): la resposta és x = {xs}.",
                        "x = {rn} tamén anula a derivada, pero está fóra do dominio (a figura sería imposible): a resposta é x = {xs}.",
                    ),
                ));
            }
            continue;
        }
        let rv = ai(f, r)?;
        let val = if *ask_x { qi(r) } else { rv };
        out.push(Cand::num(
            "max_min_swapped",
            val,
            l5!(
                "x = {rn} is the other stationary point, but the second derivative there has the wrong sign for what is asked. The answer comes from x = {xs}.",
                "x = {rn} es el otro punto estacionario, pero allí la segunda derivada tiene el signo contrario al pedido. La respuesta sale de x = {xs}.",
                "x = {rn} beste puntu geldikorra da, baina han bigarren deribatuak eskatutakoaren kontrako zeinua du. Erantzuna x = {xs} puntutik ateratzen da.",
                "x = {rn} és l’altre punt estacionari, però allà la segona derivada té el signe contrari al demanat. La resposta surt de x = {xs}.",
                "x = {rn} é o outro punto estacionario, pero alí a segunda derivada ten o signo contrario ao pedido. A resposta sae de x = {xs}.",
            ),
        ));
    }
    Some(())
}

fn area_cands(c: &AdvCalc, out: &mut Vec<Cand>) -> Option<()> {
    use AdvCalc as A;
    let ans = c.value()?;
    let s = rs(ans);
    let parts = c.area_parts()?;
    let net = parts.iter().try_fold(qi(0), |acc, v| add(acc, *v))?;
    out.push(Cand::num(
        "negative_area",
        eval::neg(ans),
        l5!(
            "An area is never negative: a region below the axis (or upper − lower the wrong way round) gives a negative integral, so take its size: {s}.",
            "Un área nunca es negativa: una región bajo el eje (o restar arriba − abajo al revés) da una integral negativa, así que toma su valor absoluto: {s}.",
            "Azalera ez da inoiz negatiboa: ardatzaren azpiko eskualde batek (edo goikoa − behekoa alderantziz kentzeak) integral negatiboa ematen du; beraz, hartu haren balio absolutua: {s}.",
            "Una àrea mai no és negativa: una regió sota l’eix (o restar dalt − baix al revés) dona una integral negativa, així que pren-ne el valor absolut: {s}.",
            "Unha área nunca é negativa: unha rexión baixo o eixe (ou restar arriba − abaixo ao revés) dá unha integral negativa, así que toma o seu valor absoluto: {s}.",
        ),
    ));
    match c {
        A::Area { f, a, b } => {
            if parts.len() > 1 {
                for v in [net, abs(net)] {
                    out.push(Cand::num(
                        "signed_area_net",
                        v,
                        l5!(
                            "The curve crosses the x-axis inside the interval, so one integral lets the parts above and below cancel. Split at the crossing and add the sizes: {s}.",
                            "La curva corta el eje x dentro del intervalo, así que una sola integral hace que las partes de arriba y de abajo se anulen. Divide en el corte y suma los valores absolutos: {s}.",
                            "Kurbak x ardatza mozten du tartearen barruan; beraz, integral bakar batek goiko eta beheko zatiak elkarren artean anulatzen ditu. Zatitu ebaki-puntuan eta batu balio absolutuak: {s}.",
                            "La corba talla l’eix x dins l’interval, així que una sola integral fa que les parts de dalt i de baix s’anul·lin. Divideix al tall i suma els valors absoluts: {s}.",
                            "A curva corta o eixe x dentro do intervalo, así que unha soa integral fai que as partes de arriba e de abaixo se anulen. Divide no corte e suma os valores absolutos: {s}.",
                        ),
                    ));
                }
            } else {
                let fa = f.antideriv()?;
                let (fb, fl) = (ai(&fa, *b)?, ai(&fa, *a)?);
                if fl.num != 0 {
                    for v in [fb, abs(fb)] {
                        out.push(Cand::num(
                            "forgot_lower_limit",
                            v,
                            l5!(
                                "The definite integral is F(upper) − F(lower): you also have to subtract F at the lower limit. The area is {s}.",
                                "La integral definida es F(superior) − F(inferior): también hay que restar F en el límite inferior. El área es {s}.",
                                "Integral mugatua F(goikoa) − F(behekoa) da: beheko mugako F ere kendu behar da. Azalera {s} da.",
                                "La integral definida és F(superior) − F(inferior): també cal restar F al límit inferior. L’àrea és {s}.",
                                "A integral definida é F(superior) − F(inferior): tamén hai que restar F no límite inferior. A área é {s}.",
                            ),
                        ));
                    }
                }
                let g = not_divided(f);
                let nd = sub(ai(&g, *b)?, ai(&g, *a)?)?;
                for v in [nd, abs(nd)] {
                    out.push(Cand::num(
                        "antiderivative_not_divided",
                        v,
                        l5!(
                            "When you integrate x^n, raise the power by 1 and divide by the new power: x^(n + 1) ÷ (n + 1). The area is {s}.",
                            "Al integrar x^n, sube el exponente en 1 y divide entre el nuevo exponente: x^(n + 1) ÷ (n + 1). El área es {s}.",
                            "x^n integratzean, igo berretzailea 1 eta zatitu berretzaile berriaz: x^(n + 1) ÷ (n + 1). Azalera {s} da.",
                            "En integrar x^n, puja l’exponent 1 i divideix entre l’exponent nou: x^(n + 1) ÷ (n + 1). L’àrea és {s}.",
                            "Ao integrar x^n, sobe o expoñente en 1 e divide entre o novo expoñente: x^(n + 1) ÷ (n + 1). A área é {s}.",
                        ),
                    ));
                }
                let d = f.deriv();
                let dv = sub(ai(&d, *b)?, ai(&d, *a)?)?;
                out.push(Cand::num(
                    "differentiated_instead",
                    dv,
                    l5!(
                        "That differentiates the curve; an area needs the antiderivative (integrate): {s}.",
                        "Eso deriva la curva; un área necesita la primitiva (integrar): {s}.",
                        "Horrek kurba deribatzen du; azalerak jatorrizkoa behar du (integratu): {s}.",
                        "Això deriva la corba; una àrea necessita la primitiva (integrar): {s}.",
                        "Iso deriva a curva; unha área precisa a primitiva (integrar): {s}.",
                    ),
                ));
            }
        }
        A::Between { f, g } => {
            let h = f.sub(g)?;
            let rr = roots(&h)?;
            (rr.len() == 2).then_some(())?;
            for p in [f, g] {
                // The signed integral, its size, and the area between that graph and the axis.
                let signed = integral(p, rr[0], rr[1])?;
                // Cycle 30 (carry-over): a graph whose own roots are not rational (no exact
                // area to the axis) still gives its signed integral and its size.
                let to_axis = (|| -> Option<Q> {
                    let mut cuts = vec![rr[0]];
                    if p.degree() >= 1 {
                        for r in roots(p)? {
                            if lt(rr[0], r) && lt(r, rr[1]) {
                                cuts.push(r);
                            }
                        }
                    }
                    cuts.push(rr[1]);
                    cuts.windows(2)
                        .try_fold(qi(0), |acc, w| add(acc, abs(integral(p, w[0], w[1])?)))
                })();
                for v in [Some(signed), Some(abs(signed)), to_axis]
                    .into_iter()
                    .flatten()
                {
                    out.push(Cand::num(
                        "only_one_curve",
                        v,
                        l5!(
                            "That integrates only one of the graphs. The area between them is the integral of (upper − lower): {s}.",
                            "Eso integra solo una de las gráficas. El área entre ellas es la integral de (arriba − abajo): {s}.",
                            "Horrek grafikoetako bat bakarrik integratzen du. Haien arteko azalera (goikoa − behekoa) integralaren balioa da: {s}.",
                            "Això integra només una de les gràfiques. L’àrea entre elles és la integral de (dalt − baix): {s}.",
                            "Iso integra só unha das gráficas. A área entre elas é a integral de (arriba − abaixo): {s}.",
                        ),
                    ));
                }
            }
        }
        _ => {}
    }
    Some(())
}

fn de_cands(c: &AdvCalc, out: &mut Vec<Cand>) -> Option<()> {
    use AdvCalc as A;
    match c {
        A::DeVal { p, x0, y0, b } => {
            let f = p.antideriv()?;
            let s = rs(c.value()?);
            let (fb, fx0) = (ai(&f, *b)?, ai(&f, *x0)?);
            let (bn, x0n, y0n) = (n(*b), n(*x0), n(*y0));
            out.push(Cand::num(
                "constant_of_integration_missing",
                fb,
                l5!(
                    "Integrating gives y = F(x) + C: use y({x0n}) = {y0n} to find C before working out y({bn}). The answer is {s}.",
                    "Al integrar sale y = F(x) + C: usa y({x0n}) = {y0n} para hallar C antes de calcular y({bn}). La respuesta es {s}.",
                    "Integratzean y = F(x) + C ateratzen da: erabili y({x0n}) = {y0n} C aurkitzeko, y({bn}) kalkulatu aurretik. Erantzuna {s} da.",
                    "En integrar surt y = F(x) + C: fes servir y({x0n}) = {y0n} per trobar C abans de calcular y({bn}). La resposta és {s}.",
                    "Ao integrar sae y = F(x) + C: usa y({x0n}) = {y0n} para achar C antes de calcular y({bn}). A resposta é {s}.",
                ),
            ));
            if fx0.num != 0 {
                out.push(Cand::num(
                    "initial_value_as_constant",
                    add(fb, qi(*y0))?,
                    l5!(
                        "C is not the starting value: the start is at x = {x0n}, not x = 0, so solve F({x0n}) + C = {y0n} for C. The answer is {s}.",
                        "C no es el valor inicial: el inicio está en x = {x0n}, no en x = 0, así que resuelve F({x0n}) + C = {y0n} para hallar C. La respuesta es {s}.",
                        "C ez da hasierako balioa: hasiera x = {x0n} puntuan dago, ez x = 0 puntuan; beraz, ebatzi F({x0n}) + C = {y0n} C aurkitzeko. Erantzuna {s} da.",
                        "C no és el valor inicial: l’inici és a x = {x0n}, no a x = 0, així que resol F({x0n}) + C = {y0n} per trobar C. La resposta és {s}.",
                        "C non é o valor inicial: o inicio está en x = {x0n}, non en x = 0, así que resolve F({x0n}) + C = {y0n} para achar C. A resposta é {s}.",
                    ),
                ));
            }
            let g = not_divided(p);
            let nd = add(sub(ai(&g, *b)?, ai(&g, *x0)?)?, qi(*y0))?;
            out.push(Cand::num(
                "antiderivative_not_divided",
                nd,
                l5!(
                    "When you integrate x^n, raise the power by 1 and divide by the new power: x^(n + 1) ÷ (n + 1). The answer is {s}.",
                    "Al integrar x^n, sube el exponente en 1 y divide entre el nuevo exponente: x^(n + 1) ÷ (n + 1). La respuesta es {s}.",
                    "x^n integratzean, igo berretzailea 1 eta zatitu berretzaile berriaz: x^(n + 1) ÷ (n + 1). Erantzuna {s} da.",
                    "En integrar x^n, puja l’exponent 1 i divideix entre l’exponent nou: x^(n + 1) ÷ (n + 1). La resposta és {s}.",
                    "Ao integrar x^n, sobe o expoñente en 1 e divide entre o novo expoñente: x^(n + 1) ÷ (n + 1). A resposta é {s}.",
                ),
            ));
            let d = p.deriv();
            let dv = add(sub(ai(&d, *b)?, ai(&d, *x0)?)?, qi(*y0))?;
            out.push(Cand::num(
                "differentiated_instead",
                dv,
                l5!(
                    "dy/dx is already the derivative: to find y, integrate it (do not differentiate again). The answer is {s}.",
                    "dy/dx ya es la derivada: para hallar y, intégrala (no vuelvas a derivar). La respuesta es {s}.",
                    "dy/dx dagoeneko deribatua da: y aurkitzeko, integratu (ez deribatu berriro). Erantzuna {s} da.",
                    "dy/dx ja és la derivada: per trobar y, integra-la (no tornis a derivar). La resposta és {s}.",
                    "dy/dx xa é a derivada: para achar y, intégraa (non volvas derivar). A resposta é {s}.",
                ),
            ));
        }
        A::DeExp { k, a } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            if *a >= 2 {
                out.push(Cand::text(
                    "exponent_coefficient_swapped",
                    format!("y = {}{}", coef(*k), e_pow(*a, 0)?),
                    l5!(
                        "The starting value goes in front and the rate in the exponent: y = y(0)·e^(kx), so {right}.",
                        "El valor inicial va delante y el ritmo en el exponente: y = y(0)·e^(kx), así que {right}.",
                        "Hasierako balioa aurrean doa, eta abiadura berretzailean: y = y(0)·e^(kx); beraz, {right}.",
                        "El valor inicial va al davant i el ritme a l’exponent: y = y(0)·e^(kx), així que {right}.",
                        "O valor inicial vai diante e o ritmo no expoñente: y = y(0)·e^(kx), así que {right}.",
                    ),
                ));
            }
            let sign = if *k < 0 { "\u{2212}" } else { "+" };
            out.push(Cand::text(
                "linear_instead_of_exponential",
                format!("y = {} {sign} {}x", n(*a), coef(k.abs())),
                l5!(
                    "A rate proportional to y is not a constant rate: the change is exponential, y = y(0)·e^(kx), so {right}.",
                    "Un ritmo proporcional a y no es un ritmo constante: el cambio es exponencial, y = y(0)·e^(kx), así que {right}.",
                    "y-ren proportzionala den abiadura ez da abiadura konstantea: aldaketa esponentziala da, y = y(0)·e^(kx); beraz, {right}.",
                    "Un ritme proporcional a y no és un ritme constant: el canvi és exponencial, y = y(0)·e^(kx), així que {right}.",
                    "Un ritmo proporcional a y non é un ritmo constante: o cambio é exponencial, y = y(0)·e^(kx), así que {right}.",
                ),
            ));
        }
        A::DePoly { p } => {
            let Some(Ans::Text(right)) = c.answer() else {
                return None;
            };
            out.push(Cand::text(
                "antiderivative_not_divided",
                format!("y = {}", text(&not_divided(p))?),
                l5!(
                    "When you integrate x^n, raise the power by 1 and divide by the new power: x^(n + 1) ÷ (n + 1). A solution is {right}.",
                    "Al integrar x^n, sube el exponente en 1 y divide entre el nuevo exponente: x^(n + 1) ÷ (n + 1). Una solución es {right}.",
                    "x^n integratzean, igo berretzailea 1 eta zatitu berretzaile berriaz: x^(n + 1) ÷ (n + 1). Soluzio bat {right} da.",
                    "En integrar x^n, puja l’exponent 1 i divideix entre l’exponent nou: x^(n + 1) ÷ (n + 1). Una solució és {right}.",
                    "Ao integrar x^n, sobe o expoñente en 1 e divide entre o novo expoñente: x^(n + 1) ÷ (n + 1). Unha solución é {right}.",
                ),
            ));
            out.push(Cand::text(
                "differentiated_instead",
                format!("y = {}", text(&p.deriv())?),
                l5!(
                    "dy/dx is already the derivative: to find y, integrate it (do not differentiate again). A solution is {right}.",
                    "dy/dx ya es la derivada: para hallar y, intégrala (no vuelvas a derivar). Una solución es {right}.",
                    "dy/dx dagoeneko deribatua da: y aurkitzeko, integratu (ez deribatu berriro). Soluzio bat {right} da.",
                    "dy/dx ja és la derivada: per trobar y, integra-la (no tornis a derivar). Una solució és {right}.",
                    "dy/dx xa é a derivada: para achar y, intégraa (non volvas derivar). Unha solución é {right}.",
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::AdvCalc(c) = p else {
        return;
    };
    product_cands(c, out);
    chain_cands(c, out);
    opt_cands(c, out);
    if matches!(c, AdvCalc::Area { .. } | AdvCalc::Between { .. }) {
        area_cands(c, out);
    }
    de_cands(c, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(key: &str, e: &str, prompt: &str) -> Q {
        match parse(key, e, prompt).unwrap().answer().unwrap() {
            Ans::Num(v) => v,
            other => panic!("{other:?}"),
        }
    }

    fn txt(key: &str, e: &str) -> String {
        match parse(key, e, "").unwrap().answer().unwrap() {
            Ans::Text(t) => t,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn api_examples_solve() {
        let pq = "product_quotient_rule";
        assert_eq!(num(pq, "f(x) = (2x + 1)(x − 3) → f′(2) = ?", ""), qi(3));
        assert_eq!(num(pq, "f(x) = (2x + 1)/(x − 3) → f′(4) = ?", ""), qi(-7));
        assert_eq!(
            num(pq, "f(x) = (x^2 + 1)/(x + 2) → f′(1) = ?", ""),
            eval::div(qi(4), qi(9)).unwrap()
        );
        assert_eq!(txt(pq, "f(x) = x^2(4x + 1) → f′(x) = ?"), "12x^2 + 2x");
        assert_eq!(
            txt(pq, "f(x) = (3x − 1)/(x + 2) → f′(x) = ?"),
            "7/(x + 2)^2"
        );
        let ch = "chain_rule";
        assert_eq!(num(ch, "f(x) = (3x + 1)^4 → f′(0) = ?", ""), qi(12));
        assert_eq!(
            num(ch, "f(x) = √(2x + 1) → f′(4) = ?", ""),
            eval::div(qi(1), qi(3)).unwrap()
        );
        assert_eq!(
            num(ch, "f(x) = √(x^2 + 9) → f′(4) = ?", ""),
            eval::div(qi(4), qi(5)).unwrap()
        );
        assert_eq!(txt(ch, "f(x) = (2x − 5)^3 → f′(x) = ?"), "6(2x − 5)^2");
        assert_eq!(txt(ch, "f(x) = e^(3x) → f′(x) = ?"), "3e^(3x)");
        assert_eq!(txt(ch, "f(x) = e^(−2x) → f′(x) = ?"), "−2e^(−2x)");
        assert_eq!(txt(ch, "f(x) = ln(2x + 1) → f′(x) = ?"), "2/(2x + 1)");
        let op = "optimisation";
        let big = "Which value of x gives the largest area?";
        assert_eq!(
            num(op, "A(x) = x(60 − 2x), 0 < x < 30 → x = ?", big),
            qi(15)
        );
        assert_eq!(
            num(op, "A(x) = x(60 − 2x), 0 < x < 30 → A = ?", big),
            qi(450)
        );
        assert_eq!(
            num(op, "V(x) = x(30 − 2x)^2, 0 < x < 15 → x = ?", big),
            qi(5)
        );
        assert_eq!(
            num(op, "V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5 → x = ?", big),
            qi(2)
        );
        let small = "How many chairs a day give the smallest cost?";
        assert_eq!(
            num(op, "C(x) = 2x^2 − 40x + 500, x > 0 → x = ?", small),
            qi(10)
        );
        assert_eq!(
            num(
                op,
                "P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?",
                big
            ),
            qi(8)
        );
        let ar = "area_under_curve";
        assert_eq!(num(ar, "y = x^2 + 1, 0 ≤ x ≤ 3 → A = ?", ""), qi(12));
        assert_eq!(
            num(ar, "y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?", ""),
            eval::div(qi(23), qi(3)).unwrap()
        );
        assert_eq!(
            num(ar, "y = x^2 − 4x, 0 ≤ x ≤ 4 → A = ?", ""),
            eval::div(qi(32), qi(3)).unwrap()
        );
        assert_eq!(
            num(ar, "y = x^2, y = 2x → A = ?", ""),
            eval::div(qi(4), qi(3)).unwrap()
        );
        let de = "differential_equations_intro";
        assert_eq!(num(de, "dy/dx = 6x^2, y(0) = 5 → y(2) = ?", ""), qi(21));
        assert_eq!(
            num(de, "dy/dx = x^2 + 1, y(0) = 2 → y(2) = ?", ""),
            eval::div(qi(20), qi(3)).unwrap()
        );
        assert_eq!(txt(de, "dy/dx = 3y, y(0) = 5 → y = ?"), "y = 5e^(3x)");
        assert_eq!(txt(de, "dy/dx = −2y, y(0) = 50 → y = ?"), "y = 50e^(−2x)");
        assert_eq!(txt(de, "dy/dx = 2x + 3 → y = ?"), "y = x^2 + 3x");
    }
}
