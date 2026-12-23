//! Interactive variants of world 18 (cycle 48): match functions with their domains, limits with
//! their values and functions with their asymptote far away.

use super::{match_q, size};
use crate::diagnosis::functions::{Rat, MINUS_INF, PLUS_INF};
use crate::diagnosis::n as int;
use crate::generators::world9::{lf, nz, ptext};
use crate::generators::{tier, tr, Question};
use rand::seq::SliceRandom;
use rand::Rng;

/// function_domain: √(x − 3) ↔ x ≥ 3, with the same number everywhere.
pub(in crate::generators) fn domains<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let a = nz(rng, 1, 7);
    let (up, down, v) = (ptext(&[-a, 1]), ptext(&[a, -1]), int(a));
    let mut all = vec![
        (format!("√({up})"), format!("x ≥ {v}"), format!("{up} ≥ 0")),
        (
            format!("√({down})"),
            format!("x ≤ {v}"),
            format!("{down} ≥ 0"),
        ),
        (format!("ln({up})"), format!("x > {v}"), format!("{up} > 0")),
        (format!("1/({up})"), format!("x ≠ {v}"), format!("{up} ≠ 0")),
    ];
    all.shuffle(rng);
    let pairs = all
        .into_iter()
        .take(size(tier(i, n_q), 3, 4))
        .map(|(f, d, why)| {
            let line = format!("{f}: {why}, {d}");
            (f, d, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each function with its domain.",
            "Relaciona cada función con su dominio.",
            "Lotu funtzio bakoitza bere definizio-eremuarekin.",
            "Relaciona cada funció amb el seu domini.",
            "Relaciona cada función co seu dominio.",
        ),
        String::new(),
        tr(
            "A root cannot have a negative number inside, a logarithm needs a positive one and a denominator cannot be 0:",
            "Una raíz no puede tener dentro un número negativo, un logaritmo necesita uno positivo y un denominador no puede ser 0:",
            "Erro batek ezin du barruan zenbaki negatiborik izan, logaritmo batek positiboa behar du eta izendatzailea ezin da 0 izan:",
            "Una arrel no pot tenir a dins un nombre negatiu, un logaritme en necessita un de positiu i un denominador no pot ser 0:",
            "Unha raíz non pode ter dentro un número negativo, un logaritmo precisa un positivo e un denominador non pode ser 0:",
        ),
        pairs,
    )
}

/// limits_infinity: the same limit x → +∞ of quotients of different degrees.
pub(in crate::generators) fn limits<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let (b, k) = (rng.gen_range(1..=3), *[2, 3, -2, -3].choose(rng).unwrap());
    let mut c = || nz(rng, 1, 6);
    let f = |num: &[i64], den: &[i64]| Rat::from_ints(num, den).text();
    let mut all = vec![
        (f(&[c(), b], &[c(), 0, 1]), "0".to_string()),
        (f(&[c(), 0, k * b], &[c(), 0, b]), int(k)),
        (f(&[c(), 0, b], &[c(), 1]), PLUS_INF.to_string()),
        (f(&[c(), 0, -b], &[c(), 1]), MINUS_INF.to_string()),
    ];
    all.shuffle(rng);
    let pairs = all
        .into_iter()
        .take(size(tier(i, n_q), 3, 4))
        .map(|(f, v)| {
            let left = format!("lim x→{PLUS_INF} {f}");
            let line = format!("{f} → {v}");
            (left, v, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each limit with its value.",
            "Relaciona cada límite con su valor.",
            "Lotu limite bakoitza bere balioarekin.",
            "Relaciona cada límit amb el seu valor.",
            "Relaciona cada límite co seu valor.",
        ),
        String::new(),
        tr(
            "Compare the degrees. Higher on top: infinite, with the sign of the quotient; equal: divide the coefficients of the terms of highest degree; higher at the bottom: 0:",
            "Compara los grados. Mayor arriba: infinito, con el signo del cociente; iguales: se dividen los coeficientes de los términos de mayor grado; mayor abajo: 0:",
            "Alderatu mailak. Goikoa handiagoa bada: infinitua, zatiduraren zeinuarekin; berdinak badira: maila handieneko gaien koefizienteak zatitu; behekoa handiagoa bada: 0:",
            "Compara els graus. Més alt a dalt: infinit, amb el signe del quocient; iguals: es divideixen els coeficients dels termes de grau més alt; més alt a baix: 0:",
            "Compara os graos. Maior arriba: infinito, co signo do cociente; iguais: divídense os coeficientes dos termos de maior grao; maior abaixo: 0:",
        ),
        pairs,
    )
}

/// asymptotes: a function ↔ its horizontal or oblique asymptote, all with the same denominator.
pub(in crate::generators) fn asymptotes<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let c = nz(rng, 1, 5);
    let k = rng.gen_range(1..=4);
    let r = nz(rng, 1, 5);
    let den = [-c, 1];
    // k + r/(x − c), x + k + r/(x − c), r/(x − c), −k + r/(x − c).
    let ends: [[i64; 2]; 4] = [[k, 0], [k, 1], [0, 0], [-k, 0]];
    let mut all: Vec<(String, String, String)> = ends
        .iter()
        .map(|[n, m]| {
            let num = [r - n * c, n - m * c, *m];
            let f = Rat::from_ints(&num, &den).text();
            let end = format!("y = {}", ptext(&[*n, *m]));
            let line = if [*n, *m] == [0, 0] {
                format!("{f}: {end}")
            } else {
                let sign = if r < 0 { "−" } else { "+" };
                let (quot, den) = (ptext(&[*n, *m]), lf(1, -c));
                format!("{f} = {quot} {sign} {}/{den}: {end}", r.abs())
            };
            (f, end, line)
        })
        .collect();
    all.shuffle(rng);
    all.truncate(size(tier(i, n_q), 3, 4));
    match_q(
        rng,
        tr(
            "Match each function with its horizontal or oblique asymptote.",
            "Relaciona cada función con su asíntota horizontal u oblicua.",
            "Lotu funtzio bakoitza bere asintota horizontal edo zeiharrarekin.",
            "Relaciona cada funció amb la seva asímptota horitzontal o obliqua.",
            "Relaciona cada función coa súa asíntota horizontal ou oblicua.",
        ),
        String::new(),
        tr(
            "Divide the numerator by the denominator: the quotient is the asymptote:",
            "Divide el numerador entre el denominador: el cociente es la asíntota:",
            "Zatitu zenbakitzailea izendatzaileaz: zatidura da asintota:",
            "Divideix el numerador entre el denominador: el quocient és l’asímptota:",
            "Divide o numerador entre o denominador: o cociente é a asíntota:",
        ),
        all,
    )
}
