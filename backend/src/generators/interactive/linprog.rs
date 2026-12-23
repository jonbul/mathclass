//! Interactive variant of `linear_programming` (cycle 49): match vertices with the value of z.

use super::{match_q, size};
use crate::diagnosis::linprog::point_text;
use crate::diagnosis::n as int;
use crate::generators::{linprog, tier, tr, Question};
use rand::Rng;

/// `(4, 2)` ↔ `16`, with the function in the expression.
pub(in crate::generators) fn values<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let (z, at) = linprog::values(rng, size(tier(i, n_q), 3, 4));
    let pairs = at
        .into_iter()
        .map(|p| {
            let line = format!("{}: {}", point_text(p), z.line(p));
            (point_text(p), int(z.at(p)), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each point with the value of z there.",
            "Relaciona cada punto con el valor de z en él.",
            "Lotu puntu bakoitza z-k bertan duen balioarekin.",
            "Relaciona cada punt amb el valor que hi té z.",
            "Relaciona cada punto co valor de z nel.",
        ),
        z.text(),
        tr(
            "Put the first number in place of x and the second in place of y:",
            "Pon el primer número en lugar de x y el segundo en lugar de y:",
            "Jarri lehenengo zenbakia x-ren lekuan eta bigarrena y-ren lekuan:",
            "Posa el primer nombre en lloc de x i el segon en lloc de y:",
            "Pon o primeiro número no lugar de x e o segundo no lugar de y:",
        ),
        pairs,
    )
}
