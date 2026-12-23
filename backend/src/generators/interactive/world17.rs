//! Interactive variants of world 17 (cycle 46): match equations of degree 3 with their solutions,
//! biquadratic equations with how many real solutions they have, and rational equations with the
//! value x cannot take.

use super::{match_q, size};
use crate::diagnosis::n as int;
use crate::generators::world17::{count_biquad, factors, from_roots, set};
use crate::generators::world9::{lf, nz, ptext};
use crate::generators::{tier, tr, Question};
use rand::seq::SliceRandom;
use rand::Rng;

/// higher_degree_equations: `x(x − 2)(x + 3) = 0` ↔ `{−3, 0, 2}`.
pub(in crate::generators) fn solutions<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let t = tier(i, n_q);
    // Variations of the same numbers, so that every sign counts.
    let (a, b) = loop {
        let (a, b) = (rng.gen_range(1..=6), rng.gen_range(1..=6));
        if a != b {
            break (a, b);
        }
    };
    let mut all: Vec<[i64; 3]> = vec![[0, a, b], [0, -a, b], [0, a, -b], [0, -a, -b]];
    all.shuffle(rng);
    let pairs = all
        .into_iter()
        .take(size(t, 3, 4))
        .map(|mut r| {
            r.sort_unstable();
            let f = factors(&r);
            // Later in the session the equation is not factorised.
            let (left, line) = if t == 0 {
                (format!("{f} = 0"), format!("{f} = 0: {}", set(&r)))
            } else {
                let p = ptext(&from_roots(&r));
                (format!("{p} = 0"), format!("{p} = {f}: {}", set(&r)))
            };
            (left, set(&r), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each equation with its solutions.",
            "Relaciona cada ecuación con sus soluciones.",
            "Lotu ekuazio bakoitza bere soluzioekin.",
            "Relaciona cada equació amb les seves solucions.",
            "Relaciona cada ecuación coas súas solucións.",
        ),
        String::new(),
        tr(
            "Each factor equal to 0 gives one solution:",
            "Cada factor igualado a 0 da una solución:",
            "Faktore bakoitza 0-rekin berdinduta soluzio bat lortzen da:",
            "Cada factor igualat a 0 dona una solució:",
            "Cada factor igualado a 0 dá unha solución:",
        ),
        pairs,
    )
}

/// biquadratic_equations: `x^4 − 5x^2 + 4 = 0` ↔ `4`.
pub(in crate::generators) fn counts<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let mut ks = vec![0, 2, 3, 4];
    ks.shuffle(rng);
    let pairs = ks
        .into_iter()
        .take(size(tier(i, n_q), 3, 4))
        .map(|k| {
            let b = count_biquad(rng, k);
            let line = format!("{}, {}: {k}", b.eq(), b.t_text());
            (b.eq(), k.to_string(), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each equation with its number of different real solutions.",
            "Relaciona cada ecuación con su número de soluciones reales distintas.",
            "Lotu ekuazio bakoitza bere soluzio erreal desberdinen kopuruarekin.",
            "Relaciona cada equació amb el seu nombre de solucions reals diferents.",
            "Relaciona cada ecuación co seu número de solucións reais distintas.",
        ),
        String::new(),
        tr(
            "With t = x^2, a positive t gives two solutions, t = 0 gives one and a negative t none:",
            "Con t = x^2, una t positiva da dos soluciones, t = 0 da una y una t negativa, ninguna:",
            "t = x^2 eginda, t positibo batek bi soluzio ematen ditu, t = 0 baliokoak bat eta t negatibo batek bat ere ez:",
            "Amb t = x^2, una t positiva dona dues solucions, t = 0 en dona una i una t negativa, cap:",
            "Con t = x^2, unha t positiva dá dúas solucións, t = 0 dá unha e unha t negativa, ningunha:",
        ),
        pairs,
    )
}

/// rational_equations: `(x + 3)/(x − 2) = 4` ↔ `2`.
pub(in crate::generators) fn excluded<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let (a, b) = loop {
        let (a, b) = (rng.gen_range(1..=9), rng.gen_range(1..=9));
        if a != b {
            break (a, b);
        }
    };
    let mut vals = vec![a, -a, b, -b];
    vals.shuffle(rng);
    let pairs = vals
        .into_iter()
        .take(size(tier(i, n_q), 3, 4))
        .map(|v| {
            let top = loop {
                let c = nz(rng, 1, 9);
                if c != -v {
                    break c;
                }
            };
            let den = lf(1, -v);
            let eq = format!("{}/{den} = {}", lf(1, top), rng.gen_range(2..=6));
            (eq, int(v), format!("{den} = 0, x = {}", int(v)))
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each equation with the value that x cannot take.",
            "Relaciona cada ecuación con el valor que x no puede tomar.",
            "Lotu ekuazio bakoitza x-k hartu ezin duen balioarekin.",
            "Relaciona cada equació amb el valor que x no pot prendre.",
            "Relaciona cada ecuación co valor que x non pode tomar.",
        ),
        String::new(),
        tr(
            "The denominator cannot be 0:",
            "El denominador no puede ser 0:",
            "Izendatzailea ezin da 0 izan:",
            "El denominador no pot ser 0:",
            "O denominador non pode ser 0:",
        ),
        pairs,
    )
}
