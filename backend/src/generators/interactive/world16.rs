//! Interactive variants of world 16 (cycle 30): match set operations with their results,
//! statements with their truth-table columns, matrix entries with their values and 2 × 2
//! matrices with their determinants.

use super::{distinct, match_q, size};
use crate::diagnosis::logicmat::{
    column_text, det, letters, localize_tf, mat_mul, mat_text, mi, parse_lf, parse_se, rows,
    set_text, subscript, Mex, Mx, Sem, Set,
};
use crate::diagnosis::{n, rs};
use crate::generators::{tier, tr, Question};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

fn random_set<R: Rng + ?Sized>(rng: &mut R, u: i64) -> Set {
    let mut all: Vec<i64> = (1..=u).collect();
    all.shuffle(rng);
    let k = rng.gen_range(3..=5);
    all.into_iter().take(k).collect()
}

/// sets_venn: `A ∪ B` ↔ `{1, 2, 3, 5}`.
pub(in crate::generators) fn sets<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    let u: Set = (1..=10).collect();
    let comp = t > 0;
    let ops: &[&str] = if comp {
        &["A ∪ B", "A ∩ B", "A ∖ B", "B ∖ A", "A′", "B′"]
    } else {
        &["A ∪ B", "A ∩ B", "A ∖ B", "B ∖ A"]
    };
    let k = size(t, 3, 4);
    loop {
        let (a, b) = (random_set(rng, 10), random_set(rng, 10));
        let mut env = BTreeMap::new();
        env.insert('A', a.clone());
        env.insert('B', b.clone());
        let val = |s: &str| {
            parse_se(s)
                .and_then(|e| e.eval(&|c| env.get(&c).cloned(), &u))
                .unwrap_or_default()
        };
        let mut chosen: Vec<&str> = ops.to_vec();
        chosen.shuffle(rng);
        let mut pairs: Vec<(String, String, String)> = Vec::new();
        for o in chosen {
            let r = set_text(&val(o));
            if pairs.len() < k && !pairs.iter().any(|p| p.1 == r) {
                pairs.push((o.to_string(), r.clone(), format!("{o} = {r}")));
            }
        }
        if pairs.len() < k {
            continue;
        }
        let with_u = pairs.iter().any(|p| p.0.contains('′'));
        let expr = if with_u {
            format!(
                "U = {}, A = {}, B = {}",
                set_text(&u),
                set_text(&a),
                set_text(&b)
            )
        } else {
            format!("A = {}, B = {}", set_text(&a), set_text(&b))
        };
        return match_q(
            rng,
            tr(
                "Match each operation with its result.",
                "Relaciona cada operación con su resultado.",
                "Lotu eragiketa bakoitza bere emaitzarekin.",
                "Relaciona cada operació amb el seu resultat.",
                "Relaciona cada operación co seu resultado.",
            ),
            expr,
            tr(
                "Element by element:",
                "Elemento a elemento:",
                "Elementuz elementu:",
                "Element a element:",
                "Elemento a elemento:",
            ),
            pairs,
        );
    }
}

/// logic_truth_tables: `p → q` ↔ `T, F, T, T`.
pub(in crate::generators) fn logic<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    let pool = [
        "p ∧ q",
        "p ∨ q",
        "p → q",
        "q → p",
        "p ↔ q",
        "¬(p ∨ q)",
        "¬(p ∧ q)",
        "p ∧ ¬q",
        "¬p ∨ q",
        "¬p ∧ q",
        "¬p → ¬q",
        "(p ∨ q) ∧ ¬p",
    ];
    let vars = ['p', 'q'];
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| pool.choose(r).copied().unwrap_or("p ∧ q"),
        |s| {
            parse_lf(s)
                .map(|f| f.column(&vars, Sem::default()))
                .unwrap_or_default()
        },
    );
    let pairs = items
        .into_iter()
        .map(|s| {
            let col = parse_lf(s)
                .map(|f| column_text(&f.column(&vars, Sem::default())))
                .unwrap_or_default();
            (s.to_string(), col.clone(), format!("{s}: {col}"))
        })
        .collect();
    let order: Vec<String> = rows(2)
        .iter()
        .map(|r| {
            let v: Vec<&str> = r.iter().map(|b| if *b { "T" } else { "F" }).collect();
            format!("({})", v.join(", "))
        })
        .collect();
    let mut q = match_q(
        rng,
        tr(
            "Match each statement with its truth-table column (rows in the order shown).",
            "Relaciona cada enunciado con su columna de la tabla de verdad (filas en el orden indicado).",
            "Lotu enuntziatu bakoitza bere egia-taulako zutabearekin (errenkadak adierazitako ordenan).",
            "Relaciona cada enunciat amb la seva columna de la taula de veritat (files en l’ordre indicat).",
            "Relaciona cada enunciado coa súa columna da táboa de verdade (filas na orde indicada).",
        ),
        format!("(p, q) = {}", order.join(", ")),
        tr(
            "Row by row:",
            "Fila a fila:",
            "Errenkadaz errenkada:",
            "Fila a fila:",
            "Fila a fila:",
        ),
        pairs,
    );
    // Explanations write each language's truth letters.
    if let Some(e) = q.explanation.take() {
        let (t, f) = (letters(true), letters(false));
        q.explanation = Some(L10n::new(
            localize_tf(&e.en, t[0], f[0]),
            localize_tf(&e.es, t[1], f[1]),
            localize_tf(&e.eu, t[2], f[2]),
            localize_tf(&e.ca, t[3], f[3]),
            localize_tf(&e.gl, t[4], f[4]),
        ));
    }
    q
}

fn rand_mat<R: Rng + ?Sized>(rng: &mut R, hi: i64) -> Mx {
    let mut v = || {
        let x = rng.gen_range(1..=hi);
        if rng.gen_bool(0.5) {
            x
        } else {
            -x
        }
    };
    let rows: Vec<Vec<i64>> = (0..2).map(|_| (0..2).map(|_| v()).collect()).collect();
    mi(&rows)
}

fn entry_prompt() -> crate::l10n::L10n {
    tr(
        "Match each entry with its value.",
        "Relaciona cada entrada con su valor.",
        "Lotu elementu bakoitza bere balioarekin.",
        "Relaciona cada element amb el seu valor.",
        "Relaciona cada elemento co seu valor.",
    )
}

/// Entries `(e)ᵢⱼ` with distinct values (as many as possible, at least 3).
fn entry_pairs<R: Rng + ?Sized>(
    rng: &mut R,
    a: &Mx,
    b: &Mx,
    exprs: &[Mex],
    k: usize,
) -> Vec<(String, String, String)> {
    let mut all: Vec<(String, String)> = Vec::new();
    for e in exprs {
        if let Some(m) = e.apply(a, Some(b)) {
            for (i, row) in m.iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    all.push((format!("({}){}", e.text(), subscript(i + 1, j + 1)), rs(*v)));
                }
            }
        }
    }
    all.shuffle(rng);
    let mut out: Vec<(String, String, String)> = Vec::new();
    for (l, v) in all {
        if out.len() < k && !out.iter().any(|o| o.1 == v || o.0 == l) {
            out.push((l.clone(), v.clone(), format!("{l} = {v}")));
        }
    }
    out
}

/// matrix_operations: `(A + B)₁₁` ↔ `3`.
pub(in crate::generators) fn matrix_operations<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let t = tier(i, n_q);
    let k = size(t, 3, 4);
    loop {
        let (a, b) = (rand_mat(rng, 6), rand_mat(rng, 6));
        let exprs = [
            Mex::Lin(1, 1),
            Mex::Lin(1, -1),
            Mex::Lin(rng.gen_range(2..=3), 0),
            Mex::Trans,
        ];
        let pairs = entry_pairs(rng, &a, &b, &exprs, k);
        if pairs.len() < k {
            continue;
        }
        return match_q(
            rng,
            entry_prompt(),
            format!("A = {}, B = {}", mat_text(&a), mat_text(&b)),
            tr(
                "Entry by entry:",
                "Entrada a entrada:",
                "Elementuz elementu:",
                "Element a element:",
                "Elemento a elemento:",
            ),
            pairs,
        );
    }
}

/// matrix_multiplication: `(AB)₂₁` ↔ `7`.
pub(in crate::generators) fn matrix_multiplication<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let t = tier(i, n_q);
    let k = size(t, 3, 4);
    loop {
        let (a, b) = (rand_mat(rng, 4), rand_mat(rng, 4));
        let exprs = [Mex::Prod { ab: true }, Mex::Prod { ab: false }];
        let pairs = entry_pairs(rng, &a, &b, &exprs, k);
        if pairs.len() < k || mat_mul(&a, &b) == mat_mul(&b, &a) {
            continue;
        }
        return match_q(
            rng,
            entry_prompt(),
            format!("A = {}, B = {}", mat_text(&a), mat_text(&b)),
            tr(
                "Row of the first matrix times column of the second:",
                "Fila de la primera matriz por columna de la segunda:",
                "Lehenengo matrizearen errenkada bider bigarrenaren zutabea:",
                "Fila de la primera matriu per columna de la segona:",
                "Fila da primeira matriz por columna da segunda:",
            ),
            pairs,
        );
    }
}

/// determinants_systems: `[[3, 1], [2, 4]]` ↔ `10`.
pub(in crate::generators) fn determinants<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n_q: usize,
) -> Question {
    let t = tier(i, n_q);
    let items = distinct(
        rng,
        size(t, 3, 4),
        |r| rand_mat(r, 6),
        |m| det(m).map(|d| d.num).unwrap_or(0),
    );
    let pairs = items
        .into_iter()
        .map(|m| {
            let d = det(&m).unwrap_or(crate::diagnosis::eval::int(0));
            let v = |i: usize, j: usize| m[i][j].num as i64;
            let line = format!(
                "{} × {} − {} × {} = {}",
                n(v(0, 0)),
                crate::diagnosis::par(v(1, 1)),
                crate::diagnosis::par(v(0, 1)),
                crate::diagnosis::par(v(1, 0)),
                rs(d)
            );
            (mat_text(&m), rs(d), line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each matrix with its determinant.",
            "Relaciona cada matriz con su determinante.",
            "Lotu matrize bakoitza bere determinantearekin.",
            "Relaciona cada matriu amb el seu determinant.",
            "Relaciona cada matriz co seu determinante.",
        ),
        String::new(),
        tr(
            "det [[a, b], [c, d]] = a × d − b × c:",
            "det [[a, b], [c, d]] = a × d − b × c:",
            "det [[a, b], [c, d]] = a × d − b × c:",
            "det [[a, b], [c, d]] = a × d − b × c:",
            "det [[a, b], [c, d]] = a × d − b × c:",
        ),
        pairs,
    )
}
