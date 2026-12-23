//! World 18 (cycle 48): the study of functions. Domain and cuts with the axes, limits at infinity
//! and one-sided limits, asymptotes, growth, curvature, complete graphs and areas between graphs
//! (docs/API.md "World 18 notation"). Choices that are words are keys (`grows`, `max:2`,
//! `graph_a`) with labels in the five languages. "Concave / convex" is never used alone: the texts
//! say "opens upwards ∪ / downwards ∩".

use super::world9::{lf, nz, ptext, r, sentences, step_for};
use super::{choice_q, int, par, ranked_choices, tier, wants_choice, Input, Question};
use crate::answer::Ratio;
use crate::diagnosis::functions::{
    asymptotes_text, domain_text, features, holds, integral_text, Fx, Rat, GRAPHS, MINUS_INF,
    PLUS_INF,
};
use crate::diagnosis::poly::Poly;
use crate::diagnosis::{eval, l5, rs};
use crate::figure::{Figure, GraphArea, GraphCurve, GraphLine, GraphPoint, LineKind};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

// ------------------------------------------------------------------ shared helpers

fn mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

fn add(a: &[i64], b: &[i64]) -> Vec<i64> {
    let at = |v: &[i64], k: usize| v.get(k).copied().unwrap_or(0);
    (0..a.len().max(b.len()))
        .map(|k| at(a, k) + at(b, k))
        .collect()
}

fn neg(a: &[i64]) -> Vec<i64> {
    a.iter().map(|c| -c).collect()
}

fn ev(p: &[i64], x: i64) -> i64 {
    p.iter().rev().fold(0, |v, c| v * x + c)
}

fn evf(p: &[i64], x: f64) -> f64 {
    p.iter().rev().fold(0.0, |v, c| v * x + *c as f64)
}

fn der(p: &[i64]) -> Vec<i64> {
    p.iter()
        .enumerate()
        .skip(1)
        .map(|(k, c)| c * k as i64)
        .collect()
}

fn pt(x: i64, y: i64) -> String {
    format!("({}, {})", int(x), int(y))
}

/// `f′(3) = 4`.
fn value(name: &str, p: &[i64], x: i64) -> String {
    format!("{name}({}) = {}", int(x), int(ev(p, x)))
}

/// A number: typed, or four choices (the answer, typical mistakes, slips) when `choice`.
#[allow(clippy::too_many_arguments)]
fn num_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    input: Input,
    prompt: L10n,
    expression: String,
    ans: Ratio,
    mistakes: &[Ratio],
    explanation: &[L10n],
) -> Question {
    super::world9::num_q(
        rng,
        choice,
        input,
        prompt,
        expression,
        ans,
        mistakes,
        sentences(explanation),
    )
}

/// Text choices: the answer and the first three different mistakes, shuffled.
fn text_q<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    expression: String,
    ans: &str,
    mistakes: Vec<String>,
    explanation: &[L10n],
) -> Question {
    let choices = ranked_choices(rng, ans, mistakes);
    keys_q(prompt, expression, choices, ans, explanation)
}

/// Choices in a fixed order.
fn keys_q(
    prompt: L10n,
    expression: String,
    choices: Vec<String>,
    ans: &str,
    explanation: &[L10n],
) -> Question {
    let expl = sentences(explanation);
    choice_q(prompt, expression, choices, ans.to_string(), Some(expl))
}

fn keys(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Labels of the choices that are words (docs/API.md "Choice labels"). `None` when no choice is.
pub fn choice_labels(choices: &[String]) -> Option<Vec<L10n>> {
    let labels: Vec<Option<L10n>> = choices.iter().map(|c| label(c)).collect();
    if labels.iter().all(Option::is_none) {
        return None;
    }
    let plain = |(l, c): (Option<L10n>, &String)| l.unwrap_or_else(|| L10n::same(c.clone()));
    Some(labels.into_iter().zip(choices).map(plain).collect())
}

fn label(key: &str) -> Option<L10n> {
    if let Some(k) = GRAPHS.iter().position(|g| *g == key) {
        let g = ["A", "B", "C", "D"][k];
        return Some(l5!(
            "Graph {g}",
            "Gráfica {g}",
            "{g} grafikoa",
            "Gràfica {g}",
            "Gráfica {g}",
        ));
    }
    Some(match key {
        "all_reals" => l5!(
            "All real numbers",
            "Todos los números reales",
            "Zenbaki erreal guztiak",
            "Tots els nombres reals",
            "Todos os números reais",
        ),
        "grows" => l5!(
            "It is growing",
            "Crece",
            "Gorakorra da",
            "Creix",
            "Está a crecer"
        ),
        "falls" => l5!(
            "It is falling",
            "Decrece",
            "Beherakorra da",
            "Decreix",
            "Está a decrecer",
        ),
        "maximum" => l5!(
            "It has a maximum",
            "Tiene un máximo",
            "Maximo bat du",
            "Té un màxim",
            "Ten un máximo",
        ),
        "minimum" => l5!(
            "It has a minimum",
            "Tiene un mínimo",
            "Minimo bat du",
            "Té un mínim",
            "Ten un mínimo",
        ),
        "opens_up" => l5!(
            "Upwards ∪",
            "Hacia arriba ∪",
            "Gorantz ∪",
            "Cap amunt ∪",
            "Cara arriba ∪",
        ),
        "opens_down" => l5!(
            "Downwards ∩",
            "Hacia abajo ∩",
            "Beherantz ∩",
            "Cap avall ∩",
            "Cara abaixo ∩",
        ),
        "inflection" => l5!(
            "It changes there: inflection point",
            "Cambia ahí: punto de inflexión",
            "Hor aldatzen da: inflexio-puntua",
            "Canvia allà: punt d’inflexió",
            "Cambia aí: punto de inflexión",
        ),
        _ => return statement(key),
    })
}

/// A statement about a graph in words: `max:2` → "It has a maximum at x = 2".
fn statement(key: &str) -> Option<L10n> {
    let (kind, v) = key.split_once(':')?;
    Some(match kind {
        "max" => l5!(
            "It has a maximum at x = {v}",
            "Tiene un máximo en x = {v}",
            "Maximo bat du x = {v} puntuan",
            "Té un màxim en x = {v}",
            "Ten un máximo en x = {v}",
        ),
        "min" => l5!(
            "It has a minimum at x = {v}",
            "Tiene un mínimo en x = {v}",
            "Minimo bat du x = {v} puntuan",
            "Té un mínim en x = {v}",
            "Ten un mínimo en x = {v}",
        ),
        "inflection" => l5!(
            "It has an inflection point at x = {v}",
            "Tiene un punto de inflexión en x = {v}",
            "Inflexio-puntu bat du x = {v} puntuan",
            "Té un punt d’inflexió en x = {v}",
            "Ten un punto de inflexión en x = {v}",
        ),
        "grows" => l5!(
            "It grows when {v}",
            "Crece cuando {v}",
            "Gorakorra da {v} denean",
            "Creix quan {v}",
            "Crece cando {v}",
        ),
        "falls" => l5!(
            "It falls when {v}",
            "Decrece cuando {v}",
            "Beherakorra da {v} denean",
            "Decreix quan {v}",
            "Decrece cando {v}",
        ),
        "up" => l5!(
            "It opens upwards ∪ when {v}",
            "Se abre hacia arriba ∪ cuando {v}",
            "Gorantz irekitzen da ∪ {v} denean",
            "S’obre cap amunt ∪ quan {v}",
            "Ábrese cara arriba ∪ cando {v}",
        ),
        "down" => l5!(
            "It opens downwards ∩ when {v}",
            "Se abre hacia abajo ∩ cuando {v}",
            "Beherantz irekitzen da ∩ {v} denean",
            "S’obre cap avall ∩ quan {v}",
            "Ábrese cara abaixo ∩ cando {v}",
        ),
        "vertical" => l5!(
            "Its vertical asymptote is x = {v}",
            "Su asíntota vertical es x = {v}",
            "Asintota bertikala x = {v} da",
            "L’asímptota vertical és x = {v}",
            "A súa asíntota vertical é x = {v}",
        ),
        "horizontal" => l5!(
            "Its horizontal asymptote is y = {v}",
            "Su asíntota horizontal es y = {v}",
            "Asintota horizontala y = {v} da",
            "L’asímptota horitzontal és y = {v}",
            "A súa asíntota horizontal é y = {v}",
        ),
        "cuts_x" => l5!(
            "It cuts the x-axis at x = {v}",
            "Corta el eje x en x = {v}",
            "x ardatza x = {v} puntuan ebakitzen du",
            "Talla l’eix x en x = {v}",
            "Corta o eixe x en x = {v}",
        ),
        "cuts_y" => l5!(
            "It cuts the y-axis at y = {v}",
            "Corta el eje y en y = {v}",
            "y ardatza y = {v} puntuan ebakitzen du",
            "Talla l’eix y en y = {v}",
            "Corta o eixe y en y = {v}",
        ),
        _ => return None,
    })
}

/// Two different non-zero numbers in ±[1, hi].
fn two<R: Rng + ?Sized>(rng: &mut R, hi: i64) -> (i64, i64) {
    loop {
        let (a, b) = (nz(rng, 1, hi), nz(rng, 1, hi));
        if a != b {
            return (a, b);
        }
    }
}

// ------------------------------------------------------------------ function_domain

fn den_zero(den: &str, sols: &str) -> L10n {
    l5!(
        "It is not possible to divide by 0, so look for the zeros of the denominator: {den} = 0 gives {sols}",
        "No se puede dividir entre 0, así que se buscan los ceros del denominador: {den} = 0 da {sols}",
        "Ezin da 0 zenbakiaz zatitu; beraz, izendatzailearen zeroak bilatu behar dira: {den} = 0 berdinketak {sols} ematen du",
        "No es pot dividir entre 0, així que es busquen els zeros del denominador: {den} = 0 dona {sols}",
        "Non se pode dividir entre 0, así que se buscan os ceros do denominador: {den} = 0 dá {sols}",
    )
}

fn excluded_one<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b) = two(rng, 7);
    let m = rng.gen_range(1..=3);
    let den = [-m * a, m];
    let f = Rat::from_ints(&[-b, 1], &den);
    num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "Which value of x is not in the domain of f?",
            "¿Qué valor de x no está en el dominio de f?",
            "x-ren zein balio ez dago f-ren definizio-eremuan?",
            "Quin valor de x no és al domini de f?",
            "Que valor de x non está no dominio de f?",
        ),
        format!("f(x) = {}", f.text()),
        r(a, 1),
        &[r(b, 1), r(-a, 1), r(-b, 1)],
        &[den_zero(&ptext(&den), &format!("x = {}", int(a)))],
    )
}

fn excluded_two<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (a, b) = loop {
        let (a, b) = two(rng, 5);
        if a != -b {
            break (a.min(b), a.max(b));
        }
    };
    let c = loop {
        let c = nz(rng, 1, 6);
        if ![a, b, -a, -b].contains(&c) {
            break c;
        }
    };
    let den = mul(&[-a, 1], &[-b, 1]);
    let f = Rat::from_ints(&[-c, 1], &den);
    let set = |mut v: Vec<i64>| {
        v.sort_unstable();
        let v: Vec<String> = v.into_iter().map(int).collect();
        format!("{{{}}}", v.join(", "))
    };
    let den = ptext(&den);
    let both = format!("x = {}, x = {}", int(a), int(b));
    text_q(
        rng,
        l5!(
            "Which values of x are not in the domain of f?",
            "¿Qué valores de x no están en el dominio de f?",
            "x-ren zein balio ez daude f-ren definizio-eremuan?",
            "Quins valors de x no són al domini de f?",
            "Que valores de x non están no dominio de f?",
        ),
        format!("f(x) = {}", f.text()),
        &set(vec![a, b]),
        vec![set(vec![-a, -b]), set(vec![a, b, c]), set(vec![a, c])],
        &[den_zero(&den, &both)],
    )
}

fn domain_prompt() -> L10n {
    l5!(
        "What is the domain of f?",
        "¿Cuál es el dominio de f?",
        "Zein da f-ren definizio-eremua?",
        "Quin és el domini de f?",
        "Cal é o dominio de f?",
    )
}

/// A linear inside with a whole zero `a` ≠ 0: `x − 3`, `2x + 6`, `−x + 4`.
fn inside<R: Rng + ?Sized>(rng: &mut R, t: usize) -> (Vec<i64>, i64) {
    let a = nz(rng, 1, 6);
    let m = match t {
        0 => 1,
        1 => *[1, 2, 3, -1].choose(rng).unwrap(),
        _ => *[2, 3, -1, -2].choose(rng).unwrap(),
    };
    (vec![-m * a, m], a)
}

fn domain_rule(f: &Fx) -> L10n {
    match f {
        Fx::Root(_) => l5!(
            "A square root needs a number that is not negative inside",
            "Dentro de una raíz cuadrada no puede haber un número negativo",
            "Erro karratu baten barruan ezin da zenbaki negatiborik egon",
            "Dins d’una arrel quadrada no hi pot haver un nombre negatiu",
            "Dentro dunha raíz cadrada non pode haber un número negativo",
        ),
        Fx::OverRoot(_) => l5!(
            "The root needs a number that is not negative, and here it is also a denominator, so it cannot be 0 either",
            "Dentro de la raíz no puede haber un número negativo y, como está en el denominador, tampoco puede ser 0",
            "Erroaren barruan ezin da zenbaki negatiborik egon eta, izendatzailean dagoenez, ezin da 0 izan ere",
            "Dins de l’arrel no hi pot haver un nombre negatiu i, com que és al denominador, tampoc no pot ser 0",
            "Dentro da raíz non pode haber un número negativo e, como está no denominador, tampouco pode ser 0",
        ),
        _ => l5!(
            "Only positive numbers have a logarithm: neither 0 nor negative numbers do",
            "Solo tienen logaritmo los números positivos: ni el 0 ni los negativos",
            "Zenbaki positiboek bakarrik dute logaritmoa: ez 0k, ez negatiboek",
            "Només tenen logaritme els nombres positius: ni el 0 ni els negatius",
            "Só teñen logaritmo os números positivos: nin o 0 nin os negativos",
        ),
    }
}

/// √(x − 3), 1/√(2x + 6), ln(4 − x).
fn domain_root<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let (p, a) = inside(rng, t);
    let pp = Poly::from_ints(&p);
    let body = ptext(&p);
    let (f, text) = match rng.gen_range(0..if t == 0 { 2 } else { 3 }) {
        0 => (Fx::Root(pp), format!("√({body})")),
        1 => (Fx::Ln(pp), format!("ln({body})")),
        _ => (Fx::OverRoot(pp), format!("1/√({body})")),
    };
    let ans = domain_text(&f).expect("a linear inside");
    let strict = !matches!(f, Fx::Root(_));
    let ops = |up: bool| match (up, strict) {
        (true, true) => (">", "≥"),
        (true, false) => ("≥", ">"),
        (false, true) => ("<", "≤"),
        (false, false) => ("≤", "<"),
    };
    let (good, end) = ops(p[1] > 0);
    let (back, _) = ops(p[1] < 0);
    let need = format!("{body} {}, {ans}", if strict { "> 0" } else { "≥ 0" });
    let mut parts = vec![domain_rule(&f), L10n::same(need)];
    if p[1] < 0 {
        parts.push(l5!(
            "Dividing by a negative number turns the inequality round",
            "Al dividir entre un número negativo la desigualdad cambia de sentido",
            "Zenbaki negatibo batez zatitzean, inekuazioaren noranzkoa aldatzen da",
            "En dividir entre un nombre negatiu la desigualtat canvia de sentit",
            "Ao dividir entre un número negativo a desigualdade cambia de sentido",
        ));
    }
    text_q(
        rng,
        domain_prompt(),
        format!("f(x) = {text}"),
        &ans,
        vec![
            format!("x {end} {}", int(a)),
            format!("x {back} {}", int(a)),
            format!("x {good} {}", int(-a)),
        ],
        &parts,
    )
}

/// (√(x + 2))/(x − 1): two conditions.
fn domain_two_conditions<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let a = nz(rng, 1, 5);
    let b = loop {
        let b = a + rng.gen_range(1..=6);
        if b != 0 {
            break b;
        }
    };
    let (p, d) = ([-a, 1], [-b, 1]);
    let f = Fx::RootOver(Poly::from_ints(&p), Poly::from_ints(&d));
    let ans = domain_text(&f).expect("two linear conditions");
    let (a, b) = (int(a), int(b));
    let (pt, dt) = (ptext(&p), ptext(&d));
    text_q(
        rng,
        domain_prompt(),
        format!("f(x) = (√({pt}))/({dt})"),
        &ans,
        vec![
            format!("x ≥ {a}"),
            format!("x ≠ {b}"),
            format!("x > {a}, x ≠ {b}"),
        ],
        &[
            l5!(
                "There are two conditions. Under the root: {pt} ≥ 0, so x ≥ {a}",
                "Hay dos condiciones. Dentro de la raíz: {pt} ≥ 0, así que x ≥ {a}",
                "Bi baldintza daude. Erroaren barruan: {pt} ≥ 0; beraz, x ≥ {a}",
                "Hi ha dues condicions. Dins de l’arrel: {pt} ≥ 0, així que x ≥ {a}",
                "Hai dúas condicións. Dentro da raíz: {pt} ≥ 0, así que x ≥ {a}",
            ),
            l5!(
                "In the denominator: {dt} ≠ 0, so x ≠ {b}",
                "En el denominador: {dt} ≠ 0, así que x ≠ {b}",
                "Izendatzailean: {dt} ≠ 0; beraz, x ≠ {b}",
                "Al denominador: {dt} ≠ 0, així que x ≠ {b}",
                "No denominador: {dt} ≠ 0, así que x ≠ {b}",
            ),
        ],
    )
}

/// x/(x² + 4) has every number in its domain; x/(x² − 4) has not.
fn domain_square<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let a = rng.gen_range(1..=6);
    let c = nz(rng, 1, 5);
    let sum = rng.gen_bool(0.6);
    let den = [if sum { a * a } else { -a * a }, 0, 1];
    let f = Rat::from_ints(&[c, 1], &den);
    let two = format!("x ≠ {}, x ≠ {a}", int(-a));
    let one = format!("x ≠ {a}");
    let ans = if sum {
        "all_reals".to_string()
    } else {
        two.clone()
    };
    let den = ptext(&den);
    let expl = if sum {
        l5!(
            "x^2 is never negative, so {den} is always positive: the denominator is never 0 and every number is allowed",
            "x^2 nunca es negativo, así que {den} siempre es positivo: el denominador nunca vale 0 y sirven todos los números",
            "x^2 ez da inoiz negatiboa; beraz, {den} beti da positiboa: izendatzailea ez da inoiz 0 eta zenbaki guztiek balio dute",
            "x^2 mai no és negatiu, així que {den} sempre és positiu: el denominador mai no val 0 i serveixen tots els nombres",
            "x^2 nunca é negativo, así que {den} sempre é positivo: o denominador nunca vale 0 e valen todos os números",
        )
    } else {
        den_zero(&den, &format!("x = {}, x = {a}", int(-a)))
    };
    let mut wrong = vec![
        "all_reals".to_string(),
        two,
        one,
        format!("x ≠ {}", int(-a)),
    ];
    wrong.retain(|w| *w != ans);
    text_q(
        rng,
        domain_prompt(),
        format!("f(x) = {}", f.text()),
        &ans,
        wrong,
        &[expl],
    )
}

/// Where the graph of (x − a)/(x − b) or of a quadratic cuts an axis.
fn cut<R: Rng + ?Sized>(rng: &mut R, choice: bool, on_x: bool) -> Question {
    // f(0) = m·a/b must be whole.
    let (a, b, m) = loop {
        let ((a, b), m) = (two(rng, 8), rng.gen_range(1..=3));
        if (m * a) % b == 0 && m * a / b != a {
            break (a, b, m);
        }
    };
    let f = Rat::from_ints(&[-m * a, m], &[-b, 1]);
    let y0 = m * a / b;
    let (num, x, y) = (ptext(&[-m * a, m]), int(a), int(y0));
    if on_x {
        num_q(
            rng,
            choice,
            Input::Integer,
            l5!(
                "At which x does the graph cut the x-axis?",
                "¿En qué x corta la gráfica el eje x?",
                "Zein x baliotan ebakitzen du grafikoak x ardatza?",
                "En quina x talla la gràfica l’eix x?",
                "En que x corta a gráfica o eixe x?",
            ),
            format!("f(x) = {} → x = ?", f.text()),
            r(a, 1),
            &[r(b, 1), r(y0, 1), r(-a, 1)],
            &[l5!(
                "On the x-axis y = 0. A fraction is 0 when its numerator is 0: {num} = 0, x = {x}",
                "En el eje x, y = 0. Una fracción vale 0 cuando su numerador es 0: {num} = 0, x = {x}",
                "x ardatzean y = 0 da. Zatiki bat 0 da zenbakitzailea 0 denean: {num} = 0, x = {x}",
                "A l’eix x, y = 0. Una fracció val 0 quan el numerador és 0: {num} = 0, x = {x}",
                "No eixe x, y = 0. Unha fracción vale 0 cando o seu numerador é 0: {num} = 0, x = {x}",
            )],
        )
    } else {
        let line = format!("f(0) = {} ÷ {} = {y}", int(-m * a), par(-b));
        num_q(
            rng,
            choice,
            Input::Integer,
            l5!(
                "At which y does the graph cut the y-axis?",
                "¿En qué y corta la gráfica el eje y?",
                "Zein y baliotan ebakitzen du grafikoak y ardatza?",
                "En quina y talla la gràfica l’eix y?",
                "En que y corta a gráfica o eixe y?",
            ),
            format!("f(x) = {} → y = ?", f.text()),
            r(y0, 1),
            &[r(a, 1), r(-y0, 1), r(b, 1)],
            &[l5!(
                "On the y-axis x = 0, so work out f(0): {line}",
                "En el eje y, x = 0, así que se calcula f(0): {line}",
                "y ardatzean x = 0 da; beraz, f(0) kalkulatu behar da: {line}",
                "A l’eix y, x = 0, així que es calcula f(0): {line}",
                "No eixe y, x = 0, así que se calcula f(0): {line}",
            )],
        )
    }
}

fn cuts_x<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (a, b) = loop {
        let (a, b) = two(rng, 6);
        if a != -b {
            break (a.min(b), a.max(b));
        }
    };
    let p = ptext(&mul(&[-a, 1], &[-b, 1]));
    let set = |a: i64, b: i64| format!("{{{}, {}}}", int(a.min(b)), int(a.max(b)));
    let sols = format!("x = {}, x = {}", int(a), int(b));
    text_q(
        rng,
        l5!(
            "At which values of x does the graph cut the x-axis?",
            "¿En qué valores de x corta la gráfica el eje x?",
            "x-ren zein baliotan ebakitzen du grafikoak x ardatza?",
            "En quins valors de x talla la gràfica l’eix x?",
            "En que valores de x corta a gráfica o eixe x?",
        ),
        format!("f(x) = {p}"),
        &set(a, b),
        vec![set(-a, -b), set(-a, b), set(a, -b), set(a - 1, b)],
        &[l5!(
            "On the x-axis y = 0, so solve f(x) = 0: {p} = 0 gives {sols}",
            "En el eje x, y = 0, así que se resuelve f(x) = 0: {p} = 0 da {sols}",
            "x ardatzean y = 0 da; beraz, f(x) = 0 ebatzi behar da: {p} = 0 ekuazioak {sols} ematen du",
            "A l’eix x, y = 0, així que es resol f(x) = 0: {p} = 0 dona {sols}",
            "No eixe x, y = 0, así que se resolve f(x) = 0: {p} = 0 dá {sols}",
        )],
    )
}

pub(super) fn function_domain<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..4)) {
        (0, 0) => excluded_one(rng, choice),
        (0, 1) => cut(rng, choice, true),
        (0, 2) => cut(rng, choice, false),
        (0, _) => domain_root(rng, 0),
        (1, 0) => cuts_x(rng),
        (1, 1) => excluded_two(rng),
        (1, _) => domain_root(rng, 1),
        (_, 0) => domain_square(rng),
        (_, 1) => domain_root(rng, 2),
        _ => domain_two_conditions(rng),
    }
}

// ------------------------------------------------------------------ limits_infinity

fn limit_prompt() -> L10n {
    l5!(
        "Work out the limit",
        "Calcula el límite",
        "Kalkulatu limitea",
        "Calcula el límit",
        "Calcula o límite",
    )
}

fn inf(plus: bool) -> &'static str {
    if plus {
        PLUS_INF
    } else {
        MINUS_INF
    }
}

/// A polynomial of degree `d` with leading coefficient `a` and at least one more term.
fn poly_deg<R: Rng + ?Sized>(rng: &mut R, d: usize, a: i64) -> Vec<i64> {
    let mut p: Vec<i64> = (0..d).map(|_| rng.gen_range(-5..=5)).collect();
    p[0] = nz(rng, 1, 7);
    p.push(a);
    // Never more than three terms.
    if d == 3 {
        let k = rng.gen_range(1..=2);
        p[k] = 0;
    }
    p
}

/// Infinite limits always offer both infinities, 0 and a number.
fn inf_q<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    expression: String,
    ans: &str,
    number: i64,
    expl: &[L10n],
) -> Question {
    let mut ch = keys(&[PLUS_INF, MINUS_INF, "0"]);
    ch.push(int(if number == 0 { 1 } else { number }));
    ch.shuffle(rng);
    keys_q(prompt, expression, ch, ans, expl)
}

fn limit_poly<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let d = rng.gen_range(2..=3);
    let a = nz(rng, 1, 5);
    let p = poly_deg(rng, d, a);
    let right = rng.gen_bool(0.4);
    let plus = (a > 0) == (right || d == 2);
    let (to, ans) = (inf(right), inf(plus));
    let mut lead = vec![0; d + 1];
    lead[d] = a;
    let lead = ptext(&lead);
    inf_q(
        rng,
        limit_prompt(),
        format!("lim x→{to} ({}) = ?", ptext(&p)),
        ans,
        a,
        &[
            l5!(
                "When x is huge, the term of highest degree is much bigger than the others and decides: {lead}",
                "Cuando x es enorme, el término de mayor grado es mucho mayor que los demás y decide él: {lead}",
                "x izugarri handia denean, maila handieneko gaia besteak baino askoz handiagoa da, eta hark erabakitzen du: {lead}",
                "Quan x és enorme, el terme de grau més alt és molt més gran que els altres i decideix ell: {lead}",
                "Cando x é enorme, o termo de maior grao é moito maior ca os demais e decide el: {lead}",
            ),
            power_sign(d, right, a, ans),
        ],
    )
}

/// The sign of a·x^d far away.
fn power_sign(d: usize, right: bool, a: i64, ans: &str) -> L10n {
    let to = inf(right);
    let power = inf(right || d.is_multiple_of(2));
    let xd = if d == 1 { "x".into() } else { format!("x^{d}") };
    if a > 0 {
        return l5!(
            "When x → {to}, {xd} goes to {power}, and multiplying by a positive number keeps the sign: {ans}",
            "Cuando x → {to}, {xd} tiende a {power}, y al multiplicar por un número positivo se mantiene el signo: {ans}",
            "x → {to} doanean, {xd} → {power} doa, eta zenbaki positibo batez biderkatzean zeinua mantentzen da: {ans}",
            "Quan x → {to}, {xd} tendeix a {power}, i en multiplicar per un nombre positiu es manté el signe: {ans}",
            "Cando x → {to}, {xd} tende a {power}, e ao multiplicar por un número positivo mantense o signo: {ans}",
        );
    }
    l5!(
        "When x → {to}, {xd} goes to {power}, and multiplying by a negative number changes the sign: {ans}",
        "Cuando x → {to}, {xd} tiende a {power}, y al multiplicar por un número negativo cambia el signo: {ans}",
        "x → {to} doanean, {xd} → {power} doa, eta zenbaki negatibo batez biderkatzean zeinua aldatzen da: {ans}",
        "Quan x → {to}, {xd} tendeix a {power}, i en multiplicar per un nombre negatiu canvia el signe: {ans}",
        "Cando x → {to}, {xd} tende a {power}, e ao multiplicar por un número negativo cambia o signo: {ans}",
    )
}

/// Equal degrees: the quotient of the leading coefficients.
fn limit_equal<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let d = if t == 0 { 1 } else { 2 };
    let (a, b) = loop {
        let (a, b) = (nz(rng, 1, 8), rng.gen_range(1..=4));
        if a.abs() != b && (t > 0 || a % b == 0) {
            break (a, b);
        }
    };
    let (num, den) = loop {
        let (p, q) = (poly_deg(rng, d, a), poly_deg(rng, d, b));
        // Never a multiple of the denominator, and the constants tell nothing.
        if p[0] * b != q[0] * a {
            break (p, q);
        }
    };
    let to = inf(rng.gen_bool(0.5));
    let f = Rat::from_ints(&num, &den);
    let line = format!("{} ÷ {b} = {}", int(a), rs(r(a, b)));
    num_q(
        rng,
        choice,
        Input::Fraction,
        limit_prompt(),
        format!("lim x→{to} {} = ?", f.text()),
        r(a, b),
        &[r(0, 1), r(b, a), r(num[0], den[0])],
        &[l5!(
            "Numerator and denominator have the same degree ({d}), so the limit is the quotient of the coefficients of their terms of highest degree: {line}",
            "El numerador y el denominador tienen el mismo grado ({d}), así que el límite es el cociente de los coeficientes de los términos de mayor grado: {line}",
            "Zenbakitzaileak eta izendatzaileak maila bera dute ({d}); beraz, limitea maila handieneko gaien koefizienteen arteko zatidura da: {line}",
            "El numerador i el denominador tenen el mateix grau ({d}), així que el límit és el quocient dels coeficients dels termes de grau més alt: {line}",
            "O numerador e o denominador teñen o mesmo grao ({d}), así que o límite é o cociente dos coeficientes dos termos de maior grao: {line}",
        )],
    )
}

/// Different degrees: 0 or infinite.
fn limit_degrees<R: Rng + ?Sized>(rng: &mut R, top_wins: bool) -> Question {
    let (hi, lo) = *[(2, 1), (3, 1), (3, 2)].choose(rng).unwrap();
    let (a, b) = (nz(rng, 1, 5), rng.gen_range(1..=3));
    let (x, y) = if top_wins { (hi, lo) } else { (lo, hi) };
    let f = Rat::from_ints(&poly_deg(rng, x, a), &poly_deg(rng, y, b));
    let right = rng.gen_bool(0.4);
    let to = inf(right);
    let e = format!("lim x→{to} {} = ?", f.text());
    if !top_wins {
        let expl = l5!(
            "The denominator has a higher degree ({y}) than the numerator ({x}): it grows much faster, so the quotient gets closer and closer to 0",
            "El denominador tiene mayor grado ({y}) que el numerador ({x}): crece mucho más deprisa, así que el cociente se acerca cada vez más a 0",
            "Izendatzailearen maila ({y}) zenbakitzailearena ({x}) baino handiagoa da: askoz azkarrago hazten da; beraz, zatidura gero eta hurbilago dago 0tik",
            "El denominador té més grau ({y}) que el numerador ({x}): creix molt més de pressa, així que el quocient s’acosta cada vegada més a 0",
            "O denominador ten maior grao ({y}) ca o numerador ({x}): medra moito máis rápido, así que o cociente achégase cada vez máis a 0",
        );
        return inf_q(rng, limit_prompt(), e, "0", a, &[expl]);
    }
    let k = x - y;
    let ans = inf((a > 0) == (right || k == 2));
    let lead = |d: usize, c: i64| {
        let mut p = vec![0; d + 1];
        p[d] = c;
        ptext(&p)
    };
    let (n1, d1) = (lead(x, a), lead(y, b));
    let power = if k == 1 {
        "x".to_string()
    } else {
        format!("x^{k}")
    };
    inf_q(
        rng,
        limit_prompt(),
        e,
        ans,
        a,
        &[
            l5!(
                "The numerator has a higher degree ({x}) than the denominator ({y}), so the limit is infinite. The terms of highest degree, {n1} and {d1}, give the sign: their quotient behaves like {power}",
                "El numerador tiene mayor grado ({x}) que el denominador ({y}), así que el límite es infinito. Los términos de mayor grado, {n1} y {d1}, dan el signo: su cociente se comporta como {power}",
                "Zenbakitzailearen maila ({x}) izendatzailearena ({y}) baino handiagoa da; beraz, limitea infinitua da. Maila handieneko gaiek, {n1} eta {d1}, ematen dute zeinua: haien zatidurak {power} bezala jokatzen du",
                "El numerador té més grau ({x}) que el denominador ({y}), així que el límit és infinit. Els termes de grau més alt, {n1} i {d1}, donen el signe: el seu quocient es comporta com {power}",
                "O numerador ten maior grao ({x}) ca o denominador ({y}), así que o límite é infinito. Os termos de maior grao, {n1} e {d1}, dan o signo: o seu cociente compórtase como {power}",
            ),
            power_sign(k, right, a, ans),
        ],
    )
}

/// One side of a zero of the denominator.
fn limit_side<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let a = nz(rng, 1, 5);
    let right = rng.gen_bool(0.5);
    // The denominator as written, its value's sign just to that side, and as coefficients.
    let (den, den_plus) = match (t, rng.gen_range(0..3)) {
        (0, _) | (1, 0) => (ptext(&[-a, 1]), right),
        (1, _) | (2, 0) => (ptext(&[a, -1]), !right),
        (_, 1) => (format!("{}^2", lf(1, -a)), true),
        _ => (ptext(&[-a * a, 0, 1]), right == (a > 0)),
    };
    let den = if den.ends_with("^2") {
        den
    } else {
        format!("({den})")
    };
    let (num, top) = loop {
        let p = if t == 0 {
            vec![nz(rng, 1, 8)]
        } else {
            vec![nz(rng, 1, 6), rng.gen_range(1..=3)]
        };
        let v = ev(&p, a);
        // (No common zero: with x² − a² that would be −a.)
        if v != 0 && ev(&p, -a) != 0 {
            break (p, v);
        }
    };
    let ans = inf((top > 0) == den_plus);
    let (side, cond) = if right { ("⁺", ">") } else { ("⁻", "<") };
    let at = int(a);
    let num = match &num[..] {
        [c] => int(*c),
        p => format!("({})", ptext(p)),
    };
    let sign = if den_plus { "> 0" } else { "< 0" };
    let d = if den.ends_with("^2") {
        den.clone()
    } else {
        den[1..den.len() - 1].to_string()
    };
    let topt = int(top);
    let prompt = if right {
        l5!(
            "Work out the limit from the right (x > {at})",
            "Calcula el límite por la derecha (x > {at})",
            "Kalkulatu eskuineko limitea (x > {at})",
            "Calcula el límit per la dreta (x > {at})",
            "Calcula o límite pola dereita (x > {at})",
        )
    } else {
        l5!(
            "Work out the limit from the left (x < {at})",
            "Calcula el límite por la izquierda (x < {at})",
            "Kalkulatu ezkerreko limitea (x < {at})",
            "Calcula el límit per l’esquerra (x < {at})",
            "Calcula o límite pola esquerda (x < {at})",
        )
    };
    inf_q(
        rng,
        prompt,
        format!("lim x→{at}{side} {num}/{den} = ?"),
        ans,
        top,
        &[
            l5!(
                "When x gets close to {at}, the numerator gets close to {topt} and the denominator to 0: the quotient is infinite and only its sign is missing",
                "Cuando x se acerca a {at}, el numerador se acerca a {topt} y el denominador a 0: el cociente es infinito y solo falta su signo",
                "x aldagaia {at} baliora hurbiltzean, zenbakitzailea {topt} baliora hurbiltzen da eta izendatzailea 0ra: zatidura infinitua da eta zeinua bakarrik falta da",
                "Quan x s’acosta a {at}, el numerador s’acosta a {topt} i el denominador a 0: el quocient és infinit i només en falta el signe",
                "Cando x se achega a {at}, o numerador achégase a {topt} e o denominador a 0: o cociente é infinito e só falta o seu signo",
            ),
            l5!(
                "With x {cond} {at} and very close, {d} {sign}, so the limit is {ans}",
                "Con x {cond} {at} y muy cerca, {d} {sign}, así que el límite es {ans}",
                "x {cond} {at} izanik eta oso hurbil, {d} {sign} da; beraz, limitea {ans} da",
                "Amb x {cond} {at} i molt a prop, {d} {sign}, així que el límit és {ans}",
                "Con x {cond} {at} e moi preto, {d} {sign}, así que o límite é {ans}",
            ),
        ],
    )
}

pub(super) fn limits_infinity<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..4)) {
        (0, 0) => limit_equal(rng, 0, choice),
        (0, 1) => limit_side(rng, 0),
        (0, _) => limit_poly(rng),
        (1, 0) => limit_equal(rng, 1, choice),
        (1, 1) => limit_side(rng, 1),
        (1, _) => {
            let top = rng.gen_bool(0.5);
            limit_degrees(rng, top)
        }
        (_, 0) => limit_equal(rng, 1, choice),
        (_, 1) => {
            let top = rng.gen_bool(0.7);
            limit_degrees(rng, top)
        }
        _ => limit_side(rng, 2),
    }
}

// ------------------------------------------------------------------ curves to draw

/// Half the width of the window of the drawn graphs: x and y from −6 to 6.
const W: i64 = 6;

/// A function that is drawn, by the numbers that shape its graph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Curve {
    /// a(x − h)² + k
    Par { a: i64, h: i64, k: i64 },
    /// Inflection point (h, v), extremes at h ± 1 with y = v ± 2.
    Cub { s: i64, h: i64, v: i64 },
    /// mx + n + r/(x − c)
    Hyp { m: i64, n: i64, c: i64, r: i64 },
}

impl Curve {
    pub(super) fn rat(&self) -> Rat {
        match *self {
            Curve::Par { a, h, k } => Rat::from_ints(&[a * h * h + k, -2 * a * h, a], &[1]),
            Curve::Cub { s, h, v } => {
                let e = s * v - h * h * h + 3 * h;
                let p = [s * e, s * 3 * (h * h - 1), -3 * s * h, s];
                Rat::from_ints(&p, &[1])
            }
            Curve::Hyp { m, n, c, r } => {
                let den = [-c, 1];
                Rat::from_ints(&add(&mul(&[n, m], &den), &[r]), &den)
            }
        }
    }

    fn text(&self) -> String {
        self.rat().text()
    }

    /// The same kind of graph with one thing wrong each: turned over, moved to the other side,
    /// moved up or down.
    fn variants(&self) -> [Curve; 3] {
        match *self {
            Curve::Par { a, h, k } => [
                Curve::Par { a: -a, h, k },
                Curve::Par { a, h: -h, k },
                Curve::Par { a, h, k: -k },
            ],
            Curve::Cub { s, h, v } => [
                Curve::Cub { s: -s, h, v },
                Curve::Cub { s, h: -h, v },
                Curve::Cub { s, h, v: -v },
            ],
            Curve::Hyp { m, n, c, r } => [
                Curve::Hyp { m, n, c, r: -r },
                Curve::Hyp { m, n, c: -c, r },
                Curve::Hyp { m, n: -n, c, r },
            ],
        }
    }

    /// Is the interval of a true statement the whole one? Its ends are where f changes.
    fn is_whole(&self, statement: &str) -> bool {
        let end = |v: i64| statement.ends_with(&format!(" {}", int(v)));
        match *self {
            Curve::Par { h, .. } | Curve::Cub { h, .. } => !statement.contains(":x ") || end(h),
            Curve::Hyp { .. } => true,
        }
    }

    pub(super) fn random<R: Rng + ?Sized>(rng: &mut R, kind: usize) -> Curve {
        let s = if rng.gen_bool(0.5) { 1 } else { -1 };
        match kind {
            0 => Curve::Par {
                a: s,
                h: nz(rng, 1, 3),
                k: nz(rng, 1, 3),
            },
            1 => Curve::Cub {
                s,
                h: nz(rng, 1, 2),
                v: nz(rng, 1, 2),
            },
            2 => Curve::Hyp {
                m: 0,
                n: nz(rng, 1, 3),
                c: nz(rng, 1, 3),
                r: nz(rng, 1, 4),
            },
            _ => Curve::Hyp {
                m: s,
                n: nz(rng, 1, 2),
                c: nz(rng, 1, 2),
                r: nz(rng, 1, 3),
            },
        }
    }

    /// The graph: a polynomial with dots at its turning points, or the two branches with their
    /// asymptotes (dashed, named), never joined across the vertical one.
    pub(super) fn graph(&self) -> Figure {
        let (mut lines, mut curves, mut points) = (vec![], vec![], vec![]);
        let mut poly = None;
        let mut dot = |x: i64, y: i64| {
            points.push(GraphPoint {
                x: x as f64,
                y: y as f64,
                label: None,
            })
        };
        match *self {
            Curve::Par { h, k, .. } => dot(h, k),
            Curve::Cub { s, h, v } => {
                dot(h - 1, v + 2 * s);
                dot(h + 1, v - 2 * s);
            }
            Curve::Hyp { m, n, c, r } => {
                lines = asymptote_lines(m, n, c);
                curves = vec![branch(m, n, c, r, -1.0), branch(m, n, c, r, 1.0)];
            }
        }
        if curves.is_empty() {
            let cs = self.rat().num.ints().expect("whole coefficients");
            poly = Some(cs.iter().map(|c| *c as f64).collect());
        }
        Figure::Graph {
            x_range: [-W, W],
            y_range: [-W, W],
            x_step: 1,
            y_step: 1,
            poly,
            points,
            tangent_at: None,
            lines,
            polygons: vec![],
            circles: vec![],
            vectors: vec![],
            curves,
            areas: vec![],
            borders: vec![],
        }
    }
}

fn asymptote_lines(m: i64, n: i64, c: i64) -> Vec<GraphLine> {
    vec![
        GraphLine {
            kind: LineKind::Vertical,
            at: c,
            label: format!("x = {}", int(c)),
            slope: None,
        },
        GraphLine {
            kind: if m == 0 {
                LineKind::Horizontal
            } else {
                LineKind::Oblique
            },
            at: n,
            label: format!("y = {}", ptext(&[n, m])),
            slope: (m != 0).then_some(m),
        },
    ]
}

/// One branch of y = mx + n + r/(x − c), to the left (−1) or to the right (1) of x = c, from just
/// outside the window near the asymptote to the edge.
fn branch(m: i64, n: i64, c: i64, r: i64, side: f64) -> GraphCurve {
    let far = W as f64 - side * c as f64;
    let near = r.abs() as f64 / 20.0;
    let mut points: Vec<[f64; 2]> = (0..=36)
        .map(|k| {
            let t = side * near * (far / near).powf(k as f64 / 36.0);
            let x = c as f64 + t;
            let y = m as f64 * x + n as f64 + r as f64 / t;
            [r3(x), r3(y)]
        })
        .collect();
    if side < 0.0 {
        points.reverse();
    }
    GraphCurve { points }
}

fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// A cubic or a parabola with labelled points, in a window around `xs`.
fn poly_graph(p: &[i64], xs: &[i64], points: Vec<GraphPoint>) -> Figure {
    let (lo, hi) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
    let ys: Vec<i64> = xs.iter().map(|x| ev(p, *x)).chain([0]).collect();
    let (y0, y1) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
    let margin = ((y1 - y0) / 4).max(2);
    let (x0, x1) = ((lo - 2).min(-1), (hi + 2).max(1));
    let (y0, y1) = (y0 - margin, y1 + margin);
    Figure::Graph {
        x_range: [x0, x1],
        y_range: [y0, y1],
        x_step: step_for(x1 - x0),
        y_step: step_for(y1 - y0),
        poly: Some(p.iter().map(|c| *c as f64).collect()),
        points,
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

/// "The graph of f has: vertex (2, −1), opening upwards ∪".
fn has_features(f: &Rat) -> L10n {
    let x = features(f).expect("a drawn function has features");
    L10n::new(
        format!("Look for {}", x.en),
        format!("Hay que buscar: {}", x.es),
        format!("Hauek bilatu behar dira: {}", x.eu),
        format!("Cal buscar: {}", x.ca),
        format!("Hai que buscar: {}", x.gl),
    )
}

// ------------------------------------------------------------------ asymptotes

fn vertical_prompt() -> L10n {
    l5!(
        "What is the vertical asymptote of f?",
        "¿Cuál es la asíntota vertical de f?",
        "Zein da f-ren asintota bertikala?",
        "Quina és l’asímptota vertical de f?",
        "Cal é a asíntota vertical de f?",
    )
}

/// The numbers of (kx + b)/(d(x − c)) with horizontal asymptote `h`.
fn simple_rat<R: Rng + ?Sized>(rng: &mut R) -> (Rat, i64, i64, i64) {
    loop {
        let (c, h) = two(rng, 6);
        let d = rng.gen_range(1..=2);
        let z = nz(rng, 1, 6);
        // h·d·x + b with a whole zero z, not c.
        if z != c && z != h && h.abs() * d <= 8 {
            let f = Rat::from_ints(&[-h * d * z, h * d], &[-d * c, d]);
            return (f, c, h, z);
        }
    }
}

fn vertical<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (f, c, h, z) = simple_rat(rng);
    let (den, num) = (text_of(&f.den), text_of(&f.num));
    let (at, top) = (int(c), int(f.num.at_int(c).map_or(0, |v| v.num as i64)));
    num_q(
        rng,
        choice,
        Input::Integer,
        vertical_prompt(),
        format!("f(x) = {} → x = ?", f.text()),
        r(c, 1),
        &[r(z, 1), r(h, 1), r(-c, 1)],
        &[l5!(
            "The denominator is 0 when {den} = 0, x = {at}, and there the numerator {num} is {top}, not 0. Near x = {at} the function goes to ±∞, so the asymptote is x = {at}",
            "El denominador vale 0 cuando {den} = 0, x = {at}, y ahí el numerador {num} vale {top}, no 0. Cerca de x = {at} la función se va a ±∞, así que la asíntota es x = {at}",
            "Izendatzailea 0 da {den} = 0 denean, x = {at}, eta hor {num} zenbakitzailea {top} da, ez 0. x = {at} baliotik hurbil funtzioa ±∞ aldera doa; beraz, asintota x = {at} da",
            "El denominador val 0 quan {den} = 0, x = {at}, i allà el numerador {num} val {top}, no 0. A prop de x = {at} la funció se’n va a ±∞, així que l’asímptota és x = {at}",
            "O denominador vale 0 cando {den} = 0, x = {at}, e aí o numerador {num} vale {top}, non 0. Preto de x = {at} a función vaise a ±∞, así que a asíntota é x = {at}",
        )],
    )
}

fn text_of(p: &Poly) -> String {
    crate::diagnosis::poly::text(p).unwrap_or_default()
}

fn horizontal<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let prompt = l5!(
        "What is the horizontal asymptote of f?",
        "¿Cuál es la asíntota horizontal de f?",
        "Zein da f-ren asintota horizontala?",
        "Quina és l’asímptota horitzontal de f?",
        "Cal é a asíntota horizontal de f?",
    );
    if t > 0 && rng.gen_bool(0.4) {
        // Lower degree on top: y = 0.
        let a = rng.gen_range(1..=5);
        let (b, c) = (rng.gen_range(1..=6), nz(rng, 1, 7));
        let den = if rng.gen_bool(0.5) {
            [a, 0, 1]
        } else {
            [-a * a, 0, 1]
        };
        if c == a * b || c == -a * b {
            return horizontal(rng, t, choice);
        }
        let f = Rat::from_ints(&[c, b], &den);
        return num_q(
            rng,
            choice,
            Input::Integer,
            prompt,
            format!("f(x) = {} → y = ?", f.text()),
            r(0, 1),
            &[r(b, 1), r(a, 1), r(c, 1)],
            &[l5!(
                "The horizontal asymptote is the limit when x → ±∞. The denominator has the higher degree, so the limit is 0: y = 0, the x-axis itself",
                "La asíntota horizontal es el límite cuando x → ±∞. El denominador tiene mayor grado, así que el límite es 0: y = 0, el propio eje x",
                "Asintota horizontala x → ±∞ doaneko limitea da. Izendatzaileak maila handiagoa du; beraz, limitea 0 da: y = 0, x ardatza bera",
                "L’asímptota horitzontal és el límit quan x → ±∞. El denominador té més grau, així que el límit és 0: y = 0, el mateix eix x",
                "A asíntota horizontal é o límite cando x → ±∞. O denominador ten maior grao, así que o límite é 0: y = 0, o propio eixe x",
            )],
        );
    }
    let (f, c, h, z) = simple_rat(rng);
    let (a, b) = (f.num.coef(1), f.den.coef(1));
    let line = format!("{} ÷ {} = {}", rs(a), rs(b), int(h));
    let at = int(h);
    num_q(
        rng,
        choice,
        Input::Integer,
        prompt,
        format!("f(x) = {} → y = ?", f.text()),
        r(h, 1),
        &[r(c, 1), r(0, 1), r(-h, 1), r(z, 1)],
        &[l5!(
            "The horizontal asymptote is the limit when x → ±∞. The degrees are equal, so divide the coefficients of x: {line}. The asymptote is y = {at}",
            "La asíntota horizontal es el límite cuando x → ±∞. Los grados son iguales, así que se dividen los coeficientes de x: {line}. La asíntota es y = {at}",
            "Asintota horizontala x → ±∞ doaneko limitea da. Mailak berdinak dira; beraz, x-ren koefizienteak zatitu behar dira: {line}. Asintota y = {at} da",
            "L’asímptota horitzontal és el límit quan x → ±∞. Els graus són iguals, així que es divideixen els coeficients de x: {line}. L’asímptota és y = {at}",
            "A asíntota horizontal é o límite cando x → ±∞. Os graos son iguais, así que se dividen os coeficientes de x: {line}. A asíntota é y = {at}",
        )],
    )
}

fn oblique<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let m = if t < 2 {
        1
    } else {
        *[1, 2, -1, 3].choose(rng).unwrap()
    };
    // A quotient mx + n and a remainder that are not hidden: n ≠ 0, b ≠ n.
    let (c, n0, r0) = loop {
        let (c, n0, r0) = (nz(rng, 1, 5), nz(rng, 1, 5), nz(rng, 1, 6));
        if n0 != m * c {
            break (c, n0, r0);
        }
    };
    let f = Curve::Hyp { m, n: n0, c, r: r0 }.rat();
    let line = |n: i64| format!("y = {}", ptext(&[n, m]));
    let ans = line(n0);
    let b = f.num.coef(1).num as i64;
    let (num, den) = (text_of(&f.num), text_of(&f.den));
    let (quot, rest) = (ptext(&[n0, m]), int(r0));
    text_q(
        rng,
        l5!(
            "Which line is the oblique asymptote of f?",
            "¿Qué recta es la asíntota oblicua de f?",
            "Zein zuzen da f-ren asintota zeiharra?",
            "Quina recta és l’asímptota obliqua de f?",
            "Que recta é a asíntota oblicua de f?",
        ),
        format!("f(x) = {}", f.text()),
        &ans,
        vec![line(0), line(b), line(-n0), line(n0 + 1), line(n0 - 1)],
        &[
            l5!(
                "The numerator has one degree more than the denominator, so there is an oblique asymptote: divide (Ruffini’s rule works)",
                "El numerador tiene un grado más que el denominador, así que hay asíntota oblicua: se hace la división (sirve la regla de Ruffini)",
                "Zenbakitzaileak izendatzaileak baino maila bat gehiago du; beraz, asintota zeiharra dago: zatiketa egin behar da (Ruffiniren erregelak balio du)",
                "El numerador té un grau més que el denominador, així que hi ha asímptota obliqua: es fa la divisió (serveix la regla de Ruffini)",
                "O numerador ten un grao máis ca o denominador, así que hai asíntota oblicua: faise a división (vale a regra de Ruffini)",
            ),
            l5!(
                "({num}) ÷ ({den}) gives the quotient {quot} and the remainder {rest}. Far away the remainder does not count: {ans}",
                "({num}) ÷ ({den}) da cociente {quot} y resto {rest}. Lejos, el resto no cuenta: {ans}",
                "({num}) ÷ ({den}) zatiketan zatidura {quot} da eta hondarra {rest}. Urrutian hondarrak ez du eraginik: {ans}",
                "({num}) ÷ ({den}) dona quocient {quot} i residu {rest}. Lluny, el residu no compta: {ans}",
                "({num}) ÷ ({den}) dá cociente {quot} e resto {rest}. Lonxe, o resto non conta: {ans}",
            ),
        ],
    )
}

fn all_asymptotes<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let prompt = l5!(
        "Which are all the asymptotes of f?",
        "¿Cuáles son todas las asíntotas de f?",
        "Zein dira f-ren asintota guztiak?",
        "Quines són totes les asímptotes de f?",
        "Cales son todas as asíntotas de f?",
    );
    let (f, wrong) = if t == 2 && rng.gen_bool(0.6) {
        let a = rng.gen_range(1..=5);
        let h = nz(rng, 1, 4);
        let k = rng.gen_range(1..=6);
        if h * a * a + k == 0 || h == a {
            return all_asymptotes(rng, t);
        }
        let f = Rat::from_ints(&[k, 0, h], &[-a * a, 0, 1]);
        let (m, a, h) = (int(-a), int(a), int(h));
        let wrong = vec![
            format!("x = {a}, y = {h}"),
            format!("x = {m}, x = {a}, y = 0"),
            format!("x = {h}, y = {m}, y = {a}"),
        ];
        (f, wrong)
    } else {
        let (f, c, h, _) = simple_rat(rng);
        let pair = |x: i64, y: i64| format!("x = {}, y = {}", int(x), int(y));
        (f, vec![pair(h, c), pair(-c, h), pair(c, 0), pair(c, -h)])
    };
    let ans = asymptotes_text(&f).expect("asymptotes");
    let (x, y) = ans.rsplit_once(", ").expect("two parts");
    let den = text_of(&f.den);
    let deg = f.den.degree();
    let line = format!(
        "{} ÷ {} = {}",
        rs(f.num.coef(deg)),
        rs(f.den.coef(deg)),
        &y[4..]
    );
    text_q(
        rng,
        prompt,
        format!("f(x) = {}", f.text()),
        &ans,
        wrong,
        &[
            l5!(
                "Vertical: {den} = 0 gives {x}, where the numerator is not 0",
                "Vertical: {den} = 0 da {x}, y ahí el numerador no vale 0",
                "Bertikala: {den} = 0 berdinketak {x} ematen du, eta hor zenbakitzailea ez da 0",
                "Vertical: {den} = 0 dona {x}, i allà el numerador no val 0",
                "Vertical: {den} = 0 dá {x}, e aí o numerador non vale 0",
            ),
            l5!(
                "Horizontal: the degrees are equal and the limit when x → ±∞ is {line}, so {y}",
                "Horizontal: los grados son iguales y el límite cuando x → ±∞ es {line}, así que {y}",
                "Horizontala: mailak berdinak dira eta x → ±∞ doaneko limitea {line} da; beraz, {y}",
                "Horitzontal: els graus són iguals i el límit quan x → ±∞ és {line}, així que {y}",
                "Horizontal: os graos son iguais e o límite cando x → ±∞ é {line}, así que {y}",
            ),
        ],
    )
}

/// One of the two zeros of the denominator is also a zero of the numerator: only a hole there.
fn hole<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (h, c, z) = loop {
        let ((h, c), z) = (two(rng, 5), nz(rng, 1, 6));
        if h != -c && z != h && z != c {
            break (h, c, z);
        }
    };
    let num = mul(&[-h, 1], &[-z, 1]);
    let den = mul(&[-h, 1], &[-c, 1]);
    let f = Rat::from_ints(&num, &den);
    let (den, both) = (
        ptext(&den),
        format!("x = {}, x = {}", int(h.min(c)), int(h.max(c))),
    );
    let (hole, at) = (int(h), int(c));
    let simple = Rat::from_ints(&[-z, 1], &[-c, 1]).text();
    num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "f has only one vertical asymptote. Where is it?",
            "f tiene una sola asíntota vertical. ¿Dónde está?",
            "f funtzioak asintota bertikal bakarra du. Non dago?",
            "f té una sola asímptota vertical. On és?",
            "f ten unha soa asíntota vertical. Onde está?",
        ),
        format!("f(x) = {} → x = ?", f.text()),
        r(c, 1),
        &[r(h, 1), r(z, 1), r(-c, 1)],
        &[
            den_zero(&den, &both),
            l5!(
                "But at x = {hole} the numerator is 0 too: the fraction simplifies to {simple} and there is only a hole there. The asymptote is x = {at}",
                "Pero en x = {hole} el numerador también vale 0: la fracción se simplifica, {simple}, y ahí solo hay un agujero. La asíntota es x = {at}",
                "Baina x = {hole} puntuan zenbakitzailea ere 0 da: zatikia sinplifikatu egiten da, {simple}, eta hor zulo bat baino ez dago. Asintota x = {at} da",
                "Però en x = {hole} el numerador també val 0: la fracció se simplifica, {simple}, i allà només hi ha un forat. L’asímptota és x = {at}",
                "Pero en x = {hole} o numerador tamén vale 0: a fracción simplifícase, {simple}, e aí só hai un burato. A asíntota é x = {at}",
            ),
        ],
    )
}

/// The drawing of a function with its asymptotes: which function is it?
fn asymptotes_drawn<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let kind = if t == 2 && rng.gen_bool(0.6) { 3 } else { 2 };
    let c = Curve::random(rng, kind);
    let Curve::Hyp { m, n, c: x, .. } = c else {
        unreachable!("a curve with asymptotes")
    };
    let (x, y) = (int(x), ptext(&[n, m]));
    let q = text_q(
        rng,
        l5!(
            "The dashed lines are the asymptotes. Which function is drawn?",
            "Las rectas discontinuas son las asíntotas. ¿Qué función está dibujada?",
            "Marra etenak asintotak dira. Zein funtzio dago marraztuta?",
            "Les rectes discontínues són les asímptotes. Quina funció hi ha dibuixada?",
            "As rectas descontinuas son as asíntotas. Que función está debuxada?",
        ),
        "f(x) = ?".to_string(),
        &c.text(),
        c.variants().iter().map(Curve::text).collect(),
        &[
            l5!(
                "The vertical asymptote x = {x} is the zero of the denominator, and far away the curve goes along y = {y}",
                "La asíntota vertical x = {x} es el cero del denominador, y lejos la curva se pega a y = {y}",
                "x = {x} asintota bertikala izendatzailearen zeroa da, eta urrutian kurba y = {y} zuzenera hurbiltzen da",
                "L’asímptota vertical x = {x} és el zero del denominador, i lluny la corba s’enganxa a y = {y}",
                "A asíntota vertical x = {x} é o cero do denominador, e lonxe a curva pégase a y = {y}",
            ),
            check_side(&c),
        ],
    );
    q.with_figure(c.graph())
}

/// "Just to the right of x = 2 it goes to +∞: the numerator is positive there".
fn check_side(c: &Curve) -> L10n {
    let Curve::Hyp { c: x, r, .. } = *c else {
        unreachable!("a curve with asymptotes")
    };
    let (x, goes, top) = (int(x), inf(r > 0), int(r));
    let f = c.text();
    l5!(
        "Just to the right of x = {x} it goes to {goes}, so at x = {x} the numerator has that sign (it is {top}): f(x) = {f}",
        "Justo a la derecha de x = {x} se va a {goes}, así que en x = {x} el numerador tiene ese signo (vale {top}): f(x) = {f}",
        "x = {x} zuzenaren eskuin-eskuinean {goes} aldera doa; beraz, x = {x} puntuan zenbakitzaileak zeinu hori du ({top} da): f(x) = {f}",
        "Just a la dreta de x = {x} se’n va a {goes}, així que en x = {x} el numerador té aquest signe (val {top}): f(x) = {f}",
        "Xusto á dereita de x = {x} vaise a {goes}, así que en x = {x} o numerador ten ese signo (vale {top}): f(x) = {f}",
    )
}

pub(super) fn asymptotes<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..5)) {
        (0, 0..=1) => vertical(rng, choice),
        (0, 2..=3) => horizontal(rng, 0, choice),
        (0, _) => asymptotes_drawn(rng, 0),
        (1, 0) => horizontal(rng, 1, choice),
        (1, 1) => asymptotes_drawn(rng, 1),
        (1, 2) => oblique(rng, 1),
        (1, _) => all_asymptotes(rng, 1),
        (_, 0) => all_asymptotes(rng, 2),
        (_, 1) => oblique(rng, 2),
        (_, 2) => asymptotes_drawn(rng, 2),
        _ => hole(rng, choice),
    }
}

// ------------------------------------------------------------------ growth_intervals

/// A cubic with its maximum and minimum at p < q (one of them the maximum by its sign):
/// f′ = 3s(x − p)(x − q) when p + q is even, 6s(x − p)(x − q) otherwise.
struct Cubic {
    f: Vec<i64>,
    d: Vec<i64>,
    p: i64,
    q: i64,
    s: i64,
}

fn cubic<R: Rng + ?Sized>(rng: &mut R) -> Cubic {
    let p = rng.gen_range(-3..=2);
    let q = p + rng.gen_range(1..=4);
    let s = if rng.gen_bool(0.5) { 1 } else { -1 };
    let k = if (p + q) % 2 == 0 { 1 } else { 2 };
    let f = vec![
        rng.gen_range(-5..=5),
        s * 3 * k * p * q,
        -s * 3 * k * (p + q) / 2,
        s * k,
    ];
    let d = der(&f);
    Cubic { f, d, p, q, s }
}

/// a(x − h)² + k with h ≠ 0.
fn parabola<R: Rng + ?Sized>(rng: &mut R) -> (Vec<i64>, i64, i64) {
    let a = nz(rng, 1, 2);
    let h = nz(rng, 1, 5);
    let k = rng.gen_range(-6..=6);
    (vec![a * h * h + k, -2 * a * h, a], a, h)
}

fn derivative_line(p: &[i64]) -> L10n {
    let d = ptext(&der(p));
    l5!(
        "The derivative tells how f changes: f′(x) = {d}",
        "La derivada dice cómo cambia f: f′(x) = {d}",
        "Deribatuak f nola aldatzen den esaten du: f′(x) = {d}",
        "La derivada diu com canvia f: f′(x) = {d}",
        "A derivada di como cambia f: f′(x) = {d}",
    )
}

fn behaviour<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let (f, special): (Vec<i64>, Vec<i64>) = if t == 0 {
        let (f, _, h) = parabola(rng);
        (f, vec![h])
    } else {
        let c = cubic(rng);
        (c.f, vec![c.p, c.q])
    };
    let a = if rng.gen_bool(0.4) {
        *special.choose(rng).unwrap()
    } else {
        special[0] + rng.gen_range(-2..=3)
    };
    let d = der(&f);
    let dd = der(&d);
    let (v, w) = (ev(&d, a), ev(&dd, a));
    let at = int(a);
    let (ans, end) = if v != 0 {
        let line = value("f′", &d, a);
        if v > 0 {
            (
                "grows",
                l5!(
                    "{line} is positive, so f is growing at x = {at}",
                    "{line} es positiva, así que f crece en x = {at}",
                    "{line} positiboa da; beraz, f gorakorra da x = {at} puntuan",
                    "{line} és positiva, així que f creix en x = {at}",
                    "{line} é positiva, así que f crece en x = {at}",
                ),
            )
        } else {
            (
                "falls",
                l5!(
                    "{line} is negative, so f is falling at x = {at}",
                    "{line} es negativa, así que f decrece en x = {at}",
                    "{line} negatiboa da; beraz, f beherakorra da x = {at} puntuan",
                    "{line} és negativa, així que f decreix en x = {at}",
                    "{line} é negativa, así que f decrece en x = {at}",
                ),
            )
        }
    } else {
        let (line, second) = (value("f′", &d, a), value("f″", &dd, a));
        if w < 0 {
            (
                "maximum",
                l5!(
                    "{line}, and {second} is negative: f stops growing and starts to fall, a maximum",
                    "{line}, y {second} es negativa: f deja de crecer y empieza a decrecer, un máximo",
                    "{line} da, eta {second} negatiboa da: f-k gora egiteari utzi eta behera hasten da, maximo bat",
                    "{line}, i {second} és negativa: f deixa de créixer i comença a decréixer, un màxim",
                    "{line}, e {second} é negativa: f deixa de crecer e empeza a decrecer, un máximo",
                ),
            )
        } else {
            (
                "minimum",
                l5!(
                    "{line}, and {second} is positive: f stops falling and starts to grow, a minimum",
                    "{line}, y {second} es positiva: f deja de decrecer y empieza a crecer, un mínimo",
                    "{line} da, eta {second} positiboa da: f-k behera egiteari utzi eta gora hasten da, minimo bat",
                    "{line}, i {second} és positiva: f deixa de decréixer i comença a créixer, un mínim",
                    "{line}, e {second} é positiva: f deixa de decrecer e empeza a crecer, un mínimo",
                ),
            )
        }
    };
    keys_q(
        l5!(
            "At x = {at}, is f growing or falling, or does it have a maximum or a minimum?",
            "En x = {at}, ¿f crece, decrece o tiene un máximo o un mínimo?",
            "x = {at} puntuan, f gorakorra da, beherakorra da, edo maximo edo minimo bat du?",
            "En x = {at}, f creix, decreix o té un màxim o un mínim?",
            "En x = {at}, f crece, decrece ou ten un máximo ou un mínimo?",
        ),
        format!("f(x) = {}, x = {at}", ptext(&f)),
        keys(&["grows", "falls", "maximum", "minimum"]),
        ans,
        &[derivative_line(&f), end],
    )
}

fn growth_prompt(up: bool) -> L10n {
    if up {
        l5!(
            "Which is the largest interval where f grows?",
            "¿Cuál es el mayor intervalo en el que f crece?",
            "Zein da f gorakorra den tarterik handiena?",
            "Quin és l’interval més gran on f creix?",
            "Cal é o maior intervalo no que f crece?",
        )
    } else {
        l5!(
            "Which is the largest interval where f falls?",
            "¿Cuál es el mayor intervalo en el que f decrece?",
            "Zein da f beherakorra den tarterik handiena?",
            "Quin és l’interval més gran on f decreix?",
            "Cal é o maior intervalo no que f decrece?",
        )
    }
}

/// `x < 2` / `x > 2`.
fn side(right: bool, a: i64) -> String {
    format!("x {} {}", if right { ">" } else { "<" }, int(a))
}

/// `−1 < x < 3`.
fn between(a: i64, b: i64) -> String {
    format!("{} < x < {}", int(a), int(b))
}

/// Wrong intervals for the one between p and q.
fn wrong_between(p: i64, q: i64) -> Vec<String> {
    let mut v = vec![side(false, p), side(true, q)];
    if p != -q {
        v.push(between(-q, -p));
    }
    v.push(side(true, p));
    v
}

fn sign_study(name: &str, d: &[i64], zeros: &[i64], up: bool, ans: &str) -> L10n {
    let all: Vec<String> = zeros.iter().map(|z| format!("x = {}", int(*z))).collect();
    let (d, at) = (ptext(d), all.join(", "));
    let sign = if up { "> 0" } else { "< 0" };
    if zeros.len() == 1 {
        return l5!(
            "{name}(x) = {d} is 0 at {at}. Try a value on each side: {name}(x) {sign} when {ans}",
            "{name}(x) = {d} vale 0 en {at}. Se prueba un valor a cada lado: {name}(x) {sign} cuando {ans}",
            "{name}(x) = {d} adierazpena 0 da {at} denean. Probatu balio bat alde bakoitzean: {name}(x) {sign} da {ans} denean",
            "{name}(x) = {d} val 0 en {at}. Es prova un valor a cada costat: {name}(x) {sign} quan {ans}",
            "{name}(x) = {d} vale 0 en {at}. Próbase un valor a cada lado: {name}(x) {sign} cando {ans}",
        );
    }
    l5!(
        "{name}(x) = {d} is 0 at {at}. Those points cut the line into three intervals; try a value in each one: {name}(x) {sign} when {ans}",
        "{name}(x) = {d} vale 0 en {at}. Esos puntos dividen la recta en tres intervalos; se prueba un valor en cada uno: {name}(x) {sign} cuando {ans}",
        "{name}(x) = {d} adierazpena 0 da {at} denean. Puntu horiek zuzena hiru tartetan banatzen dute; probatu balio bat tarte bakoitzean: {name}(x) {sign} da {ans} denean",
        "{name}(x) = {d} val 0 en {at}. Aquests punts divideixen la recta en tres intervals; es prova un valor en cada un: {name}(x) {sign} quan {ans}",
        "{name}(x) = {d} vale 0 en {at}. Eses puntos dividen a recta en tres intervalos; próbase un valor en cada un: {name}(x) {sign} cando {ans}",
    )
}

fn growth_rule() -> L10n {
    l5!(
        "f grows where f′ is positive and falls where f′ is negative",
        "f crece donde f′ es positiva y decrece donde f′ es negativa",
        "f gorakorra da f′ positiboa den tokian, eta beherakorra f′ negatiboa den tokian",
        "f creix on f′ és positiva i decreix on f′ és negativa",
        "f crece onde f′ é positiva e decrece onde f′ é negativa",
    )
}

/// Where f grows or falls, from its formula or (`drawn`) from its graph.
fn growth_interval<R: Rng + ?Sized>(rng: &mut R, t: usize, drawn: bool) -> Question {
    let (f, zeros, up, ans, wrong) = if t == 0 {
        let (f, a, h) = parabola(rng);
        let up = rng.gen_bool(0.5);
        let right = up == (a > 0);
        let wrong = vec![side(!right, h), side(right, -h), side(!right, -h)];
        (f, vec![h], up, side(right, h), wrong)
    } else {
        let c = cubic(rng);
        let ans = between(c.p, c.q);
        (c.f, vec![c.p, c.q], c.s < 0, ans, wrong_between(c.p, c.q))
    };
    let e = if drawn {
        "y = f(x)".to_string()
    } else {
        format!("f(x) = {}", ptext(&f))
    };
    let expl = if drawn {
        let tops: Vec<String> = zeros.iter().map(|x| pt(*x, ev(&f, *x))).collect();
        let tops = tops.join(", ");
        if up {
            l5!(
                "Read the graph from left to right. It changes direction at {tops}, and it goes up when {ans}",
                "Se lee la gráfica de izquierda a derecha. Cambia de sentido en {tops} y sube cuando {ans}",
                "Irakurri grafikoa ezkerretik eskuinera. Noranzkoa {tops} puntuan aldatzen da, eta gora doa {ans} denean",
                "Es llegeix la gràfica d’esquerra a dreta. Canvia de sentit a {tops} i puja quan {ans}",
                "Lese a gráfica de esquerda a dereita. Cambia de sentido en {tops} e sobe cando {ans}",
            )
        } else {
            l5!(
                "Read the graph from left to right. It changes direction at {tops}, and it goes down when {ans}",
                "Se lee la gráfica de izquierda a derecha. Cambia de sentido en {tops} y baja cuando {ans}",
                "Irakurri grafikoa ezkerretik eskuinera. Noranzkoa {tops} puntuan aldatzen da, eta behera doa {ans} denean",
                "Es llegeix la gràfica d’esquerra a dreta. Canvia de sentit a {tops} i baixa quan {ans}",
                "Lese a gráfica de esquerda a dereita. Cambia de sentido en {tops} e baixa cando {ans}",
            )
        }
    } else {
        sentences_open(&[growth_rule(), sign_study("f′", &der(&f), &zeros, up, &ans)])
    };
    let q = text_q(rng, growth_prompt(up), e, &ans, wrong, &[expl]);
    if !drawn {
        return q;
    }
    let dots = zeros
        .iter()
        .map(|x| GraphPoint {
            x: *x as f64,
            y: ev(&f, *x) as f64,
            label: None,
        })
        .collect();
    // (A parabola needs some of its two sides in the window.)
    let xs = match zeros[..] {
        [h] => vec![h - 2, h, h + 2],
        _ => zeros,
    };
    q.with_figure(poly_graph(&f, &xs, dots))
}

/// Sentences without the final full stop (it is added later).
fn sentences_open(parts: &[L10n]) -> L10n {
    let mut out = parts[0].clone();
    for p in &parts[1..] {
        out = super::join(&out, ". ", p);
    }
    out
}

/// f′ is given in factors: where is the maximum (minimum)?
fn extreme_from_derivative<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let p = rng.gen_range(-5..=4);
    let q = loop {
        let q = p + rng.gen_range(1..=6);
        if q != -p && q != 0 {
            break q;
        }
    };
    if p == 0 {
        return extreme_from_derivative(rng, choice);
    }
    let s = if rng.gen_bool(0.5) { 1 } else { -1 };
    let max = rng.gen_bool(0.5);
    // s > 0: + − + so the maximum is at p.
    let (ans, other) = if max == (s > 0) { (p, q) } else { (q, p) };
    let k = rng.gen_range(1..=3) * s;
    let kt = match k {
        1 => String::new(),
        -1 => "−".into(),
        k => int(k),
    };
    let (a, zeros) = (int(ans), format!("x = {}, x = {}", int(p), int(q)));
    let (prompt, end) = if max {
        (
            l5!(
                "This is the derivative of f. At which x does f have a maximum?",
                "Esta es la derivada de f. ¿En qué x tiene f un máximo?",
                "Hau f-ren deribatua da. Zein x baliotan du f-k maximo bat?",
                "Aquesta és la derivada de f. En quina x té f un màxim?",
                "Esta é a derivada de f. En que x ten f un máximo?",
            ),
            l5!(
                "At x = {a} the sign of f′ changes from + to −: f goes up and then down, a maximum",
                "En x = {a} el signo de f′ cambia de + a −: f sube y después baja, un máximo",
                "x = {a} puntuan f′-ren zeinua + izatetik − izatera pasatzen da: f gora doa eta gero behera, maximo bat",
                "En x = {a} el signe de f′ canvia de + a −: f puja i després baixa, un màxim",
                "En x = {a} o signo de f′ cambia de + a −: f sobe e despois baixa, un máximo",
            ),
        )
    } else {
        (
            l5!(
                "This is the derivative of f. At which x does f have a minimum?",
                "Esta es la derivada de f. ¿En qué x tiene f un mínimo?",
                "Hau f-ren deribatua da. Zein x baliotan du f-k minimo bat?",
                "Aquesta és la derivada de f. En quina x té f un mínim?",
                "Esta é a derivada de f. En que x ten f un mínimo?",
            ),
            l5!(
                "At x = {a} the sign of f′ changes from − to +: f goes down and then up, a minimum",
                "En x = {a} el signo de f′ cambia de − a +: f baja y después sube, un mínimo",
                "x = {a} puntuan f′-ren zeinua − izatetik + izatera pasatzen da: f behera doa eta gero gora, minimo bat",
                "En x = {a} el signe de f′ canvia de − a +: f baixa i després puja, un mínim",
                "En x = {a} o signo de f′ cambia de − a +: f baixa e despois sobe, un mínimo",
            ),
        )
    };
    num_q(
        rng,
        choice,
        Input::Integer,
        prompt,
        format!("f′(x) = {kt}{}{} → x = ?", lf(1, -p), lf(1, -q)),
        r(ans, 1),
        &[r(other, 1), r(-ans, 1), r(-other, 1)],
        &[
            l5!(
                "f′(x) = 0 at {zeros}. Try a value on each side of them",
                "f′(x) = 0 en {zeros}. Se prueba un valor a cada lado",
                "f′(x) = 0 da {zeros} denean. Probatu balio bat alde bakoitzean",
                "f′(x) = 0 en {zeros}. Es prova un valor a cada costat",
                "f′(x) = 0 en {zeros}. Próbase un valor a cada lado",
            ),
            end,
        ],
    )
}

/// The y of the maximum or minimum.
fn extreme_value<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let (f, x, max, other) = if t == 1 {
        let (f, a, h) = parabola(rng);
        (f, h, a < 0, None)
    } else {
        let c = cubic(rng);
        let max = rng.gen_bool(0.5);
        let (x, o) = if max == (c.s > 0) {
            (c.p, c.q)
        } else {
            (c.q, c.p)
        };
        (c.f, x, max, Some(o))
    };
    let y = ev(&f, x);
    let prompt = if max {
        l5!(
            "Find the y-coordinate of the maximum point of f",
            "Halla la coordenada y del punto máximo de f",
            "Aurkitu f-ren puntu maximoaren y koordenatua",
            "Troba la coordenada y del punt màxim de f",
            "Acha a coordenada y do punto máximo de f",
        )
    } else {
        l5!(
            "Find the y-coordinate of the minimum point of f",
            "Halla la coordenada y del punto mínimo de f",
            "Aurkitu f-ren puntu minimoaren y koordenatua",
            "Troba la coordenada y del punt mínim de f",
            "Acha a coordenada y do punto mínimo de f",
        )
    };
    let mut slips = vec![r(x, 1), r(-y, 1)];
    let d = der(&f);
    let mut zeros = vec![x];
    if let Some(o) = other {
        slips.insert(0, r(ev(&f, o), 1));
        zeros.push(o);
    }
    zeros.sort_unstable();
    let zeros: Vec<String> = zeros.iter().map(|z| format!("x = {}", int(*z))).collect();
    let (dt, zeros) = (ptext(&d), zeros.join(", "));
    let (second, line) = (value("f″", &der(&d), x), value("f", &f, x));
    num_q(
        rng,
        choice,
        Input::Integer,
        prompt,
        format!("f(x) = {} → y = ?", ptext(&f)),
        r(y, 1),
        &slips,
        &[
            l5!(
                "f′(x) = {dt} is 0 at {zeros}",
                "f′(x) = {dt} vale 0 en {zeros}",
                "f′(x) = {dt} adierazpena 0 da {zeros} denean",
                "f′(x) = {dt} val 0 en {zeros}",
                "f′(x) = {dt} vale 0 en {zeros}",
            ),
            l5!(
                "The sign of the second derivative tells which one it is: {second}. Now put that x in f: {line}",
                "El signo de la segunda derivada dice cuál es: {second}. Ahora se sustituye esa x en f: {line}",
                "Bigarren deribatuaren zeinuak esaten du zein den: {second}. Orain, ordezkatu x hori f funtzioan: {line}",
                "El signe de la segona derivada diu quin és: {second}. Ara se substitueix aquesta x a f: {line}",
                "O signo da segunda derivada di cal é: {second}. Agora substitúese ese x en f: {line}",
            ),
        ],
    )
}

pub(super) fn growth_intervals<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..4)) {
        (0, 0) => growth_interval(rng, 0, true),
        (0, 1) => growth_interval(rng, 0, false),
        (0, _) => behaviour(rng, 0),
        (1, 0) => growth_interval(rng, 1, true),
        (1, 1) => extreme_value(rng, 1, choice),
        (1, _) => extreme_from_derivative(rng, choice),
        (_, 0) => behaviour(rng, 2),
        (_, 1) => extreme_value(rng, 2, choice),
        (_, 2) => extreme_from_derivative(rng, choice),
        _ => growth_interval(rng, 2, false),
    }
}

// ------------------------------------------------------------------ curvature_inflection

fn curvature_rule() -> L10n {
    l5!(
        "The graph opens upwards ∪ where f″ is positive and downwards ∩ where f″ is negative",
        "La gráfica se abre hacia arriba ∪ donde f″ es positiva y hacia abajo ∩ donde f″ es negativa",
        "Grafikoa gorantz irekitzen da ∪ f″ positiboa den tokian, eta beherantz ∩ f″ negatiboa den tokian",
        "La gràfica s’obre cap amunt ∪ on f″ és positiva i cap avall ∩ on f″ és negativa",
        "A gráfica ábrese cara arriba ∪ onde f″ é positiva e cara abaixo ∩ onde f″ é negativa",
    )
}

/// A cubic with its inflection point at h: f″ = 6s(x − h).
fn inflected<R: Rng + ?Sized>(rng: &mut R) -> (Vec<i64>, i64, i64) {
    let (s, h) = (nz(rng, 1, 2), nz(rng, 1, 4));
    let f = vec![rng.gen_range(-6..=6), rng.gen_range(-6..=6), -3 * s * h, s];
    (f, s, h)
}

fn opening<R: Rng + ?Sized>(rng: &mut R, drawn: bool) -> Question {
    // Drawn: the curve with one dot A, clearly to one side of the inflection point.
    let (f, h, a) = if drawn {
        let c = Curve::random(rng, 1);
        let Curve::Cub { h, .. } = c else {
            unreachable!("a cubic")
        };
        let a = h + if rng.gen_bool(0.5) { 1 } else { -1 };
        (c.rat().num.ints().expect("whole"), h, a)
    } else {
        let (f, _, h) = inflected(rng);
        let a = h + rng.gen_range(-3..=3);
        (f, h, a)
    };
    let dd = der(&der(&f));
    let v = ev(&dd, a);
    let at = int(a);
    let choices = keys(&["opens_up", "opens_down", "inflection"]);
    let ans = &choices[match v.signum() {
        1 => 0,
        -1 => 1,
        _ => 2,
    }]
    .clone();
    if drawn {
        let expl = if v > 0 {
            l5!(
                "Near A the curve has the shape of a cup, ∪: it lies above its tangent",
                "Cerca de A la curva tiene forma de cuenco, ∪: queda por encima de su tangente",
                "A puntuaren inguruan kurbak katilu-forma du, ∪: bere ukitzailearen gainetik dago",
                "A prop de A la corba té forma de bol, ∪: queda per sobre de la seva tangent",
                "Preto de A a curva ten forma de cunca, ∪: queda por riba da súa tanxente",
            )
        } else {
            l5!(
                "Near A the curve has the shape of an arch, ∩: it lies below its tangent",
                "Cerca de A la curva tiene forma de arco, ∩: queda por debajo de su tangente",
                "A puntuaren inguruan kurbak arku-forma du, ∩: bere ukitzailearen azpitik dago",
                "A prop de A la corba té forma d’arc, ∩: queda per sota de la seva tangent",
                "Preto de A a curva ten forma de arco, ∩: queda por debaixo da súa tanxente",
            )
        };
        let q = keys_q(
            l5!(
                "How does the graph open at point A?",
                "¿Hacia dónde se abre la gráfica en el punto A?",
                "Norantz irekitzen da grafikoa A puntuan?",
                "Cap a on s’obre la gràfica al punt A?",
                "Cara a onde se abre a gráfica no punto A?",
            ),
            "y = f(x)".to_string(),
            choices,
            ans,
            &[expl],
        );
        let dot = GraphPoint {
            x: a as f64,
            y: ev(&f, a) as f64,
            label: Some("A".into()),
        };
        return q.with_figure(poly_graph(&f, &[h - 1, h + 1], vec![dot]));
    }
    let (ddt, line) = (ptext(&dd), value("f″", &dd, a));
    let end = match v.signum() {
        1 => l5!(
            "{line} is positive: it opens upwards ∪",
            "{line} es positiva: se abre hacia arriba ∪",
            "{line} positiboa da: gorantz irekitzen da ∪",
            "{line} és positiva: s’obre cap amunt ∪",
            "{line} é positiva: ábrese cara arriba ∪",
        ),
        -1 => l5!(
            "{line} is negative: it opens downwards ∩",
            "{line} es negativa: se abre hacia abajo ∩",
            "{line} negatiboa da: beherantz irekitzen da ∩",
            "{line} és negativa: s’obre cap avall ∩",
            "{line} é negativa: ábrese cara abaixo ∩",
        ),
        _ => l5!(
            "{line}, and f″ changes sign there: it goes from one shape to the other, an inflection point",
            "{line}, y ahí f″ cambia de signo: pasa de una forma a la otra, un punto de inflexión",
            "{line} da, eta hor f″-ren zeinua aldatzen da: forma batetik bestera pasatzen da, inflexio-puntu bat",
            "{line}, i allà f″ canvia de signe: passa d’una forma a l’altra, un punt d’inflexió",
            "{line}, e aí f″ cambia de signo: pasa dunha forma á outra, un punto de inflexión",
        ),
    };
    keys_q(
        l5!(
            "How does the graph open at x = {at}?",
            "¿Hacia dónde se abre la gráfica en x = {at}?",
            "Norantz irekitzen da grafikoa x = {at} puntuan?",
            "Cap a on s’obre la gràfica en x = {at}?",
            "Cara a onde se abre a gráfica en x = {at}?",
        ),
        format!("f(x) = {}, x = {at}", ptext(&f)),
        choices,
        ans,
        &[curvature_rule(), L10n::same(format!("f″(x) = {ddt}")), end],
    )
}

fn second_line(f: &[i64]) -> String {
    format!(
        "f′(x) = {}, f″(x) = {}",
        ptext(&der(f)),
        ptext(&der(&der(f)))
    )
}

fn inflection_x<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let c = cubic_even(rng);
    let h = (c.p + c.q) / 2;
    let (line, a) = (second_line(&c.f), int(h));
    num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "At which x is the inflection point of f?",
            "¿En qué x está el punto de inflexión de f?",
            "Zein x baliotan dago f-ren inflexio-puntua?",
            "En quina x és el punt d’inflexió de f?",
            "En que x está o punto de inflexión de f?",
        ),
        format!("f(x) = {} → x = ?", ptext(&c.f)),
        r(h, 1),
        &[r(c.p, 1), r(c.q, 1), r(-h, 1)],
        &[
            L10n::same(line),
            l5!(
                "f″(x) = 0 gives x = {a}, and f″ changes sign there: the graph goes from opening one way to opening the other",
                "f″(x) = 0 da x = {a}, y ahí f″ cambia de signo: la gráfica pasa de abrirse hacia un lado a abrirse hacia el otro",
                "f″(x) = 0 ekuazioak x = {a} ematen du, eta hor f″-ren zeinua aldatzen da: grafikoa alde batera irekita egotetik bestera irekita egotera pasatzen da",
                "f″(x) = 0 dona x = {a}, i allà f″ canvia de signe: la gràfica passa d’obrir-se cap a un costat a obrir-se cap a l’altre",
                "f″(x) = 0 dá x = {a}, e aí f″ cambia de signo: a gráfica pasa de abrirse cara a un lado a abrirse cara ao outro",
            ),
        ],
    )
}

/// A cubic whose inflection point (p + q)/2 is whole and not 0.
fn cubic_even<R: Rng + ?Sized>(rng: &mut R) -> Cubic {
    loop {
        let c = cubic(rng);
        if (c.p + c.q) % 2 == 0 && c.p + c.q != 0 {
            return c;
        }
    }
}

fn inflection_point<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let c = cubic_even(rng);
    let h = (c.p + c.q) / 2;
    let f = &c.f;
    let ans = pt(h, ev(f, h));
    let (line, a, val) = (second_line(f), int(h), value("f", f, h));
    text_q(
        rng,
        l5!(
            "Which is the inflection point of f?",
            "¿Cuál es el punto de inflexión de f?",
            "Zein da f-ren inflexio-puntua?",
            "Quin és el punt d’inflexió de f?",
            "Cal é o punto de inflexión de f?",
        ),
        format!("f(x) = {}", ptext(f)),
        &ans,
        vec![
            pt(c.p, ev(f, c.p)),
            pt(h, 0),
            pt(h, ev(&c.d, h)),
            pt(c.q, ev(f, c.q)),
        ],
        &[
            L10n::same(line),
            l5!(
                "f″(x) = 0 gives x = {a}. Its y comes from f, not from the derivatives: {val}. The point is {ans}",
                "f″(x) = 0 da x = {a}. Su y sale de f, no de las derivadas: {val}. El punto es {ans}",
                "f″(x) = 0 ekuazioak x = {a} ematen du. y koordenatua f-rekin kalkulatzen da, ez deribatuekin: {val}. Puntua {ans} da",
                "f″(x) = 0 dona x = {a}. La seva y surt de f, no de les derivades: {val}. El punt és {ans}",
                "f″(x) = 0 dá x = {a}. O seu y sae de f, non das derivadas: {val}. O punto é {ans}",
            ),
        ],
    )
}

fn curvature_interval<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let (f, zeros, up, ans, wrong) = if t < 2 {
        let (f, s, h) = inflected(rng);
        let up = rng.gen_bool(0.5);
        let right = up == (s > 0);
        let wrong = vec![side(!right, h), side(right, -h), side(!right, -h)];
        (f, vec![h], up, side(right, h), wrong)
    } else {
        // x⁴ − 2(p + q)x³ + 6pq·x²: f″ = 12(x − p)(x − q).
        let p = rng.gen_range(-3..=1);
        let q = p + rng.gen_range(1..=3);
        let s = if rng.gen_bool(0.5) { 1 } else { -1 };
        let f = vec![
            rng.gen_range(-5..=5),
            nz(rng, 1, 5),
            6 * s * p * q,
            -2 * s * (p + q),
            s,
        ];
        (f, vec![p, q], s < 0, between(p, q), wrong_between(p, q))
    };
    let prompt = if up {
        l5!(
            "Which is the largest interval where the graph opens upwards (∪)?",
            "¿Cuál es el mayor intervalo en el que la gráfica se abre hacia arriba (∪)?",
            "Zein da grafikoa gorantz (∪) irekitzen den tarterik handiena?",
            "Quin és l’interval més gran on la gràfica s’obre cap amunt (∪)?",
            "Cal é o maior intervalo no que a gráfica se abre cara arriba (∪)?",
        )
    } else {
        l5!(
            "Which is the largest interval where the graph opens downwards (∩)?",
            "¿Cuál es el mayor intervalo en el que la gráfica se abre hacia abajo (∩)?",
            "Zein da grafikoa beherantz (∩) irekitzen den tarterik handiena?",
            "Quin és l’interval més gran on la gràfica s’obre cap avall (∩)?",
            "Cal é o maior intervalo no que a gráfica se abre cara abaixo (∩)?",
        )
    };
    let study = sign_study("f″", &der(&der(&f)), &zeros, up, &ans);
    text_q(
        rng,
        prompt,
        format!("f(x) = {}", ptext(&f)),
        &ans,
        wrong,
        &[curvature_rule(), study],
    )
}

/// f″ = (x − a)²(x − b): only b is an inflection point.
fn inflection_square<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b) = two(rng, 6);
    let (sq, single) = (format!("{}^2", lf(1, -a)), lf(1, -b));
    let (at, bt) = (int(a), int(b));
    let sq_first = rng.gen_bool(0.5);
    let body = if sq_first {
        format!("{sq}{single}")
    } else {
        format!("{single}{sq}")
    };
    num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "This is the second derivative of f. At which x does f have an inflection point?",
            "Esta es la segunda derivada de f. ¿En qué x tiene f un punto de inflexión?",
            "Hau f-ren bigarren deribatua da. Zein x baliotan du f-k inflexio-puntu bat?",
            "Aquesta és la segona derivada de f. En quina x té f un punt d’inflexió?",
            "Esta é a segunda derivada de f. En que x ten f un punto de inflexión?",
        ),
        format!("f″(x) = {body} → x = ?"),
        r(b, 1),
        &[r(a, 1), r(-b, 1), r(-a, 1)],
        &[
            l5!(
                "f″(x) = 0 at x = {at} and at x = {bt}, but an inflection point also needs f″ to change sign",
                "f″(x) = 0 en x = {at} y en x = {bt}, pero para que haya punto de inflexión f″ también tiene que cambiar de signo",
                "f″(x) = 0 da x = {at} eta x = {bt} direnean, baina inflexio-puntua egoteko f″-ren zeinuak ere aldatu egin behar du",
                "f″(x) = 0 en x = {at} i en x = {bt}, però perquè hi hagi punt d’inflexió f″ també ha de canviar de signe",
                "f″(x) = 0 en x = {at} e en x = {bt}, pero para que haxa punto de inflexión f″ tamén ten que cambiar de signo",
            ),
            l5!(
                "The square {sq} is never negative, so nothing changes at x = {at}. The sign changes with {single}: x = {bt}",
                "El cuadrado {sq} nunca es negativo, así que en x = {at} no cambia nada. El signo cambia con {single}: x = {bt}",
                "{sq} karratua ez da inoiz negatiboa; beraz, x = {at} puntuan ez da ezer aldatzen. Zeinua {single} faktorearekin aldatzen da: x = {bt}",
                "El quadrat {sq} mai no és negatiu, així que en x = {at} no canvia res. El signe canvia amb {single}: x = {bt}",
                "O cadrado {sq} nunca é negativo, así que en x = {at} non cambia nada. O signo cambia con {single}: x = {bt}",
            ),
        ],
    )
}

pub(super) fn curvature_inflection<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..4)) {
        (0, 0) => opening(rng, true),
        (0, 1) => opening(rng, false),
        (0, _) => inflection_x(rng, choice),
        (1, 0) => opening(rng, false),
        (1, 1) => inflection_point(rng),
        (1, 2) => inflection_x(rng, choice),
        (1, _) => curvature_interval(rng, 1),
        (_, 0) => inflection_point(rng),
        (_, 1) => curvature_interval(rng, 2),
        _ => inflection_square(rng, choice),
    }
}

// ------------------------------------------------------------------ complete_graph

/// Steps to recognise the graph of f.
fn study(c: &Curve) -> Vec<L10n> {
    let f = c.rat();
    match c {
        Curve::Hyp { .. } => vec![
            l5!(
                "Study the function: zero of the denominator, behaviour far away and sign near the vertical asymptote",
                "Se estudia la función: el cero del denominador, qué hace lejos y el signo cerca de la asíntota vertical",
                "Aztertu funtzioa: izendatzailearen zeroa, zer egiten duen urrutian eta zeinua asintota bertikaletik hurbil",
                "S’estudia la funció: el zero del denominador, què fa lluny i el signe a prop de l’asímptota vertical",
                "Estúdase a función: o cero do denominador, que fai lonxe e o signo preto da asíntota vertical",
            ),
            has_features(&f),
        ],
        _ => {
            let d = text_of(&f.num.deriv());
            vec![
                l5!(
                    "Study the function: f′(x) = {d} is 0 at the points where it changes direction",
                    "Se estudia la función: f′(x) = {d} vale 0 en los puntos donde cambia de sentido",
                    "Aztertu funtzioa: f′(x) = {d} adierazpena 0 da noranzkoa aldatzen den puntuetan",
                    "S’estudia la funció: f′(x) = {d} val 0 als punts on canvia de sentit",
                    "Estúdase a función: f′(x) = {d} vale 0 nos puntos onde cambia de sentido",
                ),
                has_features(&f),
            ]
        }
    }
}

fn pick_graph<R: Rng + ?Sized>(rng: &mut R, c: Curve) -> Question {
    let mut all = c.variants().to_vec();
    all.push(c);
    all.shuffle(rng);
    let k = all.iter().position(|x| *x == c).expect("the right graph");
    let graphs = all.iter().map(Curve::graph).collect();
    let mut steps = study(&c);
    let g = ["A", "B", "C", "D"][k];
    steps.push(l5!(
        "It is graph {g}",
        "Es la gráfica {g}",
        "{g} grafikoa da",
        "És la gràfica {g}",
        "É a gráfica {g}",
    ));
    keys_q(
        l5!(
            "Which graph is the one of this function?",
            "¿Cuál es la gráfica de esta función?",
            "Zein da funtzio honen grafikoa?",
            "Quina és la gràfica d’aquesta funció?",
            "Cal é a gráfica desta función?",
        ),
        format!("f(x) = {}", c.text()),
        keys(&GRAPHS),
        GRAPHS[k],
        &steps,
    )
    .with_figure(Figure::Graphs { graphs })
}

fn pick_function<R: Rng + ?Sized>(rng: &mut R, c: Curve) -> Question {
    let x = features(&c.rat()).expect("features");
    let f = c.text();
    let read = L10n::new(
        format!("Read the drawing: {}", x.en),
        format!("Se lee en el dibujo: {}", x.es),
        format!("Marrazkian hau irakurtzen da: {}", x.eu),
        format!("Al dibuix s’hi llegeix: {}", x.ca),
        format!("No debuxo lese: {}", x.gl),
    );
    let end = match c {
        Curve::Hyp { .. } => check_side(&c),
        Curve::Par { a, h, k } => {
            let sq = if a < 0 { "−" } else { "" };
            let form = format!(
                "{sq}{}^2 {} {}",
                lf(1, -h),
                if k < 0 { "−" } else { "+" },
                k.abs()
            );
            l5!(
                "With that vertex, f(x) = {form} = {f}",
                "Con ese vértice, f(x) = {form} = {f}",
                "Erpin horrekin, f(x) = {form} = {f}",
                "Amb aquest vèrtex, f(x) = {form} = {f}",
                "Con ese vértice, f(x) = {form} = {f}",
            )
        }
        Curve::Cub { h, .. } => {
            let d = text_of(&c.rat().num.deriv());
            let (a, b) = (int(h - 1), int(h + 1));
            l5!(
                "So f′ must be 0 at x = {a} and x = {b}, and the heights must match too: f(x) = {f}, with f′(x) = {d}",
                "Por tanto f′ vale 0 en x = {a} y x = {b}, y también tienen que coincidir las alturas: f(x) = {f}, con f′(x) = {d}",
                "Beraz, f′ = 0 da x = {a} eta x = {b} direnean, eta altuerek ere bat etorri behar dute: f(x) = {f}, eta f′(x) = {d}",
                "Per tant f′ val 0 en x = {a} i x = {b}, i també han de coincidir les altures: f(x) = {f}, amb f′(x) = {d}",
                "Polo tanto f′ vale 0 en x = {a} e x = {b}, e tamén teñen que coincidir as alturas: f(x) = {f}, con f′(x) = {d}",
            )
        }
    };
    text_q(
        rng,
        l5!(
            "Which function has this graph?",
            "¿Qué función tiene esta gráfica?",
            "Zein funtziok du grafiko hau?",
            "Quina funció té aquesta gràfica?",
            "Que función ten esta gráfica?",
        ),
        "f(x) = ?".to_string(),
        &f,
        c.variants().iter().map(Curve::text).collect(),
        &[read, end],
    )
    .with_figure(c.graph())
}

/// Statements about the graph, true and false, with its own numbers and their opposites.
fn statements(c: &Curve) -> Vec<String> {
    let at = |kind: &str, v: i64| format!("{kind}:{}", int(v));
    match *c {
        Curve::Par { h, k, .. } => {
            let mut v = vec![];
            for x in [h, -h] {
                v.extend([at("max", x), at("min", x)]);
                for kind in ["grows", "falls"] {
                    v.extend([
                        format!("{kind}:{}", side(true, x)),
                        format!("{kind}:{}", side(false, x)),
                    ]);
                }
            }
            v.push(at("cuts_y", k));
            v
        }
        Curve::Cub { h, .. } => {
            let mut v = vec![];
            for x in [h, -h] {
                v.extend([
                    at("max", x - 1),
                    at("min", x - 1),
                    at("max", x + 1),
                    at("min", x + 1),
                    at("inflection", x),
                    format!("grows:{}", between(x - 1, x + 1)),
                    format!("falls:{}", between(x - 1, x + 1)),
                    format!("up:{}", side(true, x)),
                    format!("up:{}", side(false, x)),
                    format!("down:{}", side(true, x)),
                    format!("down:{}", side(false, x)),
                ]);
            }
            v
        }
        Curve::Hyp { m, n, c, .. } => {
            let mut v = vec![at("vertical", c), at("vertical", -c), at("vertical", n)];
            if m == 0 {
                v.extend([
                    at("horizontal", n),
                    at("horizontal", -n),
                    at("horizontal", c),
                ]);
            } else {
                v.extend([at("horizontal", n), at("horizontal", 0)]);
            }
            // Cuts at whole numbers, the axes also mixed up.
            for x in -W..=W {
                v.extend([at("cuts_x", x), at("cuts_y", x)]);
            }
            v
        }
    }
}

fn statement_q<R: Rng + ?Sized>(rng: &mut R, c: Curve, drawn: bool) -> Question {
    let f = c.rat();
    let mut all = statements(&c);
    all.sort();
    all.dedup();
    all.shuffle(rng);
    let (yes, mut no): (Vec<String>, Vec<String>) =
        all.into_iter().partition(|s| holds(s, &f) == Some(true));
    // (With the opposite number an interval may be true but only a part of the real one.)
    let yes: Vec<String> = yes.into_iter().filter(|s| c.is_whole(s)).collect();
    let ans = yes[0].clone();
    // Different kinds of false statements first.
    let kind = |s: &String| s.split(':').next().unwrap_or("").to_string();
    let mut seen = vec![];
    // (Cached: the key depends on what came before, so it is worked out once for each.)
    no.sort_by_cached_key(|s| {
        let k = kind(s);
        let again = seen.contains(&k);
        seen.push(k);
        again
    });
    no.truncate(3);
    let true_one = statement(&ans).expect("a label");
    let mut steps = if drawn { vec![] } else { study(&c) };
    if drawn {
        let x = features(&f).expect("features");
        steps.push(L10n::new(
            format!("Read the drawing: {}", x.en),
            format!("Se lee en el dibujo: {}", x.es),
            format!("Marrazkian hau irakurtzen da: {}", x.eu),
            format!("Al dibuix s’hi llegeix: {}", x.ca),
            format!("No debuxo lese: {}", x.gl),
        ));
    }
    steps.push(L10n::new(
        format!("True: “{}”", true_one.en),
        format!("Verdadera: «{}»", true_one.es),
        format!("Egia: «{}»", true_one.eu),
        format!("Certa: «{}»", true_one.ca),
        format!("Verdadeira: «{}»", true_one.gl),
    ));
    let prompt = if drawn {
        l5!(
            "Which statement about the function drawn is true?",
            "¿Qué afirmación sobre la función dibujada es verdadera?",
            "Marraztutako funtzioari buruzko zein baieztapen da egia?",
            "Quina afirmació sobre la funció dibuixada és certa?",
            "Que afirmación sobre a función debuxada é verdadeira?",
        )
    } else {
        l5!(
            "Which statement about f is true?",
            "¿Qué afirmación sobre f es verdadera?",
            "f funtzioari buruzko zein baieztapen da egia?",
            "Quina afirmació sobre f és certa?",
            "Que afirmación sobre f é verdadeira?",
        )
    };
    let e = if drawn {
        "y = f(x)".to_string()
    } else {
        format!("f(x) = {}", c.text())
    };
    let q = text_q(rng, prompt, e, &ans, no, &steps);
    if drawn {
        q.with_figure(c.graph())
    } else {
        q
    }
}

pub(super) fn complete_graph<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    // Parabolas and hyperbolas first, then cubics, then oblique asymptotes too.
    let kind = match t {
        0 => *[0, 0, 2].choose(rng).unwrap(),
        1 => *[1, 2].choose(rng).unwrap(),
        _ => *[1, 3, 3].choose(rng).unwrap(),
    };
    let c = Curve::random(rng, kind);
    match rng.gen_range(0..4) {
        0 => pick_graph(rng, c),
        1 => pick_function(rng, c),
        2 => statement_q(rng, c, true),
        _ => statement_q(rng, c, false),
    }
}

// ------------------------------------------------------------------ area_between_curves

/// Two graphs that meet at whole numbers: f − g = k·∏(x − cut).
struct Pair {
    f: Vec<i64>,
    g: Vec<i64>,
    cuts: Vec<i64>,
}

impl Pair {
    fn expression(&self) -> String {
        format!("y = {}, y = {}", ptext(&self.f), ptext(&self.g))
    }

    /// f − g, or g − f when g is the upper one in the first piece.
    fn height(&self) -> Vec<i64> {
        let h = add(&self.f, &neg(&self.g));
        let mid = (self.cuts[0] + self.cuts[1]) as f64 / 2.0;
        if evf(&h, mid) > 0.0 {
            h
        } else {
            neg(&h)
        }
    }

    fn axis(&self) -> bool {
        self.g.iter().all(|c| *c == 0)
    }

    /// The areas between each two cuts.
    fn pieces(&self) -> Vec<Ratio> {
        let prim = self.prim();
        let at = |x: i64| prim.at_int(x).expect("small numbers");
        self.cuts
            .windows(2)
            .map(|w| {
                let v = eval::sub(at(w[1]), at(w[0])).expect("small numbers");
                if v.num < 0 {
                    eval::neg(v)
                } else {
                    v
                }
            })
            .collect()
    }

    fn prim(&self) -> Poly {
        let h = Poly::from_ints(&self.height());
        h.antideriv().expect("small numbers")
    }

    fn figure(&self, ans: Option<Ratio>) -> Figure {
        let areas: Vec<GraphArea> = self
            .cuts
            .windows(2)
            .map(|w| super::world15::between_area(&self.f, &self.g, w[0] as f64, w[1] as f64))
            .collect();
        let g = (!self.axis()).then_some(&self.g[..]);
        super::world15::area_graph(&self.f, g, areas, ans)
    }
}

/// kind 0: a parabola and the axis; 1: a parabola and a line; 2: two parabolas; 3: a cubic and the
/// axis (two parts, one above and one below).
fn pair<R: Rng + ?Sized>(rng: &mut R, kind: usize) -> Pair {
    let r0 = rng.gen_range(-3..=1);
    let s0 = r0 + rng.gen_range(2..=4);
    let k = if rng.gen_bool(0.5) { 1 } else { -1 };
    let two = mul(&[-r0, 1], &[-s0, 1]);
    let scaled = |k: i64, p: &[i64]| p.iter().map(|c| c * k).collect::<Vec<i64>>();
    match kind {
        0 => Pair {
            f: scaled(k, &two),
            g: vec![0],
            cuts: vec![r0, s0],
        },
        1 => {
            // x² (or −x² + c) and a line, simple on paper.
            let g = vec![rng.gen_range(-3..=4), nz(rng, 1, 3)];
            let f = add(&scaled(k, &two), &g);
            Pair {
                f,
                g,
                cuts: vec![r0, s0],
            }
        }
        2 => {
            // f = x² + …, g = −x² + …: their difference is 2(x − r)(x − s).
            let (b, c) = (rng.gen_range(-2..=2), rng.gen_range(-3..=3));
            let g = vec![c, b, -1];
            let f = add(&scaled(2, &two), &g);
            Pair {
                f,
                g,
                cuts: vec![r0, s0],
            }
        }
        _ => {
            let (p, q) = (rng.gen_range(1..=2), rng.gen_range(1..=2));
            let f = scaled(k, &mul(&[0, 1], &mul(&[p, 1], &[-q, 1])));
            Pair {
                f,
                g: vec![0],
                cuts: vec![-p, 0, q],
            }
        }
    }
}

fn crossing_step(p: &Pair) -> L10n {
    let (f, g) = (ptext(&p.f), ptext(&p.g));
    let v: Vec<String> = p.cuts.iter().map(|c| format!("x = {}", int(*c))).collect();
    let v = v.join(", ");
    l5!(
        "First, where they meet: {f} = {g} gives {v}",
        "Primero, dónde se cortan: {f} = {g} da {v}",
        "Lehenik, non ebakitzen diren: {f} = {g} berdinketak {v} ematen du",
        "Primer, on es tallen: {f} = {g} dona {v}",
        "Primeiro, onde se cortan: {f} = {g} dá {v}",
    )
}

/// "Between them y = … is above, so integrate the top one minus the bottom one".
fn above_step(p: &Pair) -> L10n {
    let h = p.height();
    let f_top = h == add(&p.f, &neg(&p.g));
    let (top, low) = if f_top { (&p.f, &p.g) } else { (&p.g, &p.f) };
    let (top, low, h) = (ptext(top), ptext(low), ptext(&h));
    l5!(
        "Between those points y = {top} is above and y = {low} below. Top minus bottom: {h}",
        "Entre esos puntos, y = {top} está arriba e y = {low} abajo. Arriba menos abajo: {h}",
        "Puntu horien artean, y = {top} goian dago eta y = {low} behean. Goikoa ken behekoa: {h}",
        "Entre aquests punts, y = {top} és a dalt i y = {low} a baix. Dalt menys baix: {h}",
        "Entre eses puntos, y = {top} está arriba e y = {low} abaixo. Arriba menos abaixo: {h}",
    )
}

fn region<R: Rng + ?Sized>(rng: &mut R, p: Pair) -> Question {
    let (a, b) = (p.cuts[0], p.cuts[1]);
    let span = |a: i64, b: i64| format!("{} ≤ x ≤ {}", int(a), int(b));
    let mut wrong = vec![];
    if a != -b {
        wrong.push(span(-b, -a));
    }
    wrong.extend([
        span(0.min(a), 0.max(b) + 1),
        span(a, b + 1),
        span(a - 1, b),
        span(a + 1, b),
    ]);
    let ans = span(a, b);
    let steps = [
        crossing_step(&p),
        l5!(
            "The region goes from the first crossing to the last one: {ans}",
            "La región va del primer corte al último: {ans}",
            "Eremua lehen ebaki-puntutik azkenekora doa: {ans}",
            "La regió va del primer tall a l’últim: {ans}",
            "A rexión vai do primeiro corte ao último: {ans}",
        ),
    ];
    text_q(
        rng,
        l5!(
            "Between which values of x do the two graphs enclose a region?",
            "¿Entre qué valores de x encierran las dos gráficas una región?",
            "x-ren zein balioren artean ixten dute eremu bat bi grafikoek?",
            "Entre quins valors de x tanquen una regió les dues gràfiques?",
            "Entre que valores de x encerran as dúas gráficas unha rexión?",
        ),
        p.expression(),
        &ans,
        wrong,
        &steps,
    )
}

fn which_integral<R: Rng + ?Sized>(rng: &mut R, p: Pair) -> Question {
    let (a, b) = (r(p.cuts[0], 1), r(p.cuts[1], 1));
    let h = p.height();
    let text = |a: Ratio, b: Ratio, h: &[i64]| {
        integral_text(a, b, &Poly::from_ints(h)).expect("whole coefficients")
    };
    let ans = text(a, b, &h);
    let mut wrong = vec![text(a, b, &neg(&h))];
    let sum = add(&p.f, &p.g);
    if !p.axis() && sum != h && sum != neg(&h) && sum.iter().any(|c| *c != 0) {
        wrong.push(text(a, b, &sum));
    }
    if a.num != -b.num {
        wrong.push(text(eval::neg(b), eval::neg(a), &h));
    }
    wrong.push(text(r(0, 1), r(p.cuts[1].max(1) + 1, 1), &h));
    wrong.push(text(a, r(p.cuts[1] + 1, 1), &h));
    let fig = p.figure(None);
    let steps = [
        crossing_step(&p),
        above_step(&p),
        L10n::same(format!("A = {ans}")),
    ];
    text_q(
        rng,
        l5!(
            "Which integral gives the area of the shaded region?",
            "¿Qué integral da el área de la región sombreada?",
            "Zein integralek ematen du eremu itzaleztatuaren azalera?",
            "Quina integral dona l’àrea de la regió ombrejada?",
            "Que integral dá a área da rexión sombreada?",
        ),
        p.expression(),
        &ans,
        wrong,
        &steps,
    )
    .with_figure(fig)
}

fn area_prompt(axis: bool) -> L10n {
    if axis {
        l5!(
            "Work out the area enclosed by the curve and the x-axis (y = 0)",
            "Calcula el área encerrada entre la curva y el eje x (y = 0)",
            "Kalkulatu kurbak eta x ardatzak (y = 0) mugatzen duten azalera",
            "Calcula l’àrea tancada entre la corba i l’eix x (y = 0)",
            "Calcula a área pechada entre a curva e o eixe x (y = 0)",
        )
    } else {
        l5!(
            "Work out the area enclosed by the two graphs",
            "Calcula el área encerrada entre las dos gráficas",
            "Kalkulatu bi grafikoek mugatzen duten azalera",
            "Calcula l’àrea tancada entre les dues gràfiques",
            "Calcula a área pechada entre as dúas gráficas",
        )
    }
}

/// x^3/3 − 2x, from the exact antiderivative.
fn prim_text(p: &Poly) -> String {
    let mut s = String::new();
    for k in (1..=p.degree()).rev() {
        let c = p.coef(k);
        if c.num == 0 {
            continue;
        }
        let x = if k == 1 {
            "x".to_string()
        } else {
            format!("x^{k}")
        };
        let top = if c.num.abs() == 1 {
            x
        } else {
            format!("{}{x}", c.num.abs())
        };
        let body = if c.den == 1 {
            top
        } else {
            format!("{top}/{}", c.den)
        };
        s.push_str(match (s.is_empty(), c.num < 0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        });
        s.push_str(&body);
    }
    s
}

fn area<R: Rng + ?Sized>(rng: &mut R, p: Pair, choice: bool) -> Question {
    let parts = p.pieces();
    let ans = parts.iter().fold(eval::int(0), |a, v| {
        eval::add(a, *v).expect("small numbers")
    });
    let prim = p.prim();
    let (first, last) = (p.cuts[0], p.cuts[p.cuts.len() - 1]);
    let val = |x: i64| prim.at_int(x).expect("small numbers");
    let mut steps = vec![crossing_step(&p)];
    let fx = prim_text(&prim);
    if parts.len() == 1 {
        steps.push(above_step(&p));
        let (fb, fa) = (val(last), val(first));
        steps.push(L10n::same(format!(
            "F(x) = {fx}; A = F({}) − F({}) = {} − {} = {}",
            int(last),
            int(first),
            rs(fb),
            super::world9::par_r(fa),
            rs(ans)
        )));
    } else {
        steps.push(l5!(
            "One part is above the axis and the other below, so work out each integral on its own and count both as positive",
            "Una parte está por encima del eje y la otra por debajo, así que se calcula cada integral por separado y las dos cuentan como positivas",
            "Zati bat ardatzaren gainetik dago eta bestea azpitik; beraz, kalkulatu integral bakoitza bereiz eta zenbatu biak positibo gisa",
            "Una part és per sobre de l’eix i l’altra per sota, així que es calcula cada integral per separat i totes dues compten com a positives",
            "Unha parte está por riba do eixe e a outra por debaixo, así que se calcula cada integral por separado e as dúas contan como positivas",
        ));
        let sum: Vec<String> = parts.iter().map(|v| rs(*v)).collect();
        steps.push(L10n::same(format!("A = {} = {}", sum.join(" + "), rs(ans))));
    }
    // Typical mistakes: only one graph, the parts cancelling out, no division.
    let alone = |f: &[i64]| {
        let q = Poly::from_ints(f).antideriv().expect("small numbers");
        let at = |x: i64| q.at_int(x).expect("small numbers");
        eval::sub(at(last), at(first)).expect("small numbers")
    };
    let mut slips = vec![eval::neg(ans)];
    if parts.len() > 1 {
        slips.extend([alone(&p.f), parts[0]]);
    } else if !p.axis() {
        slips.extend([alone(&p.f), alone(&p.g)]);
    }
    let fig = p.figure(Some(ans));
    num_q(
        rng,
        choice,
        Input::Fraction,
        area_prompt(p.axis()),
        format!("{} → A = ?", p.expression()),
        ans,
        &slips,
        &steps,
    )
    .with_figure(fig)
}

pub(super) fn area_between_curves<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    let k = match (tier(i, n), rng.gen_range(0..3)) {
        (0, 0) => {
            let p = pair(rng, 0);
            return area(rng, p, choice);
        }
        (0, 1) => {
            let kind = rng.gen_range(0..=1);
            let p = pair(rng, kind);
            return region(rng, p);
        }
        (0, _) => {
            let p = pair(rng, 0);
            return which_integral(rng, p);
        }
        (1, 0) => {
            let kind = rng.gen_range(1..=2);
            let p = pair(rng, kind);
            return which_integral(rng, p);
        }
        (1, _) => 1,
        (_, 0) => 1,
        (_, 1) => 2,
        _ => 3,
    };
    let p = pair(rng, k);
    area(rng, p, choice)
}

// ------------------------------------------------------------------ lesson figures

/// The asymptotes lesson: (2x + 1)/(x − 1).
pub(crate) fn lesson_asymptotes() -> Figure {
    Curve::Hyp {
        m: 0,
        n: 2,
        c: 1,
        r: 3,
    }
    .graph()
}

/// The complete graph lesson: x³ − 3x² + 4 has its maximum at (0, 4) and its minimum at (2, 0).
pub(crate) fn lesson_complete() -> Figure {
    Curve::Cub { s: 1, h: 1, v: 2 }.graph()
}

/// The growth and the curvature lessons: the same curve, with its points named.
pub(crate) fn lesson_growth() -> Figure {
    let f = [1, -9, -3, 1];
    let dot = |x: i64| GraphPoint {
        x: x as f64,
        y: ev(&f, x) as f64,
        label: Some(pt(x, ev(&f, x))),
    };
    poly_graph(&f, &[-1, 3], vec![dot(-1), dot(3)])
}

pub(crate) fn lesson_curvature() -> Figure {
    let f = [3, 0, -3, 1];
    let dot = GraphPoint {
        x: 1.0,
        y: ev(&f, 1) as f64,
        label: Some(pt(1, ev(&f, 1))),
    };
    poly_graph(&f, &[0, 2], vec![dot])
}

/// The area lesson: y = x² and y = x + 2 from −1 to 2.
pub(crate) fn lesson_area() -> Figure {
    let p = Pair {
        f: vec![0, 0, 1],
        g: vec![2, 1],
        cuts: vec![-1, 2],
    };
    p.figure(None)
}
