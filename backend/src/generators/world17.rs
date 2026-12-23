//! World 17 (cycle 46): algebra III. Systems of three linear equations, Ruffini's rule, equations
//! of degree 3 and 4, biquadratic, rational and irrational equations and non-linear systems
//! (docs/API.md "World 17 notation"). Every question has one right answer: with several solutions
//! the prompt or the expression says which one is asked.

use super::world9::{lf, lin_in, nz, ptext, sentences};
use super::{choice_q, int, par, ranked_choices, tier, typed, wants_choice, Input, Question};
use crate::diagnosis::l5;
use crate::figure::Figure;
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

// ------------------------------------------------------------------ shared helpers

/// A linear expression in `letters`: `2x − y + 3z` (zero terms left out).
pub(crate) fn lin(cs: &[i64], letters: &str) -> String {
    let mut s = String::new();
    for (c, l) in cs.iter().zip(letters.chars()).filter(|(c, _)| **c != 0) {
        let sign = match (s.is_empty(), *c < 0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        };
        s.push_str(sign);
        if c.abs() != 1 {
            s.push_str(&c.abs().to_string());
        }
        s.push(l);
    }
    s
}

/// `x = −3, x = 2`.
fn sols_text(roots: &[i64]) -> String {
    roots
        .iter()
        .map(|r| format!("x = {}", int(*r)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `{−3, 0, 2}`.
pub(super) fn set(roots: &[i64]) -> String {
    let v: Vec<String> = roots.iter().map(|r| int(*r)).collect();
    format!("{{{}}}", v.join(", "))
}

/// "The solutions are x = −3, x = 2" / "The only real solution is x = 2".
fn the_solutions(roots: &[i64]) -> L10n {
    let s = sols_text(roots);
    if roots.len() == 1 {
        return l5!(
            "The only real solution is {s}",
            "La única solución real es {s}",
            "Soluzio erreal bakarra {s} da",
            "L’única solució real és {s}",
            "A única solución real é {s}",
        );
    }
    l5!(
        "The real solutions are {s}",
        "Las soluciones reales son {s}",
        "Soluzio errealak {s} dira",
        "Les solucions reals són {s}",
        "As solucións reais son {s}",
    )
}

/// Coefficients (ascending) of the product of (x − r).
pub(super) fn from_roots(roots: &[i64]) -> Vec<i64> {
    roots.iter().fold(vec![1], |p, r| mul(&p, &[-r, 1]))
}

fn mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

fn at(p: &[i64], x: i64) -> i64 {
    p.iter().rev().fold(0, |v, c| v * x + c)
}

/// A typed whole number, or (when `choice`) four choices: the answer, typical mistakes, slips.
fn num_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    ans: i64,
    mistakes: &[i64],
    explanation: L10n,
) -> Question {
    if !choice {
        return typed(
            Input::Integer,
            prompt,
            expression,
            ans.to_string(),
            Some(explanation),
        );
    }
    let cands = mistakes
        .iter()
        .copied()
        .chain([ans + 1, ans - 1, ans + 2, ans - 2])
        .map(int)
        .collect();
    let choices = ranked_choices(rng, &ans.to_string(), cands);
    choice_q(
        prompt,
        expression,
        choices,
        ans.to_string(),
        Some(explanation),
    )
}

/// A choice question about an expression: the answer and three typical mistakes, shuffled.
fn text_q<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    expression: String,
    ans: String,
    mistakes: Vec<String>,
    explanation: L10n,
) -> Question {
    let mut out = vec![ans.clone()];
    for m in mistakes {
        if out.len() < 4 && !out.contains(&m) {
            out.push(m);
        }
    }
    out.shuffle(rng);
    choice_q(prompt, expression, out, ans, Some(explanation))
}

fn solve_prompt() -> L10n {
    l5!(
        "Solve the equation",
        "Resuelve la ecuación",
        "Ebatzi ekuazioa",
        "Resol l’equació",
        "Resolve a ecuación",
    )
}

/// "Solve the equation. Give the largest / smallest solution."
pub(super) fn extreme_prompt(big: bool) -> L10n {
    if big {
        l5!(
            "Solve the equation. Give the largest solution",
            "Resuelve la ecuación. Escribe la solución mayor",
            "Ebatzi ekuazioa. Idatzi soluzio handiena",
            "Resol l’equació. Escriu la solució més gran",
            "Resolve a ecuación. Escribe a solución maior",
        )
    } else {
        l5!(
            "Solve the equation. Give the smallest solution",
            "Resuelve la ecuación. Escribe la solución menor",
            "Ebatzi ekuazioa. Idatzi soluzio txikiena",
            "Resol l’equació. Escriu la solució més petita",
            "Resolve a ecuación. Escribe a solución menor",
        )
    }
}

fn count_prompt() -> L10n {
    l5!(
        "How many different real solutions does the equation have?",
        "¿Cuántas soluciones reales distintas tiene la ecuación?",
        "Zenbat soluzio erreal desberdin ditu ekuazioak?",
        "Quantes solucions reals diferents té l’equació?",
        "Cantas solucións reais distintas ten a ecuación?",
    )
}

fn set_prompt() -> L10n {
    l5!(
        "Solve the equation. Which are all its real solutions?",
        "Resuelve la ecuación. ¿Cuáles son todas sus soluciones reales?",
        "Ebatzi ekuazioa. Zein dira soluzio erreal guztiak?",
        "Resol l’equació. Quines són totes les solucions reals?",
        "Resolve a ecuación. Cales son todas as súas solucións reais?",
    )
}

/// The largest or smallest of `roots` (ascending) of `equation`.
fn extreme_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    equation: String,
    roots: &[i64],
    how: L10n,
) -> Question {
    let big = rng.gen_bool(0.5);
    let (first, last) = (roots[0], roots[roots.len() - 1]);
    let (ans, other) = if big { (last, first) } else { (first, last) };
    let mut slips = vec![other, -ans];
    slips.extend(roots.iter().filter(|r| **r != ans));
    let expl = sentences(&[how, the_solutions(roots)]);
    num_q(
        rng,
        choice,
        extreme_prompt(big),
        equation,
        ans,
        &slips,
        expl,
    )
}

/// Which set holds all the solutions?
fn set_q<R: Rng + ?Sized>(
    rng: &mut R,
    equation: String,
    roots: &[i64],
    mut mistakes: Vec<Vec<i64>>,
    how: L10n,
) -> Question {
    // Slips to fill up: one root a little off.
    let mut off = roots.to_vec();
    *off.last_mut().expect("roots") += 1;
    mistakes.push(off.clone());
    off[0] -= 1;
    mistakes.push(off);
    let expl = sentences(&[how, the_solutions(roots)]);
    let wrong = mistakes
        .into_iter()
        .map(|mut m| {
            m.sort_unstable();
            m.dedup();
            set(&m)
        })
        .collect();
    text_q(rng, set_prompt(), equation, set(roots), wrong, expl)
}

fn negated(roots: &[i64]) -> Vec<i64> {
    roots.iter().map(|r| -r).collect()
}

/// `n` different roots from ±[1, hi], ascending; never two opposite ones when `apart`.
fn some_roots<R: Rng + ?Sized>(rng: &mut R, n: usize, hi: i64, apart: bool) -> Vec<i64> {
    let mut v: Vec<i64> = Vec::new();
    while v.len() < n {
        let r = nz(rng, 1, hi);
        if !v.contains(&r) && !(apart && v.contains(&-r)) {
            v.push(r);
        }
    }
    v.sort_unstable();
    v
}

// ------------------------------------------------------------------ linear_systems_three

/// `a·x + b·y + c·z = d`.
type Eq3 = [i64; 4];

fn eq3(e: &Eq3) -> String {
    format!("{} = {}", lin(&e[..3], "xyz"), int(e[3]))
}

/// The left side with the known values written in: `x + 2 × 3 − (−1)`.
fn put_in(e: &Eq3, unknown: usize, vals: &[i64; 3]) -> String {
    let mut s = lin(&[e[unknown]], &"xyz"[unknown..=unknown]);
    for k in (0..3).filter(|k| *k != unknown && e[*k] != 0) {
        let sign = if e[k] < 0 { "−" } else { "+" };
        let v = match e[k].abs() {
            1 => par(vals[k]),
            c => format!("{c} × {}", par(vals[k])),
        };
        s.push_str(&format!(" {sign} {v}"));
    }
    format!("{s} = {}", int(e[3]))
}

fn system_prompt() -> L10n {
    l5!(
        "Solve the system of equations",
        "Resuelve el sistema de ecuaciones",
        "Ebatzi ekuazio-sistema",
        "Resol el sistema d’equacions",
        "Resolve o sistema de ecuacións",
    )
}

fn system_text(eqs: &[Eq3]) -> String {
    eqs.iter().map(eq3).collect::<Vec<_>>().join(", ")
}

/// Ask one unknown of a system with the solution `v`.
fn unknown_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    eqs: &[Eq3],
    v: [i64; 3],
    ask: usize,
    how: L10n,
) -> Question {
    let letter = ["x", "y", "z"][ask];
    let sol = format!("x = {}, y = {}, z = {}", int(v[0]), int(v[1]), int(v[2]));
    let end = l5!(
        "The solution is {sol}",
        "La solución es {sol}",
        "Soluzioa {sol} da",
        "La solució és {sol}",
        "A solución é {sol}",
    );
    let others: Vec<i64> = (0..3)
        .filter(|k| *k != ask)
        .map(|k| v[k])
        .chain([-v[ask]])
        .collect();
    num_q(
        rng,
        choice,
        system_prompt(),
        format!("{} → {letter} = ?", system_text(eqs)),
        v[ask],
        &others,
        sentences(&[how, end]),
    )
}

/// Three different values, none of them 0.
fn three_values<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> [i64; 3] {
    loop {
        let v = [0; 3].map(|_| rng.gen_range(lo..=hi));
        if v[0] != v[1] && v[1] != v[2] && v[0] != v[2] && !v.contains(&0) {
            return v;
        }
    }
}

fn rhs(c: [i64; 3], v: &[i64; 3]) -> Eq3 {
    [c[0], c[1], c[2], c[0] * v[0] + c[1] * v[1] + c[2] * v[2]]
}

/// Third equation with z only, second with y and z, first with all three.
fn triangular<R: Rng + ?Sized>(rng: &mut R, choice: bool, easy: bool) -> Question {
    let (v, k) = if easy {
        (three_values(rng, 1, 8), 1)
    } else {
        (three_values(rng, -5, 7), 3)
    };
    let c = if easy { 1 } else { rng.gen_range(2..=4) };
    let e3 = rhs([0, 0, c], &v);
    let e2 = rhs([0, 1, nz(rng, 1, k)], &v);
    let e1 = rhs([1, nz(rng, 1, k), nz(rng, 1, k)], &v);
    let first = if c == 1 {
        eq3(&e3)
    } else {
        format!("{}, z = {}", eq3(&e3), int(v[2]))
    };
    let work = format!(
        "{first}; {}, y = {}; {}, x = {}",
        put_in(&e2, 1, &v),
        int(v[1]),
        put_in(&e1, 0, &v),
        int(v[0])
    );
    let how = l5!(
        "Start with the equation that has one unknown and substitute upwards: {work}",
        "Empieza por la ecuación con una sola incógnita y sustituye hacia arriba: {work}",
        "Hasi ezezagun bakarra duen ekuaziotik eta ordezkatu gorantz: {work}",
        "Comença per l’equació amb una sola incògnita i substitueix cap amunt: {work}",
        "Comeza pola ecuación cunha soa incógnita e substitúe cara arriba: {work}",
    );
    let ask = usize::from(rng.gen_bool(0.35));
    unknown_q(rng, choice, &[e1, e2, e3], v, ask, how)
}

/// x + y, y + z and x + z are known: add the three equations.
fn pairs<R: Rng + ?Sized>(rng: &mut R, choice: bool, ask_sum: bool) -> Question {
    let v = three_values(rng, -4, 9);
    let mut eqs = [rhs([1, 1, 0], &v), rhs([0, 1, 1], &v), rhs([1, 0, 1], &v)];
    eqs.shuffle(rng);
    let total: i64 = v.iter().sum();
    let (d, t) = (int(2 * total), int(total));
    let how = l5!(
        "Add the three equations: 2x + 2y + 2z = {d}, so x + y + z = {t}",
        "Suma las tres ecuaciones: 2x + 2y + 2z = {d}, así que x + y + z = {t}",
        "Batu hiru ekuazioak: 2x + 2y + 2z = {d}; beraz, x + y + z = {t}",
        "Suma les tres equacions: 2x + 2y + 2z = {d}, així que x + y + z = {t}",
        "Suma as tres ecuacións: 2x + 2y + 2z = {d}, así que x + y + z = {t}",
    );
    if ask_sum {
        return num_q(
            rng,
            choice,
            l5!(
                "Find the sum of the three unknowns",
                "Halla la suma de las tres incógnitas",
                "Kalkulatu hiru ezezagunen batura",
                "Troba la suma de les tres incògnites",
                "Acha a suma das tres incógnitas",
            ),
            format!("{} → x + y + z = ?", system_text(&eqs)),
            total,
            &[2 * total, -total],
            sentences(&[how]),
        );
    }
    let ask = rng.gen_range(0..3);
    let letter = ["x", "y", "z"][ask];
    // The equation without the asked unknown.
    let known = total - v[ask];
    let line = format!("{letter} = {t} − {} = {}", par(known), int(v[ask]));
    let last = l5!(
        "Subtract the equation without {letter}: {line}",
        "Resta la ecuación en la que no está {letter}: {line}",
        "Kendu {letter} ez duen ekuazioa: {line}",
        "Resta l’equació en què no hi ha {letter}: {line}",
        "Resta a ecuación na que non está {letter}: {line}",
    );
    unknown_q(rng, choice, &eqs, v, ask, sentences_open(&[how, last]))
}

/// Sentences joined with ". " without the last full stop.
fn sentences_open(parts: &[L10n]) -> L10n {
    let mut out = parts[0].clone();
    for p in &parts[1..] {
        out = super::join(&out, ". ", p);
    }
    out
}

/// All three unknowns in every equation.
fn full_system<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let v = three_values(rng, -4, 6);
    let (e1, b, c, e2, e3) = loop {
        let e1 = rhs([1, nz(rng, 1, 1), nz(rng, 1, 2)], &v);
        let e2 = rhs([rng.gen_range(1..=3), nz(rng, 1, 3), nz(rng, 1, 3)], &v);
        let e3 = rhs([nz(rng, 1, 3), nz(rng, 1, 3), nz(rng, 1, 3)], &v);
        let less = |e: &Eq3| [0, 1, 2, 3].map(|k| e[k] - e[0] * e1[k]);
        let (b, c) = (less(&e2), less(&e3));
        // After taking x out: a real 2 × 2 system.
        if b[1] != 0 && b[2] != 0 && c[1] != 0 && c[2] != 0 && b[1] * c[2] != b[2] * c[1] {
            break (e1, b, c, e2, e3);
        }
    };
    let step = |n: usize, k: i64, e: &Eq3| {
        let sign = if k < 0 { "+" } else { "−" };
        let times = match k.abs() {
            1 => String::new(),
            k => format!("{k} × "),
        };
        format!("({n}) {sign} {times}(1): {}", eq3(e))
    };
    let work = format!("{}; {}", step(2, e2[0], &b), step(3, e3[0], &c));
    let yz = format!("y = {}, z = {}", int(v[1]), int(v[2]));
    let last = format!("{}, x = {}", put_in(&e1, 0, &v), int(v[0]));
    let how = l5!(
        "Eliminate x with the first equation: {work}. These two equations give {yz}. Substitute in the first one: {last}",
        "Elimina x con la primera ecuación: {work}. Estas dos ecuaciones dan {yz}. Sustituye en la primera: {last}",
        "Ezabatu x lehen ekuazioarekin: {work}. Bi ekuazio horiek {yz} ematen dute. Ordezkatu lehenengoan: {last}",
        "Elimina x amb la primera equació: {work}. Aquestes dues equacions donen {yz}. Substitueix a la primera: {last}",
        "Elimina x coa primeira ecuación: {work}. Estas dúas ecuacións dan {yz}. Substitúe na primeira: {last}",
    );
    let ask = rng.gen_range(0..3);
    unknown_q(rng, choice, &[e1, e2, e3], v, ask, how)
}

/// Method: which equation do you get by adding these two?
fn eliminate<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let v = three_values(rng, -4, 7);
    let gone = rng.gen_range(0..3);
    let (e, f) = loop {
        let mut e = [0; 3].map(|_| nz(rng, 1, 4));
        let mut f = [0; 3].map(|_| nz(rng, 1, 4));
        e[0] = e[0].abs();
        f[gone] = -e[gone];
        let mut sum_ok = true;
        for k in (0..3).filter(|k| *k != gone) {
            sum_ok &= e[k] + f[k] != 0 && e[k] != f[k];
        }
        let (e, f) = (rhs(e, &v), rhs(f, &v));
        if sum_ok && f[3] != 0 && e[3] != 0 {
            break (e, f);
        }
    };
    let letter = ["x", "y", "z"][gone];
    let sum = [0, 1, 2, 3].map(|k| e[k] + f[k]);
    let ans = eq3(&sum);
    // Subtracted (the unknown taken out by hand), right sides subtracted, right side of the first.
    let mut sub = [0, 1, 2, 3].map(|k| e[k] - f[k]);
    sub[gone] = 0;
    let wrong = vec![
        eq3(&sub),
        eq3(&[sum[0], sum[1], sum[2], e[3] - f[3]]),
        eq3(&[sum[0], sum[1], sum[2], e[3]]),
        eq3(&[sum[0], sum[1], sum[2], f[3]]),
    ];
    text_q(
        rng,
        l5!(
            "Add the two equations to eliminate {letter}. Which equation do you get?",
            "Suma las dos ecuaciones para eliminar {letter}. ¿Qué ecuación queda?",
            "Batu bi ekuazioak {letter} ezabatzeko. Zein ekuazio geratzen da?",
            "Suma les dues equacions per eliminar {letter}. Quina equació queda?",
            "Suma as dúas ecuacións para eliminar {letter}. Que ecuación queda?",
        ),
        system_text(&[e, f]),
        ans.clone(),
        wrong,
        sentences(&[l5!(
            "Add the terms with the same letter and the right-hand sides too; the terms with {letter} cancel out: {ans}",
            "Suma los términos con la misma letra y también los segundos miembros; los términos con {letter} se anulan: {ans}",
            "Batu letra bera duten gaiak eta baita bigarren atalak ere; {letter} duten gaiak desagertu egiten dira: {ans}",
            "Suma els termes amb la mateixa lletra i també els segons membres; els termes amb {letter} s’anul·len: {ans}",
            "Suma os termos coa mesma letra e tamén os segundos membros; os termos con {letter} anúlanse: {ans}",
        )]),
    )
}

pub(super) fn linear_systems_three<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 && rng.gen_bool(0.6) {
        return eliminate(rng);
    }
    match (t, rng.gen_range(0..3)) {
        (0, _) => triangular(rng, choice, i < 2),
        (1, 0) => triangular(rng, choice, false),
        (1, k) => pairs(rng, choice, k == 1),
        _ => full_system(rng, choice),
    }
}

// ------------------------------------------------------------------ ruffini_division

/// The columns of Ruffini's table for P ÷ (x − a): coefficients (highest first), products (none
/// under the first), sums (the last one is the remainder).
pub(crate) fn ruffini(p: &[i64], a: i64) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let top: Vec<i64> = p.iter().rev().copied().collect();
    let (mut products, mut sums) = (vec![0], vec![top[0]]);
    for (k, c) in top.iter().enumerate().skip(1) {
        products.push(a * sums[k - 1]);
        sums.push(c + products[k]);
    }
    (top, products, sums)
}

/// `(x^3 − 2x + 5) ÷ (x − 2)`.
fn division(p: &[i64], a: i64) -> String {
    format!("({}) ÷ {}", ptext(p), lf(1, -a))
}

/// "Bring down the first coefficient, multiply by a and add: …".
fn ruffini_how(p: &[i64], a: i64) -> L10n {
    let (top, products, sums) = ruffini(p, a);
    let coefs = top.iter().map(|c| int(*c)).collect::<Vec<_>>().join(", ");
    let work = (1..top.len())
        .map(|k| format!("{} + {} = {}", int(top[k]), par(products[k]), int(sums[k])))
        .collect::<Vec<_>>()
        .join("; ");
    let (a, first) = (int(a), int(top[0]));
    let lead = if top.contains(&0) {
        l5!(
            "The coefficients are {coefs} (0 for the missing term) and the number on the left is {a}",
            "Los coeficientes son {coefs} (0 en el término que falta) y el número de la izquierda es {a}",
            "Koefizienteak {coefs} dira (0 falta den gaian), eta ezkerreko zenbakia {a} da",
            "Els coeficients són {coefs} (0 al terme que falta) i el nombre de l’esquerra és {a}",
            "Os coeficientes son {coefs} (0 no termo que falta) e o número da esquerda é {a}",
        )
    } else {
        l5!(
            "The coefficients are {coefs} and the number on the left is {a}",
            "Los coeficientes son {coefs} y el número de la izquierda es {a}",
            "Koefizienteak {coefs} dira, eta ezkerreko zenbakia {a} da",
            "Els coeficients són {coefs} i el nombre de l’esquerra és {a}",
            "Os coeficientes son {coefs} e o número da esquerda é {a}",
        )
    };
    let body = l5!(
        "Bring down {first}; in each column multiply the last result by {a} and add: {work}",
        "Baja el {first}; en cada columna multiplica el último resultado por {a} y suma: {work}",
        "Jaitsi {first}; zutabe bakoitzean, biderkatu azken emaitza {a} zenbakiaz eta batu: {work}",
        "Baixa el {first}; a cada columna multiplica l’últim resultat per {a} i suma: {work}",
        "Baixa o {first}; en cada columna multiplica o último resultado por {a} e suma: {work}",
    );
    sentences_open(&[lead, body])
}

/// A dividend with small numbers all through the table: `(P, a)`.
fn dividend<R: Rng + ?Sized>(rng: &mut R, deg: usize, exact: bool) -> (Vec<i64>, i64) {
    loop {
        let a = nz(rng, 1, if deg == 2 { 5 } else { 3 });
        let mut q: Vec<i64> = (0..deg).map(|_| rng.gen_range(-5..=5)).collect();
        q[deg - 1] = rng.gen_range(1..=2);
        let r = if exact { 0 } else { nz(rng, 1, 9) };
        let mut p = mul(&q, &[-a, 1]);
        p[0] += r;
        let zeros = p.iter().filter(|c| **c == 0).count();
        if p[0] != 0 && zeros <= 1 && q[0] != 0 && p.iter().all(|c| c.abs() <= 20) {
            return (p, a);
        }
    }
}

/// The table up to the asked number, the later cells empty.
fn ruffini_figure(p: &[i64], a: i64, row: usize, col: usize) -> Figure {
    let (top, products, sums) = ruffini(p, a);
    let cell = |r: usize, k: usize, v: i64| {
        let asked = (r, k) == (row, col);
        // Filled in column by column, products before sums.
        if asked {
            "?".to_string()
        } else if (k, r) < (col, row) && (r, k) != (1, 0) {
            int(v)
        } else {
            String::new()
        }
    };
    Figure::Ruffini {
        root: a,
        rows: vec![
            top.iter().map(|c| int(*c)).collect(),
            products
                .iter()
                .enumerate()
                .map(|(k, v)| cell(1, k, *v))
                .collect(),
            sums.iter()
                .enumerate()
                .map(|(k, v)| cell(2, k, *v))
                .collect(),
        ],
    }
}

fn table_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, deg: usize) -> Question {
    let (p, a) = dividend(rng, deg, false);
    let (top, products, sums) = ruffini(&p, a);
    let col = rng.gen_range(1..top.len());
    let row = rng.gen_range(1..=2);
    let (ans, slip) = if row == 1 {
        (products[col], sums[col - 1] + a)
    } else {
        (sums[col], top[col] - products[col])
    };
    let line = if row == 1 {
        format!("{} × {} = {}", int(sums[col - 1]), par(a), int(ans))
    } else {
        format!("{} + {} = {}", int(top[col]), par(products[col]), int(ans))
    };
    let how = if row == 1 {
        l5!(
            "The numbers of the second row are products: the last result times the number on the left, {line}",
            "Los números de la segunda fila son productos: el último resultado por el número de la izquierda, {line}",
            "Bigarren errenkadako zenbakiak biderkadurak dira: azken emaitza bider ezkerreko zenbakia, {line}",
            "Els nombres de la segona fila són productes: l’últim resultat pel nombre de l’esquerra, {line}",
            "Os números da segunda fila son produtos: o último resultado polo número da esquerda, {line}",
        )
    } else {
        l5!(
            "The numbers of the last row are sums: add the two numbers of the column, {line}",
            "Los números de la última fila son sumas: suma los dos números de la columna, {line}",
            "Azken errenkadako zenbakiak baturak dira: batu zutabeko bi zenbakiak, {line}",
            "Els nombres de l’última fila són sumes: suma els dos nombres de la columna, {line}",
            "Os números da última fila son sumas: suma os dous números da columna, {line}",
        )
    };
    num_q(
        rng,
        choice,
        l5!(
            "Which number goes in place of “?” in Ruffini’s table?",
            "¿Qué número va en lugar de “?” en la tabla de Ruffini?",
            "Zein zenbaki doa “?” ikurraren lekuan Ruffiniren taulan?",
            "Quin nombre va en lloc de “?” a la taula de Ruffini?",
            "Que número vai en lugar de “?” na táboa de Ruffini?",
        ),
        division(&p, a),
        ans,
        &[slip, -ans],
        sentences(&[how]),
    )
    .with_figure(ruffini_figure(&p, a, row, col))
}

fn remainder_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, deg: usize) -> Question {
    let (p, a) = loop {
        let (p, a) = dividend(rng, deg, false);
        if at(&p, a) != at(&p, -a) {
            break (p, a);
        }
    };
    let r = at(&p, a);
    let rt = int(r);
    let end = l5!(
        "The last number is the remainder: {rt}",
        "El último número es el resto: {rt}",
        "Azken zenbakia hondarra da: {rt}",
        "L’últim nombre és el residu: {rt}",
        "O último número é o resto: {rt}",
    );
    num_q(
        rng,
        choice,
        l5!(
            "Divide with Ruffini’s rule. What is the remainder?",
            "Divide con la regla de Ruffini. ¿Cuál es el resto?",
            "Zatitu Ruffiniren erregelaz. Zein da hondarra?",
            "Divideix amb la regla de Ruffini. Quin és el residu?",
            "Divide coa regra de Ruffini. Cal é o resto?",
        ),
        division(&p, a),
        r,
        &[at(&p, -a), -r, p[0]],
        sentences(&[ruffini_how(&p, a), end]),
    )
}

fn quotient_q<R: Rng + ?Sized>(rng: &mut R, deg: usize) -> Question {
    let exact = rng.gen_bool(0.5);
    let (p, a) = dividend(rng, deg, exact);
    let text = |a: i64| {
        let (_, _, sums) = ruffini(&p, a);
        ptext(&sums[..deg].iter().rev().copied().collect::<Vec<_>>())
    };
    let ans = text(a);
    let (_, _, sums) = ruffini(&p, a);
    // The coefficients of the quotient written one degree too high.
    let mut high: Vec<i64> = sums[..deg].iter().rev().copied().collect();
    high.insert(0, 0);
    let mut slip: Vec<i64> = sums[..deg].iter().rev().copied().collect();
    slip[0] = -slip[0];
    let mut near = slip.clone();
    near[0] = sums[deg - 1] + 1;
    let end = l5!(
        "The other numbers are the coefficients of the quotient, one degree lower: {ans}",
        "Los demás números son los coeficientes del cociente, un grado menor: {ans}",
        "Gainerako zenbakiak zatiduraren koefizienteak dira, maila bat txikiagokoa: {ans}",
        "Els altres nombres són els coeficients del quocient, d’un grau menys: {ans}",
        "Os demais números son os coeficientes do cociente, un grao menor: {ans}",
    );
    let r = int(sums[deg]);
    let rem = l5!(
        "The last number is the remainder, {r}",
        "El último número es el resto, {r}",
        "Azken zenbakia hondarra da, {r}",
        "L’últim nombre és el residu, {r}",
        "O último número é o resto, {r}",
    );
    text_q(
        rng,
        l5!(
            "Divide with Ruffini’s rule. What is the quotient?",
            "Divide con la regla de Ruffini. ¿Cuál es el cociente?",
            "Zatitu Ruffiniren erregelaz. Zein da zatidura?",
            "Divideix amb la regla de Ruffini. Quin és el quocient?",
            "Divide coa regra de Ruffini. Cal é o cociente?",
        ),
        division(&p, a),
        ans.clone(),
        vec![text(-a), ptext(&high), ptext(&slip), ptext(&near)],
        sentences(&[ruffini_how(&p, a), rem, end]),
    )
}

/// Method: the number on the left of the table.
fn left_number_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, deg: usize) -> Question {
    let (p, _) = dividend(rng, deg, false);
    let a = if rng.gen_bool(0.7) {
        -rng.gen_range(1..=9)
    } else {
        rng.gen_range(1..=9)
    };
    let (d, an) = (lin_in(1, -a), int(a));
    num_q(
        rng,
        choice,
        l5!(
            "Which number do you write on the left of Ruffini’s table for this division?",
            "¿Qué número se escribe a la izquierda de la tabla de Ruffini en esta división?",
            "Zein zenbaki idazten da Ruffiniren taularen ezkerrean zatiketa honetan?",
            "Quin nombre s’escriu a l’esquerra de la taula de Ruffini en aquesta divisió?",
            "Que número se escribe á esquerda da táboa de Ruffini nesta división?",
        ),
        division(&p, a),
        a,
        &[-a, p[0]],
        sentences(&[l5!(
            "It is the number that makes the divisor 0: {d} = 0, x = {an}",
            "Es el número que anula el divisor: {d} = 0, x = {an}",
            "Zatitzailea 0 egiten duen zenbakia da: {d} = 0, x = {an}",
            "És el nombre que anul·la el divisor: {d} = 0, x = {an}",
            "É o número que anula o divisor: {d} = 0, x = {an}",
        )]),
    )
}

/// `x^3 − 2x^2 + kx − 6`: a polynomial whose coefficient of x^j is the letter k.
fn with_k(p: &[i64], j: usize) -> String {
    let mut high = p.to_vec();
    high[..=j].fill(0);
    let k = if j == 0 { "k" } else { "kx" };
    let low = match p[0] {
        _ if j == 0 => String::new(),
        c if c < 0 => format!(" − {}", -c),
        c => format!(" + {c}"),
    };
    format!("{} + {k}{low}", ptext(&high))
}

fn exact_k_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let j = rng.gen_range(0..=1);
    let (p, a) = loop {
        let (p, a) = dividend(rng, 3, true);
        // k (and what is left without it) not 0.
        if p[j] != 0 && at(&p, a) - p[j] * a.pow(j as u32) != 0 {
            break (p, a);
        }
    };
    let k = p[j];
    let rest = -k * a.pow(j as u32);
    let coef = if j == 0 { 1 } else { a };
    let (d, an) = (lf(1, -a), int(a));
    let line = format!(
        "{} {} = 0, k = {}",
        int(rest),
        match coef {
            1 => "+ k".to_string(),
            -1 => "− k".to_string(),
            c if c < 0 => format!("− {}k", -c),
            c => format!("+ {c}k"),
        },
        int(k)
    );
    num_q(
        rng,
        choice,
        l5!(
            "For which value of k is the division exact (remainder 0)?",
            "¿Para qué valor de k es exacta la división (resto 0)?",
            "Zein k baliotarako da zehatza zatiketa (hondarra 0)?",
            "Per a quin valor de k és exacta la divisió (residu 0)?",
            "Para que valor de k é exacta a división (resto 0)?",
        ),
        format!("({}) ÷ {}", with_k(&p, j), lf(1, -a)),
        k,
        &[-k, rest],
        sentences(&[l5!(
            "The remainder of dividing by {d} is the value of the polynomial at x = {an}: {line}",
            "El resto de dividir entre {d} es el valor del polinomio en x = {an}: {line}",
            "{d} polinomioaz zatitzean, hondarra polinomioak x = {an} denean duen balioa da: {line}",
            "El residu de dividir entre {d} és el valor del polinomi en x = {an}: {line}",
            "O resto de dividir entre {d} é o valor do polinomio en x = {an}: {line}",
        )]),
    )
}

/// Which of these numbers is a root of P? (P has only one real root.)
fn root_of_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (p, a) = loop {
        let a = nz(rng, 1, 3);
        let (b, c) = (rng.gen_range(-4..=4), rng.gen_range(1..=7));
        let p = mul(&[c, b, 1], &[-a, 1]);
        // x^2 + bx + c without real roots.
        if b * b < 4 * c && p.iter().filter(|c| **c == 0).count() <= 1 {
            break (p, a);
        }
    };
    let (an, pt) = (int(a), ptext(&p));
    let c0 = int(p[0]);
    num_q(
        rng,
        true,
        l5!(
            "Which of these numbers is a root of P(x)?",
            "¿Cuál de estos números es una raíz de P(x)?",
            "Zenbaki hauetatik zein da P(x) polinomioaren erroa?",
            "Quin d’aquests nombres és una arrel de P(x)?",
            "Cal destes números é unha raíz de P(x)?",
        ),
        format!("P(x) = {pt}"),
        a,
        &[-a, a + 1, p[0]],
        sentences(&[l5!(
            "A number is a root when the remainder is 0, P({an}) = 0. Whole roots are divisors of the constant term ({c0})",
            "Un número es raíz cuando el resto es 0, P({an}) = 0. Las raíces enteras son divisores del término independiente ({c0})",
            "Zenbaki bat erroa da hondarra 0 denean, P({an}) = 0. Erro osoak gai askearen zatitzaileak dira ({c0})",
            "Un nombre és arrel quan el residu és 0, P({an}) = 0. Les arrels enteres són divisors del terme independent ({c0})",
            "Un número é raíz cando o resto é 0, P({an}) = 0. As raíces enteiras son divisores do termo independente ({c0})",
        )]),
    )
}

pub(super) fn ruffini_division<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 {
        return match rng.gen_range(0..5) {
            0 | 1 => quotient_q(rng, t + 2),
            2 | 3 => root_of_q(rng),
            _ => remainder_q(rng, true, 3),
        };
    }
    match (t, rng.gen_range(0..3)) {
        (0, 0) => left_number_q(rng, choice, 2 + i % 2),
        (0, 1) => remainder_q(rng, choice, 2),
        (0, _) => table_q(rng, choice, 2 + i % 2),
        (1, 0) => table_q(rng, choice, 3),
        (1, _) => remainder_q(rng, choice, 3),
        (_, 0) => remainder_q(rng, choice, 4),
        _ => exact_k_q(rng, choice),
    }
}

// ------------------------------------------------------------------ higher_degree_equations

/// `P(x) = 0` as text.
fn zero_eq(p: &[i64]) -> String {
    format!("{} = 0", ptext(p))
}

/// The factors `x(x − 2)(x + 3)` for these roots.
pub(super) fn factors(roots: &[i64]) -> String {
    let zero = if roots.contains(&0) { "x" } else { "" };
    let rest: String = roots
        .iter()
        .filter(|r| **r != 0)
        .map(|r| lf(1, -r))
        .collect();
    format!("{zero}{rest}")
}

fn zero_product() -> L10n {
    l5!(
        "A product is 0 when one of its factors is 0",
        "Un producto es 0 cuando alguno de sus factores es 0",
        "Biderkadura bat 0 da faktoreren bat 0 denean",
        "Un producte és 0 quan algun dels seus factors és 0",
        "Un produto é 0 cando algún dos seus factores é 0",
    )
}

/// How to solve P = 0: take out x if 0 is a root, else find a root and divide with Ruffini, down
/// to a quadratic.
fn reduce_how(roots: &[i64]) -> L10n {
    let mut left = roots.to_vec();
    let mut parts = Vec::new();
    if left.contains(&0) {
        left.retain(|r| *r != 0);
        let (full, rest) = (ptext(&from_roots(roots)), ptext(&from_roots(&left)));
        parts.push(l5!(
            "Take out the common factor: {full} = x({rest}), so x = 0 is a solution",
            "Saca factor común: {full} = x({rest}), así que x = 0 es una solución",
            "Atera faktore komuna: {full} = x({rest}); beraz, x = 0 soluzio bat da",
            "Treu factor comú: {full} = x({rest}), així que x = 0 és una solució",
            "Saca factor común: {full} = x({rest}), así que x = 0 é unha solución",
        ));
    }
    while left.len() > 2 {
        // The smallest root in size: the first one you would find.
        let r = *left.iter().min_by_key(|r| (r.abs(), -**r)).expect("roots");
        let c0 = int(from_roots(&left)[0]);
        left.retain(|x| *x != r);
        let (f, q, rt) = (lf(1, -r), zero_eq(&from_roots(&left)), int(r));
        parts.push(l5!(
            "Try the divisors of the constant term ({c0}): x = {rt} is a root, and dividing by {f} with Ruffini leaves {q}",
            "Prueba con los divisores del término independiente ({c0}): x = {rt} es raíz, y al dividir entre {f} con Ruffini queda {q}",
            "Probatu gai askearen ({c0}) zatitzaileekin: x = {rt} erroa da, eta {f} faktoreaz Ruffiniren bidez zatituta {q} geratzen da",
            "Prova els divisors del terme independent ({c0}): x = {rt} és arrel, i en dividir entre {f} amb Ruffini queda {q}",
            "Proba cos divisores do termo independente ({c0}): x = {rt} é raíz, e ao dividir entre {f} con Ruffini queda {q}",
        ));
    }
    sentences_open(&parts)
}

/// Degree 3 with x as a common factor: how many solutions?
fn count_common_factor<R: Rng + ?Sized>(rng: &mut R) -> Question {
    // x^3 ∓ a^2·x (three or one) or x^3 + bx^2 / x^4 + bx^3 (two).
    let a = rng.gen_range(1..=7);
    let (p, roots, inside): (Vec<i64>, Vec<i64>, Vec<i64>) = match rng.gen_range(0..3) {
        0 => (vec![0, -a * a, 0, 1], vec![-a, 0, a], vec![-a * a, 0, 1]),
        1 => {
            let c = rng.gen_range(1..=20);
            (vec![0, c, 0, 1], vec![0], vec![c, 0, 1])
        }
        _ => {
            let r = nz(rng, 1, 9);
            let deg = rng.gen_range(3..=4);
            let mut p = vec![0; deg + 1];
            p[deg] = 1;
            p[deg - 1] = -r;
            let mut v = vec![0, r];
            v.sort_unstable();
            (p, v, vec![-r, 1])
        }
    };
    let full = ptext(&p);
    let inner = ptext(&inside);
    let out = match p.len() - inside.len() {
        1 => "x".to_string(),
        k => format!("x^{k}"),
    };
    let how = l5!(
        "Take out the common factor: {full} = {out}({inner})",
        "Saca factor común: {full} = {out}({inner})",
        "Atera faktore komuna: {full} = {out}({inner})",
        "Treu factor comú: {full} = {out}({inner})",
        "Saca factor común: {full} = {out}({inner})",
    );
    let mut parts = vec![how];
    if roots.len() == 1 {
        parts.push(l5!(
            "{inner} = 0 has no real solutions, because a square is never negative",
            "{inner} = 0 no tiene soluciones reales, porque un cuadrado nunca es negativo",
            "{inner} = 0 ekuazioak ez du soluzio errealik, karratu bat ez baita inoiz negatiboa",
            "{inner} = 0 no té solucions reals, perquè un quadrat mai no és negatiu",
            "{inner} = 0 non ten solucións reais, porque un cadrado nunca é negativo",
        ));
    }
    parts.push(the_solutions(&roots));
    num_choice_count(rng, zero_eq(&p), roots.len(), count_prompt(), parts)
}

/// "How many solutions?" with the choices 0–4.
fn num_choice_count<R: Rng + ?Sized>(
    rng: &mut R,
    equation: String,
    n: usize,
    prompt: L10n,
    parts: Vec<L10n>,
) -> Question {
    let mut pool: Vec<usize> = (0..=4).filter(|k| *k != n).collect();
    pool.shuffle(rng);
    let mut c: Vec<usize> = pool[..3].to_vec();
    c.push(n);
    c.sort_unstable();
    choice_q(
        prompt,
        equation,
        c.iter().map(usize::to_string).collect(),
        n.to_string(),
        Some(sentences(&parts)),
    )
}

/// Method: one solution is known; which equation is left?
fn equation_left<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let roots = some_roots(rng, 3, 5, true);
    let r = roots[rng.gen_range(0..3)];
    let p = from_roots(&roots);
    let left: Vec<i64> = roots.iter().copied().filter(|x| *x != r).collect();
    let q = from_roots(&left);
    let ans = zero_eq(&q);
    // Ruffini with −r (its last number forgotten), one degree too high, a sign slip.
    let (_, _, sums) = ruffini(&p, -r);
    let wrong_a: Vec<i64> = sums[..3].iter().rev().copied().collect();
    let high: Vec<i64> = std::iter::once(0).chain(q.iter().copied()).collect();
    let flip = vec![q[0], -q[1], q[2]];
    let near = vec![-q[0], q[1], q[2]];
    let (rt, f) = (int(r), lf(1, -r));
    text_q(
        rng,
        l5!(
            "x = {rt} is a solution. Divide by {f} with Ruffini. Which equation gives the other solutions?",
            "x = {rt} es una solución. Divide entre {f} con Ruffini. ¿Qué ecuación da las demás soluciones?",
            "x = {rt} soluzio bat da. Zatitu {f} faktoreaz Ruffiniren bidez. Zein ekuaziok ematen ditu gainerako soluzioak?",
            "x = {rt} és una solució. Divideix entre {f} amb Ruffini. Quina equació dona les altres solucions?",
            "x = {rt} é unha solución. Divide entre {f} con Ruffini. Que ecuación dá as demais solucións?",
        ),
        zero_eq(&p),
        ans.clone(),
        vec![zero_eq(&wrong_a), zero_eq(&high), zero_eq(&flip), zero_eq(&near)],
        sentences(&[
            ruffini_how(&p, r),
            l5!(
                "The remainder is 0 and the other numbers are the new coefficients: {ans}",
                "El resto es 0 y los demás números son los nuevos coeficientes: {ans}",
                "Hondarra 0 da, eta gainerako zenbakiak koefiziente berriak dira: {ans}",
                "El residu és 0 i els altres nombres són els nous coeficients: {ans}",
                "O resto é 0 e os demais números son os novos coeficientes: {ans}",
            ),
        ]),
    )
}

pub(super) fn higher_degree_equations<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 {
        return match rng.gen_range(0..4) {
            0 => count_common_factor(rng),
            1 | 2 => equation_left(rng),
            _ => {
                let roots = cubic_roots(rng, 4);
                let without_zero: Vec<i64> = roots.iter().copied().filter(|r| *r != 0).collect();
                set_q(
                    rng,
                    zero_eq(&from_roots(&roots)),
                    &roots,
                    vec![without_zero, negated(&roots)],
                    reduce_how(&roots),
                )
            }
        };
    }
    match (t, rng.gen_range(0..3)) {
        (0, 0) => {
            // Already factorised.
            let k = rng.gen_range(0..2);
            let mut roots = some_roots(rng, 3 - k, 9, false);
            if k == 1 {
                roots.push(0);
                roots.sort_unstable();
            }
            let eq = format!("{} = 0", factors(&roots));
            extreme_q(rng, choice, eq, &roots, zero_product())
        }
        (0, 1) if i > 1 => count_common_factor(rng),
        (0, _) => {
            let mut roots = some_roots(rng, 2, 6, false);
            roots.push(0);
            roots.sort_unstable();
            let eq = zero_eq(&from_roots(&roots));
            extreme_q(rng, choice, eq, &roots, reduce_how(&roots))
        }
        (1, _) => {
            let roots = cubic_roots(rng, 5);
            let eq = zero_eq(&from_roots(&roots));
            extreme_q(rng, choice, eq, &roots, reduce_how(&roots))
        }
        _ => {
            // Degree 4: a common factor and Ruffini, or Ruffini twice.
            let roots = loop {
                let mut v = some_roots(rng, 3, 4, false);
                v.push(if rng.gen_bool(0.5) { 0 } else { nz(rng, 1, 3) });
                v.sort_unstable();
                v.dedup();
                // Not biquadratic (x^3 and x terms), Ruffini's first root is easy.
                let p = from_roots(&v);
                if v.len() == 4 && p[3] != 0 && v.iter().any(|r| r.abs() == 1) {
                    break v;
                }
            };
            let eq = zero_eq(&from_roots(&roots));
            extreme_q(rng, choice, eq, &roots, reduce_how(&roots))
        }
    }
}

/// Three different roots, one of them ±1 or ±2 (or 0, sometimes).
fn cubic_roots<R: Rng + ?Sized>(rng: &mut R, hi: i64) -> Vec<i64> {
    loop {
        let mut v = some_roots(rng, 2, hi, false);
        v.push(if rng.gen_ratio(1, 5) {
            0
        } else {
            nz(rng, 1, 2)
        });
        v.sort_unstable();
        v.dedup();
        if v.len() == 3 {
            return v;
        }
    }
}

// ------------------------------------------------------------------ biquadratic_equations

/// `t^2 − 13t + 36 = 0`.
fn t_eq(a: i64, b: i64, c: i64) -> String {
    zero_eq(&[c, b, a]).replace('x', "t")
}

/// a·x^4 + b·x^2 + c = a(t − t1)(t − t2) with t = x^2, and its real solutions.
pub(super) struct Biquad {
    abc: [i64; 3],
    /// The values of t, larger first (`1/4` as text).
    t: [String; 2],
    roots: Vec<i64>,
}

impl Biquad {
    fn new(a: i64, t1: i64, t2: i64) -> Self {
        let (hi, lo) = (t1.max(t2), t1.min(t2));
        let mut roots: Vec<i64> = [hi, lo]
            .into_iter()
            .filter(|t| *t >= 0)
            .map(|t| (t as f64).sqrt().round() as i64)
            .flat_map(|r| [-r, r])
            .collect();
        roots.sort_unstable();
        roots.dedup();
        Self {
            abc: [a, -a * (t1 + t2), a * t1 * t2],
            t: [int(hi), int(lo)],
            roots,
        }
    }

    fn poly(&self) -> Vec<i64> {
        let [a, b, c] = self.abc;
        vec![c, 0, b, 0, a]
    }

    pub(super) fn eq(&self) -> String {
        zero_eq(&self.poly())
    }

    /// `t = 9, t = −4`.
    pub(super) fn t_text(&self) -> String {
        let mut ts = self.t.to_vec();
        ts.dedup();
        ts.iter()
            .map(|t| format!("t = {t}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Substitute, solve for t, go back to x.
    fn how(&self) -> L10n {
        let [a, b, c] = self.abc;
        let (e, [t1, t2]) = (t_eq(a, b, c), &self.t);
        if t1 == t2 {
            return l5!(
                "With t = x^2: {e}, so t = {t1}",
                "Con t = x^2: {e}, así que t = {t1}",
                "t = x^2 eginda: {e}; beraz, t = {t1}",
                "Amb t = x^2: {e}, així que t = {t1}",
                "Con t = x^2: {e}, así que t = {t1}",
            );
        }
        l5!(
            "With t = x^2: {e}, so t = {t1} or t = {t2}",
            "Con t = x^2: {e}, así que t = {t1} o t = {t2}",
            "t = x^2 eginda: {e}; beraz, t = {t1} edo t = {t2}",
            "Amb t = x^2: {e}, així que t = {t1} o t = {t2}",
            "Con t = x^2: {e}, así que t = {t1} ou t = {t2}",
        )
    }

    /// Each value of t back to x: `x^2 = 9, x = ±3`; a negative one gives nothing.
    fn back(&self) -> L10n {
        let mut parts = Vec::new();
        let mut ts = self.t.to_vec();
        ts.dedup();
        for t in &ts {
            if t.starts_with('−') {
                parts.push(l5!(
                    "x^2 = {t} has no real solutions",
                    "x^2 = {t} no tiene soluciones reales",
                    "x^2 = {t} ekuazioak ez du soluzio errealik",
                    "x^2 = {t} no té solucions reals",
                    "x^2 = {t} non ten solucións reais",
                ));
                continue;
            }
            let x = match t.as_str() {
                "0" => "0".to_string(),
                "1/4" => "±1/2".to_string(),
                t => {
                    let r = (t.parse::<f64>().unwrap_or(0.0)).sqrt().round() as i64;
                    format!("±{r}")
                }
            };
            parts.push(L10n::same(format!("x^2 = {t}, x = {x}")));
        }
        sentences_open(&parts)
    }
}

/// t = p² and t = q² (or a negative t, or 0).
fn biquad<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Biquad {
    let hi = [3, 5, 5][t];
    let p = rng.gen_range(1..=hi);
    let q = loop {
        let q = rng.gen_range(1..=hi);
        if q != p {
            break q;
        }
    };
    let a = if t == 2 && rng.gen_bool(0.6) {
        rng.gen_range(2..=3)
    } else {
        1
    };
    let other = if t >= 1 && rng.gen_bool(0.35) {
        loop {
            let m = -rng.gen_range(1..=9);
            if p * p + m != 0 {
                break m;
            }
        }
    } else {
        q * q
    };
    Biquad::new(a, p * p, other)
}

/// An equation with `n` = 0, 2, 3 or 4 real solutions, by the signs of t.
pub(super) fn count_biquad<R: Rng + ?Sized>(rng: &mut R, n: usize) -> Biquad {
    let sq = |rng: &mut R| {
        let r: i64 = rng.gen_range(1..=5);
        r * r
    };
    loop {
        let (t1, t2) = match n {
            0 => (-rng.gen_range(1..=6), -rng.gen_range(1..=6)),
            2 if rng.gen_ratio(1, 4) => {
                let t = sq(rng);
                (t, t)
            }
            2 => (sq(rng), -rng.gen_range(1..=9)),
            3 => (sq(rng), 0),
            _ => (sq(rng), sq(rng)),
        };
        // An x^2 term is always there.
        if t1 + t2 != 0 && (n == 2 || t1 != t2) {
            return Biquad::new(1, t1, t2);
        }
    }
}

fn substitution_q<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let b = biquad(rng, t);
    let [a, m, c] = b.abc;
    let ans = t_eq(a, m, c);
    let fourth = format!("{} = 0", ptext(&b.poly()).replace('x', "t"));
    let linear = zero_eq(&[c, m + a]).replace('x', "t");
    text_q(
        rng,
        l5!(
            "Substitute t = x^2. Which equation do you get?",
            "Haz el cambio t = x^2. ¿Qué ecuación se obtiene?",
            "Egin t = x^2 aldagai-aldaketa. Zein ekuazio lortzen da?",
            "Fes el canvi t = x^2. Quina equació s’obté?",
            "Fai o cambio t = x^2. Que ecuación se obtén?",
        ),
        b.eq(),
        ans.clone(),
        vec![fourth, t_eq(a, -m, c), linear, t_eq(a, c, m)],
        sentences(&[l5!(
            "x^4 is (x^2)^2 = t^2 and x^2 is t: {ans}",
            "x^4 es (x^2)^2 = t^2 y x^2 es t: {ans}",
            "x^4 = (x^2)^2 = t^2 da, eta x^2 = t da: {ans}",
            "x^4 és (x^2)^2 = t^2 i x^2 és t: {ans}",
            "x^4 é (x^2)^2 = t^2 e x^2 é t: {ans}",
        )]),
    )
}

/// The step in the middle: the values of t.
fn t_value_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, t: usize) -> Question {
    let b = biquad(rng, t);
    let big = rng.gen_bool(0.6);
    let vals = b.t.clone().map(|t| t.replace('−', "-").parse::<i64>());
    let [Ok(hi), Ok(lo)] = vals else {
        return t_value_q(rng, choice, t);
    };
    let (ans, other) = if big { (hi, lo) } else { (lo, hi) };
    let root = b.roots.last().copied().unwrap_or(0);
    let prompt = if big {
        l5!(
            "Substitute t = x^2 and solve for t. Give the larger value of t",
            "Haz el cambio t = x^2 y halla t. Escribe el valor mayor de t",
            "Egin t = x^2 aldagai-aldaketa eta kalkulatu t. Idatzi t-ren baliorik handiena",
            "Fes el canvi t = x^2 i troba t. Escriu el valor més gran de t",
            "Fai o cambio t = x^2 e acha t. Escribe o valor maior de t",
        )
    } else {
        l5!(
            "Substitute t = x^2 and solve for t. Give the smaller value of t",
            "Haz el cambio t = x^2 y halla t. Escribe el valor menor de t",
            "Egin t = x^2 aldagai-aldaketa eta kalkulatu t. Idatzi t-ren baliorik txikiena",
            "Fes el canvi t = x^2 i troba t. Escriu el valor més petit de t",
            "Fai o cambio t = x^2 e acha t. Escribe o valor menor de t",
        )
    };
    num_q(
        rng,
        choice,
        prompt,
        format!("{} → t = ?", b.eq()),
        ans,
        &[other, root, -ans],
        sentences(&[b.how()]),
    )
}

/// 4x^4 − 37x^2 + 9 = 0: t = 9 and t = 1/4 (the largest and smallest solutions are whole).
fn quarter<R: Rng + ?Sized>(rng: &mut R) -> Biquad {
    let p: i64 = rng.gen_range(1..=4);
    Biquad {
        abc: [4, -(4 * p * p + 1), p * p],
        t: [int(p * p), "1/4".into()],
        roots: vec![-p, p],
    }
}

fn biquad_extreme<R: Rng + ?Sized>(rng: &mut R, choice: bool, b: Biquad) -> Question {
    let big = rng.gen_bool(0.5);
    let r = *b.roots.last().expect("roots");
    let ans = if big { r } else { -r };
    let small = b.roots.iter().copied().find(|x| *x > 0).unwrap_or(r);
    num_q(
        rng,
        choice,
        extreme_prompt(big),
        b.eq(),
        ans,
        &[r * r, small, -ans, -small],
        sentences(&[b.how(), b.back()]),
    )
}

pub(super) fn biquadratic_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && (t == 0 || rng.gen_ratio(1, 4)) {
        return substitution_q(rng, t);
    }
    if choice && rng.gen_bool(0.5) {
        let b = biquad(rng, t);
        let r = b.roots.clone();
        let positive: Vec<i64> = r.iter().copied().filter(|x| *x > 0).collect();
        // The values of t instead of x; the root of a negative t taken as real.
        let ts: Vec<i64> =
            b.t.iter()
                .filter_map(|t| t.replace('−', "-").parse().ok())
                .collect();
        let how = sentences_open(&[b.how(), b.back()]);
        return set_q(rng, b.eq(), &r, vec![positive, ts], how);
    }
    if choice || (t == 2 && rng.gen_ratio(1, 4)) {
        let n = *[0, 2, 2, 3, 4].choose(rng).expect("counts");
        let b = count_biquad(rng, n);
        return num_choice_count(rng, b.eq(), n, count_prompt(), vec![b.how(), b.back()]);
    }
    match (t, rng.gen_range(0..3)) {
        (0, 0) | (1, 0) => t_value_q(rng, choice, t),
        (2, 0) => {
            let b = quarter(rng);
            biquad_extreme(rng, choice, b)
        }
        _ => {
            let b = biquad(rng, t);
            biquad_extreme(rng, choice, b)
        }
    }
}

// ------------------------------------------------------------------ rational_equations

/// A factor before a bracket or a letter: 1 is not written.
fn times(c: i64) -> String {
    match c {
        1 => String::new(),
        -1 => "−".into(),
        c => int(c),
    }
}

/// `6/(x − 2)`, `6/x`.
fn over(k: i64, b: i64) -> String {
    if b == 0 {
        format!("{k}/x")
    } else {
        format!("{k}/{}", lf(1, b))
    }
}

fn excluded_note(values: &[i64]) -> L10n {
    let v = values
        .iter()
        .map(|v| format!("x ≠ {}", int(*v)))
        .collect::<Vec<_>>()
        .join(", ");
    l5!(
        "A denominator can never be 0: {v}",
        "Un denominador nunca puede ser 0: {v}",
        "Izendatzaile bat ezin da inoiz 0 izan: {v}",
        "Un denominador mai no pot ser 0: {v}",
        "Un denominador nunca pode ser 0: {v}",
    )
}

fn clear_denominators(by: &str, work: &str) -> L10n {
    l5!(
        "Multiply both sides by {by}: {work}",
        "Multiplica los dos miembros por {by}: {work}",
        "Biderkatu bi atalak {by} adierazpenaz: {work}",
        "Multiplica els dos membres per {by}: {work}",
        "Multiplica os dous membros por {by}: {work}",
    )
}

/// Method: the value x cannot take.
fn excluded_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b) = loop {
        let (a, b) = (nz(rng, 1, 9), nz(rng, 1, 9));
        if a != b {
            break (a, b);
        }
    };
    let m = rng.gen_range(2..=6);
    let (den, r) = (lin_in(1, -b), int(b));
    let work = format!("{den} = 0, x = {r}");
    num_q(
        rng,
        choice,
        l5!(
            "Which value can x not take in this equation?",
            "¿Qué valor no puede tomar x en esta ecuación?",
            "Zein balio ezin du hartu x-k ekuazio honetan?",
            "Quin valor no pot prendre x en aquesta equació?",
            "Que valor non pode tomar x nesta ecuación?",
        ),
        format!("{}/{} = {m}", lf(1, -a), lf(1, -b)),
        b,
        &[-b, a, 0],
        sentences(&[l5!(
            "The denominator cannot be 0. It is 0 when {work}",
            "El denominador no puede ser 0. Vale 0 cuando {work}",
            "Izendatzailea ezin da 0 izan. 0 da kasu honetan: {work}",
            "El denominador no pot ser 0. Val 0 quan {work}",
            "O denominador non pode ser 0. Vale 0 cando {work}",
        )]),
    )
}

/// Two denominators: both excluded values, or the common denominator.
fn two_denominators<R: Rng + ?Sized>(rng: &mut R, lcd: bool) -> Question {
    let mut v = some_roots(rng, 2, 6, true);
    if rng.gen_bool(0.35) {
        v[0] = 0;
        v.sort_unstable();
    }
    let (p, q) = (rng.gen_range(1..=9), rng.gen_range(1..=9));
    let mut dens = v.clone();
    // x alone always comes first.
    dens.sort_by_key(|d| (*d != 0, *d));
    let eq = format!(
        "{} + {} = {}",
        over(p, -dens[0]),
        over(q, -dens[1]),
        rng.gen_range(1..=5)
    );
    if !lcd {
        let mut swapped = [v[0], -v[1]];
        swapped.sort_unstable();
        return text_q(
            rng,
            l5!(
                "Which values can x not take in this equation?",
                "¿Qué valores no puede tomar x en esta ecuación?",
                "Zein balio ezin ditu hartu x-k ekuazio honetan?",
                "Quins valors no pot prendre x en aquesta equació?",
                "Que valores non pode tomar x nesta ecuación?",
            ),
            eq,
            set(&v),
            vec![
                set(&sorted(negated(&v))),
                set(&swapped),
                set(&v[1..]),
                set(&v[..1]),
            ],
            sentences(&[excluded_note(&v)]),
        );
    }
    let ans = factors(&dens);
    let one = |r: i64| lin_in_x(-r);
    let sum = ptext(&[-(dens[0] + dens[1]), 2]);
    text_q(
        rng,
        l5!(
            "What is the lowest common denominator of the fractions?",
            "¿Cuál es el mínimo común denominador de las fracciones?",
            "Zein da zatikien izendatzaile komunetako txikiena?",
            "Quin és el mínim comú denominador de les fraccions?",
            "Cal é o mínimo común denominador das fraccións?",
        ),
        eq,
        ans.clone(),
        vec![one(dens[1]), sum, one(dens[0]), factors(&negated(&dens))],
        sentences(&[l5!(
            "The denominators have no common factor, so the lowest common denominator is their product: {ans}",
            "Los denominadores no tienen factores comunes, así que el mínimo común denominador es su producto: {ans}",
            "Izendatzaileek ez dute faktore komunik; beraz, izendatzaile komunetako txikiena haien biderkadura da: {ans}",
            "Els denominadors no tenen factors comuns, així que el mínim comú denominador és el seu producte: {ans}",
            "Os denominadores non teñen factores comúns, así que o mínimo común denominador é o seu produto: {ans}",
        )]),
    )
}

fn sorted(mut v: Vec<i64>) -> Vec<i64> {
    v.sort_unstable();
    v
}

/// `x + 3`, or `x` alone.
fn lin_in_x(c: i64) -> String {
    if c == 0 {
        "x".into()
    } else {
        lin_in(1, c)
    }
}

/// One solution: k/(x + b) = m, (x + a)/(x + b) = m or k/(x + a) = l/(x + b).
fn one_fraction_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, form: usize) -> Question {
    loop {
        let x = nz(rng, 1, 9);
        let (a, b) = (nz(rng, 1, 8), nz(rng, 1, 8));
        if x + b == 0 || x + a == 0 || a == b {
            continue;
        }
        let (db, da) = (lf(1, b), lf(1, a));
        let xt = int(x);
        let (eq, how, slips) = match form {
            0 => {
                let m = nz(rng, 2, 6);
                let k = m * (x + b);
                if k < 0 {
                    continue;
                }
                let work = format!(
                    "{k} = {}{db}, {} = {}, x = {xt}",
                    times(m),
                    lin_in(1, b),
                    int(x + b)
                );
                (
                    format!("{} = {}", over(k, b), int(m)),
                    clear_denominators(&db, &work),
                    vec![x + b, -x],
                )
            }
            1 => {
                // x + a = m(x + b)
                if (x + a) % (x + b) != 0 {
                    continue;
                }
                let m = (x + a) / (x + b);
                if m == 0 || m == 1 || m.abs() > 9 {
                    continue;
                }
                let work = format!(
                    "{} = {}{db}, {} = {}, x = {xt}",
                    lin_in(1, a),
                    times(m),
                    lin(&[1 - m], "x"),
                    int(m * b - a)
                );
                (
                    format!("{da}/{db} = {}", int(m)),
                    clear_denominators(&db, &work),
                    vec![-x, -b],
                )
            }
            _ => {
                // k(x + b) = l(x + a), k : l = (x + a) : (x + b)
                if (x + a) * (x + b) < 0 {
                    continue;
                }
                let g = super::gcd(x + a, x + b);
                let f = rng.gen_range(1..=3);
                let (k, l) = ((x + a).abs() / g * f, (x + b).abs() / g * f);
                if k.max(l) > 20 {
                    continue;
                }
                let work = format!(
                    "{}{db} = {}{da}, {} = {}, x = {xt}",
                    times(k),
                    times(l),
                    lin(&[k - l], "x"),
                    int(l * a - k * b)
                );
                let how = l5!(
                    "Cross-multiply: {work}",
                    "Multiplica en cruz: {work}",
                    "Biderkatu gurutzean: {work}",
                    "Multiplica en creu: {work}",
                    "Multiplica en cruz: {work}",
                );
                (
                    format!("{} = {}", over(k, a), over(l, b)),
                    how,
                    vec![-x, x + a],
                )
            }
        };
        return num_q(
            rng,
            choice,
            solve_prompt(),
            eq,
            x,
            &slips,
            sentences(&[how]),
        );
    }
}

/// x + k/x = s or k/x = x + b: two solutions.
fn x_below_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let roots = some_roots(rng, 2, 8, true);
    let (s, k) = (roots[0] + roots[1], roots[0] * roots[1]);
    let quad = zero_eq(&from_roots(&roots));
    let (eq, line) = if k > 0 {
        (
            format!("x + {k}/x = {}", int(s)),
            format!("x^2 + {k} = {}", lin(&[s], "x")),
        )
    } else {
        // −k/x = x − s
        (
            format!("{}/x = {}", -k, lin_in(1, -s)),
            format!("{} = {}", -k, ptext(&[0, -s, 1])),
        )
    };
    let how = clear_denominators("x", &format!("{line}, {quad}"));
    extreme_q(rng, choice, eq, &roots, how)
}

/// a/x + b/(x + c) = d with two whole solutions.
fn two_fractions_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    loop {
        let (a, b, d) = (
            rng.gen_range(1..=12),
            rng.gen_range(1..=12),
            rng.gen_range(1..=3),
        );
        let c = nz(rng, 1, 6);
        // d·x^2 + (dc − a − b)x − ac = 0
        let p = [-a * c, d * c - a - b, d];
        let roots: Vec<i64> = (-30..=30).filter(|x| at(&p, *x) == 0).collect();
        if roots.len() != 2 || p[1] == 0 || roots[0] == -roots[1] {
            continue;
        }
        let by = format!("x{}", lf(1, c));
        let work = format!(
            "{}{} + {} = {}{by}, {}",
            times(a),
            lf(1, c),
            lin(&[b], "x"),
            times(d),
            zero_eq(&p)
        );
        let how = clear_denominators(&by, &work);
        let eq = format!("{} + {} = {d}", over(a, 0), over(b, c));
        return extreme_q(rng, choice, eq, &roots, how);
    }
}

/// (x^2 + bx)/(x − r) = c/(x − r): r solves the quadratic but not the equation.
fn excluded_solution_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, ask_false: bool) -> Question {
    let (r, s) = loop {
        let (r, s) = (nz(rng, 1, 7), nz(rng, 1, 7));
        // c = −rs > 0 and an x term.
        if r * s < 0 && r + s != 0 {
            break (r, s);
        }
    };
    let den = lf(1, -r);
    let eq = format!("({})/{den} = {}/{den}", ptext(&[0, -(r + s), 1]), -r * s);
    let both = sorted(vec![r, s]);
    let sols = sols_text(&both);
    let line = zero_eq(&from_roots(&both));
    let (rt, st) = (int(r), int(s));
    let how = clear_denominators(&den, &format!("{line}, {sols}"));
    let check = l5!(
        "But x = {rt} makes the denominator 0, so it is not a solution; the only solution is x = {st}",
        "Pero x = {rt} anula el denominador, así que no es solución; la única solución es x = {st}",
        "Baina x = {rt} balioak izendatzailea 0 egiten du; beraz, ez da soluzioa, eta soluzio bakarra x = {st} da",
        "Però x = {rt} anul·la el denominador, així que no és solució; l’única solució és x = {st}",
        "Pero x = {rt} anula o denominador, así que non é solución; a única solución é x = {st}",
    );
    let expl = sentences(&[how, check]);
    if !ask_false {
        return num_q(rng, choice, solve_prompt(), eq, s, &[r, -s, -r], expl);
    }
    num_q(
        rng,
        choice,
        l5!(
            "Without the denominators you get {sols}. Which of the two values is not a solution of the equation?",
            "Al quitar los denominadores se obtiene {sols}. ¿Cuál de los dos valores no es solución de la ecuación?",
            "Izendatzaileak kenduta, {sols} lortzen da. Bi balioetatik zein ez da ekuazioaren soluzioa?",
            "En treure els denominadors s’obté {sols}. Quin dels dos valors no és solució de l’equació?",
            "Ao quitar os denominadores obtense {sols}. Cal dos dous valores non é solución da ecuación?",
        ),
        eq,
        r,
        &[s, -r, -s],
        expl,
    )
}

pub(super) fn rational_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 && rng.gen_bool(0.6) {
        let lcd = rng.gen_bool(0.5);
        return two_denominators(rng, lcd);
    }
    match (t, rng.gen_range(0..3)) {
        (0, 0) => excluded_q(rng, choice),
        (0, _) => one_fraction_q(rng, choice, 0),
        (1, 0) => x_below_q(rng, choice),
        (1, k) => one_fraction_q(rng, choice, k),
        (_, 0) => two_fractions_q(rng, choice),
        (_, k) => excluded_solution_q(rng, choice, k == 1),
    }
}

// ------------------------------------------------------------------ irrational_equations

/// `√(2x + 1)`.
fn root_of(a: i64, b: i64) -> String {
    format!("√{}", lf(a, b))
}

fn square_both(work: &str) -> L10n {
    l5!(
        "Square both sides: {work}",
        "Eleva al cuadrado los dos miembros: {work}",
        "Egin bi atalen karratua: {work}",
        "Eleva al quadrat els dos membres: {work}",
        "Eleva ao cadrado os dous membros: {work}",
    )
}

/// `ax = c, x = v` (only `x = v` when a = 1).
fn last_steps(a: i64, c: i64, x: i64) -> String {
    if a == 1 {
        format!("x = {}", int(x))
    } else {
        format!("{} = {}, x = {}", lin(&[a], "x"), int(c), int(x))
    }
}

/// √(ax + b) = k, or √(ax + b) + c = m (the root must be left alone first).
fn simple_root_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, isolate: bool) -> Question {
    let a = rng.gen_range(1..=3);
    let (x, b, k) = loop {
        let k: i64 = rng.gen_range(2..=8);
        let x: i64 = rng.gen_range(-5..=20);
        let b = k * k - a * x;
        if b != 0 && b.abs() <= 30 {
            break (x, b, k);
        }
    };
    let root = root_of(a, b);
    let work = format!(
        "{} = {}, {}",
        lin_in(a, b),
        k * k,
        last_steps(a, k * k - b, x)
    );
    if !isolate {
        let mut slips = vec![k * k, -x];
        // Not squared: ax + b = k.
        if (k - b) % a == 0 {
            slips.insert(0, (k - b) / a);
        }
        return num_q(
            rng,
            choice,
            solve_prompt(),
            format!("{root} = {k}"),
            x,
            &slips,
            sentences(&[square_both(&work)]),
        );
    }
    let c = nz(rng, 1, 7);
    let m = k + c;
    let sign = if c < 0 { "−" } else { "+" };
    let line = format!("{root} = {k}");
    let first = l5!(
        "First leave the root alone on one side: {line}",
        "Primero deja la raíz sola en un miembro: {line}",
        "Lehenik, utzi erroa bakarrik atal batean: {line}",
        "Primer deixa l’arrel sola en un membre: {line}",
        "Primeiro deixa a raíz soa nun membro: {line}",
    );
    let mut slips = vec![-x];
    if (m * m - c * c - b) % a == 0 {
        slips.insert(0, (m * m - c * c - b) / a);
    }
    num_q(
        rng,
        choice,
        solve_prompt(),
        format!("{root} {sign} {} = {}", c.abs(), int(m)),
        x,
        &slips,
        sentences(&[first, square_both(&work)]),
    )
}

/// √(ax + b) = √(cx + d).
fn two_roots_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b, c, d, x) = loop {
        let (a, c) = (rng.gen_range(2..=5), rng.gen_range(1..=4));
        let (b, x) = (nz(rng, 1, 15), nz(rng, 1, 9));
        let d = (a - c) * x + b;
        if a > c && d != 0 && a * x + b > 0 && d.abs() <= 30 {
            break (a, b, c, d, x);
        }
    };
    let work = format!(
        "{} = {}, {}",
        lin_in(a, b),
        lin_in(c, d),
        last_steps(a - c, d - b, x)
    );
    let v = a * x + b;
    let check = l5!(
        "Check: both roots are √{v}",
        "Comprobación: las dos raíces son √{v}",
        "Egiaztapena: bi erroak √{v} dira",
        "Comprovació: les dues arrels són √{v}",
        "Comprobación: as dúas raíces son √{v}",
    );
    num_q(
        rng,
        choice,
        solve_prompt(),
        format!("{} = {}", root_of(a, b), root_of(c, d)),
        x,
        &[-x, d - b, v],
        sentences(&[square_both(&work), check]),
    )
}

/// √(ax + b) = x + c, squared: (x − r1)(x − r2) = 0.
pub(super) struct RootLine {
    pub a: i64,
    pub b: i64,
    pub c: i64,
    /// Solutions of the squared equation, ascending.
    pub roots: [i64; 2],
}

impl RootLine {
    pub fn eq(&self) -> String {
        format!("{} = {}", root_of(self.a, self.b), lin_in_x(self.c))
    }

    /// x^2 + 2cx + c^2 (the square of the right side).
    fn square(&self) -> String {
        ptext(&[self.c * self.c, 2 * self.c, 1])
    }

    fn how(&self) -> L10n {
        let quad = zero_eq(&from_roots(&self.roots));
        square_both(&format!(
            "{} = {}, {quad}, {}",
            lin_in(self.a, self.b),
            self.square(),
            sols_text(&self.roots)
        ))
    }

    /// Both values put into the equation: `x = −2: √4 = 2, x = −2`.
    fn check(&self) -> L10n {
        let line = |x: i64| {
            let k = (x + self.c).abs();
            let sign = if x + self.c < 0 { "≠" } else { "=" };
            format!(
                "x = {}: √{} = {k} {sign} {}",
                int(x),
                k * k,
                if self.c == 0 {
                    int(x)
                } else {
                    let op = if self.c < 0 { "−" } else { "+" };
                    format!("{} {op} {}", int(x), self.c.abs())
                }
            )
        };
        let (l0, l1) = (line(self.roots[0]), line(self.roots[1]));
        l5!(
            "Check both in the equation: {l0}; {l1}",
            "Comprueba las dos en la ecuación: {l0}; {l1}",
            "Egiaztatu biak ekuazioan: {l0}; {l1}",
            "Comprova les dues a l’equació: {l0}; {l1}",
            "Comproba as dúas na ecuación: {l0}; {l1}",
        )
    }
}

/// Exactly `valid` of the two values solve the equation.
pub(super) fn root_line<R: Rng + ?Sized>(rng: &mut R, valid: usize, zero_c: bool) -> RootLine {
    loop {
        let c = if zero_c { 0 } else { nz(rng, 1, 6) };
        let r = some_roots(rng, 2, 9, false);
        let (a, b) = (r[0] + r[1] + 2 * c, c * c - r[0] * r[1]);
        let ok = r.iter().filter(|x| **x + c > 0).count();
        let zero = r.iter().any(|x| x + c == 0);
        // A false solution is always clearly false (0 = −0 would be true).
        if ok == valid && !zero && (1..=9).contains(&a) && b != 0 && b.abs() <= 40 {
            return RootLine {
                a,
                b,
                c,
                roots: [r[0], r[1]],
            };
        }
    }
}

fn false_solution_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, ask_false: bool) -> Question {
    let zero_c = rng.gen_bool(0.3);
    let e = root_line(rng, 1, zero_c);
    let [bad, good] = e.roots;
    let (bt, gt) = (int(bad), int(good));
    let end = l5!(
        "x = {bt} is false: a square root is never negative. The only solution is x = {gt}",
        "x = {bt} es falsa: una raíz cuadrada nunca es negativa. La única solución es x = {gt}",
        "x = {bt} faltsua da: erro karratu bat ez da inoiz negatiboa. Soluzio bakarra x = {gt} da",
        "x = {bt} és falsa: una arrel quadrada mai no és negativa. L’única solució és x = {gt}",
        "x = {bt} é falsa: unha raíz cadrada nunca é negativa. A única solución é x = {gt}",
    );
    let expl = sentences(&[e.how(), e.check(), end]);
    if !ask_false {
        return num_q(
            rng,
            choice,
            solve_prompt(),
            e.eq(),
            good,
            &[bad, -good, -bad],
            expl,
        );
    }
    let sols = sols_text(&e.roots);
    num_q(
        rng,
        choice,
        l5!(
            "Squaring both sides gives {sols}. Which of the two values is a false solution?",
            "Al elevar al cuadrado se obtiene {sols}. ¿Cuál de los dos valores es una solución falsa?",
            "Bi atalen karratua eginda, {sols} lortzen da. Bi balioetatik zein da soluzio faltsua?",
            "En elevar al quadrat s’obté {sols}. Quin dels dos valors és una solució falsa?",
            "Ao elevar ao cadrado obtense {sols}. Cal dos dous valores é unha solución falsa?",
        ),
        e.eq(),
        bad,
        &[good, -bad, -good],
        expl,
    )
}

/// Method: the equation after squaring (the middle term of the square!).
fn squared_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let e = root_line(rng, 1, false);
    let left = lin_in(e.a, e.b);
    let ans = format!("{left} = {}", e.square());
    let c = e.c;
    let sq = |cs: [i64; 3]| format!("{left} = {}", ptext(&cs));
    let wrong = vec![
        sq([c * c, 0, 1]),
        format!("{left} = {}", lin_in(1, c)),
        sq([c * c, c, 1]),
        sq([-c * c, 2 * c, 1]),
    ];
    let (br, s) = (lf(1, c), e.square());
    text_q(
        rng,
        l5!(
            "Square both sides. Which equation do you get?",
            "Eleva al cuadrado los dos miembros. ¿Qué ecuación se obtiene?",
            "Egin bi atalen karratua. Zein ekuazio lortzen da?",
            "Eleva al quadrat els dos membres. Quina equació s’obté?",
            "Eleva ao cadrado os dous membros. Que ecuación se obtén?",
        ),
        e.eq(),
        ans,
        wrong,
        sentences(&[l5!(
            "On the left the root disappears; on the right there is a middle term, {br}^2 = {s}",
            "A la izquierda desaparece la raíz; a la derecha hay un término central, {br}^2 = {s}",
            "Ezkerrean erroa desagertzen da; eskuinean erdiko gai bat dago, {br}^2 = {s}",
            "A l’esquerra desapareix l’arrel; a la dreta hi ha un terme central, {br}^2 = {s}",
            "Á esquerda desaparece a raíz; á dereita hai un termo central, {br}^2 = {s}",
        )]),
    )
}

fn count_root_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let n = rng.gen_range(0..=2);
    if n == 0 {
        let (a, b, k) = (rng.gen_range(1..=3), nz(rng, 1, 9), rng.gen_range(1..=9));
        let how = l5!(
            "A square root is never negative, so it can never be −{k}: there are no real solutions",
            "Una raíz cuadrada nunca es negativa, así que no puede valer −{k}: no hay soluciones reales",
            "Erro karratu bat ez da inoiz negatiboa; beraz, ezin da −{k} izan: ez dago soluzio errealik",
            "Una arrel quadrada mai no és negativa, així que no pot valer −{k}: no hi ha solucions reals",
            "Unha raíz cadrada nunca é negativa, así que non pode valer −{k}: non hai solucións reais",
        );
        let eq = format!("{} = −{k}", root_of(a, b));
        return num_choice_count(rng, eq, 0, count_prompt(), vec![how]);
    }
    let e = root_line(rng, n, false);
    let ok: Vec<i64> = e.roots.iter().copied().filter(|x| *x + e.c > 0).collect();
    let parts = vec![e.how(), e.check(), the_solutions(&ok)];
    num_choice_count(rng, e.eq(), n, count_prompt(), parts)
}

pub(super) fn irrational_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && rng.gen_bool(0.6) {
        return if t == 0 || rng.gen_bool(0.4) {
            squared_q(rng)
        } else {
            count_root_q(rng)
        };
    }
    match (t, rng.gen_range(0..3)) {
        (0, k) => simple_root_q(rng, choice, k == 2 && i > 0),
        (1, 0) => two_roots_q(rng, choice),
        (1, 1) => simple_root_q(rng, choice, true),
        (1, _) => false_solution_q(rng, choice, true),
        (_, 0) => {
            let e = root_line(rng, 2, false);
            let how = sentences_open(&[e.how(), e.check()]);
            extreme_q(rng, choice, e.eq(), &e.roots, how)
        }
        (_, k) => false_solution_q(rng, choice, k == 1),
    }
}

// ------------------------------------------------------------------ nonlinear_systems

/// "The solution asked is x = 4, y = 3".
fn pair_end(x: i64, y: i64) -> L10n {
    let s = format!("x = {}, y = {}", int(x), int(y));
    l5!(
        "The solution asked for is {s}",
        "La solución pedida es {s}",
        "Eskatutako soluzioa {s} da",
        "La solució demanada és {s}",
        "A solución pedida é {s}",
    )
}

/// Ask x or y of a system in x and y.
#[allow(clippy::too_many_arguments)]
fn xy_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    system: String,
    (x, y): (i64, i64),
    other: (i64, i64),
    how: L10n,
) -> Question {
    let ask_y = rng.gen_bool(0.5);
    let (letter, ans, slips) = if ask_y {
        ("y", y, [x, other.1, -y])
    } else {
        ("x", x, [y, other.0, -x])
    };
    num_q(
        rng,
        choice,
        system_prompt(),
        format!("{system} → {letter} = ?"),
        ans,
        &slips,
        sentences(&[how, pair_end(x, y)]),
    )
}

fn substitute(line: &str, work: &str) -> L10n {
    l5!(
        "Take {line} from the first equation and substitute it in the second: {work}",
        "Despeja {line} en la primera ecuación y sustituye en la segunda: {work}",
        "Bakandu lehen ekuazioan {line} eta ordezkatu bigarrenean: {work}",
        "Aïlla {line} a la primera equació i substitueix a la segona: {work}",
        "Despexa {line} na primeira ecuación e substitúe na segunda: {work}",
    )
}

/// `s − x` with a real minus sign.
fn s_minus_x(s: i64) -> String {
    if s == 0 {
        "−x".into()
    } else {
        format!("{} − x", int(s))
    }
}

/// x + y = s with xy = p or x^2 + y^2 = q, and x > y.
fn sum_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, squares: bool, t: usize) -> Question {
    let (lo, hi) = if t == 0 { (1, 9) } else { (-6, 9) };
    let (x, y) = loop {
        let (x, y): (i64, i64) = (rng.gen_range(lo..=hi), rng.gen_range(lo..=hi));
        if x > y && x * y != 0 && x + y != 0 {
            break (x, y);
        }
    };
    let s = x + y;
    let quad = zero_eq(&from_roots(&[x, y]));
    let line = s_minus_x(s);
    let (second, first_step) = if squares {
        let q = x * x + y * y;
        (
            format!("x^2 + y^2 = {q}"),
            format!("x^2 + ({line})^2 = {q}"),
        )
    } else {
        let p = int(x * y);
        (format!("xy = {p}"), format!("x({line}) = {p}"))
    };
    let how = substitute(
        &format!("y = {line}"),
        &format!("{first_step}, {quad}, x = {}, x = {}", int(x), int(y)),
    );
    let system = format!("x + y = {}, {second}, x > y", int(s));
    xy_q(rng, choice, system, (x, y), (y, x), how)
}

/// x ± y = s and x^2 − y^2 = d: divide.
fn difference_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let plus = rng.gen_bool(0.5);
    let (x, y) = loop {
        let (x, y): (i64, i64) = (rng.gen_range(2..=10), rng.gen_range(1..=9));
        if x > y {
            break (x, y);
        }
    };
    let (s, d) = (x + y, x - y);
    let q = x * x - y * y;
    let (given, other) = if plus {
        (format!("x + y = {s}"), format!("x − y = {q} ÷ {s} = {d}"))
    } else {
        (format!("x − y = {d}"), format!("x + y = {q} ÷ {d} = {s}"))
    };
    let twice = format!("2x = {}", 2 * x);
    let how = l5!(
        "x^2 − y^2 = (x + y)(x − y), so {other}. Add the two linear equations: {twice}",
        "x^2 − y^2 = (x + y)(x − y), así que {other}. Suma las dos ecuaciones de primer grado: {twice}",
        "x^2 − y^2 = (x + y)(x − y); beraz, {other}. Batu lehen mailako bi ekuazioak: {twice}",
        "x^2 − y^2 = (x + y)(x − y), així que {other}. Suma les dues equacions de primer grau: {twice}",
        "x^2 − y^2 = (x + y)(x − y), así que {other}. Suma as dúas ecuacións de primeiro grao: {twice}",
    );
    let system = format!("{given}, x^2 − y^2 = {q}");
    xy_q(rng, choice, system, (x, y), (-x, -y), how)
}

/// A line and a parabola: y = mx + n, y = x^2 + bx + c, with x > 0 or x < 0.
fn line_parabola_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, t: usize) -> Question {
    let (r1, r2, m, n, b) = loop {
        let (r1, r2) = (-rng.gen_range(1..=5), rng.gen_range(1..=5));
        let (m, n) = (nz(rng, 1, 3), rng.gen_range(-5..=6));
        // x^2 + bx + c − mx − n = (x − r1)(x − r2); no x term until the last questions.
        let b = m - r1 - r2;
        if (t == 2 || b == 0) && n != 0 {
            break (r1, r2, m, n, b);
        }
    };
    let c = n + r1 * r2;
    let (l, p) = (ptext(&[n, m]), ptext(&[c, b, 1]));
    let positive = rng.gen_bool(0.5);
    let x = if positive { r2 } else { r1 };
    let ox = r1 + r2 - x;
    let cond = if positive { "x > 0" } else { "x < 0" };
    let work = format!(
        "{p} = {l}, {}, x = {}, x = {}",
        zero_eq(&from_roots(&[r1, r2])),
        int(r1),
        int(r2)
    );
    let how = l5!(
        "Both expressions are y, so they are equal: {work}. Take the one with {cond}",
        "Las dos expresiones valen y, así que son iguales: {work}. Elige la que cumple {cond}",
        "Bi adierazpenak y dira; beraz, berdinak dira: {work}. Aukeratu {cond} betetzen duena",
        "Les dues expressions valen y, així que són iguals: {work}. Tria la que compleix {cond}",
        "As dúas expresións valen y, así que son iguais: {work}. Escolle a que cumpre {cond}",
    );
    let y = |x: i64| m * x + n;
    let system = format!("y = {l}, y = {p}, {cond}");
    xy_q(rng, choice, system, (x, y(x)), (ox, y(ox)), how)
}

/// x^2 + y^2 and x^2 − y^2, both unknowns positive.
fn squares_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (x, y) = loop {
        let (x, y): (i64, i64) = (rng.gen_range(1..=9), rng.gen_range(1..=9));
        if x != y {
            break (x, y);
        }
    };
    let (s, d) = (x * x + y * y, x * x - y * y);
    let (x2, y2) = (x * x, y * y);
    let twice = 2 * x2;
    let how = l5!(
        "Add the two equations: 2x^2 = {twice}, x^2 = {x2}, and then y^2 = {s} − {x2} = {y2}. Both unknowns are positive",
        "Suma las dos ecuaciones: 2x^2 = {twice}, x^2 = {x2}, y entonces y^2 = {s} − {x2} = {y2}. Las dos incógnitas son positivas",
        "Batu bi ekuazioak: 2x^2 = {twice}, x^2 = {x2}, eta orduan y^2 = {s} − {x2} = {y2}. Bi ezezagunak positiboak dira",
        "Suma les dues equacions: 2x^2 = {twice}, x^2 = {x2}, i llavors y^2 = {s} − {x2} = {y2}. Les dues incògnites són positives",
        "Suma as dúas ecuacións: 2x^2 = {twice}, x^2 = {x2}, e entón y^2 = {s} − {x2} = {y2}. As dúas incógnitas son positivas",
    );
    let system = format!("x^2 + y^2 = {s}, x^2 − y^2 = {}, x > 0, y > 0", int(d));
    xy_q(rng, choice, system, (x, y), (x2, y2), how)
}

/// Method: the equation in x after substituting.
fn substitution_xy_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let prompt = l5!(
        "Substitute the first equation into the second. Which equation in x do you get?",
        "Sustituye la primera ecuación en la segunda. ¿Qué ecuación en x se obtiene?",
        "Ordezkatu lehen ekuazioa bigarrenean. Zein ekuazio lortzen da x-rekin?",
        "Substitueix la primera equació a la segona. Quina equació en x s’obté?",
        "Substitúe a primeira ecuación na segunda. Que ecuación en x se obtén?",
    );
    if rng.gen_bool(0.4) {
        // y = s − x, xy = p
        let r = some_roots(rng, 2, 8, true);
        let (s, p) = (r[0] + r[1], r[0] * r[1]);
        let line = s_minus_x(s);
        let ans = zero_eq(&[p, -s, 1]);
        let (first, pt) = (format!("x({line}) = {}", int(p)), int(p));
        return text_q(
            rng,
            prompt,
            format!("y = {line}, xy = {pt}"),
            ans.clone(),
            vec![
                zero_eq(&[-p, -s, 1]),
                zero_eq(&[p, s, 1]),
                zero_eq(&[-p, s, 1]),
            ],
            sentences(&[l5!(
                "Write {line} in place of y and move everything to one side: {first}, {ans}",
                "Escribe {line} en lugar de y y pasa todo a un miembro: {first}, {ans}",
                "Idatzi {line} y-ren ordez eta eraman dena atal batera: {first}, {ans}",
                "Escriu {line} en lloc de y i passa-ho tot a un membre: {first}, {ans}",
                "Escribe {line} en lugar de y e pasa todo a un membro: {first}, {ans}",
            )]),
        );
    }
    // y = x + k, x^2 + y^2 = q: 2x^2 + 2kx + k^2 − q = 0
    let (k, x) = loop {
        let (k, x) = (nz(rng, 1, 5), nz(rng, 1, 5));
        if x + k != 0 && 2 * x + k != 0 {
            break (k, x);
        }
    };
    let q = x * x + (x + k) * (x + k);
    let c = k * k - q;
    let (line, ans) = (lin_in(1, k), zero_eq(&[c, 2 * k, 2]));
    let first = format!("x^2 + ({line})^2 = {q}");
    text_q(
        rng,
        prompt,
        format!("y = {line}, x^2 + y^2 = {q}"),
        ans.clone(),
        vec![
            zero_eq(&[c, 0, 2]),
            zero_eq(&[c, 2 * k, 1]),
            zero_eq(&[c, k, 2]),
            zero_eq(&[c, -2 * k, 2]),
        ],
        sentences(&[l5!(
            "Write {line} in place of y and expand the square with its middle term: {first}, {ans}",
            "Escribe {line} en lugar de y y desarrolla el cuadrado con su término central: {first}, {ans}",
            "Idatzi {line} y-ren ordez eta garatu karratua erdiko gaiarekin: {first}, {ans}",
            "Escriu {line} en lloc de y i desenvolupa el quadrat amb el terme central: {first}, {ans}",
            "Escribe {line} en lugar de y e desenvolve o cadrado co termo central: {first}, {ans}",
        )]),
    )
}

/// How many points do the line and the parabola share?
fn count_system_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let n = rng.gen_range(0..=2usize);
    let (m, k, c) = loop {
        let (m, k, c) = (nz(rng, 1, 4), rng.gen_range(-6..=6), rng.gen_range(-6..=6));
        // x^2 + c = mx + k
        let disc = m * m - 4 * (c - k);
        let found = match disc {
            d if d < 0 => 0,
            0 => 1,
            _ => 2,
        };
        if found == n && k != 0 && c != 0 && c != k {
            break (m, k, c);
        }
    };
    let (l, p) = (ptext(&[k, m]), ptext(&[c, 0, 1]));
    let quad = zero_eq(&[c - k, -m, 1]);
    let disc = m * m - 4 * (c - k);
    let rel = match n {
        0 => format!("{} < 0", int(disc)),
        1 => "0".to_string(),
        _ => format!("{disc} > 0"),
    };
    let d = format!("{} − 4 × {} = {rel}", m * m, par(c - k));
    let how = l5!(
        "Put the two expressions of y equal: {p} = {l}, {quad}. Its discriminant is {d}",
        "Iguala las dos expresiones de y: {p} = {l}, {quad}. Su discriminante es {d}",
        "Berdindu y-ren bi adierazpenak: {p} = {l}, {quad}. Diskriminatzailea: {d}",
        "Iguala les dues expressions de y: {p} = {l}, {quad}. El seu discriminant és {d}",
        "Iguala as dúas expresións de y: {p} = {l}, {quad}. O seu discriminante é {d}",
    );
    let end = match n {
        0 => l5!(
            "There are no real solutions: the line and the parabola never meet",
            "No hay soluciones reales: la recta y la parábola no se cortan",
            "Ez dago soluzio errealik: zuzenak eta parabolak ez dute elkar ebakitzen",
            "No hi ha solucions reals: la recta i la paràbola no es tallen",
            "Non hai solucións reais: a recta e a parábola non se cortan",
        ),
        1 => l5!(
            "There is one solution: the line touches the parabola at one point",
            "Hay una solución: la recta toca la parábola en un solo punto",
            "Soluzio bat dago: zuzenak puntu bakar batean ukitzen du parabola",
            "Hi ha una solució: la recta toca la paràbola en un sol punt",
            "Hai unha solución: a recta toca a parábola nun só punto",
        ),
        _ => l5!(
            "There are two solutions: the line cuts the parabola at two points",
            "Hay dos soluciones: la recta corta la parábola en dos puntos",
            "Bi soluzio daude: zuzenak bi puntutan ebakitzen du parabola",
            "Hi ha dues solucions: la recta talla la paràbola en dos punts",
            "Hai dúas solucións: a recta corta a parábola en dous puntos",
        ),
    };
    let prompt = l5!(
        "How many real solutions does the system have?",
        "¿Cuántas soluciones reales tiene el sistema?",
        "Zenbat soluzio erreal ditu sistemak?",
        "Quantes solucions reals té el sistema?",
        "Cantas solucións reais ten o sistema?",
    );
    num_choice_count(rng, format!("y = {l}, y = {p}"), n, prompt, vec![how, end])
}

pub(super) fn nonlinear_systems<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 {
        return match rng.gen_range(0..4) {
            0 | 1 => substitution_xy_q(rng),
            2 => count_system_q(rng),
            _ => sum_q(rng, true, false, t),
        };
    }
    match (t, rng.gen_range(0..4)) {
        (0, 0..=1) => sum_q(rng, choice, false, t),
        (0, _) => difference_q(rng, choice),
        (1, 0) => sum_q(rng, choice, false, t),
        (1, 1) => sum_q(rng, choice, true, 0),
        (1, _) => line_parabola_q(rng, choice, t),
        (_, 0) => sum_q(rng, choice, true, t),
        (_, 1) => squares_q(rng, choice),
        _ => line_parabola_q(rng, choice, t),
    }
}
