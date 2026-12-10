//! Interactive variants of world 14 (cycle 28): match powers with their values
//! (powers_exponent_rules), logarithms with their values (log_basics) and exponential equations
//! with their solutions (exponential_equations).

use super::{distinct, match_q, size};
use crate::generators::world14::{ex, fr, log, red};
use crate::generators::{tier, tr, Question};
use rand::seq::SliceRandom;
use rand::Rng;

type R2 = (i64, i64);

fn rpow(b: i64, e: i64) -> R2 {
    let p = b.pow(e.unsigned_abs() as u32);
    if e < 0 {
        (1, p)
    } else {
        (p, 1)
    }
}

/// powers_exponent_rules: `2^(−3)` ↔ `1/8`, `27^(1/3)` ↔ `3`, `5^0` ↔ `1`.
pub(in crate::generators) fn powers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (String, R2) {
            match r.gen_range(0..3) {
                0 => {
                    let b = *[2, 3, 4, 5, 10].choose(r).unwrap();
                    let e = r.gen_range(-3..=3);
                    let e = if b >= 5 { e.clamp(-2, 2) } else { e };
                    (format!("{b}^{}", ex(e, 1)), rpow(b, e))
                }
                1 => {
                    let (root, q): (i64, i64) =
                        *[(2, 2), (3, 2), (4, 2), (5, 2), (2, 3), (3, 3), (2, 4)]
                            .choose(r)
                            .unwrap();
                    let big = root.pow(q as u32);
                    let p = *[1, -1].choose(r).unwrap();
                    (format!("{big}^{}", ex(p, q)), rpow(root, p))
                }
                _ => {
                    let (a, b): (i64, i64) = *[(1, 2), (2, 3), (3, 2), (1, 3)].choose(r).unwrap();
                    let e: i64 = *[-2, -1, 2].choose(r).unwrap();
                    let v = if e < 0 {
                        (
                            b.pow(e.unsigned_abs() as u32),
                            a.pow(e.unsigned_abs() as u32),
                        )
                    } else {
                        (a.pow(e as u32), b.pow(e as u32))
                    };
                    (format!("({a}/{b})^{}", ex(e, 1)), red(v.0, v.1))
                }
            }
        },
        |it| it.1,
    );
    let pairs = items
        .into_iter()
        .map(|(l, v)| {
            let r = fr(v.0, v.1);
            let line = format!("{l} = {r}");
            (l, r, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each power with its value.",
            "Relaciona cada potencia con su valor.",
            "Lotu berretura bakoitza bere balioarekin.",
            "Relaciona cada potència amb el seu valor.",
            "Relaciona cada potencia co seu valor.",
        ),
        String::new(),
        tr(
            "A negative exponent turns the number over; 1/n is the n-th root:",
            "Un exponente negativo da la vuelta al número; 1/n es la raíz n-ésima:",
            "Berretzaile negatiboak zenbakia irauli egiten du; 1/n n-garren erroa da:",
            "Un exponent negatiu gira el nombre; 1/n és l’arrel n-èsima:",
            "Un expoñente negativo dálle a volta ao número; 1/n é a raíz n-ésima:",
        ),
        pairs,
    )
}

/// log_basics: `log₂ 8` ↔ `3`, `log₉ 3` ↔ `1/2`.
pub(in crate::generators) fn logs<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (String, R2) {
            let b = *[2, 3, 4, 5, 9, 10].choose(r).unwrap();
            let max = if b <= 3 { 5 } else { 3 };
            match r.gen_range(0..4) {
                0 if b == 4 || b == 9 => {
                    let root = if b == 4 { 2 } else { 3 };
                    (log(b, &root.to_string()), (1, 2))
                }
                1 => {
                    let k = r.gen_range(1..=2);
                    (log(b, &format!("(1/{})", b.pow(k as u32))), (-k, 1))
                }
                _ => {
                    let k = r.gen_range(0..=max);
                    (log(b, &b.pow(k as u32).to_string()), (k, 1))
                }
            }
        },
        |it| it.1,
    );
    let pairs = items
        .into_iter()
        .map(|(l, v)| {
            let r = fr(v.0, v.1);
            let line = format!("{l} = {r}");
            (l, r, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each logarithm with its value.",
            "Relaciona cada logaritmo con su valor.",
            "Lotu logaritmo bakoitza bere balioarekin.",
            "Relaciona cada logaritme amb el seu valor.",
            "Relaciona cada logaritmo co seu valor.",
        ),
        String::new(),
        tr(
            "The logarithm is the exponent that turns the base into the number:",
            "El logaritmo es el exponente que convierte la base en el número:",
            "Logaritmoa oinarria zenbaki bihurtzen duen berretzailea da:",
            "El logaritme és l’exponent que converteix la base en el nombre:",
            "O logaritmo é o expoñente que converte a base no número:",
        ),
        pairs,
    )
}

/// exponential_equations: `2^x = 8` ↔ `3`, `3^x = 1/9` ↔ `−2`.
pub(in crate::generators) fn equations<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (String, R2) {
            let b = *[2, 3, 5, 10].choose(r).unwrap();
            let max = if b <= 3 { 5 } else { 3 };
            let x = if t == 0 {
                r.gen_range(1..=max)
            } else {
                r.gen_range(-2..=max)
            };
            let (p, q) = rpow(b, x);
            (format!("{b}^x = {}", fr(p, q)), (x, 1))
        },
        |it| it.1,
    );
    let pairs = items
        .into_iter()
        .map(|(l, v)| {
            let r = fr(v.0, v.1);
            let line = format!("{l} → x = {r}");
            (l, r, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each equation with its solution x.",
            "Relaciona cada ecuación con su solución x.",
            "Lotu ekuazio bakoitza bere x soluzioarekin.",
            "Relaciona cada equació amb la seva solució x.",
            "Relaciona cada ecuación coa súa solución x.",
        ),
        String::new(),
        tr(
            "Write the number as a power of the base:",
            "Escribe el número como potencia de la base:",
            "Idatzi zenbakia oinarriaren berretura gisa:",
            "Escriu el nombre com a potència de la base:",
            "Escribe o número como potencia da base:",
        ),
        pairs,
    )
}
