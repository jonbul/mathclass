//! World 14 — exponentials, logarithms & series (cycle 28, docs/API.md "World 14 notation"):
//! `powers_exponent_rules`, `log_basics`, `exponential_equations`, `growth_decay` and
//! `series_sums`. Every answer is exact (whole numbers or fractions) except the hardest
//! `growth_decay` amounts, rounded to 1 decimal place (tolerance 0.05).

use super::{
    choice_q, frac_reduced, int, par, pct, ranked_choices, tier, tr, typed, wants_choice, Input,
    Question, MINUS,
};
use crate::figure::{Figure, GraphCurve, GraphPoint};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

type R2 = (i64, i64);

// ------------------------------------------------------------------ shared helpers

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}

/// n/d in lowest terms with a positive denominator.
pub(crate) fn red(n: i64, d: i64) -> R2 {
    let g = gcd(n as i128, d as i128) as i64;
    if d < 0 {
        (-n / g, -d / g)
    } else {
        (n / g, d / g)
    }
}

/// A whole number or fraction for display, U+2212 minus (`−3/2`, `5`).
pub(crate) fn fr(n: i64, d: i64) -> String {
    frac_reduced(n, d).replace('-', MINUS)
}

/// `₂`, `₁₀`: the base of a logarithm as Unicode subscript digits.
pub(crate) fn sub(n: i64) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or('?'))
        .collect()
}

/// `log₂ 8`, `log₂ (1/8)`, `log₂ x`.
pub(crate) fn log(b: i64, arg: &str) -> String {
    format!("log{} {arg}", sub(b))
}

/// A logarithm's argument: a whole number bare, a fraction in brackets.
fn arg(n: i64, d: i64) -> String {
    let (n, d) = red(n, d);
    if d == 1 {
        int(n)
    } else {
        format!("({n}/{d})")
    }
}

/// An exponent after `^`: whole ≥ 0 bare, negative or fractional in brackets.
pub(crate) fn ex(n: i64, d: i64) -> String {
    let (n, d) = red(n, d);
    if d == 1 && n >= 0 {
        n.to_string()
    } else {
        format!("({})", fr(n, d))
    }
}

/// A base before `^`: whole ≥ 0 bare, a fraction or negative number in brackets.
fn bs(n: i64, d: i64) -> String {
    let (n, d) = red(n, d);
    if d == 1 && n >= 0 {
        n.to_string()
    } else {
        format!("({})", fr(n, d))
    }
}

fn ipow(b: i64, e: u32) -> i64 {
    b.pow(e)
}

/// (n/d)^e for a whole e (negative turns the fraction over).
fn rpow((n, d): R2, e: i64) -> R2 {
    let (n, d) = if e < 0 { (d, n) } else { (n, d) };
    let k = e.unsigned_abs() as u32;
    red(n.pow(k), d.pow(k))
}

fn l5(en: String, es: String, eu: String, ca: String, gl: String) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

/// A number question: typed (`input`) or a choice among `cands` (typical mistakes first).
#[allow(clippy::too_many_arguments)]
fn num_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    input: Input,
    prompt: L10n,
    expr: String,
    (n, d): R2,
    cands: Vec<R2>,
    expl: L10n,
) -> Question {
    let (n, d) = red(n, d);
    if choice {
        let mut c: Vec<String> = cands
            .into_iter()
            .filter(|(_, b)| *b != 0)
            .map(|(a, b)| fr(a, b))
            .collect();
        c.extend([(n + d, d), (n - d, d), (n + 2 * d, d)].map(|(a, b)| fr(a, b)));
        let a = fr(n, d);
        choice_q(prompt, expr, ranked_choices(rng, &a, c), a, Some(expl))
    } else {
        typed(input, prompt, expr, frac_reduced(n, d), Some(expl))
    }
}

fn value_prompt() -> L10n {
    tr(
        "Work out the value.",
        "Calcula el valor.",
        "Kalkulatu balioa.",
        "Troba el valor.",
        "Calcula o valor.",
    )
}

// ------------------------------------------------------------------ powers_exponent_rules

const BASES: [&str; 6] = ["2", "3", "5", "7", "10", "a"];

fn exponent_prompt() -> L10n {
    tr(
        "Write the result as a single power: what is the missing exponent?",
        "Escribe el resultado como una sola potencia: ¿cuál es el exponente que falta?",
        "Idatzi emaitza berretura bakar gisa: zein da falta den berretzailea?",
        "Escriu el resultat com una sola potència: quin és l’exponent que falta?",
        "Escribe o resultado como unha soa potencia: cal é o expoñente que falta?",
    )
}

fn nz<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    loop {
        let v = rng.gen_range(lo..=hi);
        if v != 0 {
            return v;
        }
    }
}

/// `2^3 × 2^4 = 2^?`, `5^8 ÷ 5^2 = 5^?`, `(3^2)^3 = 3^?` and, at the hardest level,
/// `(a^2)^3 × a^(−4) = a^?`.
fn exponent_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let b = *BASES.choose(rng).unwrap();
    let e = |k: i64| ex(k, 1);
    let (expr, ans, expl, cands) = if t == 2 {
        // (2^2)^2: adding and multiplying the exponents agree, so it is skipped.
        let (m, n) = *[(2, 3), (3, 2), (3, 3), (4, 2), (4, 3)]
            .choose(rng)
            .unwrap();
        let k = loop {
            let k = nz(rng, -7, 5);
            if m * n + k != 0 && m + n + k != m * n + k && m * n * k != m * n + k {
                break k;
            }
        };
        let ans = m * n + k;
        (
            format!("({b}^{m})^{n} × {b}^{} = {b}^?", e(k)),
            ans,
            format!(
                "({b}^{m})^{n} × {b}^{} = {b}^({m} × {n}) × {b}^{} = {b}^({} + {}) = {b}^{}",
                e(k),
                e(k),
                m * n,
                par(k),
                e(ans)
            ),
            vec![m + n + k, m * n * k, m * n - k],
        )
    } else {
        let form = rng.gen_range(0..3);
        let (m, n) = if t == 0 {
            match form {
                // a quotient whose exponents also divide (5^8 ÷ 5^2 → 5^4 is the mistake)
                1 if rng.gen_bool(0.5) => {
                    let n = rng.gen_range(2..=3);
                    (n * rng.gen_range(3..=4), n)
                }
                1 => {
                    let n = rng.gen_range(2..=5);
                    (n + rng.gen_range(1..=5), n)
                }
                _ => (rng.gen_range(2..=6), rng.gen_range(2..=6)),
            }
        } else {
            loop {
                let (m, n) = (nz(rng, -6, 6), nz(rng, -6, 6));
                if (m < 0 || n < 0) && m != n {
                    break (m, n);
                }
            }
        };
        match form {
            0 => (
                format!("{b}^{} × {b}^{} = {b}^?", e(m), e(n)),
                m + n,
                format!(
                    "{b}^{} × {b}^{} = {b}^({} + {}) = {b}^{}",
                    e(m),
                    e(n),
                    int(m),
                    par(n),
                    e(m + n)
                ),
                vec![m * n, m - n, m + n + 1],
            ),
            1 => {
                let mut c = vec![];
                if n != 0 && m % n == 0 && m / n != m - n {
                    c.push(m / n);
                }
                c.extend([m + n, n - m]);
                (
                    format!("{b}^{} ÷ {b}^{} = {b}^?", e(m), e(n)),
                    m - n,
                    format!(
                        "{b}^{} ÷ {b}^{} = {b}^({} − {}) = {b}^{}",
                        e(m),
                        e(n),
                        int(m),
                        par(n),
                        e(m - n)
                    ),
                    c,
                )
            }
            _ => (
                format!("({b}^{})^{} = {b}^?", e(m), e(n.abs())),
                m * n.abs(),
                format!(
                    "({b}^{})^{} = {b}^({} × {}) = {b}^{}",
                    e(m),
                    e(n.abs()),
                    int(m),
                    n.abs(),
                    e(m * n.abs())
                ),
                vec![m + n.abs(), m * n.abs() + 1, -m * n.abs()],
            ),
        }
    };
    let cands = cands.into_iter().map(|c| (c, 1)).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        exponent_prompt(),
        expr,
        (ans, 1),
        cands,
        L10n::same(expl),
    )
}

/// A whole r^q ≤ `max` for the fractional exponents (27 = 3^3, 16 = 2^4).
fn perfect_power<R: Rng + ?Sized>(rng: &mut R) -> (i64, i64) {
    *[
        (2, 2),
        (3, 2),
        (4, 2),
        (5, 2),
        (6, 2),
        (2, 3),
        (3, 3),
        (4, 3),
        (5, 3),
        (2, 4),
        (3, 4),
        (2, 5),
    ]
    .choose(rng)
    .unwrap()
}

/// `2^(−3) = ?`, `(2/3)^(−2) = ?` (middle level), `27^(2/3) = ?` (hardest).
fn power_value_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    if t < 2 {
        let fraction_base = rng.gen_bool(0.4);
        let (base, n) = if fraction_base {
            let b = *[(1, 2), (2, 3), (3, 4), (2, 5), (1, 3), (3, 2)]
                .choose(rng)
                .unwrap();
            let n = if b.0 + b.1 <= 4 {
                rng.gen_range(1..=3)
            } else {
                rng.gen_range(1..=2)
            };
            (b, n)
        } else {
            let b = *[2, 3, 4, 5, 10].choose(rng).unwrap();
            let max = if b <= 3 { 4 } else { 3 };
            ((b, 1), rng.gen_range(1..=max))
        };
        let ans = rpow(base, -n);
        let up = rpow(base, n);
        let b = bs(base.0, base.1);
        let expl = if base.1 == 1 {
            format!(
                "{b}^({MINUS}{n}) = 1 ÷ {b}^{n} = 1 ÷ {} = {}",
                fr(up.0, up.1),
                fr(ans.0, ans.1)
            )
        } else {
            let flip = bs(base.1, base.0);
            if n == 1 {
                format!("{b}^({MINUS}1) = {flip}^1 = {}", fr(ans.0, ans.1))
            } else {
                format!("{b}^({MINUS}{n}) = {flip}^{n} = {}", fr(ans.0, ans.1))
            }
        };
        let cands = vec![(-up.0, up.1), up, (-base.0 * n, base.1), (-ans.0, ans.1)];
        return num_q(
            rng,
            choice,
            Input::Fraction,
            value_prompt(),
            format!("{b}^({MINUS}{n}) = ?"),
            ans,
            cands,
            L10n::same(expl),
        );
    }
    let (r, q) = perfect_power(rng);
    let big = ipow(r, q as u32);
    let p = loop {
        let p: i64 = *[1, 1, 2, -1, -2, 3].choose(rng).unwrap();
        // whole results stay small
        if r.pow(p.unsigned_abs() as u32) <= 125 && (p.abs() == 1 || q > 1) {
            break p;
        }
    };
    let ans = rpow((r, 1), p);
    let (pn, pd) = red(p, q);
    let shown = if ans.1 == 1 {
        fr(ans.0, ans.1)
    } else {
        format!("1 ÷ {r}^{} = {}", p.abs(), fr(ans.0, ans.1))
    };
    let expl = format!(
        "{big}^{} = ({r}^{q})^{} = {r}^{} = {shown}",
        ex(pn, pd),
        ex(pn, pd),
        ex(p, 1)
    );
    let up = rpow((r, 1), p.abs());
    let cands = vec![(big * p, q), (-up.0, up.1), up, (big, q * p.abs())];
    num_q(
        rng,
        choice,
        Input::Fraction,
        value_prompt(),
        format!("{big}^{} = ?", ex(pn, pd)),
        ans,
        cands,
        L10n::same(expl),
    )
}

/// `powers_exponent_rules`: the laws of exponents, negative and fractional exponents.
pub(super) fn powers_exponent_rules<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..2)) {
        (0, _) => exponent_q(rng, 0, choice),
        (_, 0) => exponent_q(rng, t, choice),
        _ => power_value_q(rng, t, choice),
    }
}

// ------------------------------------------------------------------ log_basics

fn log_prompt() -> L10n {
    tr(
        "Work out the logarithm.",
        "Calcula el logaritmo.",
        "Kalkulatu logaritmoa.",
        "Calcula el logaritme.",
        "Calcula o logaritmo.",
    )
}

fn rule_prompt() -> L10n {
    tr(
        "Use the rules of logarithms: what is the missing number?",
        "Usa las reglas de los logaritmos: ¿cuál es el número que falta?",
        "Erabili logaritmoen arauak: zein da falta den zenbakia?",
        "Fes servir les regles dels logaritmes: quin és el nombre que falta?",
        "Usa as regras dos logaritmos: cal é o número que falta?",
    )
}

/// Whether `x` is a whole power of `b` (b ≥ 2, x ≥ 1).
fn is_power_of(b: i64, x: i64) -> bool {
    let mut v = 1;
    while v < x {
        v *= b;
    }
    v == x
}

/// `log₂ 8 = ?` (easiest), `log₂ (1/8) = ?`, `log₉ 3 = ?`, `log₃ (9^4) = ?`.
fn log_value_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let form = if t == 0 { 0 } else { rng.gen_range(1..4) };
    let (expr, ans, expl, cands): (String, R2, String, Vec<R2>) = match form {
        0 => {
            let b = *[2, 3, 4, 5, 10].choose(rng).unwrap();
            let max = match b {
                2 => 5,
                3 => 5,
                4 => 4,
                _ => 3,
            };
            let k = if rng.gen_bool(0.15) {
                rng.gen_range(0..=1)
            } else {
                rng.gen_range(2..=max)
            };
            let x = ipow(b, k as u32);
            let mut c = vec![];
            if x % b == 0 {
                c.push((x / b, 1));
            }
            if k >= 2 {
                c.push((1, k));
            }
            c.push((k + 1, 1));
            (
                format!("{} = ?", log(b, &int(x))),
                (k, 1),
                format!("{b}^{k} = {x} → {} = {k}", log(b, &int(x))),
                c,
            )
        }
        1 => {
            let b = *[2, 3, 4, 5, 10].choose(rng).unwrap();
            let k = rng.gen_range(1..=if b <= 3 { 4 } else { 2 });
            let x = ipow(b, k as u32);
            let a = arg(1, x);
            (
                format!("{} = ?", log(b, &a)),
                (-k, 1),
                format!("1/{x} = {b}^({MINUS}{k}) → {} = {MINUS}{k}", log(b, &a)),
                vec![(k, 1), (-1, k), (1, k)],
            )
        }
        2 => {
            let (r, q) = *[
                (2, 2),
                (3, 2),
                (4, 2),
                (5, 2),
                (2, 3),
                (3, 3),
                (2, 4),
                (10, 2),
            ]
            .choose(rng)
            .unwrap();
            let b = ipow(r, q as u32);
            (
                format!("{} = ?", log(b, &int(r))),
                (1, q),
                format!("{b}^(1/{q}) = {r} → {} = 1/{q}", log(b, &int(r))),
                vec![(q, 1), (r, b), (-1, q)],
            )
        }
        _ => {
            let b = *[2, 3].choose(rng).unwrap();
            let j = rng.gen_range(1..=if b == 2 { 3 } else { 2 });
            let c = ipow(b, j as u32);
            let n = rng.gen_range(2..=5);
            let a = format!("({c}^{n})");
            let l = log(b, &a);
            (
                format!("{l} = ?"),
                (j * n, 1),
                format!("{l} = {n} × {} = {n} × {j} = {}", log(b, &int(c)), j * n),
                vec![(j, 1), (j + n, 1), (n, 1)],
            )
        }
    };
    num_q(
        rng,
        choice,
        Input::Fraction,
        log_prompt(),
        expr,
        ans,
        cands,
        L10n::same(expl),
    )
}

/// `log₂ 4 + log₂ 8 = log₂ ?` and `log₂ 40 − log₂ 5 = log₂ ?`.
fn log_rule_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let b = *[2, 3, 5, 10].choose(rng).unwrap();
    let (x, y) = (rng.gen_range(2..=12), rng.gen_range(2..=12));
    let (expr, ans, expl, cands) = if rng.gen_bool(0.5) {
        let p = x * y;
        (
            format!(
                "{} + {} = {}",
                log(b, &int(x)),
                log(b, &int(y)),
                log(b, "?")
            ),
            p,
            format!(
                "{} + {} = {} = {}",
                log(b, &int(x)),
                log(b, &int(y)),
                log(b, &format!("({x} × {y})")),
                log(b, &int(p))
            ),
            vec![x + y, p + 1, x * y * 2],
        )
    } else {
        let big = x * y;
        (
            format!(
                "{} − {} = {}",
                log(b, &int(big)),
                log(b, &int(y)),
                log(b, "?")
            ),
            x,
            format!(
                "{} − {} = {} = {}",
                log(b, &int(big)),
                log(b, &int(y)),
                log(b, &format!("({big} ÷ {y})")),
                log(b, &int(x))
            ),
            vec![big - y, x + 1, big + y],
        )
    };
    let cands = cands.into_iter().map(|c| (c, 1)).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        rule_prompt(),
        expr,
        (ans, 1),
        cands,
        L10n::same(expl),
    )
}

/// The factor pairs x·y = b^k with neither a power of b (so the rule is needed).
fn split_power<R: Rng + ?Sized>(rng: &mut R) -> (i64, i64, i64, i64) {
    loop {
        let b = *[2, 3, 6, 10, 12].choose(rng).unwrap();
        let k = rng.gen_range(2..=3);
        let p = ipow(b, k as u32);
        if p > 2000 {
            continue;
        }
        let pairs: Vec<(i64, i64)> = (2..p)
            .filter(|x| p % x == 0 && *x * *x < p)
            .map(|x| (x, p / x))
            .filter(|(x, y)| !is_power_of(b, *x) && !is_power_of(b, *y))
            .collect();
        if let Some(&(x, y)) = pairs.choose(rng) {
            return (b, k, x, y);
        }
    }
}

/// Hardest level: `log₆ 4 + log₆ 9 = ?`, `log₂ 40 − log₂ 5 = ?`, `log₈ 32 = ?`.
fn log_hard_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (expr, ans, expl, cands): (String, R2, String, Vec<R2>) = match rng.gen_range(0..3) {
        0 => {
            let (b, k, x, y) = split_power(rng);
            let p = x * y;
            (
                format!("{} + {} = ?", log(b, &int(x)), log(b, &int(y))),
                (k, 1),
                format!(
                    "{} + {} = {} = {} = {k}",
                    log(b, &int(x)),
                    log(b, &int(y)),
                    log(b, &format!("({x} × {y})")),
                    log(b, &int(p))
                ),
                vec![(k + 1, 1), (2 * k, 1), (1, k)],
            )
        }
        1 => {
            let b = *[2, 3, 5].choose(rng).unwrap();
            let k = rng.gen_range(1..=3);
            let y = loop {
                let y = rng.gen_range(3..=9);
                if !is_power_of(b, y) {
                    break y;
                }
            };
            let big = y * ipow(b, k as u32);
            (
                format!("{} − {} = ?", log(b, &int(big)), log(b, &int(y))),
                (k, 1),
                format!(
                    "{} − {} = {} = {} = {k}",
                    log(b, &int(big)),
                    log(b, &int(y)),
                    log(b, &format!("({big} ÷ {y})")),
                    log(b, &int(big / y))
                ),
                vec![(k + 1, 1), (k - 1, 1), (1, k)],
            )
        }
        _ => {
            let (g, i, j) = loop {
                let g = *[2, 3].choose(rng).unwrap();
                let i = rng.gen_range(2..=4);
                let j = rng.gen_range(1..=6);
                let ok = ipow(g, i as u32) <= 81 && ipow(g, j as u32) <= 243 && j % i != 0;
                if ok {
                    break (g, i, j);
                }
            };
            let (b, x) = (ipow(g, i as u32), ipow(g, j as u32));
            let mut c = vec![(i, j)];
            if x % b == 0 {
                c.push((x / b, 1));
            }
            c.push((j - i, 1));
            (
                format!("{} = ?", log(b, &int(x))),
                (j, i),
                format!(
                    "{} = {} ÷ {} = {j} ÷ {i} = {}",
                    log(b, &int(x)),
                    log(g, &int(x)),
                    log(g, &int(b)),
                    fr(j, i)
                ),
                c,
            )
        }
    };
    num_q(
        rng,
        choice,
        Input::Fraction,
        log_prompt(),
        expr,
        ans,
        cands,
        L10n::same(expl),
    )
}

/// The change-of-base choice: `log₂ 7 = ?` → `ln 7 ÷ ln 2`.
fn change_base_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (b, c) = loop {
        let b = *[2, 3, 5, 10].choose(rng).unwrap();
        let c = rng.gen_range(3..=30);
        if c != b && !is_power_of(b, c) {
            break (b, c);
        }
    };
    let l = log(b, &int(c));
    let ans = format!("ln {c} ÷ ln {b}");
    let mut choices = vec![
        ans.clone(),
        format!("ln {b} ÷ ln {c}"),
        format!("ln {c} − ln {b}"),
        format!("{c} ÷ {b}"),
    ];
    choices.shuffle(rng);
    let prompt = l5(
        format!("Which expression is equal to {l}?"),
        format!("¿Qué expresión es igual a {l}?"),
        format!("Zein adierazpen da {l}-(r)en berdina?"),
        format!("Quina expressió és igual a {l}?"),
        format!("Que expresión é igual a {l}?"),
    );
    let expl = L10n::same(format!(
        "{l} = {} ÷ {} = {ans}",
        log(10, &int(c)),
        log(10, &int(b))
    ));
    let expl = super::join(
        &tr(
            "Change of base: divide the logarithms of the number and of the base, in any one base:",
            "Cambio de base: divide los logaritmos del número y de la base, en una misma base cualquiera:",
            "Oinarri-aldaketa: zatitu zenbakiaren eta oinarriaren logaritmoak, edozein oinarri berean:",
            "Canvi de base: divideix els logaritmes del nombre i de la base, en una mateixa base qualsevol:",
            "Cambio de base: divide os logaritmos do número e da base, nunha mesma base calquera:",
        ),
        " ",
        &expl,
    );
    choice_q(prompt, format!("{l} = ?"), choices, ans, Some(expl))
}

/// `log_basics`: logarithms of exact powers and the rules of logarithms.
pub(super) fn log_basics<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, _) => log_value_q(rng, 0, choice),
        (1, 0) => log_rule_q(rng, choice),
        (1, _) => log_value_q(rng, 1, choice),
        (_, 0) if choice => change_base_q(rng),
        (_, 1) => log_rule_q(rng, choice),
        _ => log_hard_q(rng, choice),
    }
}

// ------------------------------------------------------------------ exponential_equations

fn solve_prompt() -> L10n {
    tr(
        "Solve the equation for x.",
        "Resuelve la ecuación y halla x.",
        "Ebatzi ekuazioa eta aurkitu x.",
        "Resol l’equació i troba x.",
        "Resolve a ecuación e acha x.",
    )
}

/// `x + 1`, `x − 2`.
fn x_shift(s: i64) -> String {
    if s >= 0 {
        format!("x + {s}")
    } else {
        format!("x − {}", -s)
    }
}

/// `3x`, `x`, `−x`, `2x + 2`, `x − 3` (U+2212 minus).
fn lin(k: i64, c: i64) -> String {
    let lead = match k {
        1 => "x".to_string(),
        -1 => format!("{MINUS}x"),
        _ => format!("{}x", int(k)),
    };
    match c {
        0 => lead,
        c if c > 0 => format!("{lead} + {c}"),
        c => format!("{lead} − {}", -c),
    }
}

/// `2^x = 32 → x = ?`.
fn simple_eq_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let b = *[2, 3, 4, 5, 10].choose(rng).unwrap();
    let max = match b {
        2 => 6,
        3 => 5,
        4 => 4,
        _ => 3,
    };
    let x = rng.gen_range(1..=max);
    let c = ipow(b, x as u32);
    let mut cands = vec![];
    if c % b == 0 {
        cands.push((c / b, 1));
    }
    cands.push((x + 1, 1));
    num_q(
        rng,
        choice,
        Input::Fraction,
        solve_prompt(),
        format!("{b}^x = {c} → x = ?"),
        (x, 1),
        cands,
        L10n::same(format!("{c} = {b}^{x} → x = {x}")),
    )
}

/// `4^x = 8 → x = ?`, `9^x = 1/27 → x = ?` (rewrite with the same base).
fn same_base_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (g, i, j) = loop {
        let g = *[2, 3].choose(rng).unwrap();
        let i = rng.gen_range(2..=3);
        let j = nz(rng, -5, 6);
        if ipow(g, i as u32) <= 27 && ipow(g, j.unsigned_abs() as u32) <= 243 && j != i {
            break (g, i, j);
        }
    };
    let b = ipow(g, i as u32);
    let cv = rpow((g, 1), j);
    let c = fr(cv.0, cv.1);
    let ans = red(j, i);
    let expl = format!(
        "{b}^x = {c} → {g}^({i}x) = {g}^{} → {i}x = {} → x = {}",
        ex(j, 1),
        int(j),
        fr(ans.0, ans.1)
    );
    let mut cands = vec![(j, 1)];
    if cv.1 == 1 && cv.0 % b == 0 {
        cands.push((cv.0 / b, 1));
    }
    cands.push((i, j));
    num_q(
        rng,
        choice,
        Input::Fraction,
        solve_prompt(),
        format!("{b}^x = {c} → x = ?"),
        ans,
        cands,
        L10n::same(expl),
    )
}

/// `2^(x + 1) = 16 → x = ?`.
fn shift_eq_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let b = *[2, 3, 5].choose(rng).unwrap();
    let k = rng.gen_range(1..=if b == 2 { 6 } else { 4 });
    let s = nz(rng, -3, 3);
    let c = ipow(b, k as u32);
    let x = k - s;
    let expl = format!(
        "{c} = {b}^{k} → {} = {k} → x = {k} − {} = {}",
        x_shift(s),
        par(s),
        int(x)
    );
    num_q(
        rng,
        choice,
        Input::Fraction,
        solve_prompt(),
        format!("{b}^({}) = {c} → x = ?", x_shift(s)),
        (x, 1),
        vec![(k + s, 1), (k, 1), (x + 1, 1)],
        L10n::same(expl),
    )
}

/// `log₂ x = 5 → x = ?`, `log₃ x = −2 → x = ?` and (hardest) `log₂ (x − 1) = 3 → x = ?`.
fn log_eq_q<R: Rng + ?Sized>(rng: &mut R, shifted: bool, choice: bool) -> Question {
    let b = *[2, 3, 4, 5, 10].choose(rng).unwrap();
    let max = match b {
        2 => 6,
        3 => 4,
        _ => 3,
    };
    let k = if shifted {
        rng.gen_range(1..=max)
    } else if rng.gen_bool(0.3) {
        -rng.gen_range(1..=2)
    } else {
        rng.gen_range(1..=max)
    };
    let p = rpow((b, 1), k);
    let s = if shifted { nz(rng, -5, 5) } else { 0 };
    let ans = red(p.0 - s * p.1, p.1);
    let lhs = if shifted {
        log(b, &format!("({})", x_shift(s)))
    } else {
        log(b, "x")
    };
    let value = if p.1 == 1 {
        int(p.0)
    } else {
        format!("1 ÷ {b}^{} = {}", -k, fr(p.0, p.1))
    };
    let expl = if shifted {
        format!(
            "{lhs} = {k} → {} = {b}^{k} = {} → x = {} − {} = {}",
            x_shift(s),
            int(p.0),
            int(p.0),
            par(s),
            fr(ans.0, ans.1)
        )
    } else {
        format!("{lhs} = {} → x = {b}^{} = {value}", int(k), ex(k, 1))
    };
    let mut cands = vec![(b * k - s, 1)];
    if shifted {
        cands.push((p.0 + s, 1));
    } else {
        cands.push((k * k, 1));
        cands.push((-p.0, p.1));
    }
    num_q(
        rng,
        choice,
        Input::Fraction,
        solve_prompt(),
        format!("{lhs} = {} → x = ?", int(k)),
        ans,
        cands,
        L10n::same(expl),
    )
}

/// `8^x = 4^(x + 1) → x = ?`.
fn both_sides_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (g, i, j, s) = loop {
        let g = *[2, 3].choose(rng).unwrap();
        let i = rng.gen_range(1..=4);
        let j = rng.gen_range(1..=4);
        let s = nz(rng, -3, 3);
        if i != j && ipow(g, i as u32) <= 81 && ipow(g, j as u32) <= 81 && (i > 1 || j > 1) {
            break (g, i, j, s);
        }
    };
    let (b1, b2) = (ipow(g, i as u32), ipow(g, j as u32));
    let ans = red(j * s, i - j);
    let left = if i == 1 {
        format!("{g}^x")
    } else {
        format!("{g}^({}x)", i)
    };
    let expl = format!(
        "{b1}^x = {b2}^({}) → {left} = {g}^({}) → {} = {} → ({} − {})x = {} → x = {} ÷ {} = {}",
        x_shift(s),
        lin(j, j * s),
        lin(i, 0),
        lin(j, j * s),
        i,
        j,
        int(j * s),
        int(j * s),
        par(i - j),
        fr(ans.0, ans.1)
    );
    let lhs = if i == 1 {
        format!("{g}^x")
    } else {
        format!("{b1}^x")
    };
    num_q(
        rng,
        choice,
        Input::Fraction,
        solve_prompt(),
        format!("{lhs} = {b2}^({}) → x = ?", x_shift(s)),
        ans,
        vec![red(s, i - j), red(-j * s, i - j), red(j * s, i + j)],
        L10n::same(expl),
    )
}

/// The exact-value choice: `3^x = 7 → x = ?` → `log₃ 7`.
fn log_choice_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (b, c) = loop {
        let b = *[2, 3, 5].choose(rng).unwrap();
        let c = rng.gen_range(5..=20);
        if !is_power_of(b, c) && c - b >= 2 && c % b != 0 {
            break (b, c);
        }
    };
    let ans = log(b, &int(c));
    let mut choices = vec![
        ans.clone(),
        log(c, &int(b)),
        format!("{c}/{b}"),
        log(b, &int(c - b)),
    ];
    choices.shuffle(rng);
    let prompt = tr(
        "Solve the equation. Which is the exact value of x?",
        "Resuelve la ecuación. ¿Cuál es el valor exacto de x?",
        "Ebatzi ekuazioa. Zein da x-ren balio zehatza?",
        "Resol l’equació. Quin és el valor exacte de x?",
        "Resolve a ecuación. Cal é o valor exacto de x?",
    );
    let expl = L10n::same(format!("{b}^x = {c} → x = {ans}"));
    choice_q(
        prompt,
        format!("{b}^x = {c} → x = ?"),
        choices,
        ans,
        Some(expl),
    )
}

/// `exponential_equations`: unknown exponents and simple logarithm equations.
pub(super) fn exponential_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..4)) {
        (0, 0) => log_eq_q(rng, false, choice),
        (0, _) => simple_eq_q(rng, choice),
        (1, 0 | 1) => same_base_q(rng, choice),
        (1, 2) => shift_eq_q(rng, choice),
        (1, _) => log_eq_q(rng, false, choice),
        (_, 0) if choice => log_choice_q(rng),
        (_, 0 | 1) => both_sides_q(rng, choice),
        (_, 2) => log_eq_q(rng, true, choice),
        _ => same_base_q(rng, choice),
    }
}

// ------------------------------------------------------------------ growth_decay

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ctx {
    Bacteria,
    Substance,
    Savings,
    Car,
    Algae,
    Medicine,
}

impl Ctx {
    fn letter(self) -> &'static str {
        match self {
            Ctx::Bacteria => "N",
            Ctx::Substance | Ctx::Medicine => "m",
            Ctx::Savings | Ctx::Algae => "A",
            Ctx::Car => "V",
        }
    }

    /// The story: start amount `a`, percentage `p` (or the factor 2/3 for bacteria).
    fn story(self, a: i64, f: R2) -> L10n {
        let p = (f.0 - f.1).abs() * 100 / f.1;
        let pc = pct(p);
        match self {
            Ctx::Bacteria if f == (3, 1) => l5(
                format!("A colony of {a} bacteria triples every hour."),
                format!("Una colonia de {a} bacterias se triplica cada hora."),
                format!("{a} bakterioko kolonia bat ordu bakoitzean hirukoizten da."),
                format!("Una colònia de {a} bacteris es triplica cada hora."),
                format!("Unha colonia de {a} bacterias triplícase cada hora."),
            ),
            Ctx::Bacteria => l5(
                format!("A colony of {a} bacteria doubles every hour."),
                format!("Una colonia de {a} bacterias se duplica cada hora."),
                format!("{a} bakterioko kolonia bat ordu bakoitzean bikoizten da."),
                format!("Una colònia de {a} bacteris es duplica cada hora."),
                format!("Unha colonia de {a} bacterias duplícase cada hora."),
            ),
            Ctx::Substance => l5(
                format!("A sample of {a} g of a radioactive substance halves every day."),
                format!("Una muestra de {a} g de una sustancia radiactiva se reduce a la mitad cada día."),
                format!("Substantzia erradioaktibo baten {a} g-ko lagin bat egunero erdira jaisten da."),
                format!("Una mostra de {a} g d’una substància radioactiva es redueix a la meitat cada dia."),
                format!("Unha mostra de {a} g dunha substancia radioactiva redúcese á metade cada día."),
            ),
            Ctx::Savings => l5(
                format!("{a} € are saved in an account that pays {} interest each year (compound interest).", pc.en),
                format!("Se ahorran {a} € en una cuenta que paga un {} de interés cada año (interés compuesto).", pc.es),
                format!("{a} € aurrezten dira kontu batean; kontuak urtero {} ordaintzen du interesetan (interes konposatua).", pc.eu),
                format!("S’estalvien {a} € en un compte que paga un {} d’interès cada any (interès compost).", pc.ca),
                format!("Afórranse {a} € nunha conta que paga un {} de xuro cada ano (xuro composto).", pc.gl),
            ),
            Ctx::Car => l5(
                format!("A car is worth {a} €. Its value goes down by {} each year.", pc.en),
                format!("Un coche vale {a} €. Su valor baja un {} cada año.", pc.es),
                format!("Auto batek {a} € balio ditu. Bere balioa {} jaisten da urtero.", pc.eu),
                format!("Un cotxe val {a} €. El seu valor baixa un {} cada any.", pc.ca),
                format!("Un coche vale {a} €. O seu valor baixa un {} cada ano.", pc.gl),
            ),
            Ctx::Algae => l5(
                format!("Algae cover {a} m² of a lake, and the area grows by {} each week.", pc.en),
                format!("Unas algas cubren {a} m² de un lago, y la superficie crece un {} cada semana.", pc.es),
                format!("Algek aintzira baten {a} m² estaltzen dituzte, eta azalera {} hazten da astero.", pc.eu),
                format!("Unes algues cobreixen {a} m² d’un llac, i la superfície creix un {} cada setmana.", pc.ca),
                format!("Unhas algas cobren {a} m² dun lago, e a superficie medra un {} cada semana.", pc.gl),
            ),
            Ctx::Medicine => l5(
                format!("A patient takes {a} mg of a medicine. The amount in the body goes down by {} each hour.", pc.en),
                format!("Un paciente toma {a} mg de un medicamento. La cantidad en el cuerpo baja un {} cada hora.", pc.es),
                format!("Gaixo batek botika baten {a} mg hartzen ditu. Gorputzeko kopurua {} jaisten da orduro.", pc.eu),
                format!("Un pacient pren {a} mg d’un medicament. La quantitat al cos baixa un {} cada hora.", pc.ca),
                format!("Un paciente toma {a} mg dun medicamento. A cantidade no corpo baixa un {} cada hora.", pc.gl),
            ),
        }
    }

    /// What `X(t)` means.
    fn def(self) -> L10n {
        match self {
            Ctx::Bacteria => tr(
                "N(t) is the number of bacteria after t hours.",
                "N(t) es el número de bacterias al cabo de t horas.",
                "N(t) t ordu igaro ondorengo bakterio kopurua da.",
                "N(t) és el nombre de bacteris al cap de t hores.",
                "N(t) é o número de bacterias ao cabo de t horas.",
            ),
            Ctx::Substance => tr(
                "m(t) is the mass in grams after t days.",
                "m(t) es la masa en gramos al cabo de t días.",
                "m(t) t egun igaro ondorengo masa da, gramotan.",
                "m(t) és la massa en grams al cap de t dies.",
                "m(t) é a masa en gramos ao cabo de t días.",
            ),
            Ctx::Savings => tr(
                "A(t) is the money in the account, in euros, after t years.",
                "A(t) es el dinero de la cuenta, en euros, al cabo de t años.",
                "A(t) t urte igaro ondoren kontuan dagoen dirua da, eurotan.",
                "A(t) són els diners del compte, en euros, al cap de t anys.",
                "A(t) é o diñeiro da conta, en euros, ao cabo de t anos.",
            ),
            Ctx::Car => tr(
                "V(t) is its value in euros after t years.",
                "V(t) es su valor en euros al cabo de t años.",
                "V(t) t urte igaro ondorengo balioa da, eurotan.",
                "V(t) és el seu valor en euros al cap de t anys.",
                "V(t) é o seu valor en euros ao cabo de t anos.",
            ),
            Ctx::Algae => tr(
                "A(t) is the area in m² after t weeks.",
                "A(t) es la superficie en m² al cabo de t semanas.",
                "A(t) t aste igaro ondorengo azalera da, m²-tan.",
                "A(t) és la superfície en m² al cap de t setmanes.",
                "A(t) é a superficie en m² ao cabo de t semanas.",
            ),
            Ctx::Medicine => tr(
                "m(t) is the amount in mg after t hours.",
                "m(t) es la cantidad en mg al cabo de t horas.",
                "m(t) t ordu igaro ondorengo kopurua da, mg-tan.",
                "m(t) és la quantitat en mg al cap de t hores.",
                "m(t) é a cantidade en mg ao cabo de t horas.",
            ),
        }
    }
}

/// The factor as written in the formula: `2`, `(1/2)`, `1.1`, `0.96`.
pub(crate) fn factor_text((n, d): R2) -> String {
    match d {
        1 => n.to_string(),
        2 if n == 1 => "(1/2)".into(),
        _ => super::decimal_str(n, d).unwrap_or_else(|| format!("({n}/{d})")),
    }
}

/// `N(t) = 300 × 2^t`.
fn formula(c: Ctx, a: i64, f: R2) -> String {
    format!("{}(t) = {a} × {}^t", c.letter(), factor_text(f))
}

/// a × f^t exactly.
fn amount(a: i64, f: R2, t: i64) -> (i128, i128) {
    let k = t as u32;
    let (n, d) = (a as i128 * (f.0 as i128).pow(k), (f.1 as i128).pow(k));
    let g = gcd(n, d);
    (n / g, d / g)
}

/// A whole or exact decimal amount for display.
fn amount_text((n, d): (i128, i128)) -> String {
    if d == 1 {
        n.to_string()
    } else {
        super::decimal_str(n as i64, d as i64).unwrap_or_else(|| format!("{n}/{d}"))
    }
}

/// A round step for an axis up to `max` (1, 2 or 5 × a power of 10, ≤ 10 steps).
fn axis(max: f64) -> (i64, i64) {
    let mut step = 1i64;
    loop {
        for m in [1, 2, 5] {
            let s = step * m;
            let top = ((max * 1.25) / s as f64).ceil() as i64 * s;
            if top / s <= 8 {
                return (top.max(s), s);
            }
        }
        step *= 10;
    }
}

/// A lesson figure: the full exponential curve y = a·f^x from x = 0 to `t_ask`, with the
/// window one period wider (a lesson asks nothing, so nothing is given away).
pub(crate) fn curve_graph(a: i64, f: R2, t_ask: i64) -> Figure {
    let fv = f.0 as f64 / f.1 as f64;
    let end = a as f64 * fv.powi(t_ask as i32);
    let (top, step) = axis((a as f64).max(end));
    let x_max = t_ask + 1;
    let mut pts = Vec::new();
    for k in 0..=(4 * x_max) {
        let x = k as f64 / 4.0;
        let y = a as f64 * fv.powf(x);
        if y > top as f64 {
            break;
        }
        pts.push([x, (y * 100.0).round() / 100.0]);
    }
    Figure::Graph {
        x_range: [0, x_max],
        y_range: [0, top],
        x_step: 1,
        y_step: step,
        poly: None,
        points: vec![GraphPoint {
            x: 0.0,
            y: a as f64,
            label: None,
        }],
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![GraphCurve { points: pts }],
        areas: vec![],
        borders: vec![],
    }
}

/// The figure of an exact-value question `a × f^k → ?`: the curve stops at `x = k − 1`, the
/// window ends there, and the y-axis neither ticks at nor tightly brackets the answer, so the
/// answer can never be read off the figure. Nothing but the start point is drawn when no
/// curve can be drawn before `k` (`k < 2`).
pub(crate) fn question_graph(a: i64, f: R2, k: i64) -> Figure {
    let fv = f.0 as f64 / f.1 as f64;
    let ans = a as f64 * fv.powi(k as i32);
    let x_max = (k - 1).max(1);
    let end = a as f64 * fv.powi((k - 1).max(0) as i32);
    let m = (a as f64).max(end);
    let mut best = None;
    let mut step = 1i64;
    'search: while step <= 1_000_000_000 {
        for extra in [0, 1, 2] {
            for mult in [1, 2, 5] {
                let s = step * mult;
                let top = ((m * 1.1) / s as f64).ceil() as i64 * s + extra * s;
                let t = top as f64;
                let tick = ans <= t && (ans / s as f64 - (ans / s as f64).round()).abs() < 1e-6;
                let near = ans >= t * 0.75 && ans <= t * 1.3;
                if (3..=8).contains(&(top / s)) && !tick && !near && s as f64 != ans {
                    best = Some((top, s));
                    break 'search;
                }
            }
        }
        step *= 10;
    }
    let (top, step) = best.unwrap_or_else(|| axis(m));
    let curves = if k >= 2 {
        let mut pts = Vec::new();
        for j in 0..=(4 * x_max) {
            let x = j as f64 / 4.0;
            pts.push([x, ((a as f64 * fv.powf(x)) * 100.0).round() / 100.0]);
        }
        vec![GraphCurve { points: pts }]
    } else {
        vec![]
    };
    Figure::Graph {
        x_range: [0, x_max],
        y_range: [0, top],
        x_step: 1,
        y_step: step,
        poly: None,
        points: vec![GraphPoint {
            x: 0.0,
            y: a as f64,
            label: None,
        }],
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves,
        areas: vec![],
        borders: vec![],
    }
}

fn find_prompt(c: Ctx, t: i64) -> L10n {
    let x = format!("{}({t})", c.letter());
    l5(
        format!("Find {x}."),
        format!("Halla {x}."),
        format!("Aurkitu {x}."),
        format!("Troba {x}."),
        format!("Acha {x}."),
    )
}

fn round_note() -> L10n {
    tr(
        " Round to 1 decimal place.",
        " Redondea a 1 decimal.",
        " Biribildu hamartar batera.",
        " Arrodoneix a 1 decimal.",
        " Arredonda a 1 decimal.",
    )
}

fn story_prompt(c: Ctx, a: i64, f: R2, ask: &L10n) -> L10n {
    let s = super::join(&c.story(a, f), " ", &c.def());
    super::join(&s, " ", ask)
}

/// Linear and simple-interest values (the typical mistakes), exact.
fn wrong_growth(a: i64, f: R2, t: i64) -> Vec<(i128, i128)> {
    let lin = (a as i128 * f.0 as i128 * t as i128, f.1 as i128);
    let simple = (
        a as i128 * (f.1 as i128 + t as i128 * (f.0 - f.1) as i128),
        f.1 as i128,
    );
    let short = amount(a, f, t - 1);
    let long = amount(a, f, t + 1);
    let mut v = vec![lin];
    if f.1 != 1 && f != (1, 2) {
        v.push(simple);
    }
    v.extend([short, long]);
    // A simple-interest decay can go below zero: an amount never does.
    v.retain(|(n, _)| *n > 0);
    v
}

/// The value at a time: exact (whole) or rounded to 1 decimal place.
fn growth_value_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (c, a, f, k) = match t {
        0 => loop {
            let (c, f) = *[
                (Ctx::Bacteria, (2, 1)),
                (Ctx::Bacteria, (3, 1)),
                (Ctx::Substance, (1, 2)),
            ]
            .choose(rng)
            .unwrap();
            let k = rng.gen_range(2..=5);
            let a = if f == (1, 2) {
                rng.gen_range(5..=40) * ipow(2, k as u32)
            } else {
                rng.gen_range(1..=8) * 50
            };
            if amount(a, f, k).0 <= 10_000 && a <= 1000 {
                break (c, a, f, k);
            }
        },
        1 => {
            let up = rng.gen_bool(0.5);
            let f = if up {
                *[(11, 10), (6, 5), (13, 10)].choose(rng).unwrap()
            } else {
                *[(9, 10), (4, 5), (7, 10)].choose(rng).unwrap()
            };
            let k = rng.gen_range(2..=3);
            let a = if k == 3 {
                rng.gen_range(1..=9) * 1000
            } else {
                rng.gen_range(5..=50) * 100
            };
            (if up { Ctx::Savings } else { Ctx::Car }, a, f, k)
        }
        _ => {
            let up = rng.gen_bool(0.5);
            let p = if up {
                rng.gen_range(2..=8)
            } else {
                rng.gen_range(2..=15)
            };
            let f = red(if up { 100 + p } else { 100 - p }, 100);
            let k = rng.gen_range(3..=8);
            let a = if up {
                rng.gen_range(2..=20) * 10
            } else {
                rng.gen_range(2..=16) * 50
            };
            (if up { Ctx::Algae } else { Ctx::Medicine }, a, f, k)
        }
    };
    let x = format!("{}({k})", c.letter());
    let expr = format!("{} → {x} = ?", formula(c, a, f));
    let exact = amount(a, f, k);
    let ft = factor_text(f);
    if t < 2 {
        let fk = rpow(f, k);
        let fk_text = if fk.1 == 1 {
            fk.0.to_string()
        } else {
            amount_text((fk.0 as i128, fk.1 as i128))
        };
        let expl = format!(
            "{x} = {a} × {ft}^{k} = {a} × {fk_text} = {}",
            amount_text(exact)
        );
        let cands = wrong_growth(a, f, k)
            .into_iter()
            .filter(|(_, d)| *d == 1)
            .map(|(n, _)| (n as i64, 1))
            .collect();
        let prompt = story_prompt(c, a, f, &find_prompt(c, k));
        return num_q(
            rng,
            choice,
            Input::Integer,
            prompt,
            expr,
            (exact.0 as i64, 1),
            cands,
            L10n::same(expl),
        )
        .with_figure(question_graph(a, f, k));
    }
    let v = exact.0 as f64 / exact.1 as f64;
    let shown = super::world13::round1(v);
    let expl = L10n::same(format!("{x} = {a} × {ft}^{k} ≈ {shown}"));
    let prompt = story_prompt(c, a, f, &super::join(&find_prompt(c, k), "", &round_note()));
    if choice {
        let mut cands: Vec<String> = wrong_growth(a, f, k)
            .into_iter()
            .map(|(n, d)| super::world13::round1(n as f64 / d as f64))
            .collect();
        cands.extend(
            [v + 1.0, v + 10.0, v - 1.0]
                .into_iter()
                .filter(|w| *w > 0.0)
                .map(super::world13::round1),
        );
        let choices = ranked_choices(rng, &shown, cands);
        return choice_q(prompt, expr, choices, shown, Some(expl));
    }
    typed(Input::Decimal, prompt, expr, shown, Some(expl)).with_tolerance("0.05")
}

/// The percentage per period: `A(t) = 500 × 1.08^t → ?%`.
fn rate_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let up = rng.gen_bool(0.5);
    let p = rng.gen_range(2..=25);
    let f = red(if up { 100 + p } else { 100 - p }, 100);
    let a = rng.gen_range(2..=40) * 50;
    let ft = factor_text(f);
    let prompt = if up {
        tr(
            "A(t) gives an amount after t years. By what percentage does the amount grow each year?",
            "A(t) da una cantidad al cabo de t años. ¿En qué porcentaje crece la cantidad cada año?",
            "A(t) t urteren buruko kopuru bat da. Zenbat ehuneko hazten da kopurua urtero?",
            "A(t) és una quantitat al cap de t anys. En quin percentatge creix la quantitat cada any?",
            "A(t) é unha cantidade ao cabo de t anos. En que porcentaxe medra a cantidade cada ano?",
        )
    } else {
        tr(
            "A(t) gives an amount after t years. By what percentage does the amount go down each year?",
            "A(t) da una cantidad al cabo de t años. ¿En qué porcentaje disminuye la cantidad cada año?",
            "A(t) t urteren buruko kopuru bat da. Zenbat ehuneko jaisten da kopurua urtero?",
            "A(t) és una quantitat al cap de t anys. En quin percentatge disminueix la quantitat cada any?",
            "A(t) é unha cantidade ao cabo de t anos. En que porcentaxe diminúe a cantidade cada ano?",
        )
    };
    let q = super::decimal_str(p, 100).unwrap_or_default();
    let pc = pct(p);
    let sign = if up { "+" } else { "−" };
    let expl = l5(
        format!("{ft} = 1 {sign} {q} → {q} × 100 = {p} → {}", pc.en),
        format!("{ft} = 1 {sign} {q} → {q} × 100 = {p} → {}", pc.es),
        format!("{ft} = 1 {sign} {q} → {q} × 100 = {p} → {}", pc.eu),
        format!("{ft} = 1 {sign} {q} → {q} × 100 = {p} → {}", pc.ca),
        format!("{ft} = 1 {sign} {q} → {q} × 100 = {p} → {}", pc.gl),
    );
    let hundred_f = (f.0 * 100 / f.1, 1);
    num_q(
        rng,
        choice,
        Input::Integer,
        prompt,
        format!("A(t) = {a} × {ft}^t → ?%"),
        (p, 1),
        vec![hundred_f, (p + 10, 1), (100 - p, 1)],
        expl,
    )
}

/// The time: `N(t) = 300 × 2^t, N(t) = 4800 → t = ?`.
fn time_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (c, f) = *[
        (Ctx::Bacteria, (2, 1)),
        (Ctx::Bacteria, (3, 1)),
        (Ctx::Substance, (1, 2)),
    ]
    .choose(rng)
    .unwrap();
    let (a, k) = loop {
        let k = rng.gen_range(2..=6);
        let a = if f == (1, 2) {
            rng.gen_range(3..=20) * ipow(2, k as u32)
        } else {
            rng.gen_range(1..=6) * 50
        };
        let v = amount(a, f, k).0;
        if v <= 20_000 && a <= 1500 {
            break (a, k);
        }
    };
    let target = amount(a, f, k).0 as i64;
    let x = c.letter();
    let ratio = red(target, a);
    let ft = factor_text(f);
    let expl = format!(
        "{a} × {ft}^t = {target} → {ft}^t = {target} ÷ {a} = {} = {ft}^{k} → t = {k}",
        fr(ratio.0, ratio.1)
    );
    let ask = l5(
        format!("Find t such that {x}(t) = {target}."),
        format!("Halla t tal que {x}(t) = {target}."),
        format!("Aurkitu t, {x}(t) = {target} izan dadin."),
        format!("Troba t tal que {x}(t) = {target}."),
        format!("Acha t tal que {x}(t) = {target}."),
    );
    let mut cands = vec![];
    if f.1 == 1 && ratio.1 == 1 && ratio.0 % f.0 == 0 {
        cands.push((ratio.0 / f.0, 1));
    }
    cands.extend([(k + 1, 1), (k - 1, 1)]);
    num_q(
        rng,
        choice,
        Input::Integer,
        story_prompt(c, a, f, &ask),
        format!("{}, {x}(t) = {target} → t = ?", formula(c, a, f)),
        (k, 1),
        cands,
        L10n::same(expl),
    )
}

/// `growth_decay`: doubling, halving, percentage growth and decay, compound interest.
pub(super) fn growth_decay<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..4)) {
        (0, _) => growth_value_q(rng, 0, choice),
        (1, 0 | 1) => growth_value_q(rng, 1, choice),
        (1, 2) => rate_q(rng, choice),
        (1, _) => time_q(rng, choice),
        (_, 0 | 1) => growth_value_q(rng, 2, choice),
        (_, 2) => rate_q(rng, choice),
        _ => time_q(rng, choice),
    }
}

// ------------------------------------------------------------------ series_sums

fn terms(list: &[i64]) -> String {
    list.iter().map(|v| int(*v)).collect::<Vec<_>>().join(", ")
}

fn sum_prompt(n: i64) -> L10n {
    l5(
        format!("Find the sum of the first {n} terms."),
        format!("Halla la suma de los {n} primeros términos."),
        format!("Aurkitu lehen {n} gaien batura."),
        format!("Troba la suma dels {n} primers termes."),
        format!("Acha a suma dos {n} primeiros termos."),
    )
}

/// `3, 7, 11, … → S(10) = ?`.
fn arith_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (a, d, n) = if t == 0 {
        (
            rng.gen_range(1..=10),
            rng.gen_range(1..=6),
            rng.gen_range(5..=12),
        )
    } else {
        (
            rng.gen_range(-10..=25),
            nz(rng, -6, 6),
            rng.gen_range(6..=if t == 1 { 15 } else { 25 }),
        )
    };
    let l = a + (n - 1) * d;
    let s = n * (a + l) / 2;
    let expl = format!(
        "a({n}) = {} + {} × {} = {}; S({n}) = {n} × ({} + {}) ÷ 2 = {}",
        int(a),
        n - 1,
        par(d),
        int(l),
        int(a),
        par(l),
        int(s)
    );
    num_q(
        rng,
        choice,
        Input::Integer,
        sum_prompt(n),
        format!("{}, … → S({n}) = ?", terms(&[a, a + d, a + 2 * d])),
        (s, 1),
        vec![(n * (a + l), 1), (l, 1), (s - l, 1)],
        L10n::same(expl),
    )
}

/// `5 + 8 + 11 + … + 50 = ?`.
fn written_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, d, n) = (
        rng.gen_range(1..=15),
        rng.gen_range(2..=7),
        rng.gen_range(8..=20),
    );
    let l = a + (n - 1) * d;
    let s = n * (a + l) / 2;
    let expl = format!("n = ({l} − {a}) ÷ {d} + 1 = {n}; S = {n} × ({a} + {l}) ÷ 2 = {s}");
    let mut cands = vec![];
    if ((n - 1) * (a + l)) % 2 == 0 {
        cands.push(((n - 1) * (a + l) / 2, 1));
    }
    cands.extend([(n * (a + l), 1), (s + l, 1)]);
    num_q(
        rng,
        choice,
        Input::Integer,
        tr(
            "Find the sum.",
            "Halla la suma.",
            "Aurkitu batura.",
            "Troba la suma.",
            "Acha a suma.",
        ),
        format!("{a} + {} + {} + … + {l} = ?", a + d, a + 2 * d),
        (s, 1),
        cands,
        L10n::same(expl),
    )
}

/// `2, 6, 18, … → S(5) = ?`.
fn geo_q<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (a, r, n) = loop {
        let a = rng.gen_range(1..=5);
        let r: i64 = *[2, 3, -2, 2, 3].choose(rng).unwrap();
        let n = rng.gen_range(4..=if t >= 2 { 7 } else { 6 });
        if (a * ipow(r.abs(), n as u32)).abs() <= 3000 {
            break (a, r, n);
        }
    };
    let rn = r.pow(n as u32);
    let s = a * (rn - 1) / (r - 1);
    let last = a * r.pow(n as u32 - 1);
    let expl = format!(
        "a = {a}; r = {} ÷ {a} = {}; n = {n}; S({n}) = {a} × ({}^{n} − 1) ÷ ({} − 1) = {a} × {} ÷ {} = {}",
        int(a * r),
        int(r),
        bs(r, 1),
        int(r),
        par(rn - 1),
        par(r - 1),
        int(s)
    );
    num_q(
        rng,
        choice,
        Input::Integer,
        sum_prompt(n),
        format!("{}, … → S({n}) = ?", terms(&[a, a * r, a * r * r])),
        (s, 1),
        vec![(last, 1), (a * (rn - 1), 1), (s + a * rn, 1)],
        L10n::same(expl),
    )
}

/// `8, 4, 2, … → S(∞) = ?`.
fn infinite_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (p, q) = *[
        (1, 2),
        (-1, 2),
        (1, 3),
        (-1, 3),
        (2, 3),
        (-2, 3),
        (3, 4),
        (1, 4),
    ]
    .choose(rng)
    .unwrap();
    let a = q * q * rng.gen_range(1..=if q == 4 { 2 } else { 4 });
    let t2 = a * p / q;
    let t3 = t2 * p / q;
    let ans = red(a * q, q - p);
    let r = fr(p, q);
    let rr = if p < 0 { format!("({r})") } else { r.clone() };
    let expl = format!(
        "a = {a}; r = {} ÷ {} = {r}; S(∞) = {} ÷ (1 − {rr}) = {}",
        int(t2),
        a,
        a,
        fr(ans.0, ans.1)
    );
    num_q(
        rng,
        choice,
        Input::Fraction,
        tr(
            "Find the sum to infinity.",
            "Halla la suma infinita.",
            "Aurkitu batura infinitua.",
            "Troba la suma infinita.",
            "Acha a suma infinita.",
        ),
        format!("{}, … → S(∞) = ?", terms(&[a, t2, t3])),
        ans,
        vec![red(a * q, q + p), red(a * p, q - p), (2 * a, 1)],
        L10n::same(expl),
    )
}

/// `series_sums`: arithmetic and geometric series, sums to infinity.
pub(super) fn series_sums<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..4)) {
        (0, _) => arith_q(rng, 0, choice),
        (1, 0) => arith_q(rng, 1, choice),
        (1, 1) => written_q(rng, choice),
        (1, _) => geo_q(rng, 1, choice),
        (_, 0 | 1) => infinite_q(rng, choice),
        (_, 2) => geo_q(rng, 2, choice),
        _ => {
            if rng.gen_bool(0.5) {
                written_q(rng, choice)
            } else {
                arith_q(rng, 2, choice)
            }
        }
    }
}
