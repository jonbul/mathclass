//! World 14 (cycle 28, exponentials, logarithms & series): a stored question recovered from its
//! expression and English prompt (docs/API.md "World 14 notation"), solved independently of the
//! generators with exact fractions, plus the mistake heuristics.

use super::problem::{int_tok, Ans};
use super::{l5, n, par, rs, Cand, Given};
use crate::answer::{parse_number, Ratio};

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "powers_exponent_rules",
    "log_basics",
    "exponential_equations",
    "growth_decay",
    "series_sums",
];

type Q = Ratio;

/// What a logarithm question adds up (for the heuristics).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogKind {
    Plain,
    /// `log_b (c^n)`.
    Power {
        c: i64,
        n: i64,
    },
    /// `log_b x + log_b y = ?`.
    Sum {
        x: i64,
        y: i64,
    },
    /// `log_b x − log_b y = ?`.
    Diff {
        x: i64,
        y: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpLog {
    /// `b^m × b^n = b^?`.
    Product {
        m: i64,
        n: i64,
    },
    Quotient {
        m: i64,
        n: i64,
    },
    /// `(b^m)^n = b^?`.
    Power {
        m: i64,
        n: i64,
    },
    /// `(b^m)^n × b^k = b^?`.
    Combo {
        m: i64,
        n: i64,
        k: i64,
    },
    /// `base^e = ?`.
    Value {
        base: Q,
        e: Q,
    },
    /// `log_b x = ?` (x = the whole argument's value).
    Log {
        b: i64,
        x: Q,
        kind: LogKind,
    },
    /// `log_b x + log_b y = log_b ?`.
    ProductArg {
        x: i64,
        y: i64,
    },
    QuotientArg {
        x: i64,
        y: i64,
    },
    /// `log_b c = ?` as a change of base (choice).
    ChangeBase {
        b: i64,
        c: i64,
    },
    /// `b^(x + s) = c → x = ?` (s = 0: `b^x = c`).
    ExpEq {
        b: i64,
        s: i64,
        c: Q,
    },
    /// `b^x = c` with the exact value as a choice `log_b c`.
    ExpEqChoice {
        b: i64,
        c: i64,
    },
    /// `b1^x = b2^(x + s)`.
    Both {
        b1: i64,
        b2: i64,
        s: i64,
    },
    /// `log_b (x + s) = k`.
    LogEq {
        b: i64,
        s: i64,
        k: i64,
    },
    /// `a × f^t` at t = `t` (rounded to 1 decimal place when `rounded`).
    Growth {
        a: i64,
        f: Q,
        t: i64,
        rounded: bool,
    },
    /// The percentage per period of the factor `f`.
    Rate {
        f: Q,
    },
    /// `a × f^t = target → t = ?`.
    Time {
        a: i64,
        f: Q,
        target: i64,
    },
    Arith {
        a: i64,
        d: i64,
        n: i64,
    },
    Written {
        a: i64,
        d: i64,
        l: i64,
    },
    Geo {
        a: i64,
        r: i64,
        n: i64,
    },
    Infinite {
        a: i64,
        r: Q,
    },
}

// ------------------------------------------------------------------ exact helpers

fn q(n: i128, d: i128) -> Option<Q> {
    Ratio::new(n, d)
}

fn qi(v: i64) -> Q {
    Ratio {
        num: v as i128,
        den: 1,
    }
}

/// The smallest g with b = g^i: (g, i).
fn root_base(b: i64) -> Option<(i64, u32)> {
    if b < 2 {
        return None;
    }
    for g in 2..=b {
        let mut v = g;
        let mut i = 1;
        while v < b {
            v = v.checked_mul(g)?;
            i += 1;
        }
        if v == b {
            return Some((g, i));
        }
    }
    None
}

/// k with g^k = x (x a positive whole number or 1/whole).
fn exp_of(g: i64, x: Q) -> Option<i64> {
    let (v, sign) = if x.den == 1 {
        (x.num, 1)
    } else if x.num == 1 {
        (x.den, -1)
    } else {
        return None;
    };
    let mut p: i128 = 1;
    let mut k = 0;
    while p < v {
        p = p.checked_mul(g as i128)?;
        k += 1;
    }
    (p == v).then_some(sign * k)
}

/// log_b x exactly, when rational.
pub fn exact_log(b: i64, x: Q) -> Option<Q> {
    if x.num <= 0 {
        return None;
    }
    if x.num == 1 && x.den == 1 {
        return Some(qi(0));
    }
    let (g, i) = root_base(b)?;
    let j = exp_of(g, x)?;
    q(j as i128, i as i128)
}

/// The whole r with r^k = v (v ≥ 0).
fn int_root(v: i128, k: u32) -> Option<i128> {
    let r = (v as f64).powf(1.0 / k as f64).round() as i128;
    (r - 1..=r + 1).find(|c| *c >= 0 && c.checked_pow(k) == Some(v))
}

/// base^e exactly, when rational.
fn exact_pow(base: Q, e: Q) -> Option<Q> {
    if base.num <= 0 {
        return None;
    }
    let k = u32::try_from(e.den).ok()?;
    let (n, d) = (int_root(base.num, k)?, int_root(base.den, k)?);
    let p = u32::try_from(e.num.abs()).ok()?;
    let (n, d) = (n.checked_pow(p)?, d.checked_pow(p)?);
    if e.num < 0 {
        q(d, n)
    } else {
        q(n, d)
    }
}

fn mul(a: Q, b: Q) -> Option<Q> {
    q(a.num.checked_mul(b.num)?, a.den.checked_mul(b.den)?)
}

fn add(a: Q, b: Q) -> Option<Q> {
    q(a.num * b.den + b.num * a.den, a.den * b.den)
}

fn sub_q(a: Q, b: Q) -> Option<Q> {
    q(a.num * b.den - b.num * a.den, a.den * b.den)
}

fn div(a: Q, b: Q) -> Option<Q> {
    q(a.num.checked_mul(b.den)?, a.den.checked_mul(b.num)?)
}

fn powi(f: Q, t: i64) -> Option<Q> {
    let k = u32::try_from(t).ok()?;
    q(f.num.checked_pow(k)?, f.den.checked_pow(k)?)
}

/// The rounded amount, exactly as the generator rounds it (1 decimal place).
fn round1(v: Q) -> Q {
    let f = v.num as f64 / v.den as f64;
    let t = (f * 10.0).round() as i128;
    Ratio::new(t, 10).unwrap_or(v)
}

// ------------------------------------------------------------------ parsing

/// `₂₅` → 25 and the rest of the string.
fn subscript(s: &str) -> Option<(i64, &str)> {
    let mut v: i64 = 0;
    let mut len = 0;
    for c in s.chars() {
        match c as u32 {
            0x2080..=0x2089 => {
                v = v * 10 + (c as u32 - 0x2080) as i64;
                len += c.len_utf8();
            }
            _ => break,
        }
    }
    (len > 0).then_some((v, &s[len..]))
}

/// `log₂ 8` → (2, "8").
fn log_parts(s: &str) -> Option<(i64, &str)> {
    let (b, rest) = subscript(s.trim().strip_prefix("log")?)?;
    Some((b, rest.strip_prefix(' ')?))
}

/// A number: `8`, `−3`, `(1/8)`, `1/27`, `1.1`, `(1/2)`.
fn number(s: &str) -> Option<Q> {
    let s = s.trim();
    let s = s
        .strip_prefix('(')
        .and_then(|x| x.strip_suffix(')'))
        .unwrap_or(s);
    if s.contains(' ') {
        return None;
    }
    parse_number(s)
}

/// A logarithm's argument value: a number, or `(c^n)`.
fn log_arg(s: &str) -> Option<(Q, LogKind)> {
    if let Some(inner) = s.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
        if let Some((c, k)) = inner.split_once('^') {
            let (c, k) = (int_tok(c)?, int_tok(k)?);
            return Some((
                qi(c.checked_pow(u32::try_from(k).ok()?)?),
                LogKind::Power { c, n: k },
            ));
        }
    }
    Some((number(s)?, LogKind::Plain))
}

/// `b^m` → (b text, m).
fn pw(s: &str) -> Option<(&str, i64)> {
    let (b, m) = s.trim().split_once('^')?;
    Some((b, int_tok(m)?))
}

/// `(b^m)^n` → (b, m, n).
fn pw_pw(s: &str) -> Option<(&str, i64, i64)> {
    let (inner, n) = s.trim().strip_prefix('(')?.split_once(")^")?;
    let (b, m) = pw(inner)?;
    Some((b, m, int_tok(n)?))
}

/// `x + 1` → 1, `x − 2` → −2, `x` → 0.
fn shift(s: &str) -> Option<i64> {
    let s = s.trim();
    if s == "x" {
        return Some(0);
    }
    if let Some(v) = s.strip_prefix("x + ") {
        return int_tok(v);
    }
    Some(-int_tok(s.strip_prefix("x − ")?)?)
}

/// `N(t) = 300 × 2^t` → (letter, a, f).
fn formula(s: &str) -> Option<(char, i64, Q)> {
    let (lhs, rhs) = s.split_once(" = ")?;
    let letter = lhs.strip_suffix("(t)")?.chars().next()?;
    let (a, f) = rhs.split_once(" × ")?;
    Some((letter, int_tok(a)?, number(f.strip_suffix("^t")?)?))
}

fn terms(s: &str) -> Option<Vec<i64>> {
    s.split(", ").map(int_tok).collect()
}

/// Recover the problem behind a world 14 question. `None` for anything unexpected.
pub fn parse(key: &str, e: &str, prompt: &str) -> Option<ExpLog> {
    use ExpLog as E;
    let e = e.trim();
    Some(match key {
        "powers_exponent_rules" => {
            let lhs = e.strip_suffix(" = ?");
            if let Some(lhs) = lhs.filter(|l| !l.ends_with('^')) {
                // a value: `2^(−3)`, `(2/3)^(−2)`, `27^(2/3)`
                let (b, x) = if lhs.starts_with('(') {
                    let (b, x) = lhs.split_once(")^")?;
                    (format!("{b})"), x)
                } else {
                    let (b, x) = lhs.split_once('^')?;
                    (b.to_string(), x)
                };
                return Some(E::Value {
                    base: number(&b)?,
                    e: number(x)?,
                });
            }
            let (lhs, b) = e.rsplit_once(" = ")?;
            let base = b.strip_suffix("^?")?;
            if let Some((l, r)) = lhs.split_once(" × ") {
                if l.starts_with('(') {
                    let (b1, m, n) = pw_pw(l)?;
                    let (b2, k) = pw(r)?;
                    (b1 == base && b2 == base).then_some(())?;
                    E::Combo { m, n, k }
                } else {
                    let ((b1, m), (b2, n)) = (pw(l)?, pw(r)?);
                    (b1 == base && b2 == base).then_some(())?;
                    E::Product { m, n }
                }
            } else if let Some((l, r)) = lhs.split_once(" ÷ ") {
                let ((b1, m), (b2, n)) = (pw(l)?, pw(r)?);
                (b1 == base && b2 == base).then_some(())?;
                E::Quotient { m, n }
            } else {
                let (b1, m, n) = pw_pw(lhs)?;
                (b1 == base).then_some(())?;
                E::Power { m, n }
            }
        }
        "log_basics" => {
            if let Some(lhs) = e.strip_suffix(" = ?") {
                if prompt.contains("Which expression") {
                    let (b, c) = log_parts(lhs)?;
                    return Some(E::ChangeBase { b, c: int_tok(c)? });
                }
                for (op, sum) in [(" + ", true), (" − ", false)] {
                    if let Some((l, r)) = lhs.split_once(op) {
                        let ((b1, x), (b2, y)) = (log_parts(l)?, log_parts(r)?);
                        (b1 == b2).then_some(())?;
                        let (x, y) = (int_tok(x)?, int_tok(y)?);
                        let v = if sum {
                            qi(x.checked_mul(y)?)
                        } else {
                            q(x as i128, y as i128)?
                        };
                        let kind = if sum {
                            LogKind::Sum { x, y }
                        } else {
                            LogKind::Diff { x, y }
                        };
                        return Some(E::Log { b: b1, x: v, kind });
                    }
                }
                let (b, a) = log_parts(lhs)?;
                let (x, kind) = log_arg(a)?;
                return Some(E::Log { b, x, kind });
            }
            let (lhs, rhs) = e.rsplit_once(" = ")?;
            let (b0, qm) = log_parts(rhs)?;
            (qm == "?").then_some(())?;
            let (op_sum, (l, r)) = match lhs.split_once(" + ") {
                Some(p) => (true, p),
                None => (false, lhs.split_once(" − ")?),
            };
            let ((b1, x), (b2, y)) = (log_parts(l)?, log_parts(r)?);
            (b0 == b1 && b1 == b2).then_some(())?;
            let (x, y) = (int_tok(x)?, int_tok(y)?);
            if op_sum {
                E::ProductArg { x, y }
            } else {
                E::QuotientArg { x, y }
            }
        }
        "exponential_equations" => {
            let eq = e.strip_suffix(" → x = ?")?;
            let (lhs, rhs) = eq.split_once(" = ")?;
            if lhs.starts_with("log") {
                let (b, a) = log_parts(lhs)?;
                let a = a
                    .strip_prefix('(')
                    .and_then(|x| x.strip_suffix(')'))
                    .unwrap_or(a);
                return Some(E::LogEq {
                    b,
                    s: shift(a)?,
                    k: int_tok(rhs)?,
                });
            }
            let (b, x) = lhs.split_once('^')?;
            let b = int_tok(b)?;
            if prompt.contains("exact value") {
                (x == "x").then_some(())?;
                return Some(E::ExpEqChoice {
                    b,
                    c: int_tok(rhs)?,
                });
            }
            if let Some((b2, x2)) = rhs.split_once('^') {
                (x == "x").then_some(())?;
                let s = shift(x2.strip_prefix('(')?.strip_suffix(')')?)?;
                return Some(E::Both {
                    b1: b,
                    b2: int_tok(b2)?,
                    s,
                });
            }
            let x = x
                .strip_prefix('(')
                .and_then(|v| v.strip_suffix(')'))
                .unwrap_or(x);
            E::ExpEq {
                b,
                s: shift(x)?,
                c: number(rhs)?,
            }
        }
        "growth_decay" => {
            let (given, asked) = e.rsplit_once(" → ")?;
            if asked == "?%" {
                let (_, _, f) = formula(given)?;
                return Some(E::Rate { f });
            }
            if asked == "t = ?" {
                let (f1, f2) = given.split_once(", ")?;
                let (l, a, f) = formula(f1)?;
                let target = f2.strip_prefix(&format!("{l}(t) = "))?;
                return Some(E::Time {
                    a,
                    f,
                    target: int_tok(target)?,
                });
            }
            let (l, a, f) = formula(given)?;
            let t = asked
                .strip_prefix(&format!("{l}("))?
                .strip_suffix(") = ?")?;
            E::Growth {
                a,
                f,
                t: int_tok(t)?,
                rounded: prompt.contains("Round to 1 decimal place"),
            }
        }
        "series_sums" => {
            if let Some((given, asked)) = e.rsplit_once(" → ") {
                let ts = terms(given.strip_suffix(", …")?)?;
                (ts.len() == 3).then_some(())?;
                let (a, b, c) = (ts[0], ts[1], ts[2]);
                if asked == "S(∞) = ?" {
                    (a != 0).then_some(())?;
                    let r = q(b as i128, a as i128)?;
                    (mul(qi(b), r)? == qi(c) && r.num.abs() < r.den).then_some(())?;
                    return Some(E::Infinite { a, r });
                }
                let n = int_tok(asked.strip_prefix("S(")?.strip_suffix(") = ?")?)?;
                (n >= 1).then_some(())?;
                if b - a == c - b && b != a {
                    E::Arith { a, d: b - a, n }
                } else if a != 0 && b % a == 0 && b / a != 1 && b * (b / a) == c {
                    E::Geo { a, r: b / a, n }
                } else {
                    return None;
                }
            } else {
                let lhs = e.strip_suffix(" = ?")?;
                let (first, l) = lhs.split_once(" + … + ")?;
                let ts: Vec<i64> = first.split(" + ").map(int_tok).collect::<Option<_>>()?;
                (ts.len() == 3 && ts[1] - ts[0] == ts[2] - ts[1] && ts[1] > ts[0]).then_some(())?;
                let (a, d, l) = (ts[0], ts[1] - ts[0], int_tok(l)?);
                ((l - a) % d == 0 && l > ts[2]).then_some(())?;
                E::Written { a, d, l }
            }
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------ answers

/// `log₂ 7` for texts.
fn log_text(b: i64, x: i64) -> String {
    crate::generators::world14::log(b, &x.to_string())
}

impl ExpLog {
    /// Rounded amounts: 0.05.
    pub fn tolerance(&self) -> Option<Ratio> {
        match self {
            ExpLog::Growth { rounded: true, .. } => q(1, 20),
            _ => None,
        }
    }

    /// The exact (or, when rounded, the rounded) answer as a fraction.
    fn value(&self) -> Option<Q> {
        use ExpLog as E;
        Some(match self {
            E::Product { m, n } => qi(m + n),
            E::Quotient { m, n } => qi(m - n),
            E::Power { m, n } => qi(m * n),
            E::Combo { m, n, k } => qi(m * n + k),
            E::Value { base, e } => exact_pow(*base, *e)?,
            E::Log { b, x, .. } => exact_log(*b, *x)?,
            E::ProductArg { x, y } => qi(x * y),
            E::QuotientArg { x, y } => {
                (y != &0 && x % y == 0).then_some(())?;
                qi(x / y)
            }
            E::ExpEq { b, s, c } => sub_q(exact_log(*b, *c)?, qi(*s))?,
            E::Both { b1, b2, s } => {
                // b1 = g^i, b2 = g^j: i·x = j·(x + s).
                let (g, i) = root_base(*b1)?;
                let j = exp_of(g, qi(*b2))?;
                q((j * s) as i128, (i as i64 - j) as i128)?
            }
            E::LogEq { b, s, k } => {
                let p = if *k >= 0 {
                    powi(qi(*b), *k)?
                } else {
                    div(qi(1), powi(qi(*b), -k)?)?
                };
                sub_q(p, qi(*s))?
            }
            E::Growth { a, f, t, rounded } => {
                let v = mul(qi(*a), powi(*f, *t)?)?;
                if *rounded {
                    round1(v)
                } else {
                    v
                }
            }
            E::Rate { f } => {
                let p = mul(sub_q(*f, qi(1))?, qi(100))?;
                q(p.num.abs(), p.den)?
            }
            E::Time { a, f, target } => {
                let r = div(qi(*target), qi(*a))?;
                let v = exact_log_q(*f, r)?;
                (v.den == 1 && v.num > 0).then_some(())?;
                v
            }
            E::Arith { a, d, n } => qi(n * (2 * a + (n - 1) * d) / 2),
            E::Written { a, d, l } => {
                let n = (l - a) / d + 1;
                qi(n * (a + l) / 2)
            }
            E::Geo { a, r, n } => qi(a * (r.checked_pow(u32::try_from(*n).ok()?)? - 1) / (r - 1)),
            E::Infinite { a, r } => div(qi(*a), sub_q(qi(1), *r)?)?,
            E::ChangeBase { .. } | E::ExpEqChoice { .. } => return None,
        })
    }

    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        Some(match self {
            ExpLog::ChangeBase { b, c } => Ans::Text(format!("ln {c} ÷ ln {b}")),
            ExpLog::ExpEqChoice { b, c } => Ans::Text(log_text(*b, *c)),
            other => Ans::Num(other.value()?),
        })
    }
}

/// log_f r for a fraction factor f (2, 3, 1/2): the whole t with f^t = r.
fn exact_log_q(f: Q, r: Q) -> Option<Q> {
    let mut v = qi(1);
    for t in 0..=40 {
        if v == r {
            return Some(qi(t));
        }
        v = mul(v, f)?;
    }
    None
}

// ------------------------------------------------------------------ heuristics

/// An exponent as written after `^`.
fn e(k: i64) -> String {
    if k >= 0 {
        k.to_string()
    } else {
        format!("({})", n(k))
    }
}

fn exp_cands(c: &ExpLog, out: &mut Vec<Cand>) {
    use ExpLog as E;
    match c {
        E::Product { m, n: k } => {
            let (w, r) = (m * k, m + k);
            out.push(Cand::int(
                "exponents_multiplied",
                w,
                { let a0_0 = n(*m); let a0_1 = par(*k); let a0_2 = n(r); let a0_3 = n(w); l5!("When you multiply powers of the same base, add the exponents: {a0_0} + {a0_1} = {a0_2}, so the exponent is {a0_2}, not {a0_0} × {a0_1} = {a0_3}.", "Al multiplicar potencias de la misma base, se suman los exponentes: {a0_0} + {a0_1} = {a0_2}, así que el exponente es {a0_2}, no {a0_0} × {a0_1} = {a0_3}.", "Oinarri bereko berreturak biderkatzean, berretzaileak batu egiten dira: {a0_0} + {a0_1} = {a0_2}; beraz, berretzailea {a0_2} da, ez {a0_0} × {a0_1} = {a0_3}.", "En multiplicar potències de la mateixa base, se sumen els exponents: {a0_0} + {a0_1} = {a0_2}, així que l’exponent és {a0_2}, no {a0_0} × {a0_1} = {a0_3}.", "Ao multiplicar potencias da mesma base, súmanse os expoñentes: {a0_0} + {a0_1} = {a0_2}, así que o expoñente é {a0_2}, non {a0_0} × {a0_1} = {a0_3}.") },
            ));
        }
        E::Quotient { m, n: k } => {
            if *k != 0 && m % k == 0 {
                let (w, r) = (m / k, m - k);
                out.push(Cand::int(
                    "exponents_divided",
                    w,
                    { let a1_0 = n(*m); let a1_1 = par(*k); let a1_2 = n(r); let a1_3 = n(w); l5!("When you divide powers of the same base, subtract the exponents: {a1_0} − {a1_1} = {a1_2}, not {a1_0} ÷ {a1_1} = {a1_3}.", "Al dividir potencias de la misma base, se restan los exponentes: {a1_0} − {a1_1} = {a1_2}, no {a1_0} ÷ {a1_1} = {a1_3}.", "Oinarri bereko berreturak zatitzean, berretzaileak kendu egiten dira: {a1_0} − {a1_1} = {a1_2}, ez {a1_0} ÷ {a1_1} = {a1_3}.", "En dividir potències de la mateixa base, es resten els exponents: {a1_0} − {a1_1} = {a1_2}, no {a1_0} ÷ {a1_1} = {a1_3}.", "Ao dividir potencias da mesma base, réstanse os expoñentes: {a1_0} − {a1_1} = {a1_2}, non {a1_0} ÷ {a1_1} = {a1_3}.") },
                ));
            }
        }
        E::Power { m, n: k } => power_added(*m, *k, 0, out),
        E::Combo { m, n: k, k: j } => {
            power_added(*m, *k, *j, out);
            let w = m * k * j;
            let r = m * k + j;
            out.push(Cand::int(
                "exponents_multiplied",
                w,
                { let a2_0 = m * k; let a2_1 = par(*j); let a2_2 = n(r); let a2_3 = n(w); l5!("First (a^{m})^{k} = a^{a2_0}; then multiplying powers adds the exponents: {a2_0} + {a2_1} = {a2_2}. Multiplying all the exponents gives {a2_3}, which is wrong.", "Primero (a^{m})^{k} = a^{a2_0}; después, al multiplicar potencias se suman los exponentes: {a2_0} + {a2_1} = {a2_2}. Multiplicar todos los exponentes da {a2_3}, que está mal.", "Lehenik (a^{m})^{k} = a^{a2_0}; gero, berreturak biderkatzean berretzaileak batu egiten dira: {a2_0} + {a2_1} = {a2_2}. Berretzaile guztiak biderkatuz {a2_3} lortzen da, eta hori okerra da.", "Primer (a^{m})^{k} = a^{a2_0}; després, en multiplicar potències se sumen els exponents: {a2_0} + {a2_1} = {a2_2}. Multiplicar tots els exponents dona {a2_3}, que és incorrecte.", "Primeiro (a^{m})^{k} = a^{a2_0}; despois, ao multiplicar potencias súmanse os expoñentes: {a2_0} + {a2_1} = {a2_2}. Multiplicar todos os expoñentes dá {a2_3}, que está mal.") },
            ));
        }
        E::Value { base, e: x } => {
            let Some(right) = exact_pow(*base, *x) else {
                return;
            };
            let b = rs(*base);
            let b = if base.den == 1 { b } else { format!("({b})") };
            if x.num < 0 {
                if let Some(up) = exact_pow(
                    *base,
                    Ratio {
                        num: -x.num,
                        den: x.den,
                    },
                ) {
                    let neg = Ratio {
                        num: -up.num,
                        den: up.den,
                    };
                    out.push(Cand::num(
                        "negative_exponent_negated",
                        neg,
                        { let a3_0 = rs(*x); let a3_1 = rs(right); l5!("A negative exponent does not make the number negative: it means 1 ÷ the power. {b}^({a3_0}) = {a3_1}.", "Un exponente negativo no hace negativo el número: significa 1 ÷ la potencia. {b}^({a3_0}) = {a3_1}.", "Berretzaile negatiboak ez du zenbakia negatibo bihurtzen: 1 ÷ berretura esan nahi du. {b}^({a3_0}) = {a3_1}.", "Un exponent negatiu no fa negatiu el nombre: vol dir 1 ÷ la potència. {b}^({a3_0}) = {a3_1}.", "Un expoñente negativo non fai negativo o número: significa 1 ÷ a potencia. {b}^({a3_0}) = {a3_1}.") },
                    ));
                    out.push(Cand::num(
                        "fraction_inverted",
                        up,
                        { let a4_0 = rs(up); let a4_p = if up.den == 1 { a4_0.clone() } else { format!("({a4_0})") }; let a4_1 = rs(*x); let a4_2 = rs(right); let a4_3 = rs(Ratio { num: -x.num, den: x.den }); l5!("With the positive exponent, {b}^({a4_3}) = {a4_0}. The minus sign turns it over: {b}^({a4_1}) = 1 ÷ {a4_p} = {a4_2}.", "Con el exponente positivo, {b}^({a4_3}) = {a4_0}. El signo menos le da la vuelta: {b}^({a4_1}) = 1 ÷ {a4_p} = {a4_2}.", "Berretzaile positiboarekin, {b}^({a4_3}) = {a4_0}. Minus zeinuak irauli egiten du: {b}^({a4_1}) = 1 ÷ {a4_p} = {a4_2}.", "Amb l’exponent positiu, {b}^({a4_3}) = {a4_0}. El signe menys el gira: {b}^({a4_1}) = 1 ÷ {a4_p} = {a4_2}.", "Co expoñente positivo, {b}^({a4_3}) = {a4_0}. O signo menos dálle a volta: {b}^({a4_1}) = 1 ÷ {a4_p} = {a4_2}.") },
                    ));
                }
            }
            if let Some(w) = mul(*base, *x) {
                out.push(Cand::num(
                    "multiplied_base_exponent",
                    w,
                    { let a5_0 = par_q(*x); let a5_1 = rs(w); let a5_2 = rs(*x); let a5_3 = rs(right); l5!("The exponent is not a factor: {b} × {a5_0} = {a5_1} is wrong. {b}^({a5_2}) = {a5_3}.", "El exponente no es un factor: {b} × {a5_0} = {a5_1} está mal. {b}^({a5_2}) = {a5_3}.", "Berretzailea ez da biderkagaia: {b} × {a5_0} = {a5_1} okerra da. {b}^({a5_2}) = {a5_3}.", "L’exponent no és un factor: {b} × {a5_0} = {a5_1} és incorrecte. {b}^({a5_2}) = {a5_3}.", "O expoñente non é un factor: {b} × {a5_0} = {a5_1} está mal. {b}^({a5_2}) = {a5_3}.") },
                ));
            }
        }
        _ => {}
    }
}

/// A fraction as a second operand: negatives in brackets.
fn par_q(r: Q) -> String {
    if r.num < 0 {
        format!("({})", rs(r))
    } else {
        rs(r)
    }
}

fn power_added(m: i64, k: i64, j: i64, out: &mut Vec<Cand>) {
    let (w, r) = (m + k + j, m * k + j);
    out.push(Cand::int(
        "power_exponents_added",
        w,
        { let a6_0 = e(m); let a6_1 = n(m); let a6_2 = e(m * k); l5!("A power of a power multiplies the exponents: (a^{a6_0})^{k} = a^({a6_1} × {k}) = a^{a6_2}. Adding them is wrong.", "Una potencia de una potencia multiplica los exponentes: (a^{a6_0})^{k} = a^({a6_1} × {k}) = a^{a6_2}. Sumarlos está mal.", "Berretura baten berreturak berretzaileak biderkatzen ditu: (a^{a6_0})^{k} = a^({a6_1} × {k}) = a^{a6_2}. Batzea okerra da.", "Una potència d’una potència multiplica els exponents: (a^{a6_0})^{k} = a^({a6_1} × {k}) = a^{a6_2}. Sumar-los és incorrecte.", "Unha potencia dunha potencia multiplica os expoñentes: (a^{a6_0})^{k} = a^({a6_1} × {k}) = a^{a6_2}. Sumalos está mal.") },
    ));
    let _ = r;
}

fn log_cands(c: &ExpLog, out: &mut Vec<Cand>) {
    use ExpLog as E;
    match c {
        E::Log { b, x, kind } => {
            let Some(right) = exact_log(*b, *x) else {
                return;
            };
            let arg = if x.den == 1 {
                rs(*x)
            } else {
                format!("({})", rs(*x))
            };
            let l = crate::generators::world14::log(*b, &arg);
            if matches!(kind, LogKind::Plain) {
                if let Some(w) = div(*x, qi(*b)) {
                    out.push(Cand::num(
                        "log_as_quotient",
                        w,
                        { let a7_0 = rs(*x); let a7_1 = rs(right); l5!("A logarithm is not a division: {l} asks which power of {b} gives {a7_0}. {b}^({a7_1}) = {a7_0}, so {l} = {a7_1}.", "Un logaritmo no es una división: {l} pregunta qué potencia de {b} da {a7_0}. {b}^({a7_1}) = {a7_0}, así que {l} = {a7_1}.", "Logaritmoa ez da zatiketa bat: {l}-k galdetzen du {b}-ren zein berreturak ematen duen {a7_0}. {b}^({a7_1}) = {a7_0}; beraz, {l} = {a7_1}.", "Un logaritme no és una divisió: {l} pregunta quina potència de {b} dona {a7_0}. {b}^({a7_1}) = {a7_0}, així que {l} = {a7_1}.", "Un logaritmo non é unha división: {l} pregunta que potencia de {b} dá {a7_0}. {b}^({a7_1}) = {a7_0}, así que {l} = {a7_1}.") },
                    ));
                }
                if right.num != 0 {
                    let w = Ratio {
                        num: right.den * right.num.signum(),
                        den: right.num.abs(),
                    };
                    out.push(Cand::num(
                        "log_base_argument_swapped",
                        w,
                        { let a8_0 = rs(*x); let a8_1 = rs(right); l5!("You swapped the base and the number: {l} is the exponent on {b} that gives {a8_0}. {b}^({a8_1}) = {a8_0}, so {l} = {a8_1}.", "Has cambiado la base por el número: {l} es el exponente de {b} que da {a8_0}. {b}^({a8_1}) = {a8_0}, así que {l} = {a8_1}.", "Oinarria eta zenbakia trukatu dituzu: {l} {a8_0}-(e)ra iristeko {b}-ri jarri behar zaion berretzailea da. {b}^({a8_1}) = {a8_0}; beraz, {l} = {a8_1}.", "Has canviat la base pel nombre: {l} és l’exponent de {b} que dona {a8_0}. {b}^({a8_1}) = {a8_0}, així que {l} = {a8_1}.", "Cambiaches a base polo número: {l} é o expoñente de {b} que dá {a8_0}. {b}^({a8_1}) = {a8_0}, así que {l} = {a8_1}.") },
                    ));
                }
                if x.num == 1 && x.den > 1 {
                    out.push(Cand::num(
                        "wrong_sign",
                        Ratio { num: -right.num, den: right.den },
                        { let a9_0 = rs(*x); let a9_1 = rs(right); l5!("The logarithm of a number between 0 and 1 is negative: {a9_0} = {b}^({a9_1}), so {l} = {a9_1}.", "El logaritmo de un número entre 0 y 1 es negativo: {a9_0} = {b}^({a9_1}), así que {l} = {a9_1}.", "0 eta 1 arteko zenbaki baten logaritmoa negatiboa da: {a9_0} = {b}^({a9_1}); beraz, {l} = {a9_1}.", "El logaritme d’un nombre entre 0 i 1 és negatiu: {a9_0} = {b}^({a9_1}), així que {l} = {a9_1}.", "O logaritmo dun número entre 0 e 1 é negativo: {a9_0} = {b}^({a9_1}), así que {l} = {a9_1}.") },
                    ));
                }
            }
        }
        E::ProductArg { x, y } => {
            let w = x + y;
            out.push(Cand::int(
                "log_product_added",
                w,
                { let a10_0 = x * y; l5!("Adding logarithms multiplies the numbers: {x} × {y} = {a10_0}, not {x} + {y} = {w}.", "Sumar logaritmos multiplica los números: {x} × {y} = {a10_0}, no {x} + {y} = {w}.", "Logaritmoak batzeak zenbakiak biderkatzen ditu: {x} × {y} = {a10_0}, ez {x} + {y} = {w}.", "Sumar logaritmes multiplica els nombres: {x} × {y} = {a10_0}, no {x} + {y} = {w}.", "Sumar logaritmos multiplica os números: {x} × {y} = {a10_0}, non {x} + {y} = {w}.") },
            ));
        }
        E::QuotientArg { x, y } => {
            let w = x - y;
            if *y != 0 && x % y == 0 {
                let r = x / y;
                out.push(Cand::int(
                    "log_quotient_subtracted",
                    w,
                    l5!(
                        "Subtracting logarithms divides the numbers: {x} ÷ {y} = {r}, not {x} − {y} = {w}.",
                        "Restar logaritmos divide los números: {x} ÷ {y} = {r}, no {x} − {y} = {w}.",
                        "Logaritmoak kentzeak zenbakiak zatitzen ditu: {x} ÷ {y} = {r}, ez {x} − {y} = {w}.",
                        "Restar logaritmes divideix els nombres: {x} ÷ {y} = {r}, no {x} − {y} = {w}.",
                        "Restar logaritmos divide os números: {x} ÷ {y} = {r}, non {x} − {y} = {w}.",
                    ),
                ));
            }
        }
        E::ChangeBase { b, c } => {
            let l = log_text(*b, *c);
            out.push(Cand::text(
                "log_base_argument_swapped",
                format!("ln {b} ÷ ln {c}"),
                l5!(
                    "Upside down: the logarithm of the number goes on top. {l} = ln {c} ÷ ln {b}.",
                    "Al revés: el logaritmo del número va arriba. {l} = ln {c} ÷ ln {b}.",
                    "Alderantziz: zenbakiaren logaritmoa goian doa. {l} = ln {c} ÷ ln {b}.",
                    "Al revés: el logaritme del nombre va a dalt. {l} = ln {c} ÷ ln {b}.",
                    "Ao revés: o logaritmo do número vai arriba. {l} = ln {c} ÷ ln {b}.",
                ),
            ));
            out.push(Cand::text(
                "log_as_quotient",
                format!("{c} ÷ {b}"),
                l5!(
                    "A logarithm is not a division of the numbers: divide their logarithms. {l} = ln {c} ÷ ln {b}.",
                    "Un logaritmo no es una división de los números: divide sus logaritmos. {l} = ln {c} ÷ ln {b}.",
                    "Logaritmoa ez da zenbakien zatiketa: zatitu haien logaritmoak. {l} = ln {c} ÷ ln {b}.",
                    "Un logaritme no és una divisió dels nombres: divideix-ne els logaritmes. {l} = ln {c} ÷ ln {b}.",
                    "Un logaritmo non é unha división dos números: divide os seus logaritmos. {l} = ln {c} ÷ ln {b}.",
                ),
            ));
        }
        _ => {}
    }
}

fn eq_cands(c: &ExpLog, out: &mut Vec<Cand>) {
    use ExpLog as E;
    match c {
        E::ExpEq { b, s: 0, c: v } => {
            let Some(right) = exact_log(*b, *v) else {
                return;
            };
            let x = rs(right);
            if v.den == 1 && v.num % *b as i128 == 0 {
                let w = v.num as i64 / b;
                let cv = rs(*v);
                out.push(Cand::int(
                    "exponent_equation_divided",
                    w,
                    l5!(
                        "x is an exponent, not a quotient: {cv} ÷ {b} = {w} is wrong. Write {cv} as a power of {b}: x = {x}.",
                        "x es un exponente, no un cociente: {cv} ÷ {b} = {w} está mal. Escribe {cv} como potencia de {b}: x = {x}.",
                        "x berretzailea da, ez zatidura: {cv} ÷ {b} = {w} okerra da. Idatzi {cv} {b}-ren berretura gisa: x = {x}.",
                        "x és un exponent, no un quocient: {cv} ÷ {b} = {w} és incorrecte. Escriu {cv} com a potència de {b}: x = {x}.",
                        "x é un expoñente, non un cociente: {cv} ÷ {b} = {w} está mal. Escribe {cv} como potencia de {b}: x = {x}.",
                    ),
                ));
            }
            if let Some((g, i)) = root_base(*b) {
                if let (true, Some(j)) = (i > 1, exp_of(g, *v)) {
                    let cv = rs(*v);
                    out.push(Cand::int(
                        "base_not_rewritten",
                        j,
                        { let a11_0 = e(j); let a11_1 = n(j); l5!("{cv} = {g}^{a11_0}, but {b} = {g}^{i} too: {g}^({i}x) = {g}^{a11_0} → {i}x = {a11_1} → x = {x}.", "{cv} = {g}^{a11_0}, pero también {b} = {g}^{i}: {g}^({i}x) = {g}^{a11_0} → {i}x = {a11_1} → x = {x}.", "{cv} = {g}^{a11_0}, baina {b} = {g}^{i} ere bai: {g}^({i}x) = {g}^{a11_0} → {i}x = {a11_1} → x = {x}.", "{cv} = {g}^{a11_0}, però també {b} = {g}^{i}: {g}^({i}x) = {g}^{a11_0} → {i}x = {a11_1} → x = {x}.", "{cv} = {g}^{a11_0}, pero tamén {b} = {g}^{i}: {g}^({i}x) = {g}^{a11_0} → {i}x = {a11_1} → x = {x}.") },
                    ));
                }
            }
            if right.num != 0 {
                let cv = rs(*v);
                let neg = Ratio {
                    num: -right.num,
                    den: right.den,
                };
                let w = rs(neg);
                out.push(Cand::num(
                    "wrong_sign",
                    neg,
                    l5!(
                        "Check the sign: {b}^({x}) = {cv}, so x = {x}, not {w}.",
                        "Revisa el signo: {b}^({x}) = {cv}, así que x = {x}, no {w}.",
                        "Egiaztatu zeinua: {b}^({x}) = {cv}; beraz, x = {x}, ez {w}.",
                        "Revisa el signe: {b}^({x}) = {cv}, així que x = {x}, no {w}.",
                        "Revisa o signo: {b}^({x}) = {cv}, así que x = {x}, non {w}.",
                    ),
                ));
                if right.den != 1 {
                    let inv = Ratio {
                        num: right.den * right.num.signum(),
                        den: right.num.abs(),
                    };
                    let w = rs(inv);
                    out.push(Cand::num(
                        "fraction_inverted",
                        inv,
                        l5!(
                            "The fraction is upside down: {b}^({x}) = {cv}, so x = {x}, not {w}.",
                            "La fracción está al revés: {b}^({x}) = {cv}, así que x = {x}, no {w}.",
                            "Zatikia buruz behera dago: {b}^({x}) = {cv}; beraz, x = {x}, ez {w}.",
                            "La fracció està al revés: {b}^({x}) = {cv}, així que x = {x}, no {w}.",
                            "A fracción está ao revés: {b}^({x}) = {cv}, así que x = {x}, non {w}.",
                        ),
                    ));
                }
            }
        }
        E::ExpEq { b, s, c: v } => {
            let Some(k) = exact_log(*b, *v) else { return };
            if k.den == 1 {
                let k = k.num as i64;
                let (w, x) = (k + s, k - s);
                if x != 0 {
                    let (cv, r, neg, xe) = (rs(*v), n(x), n(-x), xs(*s));
                    out.push(Cand::int(
                        "wrong_sign",
                        -x,
                        l5!(
                            "Check the sign: the solution of the equation is x = {r} (try it in {b}^({xe}) = {cv}), not {neg}.",
                            "Revisa el signo: la solución de la ecuación es x = {r} (pruébala en {b}^({xe}) = {cv}), no {neg}.",
                            "Egiaztatu zeinua: ekuazioaren soluzioa x = {r} da ({b}^({xe}) = {cv} ekuazioan probatu), ez {neg}.",
                            "Revisa el signe: la solució de l’equació és x = {r} (prova-ho a {b}^({xe}) = {cv}), no {neg}.",
                            "Revisa o signo: a solución da ecuación é x = {r} (próbaa en {b}^({xe}) = {cv}), non {neg}.",
                        ),
                    ));
                }
                out.push(Cand::int(
                    "moved_without_sign_change",
                    w,
                    { let a12_0 = xs(*s); let a12_1 = n(*s); let a12_2 = par(*s); let a12_3 = n(x); l5!("{a12_0} = {k}: move the {a12_1} to the other side with the opposite sign. x = {k} − {a12_2} = {a12_3}.", "{a12_0} = {k}: pasa el {a12_1} al otro lado con el signo contrario. x = {k} − {a12_2} = {a12_3}.", "{a12_0} = {k}: eraman {a12_1} beste aldera kontrako zeinuarekin. x = {k} − {a12_2} = {a12_3}.", "{a12_0} = {k}: passa el {a12_1} a l’altre costat amb el signe contrari. x = {k} − {a12_2} = {a12_3}.", "{a12_0} = {k}: pasa o {a12_1} ao outro lado co signo contrario. x = {k} − {a12_2} = {a12_3}.") },
                ));
            }
        }
        E::ExpEqChoice { b, c } => {
            let l = log_text(*b, *c);
            out.push(Cand::text(
                "log_base_argument_swapped",
                log_text(*c, *b),
                l5!(
                    "The base of the logarithm is the base of the power: {b}^x = {c} → x = {l}.",
                    "La base del logaritmo es la base de la potencia: {b}^x = {c} → x = {l}.",
                    "Logaritmoaren oinarria berreturaren oinarria da: {b}^x = {c} → x = {l}.",
                    "La base del logaritme és la base de la potència: {b}^x = {c} → x = {l}.",
                    "A base do logaritmo é a base da potencia: {b}^x = {c} → x = {l}.",
                ),
            ));
            if let Some(w) = q(*c as i128, *b as i128) {
                out.push(Cand::num(
                    "exponent_equation_divided",
                    w,
                    l5!(
                        "x is an exponent, not a quotient: {c} ÷ {b} is wrong. {b}^x = {c} → x = {l}.",
                        "x es un exponente, no un cociente: {c} ÷ {b} está mal. {b}^x = {c} → x = {l}.",
                        "x berretzailea da, ez zatidura: {c} ÷ {b} okerra da. {b}^x = {c} → x = {l}.",
                        "x és un exponent, no un quocient: {c} ÷ {b} és incorrecte. {b}^x = {c} → x = {l}.",
                        "x é un expoñente, non un cociente: {c} ÷ {b} está mal. {b}^x = {c} → x = {l}.",
                    ),
                ));
            }
        }
        E::LogEq { b, s, k } => {
            let Some(right) = c.value() else { return };
            let r = rs(right);
            let w = b * k - s;
            out.push(Cand::int(
                "log_equation_multiplied",
                w,
                { let a13_0 = e(*k); let a13_1 = par(*k); l5!("log_b x = k means x = b^k, a power: {b}^{a13_0} is not {b} × {a13_1}. x = {r}.", "log_b x = k significa x = b^k, una potencia: {b}^{a13_0} no es {b} × {a13_1}. x = {r}.", "log_b x = k-k x = b^k esan nahi du, berretura bat: {b}^{a13_0} ez da {b} × {a13_1}. x = {r}.", "log_b x = k vol dir x = b^k, una potència: {b}^{a13_0} no és {b} × {a13_1}. x = {r}.", "log_b x = k significa x = b^k, unha potencia: {b}^{a13_0} non é {b} × {a13_1}. x = {r}.") },
            ));
            if *s != 0 && *k >= 0 {
                let p = b.pow(*k as u32);
                let w = p + s;
                out.push(Cand::int(
                    "moved_without_sign_change",
                    w,
                    { let a14_0 = xs(*s); let a14_1 = n(*s); let a14_2 = par(*s); l5!("{a14_0} = {p}: move the {a14_1} to the other side with the opposite sign. x = {p} − {a14_2} = {r}.", "{a14_0} = {p}: pasa el {a14_1} al otro lado con el signo contrario. x = {p} − {a14_2} = {r}.", "{a14_0} = {p}: eraman {a14_1} beste aldera kontrako zeinuarekin. x = {p} − {a14_2} = {r}.", "{a14_0} = {p}: passa el {a14_1} a l’altre costat amb el signe contrari. x = {p} − {a14_2} = {r}.", "{a14_0} = {p}: pasa o {a14_1} ao outro lado co signo contrario. x = {p} − {a14_2} = {r}.") },
                ));
            }
        }
        _ => {}
    }
}

/// `x + 1`, `x − 2`.
fn xs(s: i64) -> String {
    if s >= 0 {
        format!("x + {s}")
    } else {
        format!("x − {}", -s)
    }
}

/// `1.1`, `(1/2)`, `2` like the formula.
fn ft(f: Q) -> String {
    crate::generators::world14::factor_text((f.num as i64, f.den as i64))
}

fn qs(v: Q) -> String {
    super::ds(v)
}

fn growth_cands(c: &ExpLog, out: &mut Vec<Cand>) {
    use ExpLog as E;
    match c {
        E::Growth { a, f, t, rounded } => {
            let eq = if *rounded { "≈" } else { "=" };
            let (Some(right), Some(lin)) =
                (c.value(), mul(mul(qi(*a), *f).unwrap_or(qi(0)), qi(*t)))
            else {
                return;
            };
            let (fs, r) = (ft(*f), qs(right));
            out.push(Cand::num(
                "linear_instead_of_exponential",
                lin,
                { let a15_0 = qs(lin); l5!("The factor is applied once per period, so it is a power: {a} × {fs}^{t} {eq} {r}. {a} × {fs} × {t} = {a15_0} applies it only once.", "El factor se aplica una vez en cada periodo, así que es una potencia: {a} × {fs}^{t} {eq} {r}. {a} × {fs} × {t} = {a15_0} lo aplica solo una vez.", "Faktorea aldi bakoitzean behin aplikatzen da; beraz, berretura bat da: {a} × {fs}^{t} {eq} {r}. {a} × {fs} × {t} = {a15_0} kalkuluak behin bakarrik aplikatzen du.", "El factor s’aplica una vegada a cada període, així que és una potència: {a} × {fs}^{t} {eq} {r}. {a} × {fs} × {t} = {a15_0} l’aplica només una vegada.", "O factor aplícase unha vez en cada período, así que é unha potencia: {a} × {fs}^{t} {eq} {r}. {a} × {fs} × {t} = {a15_0} aplícao só unha vez.") },
            ));
            if f.den != 1 && *f != (Ratio { num: 1, den: 2 }) {
                let Some(step) = mul(qi(*a), sub_q(*f, qi(1)).unwrap_or(qi(0))) else {
                    return;
                };
                let Some(simple) = add(qi(*a), mul(step, qi(*t)).unwrap_or(qi(0))) else {
                    return;
                };
                out.push(Cand::num(
                    "simple_instead_of_compound",
                    simple,
                    { let a16_0 = qs(simple); l5!("Each period the percentage is taken of the new amount, not of the start amount (compound, not simple): {a} × {fs}^{t} {eq} {r}, not {a16_0}.", "Cada periodo el porcentaje se calcula sobre la cantidad nueva, no sobre la inicial (compuesto, no simple): {a} × {fs}^{t} {eq} {r}, no {a16_0}.", "Aldi bakoitzean ehunekoa kopuru berriaren gainean kalkulatzen da, ez hasierakoaren gainean (konposatua, ez soila): {a} × {fs}^{t} {eq} {r}, ez {a16_0}.", "Cada període el percentatge es calcula sobre la quantitat nova, no sobre la inicial (compost, no simple): {a} × {fs}^{t} {eq} {r}, no {a16_0}.", "Cada período a porcentaxe calcúlase sobre a cantidade nova, non sobre a inicial (composto, non simple): {a} × {fs}^{t} {eq} {r}, non {a16_0}.") },
                ));
            }
        }
        E::Rate { f } => {
            let (Some(right), Some(w)) = (c.value(), mul(*f, qi(100))) else {
                return;
            };
            let (fs, r) = (ft(*f), qs(right));
            out.push(Cand::num(
                "factor_as_rate",
                w,
                l5!(
                    "{fs} is the factor, not the percentage: the change is the distance from 1, {r} hundredths, so the answer is {r}.",
                    "{fs} es el factor, no el porcentaje: el cambio es la distancia a 1, {r} centésimas, así que la respuesta es {r}.",
                    "{fs} faktorea da, ez ehunekoa: aldaketa 1era arteko distantzia da, {r} ehunen; beraz, erantzuna {r} da.",
                    "{fs} és el factor, no el percentatge: el canvi és la distància fins a 1, {r} centèsimes, així que la resposta és {r}.",
                    "{fs} é o factor, non a porcentaxe: o cambio é a distancia ata 1, {r} centésimas, así que a resposta é {r}.",
                ),
            ));
        }
        E::Time { a, f, target } => {
            if f.den != 1 || target % a != 0 {
                return;
            }
            let ratio = target / a;
            let fv = f.num as i64;
            if ratio % fv != 0 {
                return;
            }
            let w = ratio / fv;
            let Some(right) = c.value() else { return };
            let r = qs(right);
            out.push(Cand::int(
                "exponent_equation_divided",
                w,
                l5!(
                    "{fv}^t = {ratio}: t is an exponent, not {ratio} ÷ {fv} = {w}. {ratio} = {fv}^{r}, so t = {r}.",
                    "{fv}^t = {ratio}: t es un exponente, no {ratio} ÷ {fv} = {w}. {ratio} = {fv}^{r}, así que t = {r}.",
                    "{fv}^t = {ratio}: t berretzailea da, ez {ratio} ÷ {fv} = {w}. {ratio} = {fv}^{r}; beraz, t = {r}.",
                    "{fv}^t = {ratio}: t és un exponent, no {ratio} ÷ {fv} = {w}. {ratio} = {fv}^{r}, així que t = {r}.",
                    "{fv}^t = {ratio}: t é un expoñente, non {ratio} ÷ {fv} = {w}. {ratio} = {fv}^{r}, así que t = {r}.",
                ),
            ));
        }
        _ => {}
    }
}

fn series_cands(c: &ExpLog, out: &mut Vec<Cand>) {
    use ExpLog as E;
    let Some(right) = c.value() else { return };
    let r = qs(right);
    match c {
        E::Arith { a, d, n: k } | E::Written { a, d, l: k } => {
            let (cnt, l) = match c {
                E::Arith { .. } => (*k, a + (k - 1) * d),
                _ => ((k - a) / d + 1, *k),
            };
            let w = cnt * (a + l);
            out.push(Cand::int(
                "sum_not_halved",
                w,
                { let a17_0 = n(*a); let a17_1 = par(l); l5!("{cnt} × ({a17_0} + {a17_1}) = {w} counts every pair twice: divide by 2. S = {r}.", "{cnt} × ({a17_0} + {a17_1}) = {w} cuenta cada pareja dos veces: divide entre 2. S = {r}.", "{cnt} × ({a17_0} + {a17_1}) = {w} kalkuluak bikote bakoitza bi aldiz zenbatzen du: zatitu 2z. S = {r}.", "{cnt} × ({a17_0} + {a17_1}) = {w} compta cada parella dues vegades: divideix entre 2. S = {r}.", "{cnt} × ({a17_0} + {a17_1}) = {w} conta cada parella dúas veces: divide entre 2. S = {r}.") },
            ));
            if let E::Arith { .. } = c {
                nth(l, &r, out);
            } else if ((cnt - 1) * (a + l)) % 2 == 0 {
                let w = (cnt - 1) * (a + l) / 2;
                out.push(Cand::int(
                    "terms_miscounted",
                    w,
                    { let a18_0 = cnt - 1; l5!("Count the terms: ({l} − {a}) ÷ {d} = {a18_0} steps, so there are {cnt} terms, one more than the steps. S = {cnt} × ({a} + {l}) ÷ 2 = {r}.", "Cuenta los términos: ({l} − {a}) ÷ {d} = {a18_0} saltos, así que hay {cnt} términos, uno más que saltos. S = {cnt} × ({a} + {l}) ÷ 2 = {r}.", "Zenbatu gaiak: ({l} − {a}) ÷ {d} = {a18_0} jauzi; beraz, {cnt} gai daude, jauziak baino bat gehiago. S = {cnt} × ({a} + {l}) ÷ 2 = {r}.", "Compta els termes: ({l} − {a}) ÷ {d} = {a18_0} salts, així que hi ha {cnt} termes, un més que salts. S = {cnt} × ({a} + {l}) ÷ 2 = {r}.", "Conta os termos: ({l} − {a}) ÷ {d} = {a18_0} saltos, así que hai {cnt} termos, un máis ca saltos. S = {cnt} × ({a} + {l}) ÷ 2 = {r}.") },
                ));
            }
        }
        E::Geo { a, r: k, n: m } => {
            let Some(p) = k.checked_pow(*m as u32 - 1) else {
                return;
            };
            nth(a * p, &r, out);
        }
        E::Infinite { a, r: ratio } => {
            let Some(w) = add(qi(1), *ratio).and_then(|d| div(qi(*a), d)) else {
                return;
            };
            let rr = par_q(*ratio);
            out.push(Cand::num(
                "infinite_sum_plus_r",
                w,
                l5!(
                    "The sum to infinity is a ÷ (1 − r), with a minus: {a} ÷ (1 − {rr}) = {r}.",
                    "La suma infinita es a ÷ (1 − r), con un menos: {a} ÷ (1 − {rr}) = {r}.",
                    "Batura infinitua a ÷ (1 − r) da, minus batekin: {a} ÷ (1 − {rr}) = {r}.",
                    "La suma infinita és a ÷ (1 − r), amb un menys: {a} ÷ (1 − {rr}) = {r}.",
                    "A suma infinita é a ÷ (1 − r), cun menos: {a} ÷ (1 − {rr}) = {r}.",
                ),
            ));
        }
        _ => {}
    }
}

fn nth(l: i64, r: &str, out: &mut Vec<Cand>) {
    let ls = n(l);
    out.push(Cand::int(
        "nth_term_as_sum",
        l,
        l5!(
            "{ls} is the last term, not the sum: add up all the terms. S = {r}.",
            "{ls} es el último término, no la suma: suma todos los términos. S = {r}.",
            "{ls} azken gaia da, ez batura: batu gai guztiak. S = {r}.",
            "{ls} és l’últim terme, no la suma: suma tots els termes. S = {r}.",
            "{ls} é o último termo, non a suma: suma todos os termos. S = {r}.",
        ),
    ));
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::ExpLog(c) = p else {
        return;
    };
    exp_cands(c, out);
    log_cands(c, out);
    eq_cands(c, out);
    growth_cands(c, out);
    series_cands(c, out);
}
