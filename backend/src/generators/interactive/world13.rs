//! Interactive variants of world 13 (cycle 27): match lines with their slopes
//! (line_equations), vector calculations with their results (vectors_basic) and vectors with
//! their lengths (vector_length_dot).

use super::{distinct, match_q, size};
use crate::generators::world13::{combo_text, line_text, pt};
use crate::generators::{int, tier, tr, Question};
use rand::seq::SliceRandom;
use rand::Rng;

/// line_equations: match lines `y = mx + b` with their slopes.
pub(in crate::generators) fn line_equations<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let lines = distinct(
        rng,
        size(t, 3, 4),
        |r| {
            let m = *[-5, -4, -3, -2, -1, 1, 2, 3, 4, 5].choose(r).unwrap();
            (m, r.gen_range(-6..=6))
        },
        |l| l.0,
    );
    let pairs = lines
        .iter()
        .map(|&(m, b)| {
            let l = line_text(m, b);
            let line = format!("{l} → m = {}", int(m));
            (l, int(m), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each line with its slope.",
            "Relaciona cada recta con su pendiente.",
            "Lotu zuzen bakoitza bere maldarekin.",
            "Relaciona cada recta amb el seu pendent.",
            "Relaciona cada recta coa súa pendente.",
        ),
        String::new(),
        tr(
            "The slope is the number before x:",
            "La pendiente es el número que multiplica a x:",
            "Malda x-ren aurreko zenbakia da:",
            "El pendent és el nombre que multiplica la x:",
            "A pendente é o número que multiplica a x:",
        ),
        pairs,
    )
}

/// vectors_basic: match calculations with u and v with their results.
pub(in crate::generators) fn vectors_basic<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let pick = |r: &mut R| loop {
        let u = (r.gen_range(-5..=5), r.gen_range(-5..=5));
        let v = (r.gen_range(-5..=5), r.gen_range(-5..=5));
        if u.0 != 0 && u.1 != 0 && v.0 != 0 && v.1 != 0 && u != v {
            break (u, v);
        }
    };
    let ops: &[(i64, i64)] = if t == 0 {
        &[(1, 1), (1, -1), (2, 0), (0, 2)]
    } else {
        &[
            (1, 1),
            (1, -1),
            (-1, 1),
            (2, 0),
            (2, 1),
            (1, -2),
            (3, 0),
            (2, -1),
        ]
    };
    let count = size(t, 3, 4);
    let (u, v, chosen) = loop {
        let (u, v) = pick(rng);
        let mut ops: Vec<(i64, i64)> = ops.to_vec();
        ops.shuffle(rng);
        let mut chosen: Vec<((i64, i64), (i64, i64))> = Vec::new();
        for (a, b) in ops {
            let r = (a * u.0 + b * v.0, a * u.1 + b * v.1);
            if !chosen.iter().any(|c| c.1 == r) && chosen.len() < count {
                chosen.push(((a, b), r));
            }
        }
        if chosen.len() == count {
            break (u, v, chosen);
        }
    };
    let pairs = chosen
        .iter()
        .map(|&((a, b), r)| {
            let l = combo_text(a, b);
            let line = format!("{l} = {}", pt(r));
            (l, pt(r), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each calculation with its vector.",
            "Relaciona cada cálculo con su vector.",
            "Lotu kalkulu bakoitza bere bektorearekin.",
            "Relaciona cada càlcul amb el seu vector.",
            "Relaciona cada cálculo co seu vector.",
        ),
        format!("u = {}, v = {}", pt(u), pt(v)),
        tr(
            "Work coordinate by coordinate:",
            "Calcula coordenada a coordenada:",
            "Kalkulatu koordenatuz koordenatu:",
            "Fes-ho coordenada a coordenada:",
            "Calcula coordenada a coordenada:",
        ),
        pairs,
    )
}

/// vector_length_dot: match vectors with their lengths (whole lengths).
pub(in crate::generators) fn vector_length_dot<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    const BASE: [(i64, i64); 8] = [
        (3, 4),
        (6, 8),
        (5, 12),
        (8, 6),
        (12, 5),
        (8, 15),
        (9, 12),
        (4, 3),
    ];
    let vecs = distinct(
        rng,
        size(t, 3, 4),
        |r| {
            let (a, b) = if r.gen_ratio(1, 5) {
                (0, r.gen_range(2..=9))
            } else {
                *BASE.choose(r).unwrap()
            };
            let sx = if r.gen_bool(0.5) { 1 } else { -1 };
            let sy = if r.gen_bool(0.5) { 1 } else { -1 };
            let (a, b) = if r.gen_bool(0.5) { (a, b) } else { (b, a) };
            (a * sx, b * sy)
        },
        |v: &(i64, i64)| v.0 * v.0 + v.1 * v.1,
    );
    let pairs = vecs
        .iter()
        .map(|&(x, y)| {
            let s = x * x + y * y;
            let r = (s as f64).sqrt().round() as i64;
            let line = format!("|{}| = √{s} = {r}", pt((x, y)));
            (pt((x, y)), r.to_string(), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each vector with its length.",
            "Relaciona cada vector con su módulo.",
            "Lotu bektore bakoitza bere moduluarekin.",
            "Relaciona cada vector amb el seu mòdul.",
            "Relaciona cada vector co seu módulo.",
        ),
        String::new(),
        tr(
            "|(x, y)| = √(x^2 + y^2):",
            "|(x, y)| = √(x^2 + y^2):",
            "|(x, y)| = √(x^2 + y^2):",
            "|(x, y)| = √(x^2 + y^2):",
            "|(x, y)| = √(x^2 + y^2):",
        ),
        pairs,
    )
}
