//! Interactive variants of world 15 (cycle 29): match products with their derivatives
//! (product_quotient_rule), powers of brackets with their derivatives (chain_rule) and
//! definite integrals with their values (area_under_curve).

use super::{distinct, match_q, size};
use crate::generators::world15::{br, der, ev, mulp, product_text, pw};
use crate::generators::world9::ptext;
use crate::generators::{int, tier, tr, Question};
use rand::Rng;

/// product_quotient_rule: `x^2(3x − 1)` ↔ `9x^2 − 2x`, `(2x + 1)(x − 3)` ↔ `4x − 5`.
pub(in crate::generators) fn products<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (Vec<i64>, Vec<i64>) {
            let v = vec![r.gen_range(-5..=5), r.gen_range(1..=4)];
            if r.gen_bool(0.5) {
                let k = r.gen_range(1..=2);
                let mut u = vec![0; k + 1];
                u[k] = 1;
                (u, v)
            } else {
                (vec![r.gen_range(-5..=5), r.gen_range(1..=3)], v)
            }
        },
        |it| ptext(&der(&mulp(&it.0, &it.1))),
    );
    let pairs = items
        .into_iter()
        .map(|(u, v)| {
            let l = product_text(&u, &v);
            let d = ptext(&der(&mulp(&u, &v)));
            let line = format!(
                "({})·{} + {}·({}) = {d}",
                ptext(&der(&u)),
                br(&v),
                product_text_left(&u),
                ptext(&der(&v))
            );
            (l, d, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each function with its derivative.",
            "Relaciona cada función con su derivada.",
            "Lotu funtzio bakoitza bere deribatuarekin.",
            "Relaciona cada funció amb la seva derivada.",
            "Relaciona cada función coa súa derivada.",
        ),
        String::new(),
        tr(
            "Product rule, f′ = u′·v + u·v′:",
            "Regla del producto, f′ = u′·v + u·v′:",
            "Biderkaduraren erregela, f′ = u′·v + u·v′:",
            "Regla del producte, f′ = u′·v + u·v′:",
            "Regra do produto, f′ = u′·v + u·v′:",
        ),
        pairs,
    )
}

/// `x^2`, `(2x + 1)`: the first factor as written next to a dot.
fn product_text_left(u: &[i64]) -> String {
    let t = ptext(u);
    if t.contains(' ') {
        format!("({t})")
    } else {
        t
    }
}

/// chain_rule: `(2x + 1)^3` ↔ `6(2x + 1)^2`.
pub(in crate::generators) fn chain<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (i64, i64, u32) {
            let a = r.gen_range(2..=5);
            let b = super::super::world9::nz(r, 1, 6);
            (a, b, r.gen_range(2..=5))
        },
        |it| *it,
    );
    let pairs = items
        .into_iter()
        .map(|(a, b, n)| {
            let base = br(&[b, a]);
            let l = pw(&base, n);
            let d = format!("{}{}", a * n as i64, pw(&base, n - 1));
            let line = format!("{l} → {n}{} × {a} = {d}", pw(&base, n - 1));
            (l, d, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each function with its derivative.",
            "Relaciona cada función con su derivada.",
            "Lotu funtzio bakoitza bere deribatuarekin.",
            "Relaciona cada funció amb la seva derivada.",
            "Relaciona cada función coa súa derivada.",
        ),
        String::new(),
        tr(
            "Chain rule: bring the power down, lower it by one, multiply by the derivative of the bracket:",
            "Regla de la cadena: baja el exponente, réstale uno y multiplica por la derivada del paréntesis:",
            "Katearen erregela: jaitsi berretzailea, kendu bat eta biderkatu parentesiaren deribatuaz:",
            "Regla de la cadena: baixa l’exponent, que disminueix en u, i multiplica per la derivada del parèntesi:",
            "Regra da cadea: baixa o expoñente, réstalle un e multiplica pola derivada da paréntese:",
        ),
        pairs,
    )
}

/// area_under_curve: `∫_0^2 (3x^2) dx` ↔ `8`.
pub(in crate::generators) fn integrals<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (Vec<i64>, i64, i64) {
            // F with whole coefficients, so the integrand is F′ and the value whole.
            let big = r.gen_range(1..=2);
            let mut f = vec![0, r.gen_range(-3..=4)];
            if big == 2 {
                f.push(r.gen_range(-2..=2));
                f.push(r.gen_range(1..=1));
            } else {
                f.push(r.gen_range(1..=3));
            }
            let a = r.gen_range(-1..=1);
            let b = a + r.gen_range(1..=3);
            (f, a, b)
        },
        |it| ev(&it.0, it.2) - ev(&it.0, it.1),
    );
    let pairs = items
        .into_iter()
        .map(|(f, a, b)| {
            let p = der(&f);
            let l = format!("∫_{}^{} ({}) dx", int(a), int(b), ptext(&p));
            let (fb, fa) = (ev(&f, b), ev(&f, a));
            let v = int(fb - fa);
            let line = format!(
                "{l} = [{}] = {} − {} = {v}",
                ptext(&f),
                int(fb),
                if fa < 0 {
                    format!("({})", int(fa))
                } else {
                    int(fa)
                }
            );
            (l, v, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each integral with its value.",
            "Relaciona cada integral con su valor.",
            "Lotu integral bakoitza bere balioarekin.",
            "Relaciona cada integral amb el seu valor.",
            "Relaciona cada integral co seu valor.",
        ),
        String::new(),
        tr(
            "Integrate, then work out F(upper) − F(lower):",
            "Integra y calcula F(superior) − F(inferior):",
            "Integratu, eta kalkulatu F(goikoa) − F(behekoa):",
            "Integra i calcula F(superior) − F(inferior):",
            "Integra e calcula F(superior) − F(inferior):",
        ),
        pairs,
    )
}
