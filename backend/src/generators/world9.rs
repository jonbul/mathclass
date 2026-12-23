//! World 9 — algebra II & functions: expanding/factorising, quadratic equations, linear
//! functions, function values and simultaneous equations (docs/API.md, "Worlds 9–11 notation").
//! Also the helpers shared by worlds 10–11.

use super::{choice_q, int, ranked_choices, tier, tr, typed, wants_choice, Input, Question, MINUS};
use crate::answer::Ratio;
use crate::diagnosis::adv::{factor_text, set_text};
use crate::diagnosis::poly::{self, Poly};
use crate::diagnosis::problem::ratio_str;
use crate::diagnosis::{eval, rs};
use crate::figure::{Figure, GraphPoint};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

// ------------------------------------------------------------------ shared helpers

pub(super) fn r(n: i64, d: i64) -> Ratio {
    crate::diagnosis::problem::q(n, d)
}

/// A non-zero integer in ±[lo, hi].
pub(super) fn nz<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    let v = rng.gen_range(lo..=hi);
    if rng.gen_bool(0.5) {
        v
    } else {
        -v
    }
}

/// Polynomial text from integer coefficients (ascending).
pub(super) fn ptext(cs: &[i64]) -> String {
    poly::text(&Poly::from_ints(cs)).unwrap_or_default()
}

/// Join sentences language by language with ". " (adds the final full stop).
pub(super) fn sentences(parts: &[L10n]) -> L10n {
    let mut out = parts[0].clone();
    for p in &parts[1..] {
        out = super::join(&out, ". ", p);
    }
    super::join(&out, "", &L10n::same("."))
}

/// A question with a number answer: typed (`input`) or, when `choice`, four choices made of
/// the answer and typical mistakes (then small slips).
#[allow(clippy::too_many_arguments)]
pub(super) fn num_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    input: Input,
    prompt: L10n,
    expression: String,
    answer: Ratio,
    mistakes: &[Ratio],
    explanation: L10n,
) -> Question {
    let ans = ratio_str(answer);
    if choice {
        let mut cands: Vec<String> = mistakes.iter().map(|m| rs(*m)).collect();
        for d in [1, -1, 2, -2, 3, 5] {
            if let Some(v) = eval::add(answer, eval::int(d)) {
                cands.push(rs(v));
            }
        }
        let choices = ranked_choices(rng, &ans, cands);
        choice_q(prompt, expression, choices, ans, Some(explanation))
    } else {
        typed(input, prompt, expression, ans, Some(explanation))
    }
}

/// `x + 3`, `2x − 1`, `x − 5`.
pub(super) fn lin_in(p: i64, c: i64) -> String {
    let x = match p {
        1 => "x".to_string(),
        p => format!("{p}x"),
    };
    if c < 0 {
        format!("{x} {MINUS} {}", -c)
    } else {
        format!("{x} + {c}")
    }
}

/// `(x + 3)`, `(2x − 1)`, `(x − 5)`.
pub(super) fn lf(p: i64, c: i64) -> String {
    format!("({})", lin_in(p, c))
}

/// A fraction as a second operand: negatives in brackets, `(−2/3)`.
pub(super) fn par_r(v: Ratio) -> String {
    if v.num < 0 {
        format!("({})", rs(v))
    } else {
        rs(v)
    }
}

/// Terms (coefficient, power of x) written in order, without collecting: `x^2 − 5x + 3x − 15`.
fn terms(ts: &[(i64, u32)]) -> String {
    let mut s = String::new();
    for (i, (c, k)) in ts.iter().enumerate() {
        let a = c.abs();
        let body = match (a, k) {
            (a, 0) => a.to_string(),
            (1, 1) => "x".into(),
            (a, 1) => format!("{a}x"),
            (1, k) => format!("x^{k}"),
            (a, k) => format!("{a}x^{k}"),
        };
        if i == 0 {
            if *c < 0 {
                s.push_str(MINUS);
            }
        } else {
            s.push_str(if *c < 0 { " − " } else { " + " });
        }
        s.push_str(&body);
    }
    s.replace(" − ", &format!(" {MINUS} "))
}

/// Tick spacing for a window of `span` units (at most ~10 ticks).
pub(super) fn step_for(span: i64) -> i64 {
    [1, 2, 5, 10, 20, 50, 100]
        .into_iter()
        .find(|s| span / s <= 10)
        .unwrap_or(200)
}

/// Point label `(1, −3)`.
pub(super) fn pt(x: i64, y: i64) -> String {
    format!("({}, {})", int(x), int(y))
}

// ------------------------------------------------------------------ expand_factorise

fn missing_prompt() -> L10n {
    tr(
        "Find the missing number so that both sides are equal",
        "Halla el número que falta para que los dos lados sean iguales",
        "Aurkitu falta den zenbakia, bi aldeak berdinak izan daitezen",
        "Troba el nombre que falta perquè els dos costats siguin iguals",
        "Acha o número que falta para que os dous lados sexan iguais",
    )
}

fn factor_choice_prompt() -> L10n {
    tr(
        "Which is the factorised form?",
        "¿Cuál es la forma factorizada?",
        "Zein da forma faktorizatua?",
        "Quina és la forma factoritzada?",
        "Cal é a forma factorizada?",
    )
}

/// "Multiply every term of the first bracket by every term of the second: …".
fn expand_expl(line: &str) -> L10n {
    tr(
        format!("Multiply every term of the first bracket by every term of the second: {line}"),
        format!(
            "Multiplica cada término del primer paréntesis por cada término del segundo: {line}"
        ),
        format!("Biderkatu lehen parentesiko gai bakoitza bigarrenaren gai bakoitzaz: {line}"),
        format!("Multiplica cada terme del primer parèntesi per cada terme del segon: {line}"),
        format!("Multiplica cada termo da primeira paréntese por cada termo da segunda: {line}"),
    )
}

/// "Look for two numbers that multiply to p and add up to s: a × b = p, a + b = s".
fn pair_expl(p: i64, s: i64, a: i64, b: i64, tail: &str) -> L10n {
    let (pp, ss) = (int(p), int(s));
    let m = format!(
        "{} × {} = {pp}, {} + {} = {ss}",
        int(a),
        super::par(b),
        int(a),
        super::par(b)
    );
    tr(
        format!("Look for two numbers that multiply to {pp} and add up to {ss}: {m}. {tail}"),
        format!("Busca dos números que multiplicados den {pp} y sumados den {ss}: {m}. {tail}"),
        format!("Bilatu biderkatuta {pp} eta batuta {ss} ematen duten bi zenbaki: {m}. {tail}"),
        format!("Busca dos nombres que multiplicats donin {pp} i sumats donin {ss}: {m}. {tail}"),
        format!("Busca dous números que multiplicados den {pp} e sumados den {ss}: {m}. {tail}"),
    )
}

pub(super) fn expand_factorise<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if choice && t >= 1 {
        // Choose the factorised form of x^2 + px + q (two different non-zero integer roots).
        let (a, b) = loop {
            let a = nz(rng, 1, 9);
            let b = nz(rng, 1, 9);
            if a != b && a != -b {
                break (a, b);
            }
        };
        // (x + a)(x + b)
        let (p, q) = (a + b, a * b);
        let e = ptext(&[q, p, 1]);
        let ans = factor_text(&[-a, -b]);
        let cands = vec![
            factor_text(&[a, b]),
            factor_text(&[-a, b]),
            factor_text(&[a, -b]),
            factor_text(&[-1, -q]),
            factor_text(&[1, q]),
        ];
        let mut cands: Vec<String> = cands.into_iter().filter(|c| *c != ans).collect();
        cands.dedup();
        let mut out = vec![ans.clone()];
        for c in cands {
            if out.len() < 4 && !out.contains(&c) {
                out.push(c);
            }
        }
        out.shuffle(rng);
        let expl = pair_expl(q, p, a, b, &format!("{e} = {ans}"));
        return choice_q(factor_choice_prompt(), e, out, ans, Some(expl));
    }
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(2..6),
        _ => rng.gen_range(5..9),
    };
    let (expression, ans, mistakes, expl): (String, i64, Vec<i64>, L10n) = match form {
        // (x + a)(x + b) = x^2 + ?x + ab
        0 | 2 | 3 => {
            let (a, b) = if form == 0 {
                (rng.gen_range(1..=9), rng.gen_range(1..=9))
            } else {
                (nz(rng, 1, 9), nz(rng, 1, 9))
            };
            let b = if a + b == 0 { a } else { b };
            let full = [a * b, a + b, 1];
            let lhs = format!("{}{}", lf(1, a), lf(1, b));
            let line = format!(
                "{lhs} = {} = {}",
                terms(&[(1, 2), (b, 1), (a, 1), (a * b, 0)]),
                ptext(&full)
            );
            if form == 3 {
                // Ask the number term.
                let rhs = format!("{} + ?", ptext(&[0, a + b, 1]));
                (
                    format!("{lhs} = {rhs}"),
                    a * b,
                    vec![a + b, -(a * b)],
                    expand_expl(&line),
                )
            } else {
                // Ask the x-coefficient.
                let rhs = format!(
                    "x^2 + ?x{}",
                    if a * b < 0 {
                        format!(" {MINUS} {}", -(a * b))
                    } else {
                        format!(" + {}", a * b)
                    }
                );
                (
                    format!("{lhs} = {rhs}"),
                    a + b,
                    vec![a * b, -(a + b), a - b],
                    expand_expl(&line),
                )
            }
        }
        // 6x + 15 = ?(2x + 5)
        1 => {
            let k = rng.gen_range(2..=9);
            let (p, c) = loop {
                let p = rng.gen_range(1..=6);
                let c = rng.gen_range(1..=9);
                if super::gcd(p, c) == 1 && p > 1 {
                    break (p, c);
                }
            };
            let e = format!("{} = ?{}", ptext(&[k * c, k * p]), lf(p, c));
            let expl = tr(
                format!(
                    "{k} divides both {} and {}: {} = {k} × {p}x + {k} × {c} = {k}{}",
                    k * p,
                    k * c,
                    ptext(&[k * c, k * p]),
                    lf(p, c)
                ),
                format!(
                    "{k} divide a {} y a {}: {} = {k} × {p}x + {k} × {c} = {k}{}",
                    k * p,
                    k * c,
                    ptext(&[k * c, k * p]),
                    lf(p, c)
                ),
                format!(
                    "{k} zenbakiak {} eta {} zatitzen ditu: {} = {k} × {p}x + {k} × {c} = {k}{}",
                    k * p,
                    k * c,
                    ptext(&[k * c, k * p]),
                    lf(p, c)
                ),
                format!(
                    "{k} divideix {} i {}: {} = {k} × {p}x + {k} × {c} = {k}{}",
                    k * p,
                    k * c,
                    ptext(&[k * c, k * p]),
                    lf(p, c)
                ),
                format!(
                    "{k} divide a {} e a {}: {} = {k} × {p}x + {k} × {c} = {k}{}",
                    k * p,
                    k * c,
                    ptext(&[k * c, k * p]),
                    lf(p, c)
                ),
            );
            (e, k, vec![k * p, k * c, k * (p + c)], expl)
        }
        // (x + a)^2 = x^2 + ?x + a²
        4 => {
            let a = nz(rng, 1, 9);
            let line = format!(
                "{}^2 = {}{} = {} = {}",
                lf(1, a),
                lf(1, a),
                lf(1, a),
                terms(&[(1, 2), (a, 1), (a, 1), (a * a, 0)]),
                ptext(&[a * a, 2 * a, 1])
            );
            (
                format!("{}^2 = x^2 + ?x + {}", lf(1, a), a * a),
                2 * a,
                vec![0, a, a * a],
                expand_expl(&line),
            )
        }
        // x^2 + px + q = (x + a)(x + ?)  (also x^2 − a² = (x + a)(x − ?))
        5 | 6 => {
            let a = nz(rng, 1, 9);
            let b = if form == 6 { -a } else { nz(rng, 1, 9) };
            let lhs = ptext(&[a * b, a + b, 1]);
            if form == 6 {
                let k = a.abs();
                let e = format!("{lhs} = (x + {k})(x {MINUS} ?)");
                let expl = tr(
                    format!(
                        "A difference of two squares: x^2 {MINUS} {} = (x + {k})(x {MINUS} {k})",
                        k * k
                    ),
                    format!(
                        "Una diferencia de cuadrados: x^2 {MINUS} {} = (x + {k})(x {MINUS} {k})",
                        k * k
                    ),
                    format!(
                        "Karratuen kendura bat: x^2 {MINUS} {} = (x + {k})(x {MINUS} {k})",
                        k * k
                    ),
                    format!(
                        "Una diferència de quadrats: x^2 {MINUS} {} = (x + {k})(x {MINUS} {k})",
                        k * k
                    ),
                    format!(
                        "Unha diferenza de cadrados: x^2 {MINUS} {} = (x + {k})(x {MINUS} {k})",
                        k * k
                    ),
                );
                (e, k, vec![k * k, -k, 2 * k], expl)
            } else {
                let e = format!("{lhs} = {}(x + ?)", lf(1, a));
                let tail = format!("{lhs} = {}{}", lf(1, a), lf(1, b));
                (
                    e,
                    b,
                    vec![-b, a * b, a + b],
                    pair_expl(a * b, a + b, a, b, &tail),
                )
            }
        }
        // (px + a)(x + b) = px^2 + ?x + ab
        _ => {
            let p = rng.gen_range(2..=4);
            let a = nz(rng, 1, 7);
            let b = nz(rng, 1, 7);
            let lhs = format!("{}{}", lf(p, a), lf(1, b));
            let mid = p * b + a;
            if mid == 0 {
                return expand_factorise(rng, i, n);
            }
            let rhs = format!(
                "{}x^2 + ?x{}",
                p,
                if a * b < 0 {
                    format!(" {MINUS} {}", -(a * b))
                } else {
                    format!(" + {}", a * b)
                }
            );
            let line = format!(
                "{lhs} = {} = {}",
                terms(&[(p, 2), (p * b, 1), (a, 1), (a * b, 0)]),
                ptext(&[a * b, mid, p])
            );
            (
                format!("{lhs} = {rhs}"),
                mid,
                vec![a * b, a + b, p * a + b, -mid],
                expand_expl(&line),
            )
        }
    };
    let m: Vec<Ratio> = mistakes.iter().map(|v| eval::int(*v)).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        missing_prompt(),
        expression,
        eval::int(ans),
        &m,
        expl,
    )
}

// ------------------------------------------------------------------ quadratic_equations

fn quad_prompt(which: u8) -> L10n {
    match which {
        0 => tr(
            "Solve the equation. Give the larger solution",
            "Resuelve la ecuación. Escribe la solución mayor",
            "Ebatzi ekuazioa. Idatzi soluzio handiena",
            "Resol l’equació. Escriu la solució més gran",
            "Resolve a ecuación. Escribe a solución maior",
        ),
        1 => tr(
            "Solve the equation. Give the smaller solution",
            "Resuelve la ecuación. Escribe la solución menor",
            "Ebatzi ekuazioa. Idatzi soluzio txikiena",
            "Resol l’equació. Escriu la solució més petita",
            "Resolve a ecuación. Escribe a solución menor",
        ),
        _ => tr(
            "Solve the equation. Which are the solutions?",
            "Resuelve la ecuación. ¿Cuáles son las soluciones?",
            "Ebatzi ekuazioa. Zein dira soluzioak?",
            "Resol l’equació. Quines són les solucions?",
            "Resolve a ecuación. Cales son as solucións?",
        ),
    }
}

fn solutions_text(roots: &[Ratio]) -> String {
    format!("x = {} / x = {}", rs(roots[0]), rs(roots[1]))
}

pub(super) fn quadratic_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    // Roots r1 < r2 as (num, den), the equation text, and the explanation's first line.
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(2..4),
        _ => rng.gen_range(4..6),
    };
    let (expression, roots, how): (String, Vec<Ratio>, L10n) = match form {
        0 => {
            let k = rng.gen_range(2..=12);
            let e = format!("x^2 = {}", k * k);
            let how = tr(
                format!("Two numbers squared give {}: {k} and {MINUS}{k}", k * k),
                format!(
                    "Hay dos números cuyo cuadrado es {}: {k} y {MINUS}{k}",
                    k * k
                ),
                format!("Bi zenbakiren karratua da {}: {k} eta {MINUS}{k}", k * k),
                format!(
                    "Hi ha dos nombres el quadrat dels quals és {}: {k} i {MINUS}{k}",
                    k * k
                ),
                format!(
                    "Hai dous números cuxo cadrado é {}: {k} e {MINUS}{k}",
                    k * k
                ),
            );
            (e, vec![eval::int(-k), eval::int(k)], how)
        }
        1 => {
            let (a, b) = loop {
                let (a, b) = (nz(rng, 1, 9), nz(rng, 1, 9));
                if a != b {
                    break (a, b);
                }
            };
            // (x − a)(x − b) = 0
            let e = format!("{}{} = 0", lf(1, -a), lf(1, -b));
            let (f1, f2) = (lin_in(1, -a), lin_in(1, -b));
            let how = tr(
                format!("A product is 0 when one factor is 0: {f1} = 0 or {f2} = 0"),
                format!("Un producto es 0 cuando un factor es 0: {f1} = 0 o {f2} = 0"),
                format!("Biderkadura bat 0 da faktore bat 0 denean: {f1} = 0 edo {f2} = 0"),
                format!("Un producte és 0 quan un factor és 0: {f1} = 0 o {f2} = 0"),
                format!("Un produto é 0 cando un factor é 0: {f1} = 0 ou {f2} = 0"),
            );
            let mut rts = vec![eval::int(a.min(b)), eval::int(a.max(b))];
            rts.dedup();
            (e, rts, how)
        }
        2 | 3 => {
            // x^2 + px + q = 0 with integer roots a, b (one may be 0 in form 3).
            let (a, b) = loop {
                let a = nz(rng, 1, 9);
                let b = if form == 3 && rng.gen_bool(0.4) {
                    0
                } else {
                    nz(rng, 1, 9)
                };
                if a != b {
                    break (a, b);
                }
            };
            let e = format!("{} = 0", ptext(&[a * b, -(a + b), 1]));
            let f = format!("{}{}", lf(1, -a), lf(1, -b));
            let f = if b == 0 { format!("x{}", lf(1, -a)) } else { f };
            let how = tr(
                format!("Factorise: {} = {f}", ptext(&[a * b, -(a + b), 1])),
                format!("Factoriza: {} = {f}", ptext(&[a * b, -(a + b), 1])),
                format!("Faktorizatu: {} = {f}", ptext(&[a * b, -(a + b), 1])),
                format!("Factoritza: {} = {f}", ptext(&[a * b, -(a + b), 1])),
                format!("Factoriza: {} = {f}", ptext(&[a * b, -(a + b), 1])),
            );
            (e, vec![eval::int(a.min(b)), eval::int(a.max(b))], how)
        }
        4 => {
            // x^2 + px = c (move c over first).
            let (a, b) = loop {
                let (a, b) = (nz(rng, 1, 9), nz(rng, 1, 9));
                if a != b && a * b != 0 {
                    break (a, b);
                }
            };
            let c = -(a * b);
            let left = ptext(&[0, -(a + b), 1]);
            let full = ptext(&[a * b, -(a + b), 1]);
            let fac = format!("{}{}", lf(1, -a), lf(1, -b));
            let how = tr(
                format!("First make one side 0: {full} = 0. Factorise: {full} = {fac}"),
                format!("Primero deja un lado en 0: {full} = 0. Factoriza: {full} = {fac}"),
                format!("Lehenik, utzi alde bat 0an: {full} = 0. Faktorizatu: {full} = {fac}"),
                format!("Primer deixa un costat a 0: {full} = 0. Factoritza: {full} = {fac}"),
                format!("Primeiro deixa un lado en 0: {full} = 0. Factoriza: {full} = {fac}"),
            );
            (
                format!("{left} = {}", int(c)),
                vec![eval::int(a.min(b)), eval::int(a.max(b))],
                how,
            )
        }
        _ => {
            // (px + a)(x + b) = 0 with p = 2 or 3: roots −a/p and −b.
            let p = rng.gen_range(2..=3);
            let (a, b) = loop {
                let a = nz(rng, 1, 7);
                let b = nz(rng, 1, 7);
                if a % p != 0 && r(-a, p) != eval::int(-b) {
                    break (a, b);
                }
            };
            let full = ptext(&[a * b, p * b + a, p]);
            let how = tr(
                format!("Factorise: {full} = {}{}", lf(p, a), lf(1, b)),
                format!("Factoriza: {full} = {}{}", lf(p, a), lf(1, b)),
                format!("Faktorizatu: {full} = {}{}", lf(p, a), lf(1, b)),
                format!("Factoritza: {full} = {}{}", lf(p, a), lf(1, b)),
                format!("Factoriza: {full} = {}{}", lf(p, a), lf(1, b)),
            );
            let mut rts = vec![r(-a, p), eval::int(-b)];
            rts.sort_by(|x, y| (x.num * y.den).cmp(&(y.num * x.den)));
            (format!("{full} = 0"), rts, how)
        }
    };
    let sol = solutions_text(&roots);
    let expl = |tail: &str| {
        let s = tr(
            format!("The solutions are {sol}{tail}"),
            format!("Las soluciones son {sol}{tail}"),
            format!("Soluzioak {sol} dira{tail}"),
            format!("Les solucions són {sol}{tail}"),
            format!("As solucións son {sol}{tail}"),
        );
        sentences(&[how.clone(), s])
    };
    let neg = |v: Ratio| eval::neg(v);
    if choice && t >= 1 {
        let ans = set_text(&roots);
        let flipped = {
            let mut f = vec![neg(roots[1]), neg(roots[0])];
            f.dedup();
            f
        };
        let mut cands = vec![set_text(&flipped)];
        for (x, y) in [
            (roots[0], neg(roots[1])),
            (neg(roots[0]), roots[1]),
            (
                roots[0],
                eval::add(roots[1], eval::int(1)).unwrap_or(roots[1]),
            ),
            (
                eval::sub(roots[0], eval::int(1)).unwrap_or(roots[0]),
                eval::add(roots[1], eval::int(1)).unwrap_or(roots[1]),
            ),
            (
                eval::sub(roots[0], eval::int(1)).unwrap_or(roots[0]),
                roots[1],
            ),
        ] {
            let mut v = vec![x, y];
            v.sort_by(|a, b| (a.num * b.den).cmp(&(b.num * a.den)));
            if v[0] != v[1] {
                cands.push(set_text(&v));
            }
        }
        let mut out = vec![ans.clone()];
        for c in cands {
            if out.len() < 4 && !out.contains(&c) {
                out.push(c);
            }
        }
        out.shuffle(rng);
        return choice_q(quad_prompt(2), expression, out, ans, Some(expl("")));
    }
    let larger = rng.gen_bool(0.5) || form == 0 && rng.gen_bool(0.3);
    let (ans, other) = if larger {
        (roots[1], roots[0])
    } else {
        (roots[0], roots[1])
    };
    let which = |l: bool| {
        if l {
            tr(
                format!(": the larger one is {}", rs(roots[1])),
                format!(": la mayor es {}", rs(roots[1])),
                format!(". Handiena {} da", rs(roots[1])),
                format!(": la més gran és {}", rs(roots[1])),
                format!(": a maior é {}", rs(roots[1])),
            )
        } else {
            tr(
                format!(": the smaller one is {}", rs(roots[0])),
                format!(": la menor es {}", rs(roots[0])),
                format!(". Txikiena {} da", rs(roots[0])),
                format!(": la més petita és {}", rs(roots[0])),
                format!(": a menor é {}", rs(roots[0])),
            )
        }
    };
    let w = which(larger);
    let s = tr(
        format!("The solutions are {sol}{}", w.en),
        format!("Las soluciones son {sol}{}", w.es),
        format!("Soluzioak {sol} dira{}", w.eu),
        format!("Les solucions són {sol}{}", w.ca),
        format!("As solucións son {sol}{}", w.gl),
    );
    num_q(
        rng,
        choice,
        Input::Fraction,
        quad_prompt(if larger { 0 } else { 1 }),
        expression,
        ans,
        &[other, neg(ans), neg(other)],
        sentences(&[how, s]),
    )
}

// ------------------------------------------------------------------ linear_functions

fn slope_prompt(ask_b: bool, graph: bool) -> L10n {
    match (ask_b, graph) {
        (false, false) => tr(
            "The line y = mx + b goes through these two points. What is its slope m?",
            "La recta y = mx + b pasa por estos dos puntos. ¿Cuál es su pendiente m?",
            "y = mx + b zuzenak bi puntu hauetatik igarotzen da. Zein da bere malda, m?",
            "La recta y = mx + b passa per aquests dos punts. Quin és el seu pendent m?",
            "A recta y = mx + b pasa por estes dous puntos. Cal é a súa pendente m?",
        ),
        (true, false) => tr(
            "The line y = mx + b goes through these two points. What is its y-intercept b?",
            "La recta y = mx + b pasa por estos dos puntos. ¿Cuál es su ordenada en el origen b?",
            "y = mx + b zuzenak bi puntu hauetatik igarotzen da. Zein da bere jatorriko ordenatua, b?",
            "La recta y = mx + b passa per aquests dos punts. Quina és la seva ordenada a l’origen b?",
            "A recta y = mx + b pasa por estes dous puntos. Cal é a súa ordenada na orixe b?",
        ),
        (false, true) => tr(
            "Look at the graph of the line y = mx + b. What is its slope m?",
            "Mira la gráfica de la recta y = mx + b. ¿Cuál es su pendiente m?",
            "Begiratu y = mx + b zuzenaren grafikoari. Zein da bere malda, m?",
            "Mira la gràfica de la recta y = mx + b. Quin és el seu pendent m?",
            "Mira a gráfica da recta y = mx + b. Cal é a súa pendente m?",
        ),
        (true, true) => tr(
            "Look at the graph of the line y = mx + b. What is its y-intercept b?",
            "Mira la gráfica de la recta y = mx + b. ¿Cuál es su ordenada en el origen b?",
            "Begiratu y = mx + b zuzenaren grafikoari. Zein da bere jatorriko ordenatua, b?",
            "Mira la gràfica de la recta y = mx + b. Quina és la seva ordenada a l’origen b?",
            "Mira a gráfica da recta y = mx + b. Cal é a súa ordenada na orixe b?",
        ),
    }
}

/// The graph of a line through two marked points.
pub(super) fn line_graph(m: Ratio, b: Ratio, p1: (i64, i64), p2: (i64, i64)) -> Figure {
    let bi = (b.num / b.den) as i64;
    let xs = [p1.0, p2.0, 0];
    let ys = [p1.1, p2.1, bi, 0];
    let (x0, x1) = (*xs.iter().min().unwrap() - 1, *xs.iter().max().unwrap() + 1);
    let (y0, y1) = (*ys.iter().min().unwrap() - 1, *ys.iter().max().unwrap() + 1);
    let f = |r: Ratio| r.num as f64 / r.den as f64;
    Figure::Graph {
        x_range: [x0, x1],
        y_range: [y0, y1],
        x_step: step_for(x1 - x0),
        y_step: step_for(y1 - y0),
        poly: Some(vec![f(b), f(m)]),
        points: [p1, p2]
            .iter()
            .map(|p| GraphPoint {
                x: p.0 as f64,
                y: p.1 as f64,
                label: Some(pt(p.0, p.1)),
            })
            .collect(),
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

pub(super) fn linear_functions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    // m = p/q, b integer; x1 a multiple of q.
    let (p, q) = match t {
        0 => (rng.gen_range(1..=4), 1),
        1 => (nz(rng, 1, 4), 1),
        _ => {
            let q = rng.gen_range(2..=3);
            let p = loop {
                let p = nz(rng, 1, 5);
                if super::gcd(p, q) == 1 {
                    break p;
                }
            };
            (p, q)
        }
    };
    let b = if t == 0 {
        rng.gen_range(-3..=5)
    } else {
        rng.gen_range(-5..=5)
    };
    let x1 = q * rng.gen_range(-2..=1);
    let x2 = x1 + q * rng.gen_range(1..=3);
    let y = |x: i64| p * x / q + b;
    let (p1, p2) = ((x1, y(x1)), (x2, y(x2)));
    let m = r(p, q);
    let graph = t >= 1 && rng.gen_bool(0.5);
    let ask_b = t >= 1 && rng.gen_bool(0.5) || t == 0 && rng.gen_bool(0.3);
    let expression = if graph {
        if ask_b { "b = ?" } else { "m = ?" }.to_string()
    } else {
        format!(
            "{}, {} → {}",
            pt(p1.0, p1.1),
            pt(p2.0, p2.1),
            if ask_b { "b = ?" } else { "m = ?" }
        )
    };
    let (dy, dx) = (p2.1 - p1.1, p2.0 - p1.0);
    let slope_line = format!(
        "m = ({} {MINUS} {}) ÷ ({} {MINUS} {}) = {} ÷ {} = {}",
        int(p2.1),
        super::par(p1.1),
        int(p2.0),
        super::par(p1.0),
        int(dy),
        int(dx),
        rs(m)
    );
    let mx = eval::mul(m, eval::int(p1.0)).unwrap();
    let b_line = format!(
        "b = {} {MINUS} {} × {} = {}",
        int(p1.1),
        par_r(m),
        super::par(p1.0),
        int(b)
    );
    let slope_text = tr(
        format!("Slope = change in y ÷ change in x: {slope_line}"),
        format!("Pendiente = cambio en y ÷ cambio en x: {slope_line}"),
        format!("Malda = y-ren aldaketa ÷ x-ren aldaketa: {slope_line}"),
        format!("Pendent = canvi en y ÷ canvi en x: {slope_line}"),
        format!("Pendente = cambio en y ÷ cambio en x: {slope_line}"),
    );
    let (ans, mistakes, expl) = if ask_b {
        let bt = tr(
            format!("Then put one point into y = mx + b: {b_line}"),
            format!("Después sustituye un punto en y = mx + b: {b_line}"),
            format!("Gero, ordeztu puntu bat y = mx + b ekuazioan: {b_line}"),
            format!("Després substitueix un punt a y = mx + b: {b_line}"),
            format!("Despois substitúe un punto en y = mx + b: {b_line}"),
        );
        let wrong = eval::add(eval::int(p1.1), mx).unwrap();
        (
            eval::int(b),
            vec![m, wrong, eval::int(p1.1)],
            sentences(&[slope_text, bt]),
        )
    } else {
        let mut ms = vec![r(dx, dy), eval::neg(m), eval::int(b)];
        if dy == 0 {
            ms.remove(0);
        }
        (m, ms, sentences(&[slope_text]))
    };
    let mut qn = num_q(
        rng,
        choice,
        Input::Fraction,
        slope_prompt(ask_b, graph),
        expression,
        ans,
        &mistakes,
        expl,
    );
    if graph {
        qn.figure = Some(line_graph(m, eval::int(b), p1, p2));
    }
    qn
}

// ------------------------------------------------------------------ function_values

fn fn_prompt() -> L10n {
    tr(
        "Work out the value of the function",
        "Calcula el valor de la función",
        "Kalkulatu funtzioaren balioa",
        "Calcula el valor de la funció",
        "Calcula o valor da función",
    )
}

/// `f(4) = 3 × 4 − 2 = 10` for a polynomial written with integer coefficients.
pub(super) fn subst_line(name: &str, cs: &[i64], x: i64) -> String {
    let xs = super::par(x);
    let mut parts = Vec::new();
    for k in (0..cs.len()).rev() {
        let c = cs[k];
        if c == 0 {
            continue;
        }
        let body = match (c.abs(), k) {
            (a, 0) => a.to_string(),
            (1, 1) => xs.clone(),
            (a, 1) => format!("{a} × {xs}"),
            (1, k) => format!("{xs}^{k}"),
            (a, k) => format!("{a} × {xs}^{k}"),
        };
        parts.push((c < 0, body));
    }
    let mut s = String::new();
    for (j, (neg, body)) in parts.iter().enumerate() {
        if j == 0 {
            if *neg {
                s.push_str(MINUS);
            }
        } else {
            s.push_str(if *neg { " − " } else { " + " });
        }
        s.push_str(body);
    }
    let v: i64 = cs
        .iter()
        .enumerate()
        .map(|(k, c)| c * x.pow(k as u32))
        .sum();
    format!(
        "{name}({}) = {} = {}",
        int(x),
        s.replace(" − ", &format!(" {MINUS} ")),
        int(v)
    )
}

fn eval_cs(cs: &[i64], x: i64) -> i64 {
    cs.iter()
        .enumerate()
        .map(|(k, c)| c * x.pow(k as u32))
        .sum()
}

pub(super) fn function_values<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let lin = |rng: &mut R| vec![nz(rng, 1, 9), nz(rng, 2, 5)];
    let quad = |rng: &mut R| vec![nz(rng, 1, 9), rng.gen_range(-5..=5), nz(rng, 1, 3)];
    let (expression, ans, mistakes, expl): (String, i64, Vec<i64>, L10n) = if t < 2 {
        let cs = if t == 0 {
            vec![rng.gen_range(-9..=9), rng.gen_range(2..=9)]
        } else {
            quad(rng)
        };
        let x = if t == 0 {
            rng.gen_range(1..=9)
        } else {
            nz(rng, 1, 5)
        };
        let v = eval_cs(&cs, x);
        let line = subst_line("f", &cs, x);
        let mut ms = vec![];
        if cs.len() == 3 && x < 0 {
            // x^2 taken as negative.
            ms.push(v - 2 * cs[2] * x * x);
        }
        ms.push(eval_cs(&cs, -x));
        let e = format!("f(x) = {} → f({}) = ?", ptext(&cs), int(x));
        let expl = tr(
            format!("Replace every x with {}: {line}", int(x)),
            format!("Sustituye cada x por {}: {line}", int(x)),
            format!("Ordeztu x bakoitza {} zenbakiaz: {line}", int(x)),
            format!("Substitueix cada x per {}: {line}", int(x)),
            format!("Substitúe cada x por {}: {line}", int(x)),
        );
        (e, v, ms, expl)
    } else {
        let f = lin(rng);
        let g = if rng.gen_bool(0.5) {
            quad(rng)
        } else {
            lin(rng)
        };
        let x = nz(rng, 1, 4);
        let fg = rng.gen_bool(0.5);
        let (outer, inner, on, inn) = if fg {
            (&f, &g, "f", "g")
        } else {
            (&g, &f, "g", "f")
        };
        let mid = eval_cs(inner, x);
        if mid == 0 || mid.abs() > 12 {
            return function_values(rng, i, n);
        }
        let v = eval_cs(outer, mid);
        let other = eval_cs(inner, eval_cs(outer, x));
        let e = format!(
            "f(x) = {}, g(x) = {} → {on}({inn}({})) = ?",
            ptext(&f),
            ptext(&g),
            int(x)
        );
        let l1 = subst_line(inn, inner, x);
        let l2 = subst_line(on, outer, mid);
        let expl = tr(
            format!("Work from the inside out. First {l1}, then {l2}"),
            format!("Trabaja de dentro hacia fuera. Primero {l1}; después {l2}"),
            format!("Egin barrutik kanpora. Lehenik {l1}; gero {l2}"),
            format!("Treballa de dins cap a fora. Primer {l1}; després {l2}"),
            format!("Traballa de dentro cara a fóra. Primeiro {l1}; despois {l2}"),
        );
        (e, v, vec![other, mid], expl)
    };
    let m: Vec<Ratio> = mistakes.iter().map(|v| eval::int(*v)).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        fn_prompt(),
        expression,
        eval::int(ans),
        &m,
        sentences(&[expl]),
    )
}

// ------------------------------------------------------------------ simultaneous_equations

fn simul_prompt() -> L10n {
    tr(
        "Solve the simultaneous equations",
        "Resuelve el sistema de ecuaciones",
        "Ebatzi ekuazio-sistema",
        "Resol el sistema d’equacions",
        "Resolve o sistema de ecuacións",
    )
}

/// `2x + y = 11`, `x − 3y = −2`.
pub(super) fn eq2_text(a: i64, b: i64, c: i64) -> String {
    let xt = match a {
        1 => "x".to_string(),
        -1 => format!("{MINUS}x"),
        a => format!("{}x", int(a)),
    };
    let yt = match b.abs() {
        1 => "y".to_string(),
        v => format!("{v}y"),
    };
    let sign = if b < 0 { MINUS } else { "+" };
    format!("{xt} {sign} {yt} = {}", int(c))
}

pub(super) fn simultaneous_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let (x, y, eqs) = loop {
        let (x, y) = match t {
            0 => (rng.gen_range(2..=12), rng.gen_range(1..=9)),
            1 => (rng.gen_range(-3..=9), rng.gen_range(-3..=9)),
            _ => (rng.gen_range(-6..=9), rng.gen_range(-6..=9)),
        };
        let eqs: [[i64; 2]; 2] = match t {
            0 => [[1, 1], [1, -1]],
            1 => [[rng.gen_range(2..=4), 1], [1, nz(rng, 1, 2)]],
            _ => [
                [rng.gen_range(2..=5), nz(rng, 2, 5)],
                [nz(rng, 2, 5), nz(rng, 1, 5)],
            ],
        };
        let det = eqs[0][0] * eqs[1][1] - eqs[0][1] * eqs[1][0];
        if det != 0 && x != y {
            break (x, y, eqs);
        }
    };
    let rows: Vec<[i64; 3]> = eqs
        .iter()
        .map(|e| [e[0], e[1], e[0] * x + e[1] * y])
        .collect();
    let ask_y = rng.gen_bool(0.5);
    let expression = format!(
        "{}, {} → {}",
        eq2_text(rows[0][0], rows[0][1], rows[0][2]),
        eq2_text(rows[1][0], rows[1][1], rows[1][2]),
        if ask_y { "y = ?" } else { "x = ?" }
    );
    let check = format!(
        "{} × {} + {} × {} = {}",
        int(rows[0][0]),
        super::par(x),
        super::par(rows[0][1]),
        super::par(y),
        int(rows[0][2])
    );
    let sol = format!("x = {}, y = {}", int(x), int(y));
    let expl = tr(
        format!("Eliminate one unknown: add or subtract the equations (multiplied first if needed). The solution is {sol}; check: {check}"),
        format!("Elimina una incógnita: suma o resta las ecuaciones (multiplicándolas antes si hace falta). La solución es {sol}; comprobación: {check}"),
        format!("Ezabatu ezezagun bat: batu edo kendu ekuazioak (behar izanez gero, lehenik biderkatuta). Soluzioa {sol} da; egiaztapena: {check}"),
        format!("Elimina una incògnita: suma o resta les equacions (multiplicant-les abans si cal). La solució és {sol}; comprovació: {check}"),
        format!("Elimina unha incógnita: suma ou resta as ecuacións (multiplicándoas antes se cómpre). A solución é {sol}; comprobación: {check}"),
    );
    let (ans, other) = if ask_y { (y, x) } else { (x, y) };
    num_q(
        rng,
        choice,
        Input::Integer,
        simul_prompt(),
        expression,
        eval::int(ans),
        &[eval::int(other), eval::int(-ans)],
        sentences(&[expl]),
    )
}
