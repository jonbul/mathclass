//! World 15 — advanced calculus (cycle 29, docs/API.md "World 15 notation"):
//! `product_quotient_rule`, `chain_rule`, `optimisation`, `area_under_curve` and
//! `differential_equations_intro`. Every answer is exact (whole numbers or fractions); figures
//! never give the answer away (areas are shaded on a window without a countable grid).

use super::world9::{num_q, ptext};
use super::{choice_q, decimal_str, int, par, tier, tr, wants_choice, Input, Question, MINUS};
use crate::answer::Ratio;
use crate::diagnosis::poly::Poly;
use crate::diagnosis::{eval, rs};
use crate::figure::{labels, Figure, GraphArea, GraphCurve, Side};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

type Cs = Vec<i64>;

// ------------------------------------------------------------------ shared helpers

fn qr(n: i64, d: i64) -> Ratio {
    super::world9::r(n, d)
}

fn qi(n: i64) -> Ratio {
    eval::int(n)
}

fn l5(en: String, es: String, eu: String, ca: String, gl: String) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

/// Join language by language with a space.
fn cat(a: &L10n, b: &L10n) -> L10n {
    super::join(a, " ", b)
}

/// A non-zero integer in ±[lo, hi].
fn nz<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    super::world9::nz(rng, lo, hi)
}

/// p(x) for integer coefficients (ascending).
pub(crate) fn ev(cs: &[i64], x: i64) -> i64 {
    cs.iter().rev().fold(0, |acc, c| acc * x + c)
}

pub(crate) fn evf(cs: &[i64], x: f64) -> f64 {
    cs.iter().rev().fold(0.0, |acc, c| acc * x + *c as f64)
}

/// The derivative's coefficients (`[0]` for a constant).
pub(crate) fn der(cs: &[i64]) -> Cs {
    let d: Cs = cs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, c)| c * k as i64)
        .collect();
    if d.is_empty() {
        vec![0]
    } else {
        d
    }
}

pub(crate) fn mulp(a: &[i64], b: &[i64]) -> Cs {
    let mut v = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            v[i + j] += x * y;
        }
    }
    v
}

fn addp(a: &[i64], b: &[i64]) -> Cs {
    let mut v = vec![0; a.len().max(b.len())];
    for (i, x) in a.iter().enumerate() {
        v[i] += x;
    }
    for (i, x) in b.iter().enumerate() {
        v[i] += x;
    }
    v
}

fn exact(cs: &[i64]) -> Poly {
    Poly::from_ints(cs)
}

/// `(2x + 1)`.
pub(crate) fn br(cs: &[i64]) -> String {
    format!("({})", ptext(cs))
}

/// `base^e`, the exponent 1 not written.
pub(crate) fn pw(base: &str, e: u32) -> String {
    if e == 1 {
        base.to_string()
    } else {
        format!("{base}^{e}")
    }
}

/// A coefficient written before a bracket or `e`: `12`, `−2`; 1 and −1 as `` and `−`.
pub(crate) fn coef(c: i64) -> String {
    match c {
        1 => String::new(),
        -1 => MINUS.to_string(),
        _ => int(c),
    }
}

/// The power n of `x^n` when `cs` is exactly that monomial (coefficient 1).
fn monomial(cs: &[i64]) -> Option<usize> {
    let n = cs.len().checked_sub(1)?;
    (n >= 1 && cs[n] == 1 && cs[..n].iter().all(|c| *c == 0)).then_some(n)
}

/// `(2x + 1)(x − 3)`, `x^2(3x − 1)`, `x(2x − 5)`.
pub(crate) fn product_text(u: &[i64], v: &[i64]) -> String {
    match monomial(u) {
        Some(1) => format!("x{}", br(v)),
        Some(n) => format!("x^{n}{}", br(v)),
        None => format!("{}{}", br(u), br(v)),
    }
}

/// `e^(3x)`, `e^(−2x − 1)` (a bare `e^x` for k = 1, no shift).
pub(crate) fn e_pow(k: i64, shift: i64) -> String {
    if k == 1 && shift == 0 {
        "e^x".into()
    } else {
        format!("e^({})", ptext(&[shift, k]))
    }
}

/// An antiderivative written like world 11 does: `x^3/3 + x`, `2x^3 − 2x^2`.
pub(crate) fn atext(cs: &[i64]) -> String {
    let mut s = String::new();
    for k in (0..cs.len()).rev() {
        let c = cs[k];
        if c == 0 {
            continue;
        }
        let p = k as i64 + 1;
        let v = qr(c, p);
        let xp = if p == 1 {
            "x".to_string()
        } else {
            format!("x^{p}")
        };
        let (num, den) = (v.num.abs(), v.den);
        let body = match (num, den) {
            (1, 1) => xp,
            (n, 1) => format!("{n}{xp}"),
            (1, d) => format!("{xp}/{d}"),
            (n, d) => format!("{n}{xp}/{d}"),
        };
        if s.is_empty() {
            if v.num < 0 {
                s.push_str(MINUS);
            }
        } else {
            s.push_str(if v.num < 0 { " − " } else { " + " });
        }
        s.push_str(&body);
    }
    s
}

/// The exact antiderivative (no constant).
fn anti(cs: &[i64]) -> Poly {
    exact(cs).antideriv().unwrap_or_default()
}

fn at(p: &Poly, x: Ratio) -> Ratio {
    p.at(x).unwrap_or(qi(0))
}

fn neg(r: Ratio) -> Ratio {
    eval::neg(r)
}

fn abs(r: Ratio) -> Ratio {
    if r.num < 0 {
        neg(r)
    } else {
        r
    }
}

fn add(a: Ratio, b: Ratio) -> Ratio {
    eval::add(a, b).unwrap_or(qi(0))
}

fn sub(a: Ratio, b: Ratio) -> Ratio {
    eval::sub(a, b).unwrap_or(qi(0))
}

/// A fraction as a second operand: negatives in brackets.
fn par_r(v: Ratio) -> String {
    super::world9::par_r(v)
}

/// The text-choice question: the right text and up to three distinct wrong ones, shuffled.
fn text_q<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    expr: String,
    right: String,
    wrong: Vec<String>,
    expl: L10n,
) -> Question {
    let mut ch = vec![right.clone()];
    for w in wrong {
        if ch.len() < 4 && !ch.contains(&w) {
            ch.push(w);
        }
    }
    ch.shuffle(rng);
    choice_q(prompt, expr, ch, right, Some(expl))
}

// ------------------------------------------------------------------ product_quotient_rule

fn pq_prompt(product: bool, value: bool) -> L10n {
    match (product, value) {
        (true, true) => tr(
            "Use the product rule: work out the value of the derivative.",
            "Usa la regla del producto: calcula el valor de la derivada.",
            "Erabili biderkaduraren erregela: kalkulatu deribatuaren balioa.",
            "Fes servir la regla del producte: calcula el valor de la derivada.",
            "Usa a regra do produto: calcula o valor da derivada.",
        ),
        (false, true) => tr(
            "Use the quotient rule: work out the value of the derivative.",
            "Usa la regla del cociente: calcula el valor de la derivada.",
            "Erabili zatiduraren erregela: kalkulatu deribatuaren balioa.",
            "Fes servir la regla del quocient: calcula el valor de la derivada.",
            "Usa a regra do cociente: calcula o valor da derivada.",
        ),
        (true, false) => tr(
            "Use the product rule: which is the derivative?",
            "Usa la regla del producto: ¿cuál es la derivada?",
            "Erabili biderkaduraren erregela: zein da deribatua?",
            "Fes servir la regla del producte: quina és la derivada?",
            "Usa a regra do produto: cal é a derivada?",
        ),
        (false, false) => tr(
            "Use the quotient rule: which is the derivative?",
            "Usa la regla del cociente: ¿cuál es la derivada?",
            "Erabili zatiduraren erregela: zein da deribatua?",
            "Fes servir la regla del quocient: quina és la derivada?",
            "Usa a regra do cociente: cal é a derivada?",
        ),
    }
}

fn uv_lead(product: bool, u: &[i64], v: &[i64]) -> L10n {
    let (u, v, du, dv) = (ptext(u), ptext(v), ptext(&der(u)), ptext(&der(v)));
    let parts = format!("u = {u}, v = {v}, u′ = {du}, v′ = {dv}");
    let eu_parts = format!("u = {u}, v = {v}, u′ = {du} eta v′ = {dv}");
    if product {
        l5(
            format!("Product rule: f′ = u′·v + u·v′ with {parts}."),
            format!("Regla del producto: f′ = u′·v + u·v′ con {parts}."),
            format!("Biderkaduraren erregela: f′ = u′·v + u·v′, {eu_parts} izanik."),
            format!("Regla del producte: f′ = u′·v + u·v′ amb {parts}."),
            format!("Regra do produto: f′ = u′·v + u·v′ con {parts}."),
        )
    } else {
        l5(
            format!("Quotient rule: f′ = (u′·v − u·v′) ÷ v^2 with {parts}."),
            format!("Regla del cociente: f′ = (u′·v − u·v′) ÷ v^2 con {parts}."),
            format!("Zatiduraren erregela: f′ = (u′·v − u·v′) ÷ v^2, {eu_parts} izanik."),
            format!("Regla del quocient: f′ = (u′·v − u·v′) ÷ v^2 amb {parts}."),
            format!("Regra do cociente: f′ = (u′·v − u·v′) ÷ v^2 con {parts}."),
        )
    }
}

/// `ax + b` with a in 1..=3, b ≠ 0.
fn lin<R: Rng + ?Sized>(rng: &mut R, amax: i64) -> Cs {
    vec![nz(rng, 1, 6), rng.gen_range(1..=amax)]
}

fn product_value<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (u, v): (Cs, Cs) = if t == 0 {
        if rng.gen_bool(0.3) {
            let n = rng.gen_range(1..=2);
            let mut u = vec![0; n + 1];
            u[n] = 1;
            (u, lin(rng, 3))
        } else {
            (lin(rng, 3), lin(rng, 3))
        }
    } else {
        match rng.gen_range(0..3) {
            0 => (vec![nz(rng, 1, 5), 0, 1], lin(rng, 3)),
            1 => {
                let n = rng.gen_range(2..=3);
                let mut u = vec![0; n + 1];
                u[n] = 1;
                (u, lin(rng, 4))
            }
            _ => (vec![0, nz(rng, 1, 4), 1], vec![nz(rng, 1, 5), 1]),
        }
    };
    let (du, dv) = (der(&u), der(&v));
    // A point where no factor of the two products is 0 (no `0 × …` terms in the working).
    let mut a = 1;
    for _ in 0..50 {
        a = if t == 0 { nz(rng, 1, 2) } else { nz(rng, 1, 3) };
        if [ev(&u, a), ev(&v, a), ev(&du, a), ev(&dv, a)]
            .iter()
            .all(|x| *x != 0)
        {
            break;
        }
    }
    let (ua, va, dua, dva) = (ev(&u, a), ev(&v, a), ev(&du, a), ev(&dv, a));
    let ans = dua * va + ua * dva;
    let line = format!(
        "f′({}) = {} × {} + {} × {} = {}",
        int(a),
        int(dua),
        par(va),
        par(ua),
        par(dva),
        int(ans)
    );
    let expl = cat(&uv_lead(true, &u, &v), &L10n::same(line));
    let mistakes = [qi(dua * dva), qi(dua * va), qi(ua * dva), qi(ua * va)];
    num_q(
        rng,
        choice,
        Input::Fraction,
        pq_prompt(true, true),
        format!("f(x) = {} → f′({}) = ?", product_text(&u, &v), int(a)),
        qi(ans),
        &mistakes,
        expl,
    )
}

fn quotient_value<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (u, v, a) = loop {
        let u: Cs = if t >= 2 && rng.gen_bool(0.7) {
            vec![nz(rng, 1, 5), 0, 1]
        } else {
            vec![nz(rng, 1, 6), rng.gen_range(1..=4)]
        };
        let v: Cs = vec![nz(rng, 1, 5), 1];
        let a = rng.gen_range(-3..=4);
        let va = ev(&v, a);
        let num = ev(&der(&u), a) * va - ev(&u, a) * ev(&der(&v), a);
        let factors = [ev(&u, a), ev(&der(&u), a), ev(&der(&v), a)];
        if va != 0
            && va.abs() <= 3
            && num != 0
            && factors.iter().all(|f| *f != 0)
            && exact(&u).degree() >= 1
        {
            // u/v must not simplify (no common root).
            if ev(&u, -v[0]) != 0 {
                break (u, v, a);
            }
        }
    };
    let (du, dv) = (der(&u), der(&v));
    let (ua, va, dua, dva) = (ev(&u, a), ev(&v, a), ev(&du, a), ev(&dv, a));
    let top = dua * va - ua * dva;
    let ans = qr(top, va * va);
    let line = format!(
        "f′({}) = ({} × {} − {} × {}) ÷ {}^2 = {}",
        int(a),
        int(dua),
        par(va),
        par(ua),
        par(dva),
        par(va),
        rs(ans)
    );
    let expl = cat(&uv_lead(false, &u, &v), &L10n::same(line));
    let mistakes = [neg(ans), qr(top, va), qr(dua, dva), qr(ua, va)];
    num_q(
        rng,
        choice,
        Input::Fraction,
        pq_prompt(false, true),
        format!("f(x) = {}/{} → f′({}) = ?", br(&u), br(&v), int(a)),
        ans,
        &mistakes,
        expl,
    )
}

/// The expression choices: `f(x) = x^2(4x + 1) → f′(x) = ?` or
/// `f(x) = (3x − 1)/(x + 2) → f′(x) = ?`.
fn pq_choice<R: Rng + ?Sized>(rng: &mut R) -> Question {
    if rng.gen_bool(0.5) {
        let n = rng.gen_range(1..=3);
        let mut u = vec![0; n + 1];
        u[n] = 1;
        let v = vec![nz(rng, 1, 6), rng.gen_range(2..=5)];
        let (du, dv) = (der(&u), der(&v));
        let right = ptext(&der(&mulp(&u, &v)));
        let wrong = vec![
            ptext(&mulp(&du, &dv)),
            ptext(&mulp(&du, &v)),
            ptext(&mulp(&u, &v)),
            ptext(&mulp(&u, &dv)),
        ];
        let line = format!(
            "f′(x) = ({})({}) + ({})({}) = {right}",
            ptext(&du),
            ptext(&v),
            ptext(&u),
            ptext(&dv)
        );
        let expl = cat(&uv_lead(true, &u, &v), &L10n::same(line));
        return text_q(
            rng,
            pq_prompt(true, false),
            format!("f(x) = {} → f′(x) = ?", product_text(&u, &v)),
            right,
            wrong,
            expl,
        );
    }
    let (u, v) = loop {
        let u = vec![nz(rng, 1, 6), rng.gen_range(1..=5)];
        let v = vec![nz(rng, 1, 5), 1];
        let k = u[1] * v[0] - u[0];
        if k != 0 && k.abs() != u[1] {
            break (u, v);
        }
    };
    let k = u[1] * v[0] - u[0];
    let den = format!("{}^2", br(&v));
    let right = format!("{}/{den}", int(k));
    let wrong = vec![
        format!("{}/{den}", int(-k)),
        format!("{}/{}", int(k), br(&v)),
        int(u[1]),
    ];
    let line = format!(
        "f′(x) = (({})({}) − ({})(1)) ÷ {den} = {right}",
        u[1],
        ptext(&v),
        ptext(&u)
    );
    let expl = cat(&uv_lead(false, &u, &v), &L10n::same(line));
    text_q(
        rng,
        pq_prompt(false, false),
        format!("f(x) = {}/{} → f′(x) = ?", br(&u), br(&v)),
        right,
        wrong,
        expl,
    )
}

/// `product_quotient_rule`: derivatives of products and quotients of polynomials.
pub(super) fn product_quotient_rule<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, _) => product_value(rng, 0, choice),
        (1, 0) => product_value(rng, 1, choice),
        (1, _) => quotient_value(rng, 1, choice),
        (_, _) if choice => pq_choice(rng),
        (_, 0) => product_value(rng, 2, false),
        _ => quotient_value(rng, 2, false),
    }
}

// ------------------------------------------------------------------ chain_rule

fn chain_prompt(value: bool) -> L10n {
    if value {
        tr(
            "Use the chain rule: work out the value of the derivative.",
            "Usa la regla de la cadena: calcula el valor de la derivada.",
            "Erabili katearen erregela: kalkulatu deribatuaren balioa.",
            "Fes servir la regla de la cadena: calcula el valor de la derivada.",
            "Usa a regra da cadea: calcula o valor da derivada.",
        )
    } else {
        tr(
            "Use the chain rule: which is the derivative?",
            "Usa la regla de la cadena: ¿cuál es la derivada?",
            "Erabili katearen erregela: zein da deribatua?",
            "Fes servir la regla de la cadena: quina és la derivada?",
            "Usa a regra da cadea: cal é a derivada?",
        )
    }
}

fn chain_lead() -> L10n {
    tr(
        "Chain rule: differentiate the outside power, keep the inside, then multiply by the derivative of the inside:",
        "Regla de la cadena: deriva la potencia de fuera, deja igual lo de dentro y multiplica por la derivada de lo de dentro:",
        "Katearen erregela: deribatu kanpoko berretura, utzi barrukoa bere horretan eta biderkatu barrukoaren deribatuaz:",
        "Regla de la cadena: deriva la potència de fora, deixa igual el de dins i multiplica per la derivada del de dins:",
        "Regra da cadea: deriva a potencia de fóra, deixa igual o de dentro e multiplica pola derivada do de dentro:",
    )
}

fn root_lead() -> L10n {
    tr(
        "√u = u^(1/2), so the derivative of √u is u′ ÷ (2√u):",
        "√u = u^(1/2), así que la derivada de √u es u′ ÷ (2√u):",
        "√u = u^(1/2); beraz, √u-ren deribatua u′ ÷ (2√u) da:",
        "√u = u^(1/2), així que la derivada de √u és u′ ÷ (2√u):",
        "√u = u^(1/2), así que a derivada de √u é u′ ÷ (2√u):",
    )
}

/// `(ax + b)^n` at x0 (`wide`: bigger exponents).
fn chain_linear<R: Rng + ?Sized>(rng: &mut R, wide: bool, choice: bool) -> Question {
    let (a, b, n, x0, inner) = loop {
        let a = rng.gen_range(2..=5);
        let b = nz(rng, 1, 5);
        let n: u32 = rng.gen_range(2..=if wide { 5 } else { 4 });
        let x0 = rng.gen_range(-2..=2);
        let inner = a * x0 + b;
        let max = match n {
            2 => 6,
            3 => 4,
            4 => 2,
            _ => 1,
        };
        if inner != 0 && inner.abs() <= max {
            break (a, b, n, x0, inner);
        }
    };
    let n_i = n as i64;
    let ans = n_i * a * inner.pow(n - 1);
    let base = br(&[b, a]);
    let line = format!(
        "f′(x) = {n}{} × {a} → f′({}) = {n} × {} × {a} = {}",
        pw(&base, n - 1),
        int(x0),
        pw(&par(inner), n - 1),
        int(ans)
    );
    let mistakes = [
        qi(n_i * inner.pow(n - 1)),
        qi(n_i * a * inner.pow(n)),
        qi(inner.pow(n)),
        qi(a * inner.pow(n - 1)),
    ];
    num_q(
        rng,
        choice,
        Input::Fraction,
        chain_prompt(true),
        format!("f(x) = {} → f′({}) = ?", pw(&base, n), int(x0)),
        qi(ans),
        &mistakes,
        cat(&chain_lead(), &L10n::same(line)),
    )
}

/// `(x^2 + c)^n` at x0.
fn chain_square<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (c, n, x0, inner) = loop {
        let c = nz(rng, 1, 5);
        let n: u32 = rng.gen_range(2..=3);
        let x0 = nz(rng, 1, 2);
        let inner = x0 * x0 + c;
        if inner != 0 && inner.abs() <= if n == 2 { 9 } else { 5 } {
            break (c, n, x0, inner);
        }
    };
    let n_i = n as i64;
    let ans = n_i * inner.pow(n - 1) * 2 * x0;
    let base = br(&[c, 0, 1]);
    let line = format!(
        "f′(x) = {n}{} × 2x → f′({}) = {n} × {} × 2 × {} = {}",
        pw(&base, n - 1),
        int(x0),
        pw(&par(inner), n - 1),
        par(x0),
        int(ans)
    );
    let mistakes = [
        qi(n_i * inner.pow(n - 1)),
        qi(n_i * 2 * x0 * inner.pow(n)),
        qi(inner.pow(n)),
        qi(2 * x0 * inner.pow(n - 1)),
    ];
    num_q(
        rng,
        choice,
        Input::Fraction,
        chain_prompt(true),
        format!("f(x) = {} → f′({}) = ?", pw(&base, n), int(x0)),
        qi(ans),
        &mistakes,
        cat(&chain_lead(), &L10n::same(line)),
    )
}

/// `√(ax + b)` at x0 with a·x0 + b = k^2.
fn chain_root<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b, x0, k) = loop {
        let a = rng.gen_range(1..=5);
        let k = rng.gen_range(1..=5);
        let x0 = rng.gen_range(0..=12);
        let b: i64 = k * k - a * x0;
        if b != 0 && b.abs() <= 12 && (k > 1 || a > 1) {
            break (a, b, x0, k);
        }
    };
    let inner = [b, a];
    let ans = qr(a, 2 * k);
    let line = format!(
        "f′(x) = {a} ÷ (2√{}) → f′({x0}) = {a} ÷ (2 × √{}) = {a} ÷ {} = {}",
        br(&inner),
        k * k,
        2 * k,
        rs(ans)
    );
    let mistakes = [qr(1, 2 * k), qr(a, k), qi(k), qr(2 * k, a)];
    num_q(
        rng,
        choice,
        Input::Fraction,
        chain_prompt(true),
        format!("f(x) = √{} → f′({x0}) = ?", br(&inner)),
        ans,
        &mistakes,
        cat(&root_lead(), &L10n::same(line)),
    )
}

/// `√(x^2 + c)` at x0 with x0^2 + c = k^2.
fn chain_root_square<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (x0, k): (i64, i64) = *[
        (3, 5),
        (4, 5),
        (6, 10),
        (8, 10),
        (5, 13),
        (12, 13),
        (5, 4),
        (5, 3),
        (10, 8),
        (13, 12),
        (2, 3),
        (1, 2),
        (2, 1),
        (3, 2),
    ]
    .choose(rng)
    .unwrap();
    let x0 = if rng.gen_bool(0.3) { -x0 } else { x0 };
    let c = k * k - x0 * x0;
    let inner = [c, 0, 1];
    let ans = qr(x0, k);
    let line = format!(
        "f′(x) = 2x ÷ (2√{}) → f′({}) = 2 × {} ÷ (2 × √{}) = {} ÷ {} = {}",
        br(&inner),
        int(x0),
        par(x0),
        k * k,
        int(2 * x0),
        2 * k,
        rs(ans)
    );
    let mistakes = [qr(1, 2 * k), qr(2 * x0, k), qi(k), qr(k, x0)];
    num_q(
        rng,
        choice,
        Input::Fraction,
        chain_prompt(true),
        format!("f(x) = √{} → f′({}) = ?", br(&inner), int(x0)),
        ans,
        &mistakes,
        cat(&root_lead(), &L10n::same(line)),
    )
}

/// The expression choices: `(2x − 5)^3`, `e^(3x)`, `ln(2x + 1)`.
fn chain_choice<R: Rng + ?Sized>(rng: &mut R) -> Question {
    match rng.gen_range(0..3) {
        0 => {
            let (a, b, n) = loop {
                let a = rng.gen_range(2..=5);
                let n: u32 = rng.gen_range(3..=5);
                if a != n as i64 {
                    break (a, nz(rng, 1, 7), n);
                }
            };
            let n_i = n as i64;
            let base = br(&[b, a]);
            let right = format!("{}{}", n_i * a, pw(&base, n - 1));
            let wrong = vec![
                format!("{n}{}", pw(&base, n - 1)),
                format!("{}{}", n_i * a, pw(&base, n)),
                format!("{a}{}", pw(&base, n - 1)),
            ];
            let line = format!("f′(x) = {n}{} × {a} = {right}", pw(&base, n - 1));
            text_q(
                rng,
                chain_prompt(false),
                format!("f(x) = {} → f′(x) = ?", pw(&base, n)),
                right,
                wrong,
                cat(&chain_lead(), &L10n::same(line)),
            )
        }
        1 => {
            let k: i64 = *[2, 3, 4, 5, -2, -3, -4].choose(rng).unwrap();
            let e = e_pow(k, 0);
            let right = format!("{}{e}", coef(k));
            let integrated = if k < 0 {
                format!("{MINUS}{e}/{}", -k)
            } else {
                format!("{e}/{k}")
            };
            let wrong = vec![
                e.clone(),
                integrated,
                format!("{}{}", coef(k), e_pow(k, -1)),
            ];
            let line = format!("f′(x) = {e} × {} = {right}", par(k));
            let lead = tr(
                "The derivative of e^u is e^u × u′:",
                "La derivada de e^u es e^u × u′:",
                "e^u funtzioaren deribatua e^u × u′ da:",
                "La derivada de e^u és e^u × u′:",
                "A derivada de e^u é e^u × u′:",
            );
            text_q(
                rng,
                chain_prompt(false),
                format!("f(x) = {e} → f′(x) = ?"),
                right,
                wrong,
                cat(&lead, &L10n::same(line)),
            )
        }
        _ => {
            let a = rng.gen_range(2..=5);
            let b = nz(rng, 1, 5);
            let inner = ptext(&[b, a]);
            let right = format!("{a}/({inner})");
            let wrong = vec![
                format!("1/({inner})"),
                format!("({inner})/{a}"),
                format!("{a}/x"),
            ];
            let line = format!("f′(x) = {a} ÷ ({inner}) = {right}");
            let lead = tr(
                "The derivative of ln u is u′ ÷ u:",
                "La derivada de ln u es u′ ÷ u:",
                "ln u-ren deribatua u′ ÷ u da:",
                "La derivada de ln u és u′ ÷ u:",
                "A derivada de ln u é u′ ÷ u:",
            );
            text_q(
                rng,
                chain_prompt(false),
                format!("f(x) = ln({inner}) → f′(x) = ?"),
                right,
                wrong,
                cat(&lead, &L10n::same(line)),
            )
        }
    }
}

/// `chain_rule`: powers and roots of brackets (and e/ln as choices).
pub(super) fn chain_rule<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, _) => chain_linear(rng, false, choice),
        (1, 0) => chain_square(rng, choice),
        (1, 1) => chain_root(rng, choice),
        (1, _) => chain_linear(rng, true, choice),
        (_, _) if choice => chain_choice(rng),
        (_, 0) => chain_square(rng, false),
        _ => chain_root_square(rng, false),
    }
}

// ------------------------------------------------------------------ optimisation

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Model {
    /// A(x) = x(H − x): a field fenced all round (H = half the fence).
    Fence { h: i64 },
    /// A(x) = x(L − 2x): against a wall.
    Wall { l: i64 },
    /// V(x) = x(s − 2x)^2.
    BoxSquare { s: i64 },
    /// V(x) = x(a − 2x)(b − 2x), b < a.
    BoxRect { a: i64, b: i64 },
    /// C(x) = p·x^2 − 2pm·x + c.
    Cost { p: i64, m: i64, c: i64 },
    /// P(x) = −x^3 + 3(r + s)/2·x^2 − 3rs·x + c.
    Profit { r: i64, s: i64, c: i64 },
}

impl Model {
    fn letter(self) -> &'static str {
        match self {
            Model::Fence { .. } | Model::Wall { .. } => "A",
            Model::BoxSquare { .. } | Model::BoxRect { .. } => "V",
            Model::Cost { .. } => "C",
            Model::Profit { .. } => "P",
        }
    }

    fn max(self) -> bool {
        !matches!(self, Model::Cost { .. })
    }

    /// Coefficients (ascending).
    fn poly(self) -> Cs {
        match self {
            Model::Fence { h } => vec![0, h, -1],
            Model::Wall { l } => vec![0, l, -2],
            Model::BoxSquare { s } => vec![0, s * s, -4 * s, 4],
            Model::BoxRect { a, b } => vec![0, a * b, -2 * (a + b), 4],
            Model::Cost { p, m, c } => vec![c, -2 * p * m, p],
            Model::Profit { r, s, c } => vec![c, -3 * r * s, 3 * (r + s) / 2, -1],
        }
    }

    fn body(self) -> String {
        match self {
            Model::Fence { h } => format!("x({h} − x)"),
            Model::Wall { l } => format!("x({l} − 2x)"),
            Model::BoxSquare { s } => format!("x({s} − 2x)^2"),
            Model::BoxRect { a, b } => format!("x({a} − 2x)({b} − 2x)"),
            Model::Cost { .. } | Model::Profit { .. } => ptext(&self.poly()),
        }
    }

    /// The domain `0 < x < 30`, `x > 0`.
    fn domain(self) -> String {
        let hi = match self {
            Model::Fence { h } => h.to_string(),
            Model::Wall { l } => (l / 2).to_string(),
            Model::BoxSquare { s } => (s / 2).to_string(),
            Model::BoxRect { b, .. } => decimal_str(b, 2).unwrap_or_default(),
            Model::Cost { .. } => return "x > 0".into(),
            Model::Profit { s, .. } => (s + 2).to_string(),
        };
        format!("0 < x < {hi}")
    }

    /// The upper end of the domain, doubled (to stay whole).
    fn hi2(self) -> Option<i64> {
        Some(match self {
            Model::Fence { h } => 2 * h,
            Model::Wall { l } => l,
            Model::BoxSquare { s } => s,
            Model::BoxRect { b, .. } => b,
            Model::Cost { .. } => return None,
            Model::Profit { s, .. } => 2 * (s + 2),
        })
    }

    /// The stationary points (roots of the derivative), smallest first.
    fn roots(self) -> Vec<i64> {
        match self {
            Model::Fence { h } => vec![h / 2],
            Model::Wall { l } => vec![l / 4],
            Model::BoxSquare { s } => vec![s / 6, s / 2],
            Model::BoxRect { a, b } => {
                let d = isqrt(a * a - a * b + b * b);
                vec![(a + b - d) / 6, (a + b + d) / 6]
            }
            Model::Cost { m, .. } => vec![m],
            Model::Profit { r, s, .. } => vec![r, s],
        }
    }

    fn inside(self, x: i64) -> bool {
        x > 0 && self.hi2().is_none_or(|h| 2 * x < h)
    }

    /// The x of the optimum.
    fn best(self) -> i64 {
        let d2 = der(&der(&self.poly()));
        *self
            .roots()
            .iter()
            .find(|x| self.inside(**x) && (ev(&d2, **x) < 0) == self.max())
            .unwrap()
    }

    fn figure(self) -> Option<Figure> {
        Some(match self {
            Model::Fence { h } => Figure::Rect {
                w: 8,
                h: 3,
                equal_sides: false,
                highlight: None,
                labels: labels([("w", format!("{h} − x")), ("h", "x".into())]),
                wall: None,
            },
            Model::Wall { l } => Figure::Rect {
                w: 8,
                h: 3,
                equal_sides: false,
                highlight: None,
                labels: labels([("w", format!("{l} − 2x")), ("h", "x".into())]),
                wall: Some(Side::Top),
            },
            Model::BoxSquare { s } => Figure::Cuboid {
                l: 5,
                w: 5,
                h: 2,
                labels: labels([
                    ("l", format!("{s} − 2x")),
                    ("w", format!("{s} − 2x")),
                    ("h", "x".into()),
                ]),
            },
            Model::BoxRect { a, b } => Figure::Cuboid {
                l: 6,
                w: 3,
                h: 2,
                labels: labels([
                    ("l", format!("{a} − 2x")),
                    ("w", format!("{b} − 2x")),
                    ("h", "x".into()),
                ]),
            },
            Model::Cost { .. } | Model::Profit { .. } => return None,
        })
    }

    fn story(self) -> L10n {
        match self {
            Model::Fence { h } => {
                let l = 2 * h;
                l5(
                    format!("A farmer fences a rectangular field with {l} m of fence. One side is x m long, so the area is A(x) m²."),
                    format!("Un granjero cerca un campo rectangular con {l} m de valla. Un lado mide x m, así que el área es A(x) m²."),
                    format!("Nekazari batek landa angeluzuzen bat itxi du {l} m-ko hesiarekin. Alde batek x m ditu; beraz, azalera A(x) m² da."),
                    format!("Un pagès tanca un camp rectangular amb {l} m de tanca. Un costat fa x m, així que l’àrea és A(x) m²."),
                    format!("Un labrego pecha un campo rectangular con {l} m de valado. Un lado mide x m, así que a área é A(x) m²."),
                )
            }
            Model::Wall { l } => l5(
                format!("A farmer fences a rectangular field against a long wall with {l} m of fence (the side along the wall needs no fence). The two sides at right angles to the wall are x m long, so the area is A(x) m²."),
                format!("Un granjero cerca un campo rectangular junto a un muro largo con {l} m de valla (el lado del muro no necesita valla). Los dos lados perpendiculares al muro miden x m, así que el área es A(x) m²."),
                format!("Nekazari batek horma luze baten ondoko landa angeluzuzen bat itxi du {l} m-ko hesiarekin (hormaren aldeak ez du hesirik behar). Hormarekiko perpendikularrak diren bi aldeek x m dituzte; beraz, azalera A(x) m² da."),
                format!("Un pagès tanca un camp rectangular al costat d’un mur llarg amb {l} m de tanca (el costat del mur no en necessita). Els dos costats perpendiculars al mur fan x m, així que l’àrea és A(x) m²."),
                format!("Un labrego pecha un campo rectangular xunto a un muro longo con {l} m de valado (o lado do muro non o precisa). Os dous lados perpendiculares ao muro miden x m, así que a área é A(x) m²."),
            ),
            Model::BoxSquare { s } => l5(
                format!("An open box is made from a square sheet of card {s} cm wide: a square of side x cm is cut from each corner and the sides are folded up. Its volume is V(x) cm³."),
                format!("Se hace una caja sin tapa con una lámina cuadrada de cartón de {s} cm de lado: se corta un cuadrado de lado x cm en cada esquina y se doblan los lados. Su volumen es V(x) cm³."),
                format!("Estalkirik gabeko kutxa bat egiten da {s} cm-ko aldeko kartoi-xafla karratu batekin: x cm-ko aldeko karratu bat mozten da izkina bakoitzean eta alboak tolesten dira. Bolumena V(x) cm³ da."),
                format!("Es fa una capsa sense tapa amb una làmina quadrada de cartró de {s} cm de costat: es retalla un quadrat de costat x cm a cada cantonada i es pleguen els costats. El seu volum és V(x) cm³."),
                format!("Faise unha caixa sen tapa cunha lámina cadrada de cartón de {s} cm de lado: córtase un cadrado de lado x cm en cada esquina e dóbranse os lados. O seu volume é V(x) cm³."),
            ),
            Model::BoxRect { a, b } => l5(
                format!("An open box is made from a rectangular sheet of card {a} cm by {b} cm: a square of side x cm is cut from each corner and the sides are folded up. Its volume is V(x) cm³."),
                format!("Se hace una caja sin tapa con una lámina rectangular de cartón de {a} cm por {b} cm: se corta un cuadrado de lado x cm en cada esquina y se doblan los lados. Su volumen es V(x) cm³."),
                format!("Estalkirik gabeko kutxa bat egiten da {a} cm bider {b} cm-ko kartoi-xafla angeluzuzen batekin: x cm-ko aldeko karratu bat mozten da izkina bakoitzean eta alboak tolesten dira. Bolumena V(x) cm³ da."),
                format!("Es fa una capsa sense tapa amb una làmina rectangular de cartró de {a} cm per {b} cm: es retalla un quadrat de costat x cm a cada cantonada i es pleguen els costats. El seu volum és V(x) cm³."),
                format!("Faise unha caixa sen tapa cunha lámina rectangular de cartón de {a} cm por {b} cm: córtase un cadrado de lado x cm en cada esquina e dóbranse os lados. O seu volume é V(x) cm³."),
            ),
            Model::Cost { .. } => tr(
                "A workshop makes x chairs a day. Its daily cost is C(x) euros.",
                "Un taller fabrica x sillas al día. Su coste diario es C(x) euros.",
                "Tailer batek x aulki egiten ditu egunean. Eguneko kostua C(x) euro da.",
                "Un taller fabrica x cadires al dia. El seu cost diari és C(x) euros.",
                "Un obradoiro fabrica x cadeiras ao día. O seu custo diario é C(x) euros.",
            ),
            Model::Profit { .. } => tr(
                "A company sells x thousand units. Its profit is P(x) thousand euros.",
                "Una empresa vende x miles de unidades. Su beneficio es P(x) miles de euros.",
                "Enpresa batek x mila unitate saltzen ditu. Mozkina P(x) mila euro da.",
                "Una empresa ven x milers d’unitats. El seu benefici és P(x) milers d’euros.",
                "Unha empresa vende x miles de unidades. O seu beneficio é P(x) miles de euros.",
            ),
        }
    }

    fn ask(self, ask_x: bool) -> L10n {
        match (self, ask_x) {
            (Model::Fence { .. } | Model::Wall { .. }, true) => tr(
                "Which value of x gives the largest area?",
                "¿Qué valor de x da el área más grande?",
                "Zein x baliok ematen du azalerarik handiena?",
                "Quin valor de x dona l’àrea més gran?",
                "Que valor de x dá a área máis grande?",
            ),
            (Model::Fence { .. } | Model::Wall { .. }, false) => tr(
                "What is the largest possible area, in m²?",
                "¿Cuál es el área más grande posible, en m²?",
                "Zein da ahalik eta azalerarik handiena, m²-tan?",
                "Quina és l’àrea més gran possible, en m²?",
                "Cal é a área máis grande posible, en m²?",
            ),
            (Model::BoxSquare { .. } | Model::BoxRect { .. }, true) => tr(
                "Which value of x gives the largest volume?",
                "¿Qué valor de x da el volumen más grande?",
                "Zein x baliok ematen du bolumenik handiena?",
                "Quin valor de x dona el volum més gran?",
                "Que valor de x dá o volume máis grande?",
            ),
            (Model::BoxSquare { .. } | Model::BoxRect { .. }, false) => tr(
                "What is the largest possible volume, in cm³?",
                "¿Cuál es el volumen más grande posible, en cm³?",
                "Zein da ahalik eta bolumenik handiena, cm³-tan?",
                "Quin és el volum més gran possible, en cm³?",
                "Cal é o volume máis grande posible, en cm³?",
            ),
            (Model::Cost { .. }, true) => tr(
                "How many chairs a day give the smallest cost?",
                "¿Cuántas sillas al día dan el coste más pequeño?",
                "Egunean zenbat aulkik ematen dute kosturik txikiena?",
                "Quantes cadires al dia donen el cost més petit?",
                "Cantas cadeiras ao día dan o custo máis pequeno?",
            ),
            (Model::Cost { .. }, false) => tr(
                "What is the smallest possible daily cost, in euros?",
                "¿Cuál es el coste diario más pequeño posible, en euros?",
                "Zein da ahalik eta eguneko kosturik txikiena, eurotan?",
                "Quin és el cost diari més petit possible, en euros?",
                "Cal é o custo diario máis pequeno posible, en euros?",
            ),
            (Model::Profit { .. }, true) => tr(
                "How many thousand units give the largest profit?",
                "¿Cuántos miles de unidades dan el beneficio más grande?",
                "Zenbat mila unitatek ematen dute mozkinik handiena?",
                "Quants milers d’unitats donen el benefici més gran?",
                "Cantos miles de unidades dan o beneficio máis grande?",
            ),
            (Model::Profit { .. }, false) => tr(
                "What is the largest possible profit, in thousands of euros?",
                "¿Cuál es el beneficio más grande posible, en miles de euros?",
                "Zein da ahalik eta mozkinik handiena, milaka eurotan?",
                "Quin és el benefici més gran possible, en milers d’euros?",
                "Cal é o beneficio máis grande posible, en miles de euros?",
            ),
        }
    }
}

fn isqrt(v: i64) -> i64 {
    if v < 0 {
        return -1;
    }
    let r = (v as f64).sqrt().round() as i64;
    (r - 1..=r + 1).find(|x| x * x == v).unwrap_or(-1)
}

/// The text of `body` with x replaced by the number `v` (`15 × (60 − 2 × 15)`).
pub(crate) fn subst(body: &str, v: i64) -> String {
    let c: Vec<char> = body.chars().collect();
    let mut out = String::new();
    for (i, ch) in c.iter().enumerate() {
        match ch {
            'x' => {
                if i > 0 && c[i - 1].is_ascii_digit() {
                    out.push_str(" × ");
                }
                out.push_str(&if i > 0 && c[i - 1] == '−' {
                    v.to_string()
                } else {
                    par(v)
                });
                if c.get(i + 1) == Some(&'(') {
                    out.push_str(" × ");
                }
            }
            '(' if i > 0 && c[i - 1] == ')' => out.push_str(" × ("),
            _ => out.push(*ch),
        }
    }
    out
}

/// The boxes of rectangular card with whole-number stationary points.
fn box_rect<R: Rng + ?Sized>(rng: &mut R) -> (i64, i64) {
    let mut all = Vec::new();
    for a in 6..=40 {
        for b in 4..a {
            let d = isqrt(a * a - a * b + b * b);
            if d < 0 || (a + b - d) % 6 != 0 || (a + b + d) % 6 != 0 {
                continue;
            }
            let x1 = (a + b - d) / 6;
            if x1 >= 1 && 2 * x1 < b {
                all.push((a, b));
            }
        }
    }
    *all.choose(rng).unwrap()
}

fn model<R: Rng + ?Sized>(rng: &mut R, kind: usize) -> Model {
    match kind {
        0 => Model::Fence {
            h: 2 * rng.gen_range(3..=20),
        },
        1 => Model::Wall {
            l: 4 * rng.gen_range(3..=15),
        },
        2 => Model::BoxSquare {
            s: *[12, 18, 24, 30, 36].choose(rng).unwrap(),
        },
        3 => {
            let (a, b) = box_rect(rng);
            Model::BoxRect { a, b }
        }
        4 => {
            let p = rng.gen_range(1..=4);
            let m = rng.gen_range(5..=30);
            Model::Cost {
                p,
                m,
                c: p * m * m + 10 * rng.gen_range(5..=40),
            }
        }
        _ => loop {
            let r = rng.gen_range(1..=2);
            let s = r + 2 * rng.gen_range(1..=3);
            let base = ev(&Model::Profit { r, s, c: 0 }.poly(), s);
            let c = (20 - base).max(0) + rng.gen_range(0..=40);
            // The local maximum must beat the left end of the domain (P(s) > P(0)).
            if s <= 10 && s > 3 * r {
                break Model::Profit { r, s, c };
            }
        },
    }
}

/// `max`, `min` words.
fn extremum(max: bool) -> L10n {
    if max {
        tr("maximum", "máximo", "maximoa", "màxim", "máximo")
    } else {
        tr("minimum", "mínimo", "minimoa", "mínim", "mínimo")
    }
}

fn opt_explanation(m: Model) -> L10n {
    let f = m.poly();
    let (d1, d2) = (der(&f), der(&der(&f)));
    let l = m.letter();
    let roots = m.roots();
    let rlist = roots
        .iter()
        .map(|r| format!("x = {r}"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = L10n::same(format!("{l}′(x) = {} = 0 → {rlist}.", ptext(&d1)));
    let dom = m.domain();
    for &r in &roots {
        if !m.inside(r) {
            out = cat(
                &out,
                &l5(
                    format!("x = {r} is outside {dom}."),
                    format!("x = {r} está fuera de {dom}."),
                    format!("x = {r} ez dago {dom} tartean."),
                    format!("x = {r} és fora de {dom}."),
                    format!("x = {r} está fóra de {dom}."),
                ),
            );
            continue;
        }
        let v = ev(&d2, r);
        let (sign, word) = if v < 0 {
            ("<", extremum(true))
        } else {
            (">", extremum(false))
        };
        let s = format!("{l}″({r}) = {} {sign} 0 → ", int(v));
        out = cat(
            &out,
            &l5(
                format!("{s}{}.", word.en),
                format!("{s}{}.", word.es),
                format!("{s}{}.", word.eu),
                format!("{s}{}.", word.ca),
                format!("{s}{}.", word.gl),
            ),
        );
    }
    let x = m.best();
    cat(
        &out,
        &L10n::same(format!(
            "{l}({x}) = {} = {}.",
            subst(&m.body(), x),
            int(ev(&f, x))
        )),
    )
}

fn optimisation_q<R: Rng + ?Sized>(rng: &mut R, m: Model, ask_x: bool, choice: bool) -> Question {
    let f = m.poly();
    let x = m.best();
    let value = ev(&f, x);
    let l = m.letter();
    let expr = format!(
        "{l}(x) = {}, {} → {} = ?",
        m.body(),
        m.domain(),
        if ask_x { "x" } else { l }
    );
    let others: Vec<i64> = m.roots().into_iter().filter(|r| *r != x).collect();
    let mut mistakes: Vec<Ratio> = Vec::new();
    if ask_x {
        mistakes.extend(others.iter().map(|r| qi(*r)));
        mistakes.push(qi(value));
    } else {
        mistakes.push(qi(x));
        if let Model::Wall { l } = m {
            mistakes.push(qi(l * l / 16));
        }
        mistakes.extend(
            others
                .iter()
                .filter(|r| m.inside(**r))
                .map(|r| qi(ev(&f, *r))),
        );
    }
    let prompt = cat(&m.story(), &m.ask(ask_x));
    let q = num_q(
        rng,
        choice,
        Input::Integer,
        prompt,
        expr,
        qi(if ask_x { x } else { value }),
        &mistakes,
        opt_explanation(m),
    );
    match m.figure() {
        Some(fig) => q.with_figure(fig),
        None => q,
    }
}

/// `optimisation`: largest areas and volumes, smallest costs, largest profits.
pub(super) fn optimisation<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let (kind, ask_x) = match (t, rng.gen_range(0..4)) {
        (0, 0 | 1) => (0, true),
        (0, _) => (4, true),
        (1, 0) => (1, true),
        (1, 1) => (1, false),
        (1, 2) => (2, true),
        (1, _) => (4, false),
        (_, 0) => (3, rng.gen_bool(0.5)),
        (_, 1) => (2, false),
        (_, 2) => (5, rng.gen_bool(0.5)),
        _ => {
            if rng.gen_bool(0.5) {
                (1, false)
            } else {
                (0, false)
            }
        }
    };
    let m = model(rng, kind);
    optimisation_q(rng, m, ask_x, choice)
}

// ------------------------------------------------------------------ area_under_curve

fn area_prompt(curves: bool) -> L10n {
    if curves {
        tr(
            "Find the area enclosed between the two graphs.",
            "Halla el área encerrada entre las dos gráficas.",
            "Aurkitu bi grafikoen artean itxitako azalera.",
            "Troba l’àrea tancada entre les dues gràfiques.",
            "Acha a área pechada entre as dúas gráficas.",
        )
    } else {
        tr(
            "Find the area between the curve and the x-axis.",
            "Halla el área entre la curva y el eje x.",
            "Aurkitu kurbaren eta x ardatzaren arteko azalera.",
            "Troba l’àrea entre la corba i l’eix x.",
            "Acha a área entre a curva e o eixe x.",
        )
    }
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Samples of y = f(x) from `a` to `b` (41 points).
fn samples(cs: &[i64], a: f64, b: f64) -> Vec<[f64; 2]> {
    (0..=40)
        .map(|k| {
            let x = a + (b - a) * k as f64 / 40.0;
            [r2(x), r2(evf(cs, x))]
        })
        .collect()
}

fn dedup(mut v: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    v.dedup();
    v
}

/// A graph for an area question: the curve as `poly`, a second (straight) graph in `curves`,
/// the shaded `areas`; the window has no countable grid (one y tick above, one below).
pub(crate) fn area_graph(
    f: &[i64],
    g: Option<&[i64]>,
    areas: Vec<GraphArea>,
    ans: Option<Ratio>,
) -> Figure {
    let lo = areas.iter().map(|a| a.from).fold(f64::INFINITY, f64::min);
    let hi = areas.iter().map(|a| a.to).fold(f64::NEG_INFINITY, f64::max);
    let x0 = (lo.floor() as i64 - 1).min(0);
    let x1 = (hi.ceil() as i64 + 1).max(0);
    let (mut ymin, mut ymax) = (0.0f64, 0.0f64);
    for k in 0..=200 {
        let x = x0 as f64 + (x1 - x0) as f64 * k as f64 / 200.0;
        for cs in std::iter::once(f).chain(g) {
            let y = evf(cs, x);
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
    }
    let (ymin, ymax) = (ymin.floor() as i64, ymax.ceil() as i64);
    let (mut ymin, mut ymax) = (ymin.min(-1), ymax.max(1));
    // No numbered y value (window ends, the tick step) may be the answer: widen the window.
    let hit = |v: i64| ans.is_some_and(|a| a.den == 1 && a.num.abs() == v as i128);
    while hit(ymax) || hit(-ymin) {
        if hit(ymax) {
            ymax += 1;
        }
        if hit(-ymin) {
            ymin -= 1;
        }
    }
    let y_step = ymax.max(-ymin);
    let curves = g
        .map(|g| {
            vec![GraphCurve {
                // (Two points draw a line; cycle 48: g may be a parabola.)
                points: if g.len() <= 2 {
                    vec![
                        [x0 as f64, r2(evf(g, x0 as f64))],
                        [x1 as f64, r2(evf(g, x1 as f64))],
                    ]
                } else {
                    samples(g, x0 as f64, x1 as f64)
                },
            }]
        })
        .unwrap_or_default();
    Figure::Graph {
        x_range: [x0, x1],
        y_range: [ymin, ymax],
        x_step: 1,
        y_step,
        poly: Some(f.iter().map(|c| *c as f64).collect()),
        points: vec![],
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves,
        areas,
        borders: vec![],
    }
}

/// The region between y = f and the x-axis from `a` to `b` (no root strictly inside).
pub(crate) fn axis_area(f: &[i64], a: f64, b: f64) -> GraphArea {
    let mut pts = samples(f, a, b);
    pts.push([r2(b), 0.0]);
    pts.push([r2(a), 0.0]);
    GraphArea {
        from: a,
        to: b,
        points: dedup(pts),
    }
}

/// The region between y = upper and y = lower from `a` to `b`.
pub(crate) fn between_area(upper: &[i64], lower: &[i64], a: f64, b: f64) -> GraphArea {
    let mut pts = samples(upper, a, b);
    let mut low = samples(lower, a, b);
    low.reverse();
    pts.extend(low);
    GraphArea {
        from: a,
        to: b,
        points: dedup(pts),
    }
}

/// `F(x) = …; ∫_a^b (f) dx = F(b) − F(a) = v`.
fn integral_line(f: &[i64], a: i64, b: i64) -> (String, Ratio) {
    let fa = anti(f);
    let v = sub(at(&fa, qi(b)), at(&fa, qi(a)));
    (
        format!(
            "∫_{}^{} ({}) dx = F({}) − F({}) = {}",
            int(a),
            int(b),
            ptext(f),
            int(b),
            int(a),
            rs(v)
        ),
        v,
    )
}

/// Easiest: the curve stays above the axis.
fn area_above<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let f: Cs = if rng.gen_bool(0.6) {
        vec![rng.gen_range(0..=6), 0, rng.gen_range(1..=3)]
    } else {
        vec![rng.gen_range(1..=6), rng.gen_range(1..=4)]
    };
    let a = rng.gen_range(0..=2);
    let b = a + rng.gen_range(1..=3);
    let fa = anti(&f);
    let (fb, fl) = (at(&fa, qi(b)), at(&fa, qi(a)));
    let ans = sub(fb, fl);
    let lead = tr(
        "The curve stays above the x-axis between the limits, so the area is the definite integral.",
        "La curva está por encima del eje x entre los límites, así que el área es la integral definida.",
        "Kurba x ardatzaren gainetik dago mugen artean; beraz, azalera integral mugatua da.",
        "La corba és per sobre de l’eix x entre els límits, així que l’àrea és la integral definida.",
        "A curva está por riba do eixe x entre os límites, así que a área é a integral definida.",
    );
    let line = format!(
        "F(x) = {}; A = F({b}) − F({a}) = {} − {} = {}.",
        atext(&f),
        rs(fb),
        par_r(fl),
        rs(ans)
    );
    // Mistakes: not divided, F(b) alone, differentiated.
    let mut g = vec![0];
    g.extend(f.iter());
    let nd = qi(ev(&g, b) - ev(&g, a));
    let df = der(&f);
    let mistakes = [nd, fb, qi(ev(&df, b) - ev(&df, a))];
    num_q(
        rng,
        choice,
        Input::Fraction,
        area_prompt(false),
        format!("y = {}, {a} ≤ x ≤ {b} → A = ?", ptext(&f)),
        ans,
        &mistakes,
        cat(&lead, &L10n::same(line)),
    )
    .with_figure(area_graph(
        &f,
        None,
        vec![axis_area(&f, a as f64, b as f64)],
        Some(ans),
    ))
}

/// A parabola k(x − r)(x − s) on an interval with at most one root strictly inside.
fn area_crossing<R: Rng + ?Sized>(rng: &mut R, kmax: i64, choice: bool) -> Question {
    let (f, r, s, a, b) = loop {
        let k = nz(rng, 1, kmax);
        let r = rng.gen_range(-3..=3);
        let s = r + rng.gen_range(2..=4);
        let f = vec![k * r * s, -k * (r + s), k];
        let (a, b) = match rng.gen_range(0..3) {
            0 => (r, s),
            1 => (r - rng.gen_range(1..=2), r + rng.gen_range(1..=s - r)),
            _ => (s - rng.gen_range(1..=s - r), s + rng.gen_range(1..=2)),
        };
        if b - a <= 6 && (a, b) != (r, s) || (a, b) == (r, s) {
            break (f, r, s, a, b);
        }
    };
    let inside: Vec<i64> = [r, s].into_iter().filter(|x| a < *x && *x < b).collect();
    let mut cuts = vec![a];
    cuts.extend(inside.iter());
    cuts.push(b);
    let mut parts = Vec::new();
    let mut lines = Vec::new();
    for w in cuts.windows(2) {
        let (line, v) = integral_line(&f, w[0], w[1]);
        lines.push(line);
        parts.push(v);
    }
    let ans = parts.iter().fold(qi(0), |acc, v| add(acc, abs(*v)));
    let net = parts.iter().fold(qi(0), |acc, v| add(acc, *v));
    let fx = format!("F(x) = {}", atext(&f));
    let lead = if let Some(root) = inside.first() {
        l5(
            format!("The curve crosses the x-axis at x = {}, so split the integral there and count every part as positive.", int(*root)),
            format!("La curva corta el eje x en x = {}, así que divide la integral ahí y cuenta cada parte como positiva.", int(*root)),
            format!("Kurbak x ardatza mozten du x = {} puntuan; beraz, zatitu integrala han eta zenbatu zati bakoitza positibo gisa.", int(*root)),
            format!("La corba talla l’eix x a x = {}, així que divideix la integral allà i compta cada part com a positiva.", int(*root)),
            format!("A curva corta o eixe x en x = {}, así que divide a integral aí e conta cada parte como positiva.", int(*root)),
        )
    } else if net.num < 0 {
        tr(
            "The curve is below the x-axis between the limits: the integral is negative and the area is its opposite.",
            "La curva está por debajo del eje x entre los límites: la integral es negativa y el área es su opuesto.",
            "Kurba x ardatzaren azpitik dago mugen artean: integrala negatiboa da eta azalera haren aurkakoa.",
            "La corba és per sota de l’eix x entre els límits: la integral és negativa i l’àrea n’és l’oposat.",
            "A curva está por debaixo do eixe x entre os límites: a integral é negativa e a área é o seu oposto.",
        )
    } else {
        tr(
            "The curve stays above the x-axis between the limits, so the area is the definite integral.",
            "La curva está por encima del eje x entre los límites, así que el área es la integral definida.",
            "Kurba x ardatzaren gainetik dago mugen artean; beraz, azalera integral mugatua da.",
            "La corba és per sobre de l’eix x entre els límits, així que l’àrea és la integral definida.",
            "A curva está por riba do eixe x entre os límites, así que a área é a integral definida.",
        )
    };
    let sum = if parts.len() > 1 {
        format!(
            "A = {} = {}",
            parts
                .iter()
                .map(|v| rs(abs(*v)))
                .collect::<Vec<_>>()
                .join(" + "),
            rs(ans)
        )
    } else {
        format!("A = {}", rs(ans))
    };
    let line = format!("{fx}; {}; {sum}.", lines.join("; "));
    let mut mistakes = vec![net, abs(net), neg(ans)];
    mistakes.retain(|m| *m != ans);
    let areas = cuts
        .windows(2)
        .map(|w| axis_area(&f, w[0] as f64, w[1] as f64))
        .collect();
    num_q(
        rng,
        choice,
        Input::Fraction,
        area_prompt(false),
        format!("y = {}, {} ≤ x ≤ {} → A = ?", ptext(&f), int(a), int(b)),
        ans,
        &mistakes,
        cat(&lead, &L10n::same(line)),
    )
    .with_figure(area_graph(&f, None, areas, Some(ans)))
}

/// Hardest: a parabola and a straight line.
fn area_between<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (f, g, r, s, k) = loop {
        let k = nz(rng, 1, 1);
        let r = rng.gen_range(-3..=3);
        let s = r + rng.gen_range(1..=4);
        let (m, c) = (rng.gen_range(-3..=3), rng.gen_range(-4..=4));
        if (m, c) == (0, 0) {
            continue;
        }
        let g = vec![c, m];
        let f = addp(&g, &[k * r * s, -k * (r + s), k]);
        break (f, g, r, s, k);
    };
    // f − g = k(x − r)(x − s): with k > 0 the line is above between the roots.
    let (upper, lower) = if k > 0 { (&g, &f) } else { (&f, &g) };
    let h = addp(upper, &lower.iter().map(|c| -c).collect::<Vec<_>>());
    let (line_h, ans) = integral_line(&h, r, s);
    let up = ptext(upper);
    let lead = l5(
        format!("The graphs meet where {} = {}: at x = {} and x = {}. In between, y = {up} is the upper graph, so integrate (upper − lower).", ptext(&f), ptext(&g), int(r), int(s)),
        format!("Las gráficas se cortan donde {} = {}: en x = {} y x = {}. Entre ellas, y = {up} es la gráfica de arriba, así que integra (arriba − abajo).", ptext(&f), ptext(&g), int(r), int(s)),
        format!("Grafikoak {} = {} denean ebakitzen dira: x = {} eta x = {} puntuetan. Tartean, y = {up} da goiko grafikoa; beraz, integratu (goikoa − behekoa).", ptext(&f), ptext(&g), int(r), int(s)),
        format!("Les gràfiques es tallen on {} = {}: a x = {} i x = {}. Entremig, y = {up} és la gràfica de dalt, així que integra (dalt − baix).", ptext(&f), ptext(&g), int(r), int(s)),
        format!("As gráficas córtanse onde {} = {}: en x = {} e x = {}. Entre elas, y = {up} é a gráfica de arriba, así que integra (arriba − abaixo).", ptext(&f), ptext(&g), int(r), int(s)),
    );
    let line = format!("F(x) = {}; A = {line_h}.", atext(&h));
    let fa = anti(&f);
    let ga = anti(&g);
    let only_f = abs(sub(at(&fa, qi(s)), at(&fa, qi(r))));
    let only_g = abs(sub(at(&ga, qi(s)), at(&ga, qi(r))));
    let mistakes = [neg(ans), only_f, only_g];
    num_q(
        rng,
        choice,
        Input::Fraction,
        area_prompt(true),
        format!("y = {}, y = {} → A = ?", ptext(&f), ptext(&g)),
        ans,
        &mistakes,
        cat(&lead, &L10n::same(line)),
    )
    .with_figure(area_graph(
        &f,
        Some(&g),
        vec![between_area(upper, lower, r as f64, s as f64)],
        Some(ans),
    ))
}

/// `area_under_curve`: areas between a curve and the x-axis, and between two graphs.
pub(super) fn area_under_curve<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, _) => area_above(rng, choice),
        (1, _) => area_crossing(rng, 1, choice),
        (_, 0) => area_crossing(rng, 2, choice),
        _ => area_between(rng, choice),
    }
}

// ------------------------------------------------------------------ differential_equations_intro

fn de_prompt(value: bool) -> L10n {
    if value {
        tr(
            "Integrate to find y, use the starting value to find C, then work out the value.",
            "Integra para hallar y, usa el valor inicial para hallar C y después calcula el valor.",
            "Integratu y aurkitzeko, erabili hasierako balioa C aurkitzeko, eta kalkulatu gero balioa.",
            "Integra per trobar y, fes servir el valor inicial per trobar C i després calcula el valor.",
            "Integra para achar y, usa o valor inicial para achar C e despois calcula o valor.",
        )
    } else {
        tr(
            "Which function solves the differential equation with this starting value?",
            "¿Qué función resuelve la ecuación diferencial con este valor inicial?",
            "Zein funtziok ebazten du ekuazio diferentziala hasierako balio honekin?",
            "Quina funció resol l’equació diferencial amb aquest valor inicial?",
            "Que función resolve a ecuación diferencial con este valor inicial?",
        )
    }
}

fn integrate_lead() -> L10n {
    tr(
        "Integrate each term (x^n → x^(n + 1) ÷ (n + 1)), then use the starting value to find C:",
        "Integra cada término (x^n → x^(n + 1) ÷ (n + 1)) y usa el valor inicial para hallar C:",
        "Integratu gai bakoitza (x^n → x^(n + 1) ÷ (n + 1)), eta erabili hasierako balioa C aurkitzeko:",
        "Integra cada terme (x^n → x^(n + 1) ÷ (n + 1)) i fes servir el valor inicial per trobar C:",
        "Integra cada termo (x^n → x^(n + 1) ÷ (n + 1)) e usa o valor inicial para achar C:",
    )
}

/// `dy/dx = P, y(x0) = y0 → y(b) = ?`.
fn de_value<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (p, x0, y0, b) = loop {
        let (p, x0): (Cs, i64) = match t {
            0 => {
                let n = rng.gen_range(0..=2);
                let j = rng.gen_range(1..=if n == 2 { 3 } else { 4 });
                let mut p = vec![0; n + 1];
                p[n] = (n as i64 + 1) * j;
                (p, 0)
            }
            1 => (
                vec![
                    rng.gen_range(-5..=5),
                    2 * nz(rng, 1, 4),
                    3 * rng.gen_range(-2..=2),
                ],
                *[1, -1, 2].choose(rng).unwrap(),
            ),
            _ => (
                vec![rng.gen_range(-5..=5), rng.gen_range(-4..=4), nz(rng, 1, 3)],
                *[0, 1, 3].choose(rng).unwrap(),
            ),
        };
        let y0 = nz(rng, 1, 9);
        let b = rng.gen_range(-2..=3);
        let fa = anti(&p);
        let (fx0, fb) = (at(&fa, qi(x0)), at(&fa, qi(b)));
        let c = sub(qi(y0), fx0);
        let terms = p.iter().filter(|c| **c != 0).count();
        if b != x0 && b != 0 && fb.num != 0 && c.num != 0 && terms >= if t == 0 { 1 } else { 2 } {
            break (p, x0, y0, b);
        }
    };
    let fa = anti(&p);
    let (fx0, fb) = (at(&fa, qi(x0)), at(&fa, qi(b)));
    let c = sub(qi(y0), fx0);
    let ans = add(fb, c);
    let cline = if fx0.num == 0 {
        format!("y({}) = {} → C = {}", int(x0), int(y0), rs(c))
    } else {
        format!(
            "y({}) = {} → C = {} − {} = {}",
            int(x0),
            int(y0),
            int(y0),
            par_r(fx0),
            rs(c)
        )
    };
    let line = format!(
        "y = {} + C; {cline}; y({}) = {} + {} = {}.",
        atext(&p),
        int(b),
        rs(fb),
        par_r(c),
        rs(ans)
    );
    // Mistakes: no C, C = y0, not divided, differentiated.
    let mut g = vec![0];
    g.extend(p.iter());
    let gp = exact(&g);
    let nd = add(sub(at(&gp, qi(b)), at(&gp, qi(x0))), qi(y0));
    let dp = exact(&der(&p));
    let diff = add(sub(at(&dp, qi(b)), at(&dp, qi(x0))), qi(y0));
    let mistakes = [fb, add(fb, qi(y0)), nd, diff];
    num_q(
        rng,
        choice,
        Input::Fraction,
        de_prompt(true),
        format!(
            "dy/dx = {}, y({}) = {} → y({}) = ?",
            ptext(&p),
            int(x0),
            int(y0),
            int(b)
        ),
        ans,
        &mistakes,
        cat(&integrate_lead(), &L10n::same(line)),
    )
}

/// The choice `dy/dx = 2x + 3 → y = ?`: exactly one choice has the right-hand side as its
/// derivative (any constant works, so the right one keeps a constant too).
fn de_poly_choice<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let p = if rng.gen_bool(0.5) {
        vec![nz(rng, 1, 5), 2 * nz(rng, 1, 4)]
    } else {
        vec![
            rng.gen_range(-5..=5),
            2 * rng.gen_range(-3..=3),
            3 * nz(rng, 1, 2),
        ]
    };
    // Any constant works; the right choice uses C = 0 (so it is the one answer to store).
    let mut f = vec![0];
    f.extend(p.iter().enumerate().map(|(k, v)| v / (k as i64 + 1)));
    let mut g = vec![0];
    g.extend(p.iter());
    let right = format!("y = {}", ptext(&f));
    let wrong = vec![
        format!("y = {}", ptext(&der(&p))),
        format!("y = {}", ptext(&g)),
        format!("y = {}", ptext(&p)),
    ];
    let line = format!("y = {} + C; C = 0 → {right}", ptext(&f));
    let lead = tr(
        "Integrate the right-hand side term by term (x^n → x^(n + 1) ÷ (n + 1)); any constant C works:",
        "Integra el lado derecho término a término (x^n → x^(n + 1) ÷ (n + 1)); sirve cualquier constante C:",
        "Integratu eskuineko aldea gaiz gai (x^n → x^(n + 1) ÷ (n + 1)); edozein C konstantek balio du:",
        "Integra el costat dret terme a terme (x^n → x^(n + 1) ÷ (n + 1)); serveix qualsevol constant C:",
        "Integra o lado dereito termo a termo (x^n → x^(n + 1) ÷ (n + 1)); vale calquera constante C:",
    );
    text_q(
        rng,
        tr(
            "Which function is a solution of the differential equation?",
            "¿Qué función es una solución de la ecuación diferencial?",
            "Zein funtzio da ekuazio diferentzialaren soluzio bat?",
            "Quina funció és una solució de l’equació diferencial?",
            "Que función é unha solución da ecuación diferencial?",
        ),
        format!("dy/dx = {} → y = ?", ptext(&p)),
        right,
        wrong,
        cat(&lead, &L10n::same(line)),
    )
}

/// The choice `dy/dx = 3y, y(0) = 5 → y = ?`.
fn de_exp_choice<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (k, a) = loop {
        let k: i64 = *[2, 3, 4, 5, -2, -3, -4].choose(rng).unwrap();
        let a: i64 = *[2, 3, 4, 5, 6, 8, 10, 20, 50, 100].choose(rng).unwrap();
        if a != k.abs() {
            break (k, a);
        }
    };
    let right = format!("y = {a}{}", e_pow(k, 0));
    let wrong = vec![
        format!("y = {}{}", coef(k), e_pow(a, 0)),
        format!(
            "y = {a} {} {}x",
            if k < 0 { MINUS } else { "+" },
            coef(k.abs())
        ),
        format!("y = {a}e^x"),
    ];
    let lead = tr(
        "A rate proportional to y means exponential change: dy/dx = ky has the solution y = y(0)·e^(kx).",
        "Un ritmo proporcional a y significa cambio exponencial: dy/dx = ky tiene la solución y = y(0)·e^(kx).",
        "y-ren proportzionala den abiadurak aldaketa esponentziala esan nahi du: dy/dx = ky ekuazioaren soluzioa y = y(0)·e^(kx) da.",
        "Un ritme proporcional a y vol dir canvi exponencial: dy/dx = ky té la solució y = y(0)·e^(kx).",
        "Un ritmo proporcional a y significa cambio exponencial: dy/dx = ky ten a solución y = y(0)·e^(kx).",
    );
    let line = format!("k = {}, y(0) = {a} → {right}", int(k));
    text_q(
        rng,
        de_prompt(false),
        format!("dy/dx = {}y, y(0) = {a} → y = ?", coef(k)),
        right,
        wrong,
        cat(&lead, &L10n::same(line)),
    )
}

/// `differential_equations_intro`: dy/dx = f(x) with a starting value, dy/dx = ky.
pub(super) fn differential_equations_intro<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..2)) {
        (0, _) => de_value(rng, 0, choice),
        (1, _) if choice => de_exp_choice(rng),
        (1, _) => de_value(rng, 1, false),
        (_, 0) if choice => de_poly_choice(rng),
        (_, _) if choice => de_exp_choice(rng),
        _ => de_value(rng, 2, false),
    }
}

// ------------------------------------------------------------------ lesson figures

/// The `area_under_curve` lesson figure: y = x^2 − 4 from 0 to 3, split at x = 2.
pub(crate) fn lesson_area_graph() -> Figure {
    let f = [-4, 0, 1];
    area_graph(
        &f,
        None,
        vec![axis_area(&f, 0.0, 2.0), axis_area(&f, 2.0, 3.0)],
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_window_never_numbers_the_answer() {
        // y = x^2 + 2 on [1, 4] has area 27 and the curve reaches 18 + 1; y = 2x + 2 on [0, 2]
        // has area 8: the window top (and the tick step) used to be that number.
        for (f, a, b, ans) in [([2, 0, 1], 1.0, 4.0, 27), ([2, 2, 0], 0.0, 2.0, 8)] {
            {
                let fig = area_graph(&f, None, vec![axis_area(&f, a, b)], Some(qi(ans)));
                let Figure::Graph {
                    y_range, y_step, ..
                } = fig
                else {
                    panic!()
                };
                for v in [y_range[0], y_range[1], y_step, -y_step] {
                    assert_ne!(v.abs(), ans, "{f:?} {y_range:?} {y_step}");
                }
            }
        }
        // A window whose natural top is the answer is widened.
        let f = [0, 0, 1];
        let natural = area_graph(&f, None, vec![axis_area(&f, 0.0, 3.0)], None);
        let Figure::Graph { y_range, .. } = natural else {
            panic!()
        };
        let top = y_range[1] as i128;
        let fig = area_graph(
            &f,
            None,
            vec![axis_area(&f, 0.0, 3.0)],
            Some(qi(top as i64)),
        );
        let Figure::Graph {
            y_range, y_step, ..
        } = fig
        else {
            panic!()
        };
        assert!(y_range[1] as i128 != top && y_step as i128 != top);
    }

    #[test]
    fn helpers_write_the_notation() {
        assert_eq!(product_text(&[0, 0, 1], &[-1, 3]), "x^2(3x − 1)");
        assert_eq!(product_text(&[1, 2], &[-3, 1]), "(2x + 1)(x − 3)");
        assert_eq!(product_text(&[0, 1], &[-5, 2]), "x(2x − 5)");
        assert_eq!(e_pow(3, 0), "e^(3x)");
        assert_eq!(e_pow(-2, -1), "e^(−2x − 1)");
        assert_eq!(e_pow(1, 0), "e^x");
        assert_eq!(coef(-2), "−2");
        assert_eq!(coef(1), "");
        assert_eq!(atext(&[1, 0, 1]), "x^3/3 + x");
        assert_eq!(atext(&[0, -4, 3]), "x^3 − 2x^2");
        assert_eq!(subst("x(60 − 2x)", 15), "15 × (60 − 2 × 15)");
        assert_eq!(
            subst("x(24 − 2x)(9 − 2x)", 2),
            "2 × (24 − 2 × 2) × (9 − 2 × 2)"
        );
        assert_eq!(subst("x(30 − 2x)^2", 5), "5 × (30 − 2 × 5)^2");
        assert_eq!(
            subst("−x^3 + 15x^2 − 48x + 10", 8),
            "−8^3 + 15 × 8^2 − 48 × 8 + 10"
        );
    }

    #[test]
    fn models_have_whole_optima_inside_the_domain() {
        let mut rng = <rand::rngs::StdRng as rand::SeedableRng>::seed_from_u64(1);
        for kind in 0..6 {
            for _ in 0..200 {
                let m = model(&mut rng, kind);
                let f = m.poly();
                let d = der(&f);
                for r in m.roots() {
                    assert_eq!(ev(&d, r), 0, "{m:?}");
                }
                let x = m.best();
                assert!(m.inside(x), "{m:?}");
                assert!(ev(&f, x) > 0, "{m:?}");
                // The body text is the same polynomial.
                let body = crate::diagnosis::poly::parse(&m.body()).unwrap();
                assert_eq!(body, exact(&f), "{m:?}");
            }
        }
    }
}
