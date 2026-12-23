//! World 17 (cycle 46, algebra III): a stored question recovered from its expression and English
//! prompt (docs/API.md "World 17 notation"), solved independently of the generators by
//! substituting into the equations, plus the mistake heuristics.

use super::adv::set_text;
use super::poly::{self, Poly};
use super::problem::Ans;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::Ratio;
use crate::figure::Figure;
use crate::generators::world17::lin;
use crate::l10n::L10n;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "linear_systems_three",
    "ruffini_division",
    "higher_degree_equations",
    "biquadratic_equations",
    "rational_equations",
    "irrational_equations",
    "nonlinear_systems",
];

type Q = Ratio;

/// What is asked about an equation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    Largest,
    Smallest,
    /// The only solution.
    Only,
    /// How many different real solutions.
    Count,
    /// The set of all real solutions.
    All,
    /// The value that is not a solution (excluded or false).
    False,
}

/// `x` and `y` in a system: A·x² + B·y² + C·xy + D·x + E·y + F = 0.
pub type Conic = [i64; 6];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alg3 {
    /// Equations `[a, b, c, d]` (ax + by + cz = d); `ask` = 0, 1, 2 or 3 (x + y + z).
    Linear {
        eqs: Vec<[i64; 4]>,
        ask: usize,
    },
    /// Add two equations to eliminate an unknown.
    Eliminate {
        e: [i64; 4],
        f: [i64; 4],
    },
    Remainder {
        p: Poly,
        a: i64,
    },
    Quotient {
        p: Poly,
        a: i64,
    },
    LeftNumber {
        a: i64,
    },
    /// The missing cell of Ruffini's table: row 1 (products) or 2 (sums).
    Cell {
        p: Poly,
        a: i64,
        row: usize,
        col: usize,
    },
    /// P(x) = `p` + k·x^`j` is divisible by x − a.
    ExactK {
        p: Poly,
        j: usize,
        a: i64,
    },
    /// The only real root of P.
    Root {
        p: Poly,
    },
    /// P(x) = 0.
    Zero {
        p: Poly,
        ask: Ask,
    },
    /// The equation left after dividing P by x − r.
    Left {
        p: Poly,
        r: i64,
    },
    /// The equation in t = x².
    InT {
        p: Poly,
    },
    TValue {
        p: Poly,
        larger: bool,
    },
    Rational {
        num: Poly,
        dens: Vec<Poly>,
        slip: Option<Q>,
        ask: Ask,
    },
    /// The values x cannot take (`one`: a single one, with the zero of the numerator).
    Excluded {
        dens: Vec<Poly>,
        top: Option<Q>,
    },
    CommonDenominator {
        dens: Vec<String>,
    },
    /// √inner + c = right, or √inner = √right.
    Irrational {
        inner: Poly,
        c: i64,
        right: Poly,
        both: bool,
        ask: Ask,
    },
    /// The equation after squaring √inner = right.
    Squared {
        inner: Poly,
        right: Poly,
    },
    /// A system in x and y with its conditions (`x > y`, `x > 0`…).
    System {
        eqs: Vec<Conic>,
        conds: Vec<String>,
        ask_y: bool,
    },
    /// Two expressions of y: how many solutions.
    Meet {
        diff: Poly,
    },
    /// y = line put into the second equation.
    Substituted {
        line: Poly,
        second: Conic,
    },
}

// ------------------------------------------------------------------ reading

fn int(s: &str) -> Option<i64> {
    s.trim().replace('\u{2212}', "-").parse().ok()
}

/// Terms with their sign at bracket depth 0: `3/x − 2` → (+, `3/x`), (−, `2`).
fn terms(s: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = vec![(false, String::new())];
    let mut depth = 0;
    for c in s.chars().filter(|c| !c.is_whitespace()) {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 && (c == '+' || c == '\u{2212}') {
            if out.last().is_some_and(|t| t.1.is_empty()) {
                out.pop();
            }
            out.push((c != '+', String::new()));
        } else if let Some(t) = out.last_mut() {
            t.1.push(c);
        }
    }
    out
}

/// Sums of the coefficients of the monomials `keys` in `lhs = rhs` (right side subtracted).
fn monomials<const N: usize>(eq: &str, keys: [&str; N]) -> Option<[i64; N]> {
    let (l, r) = eq.split_once(" = ")?;
    let mut out = [0; N];
    for (side, flip) in [(l, 1), (r, -1)] {
        for (minus, t) in terms(side) {
            let digits = t.chars().take_while(char::is_ascii_digit).count();
            let c = if digits == 0 {
                1
            } else {
                t[..digits].parse().ok()?
            };
            let k = keys.iter().position(|k| *k == &t[digits..])?;
            (digits > 0 || !keys[k].is_empty()).then_some(())?;
            out[k] += if minus { -c } else { c } * flip;
        }
    }
    Some(out)
}

fn eq3(e: &str) -> Option<[i64; 4]> {
    let [a, b, c, d] = monomials(e, ["x", "y", "z", ""])?;
    Some([a, b, c, -d])
}

fn conic(e: &str) -> Option<Conic> {
    monomials(e, ["x^2", "y^2", "xy", "x", "y", ""])
}

/// `(P) ÷ (x − a)`.
fn division(e: &str) -> Option<(&str, i64)> {
    let (p, d) = e.split_once(" ÷ ")?;
    let d = poly::parse(d)?;
    (d.degree() == 1 && d.coef(1) == eval::int(1)).then_some(())?;
    Some((
        p.strip_prefix('(')?.strip_suffix(')')?,
        whole(eval::neg(d.coef(0)))?,
    ))
}

fn whole(v: Q) -> Option<i64> {
    (v.den == 1).then_some(v.num as i64)
}

/// `num/den` terms added up over the product of the denominators.
fn fraction_sum(s: &str, dens: &mut Vec<(Poly, String)>) -> Option<(Poly, Poly)> {
    let one = Poly::constant(eval::int(1));
    let mut acc = (Poly::default(), one.clone());
    for (minus, t) in terms(s) {
        let (num, den) = match t.split_once('/') {
            Some((a, b)) => {
                let d = poly::parse(b)?;
                dens.push((
                    d.clone(),
                    b.replace('+', " + ").replace('\u{2212}', " \u{2212} "),
                ));
                (poly::parse(a)?, d)
            }
            None => (poly::parse(&t)?, one.clone()),
        };
        let num = if minus { num.neg() } else { num };
        acc = (acc.0.mul(&den)?.add(&num.mul(&acc.1)?)?, acc.1.mul(&den)?);
    }
    Some(acc)
}

fn ask(prompt: &str) -> Ask {
    if prompt.contains("largest") {
        Ask::Largest
    } else if prompt.contains("smallest") {
        Ask::Smallest
    } else if prompt.contains("How many") {
        Ask::Count
    } else if prompt.contains("all its real solutions") {
        Ask::All
    } else if prompt.contains("Which of the two values") {
        Ask::False
    } else {
        Ask::Only
    }
}

fn zero_side(e: &str) -> Option<Poly> {
    poly::parse(e.strip_suffix(" = 0")?)
}

fn parse_rational(e: &str, prompt: &str) -> Option<Alg3> {
    let (l, r) = e.split_once(" = ")?;
    let mut dens = Vec::new();
    let left = fraction_sum(l, &mut dens)?;
    let single = dens.len() == 1 && terms(l).len() == 1;
    let right = fraction_sum(r, &mut dens)?;
    if prompt.contains("lowest common denominator") {
        let dens = dens.into_iter().map(|d| d.1).collect();
        return Some(Alg3::CommonDenominator { dens });
    }
    let polys: Vec<Poly> = dens.into_iter().map(|d| d.0).collect();
    if prompt.contains("can x not take") {
        let top = (single && left.0.degree() == 1)
            .then(|| eval::div(eval::neg(left.0.coef(0)), left.0.coef(1)))
            .flatten();
        return Some(Alg3::Excluded { dens: polys, top });
    }
    // The number before a bracket multiplies only x: num = m·x + b, or kx + b = lx + a.
    let slip = (single && polys[0].degree() == 1)
        .then(|| {
            let m = Poly(vec![polys[0].coef(0), right.0.coef(0)]);
            let diff = match polys.len() {
                1 if right.0.degree() == 0 => left.0.sub(&m)?,
                2 if left.0.degree() == 0 && right.0.degree() == 0 => Poly(vec![
                    eval::sub(polys[1].coef(0), polys[0].coef(0))?,
                    eval::sub(left.0.coef(0), right.0.coef(0))?,
                ]),
                _ => return None,
            };
            eval::div(eval::neg(diff.coef(0)), diff.coef(1))
        })
        .flatten();
    Some(Alg3::Rational {
        num: left.0.mul(&right.1)?.sub(&right.0.mul(&left.1)?)?,
        dens: polys,
        slip,
        ask: ask(prompt),
    })
}

fn parse_irrational(e: &str, prompt: &str) -> Option<Alg3> {
    let (l, r) = e.split_once(" = ")?;
    let root = |s: &str| poly::parse(s.strip_prefix('√')?);
    let ts = terms(l);
    let inner = root(&ts[0].1)?;
    let c = match ts.get(1) {
        Some((minus, t)) => int(t)? * if *minus { -1 } else { 1 },
        None => 0,
    };
    let both = r.starts_with('√');
    let right = if both { root(r)? } else { poly::parse(r)? };
    if prompt.contains("Which equation do you get") {
        return Some(Alg3::Squared { inner, right });
    }
    Some(Alg3::Irrational {
        inner,
        c,
        right,
        both,
        ask: ask(prompt),
    })
}

fn parse_system(e: &str, prompt: &str) -> Option<Alg3> {
    let (given, asked) = match e.split_once(" → ") {
        Some((g, a)) => (g, Some(a)),
        None => (e, None),
    };
    let parts: Vec<&str> = given.split(", ").collect();
    if let Some(a) = asked {
        let (eqs, conds): (Vec<&str>, Vec<&str>) = parts.iter().partition(|p| p.contains(" = "));
        return Some(Alg3::System {
            eqs: eqs.iter().map(|e| conic(e)).collect::<Option<_>>()?,
            conds: conds.iter().map(|c| c.to_string()).collect(),
            ask_y: a == "y = ?",
        });
    }
    let [first, second] = parts[..] else {
        return None;
    };
    let line = poly::parse(first.strip_prefix("y = ")?)?;
    if prompt.contains("How many") {
        let p = poly::parse(second.strip_prefix("y = ")?)?;
        return Some(Alg3::Meet {
            diff: p.sub(&line)?,
        });
    }
    Some(Alg3::Substituted {
        line,
        second: conic(second)?,
    })
}

/// Recover a world 17 question.
pub fn parse(key: &str, e: &str, prompt: &str, figure: Option<&Figure>) -> Option<Alg3> {
    let e = e.trim();
    Some(match key {
        "linear_systems_three" => {
            let (given, asked) = e.split_once(" → ").unwrap_or((e, ""));
            let eqs: Vec<[i64; 4]> = given.split(", ").map(eq3).collect::<Option<_>>()?;
            if prompt.contains("Add the two equations") {
                let [e, f] = eqs[..] else { return None };
                return Some(Alg3::Eliminate { e, f });
            }
            let ask = ["x = ?", "y = ?", "z = ?", "x + y + z = ?"]
                .iter()
                .position(|a| *a == asked)?;
            (eqs.len() == 3).then_some(Alg3::Linear { eqs, ask })?
        }
        "ruffini_division" => {
            if let Some(p) = e.strip_prefix("P(x) = ") {
                return Some(Alg3::Root { p: poly::parse(p)? });
            }
            let (text, a) = division(e)?;
            if prompt.contains("value of k") {
                let (j, k) = if text.contains("kx") {
                    (1, "kx")
                } else {
                    (0, "k")
                };
                let p = poly::parse(&text.replace(k, "0"))?;
                return Some(Alg3::ExactK { p, j, a });
            }
            let p = poly::parse(text)?;
            // (The lesson's table is complete: nothing is asked in it.)
            if let (Some(Figure::Ruffini { rows, .. }), true) = (figure, prompt.contains("“?”"))
            {
                let row = rows.iter().position(|r| r.iter().any(|c| c == "?"))?;
                let col = rows[row].iter().position(|c| c == "?")?;
                return (row > 0 && col > 0).then_some(Alg3::Cell { p, a, row, col });
            }
            if prompt.contains("on the left") {
                Alg3::LeftNumber { a }
            } else if prompt.contains("quotient") {
                Alg3::Quotient { p, a }
            } else {
                Alg3::Remainder { p, a }
            }
        }
        "higher_degree_equations" => {
            let p = zero_side(e)?;
            if let Some((r, _)) = prompt.split_once(" is a solution") {
                let r = int(r.strip_prefix("x = ")?)?;
                return Some(Alg3::Left { p, r });
            }
            Alg3::Zero {
                p,
                ask: ask(prompt),
            }
        }
        "biquadratic_equations" => {
            let p = zero_side(e.strip_suffix(" → t = ?").unwrap_or(e))?;
            if prompt.contains("Which equation do you get") {
                Alg3::InT { p }
            } else if prompt.contains("value of t") {
                let larger = prompt.contains("larger");
                Alg3::TValue { p, larger }
            } else {
                Alg3::Zero {
                    p,
                    ask: ask(prompt),
                }
            }
        }
        "rational_equations" => parse_rational(e, prompt)?,
        "irrational_equations" => parse_irrational(e, prompt)?,
        "nonlinear_systems" => parse_system(e, prompt)?,
        _ => return None,
    })
}

// ------------------------------------------------------------------ solving

/// All different real roots of a polynomial whose real roots are whole or halves (or a last fraction), ascending.
/// `None` when other real roots may be left.
pub(crate) fn real_roots(p: &Poly) -> Option<Vec<Q>> {
    let mut left = p.clone();
    let mut out: Vec<Q> = Vec::new();
    // 0 first, then ±d and ±d/2 for every divisor d of the constant term.
    let c0 = p.ints()?.into_iter().find(|c| *c != 0)?.abs();
    (c0 <= 100_000).then_some(())?;
    let divisors = (1..=c0).filter(|d| c0 % d == 0);
    let found = divisors.flat_map(|d| [(d, 1), (-d, 1), (d, 2), (-d, 2)]);
    for (n, d) in std::iter::once((0, 1)).chain(found) {
        let r = eval::ratio(n.into(), d)?;
        while left.degree() > 0 {
            match left.div_root(r) {
                Some(q) => left = q,
                None => break,
            }
            if out.last() != Some(&r) {
                out.push(r);
            }
        }
    }
    if left.degree() == 1 {
        out.push(eval::div(eval::neg(left.coef(0)), left.coef(1))?);
        left = Poly::constant(left.coef(1));
    }
    out.sort_by(|a, b| (a.num * b.den).cmp(&(b.num * a.den)));
    out.dedup();
    let ints = left.ints();
    let none_left = match left.degree() {
        0 => true,
        2 => disc(&left)?.num < 0,
        // (x^2 + m)(x^2 + n)
        _ => ints.is_some_and(|c| c[0] > 0 && c.iter().all(|v| *v >= 0) && c[1] == 0),
    };
    none_left.then_some(out)
}

fn disc(p: &Poly) -> Option<Q> {
    let ac = eval::mul(p.coef(2), p.coef(0))?;
    eval::sub(
        eval::mul(p.coef(1), p.coef(1))?,
        eval::mul(eval::int(4), ac)?,
    )
}

/// Ruffini's last row for p ÷ (x − a) (`sub`: with the products subtracted by mistake).
fn sums(p: &Poly, a: i64, sub: bool) -> Option<Vec<i64>> {
    let c = p.ints()?;
    let mut out: Vec<i64> = Vec::new();
    for v in c.iter().rev() {
        let prod = out.last().map_or(0, |s| s * a);
        out.push(if sub { v - prod } else { v + prod });
    }
    Some(out)
}

/// The quotient of p ÷ (x − a), the remainder dropped.
fn quotient(p: &Poly, a: i64) -> Option<Poly> {
    let mut s = sums(p, a, false)?;
    s.pop()?;
    s.reverse();
    Some(Poly::from_ints(&s))
}

fn zero_text(p: &Poly) -> Option<String> {
    Some(format!("{} = 0", poly::text(p)?))
}

fn eq3_text(e: &[i64; 4]) -> String {
    format!("{} = {}", lin(&e[..3], "xyz"), n(e[3]))
}

/// The whole solution of three equations (Cramer).
fn solve3(eqs: &[[i64; 4]]) -> Option<[i64; 3]> {
    let det = |c: [usize; 3]| {
        let m = |r: usize, k: usize| eqs[r][c[k]];
        m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
            - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
            + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0))
    };
    let d = det([0, 1, 2]);
    (d != 0).then_some(())?;
    let v = [det([3, 1, 2]), det([0, 3, 2]), det([0, 1, 3])];
    v.iter().all(|x| x % d == 0).then(|| v.map(|x| x / d))
}

/// A value of x and one of y.
type Pair = (i64, i64);

/// Whole pairs that solve every equation, conditions not looked at.
fn solve_pairs(eqs: &[Conic]) -> Vec<Pair> {
    let zero = |e: &Conic, x: i64, y: i64| {
        e[0] * x * x + e[1] * y * y + e[2] * x * y + e[3] * x + e[4] * y + e[5] == 0
    };
    (-15..=15)
        .flat_map(|x| (-45..=45).map(move |y| (x, y)))
        .filter(|(x, y)| eqs.iter().all(|e| zero(e, *x, *y)))
        .collect()
}

fn holds(cond: &str, (x, y): (i64, i64)) -> bool {
    match cond {
        "x > y" => x > y,
        "x > 0" => x > 0,
        "x < 0" => x < 0,
        "y > 0" => y > 0,
        _ => false,
    }
}

/// The equation in x of a line put into a conic, first coefficient positive.
fn substituted(line: &Poly, second: &Conic) -> Option<Poly> {
    let [a, b, c, d, e, f] = second.map(eval::int);
    let x = Poly::from_ints(&[0, 1]);
    let p = x
        .pow(2)?
        .scale(a)?
        .add(&line.pow(2)?.scale(b)?)?
        .add(&x.mul(line)?.scale(c)?)?
        .add(&x.scale(d)?)?
        .add(&line.scale(e)?)?
        .add(&Poly::constant(f))?;
    Some(if p.coef(p.degree()).num < 0 {
        p.neg()
    } else {
        p
    })
}

impl Alg3 {
    /// Solutions of an equation in x, and the values that only looked like solutions.
    fn solutions(&self) -> Option<(Vec<Q>, Vec<Q>)> {
        match self {
            Alg3::Zero { p, .. } => Some((real_roots(p)?, vec![])),
            Alg3::Rational { num, dens, .. } => {
                let bad = |x: &Q| dens.iter().any(|d| d.at(*x).is_none_or(|v| v.num == 0));
                let (no, yes) = real_roots(num)?.into_iter().partition(bad);
                Some((yes, no))
            }
            Alg3::Irrational {
                inner,
                c,
                right,
                both,
                ..
            } => {
                let alone = right.sub(&Poly::constant(eval::int(*c)))?;
                let squared = if *both { right.clone() } else { alone.pow(2)? };
                // A number on the right: its sign decides.
                let good = |x: &Q| {
                    let v = if *both { inner } else { &alone };
                    v.at(*x).is_some_and(|v| v.num >= 0)
                };
                let (yes, no) = real_roots(&inner.sub(&squared)?)?
                    .into_iter()
                    .partition(good);
                Some((yes, no))
            }
            _ => None,
        }
    }

    fn ask(&self) -> Option<&Ask> {
        match self {
            Alg3::Zero { ask, .. } | Alg3::Rational { ask, .. } | Alg3::Irrational { ask, .. } => {
                Some(ask)
            }
            _ => None,
        }
    }

    /// The pair asked for and the other solutions of the system.
    fn pairs(&self) -> Option<(Pair, Vec<Pair>)> {
        let Alg3::System { eqs, conds, .. } = self else {
            return None;
        };
        let (yes, no): (Vec<_>, Vec<_>) = solve_pairs(eqs)
            .into_iter()
            .partition(|p| conds.iter().all(|c| holds(c, *p)));
        (yes.len() == 1).then(|| (yes[0], no))
    }

    fn value(&self) -> Option<Q> {
        use Alg3 as A;
        let whole = |v: i64| Some(eval::int(v));
        match self {
            A::Linear { eqs, ask } => {
                let v = solve3(eqs)?;
                whole(v.get(*ask).copied().unwrap_or(v.iter().sum()))
            }
            A::Remainder { p, a } => p.at_int(*a),
            A::LeftNumber { a } => whole(*a),
            A::Cell { p, a, row, col } => {
                let s = sums(p, *a, false)?;
                whole(if *row == 1 {
                    s.get(col - 1)? * a
                } else {
                    *s.get(*col)?
                })
            }
            A::ExactK { p, j, a } => {
                let rest = p.at_int(*a)?;
                eval::div(eval::neg(rest), eval::int(a.pow(*j as u32)))
            }
            A::Root { p } => {
                let r = real_roots(p)?;
                (r.len() == 1).then(|| r[0])
            }
            A::TValue { p, larger } => {
                let r = t_values(p)?;
                if *larger {
                    r.last().copied()
                } else {
                    r.first().copied()
                }
            }
            A::Excluded { dens, .. } if dens.len() == 1 => real_roots(&dens[0])?.first().copied(),
            A::Meet { diff } => {
                let d = disc(diff)?.num;
                whole(1 + d.signum() as i64)
            }
            A::System { ask_y, .. } => {
                let ((x, y), _) = self.pairs()?;
                whole(if *ask_y { y } else { x })
            }
            _ => {
                let (yes, no) = self.solutions()?;
                match self.ask()? {
                    Ask::Largest => yes.last().copied(),
                    Ask::Smallest => yes.first().copied(),
                    Ask::Only => (yes.len() == 1).then(|| yes[0]),
                    Ask::False => (no.len() == 1).then(|| no[0]),
                    Ask::Count => whole(yes.len() as i64),
                    Ask::All => None,
                }
            }
        }
    }

    /// No tolerance: every answer is exact.
    pub fn tolerance(&self) -> Option<Ratio> {
        None
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        use Alg3 as A;
        Some(match self {
            A::Eliminate { e, f } => Ans::Text(eq3_text(&[0, 1, 2, 3].map(|k| e[k] + f[k]))),
            A::Quotient { p, a } => Ans::Text(poly::text(&quotient(p, *a)?)?),
            A::Left { p, r } => {
                (p.at_int(*r)?.num == 0).then_some(())?;
                Ans::Text(zero_text(&quotient(p, *r)?)?)
            }
            A::InT { p } => Ans::Text(zero_text(&in_t(p)?)?.replace('x', "t")),
            A::Zero { ask: Ask::All, .. } => Ans::Text(set_text(&self.solutions()?.0)),
            A::Excluded { dens, .. } if dens.len() > 1 => Ans::Text(set_text(&zeros(dens)?)),
            A::CommonDenominator { dens } => Ans::Text(dens.concat()),
            A::Squared { inner, right } => Ans::Text(format!(
                "{} = {}",
                poly::text(inner)?,
                poly::text(&right.pow(2)?)?
            )),
            A::Substituted { line, second } => Ans::Text(zero_text(&substituted(line, second)?)?),
            other => Ans::Num(other.value()?),
        })
    }
}

/// a·x⁴ + b·x² + c as a polynomial in t (written with x).
fn in_t(p: &Poly) -> Option<Poly> {
    let c = p.ints()?;
    (c.len() == 5 && c[1] == 0 && c[3] == 0).then(|| Poly::from_ints(&[c[0], c[2], c[4]]))
}

/// The whole values of t = x², ascending (also negative ones).
fn t_values(p: &Poly) -> Option<Vec<Q>> {
    super::adv::rational_roots(&in_t(p)?)
}

/// The zeros of all the denominators, ascending.
fn zeros(dens: &[Poly]) -> Option<Vec<Q>> {
    let mut out = Vec::new();
    for d in dens {
        out.extend(real_roots(d)?);
    }
    out.sort_by(|a, b| (a.num * b.den).cmp(&(b.num * a.den)));
    out.dedup();
    Some(out)
}

/// `x = −3, x = 2`.
fn sols(v: &[Q]) -> String {
    let v: Vec<String> = v.iter().map(|r| format!("x = {}", rs(*r))).collect();
    v.join(", ")
}

/// The square root of a whole square.
fn root(v: Q) -> Option<Q> {
    let r = (v.num.max(0) as f64).sqrt().round() as i64;
    (v.den == 1 && r as i128 * r as i128 == v.num).then(|| eval::int(r))
}

// ------------------------------------------------------------------ heuristics

pub(super) fn wrong_sign(ans: &str) -> L10n {
    l5!(
        "Right size, wrong sign: it is {ans}. Check the signs step by step.",
        "El valor es correcto, pero el signo no: es {ans}. Revisa los signos paso a paso.",
        "Balioa zuzena da, baina zeinua ez: {ans} da. Begiratu zeinuak urratsez urrats.",
        "El valor és correcte, però el signe no: és {ans}. Revisa els signes pas a pas.",
        "O valor é correcto, pero o signo non: é {ans}. Revisa os signos paso a paso.",
    )
}

fn other_unknown(ans: &str) -> L10n {
    l5!(
        "That is the value of another unknown. Look at which letter is asked for: its value is {ans}.",
        "Ese es el valor de otra incógnita. Fíjate en qué letra se pide: su valor es {ans}.",
        "Hori beste ezezagun baten balioa da. Begiratu zein letra eskatzen den: haren balioa {ans} da.",
        "Aquest és el valor d’una altra incògnita. Fixa’t en quina lletra es demana: el seu valor és {ans}.",
        "Ese é o valor doutra incógnita. Fíxate en que letra se pide: o seu valor é {ans}.",
    )
}

fn linear_cands(c: &Alg3, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::Linear { eqs, ask } => {
            let v = solve3(eqs)?;
            let ans = whole(c.value()?)?;
            let at = n(ans);
            if *ask == 3 {
                let d = n(2 * ans);
                out.push(Cand::int(
                    "doubled_sum_given",
                    2 * ans,
                    l5!(
                        "Adding the three equations gives 2x + 2y + 2z = {d}: every unknown appears twice. Divide by 2: {at}.",
                        "Al sumar las tres ecuaciones queda 2x + 2y + 2z = {d}: cada incógnita sale dos veces. Divide entre 2: {at}.",
                        "Hiru ekuazioak batuta 2x + 2y + 2z = {d} da: ezezagun bakoitza bi aldiz agertzen da. Zatitu 2 zenbakiaz: {at}.",
                        "En sumar les tres equacions queda 2x + 2y + 2z = {d}: cada incògnita surt dues vegades. Divideix entre 2: {at}.",
                        "Ao sumar as tres ecuacións queda 2x + 2y + 2z = {d}: cada incógnita sae dúas veces. Divide entre 2: {at}.",
                    ),
                ));
            } else {
                for o in (0..3).filter(|k| k != ask) {
                    out.push(Cand::int(
                        "solved_for_other_variable",
                        v[o],
                        other_unknown(&at),
                    ));
                }
            }
            out.push(Cand::int("wrong_sign", -ans, wrong_sign(&at)));
        }
        Alg3::Eliminate { e, f } => {
            let sum = [0, 1, 2, 3].map(|k| e[k] + f[k]);
            let s = eq3_text(&sum);
            let gone = (0..3).find(|k| sum[*k] == 0)?;
            let mut sub = [0, 1, 2, 3].map(|k| e[k] - f[k]);
            sub[gone] = 0;
            out.push(Cand::text(
                "equations_subtracted",
                eq3_text(&sub),
                l5!(
                    "You subtracted the equations. The two terms to eliminate are opposite, so the equations must be added: {s}.",
                    "Has restado las ecuaciones. Los dos términos que se eliminan son opuestos, así que hay que sumarlas: {s}.",
                    "Ekuazioak kendu dituzu. Ezabatu beharreko bi gaiak aurkakoak dira; beraz, ekuazioak batu egin behar dira: {s}.",
                    "Has restat les equacions. Els dos termes que s’eliminen són oposats, així que cal sumar-les: {s}.",
                    "Restaches as ecuacións. Os dous termos que se eliminan son opostos, así que hai que sumalas: {s}.",
                ),
            ));
            // The left side is right, the right side is not.
            if let Some(g) = eq3(&given.raw).filter(|g| g[..3] == sum[..3]) {
                let line = format!("{} + {} = {}", n(e[3]), super::par(f[3]), n(sum[3]));
                out.push(Cand::text(
                    "right_side_missed",
                    eq3_text(&g),
                    l5!(
                        "The left side is right. The right-hand sides must be added too: {line}.",
                        "El primer miembro está bien. También hay que sumar los segundos miembros: {line}.",
                        "Lehen atala ondo dago. Bigarren atalak ere batu behar dira: {line}.",
                        "El primer membre està bé. També cal sumar els segons membres: {line}.",
                        "O primeiro membro está ben. Tamén hai que sumar os segundos membros: {line}.",
                    ),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

/// Ruffini with −a instead of a.
fn ruffini_sign(a: i64) -> L10n {
    let d = if a < 0 {
        format!("x + {}", -a)
    } else {
        format!("x \u{2212} {a}")
    };
    let (a, m) = (n(a), n(-a));
    l5!(
        "Check the number on the left: the divisor {d} is 0 when x = {a}, so use {a}, not {m}.",
        "Revisa el número de la izquierda: el divisor {d} vale 0 cuando x = {a}, así que se usa {a}, no {m}.",
        "Begiratu ezkerreko zenbakia: {d} zatitzailea 0 da x = {a} denean; beraz, {a} erabili behar da, ez {m}.",
        "Revisa el nombre de l’esquerra: el divisor {d} val 0 quan x = {a}, així que s’usa {a}, no {m}.",
        "Revisa o número da esquerda: o divisor {d} vale 0 cando x = {a}, así que se usa {a}, non {m}.",
    )
}

fn ruffini_minus(line: &str) -> L10n {
    l5!(
        "In Ruffini’s table the two numbers of each column are added, not subtracted: {line}.",
        "En la tabla de Ruffini los dos números de cada columna se suman, no se restan: {line}.",
        "Ruffiniren taulan zutabe bakoitzeko bi zenbakiak batu egiten dira, ez kendu: {line}.",
        "A la taula de Ruffini els dos nombres de cada columna se sumen, no es resten: {line}.",
        "Na táboa de Ruffini os dous números de cada columna súmanse, non se restan: {line}.",
    )
}

fn degree_kept(right: &str) -> L10n {
    l5!(
        "Dividing by x − a lowers the degree by one: the first coefficient goes with the next lower power. It is {right}.",
        "Al dividir entre x − a el grado baja uno: el primer coeficiente va con la potencia inmediatamente inferior. Es {right}.",
        "x − a polinomioaz zatitzean maila bat jaisten da: lehen koefizientea hurrengo berretura txikiagoari dagokio. {right} da.",
        "En dividir entre x − a el grau baixa un: el primer coeficient va amb la potència immediatament inferior. És {right}.",
        "Ao dividir entre x − a o grao baixa un: o primeiro coeficiente vai coa potencia inmediatamente inferior. É {right}.",
    )
}

fn ruffini_cands(c: &Alg3, given: &Given, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::Remainder { p, a } => {
            let r = p.at_int(*a)?;
            out.push(Cand::num(
                "ruffini_root_sign",
                p.at_int(-a)?,
                ruffini_sign(*a),
            ));
            let coefs = p.ints()?;
            let last = *coefs.first()?;
            let line = format!("{} + {} = {}", n(last), super::par(whole(r)? - last), rs(r));
            out.push(Cand::int(
                "ruffini_subtracted",
                *sums(p, *a, true)?.last()?,
                ruffini_minus(&line),
            ));
            out.push(Cand::num("wrong_sign", eval::neg(r), wrong_sign(&rs(r))));
        }
        Alg3::Quotient { p, a } => {
            let q = quotient(p, *a)?;
            out.push(Cand::text(
                "ruffini_root_sign",
                poly::text(&quotient(p, -a)?)?,
                ruffini_sign(*a),
            ));
            out.push(Cand::text(
                "quotient_degree_kept",
                poly::text(&q.mul(&Poly::from_ints(&[0, 1]))?)?,
                degree_kept(&poly::text(&q)?),
            ));
        }
        Alg3::Left { p, r } => {
            let q = quotient(p, *r)?;
            let right = zero_text(&q)?;
            out.push(Cand::text(
                "ruffini_root_sign",
                zero_text(&quotient(p, -r)?)?,
                ruffini_sign(*r),
            ));
            out.push(Cand::text(
                "quotient_degree_kept",
                zero_text(&q.mul(&Poly::from_ints(&[0, 1]))?)?,
                degree_kept(&right),
            ));
        }
        Alg3::LeftNumber { a } => {
            out.push(Cand::int("ruffini_root_sign", -a, ruffini_sign(*a)));
        }
        Alg3::Cell { p, a, row, col } => {
            let s = sums(p, *a, false)?;
            let prev = *s.get(col - 1)?;
            let prod = prev * a;
            let ans = whole(c.value()?)?;
            if *row == 1 {
                let line = format!("{} × {} = {}", n(prev), super::par(*a), n(prod));
                out.push(Cand::int(
                    "added_instead_of_multiplying",
                    prev + a,
                    l5!(
                        "The second row holds products: multiply the last result by the number on the left, {line}.",
                        "En la segunda fila van productos: multiplica el último resultado por el número de la izquierda, {line}.",
                        "Bigarren errenkadan biderkadurak idazten dira: biderkatu azken emaitza ezkerreko zenbakiaz, {line}.",
                        "A la segona fila hi van productes: multiplica l’últim resultat pel nombre de l’esquerra, {line}.",
                        "Na segunda fila van produtos: multiplica o último resultado polo número da esquerda, {line}.",
                    ),
                ));
            } else {
                let line = format!("{} + {} = {}", n(ans - prod), super::par(prod), n(ans));
                out.push(Cand::int(
                    "ruffini_subtracted",
                    ans - 2 * prod,
                    ruffini_minus(&line),
                ));
            }
            out.push(Cand::int("wrong_sign", -ans, wrong_sign(&n(ans))));
        }
        Alg3::ExactK { p, j, a } => {
            let k = c.value()?;
            out.push(Cand::num("wrong_sign", eval::neg(k), wrong_sign(&rs(k))));
            let with_minus = eval::div(eval::neg(p.at_int(-a)?), eval::int((-a).pow(*j as u32)))?;
            out.push(Cand::num("ruffini_root_sign", with_minus, ruffini_sign(*a)));
        }
        Alg3::Root { p } => {
            // Whatever number was chosen: its value of P.
            let r = rs(c.value()?);
            let g = given.value?;
            let (gt, v) = (rs(g), rs(p.at(g)?));
            (v != "0").then_some(())?;
            out.push(Cand::num(
                "not_a_root",
                g,
                l5!(
                    "P({gt}) = {v}, and a root must give 0. The root is {r}.",
                    "P({gt}) = {v}, y una raíz tiene que dar 0. La raíz es {r}.",
                    "P({gt}) = {v} da, eta erro batek 0 eman behar du. Erroa {r} da.",
                    "P({gt}) = {v}, i una arrel ha de donar 0. L’arrel és {r}.",
                    "P({gt}) = {v}, e unha raíz ten que dar 0. A raíz é {r}.",
                ),
            ));
        }
        _ => {}
    }
    Some(())
}

/// Largest ↔ smallest, signs of the roots flipped, zero forgotten, t instead of x.
fn extreme_cands(c: &Alg3, all: &[Q], out: &mut Vec<Cand>) -> Option<()> {
    let largest = *c.ask()? == Ask::Largest;
    let ans = c.value()?;
    let (s, a) = (sols(all), rs(ans));
    if ans.num == 0 {
        let rest: Vec<Q> = all.iter().copied().filter(|r| r.num != 0).collect();
        let next = if largest { rest.last() } else { rest.first() };
        out.push(Cand::num("zero_root_missed", *next?, zero_missed(&s)));
    }
    let other = if largest { all[0] } else { *all.last()? };
    let msg = if largest {
        l5!(
            "That is the smallest solution ({s}). The largest one is {a}.",
            "Esa es la solución menor ({s}). La mayor es {a}.",
            "Hori soluzio txikiena da ({s}). Handiena {a} da.",
            "Aquesta és la solució més petita ({s}). La més gran és {a}.",
            "Esa é a solución menor ({s}). A maior é {a}.",
        )
    } else {
        l5!(
            "That is the largest solution ({s}). The smallest one is {a}.",
            "Esa es la solución mayor ({s}). La menor es {a}.",
            "Hori soluzio handiena da ({s}). Txikiena {a} da.",
            "Aquesta és la solució més gran ({s}). La més petita és {a}.",
            "Esa é a solución maior ({s}). A menor é {a}.",
        )
    };
    out.push(Cand::num("biggest_smallest_swapped", other, msg));
    if let Some(ts) = biquad_t(c) {
        for t in &ts {
            if let Some(r) = root(*t).filter(|r| r.num > 0) {
                out.push(Cand::num("t_instead_of_x", *t, t_not_x(&rs(*t), &rs(r))));
                if !largest {
                    out.push(Cand::num(
                        "forgot_negative_root",
                        r,
                        l5!(
                            "x^2 = t gives a positive and a negative solution. All of them: {s}, so the smallest is {a}.",
                            "x^2 = t da una solución positiva y otra negativa. Todas: {s}, así que la menor es {a}.",
                            "x^2 = t ekuazioak soluzio positibo bat eta negatibo bat ditu. Guztiak: {s}; beraz, txikiena {a} da.",
                            "x^2 = t dona una solució positiva i una de negativa. Totes: {s}, així que la més petita és {a}.",
                            "x^2 = t dá unha solución positiva e outra negativa. Todas: {s}, así que a menor é {a}.",
                        ),
                    ));
                }
            }
        }
        return Some(());
    }
    for r in all {
        out.push(Cand::num("root_sign_flipped", eval::neg(*r), flipped(&s)));
    }
    Some(())
}

fn flipped(s: &str) -> L10n {
    l5!(
        "Watch the signs: the factor (x − 2) gives x = 2 and (x + 2) gives x = −2. The solutions are {s}.",
        "Cuidado con los signos: el factor (x − 2) da x = 2 y (x + 2) da x = −2. Las soluciones son {s}.",
        "Kontuz zeinuekin: (x − 2) faktoreak x = 2 ematen du, eta (x + 2) faktoreak x = −2. Soluzioak {s} dira.",
        "Compte amb els signes: el factor (x − 2) dona x = 2 i (x + 2) dona x = −2. Les solucions són {s}.",
        "Coidado cos signos: o factor (x − 2) dá x = 2 e (x + 2) dá x = −2. As solucións son {s}.",
    )
}

fn zero_missed(s: &str) -> L10n {
    l5!(
        "x = 0 is a solution too: do not divide by x, take it out as a common factor. The solutions are {s}.",
        "x = 0 también es solución: no dividas entre x, sácala como factor común. Las soluciones son {s}.",
        "x = 0 ere soluzioa da: ez zatitu x-z, atera faktore komun gisa. Soluzioak {s} dira.",
        "x = 0 també és solució: no divideixis entre x, treu-la com a factor comú. Les solucions són {s}.",
        "x = 0 tamén é solución: non dividas entre x, sácaa como factor común. As solucións son {s}.",
    )
}

fn t_not_x(t: &str, r: &str) -> L10n {
    l5!(
        "{t} is a value of t, not of x. Go back to x: x^2 = {t} gives x = ±{r}.",
        "{t} es un valor de t, no de x. Vuelve a x: x^2 = {t} da x = ±{r}.",
        "{t} t-ren balio bat da, ez x-rena. Itzuli x-ra: x^2 = {t} bada, x = ±{r} da.",
        "{t} és un valor de t, no de x. Torna a x: x^2 = {t} dona x = ±{r}.",
        "{t} é un valor de t, non de x. Volve a x: x^2 = {t} dá x = ±{r}.",
    )
}

/// The values of t when the equation is biquadratic with a constant term or an x² term.
fn biquad_t(c: &Alg3) -> Option<Vec<Q>> {
    match c {
        Alg3::Zero { p, .. } => t_values(p),
        _ => None,
    }
}

fn count_cands(c: &Alg3, yes: &[Q], no: &[Q], out: &mut Vec<Cand>) -> Option<()> {
    let k = yes.len() as i64;
    let s = if yes.is_empty() {
        "0".to_string()
    } else {
        format!("{k} ({})", sols(yes))
    };
    if !no.is_empty() || matches!(c, Alg3::Irrational { .. }) {
        let more = if no.is_empty() {
            k + 1
        } else {
            k + no.len() as i64
        };
        out.push(Cand::int(
            "false_solution_kept",
            more,
            l5!(
                "Squaring can add false solutions: a square root is never negative. Check each value in the equation. Solutions: {s}.",
                "Al elevar al cuadrado pueden aparecer soluciones falsas: una raíz cuadrada nunca es negativa. Comprueba cada valor en la ecuación. Soluciones: {s}.",
                "Karratua egitean soluzio faltsuak ager daitezke: erro karratu bat ez da inoiz negatiboa. Egiaztatu balio bakoitza ekuazioan. Soluzioak: {s}.",
                "En elevar al quadrat poden aparèixer solucions falses: una arrel quadrada mai no és negativa. Comprova cada valor a l’equació. Solucions: {s}.",
                "Ao elevar ao cadrado poden aparecer solucións falsas: unha raíz cadrada nunca é negativa. Comproba cada valor na ecuación. Solucións: {s}.",
            ),
        ));
        return Some(());
    }
    if yes.iter().any(|r| r.num == 0) {
        out.push(Cand::int(
            "zero_root_missed",
            k - 1,
            zero_missed(&sols(yes)),
        ));
    }
    if biquad_t(c).is_some_and(|t| t.iter().any(|t| t.num < 0)) {
        out.push(Cand::int(
            "negative_square_counted",
            4,
            l5!(
                "A negative value of t gives no real solutions, because x^2 is never negative. Solutions: {s}.",
                "Un valor negativo de t no da soluciones reales, porque x^2 nunca es negativo. Soluciones: {s}.",
                "t-ren balio negatibo batek ez du soluzio errealik ematen, x^2 ez baita inoiz negatiboa. Soluzioak: {s}.",
                "Un valor negatiu de t no dona solucions reals, perquè x^2 mai no és negatiu. Solucions: {s}.",
                "Un valor negativo de t non dá solucións reais, porque x^2 nunca é negativo. Solucións: {s}.",
            ),
        ));
    }
    if let Alg3::Zero { p, .. } = c {
        let d = p.degree();
        out.push(Cand::int(
            "degree_as_count",
            d as i64,
            l5!(
                "An equation of degree {d} has at most {d} real solutions, but it can have fewer. Solutions of this one: {s}.",
                "Una ecuación de grado {d} tiene como mucho {d} soluciones reales, pero puede tener menos. Soluciones de esta: {s}.",
                "{d}. mailako ekuazio batek gehienez {d} soluzio erreal ditu, baina gutxiago ere izan ditzake. Honen soluzioak: {s}.",
                "Una equació de grau {d} té com a màxim {d} solucions reals, però en pot tenir menys. Solucions d’aquesta: {s}.",
                "Unha ecuación de grao {d} ten como máximo {d} solucións reais, pero pode ter menos. Solucións desta: {s}.",
            ),
        ));
    }
    Some(())
}

/// The whole set of solutions (choice).
fn all_cands(c: &Alg3, yes: &[Q], out: &mut Vec<Cand>) -> Option<()> {
    let s = sols(yes);
    if yes.iter().any(|r| r.num == 0) {
        let rest: Vec<Q> = yes.iter().copied().filter(|r| r.num != 0).collect();
        out.push(Cand::text(
            "zero_root_missed",
            set_text(&rest),
            zero_missed(&s),
        ));
    }
    if let Some(ts) = biquad_t(c) {
        let positive: Vec<Q> = yes.iter().copied().filter(|r| r.num > 0).collect();
        out.push(Cand::text(
            "forgot_negative_root",
            set_text(&positive),
            l5!(
                "x^2 = t has two solutions, one positive and one negative. All of them: {s}.",
                "x^2 = t tiene dos soluciones, una positiva y otra negativa. Todas: {s}.",
                "x^2 = t ekuazioak bi soluzio ditu, bat positiboa eta bestea negatiboa. Guztiak: {s}.",
                "x^2 = t té dues solucions, una de positiva i una de negativa. Totes: {s}.",
                "x^2 = t ten dúas solucións, unha positiva e outra negativa. Todas: {s}.",
            ),
        ));
        out.push(Cand::text(
            "t_instead_of_x",
            set_text(&ts),
            l5!(
                "Those are the values of t. Go back to x with x^2 = t: {s}.",
                "Esos son los valores de t. Vuelve a x con x^2 = t: {s}.",
                "Horiek t-ren balioak dira. Itzuli x-ra x^2 = t erabiliz: {s}.",
                "Aquests són els valors de t. Torna a x amb x^2 = t: {s}.",
                "Eses son os valores de t. Volve a x con x^2 = t: {s}.",
            ),
        ));
        return Some(());
    }
    let mut minus: Vec<Q> = yes.iter().map(|r| eval::neg(*r)).collect();
    minus.reverse();
    out.push(Cand::text(
        "root_sign_flipped",
        set_text(&minus),
        flipped(&s),
    ));
    Some(())
}

fn biquad_cands(c: &Alg3, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::InT { p } => {
            let t = in_t(p)?;
            let ans = zero_text(&t)?.replace('x', "t");
            let msg = || {
                l5!(
                    "With t = x^2, the power x^4 = (x^2)^2 becomes t^2 and x^2 becomes t; the numbers do not change: {ans}.",
                    "Con t = x^2, la potencia x^4 = (x^2)^2 pasa a ser t^2 y x^2 pasa a ser t; los números no cambian: {ans}.",
                    "t = x^2 eginda, x^4 = (x^2)^2 berretura t^2 bihurtzen da, eta x^2, t; zenbakiak ez dira aldatzen: {ans}.",
                    "Amb t = x^2, la potència x^4 = (x^2)^2 passa a ser t^2 i x^2 passa a ser t; els nombres no canvien: {ans}.",
                    "Con t = x^2, a potencia x^4 = (x^2)^2 pasa a ser t^2 e x^2 pasa a ser t; os números non cambian: {ans}.",
                )
            };
            // Every wrong choice is a wrong substitution: name the ones with the powers wrong.
            let fourth = zero_text(p)?.replace('x', "t");
            let one = Poly(vec![t.coef(0), eval::add(t.coef(1), t.coef(2))?]);
            for wrong in [fourth, zero_text(&one)?.replace('x', "t")] {
                out.push(Cand::text("substitution_wrong_power", wrong, msg()));
            }
        }
        Alg3::TValue { p, larger } => {
            let ts = t_values(p)?;
            let ans = c.value()?;
            let a = rs(ans);
            let other = if *larger { ts[0] } else { *ts.last()? };
            let both: Vec<String> = ts.iter().map(|t| format!("t = {}", rs(*t))).collect();
            let s = both.join(", ");
            out.push(Cand::num(
                "biggest_smallest_swapped",
                other,
                l5!(
                    "The two values are {s}. The one asked for is {a}.",
                    "Los dos valores son {s}. El que se pide es {a}.",
                    "Bi balioak {s} dira. Eskatzen dena {a} da.",
                    "Els dos valors són {s}. El que es demana és {a}.",
                    "Os dous valores son {s}. O que se pide é {a}.",
                ),
            ));
            if let Some(r) = root(ans).filter(|r| r.num > 0) {
                for v in [r, eval::neg(r)] {
                    out.push(Cand::num(
                        "x_instead_of_t",
                        v,
                        l5!(
                            "That is a value of x. The question asks for t, and t = x^2 = {a}.",
                            "Ese es un valor de x. Se pide t, y t = x^2 = {a}.",
                            "Hori x-ren balio bat da. t eskatzen da, eta t = x^2 = {a} da.",
                            "Aquest és un valor de x. Es demana t, i t = x^2 = {a}.",
                            "Ese é un valor de x. Pídese t, e t = x^2 = {a}.",
                        ),
                    ));
                }
            }
            out.push(Cand::num("wrong_sign", eval::neg(ans), wrong_sign(&a)));
        }
        _ => {}
    }
    Some(())
}

/// The other value of "Which of the two is not a solution?".
fn valid_given(ans: &str) -> L10n {
    l5!(
        "That value does solve the equation. The one that is not a solution is x = {ans}.",
        "Ese valor sí es solución de la ecuación. El que no lo es es x = {ans}.",
        "Balio horrek bai, ekuazioa betetzen du. Soluzioa ez dena x = {ans} da.",
        "Aquest valor sí que és solució de l’equació. El que no ho és és x = {ans}.",
        "Ese valor si é solución da ecuación. O que non o é é x = {ans}.",
    )
}

fn rational_cands(c: &Alg3, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::Excluded { dens, top } if dens.len() == 1 => {
            let ans = c.value()?;
            let (a, d) = (rs(ans), poly::text(&dens[0])?);
            if let Some(t) = top {
                out.push(Cand::num(
                    "numerator_for_denominator",
                    *t,
                    l5!(
                        "That value makes the numerator 0, and that is allowed. The denominator is the one that cannot be 0: {d} = 0, x = {a}.",
                        "Ese valor anula el numerador, y eso está permitido. El que no puede ser 0 es el denominador: {d} = 0, x = {a}.",
                        "Balio horrek zenbakitzailea 0 egiten du, eta hori onartuta dago. 0 izan ezin dena izendatzailea da: {d} = 0, x = {a}.",
                        "Aquest valor anul·la el numerador, i això està permès. El que no pot ser 0 és el denominador: {d} = 0, x = {a}.",
                        "Ese valor anula o numerador, e iso está permitido. O que non pode ser 0 é o denominador: {d} = 0, x = {a}.",
                    ),
                ));
            }
            out.push(Cand::num("wrong_sign", eval::neg(ans), wrong_sign(&a)));
        }
        Alg3::Excluded { dens, .. } => {
            let v = zeros(dens)?;
            let s = sols(&v);
            let mut minus: Vec<Q> = v.iter().map(|r| eval::neg(*r)).collect();
            minus.reverse();
            out.push(Cand::text("wrong_sign", set_text(&minus), wrong_sign(&s)));
            for one in &v {
                out.push(Cand::text(
                    "one_denominator_only",
                    set_text(&[*one]),
                    l5!(
                        "Look at every denominator: none of them can be 0. Excluded values: {s}.",
                        "Fíjate en todos los denominadores: ninguno puede ser 0. Valores excluidos: {s}.",
                        "Begiratu izendatzaile guztiei: bat ere ezin da 0 izan. Baztertutako balioak: {s}.",
                        "Fixa’t en tots els denominadors: cap no pot ser 0. Valors exclosos: {s}.",
                        "Fíxate en todos os denominadores: ningún pode ser 0. Valores excluídos: {s}.",
                    ),
                ));
            }
        }
        Alg3::CommonDenominator { dens } => {
            let ans = dens.concat();
            let polys: Vec<Poly> = dens.iter().map(|d| poly::parse(d)).collect::<Option<_>>()?;
            for d in &polys {
                out.push(Cand::text(
                    "one_denominator_only",
                    poly::text(d)?,
                    l5!(
                        "The common denominator must be divisible by both denominators, so it is their product: {ans}.",
                        "El denominador común tiene que ser divisible entre los dos denominadores, así que es su producto: {ans}.",
                        "Izendatzaile komunak bi izendatzaileen multiploa izan behar du; beraz, haien biderkadura da: {ans}.",
                        "El denominador comú ha de ser divisible entre els dos denominadors, així que és el seu producte: {ans}.",
                        "O denominador común ten que ser divisible entre os dous denominadores, así que é o seu produto: {ans}.",
                    ),
                ));
            }
            out.push(Cand::text(
                "denominators_added",
                poly::text(&polys[0].add(&polys[1])?)?,
                l5!(
                    "Denominators are not added. The common denominator is their product: {ans}.",
                    "Los denominadores no se suman. El denominador común es su producto: {ans}.",
                    "Izendatzaileak ez dira batzen. Izendatzaile komuna haien biderkadura da: {ans}.",
                    "Els denominadors no se sumen. El denominador comú és el seu producte: {ans}.",
                    "Os denominadores non se suman. O denominador común é o seu produto: {ans}.",
                ),
            ));
        }
        Alg3::Rational {
            dens, slip, ask, ..
        } => {
            let (yes, no) = c.solutions()?;
            let ans = c.value()?;
            let a = rs(ans);
            if *ask == Ask::False {
                out.push(Cand::num(
                    "valid_solution_given",
                    *yes.first()?,
                    valid_given(&a),
                ));
            }
            if *ask == Ask::Only {
                for b in &no {
                    let bt = rs(*b);
                    out.push(Cand::num(
                        "excluded_value_kept",
                        *b,
                        l5!(
                            "x = {bt} makes a denominator 0, so it cannot be a solution. The solution is x = {a}.",
                            "x = {bt} anula un denominador, así que no puede ser solución. La solución es x = {a}.",
                            "x = {bt} balioak izendatzaile bat 0 egiten du; beraz, ezin da soluzioa izan. Soluzioa x = {a} da.",
                            "x = {bt} anul·la un denominador, així que no pot ser solució. La solució és x = {a}.",
                            "x = {bt} anula un denominador, así que non pode ser solución. A solución é x = {a}.",
                        ),
                    ));
                }
                if let (Some(s), true) = (slip, no.is_empty()) {
                    let d = poly::text(&dens[0])?;
                    out.push(Cand::num(
                        "bracket_not_distributed",
                        *s,
                        l5!(
                            "When you multiply by {d}, the number multiplies the whole bracket, not only x. The solution is x = {a}.",
                            "Al multiplicar por {d}, el número multiplica todo el paréntesis, no solo la x. La solución es x = {a}.",
                            "{d} adierazpenaz biderkatzean, zenbakiak parentesi osoa biderkatzen du, ez x bakarrik. Soluzioa x = {a} da.",
                            "En multiplicar per {d}, el nombre multiplica tot el parèntesi, no només la x. La solució és x = {a}.",
                            "Ao multiplicar por {d}, o número multiplica toda a paréntese, non só a x. A solución é x = {a}.",
                        ),
                    ));
                }
                if no.is_empty() {
                    let d = poly::text(&dens[0])?;
                    let v = dens[0].at(ans)?;
                    out.push(Cand::num(
                        "inner_value_given",
                        v,
                        inner_value(&d, &rs(v), &a),
                    ));
                }
                out.push(Cand::num("wrong_sign", eval::neg(ans), wrong_sign(&a)));
            }
        }
        _ => {}
    }
    Some(())
}

fn inner_value(what: &str, v: &str, ans: &str) -> L10n {
    l5!(
        "{v} is the value of {what}, not of x. One more step: {what} = {v} gives x = {ans}.",
        "{v} es el valor de {what}, no de x. Falta un paso: {what} = {v} da x = {ans}.",
        "{v} balioa {what} adierazpenarena da, ez x-rena. Urrats bat falta da: {what} = {v} bada, x = {ans} da.",
        "{v} és el valor de {what}, no de x. Falta un pas: {what} = {v} dona x = {ans}.",
        "{v} é o valor de {what}, non de x. Falta un paso: {what} = {v} dá x = {ans}.",
    )
}

/// The solution of inner(x) = v.
fn inner_is(inner: &Poly, v: Q) -> Option<Q> {
    eval::div(eval::sub(v, inner.coef(0))?, inner.coef(1))
}

fn irrational_cands(c: &Alg3, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::Squared { inner, right } => {
            let left = poly::text(inner)?;
            let line = |p: &Poly| Some(format!("{left} = {}", poly::text(p)?));
            let sq = right.pow(2)?;
            let (r, s) = (poly::text(right)?, poly::text(&sq)?);
            out.push(Cand::text(
                "forgot_middle_term",
                line(&Poly(vec![sq.coef(0), eval::int(0), sq.coef(2)]))?,
                l5!(
                    "The square of a sum has a middle term: ({r})^2 = {s}.",
                    "El cuadrado de una suma tiene un término central: ({r})^2 = {s}.",
                    "Batura baten karratuak erdiko gai bat du: ({r})^2 = {s}.",
                    "El quadrat d’una suma té un terme central: ({r})^2 = {s}.",
                    "O cadrado dunha suma ten un termo central: ({r})^2 = {s}.",
                ),
            ));
            out.push(Cand::text(
                "forgot_to_square",
                line(right)?,
                l5!(
                    "Both sides must be squared, the right side too: ({r})^2 = {s}.",
                    "Hay que elevar al cuadrado los dos miembros, también el derecho: ({r})^2 = {s}.",
                    "Bi atalen karratua egin behar da, eskuinekoarena ere bai: ({r})^2 = {s}.",
                    "Cal elevar al quadrat els dos membres, també el dret: ({r})^2 = {s}.",
                    "Hai que elevar ao cadrado os dous membros, tamén o dereito: ({r})^2 = {s}.",
                ),
            ));
        }
        Alg3::Irrational {
            inner,
            c: k,
            right,
            both,
            ask,
        } => {
            let (yes, no) = c.solutions()?;
            let ans = c.value()?;
            let a = rs(ans);
            if *ask == Ask::False {
                out.push(Cand::num(
                    "valid_solution_given",
                    *yes.first()?,
                    valid_given(&a),
                ));
            }
            if *ask != Ask::Only {
                return Some(());
            }
            for b in &no {
                let bt = rs(*b);
                let v = rs(right.at(*b)?);
                out.push(Cand::num(
                    "false_solution_kept",
                    *b,
                    l5!(
                        "x = {bt} is a false solution: the right side would be {v}, and a square root is never negative. The solution is x = {a}.",
                        "x = {bt} es una solución falsa: el segundo miembro sería {v}, y una raíz cuadrada nunca es negativa. La solución es x = {a}.",
                        "x = {bt} soluzio faltsua da: bigarren atala {v} izango litzateke, eta erro karratu bat ez da inoiz negatiboa. Soluzioa x = {a} da.",
                        "x = {bt} és una solució falsa: el segon membre seria {v}, i una arrel quadrada mai no és negativa. La solució és x = {a}.",
                        "x = {bt} é unha solución falsa: o segundo membro sería {v}, e unha raíz cadrada nunca é negativa. A solución é x = {a}.",
                    ),
                ));
            }
            let d = poly::text(inner)?;
            if !both && right.degree() == 0 {
                let alone = eval::sub(right.coef(0), eval::int(*k))?;
                let sq = eval::mul(alone, alone)?;
                let (at, st) = (rs(alone), rs(sq));
                out.push(Cand::num(
                    "forgot_to_square",
                    inner_is(inner, alone)?,
                    l5!(
                        "The other side must be squared too: {d} = {at}^2 = {st}, so x = {a}.",
                        "También hay que elevar al cuadrado el otro miembro: {d} = {at}^2 = {st}, así que x = {a}.",
                        "Beste atalaren karratua ere egin behar da: {d} = {at}^2 = {st}; beraz, x = {a}.",
                        "També cal elevar al quadrat l’altre membre: {d} = {at}^2 = {st}, així que x = {a}.",
                        "Tamén hai que elevar ao cadrado o outro membro: {d} = {at}^2 = {st}, así que x = {a}.",
                    ),
                ));
                if *k != 0 {
                    let m = eval::mul(right.coef(0), right.coef(0))?;
                    let wrong = eval::sub(m, eval::int(k * k))?;
                    out.push(Cand::num(
                        "root_not_isolated",
                        inner_is(inner, wrong)?,
                        l5!(
                            "Leave the root alone before squaring: √({d}) = {at}. The square of a sum is not the sum of the squares. Then x = {a}.",
                            "Deja la raíz sola antes de elevar al cuadrado: √({d}) = {at}. El cuadrado de una suma no es la suma de los cuadrados. Entonces x = {a}.",
                            "Utzi erroa bakarrik karratua egin aurretik: √({d}) = {at}. Batura baten karratua ez da karratuen batura. Orduan, x = {a}.",
                            "Deixa l’arrel sola abans d’elevar al quadrat: √({d}) = {at}. El quadrat d’una suma no és la suma dels quadrats. Llavors x = {a}.",
                            "Deixa a raíz soa antes de elevar ao cadrado: √({d}) = {at}. O cadrado dunha suma non é a suma dos cadrados. Entón x = {a}.",
                        ),
                    ));
                }
            }
            if no.is_empty() {
                let v = inner.at(ans)?;
                out.push(Cand::num(
                    "inner_value_given",
                    v,
                    inner_value(&d, &rs(v), &a),
                ));
            }
            out.push(Cand::num("wrong_sign", eval::neg(ans), wrong_sign(&a)));
        }
        _ => {}
    }
    Some(())
}

fn system_cands(c: &Alg3, out: &mut Vec<Cand>) -> Option<()> {
    match c {
        Alg3::System { eqs, conds, ask_y } => {
            let ((x, y), others) = c.pairs()?;
            let (ans, other) = if *ask_y { (y, x) } else { (x, y) };
            let a = n(ans);
            out.push(Cand::int(
                "solved_for_other_variable",
                other,
                other_unknown(&a),
            ));
            if !conds.is_empty() {
                let list = conds.join(", ");
                let pair = format!("x = {}, y = {}", n(x), n(y));
                for o in &others {
                    out.push(Cand::int(
                        "condition_ignored",
                        if *ask_y { o.1 } else { o.0 },
                        l5!(
                            "That comes from another solution of the system. The one asked for has {list}: {pair}.",
                            "Eso sale de otra solución del sistema. La que se pide cumple {list}: {pair}.",
                            "Hori sistemaren beste soluzio batetik dator. Eskatzen denak {list} betetzen du: {pair}.",
                            "Això surt d’una altra solució del sistema. La que es demana compleix {list}: {pair}.",
                            "Iso sae doutra solución do sistema. A que se pide cumpre {list}: {pair}.",
                        ),
                    ));
                }
            }
            // x² given instead of x (both equations have only squares).
            if eqs.iter().all(|e| e[2..5] == [0, 0, 0]) {
                let letter = if *ask_y { "y" } else { "x" };
                let sq = n(ans * ans);
                out.push(Cand::int(
                    "forgot_square_root",
                    ans * ans,
                    l5!(
                        "{sq} is {letter}^2. Take the square root: {letter} = {a}.",
                        "{sq} es {letter}^2. Haz la raíz cuadrada: {letter} = {a}.",
                        "{sq} balioa {letter}^2 da. Egin erro karratua: {letter} = {a}.",
                        "{sq} és {letter}^2. Fes l’arrel quadrada: {letter} = {a}.",
                        "{sq} é {letter}^2. Fai a raíz cadrada: {letter} = {a}.",
                    ),
                ));
            }
            out.push(Cand::int("wrong_sign", -ans, wrong_sign(&a)));
        }
        Alg3::Meet { diff } => {
            let k = whole(c.value()?)?;
            let (e, d) = (zero_text(diff)?, rs(disc(diff)?));
            out.push(Cand::int(
                "degree_as_count",
                2,
                l5!(
                    "A line and a parabola do not always meet at two points. {e} has discriminant {d}, so the number of solutions is {k}.",
                    "Una recta y una parábola no siempre se cortan en dos puntos. {e} tiene discriminante {d}, así que el número de soluciones es {k}.",
                    "Zuzen batek eta parabola batek ez dute beti elkar bi puntutan ebakitzen. {e} ekuazioaren diskriminatzailea {d} da; beraz, soluzio kopurua {k} da.",
                    "Una recta i una paràbola no sempre es tallen en dos punts. {e} té discriminant {d}, així que el nombre de solucions és {k}.",
                    "Unha recta e unha parábola non sempre se cortan en dous puntos. {e} ten discriminante {d}, así que o número de solucións é {k}.",
                ),
            ));
        }
        Alg3::Substituted { line, second } => {
            let p = substituted(line, second)?;
            let ans = zero_text(&p)?;
            if second[2] == 0 {
                let l = poly::text(line)?;
                let s = poly::text(&line.pow(2)?)?;
                out.push(Cand::text(
                    "forgot_middle_term",
                    zero_text(&Poly(vec![p.coef(0), eval::int(0), p.coef(2)]))?,
                    l5!(
                        "The square of a sum has a middle term: ({l})^2 = {s}. So the equation is {ans}.",
                        "El cuadrado de una suma tiene un término central: ({l})^2 = {s}. Así, la ecuación es {ans}.",
                        "Batura baten karratuak erdiko gai bat du: ({l})^2 = {s}. Beraz, ekuazioa hau da: {ans}.",
                        "El quadrat d’una suma té un terme central: ({l})^2 = {s}. Així, l’equació és {ans}.",
                        "O cadrado dunha suma ten un termo central: ({l})^2 = {s}. Así, a ecuación é {ans}.",
                    ),
                ));
            }
            // The number moved to the other side with its sign, the x term flipped, or both.
            let (c0, c1) = (p.coef(0), p.coef(1));
            for (k0, k1) in [
                (eval::neg(c0), c1),
                (c0, eval::neg(c1)),
                (eval::neg(c0), eval::neg(c1)),
            ] {
                out.push(Cand::text(
                    "moved_without_sign_change",
                    zero_text(&Poly(vec![k0, k1, p.coef(2)]))?,
                    l5!(
                        "Check the signs: a term changes its sign when it moves to the other side. The equation is {ans}.",
                        "Revisa los signos: un término cambia de signo al pasar al otro miembro. La ecuación es {ans}.",
                        "Begiratu zeinuak: gai batek zeinua aldatzen du beste atalera pasatzean. Ekuazioa hau da: {ans}.",
                        "Revisa els signes: un terme canvia de signe en passar a l’altre membre. L’equació és {ans}.",
                        "Revisa os signos: un termo cambia de signo ao pasar ao outro membro. A ecuación é {ans}.",
                    ),
                ));
            }
        }
        _ => {}
    }
    Some(())
}

pub(super) fn candidates(p: &super::problem::Problem, given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Alg3(c) = p else {
        return;
    };
    linear_cands(c, given, out);
    ruffini_cands(c, given, out);
    biquad_cands(c, out);
    rational_cands(c, out);
    irrational_cands(c, out);
    system_cands(c, out);
    if let (Some(ask), Some((yes, no))) = (c.ask(), c.solutions()) {
        match ask {
            Ask::Largest | Ask::Smallest => extreme_cands(c, &yes, out),
            Ask::Count => count_cands(c, &yes, &no, out),
            Ask::All => all_cands(c, &yes, out),
            Ask::Only | Ask::False => None,
        };
    }
}
