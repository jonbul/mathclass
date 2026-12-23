//! Interactive variants (cycle 21) of existing skills: the same maths, answered by matching
//! items (`match`), sorting them (`order`) or placing a value on a number line
//! (`number_line`). See `crate::interactive` for the encoding and the checker, and docs/API.md
//! "Interactive questions" for the contract.
//!
//! Mix (see [`slot`]): in an eligible skill, positions 2, 6, 10, … are always interactive and
//! positions 0, 4, 8, … are interactive 1 time in 4; odd positions never are. So two
//! interactive questions are never next to each other and a 10-question session has 2–5.

use super::{frac, frac_reduced, gcd, int, join, par, tier, tr, Input, Kind, Question, MINUS};
use crate::interactive::{Interactive, MatchData, NumberLineData, OrderData};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// Whether question `i` of an eligible skill is interactive (consumes randomness only at
/// positions 0, 4, 8, …).
pub(super) fn slot<R: Rng + ?Sized>(rng: &mut R, i: usize) -> bool {
    match i % 4 {
        2 => true,
        0 => rng.gen_ratio(1, 4),
        _ => false,
    }
}

fn build(
    data: Interactive,
    prompt: L10n,
    expression: String,
    answer: String,
    expl: L10n,
) -> Question {
    let (kind, input) = match &data {
        Interactive::Match(_) => (Kind::Match, Input::Match),
        Interactive::Order(_) => (Kind::Order, Input::Order),
        Interactive::NumberLine(_) => (Kind::NumberLine, Input::NumberLine),
    };
    Question {
        kind,
        prompt,
        expression,
        choices: Some(data.encode()),
        answer,
        explanation: Some(expl),
        input,
        lowest_terms: false,
        figure: None,
        tolerance: None,
    }
}

fn indices(v: &[usize]) -> String {
    v.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

// ------------------------------------------------------------------ builders

/// A match question from `(left, right, explanation line)` triples (distinct right values: the
/// caller's job). Left order random; right shuffled, never in partner order.
fn match_q<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    expression: String,
    lead: L10n,
    mut pairs: Vec<(String, String, String)>,
) -> Question {
    pairs.shuffle(rng);
    let n = pairs.len();
    // perm[j] = the left index whose partner is shown at right position j.
    let mut perm: Vec<usize> = (0..n).collect();
    while perm.iter().enumerate().all(|(j, p)| j == *p) {
        perm.shuffle(rng);
    }
    let right: Vec<String> = perm.iter().map(|&p| pairs[p].1.clone()).collect();
    let answer: Vec<usize> = (0..n)
        .map(|i| perm.iter().position(|&p| p == i).unwrap_or(0))
        .collect();
    let lines: Vec<String> = pairs.iter().map(|p| p.2.clone()).collect();
    let expl = join(&lead, " ", &L10n::same(lines.join("; ")));
    build(
        Interactive::Match(MatchData {
            left: pairs.iter().map(|p| p.0.clone()).collect(),
            right,
        }),
        prompt,
        expression,
        indices(&answer),
        expl,
    )
}

fn order_prompt(desc: bool) -> L10n {
    if desc {
        tr(
            "Order from largest to smallest",
            "Ordena de mayor a menor",
            "Ordenatu handienetik txikienera",
            "Ordena de més gran a més petit",
            "Ordena de maior a menor",
        )
    } else {
        tr(
            "Order from smallest to largest",
            "Ordena de menor a mayor",
            "Ordenatu txikienetik handienera",
            "Ordena de més petit a més gran",
            "Ordena de menor a maior",
        )
    }
}

/// An order question: `items` = (text, value, optional note such as `2^5 = 32`), values
/// distinct (the caller's job). Shuffled, never already sorted either way.
fn order_q<R: Rng + ?Sized>(
    rng: &mut R,
    desc: bool,
    lead: Option<L10n>,
    mut items: Vec<(String, f64, Option<String>)>,
) -> Question {
    let sorted_by = |v: &[(String, f64, Option<String>)], d: bool| {
        v.windows(2)
            .all(|w| if d { w[0].1 > w[1].1 } else { w[0].1 < w[1].1 })
    };
    items.shuffle(rng);
    while sorted_by(&items, false) || sorted_by(&items, true) {
        items.shuffle(rng);
    }
    let mut idx: Vec<usize> = (0..items.len()).collect();
    idx.sort_by(|a, b| items[*a].1.total_cmp(&items[*b].1));
    if desc {
        idx.reverse();
    }
    let chain = idx
        .iter()
        .map(|&i| items[i].0.clone())
        .collect::<Vec<_>>()
        .join(if desc { " > " } else { " < " });
    let notes: Vec<String> = idx.iter().filter_map(|&i| items[i].2.clone()).collect();
    let body = if notes.is_empty() {
        chain
    } else {
        format!("{} → {chain}", notes.join("; "))
    };
    let lead = lead.unwrap_or_else(|| {
        if desc {
            tr(
                "From largest to smallest:",
                "De mayor a menor:",
                "Handienetik txikienera:",
                "De més gran a més petit:",
                "De maior a menor:",
            )
        } else {
            tr(
                "From smallest to largest:",
                "De menor a mayor:",
                "Txikienetik handienera:",
                "De més petit a més gran:",
                "De menor a maior:",
            )
        }
    });
    let expl = join(&lead, " ", &L10n::same(body));
    build(
        Interactive::Order(OrderData {
            items: items.iter().map(|it| it.0.clone()).collect(),
            direction: if desc { "desc" } else { "asc" }.into(),
        }),
        order_prompt(desc),
        String::new(),
        indices(&idx),
        expl,
    )
}

/// How number-line values are written.
#[derive(Clone, Copy)]
enum Style {
    Int,
    Frac,
    Dec,
}

/// A number line: tick k = (m + k·s)/d, `ticks` ticks.
#[derive(Clone, Copy)]
struct Line {
    m: i64,
    s: i64,
    d: i64,
    ticks: i64,
    style: Style,
}

impl Line {
    fn value(&self, k: i64) -> String {
        self.text(self.m + k * self.s)
    }

    /// v/d written in the line's style (ASCII minus).
    fn text(&self, v: i64) -> String {
        match self.style {
            Style::Int => (v / self.d).to_string(),
            Style::Frac => frac_reduced(v, self.d),
            Style::Dec => super::decimal_str(v, self.d).unwrap_or_else(|| frac_reduced(v, self.d)),
        }
    }
}

/// A number-line question: the target is tick `target`; `labels` = ticks to print (min and max
/// are always added, the target never printed).
fn number_line_q(
    prompt: L10n,
    expression: String,
    line: Line,
    target: i64,
    labels: &[i64],
    expl: L10n,
) -> Question {
    let last = line.ticks - 1;
    let mut ks: Vec<i64> = vec![0, last];
    ks.extend(labels.iter().copied().filter(|k| (0..=last).contains(k)));
    ks.sort_unstable();
    ks.dedup();
    ks.retain(|k| *k != target);
    build(
        Interactive::NumberLine(NumberLineData {
            min: line.value(0),
            max: line.value(last),
            step: line.text(line.s),
            labels: ks.iter().map(|k| line.value(*k)).collect(),
        }),
        prompt,
        expression,
        line.value(target),
        expl,
    )
}

/// `count` distinct values drawn by `draw`, keyed by `key` (gives up drawing after many tries:
/// callers draw from pools far larger than `count`).
fn distinct<R: Rng + ?Sized, T: Clone, K: PartialEq>(
    rng: &mut R,
    count: usize,
    mut draw: impl FnMut(&mut R) -> T,
    key: impl Fn(&T) -> K,
) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    let mut tries = 0;
    while out.len() < count && tries < 10_000 {
        tries += 1;
        let c = draw(rng);
        if !out.iter().any(|o| key(o) == key(&c)) {
            out.push(c);
        }
    }
    out
}

/// "n steps" in every language (singular for 1).
fn steps(n: i64) -> L10n {
    if n == 1 {
        tr("1 step", "1 paso", "urrats 1", "1 pas", "1 paso")
    } else {
        tr(
            format!("{n} steps"),
            format!("{n} pasos"),
            format!("{n} urrats"),
            format!("{n} passos"),
            format!("{n} pasos"),
        )
    }
}

/// Catalan article before a number: "l’1", "l’11", else "el 7" (`cap` = capitalised).
fn ca_el(n: &str, cap: bool) -> String {
    let elided = n == "1" || n == "11";
    match (elided, cap) {
        (true, true) => format!("L’{n}"),
        (true, false) => format!("l’{n}"),
        (false, true) => format!("El {n}"),
        (false, false) => format!("el {n}"),
    }
}

fn size(t: usize, small: usize, big: usize) -> usize {
    if t == 0 {
        small
    } else {
        big
    }
}

// ------------------------------------------------------------------ number lines

fn place_prompt() -> L10n {
    tr(
        "Place the number on the number line",
        "Coloca el número en la recta numérica",
        "Kokatu zenbakia zuzen numerikoan",
        "Col·loca el nombre a la recta numèrica",
        "Coloca o número na recta numérica",
    )
}

/// count_to_20: count the stars, place the count on a 0–20 line.
pub(super) fn count_to_20<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (lo, hi) = [(2, 10), (6, 15), (11, 19)][tier(i, n)];
    let count: i64 = loop {
        let c = rng.gen_range(lo..=hi);
        if c % 5 != 0 {
            break c;
        }
    };
    let groups: Vec<String> = (0..count)
        .collect::<Vec<_>>()
        .chunks(5)
        .map(|c| "★".repeat(c.len()))
        .collect();
    let parts: Vec<String> = (0..count)
        .collect::<Vec<_>>()
        .chunks(5)
        .map(|c| c.len().to_string())
        .collect();
    let sum = format!("{} = {count}", parts.join(" + "));
    let counted = if parts.len() > 1 {
        tr(
            format!("Count in groups of 5: {sum}."),
            format!("Cuenta de 5 en 5: {sum}."),
            format!("Zenbatu 5eko taldetan: {sum}."),
            format!("Compta de 5 en 5: {sum}."),
            format!("Conta de 5 en 5: {sum}."),
        )
    } else {
        tr(
            format!("There are {count} stars."),
            format!("Hay {count} estrellas."),
            format!("{count} izar daude."),
            format!("Hi ha {count} estrelles."),
            format!("Hai {count} estrelas."),
        )
    };
    let st = steps(count);
    let ca_n = ca_el(&count.to_string(), true);
    let line = Line {
        m: 0,
        s: 1,
        d: 1,
        ticks: 21,
        style: Style::Int,
    };
    number_line_q(
        tr(
            "How many stars are there? Place the number on the number line",
            "¿Cuántas estrellas hay? Coloca el número en la recta numérica",
            "Zenbat izar daude? Kokatu zenbakia zuzen numerikoan",
            "Quantes estrelles hi ha? Col·loca el nombre a la recta numèrica",
            "Cantas estrelas hai? Coloca o número na recta numérica",
        ),
        groups.join(" "),
        line,
        count,
        &[5, 10, 15],
        tr(
            format!("{} {count} is {} from 0.", counted.en, st.en),
            format!("{} El {count} está a {} del 0.", counted.es, st.es),
            format!(
                "{} {count} zenbakia 0tik {count} urratsera dago.",
                counted.eu
            ),
            format!("{} {ca_n} és a {} del 0.", counted.ca, st.ca),
            format!("{} O {count} está a {} do 0.", counted.gl, st.gl),
        ),
    )
}

/// before_after: the number before / after, placed on a 20-tick window.
pub(super) fn before_after<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let max = [20, 50, 100][tier(i, n)];
    let after = rng.gen_bool(0.5);
    let (x, target) = loop {
        let x: i64 = rng.gen_range(1..max);
        let target = if after { x + 1 } else { x - 1 };
        if target % 5 != 0 && target >= 0 {
            break (x, target);
        }
    };
    // A window of 20 steps starting at a multiple of 10 that contains the target.
    let start = ((target - 5).max(0) / 10 * 10).min((max - 20).max(0));
    let line = Line {
        m: start,
        s: 1,
        d: 1,
        ticks: 21,
        style: Style::Int,
    };
    let (prompt, expression, sum) = if after {
        (
            tr(
                "Place the number that comes after on the number line",
                "Coloca en la recta numérica el número que va después",
                "Kokatu zuzen numerikoan ondoren datorren zenbakia",
                "Col·loca a la recta numèrica el nombre que va després",
                "Coloca na recta numérica o número que vai despois",
            ),
            format!("{x}, ?"),
            format!("{x} + 1 = {target}"),
        )
    } else {
        (
            tr(
                "Place the number that comes before on the number line",
                "Coloca en la recta numérica el número que va antes",
                "Kokatu zuzen numerikoan aurretik doan zenbakia",
                "Col·loca a la recta numèrica el nombre que va abans",
                "Coloca na recta numérica o número que vai antes",
            ),
            format!("?, {x}"),
            format!("{x} {MINUS} 1 = {target}"),
        )
    };
    let step_word = if after {
        tr(
            "one step to the right",
            "un paso a la derecha",
            "urrats bat eskuinera",
            "un pas a la dreta",
            "un paso á dereita",
        )
    } else {
        tr(
            "one step to the left",
            "un paso a la izquierda",
            "urrats bat ezkerrera",
            "un pas a l’esquerra",
            "un paso á esquerda",
        )
    };
    number_line_q(
        prompt,
        expression,
        line,
        target - start,
        &[5, 10, 15],
        tr(
            format!("{sum}: {}.", step_word.en),
            format!("{sum}: {}.", step_word.es),
            format!("{sum}: {}.", step_word.eu),
            format!("{sum}: {}.", step_word.ca),
            format!("{sum}: {}.", step_word.gl),
        ),
    )
}

/// fraction_of_shape: the shaded fraction of a bar, placed on a 0–1 line in steps of 1/d.
pub(super) fn fraction_of_shape<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (dlo, dhi) = [(3, 6), (4, 10), (5, 12)][tier(i, n)];
    let (d, k) = loop {
        let d: i64 = rng.gen_range(dlo..=dhi);
        let k: i64 = rng.gen_range(1..d);
        if 2 * k != d {
            break (d, k);
        }
    };
    let bar = format!("{}{}", "■".repeat(k as usize), "□".repeat((d - k) as usize));
    let line = Line {
        m: 0,
        s: 1,
        d,
        ticks: d + 1,
        style: Style::Frac,
    };
    let half: Vec<i64> = if d % 2 == 0 { vec![d / 2] } else { vec![] };
    let reduced = frac_reduced(k, d);
    let f = if reduced == frac(k, d) {
        reduced
    } else {
        format!("{} = {reduced}", frac(k, d))
    };
    let st = steps(k);
    let (en_parts, es_parts) = if k == 1 {
        (
            format!("1 of the {d} equal parts is shaded"),
            format!("Hay 1 de {d} partes iguales coloreada"),
        )
    } else {
        (
            format!("{k} of the {d} equal parts are shaded"),
            format!("Hay {k} de {d} partes iguales coloreadas"),
        )
    };
    let (ca_parts, gl_parts) = if k == 1 {
        (
            format!("Hi ha 1 {} parts iguals pintada", super::ca_de(d)),
            format!("Hai 1 de {d} partes iguais coloreada"),
        )
    } else {
        (
            format!("Hi ha {k} {} parts iguals pintades", super::ca_de(d)),
            format!("Hai {k} de {d} partes iguais coloreadas"),
        )
    };
    number_line_q(
        tr(
            "What fraction of the bar is shaded? Place it on the number line",
            "¿Qué fracción de la barra está coloreada? Colócala en la recta numérica",
            "Barraren zer zatiki dago koloreztatuta? Kokatu zuzen numerikoan",
            "Quina fracció de la barra està pintada? Col·loca-la a la recta numèrica",
            "Que fracción da barra está coloreada? Colócaa na recta numérica",
        ),
        bar,
        line,
        k,
        &half,
        tr(
            format!("{en_parts}: {f}. From 0 to 1 there are {d} steps of 1/{d}; count {} from 0.", st.en),
            format!("{es_parts}: {f}. De 0 a 1 hay {d} pasos de 1/{d}; cuenta {} desde el 0.", st.es),
            format!("{d} zati berdinetatik {k} {} koloreztatuta: {f}. 0tik 1era 1/{d}-ko {d} urrats daude; zenbatu {} 0tik.", if k == 1 { "dago" } else { "daude" }, st.eu),
            format!("{ca_parts}: {f}. De 0 a 1 hi ha {d} passos d’1/{d}; compta {} des del 0.", st.ca),
            format!("{gl_parts}: {f}. De 0 a 1 hai {d} pasos de 1/{d}; conta {} desde o 0.", st.gl),
        ),
    )
}

/// decimals_fractions: place a fraction (or a decimal) on a decimal line, or order a mix.
pub(super) fn decimals_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    if rng.gen_bool(0.5) {
        decimals_order(rng, i, n)
    } else {
        decimals_line(rng, i, n)
    }
}

fn decimals_line<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let ticks = if t == 2 { 21 } else { 11 };
    let line = Line {
        m: 0,
        s: 1,
        d: 10,
        ticks,
        style: Style::Dec,
    };
    // Target v/10, never a label (multiples of 5 tenths).
    let v = loop {
        let v = rng.gen_range(1..ticks - 1);
        if v % 5 != 0 {
            break v;
        }
    };
    let dec = line.text(v);
    // Shown as a fraction with denominator 10, 5 or 2 (when possible), or as the decimal.
    let dens: Vec<i64> = [10, 5, 2]
        .into_iter()
        .filter(|den| (v * den) % 10 == 0)
        .collect();
    let show_decimal = t == 0 && rng.gen_bool(0.5);
    let (expression, conv) = if show_decimal {
        (dec.clone(), format!("{dec} = {v}/10"))
    } else {
        let den = dens[rng.gen_range(0..dens.len())];
        let num = v * den / 10;
        let f = frac(num, den);
        if den == 10 {
            (f.clone(), format!("{f} = {dec}"))
        } else {
            (f.clone(), format!("{f} = {v}/10 = {dec}"))
        }
    };
    let st = steps(v);
    number_line_q(
        place_prompt(),
        expression,
        line,
        v,
        &[5, 10, 15, 20],
        tr(
            format!("{conv}: {} of 0.1 from 0.", st.en),
            format!("{conv}: {} de 0.1 desde el 0.", st.es),
            format!("{conv}: 0.1eko {} 0tik.", st.eu),
            format!("{conv}: {} de 0.1 des del 0.", st.ca),
            format!("{conv}: {} de 0.1 desde o 0.", st.gl),
        ),
    )
}

fn decimals_order<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let count = [3, 4, 4][t];
    // Values k/20 in (0, 1): written as a fraction (den 2, 4, 5, 10, 20) or a decimal.
    let vals = distinct(rng, count, |r| r.gen_range(1..20i64), |v| *v);
    let items: Vec<(String, f64, Option<String>)> = vals
        .iter()
        .enumerate()
        .map(|(j, &v)| {
            let dec = super::decimal_str(v, 20).unwrap_or_default();
            if j.is_multiple_of(2) {
                let f = frac_reduced(v, 20);
                (f.clone(), v as f64 / 20.0, Some(format!("{f} = {dec}")))
            } else {
                (dec, v as f64 / 20.0, None)
            }
        })
        .collect();
    let desc = rng.gen_bool(0.3);
    order_q(rng, desc, None, items)
}

/// add_sub_integers: work out a sum/difference, place the result on a −10…10 line.
pub(super) fn add_sub_integers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (a, b, minus, r) = loop {
        let a: i64 = rng.gen_range(-9..=9);
        let b: i64 = match t {
            0 => rng.gen_range(1..=9),
            1 => rng.gen_range(-9..=9),
            _ => rng.gen_range(-9..=-1),
        };
        let minus = t == 2 || rng.gen_bool(0.5);
        let r = if minus { a - b } else { a + b };
        if b != 0 && a != 0 && (-10..=10).contains(&r) && r % 5 != 0 {
            break (a, b, minus, r);
        }
    };
    let op = if minus { MINUS } else { "+" };
    let expression = format!("{} {op} {}", int(a), par(b));
    // Moving right or left from a, and by how much.
    let delta = r - a;
    let steps_n = delta.abs();
    let right = delta > 0;
    let rule = if minus && b < 0 {
        format!(
            "{} {MINUS} {} = {} + {} = {}",
            int(a),
            par(b),
            int(a),
            -b,
            int(r)
        )
    } else {
        format!("{expression} = {}", int(r))
    };
    let (en, es, eu, ca, gl) = if right {
        (
            "to the right",
            "hacia la derecha",
            "eskuinera",
            "cap a la dreta",
            "cara á dereita",
        )
    } else {
        (
            "to the left",
            "hacia la izquierda",
            "ezkerrera",
            "cap a l’esquerra",
            "cara á esquerda",
        )
    };
    let st = steps(steps_n);
    let ai = int(a);
    let ca_a = if ai == "1" || ai == "11" {
        format!("a l’{ai}")
    } else {
        format!("al {ai}")
    };
    let line = Line {
        m: -10,
        s: 1,
        d: 1,
        ticks: 21,
        style: Style::Int,
    };
    number_line_q(
        tr(
            "Work it out and place the result on the number line",
            "Calcula y coloca el resultado en la recta numérica",
            "Kalkulatu eta kokatu emaitza zuzen numerikoan",
            "Calcula i col·loca el resultat a la recta numèrica",
            "Calcula e coloca o resultado na recta numérica",
        ),
        expression,
        line,
        r + 10,
        &[5, 10, 15],
        tr(
            format!("{rule}: start at {ai} and move {} {en}.", st.en),
            format!("{rule}: empieza en el {ai} y avanza {} {es}.", st.es),
            format!("{rule}: hasi {ai} zenbakian eta egin {} {eu}.", st.eu),
            format!("{rule}: comença {ca_a} i avança {} {ca}.", st.ca),
            format!("{rule}: comeza no {ai} e avanza {} {gl}.", st.gl),
        ),
    )
}

// ------------------------------------------------------------------ order

/// compare_numbers: order whole numbers.
pub(super) fn compare_numbers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let max = [20, 100, 1000][t];
    let count = [3, 4, 5][t];
    let vals = distinct(rng, count, |r| r.gen_range(0..=max), |v| *v);
    let items = vals
        .iter()
        .map(|v| (v.to_string(), *v as f64, None))
        .collect();
    let desc = rng.gen_bool(0.4);
    order_q(rng, desc, None, items)
}

/// place_value: order numbers made of the same digits.
pub(super) fn place_value<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let digits = distinct(rng, 3, |r| r.gen_range(1..=9i64), |v| *v);
    let mut all: Vec<i64> = Vec::new();
    for &a in &digits {
        for &b in &digits {
            if t == 2 {
                for &c in &digits {
                    if a != b && b != c && a != c {
                        all.push(a * 100 + b * 10 + c);
                    }
                }
            } else if a != b {
                all.push(a * 10 + b);
            }
        }
    }
    all.shuffle(rng);
    all.truncate(size(t, 3, 4));
    let items = all
        .iter()
        .map(|v| (v.to_string(), *v as f64, None))
        .collect();
    let desc = rng.gen_bool(0.4);
    let lead = if t == 2 {
        tr(
            "Compare the hundreds first, then the tens, then the ones:",
            "Compara primero las centenas, luego las decenas y luego las unidades:",
            "Konparatu lehenik ehunekoak, gero hamarrekoak eta gero batekoak:",
            "Compara primer les centenes, després les desenes i després les unitats:",
            "Compara primeiro as centenas, despois as decenas e despois as unidades:",
        )
    } else {
        tr(
            "Compare the tens first, then the ones:",
            "Compara primero las decenas y luego las unidades:",
            "Konparatu lehenik hamarrekoak eta gero batekoak:",
            "Compara primer les desenes i després les unitats:",
            "Compara primeiro as decenas e despois as unidades:",
        )
    };
    order_q(rng, desc, Some(lead), items)
}

/// compare_fractions: order fractions (shown over a common denominator in the explanation).
pub(super) fn compare_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let dens: &[i64] = match t {
        0 => &[2, 3, 4],
        1 => &[2, 3, 4, 5, 6, 8],
        _ => &[3, 4, 5, 6, 8, 10, 12],
    };
    let count = size(t, 3, 4);
    let fr = distinct(
        rng,
        count,
        |r| {
            let d = dens[r.gen_range(0..dens.len())];
            let k = r.gen_range(1..d);
            let g = gcd(k, d);
            (k / g, d / g)
        },
        |&(a, b)| (a, b),
    );
    let l = fr.iter().fold(1, |acc, &(_, d)| super::lcm(acc, d));
    let items = fr
        .iter()
        .map(|&(a, b)| {
            let f = frac(a, b);
            let note = if b == l {
                None
            } else {
                Some(format!("{f} = {}", frac(a * l / b, l)))
            };
            (f, a as f64 / b as f64, note)
        })
        .collect();
    let desc = rng.gen_bool(0.4);
    let lead = if desc {
        tr(
            format!("Write them with denominator {l} and compare the numerators, from largest to smallest:"),
            format!("Escríbelas con denominador {l} y compara los numeradores, de mayor a menor:"),
            format!("Idatzi {l} izendatzailearekin eta konparatu zenbakitzaileak, handienetik txikienera:"),
            format!("Escriu-les amb denominador {l} i compara els numeradors, de més gran a més petit:"),
            format!("Escríbeas con denominador {l} e compara os numeradores, de maior a menor:"),
        )
    } else {
        tr(
            format!("Write them with denominator {l} and compare the numerators, from smallest to largest:"),
            format!("Escríbelas con denominador {l} y compara los numeradores, de menor a mayor:"),
            format!("Idatzi {l} izendatzailearekin eta konparatu zenbakitzaileak, txikienetik handienera:"),
            format!("Escriu-les amb denominador {l} i compara els numeradors, de més petit a més gran:"),
            format!("Escríbeas con denominador {l} e compara os numeradores, de menor a maior:"),
        )
    };
    order_q(rng, desc, Some(lead), items)
}

/// compare_integers: order positive and negative whole numbers.
pub(super) fn compare_integers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let r = [10, 20, 50][t];
    let count = [3, 4, 5][t];
    let mut vals = distinct(rng, count, |g| g.gen_range(-r..=r), |v| *v);
    // At least one negative number.
    if vals.iter().all(|v| *v >= 0) {
        let neg = -vals[0] - 1;
        if !vals.contains(&neg) {
            vals[0] = neg;
        } else {
            vals[0] = -r - 1;
        }
    }
    let items = vals.iter().map(|v| (int(*v), *v as f64, None)).collect();
    let desc = rng.gen_bool(0.4);
    let lead = if desc {
        tr(
            "On the number line, the further right, the larger:",
            "En la recta numérica, cuanto más a la derecha, mayor:",
            "Zuzen numerikoan, zenbat eta eskuinerago, orduan eta handiagoa:",
            "A la recta numèrica, com més a la dreta, més gran:",
            "Na recta numérica, canto máis á dereita, maior:",
        )
    } else {
        tr(
            "On the number line, the further left, the smaller:",
            "En la recta numérica, cuanto más a la izquierda, menor:",
            "Zuzen numerikoan, zenbat eta ezkerrerago, orduan eta txikiagoa:",
            "A la recta numèrica, com més a l’esquerra, més petit:",
            "Na recta numérica, canto máis á esquerda, menor:",
        )
    };
    order_q(rng, desc, Some(lead), items)
}

/// powers: order powers by their value.
pub(super) fn powers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let count = size(t, 3, 4);
    let ps = distinct(
        rng,
        count,
        |r| -> (i64, u32) {
            match t {
                0 => (r.gen_range(2..=10), 2),
                1 => {
                    let e = r.gen_range(2..=3);
                    (r.gen_range(2..=if e == 2 { 12 } else { 5 }), e)
                }
                _ => {
                    let b = r.gen_range(2..=6);
                    let e = match b {
                        2 => r.gen_range(3..=8),
                        3 => r.gen_range(2..=4),
                        _ => r.gen_range(2..=3),
                    };
                    (b, e)
                }
            }
        },
        |&(b, e)| b.pow(e),
    );
    let items = ps
        .iter()
        .map(|&(b, e)| {
            let p = format!("{b}^{e}");
            let v = b.pow(e);
            (p.clone(), v as f64, Some(format!("{p} = {v}")))
        })
        .collect();
    let desc = rng.gen_bool(0.4);
    order_q(rng, desc, None, items)
}

fn isqrt(m: i64) -> i64 {
    let mut k = (m as f64).sqrt() as i64;
    while k * k > m {
        k -= 1;
    }
    while (k + 1) * (k + 1) <= m {
        k += 1;
    }
    k
}

/// square_roots: order square roots (and whole numbers) by value.
pub(super) fn square_roots<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let count = size(t, 3, 4);
    // Each item: (radicand, is_root); value² = radicand when a root, else the number²: compare
    // the squares (all distinct).
    let picks = distinct(
        rng,
        count,
        |r| -> (i64, bool) {
            match t {
                0 => {
                    let k = r.gen_range(1..=10);
                    (k * k, true)
                }
                1 => {
                    if r.gen_bool(0.5) {
                        let k = r.gen_range(1..=12);
                        (k * k, true)
                    } else {
                        (r.gen_range(1..=12), false)
                    }
                }
                _ => match r.gen_range(0..3) {
                    0 => {
                        let k = r.gen_range(2..=12);
                        (k * k, true)
                    }
                    1 => loop {
                        let m = r.gen_range(2..=120);
                        if isqrt(m).pow(2) != m {
                            break (m, true);
                        }
                    },
                    _ => (r.gen_range(2..=11), false),
                },
            }
        },
        |&(m, root)| if root { m } else { m * m },
    );
    let items = picks
        .iter()
        .map(|&(m, root)| {
            if root {
                let k = isqrt(m);
                let note = if k * k == m {
                    format!("√{m} = {k}")
                } else {
                    format!("{k} < √{m} < {}", k + 1)
                };
                (format!("√{m}"), (m as f64).sqrt(), Some(note))
            } else {
                (m.to_string(), m as f64, None)
            }
        })
        .collect();
    let desc = rng.gen_bool(0.4);
    order_q(rng, desc, None, items)
}

// ------------------------------------------------------------------ match

fn ops_prompt() -> L10n {
    tr(
        "Match each operation with its result",
        "Relaciona cada operación con su resultado",
        "Lotu eragiketa bakoitza bere emaitzarekin",
        "Relaciona cada operació amb el seu resultat",
        "Relaciona cada operación co seu resultado",
    )
}

fn work_out_lead() -> L10n {
    tr(
        "Work out each one:",
        "Calcula cada una:",
        "Kalkulatu bakoitza:",
        "Calcula-les una a una:",
        "Calcula cada unha:",
    )
}

fn mul_pairs<R: Rng + ?Sized>(
    rng: &mut R,
    count: usize,
    tables: &[i64],
    kmax: i64,
) -> Vec<(String, String, String)> {
    let facts = distinct(
        rng,
        count,
        |r| {
            let a = tables[r.gen_range(0..tables.len())];
            let b = r.gen_range(2..=kmax);
            if r.gen_bool(0.5) {
                (a, b)
            } else {
                (b, a)
            }
        },
        |&(a, b)| a * b,
    );
    facts
        .iter()
        .map(|&(a, b)| {
            let p = a * b;
            (
                format!("{a} × {b}"),
                p.to_string(),
                format!("{a} × {b} = {p}"),
            )
        })
        .collect()
}

pub(super) fn times_tables_2_5_10<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let pairs = mul_pairs(rng, size(t, 3, 4), &[2, 5, 10], if t == 0 { 5 } else { 10 });
    match_q(rng, ops_prompt(), String::new(), work_out_lead(), pairs)
}

pub(super) fn times_tables<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let pool: &[i64] = match t {
        0 => &[2, 3, 4, 5, 10],
        1 => &[3, 4, 6, 7, 8, 9],
        _ => &[6, 7, 8, 9],
    };
    let pairs = mul_pairs(rng, size(t, 3, 4), pool, 10);
    match_q(rng, ops_prompt(), String::new(), work_out_lead(), pairs)
}

pub(super) fn division_facts<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let pool: &[i64] = match t {
        0 => &[2, 5, 10],
        1 => &[2, 3, 4, 5, 10],
        _ => &[3, 4, 6, 7, 8, 9],
    };
    let facts = distinct(
        rng,
        size(t, 3, 4),
        |r| (pool[r.gen_range(0..pool.len())], r.gen_range(1..=10i64)),
        |&(_, q)| q,
    );
    let pairs = facts
        .iter()
        .map(|&(d, q)| {
            let a = d * q;
            (
                format!("{a} ÷ {d}"),
                q.to_string(),
                format!("{a} ÷ {d} = {q} ({q} × {d} = {a})"),
            )
        })
        .collect();
    match_q(rng, ops_prompt(), String::new(), work_out_lead(), pairs)
}

pub(super) fn equivalent_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let qmax = [4, 6, 10][t];
    let fr = distinct(
        rng,
        size(t, 3, 4),
        |r| {
            let q = r.gen_range(2..=qmax);
            let p = r.gen_range(1..q);
            let g = gcd(p, q);
            (p / g, q / g)
        },
        |&(p, q)| (p, q),
    );
    let pairs = fr
        .iter()
        .map(|&(p, q)| {
            let k = rng.gen_range(2..=if t == 0 { 3 } else { 5 });
            let (a, b) = (frac(p, q), frac(p * k, q * k));
            (a.clone(), b.clone(), format!("{a} = {b} (× {k})"))
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each fraction with an equivalent fraction",
            "Relaciona cada fracción con una fracción equivalente",
            "Lotu zatiki bakoitza zatiki baliokide batekin",
            "Relaciona cada fracció amb una fracció equivalent",
            "Relaciona cada fracción cunha fracción equivalente",
        ),
        String::new(),
        tr(
            "Multiply the numerator and the denominator by the same number:",
            "Multiplica el numerador y el denominador por el mismo número:",
            "Biderkatu zenbakitzailea eta izendatzailea zenbaki berberaz:",
            "Multiplica el numerador i el denominador pel mateix nombre:",
            "Multiplica o numerador e o denominador polo mesmo número:",
        ),
        pairs,
    )
}

pub(super) fn percent_to_fraction_decimal<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let pool: &[i64] = match t {
        0 => &[10, 20, 25, 50, 75, 100],
        1 => &[5, 10, 20, 25, 30, 40, 60, 70, 75, 80, 90],
        _ => &[1, 2, 4, 5, 15, 35, 45, 65, 85, 95, 120, 150],
    };
    let ps = distinct(
        rng,
        size(t, 3, 4),
        |r| pool[r.gen_range(0..pool.len())],
        |p| *p,
    );
    let pairs = ps
        .iter()
        .map(|&p| {
            let f = frac_reduced(p, 100);
            let dec = super::decimal_str(p, 100).unwrap_or_default();
            if rng.gen_bool(0.5) {
                (format!("{p}%"), f.clone(), format!("{p}% = {p}/100 = {f}"))
            } else {
                (
                    format!("{p}%"),
                    dec.clone(),
                    format!("{p}% = {p}/100 = {dec}"),
                )
            }
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each percentage with its value as a fraction or a decimal",
            "Relaciona cada porcentaje con su valor como fracción o decimal",
            "Lotu ehuneko bakoitza bere balioarekin, zatiki edo hamartar gisa",
            "Relaciona cada percentatge amb el seu valor com a fracció o decimal",
            "Relaciona cada porcentaxe co seu valor como fracción ou decimal",
        ),
        String::new(),
        tr(
            "A percentage is a fraction of 100:",
            "Un porcentaje es una fracción de 100:",
            "Ehuneko bat 100eko zatiki bat da:",
            "Un percentatge és una fracció de 100:",
            "Unha porcentaxe é unha fracción de 100:",
        ),
        pairs,
    )
}

/// evaluate_expressions: x is given; match each expression with its value.
pub(super) fn evaluate_expressions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let x: i64 = match t {
        0 => rng.gen_range(1..=5),
        1 => rng.gen_range(2..=9),
        _ => loop {
            let x = rng.gen_range(-5..=6);
            if x != 0 && x != 1 {
                break x;
            }
        },
    };
    // (text, value, substitution line)
    let exprs = distinct(
        rng,
        size(t, 3, 4),
        |r| {
            let a: i64 = r.gen_range(2..=6);
            let b: i64 = r.gen_range(1..=9);
            let px = par(x);
            match r.gen_range(0..5) {
                0 => (
                    format!("{a}x + {b}"),
                    a * x + b,
                    format!("{a} × {px} + {b} = {}", int(a * x + b)),
                ),
                1 => (
                    format!("{a}x {MINUS} {b}"),
                    a * x - b,
                    format!("{a} × {px} {MINUS} {b} = {}", int(a * x - b)),
                ),
                2 => (
                    format!("x^2 + {b}"),
                    x * x + b,
                    format!("{px}^2 + {b} = {} + {b} = {}", x * x, int(x * x + b)),
                ),
                3 => (
                    format!("{a}(x + {b})"),
                    a * (x + b),
                    format!(
                        "{a} × ({} + {b}) = {a} × {} = {}",
                        int(x),
                        int(x + b),
                        int(a * (x + b))
                    ),
                ),
                _ => (
                    format!("{} {MINUS} x", b + 5),
                    b + 5 - x,
                    format!("{} {MINUS} {px} = {}", b + 5, int(b + 5 - x)),
                ),
            }
        },
        |e| e.1,
    );
    // Distinct texts too (two templates can't give the same text with different values).
    let pairs = exprs
        .into_iter()
        .map(|(e, v, line)| (e.clone(), int(v), format!("{e} → {line}")))
        .collect();
    match_q(
        rng,
        tr(
            "Match each expression with its value",
            "Relaciona cada expresión con su valor",
            "Lotu adierazpen bakoitza bere balioarekin",
            "Relaciona cada expressió amb el seu valor",
            "Relaciona cada expresión co seu valor",
        ),
        format!("x = {}", int(x)),
        tr(
            format!("Replace x with {}:", int(x)),
            format!("Sustituye x por {}:", int(x)),
            format!("Ordeztu x {} zenbakiaz:", int(x)),
            format!("Substitueix x per {}:", int(x)),
            format!("Substitúe x por {}:", int(x)),
        ),
        pairs,
    )
}

/// one_step_equations: match each equation with its solution.
pub(super) fn one_step_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let eqs = distinct(
        rng,
        size(t, 3, 4),
        |r| {
            let x: i64 = r.gen_range(2..=if t == 0 { 10 } else { 15 });
            let k: i64 = r.gen_range(2..=9);
            let b: i64 = r.gen_range(1..=20);
            let kind = match t {
                0 => r.gen_range(0..2),
                1 => r.gen_range(0..3),
                _ => r.gen_range(0..4),
            };
            match kind {
                0 => (
                    format!("x + {b} = {}", x + b),
                    x,
                    format!("x = {} {MINUS} {b} = {x}", x + b),
                ),
                1 => {
                    let b = b.min(x - 1).max(1);
                    (
                        format!("x {MINUS} {b} = {}", x - b),
                        x,
                        format!("x = {} + {b} = {x}", x - b),
                    )
                }
                2 => (
                    format!("{k}x = {}", k * x),
                    x,
                    format!("x = {} ÷ {k} = {x}", k * x),
                ),
                _ => (
                    format!("x/{k} = {x}"),
                    k * x,
                    format!("x = {x} × {k} = {}", k * x),
                ),
            }
        },
        |e| e.1,
    );
    let pairs = eqs
        .into_iter()
        .map(|(e, v, line)| (e.clone(), v.to_string(), format!("{e} → {line}")))
        .collect();
    match_q(
        rng,
        tr(
            "Match each equation with its solution",
            "Relaciona cada ecuación con su solución",
            "Lotu ekuazio bakoitza bere soluzioarekin",
            "Relaciona cada equació amb la seva solució",
            "Relaciona cada ecuación coa súa solución",
        ),
        String::new(),
        tr(
            "Undo the operation on x:",
            "Deshaz la operación que afecta a x:",
            "Desegin x-ri eragiten dion eragiketa:",
            "Desfés l’operació que afecta x:",
            "Desfai a operación que afecta a x:",
        ),
        pairs,
    )
}

/// function_values: f is given; match each f(a) with its value.
pub(super) fn function_values<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let a: i64 = rng.gen_range(2..=5);
    let b: i64 = rng.gen_range(1..=9);
    // f as (text, evaluator, substitution line).
    let quad = t == 2 || (t == 1 && rng.gen_bool(0.5));
    let neg_b = rng.gen_bool(0.5);
    let def = if quad {
        if neg_b {
            format!("x^2 {MINUS} {b}")
        } else {
            format!("x^2 + {b}x")
        }
    } else if neg_b {
        format!("{a}x {MINUS} {b}")
    } else {
        format!("{a}x + {b}")
    };
    let f = |x: i64| -> i64 {
        match (quad, neg_b) {
            (true, true) => x * x - b,
            (true, false) => x * x + b * x,
            (false, true) => a * x - b,
            (false, false) => a * x + b,
        }
    };
    let line = |x: i64| -> String {
        let px = par(x);
        let v = int(f(x));
        match (quad, neg_b) {
            (true, true) => format!("{px}^2 {MINUS} {b} = {v}"),
            (true, false) => format!("{px}^2 + {b} × {px} = {v}"),
            (false, true) => format!("{a} × {px} {MINUS} {b} = {v}"),
            (false, false) => format!("{a} × {px} + {b} = {v}"),
        }
    };
    let lo = if t == 0 { 0 } else { -4 };
    let args = distinct(rng, size(t, 3, 4), |r| r.gen_range(lo..=5i64), |x| f(*x));
    let pairs = args
        .iter()
        .map(|&x| {
            let call = format!("f({})", int(x));
            (call.clone(), int(f(x)), format!("{call} = {}", line(x)))
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each value of the function with its result",
            "Relaciona cada valor de la función con su resultado",
            "Lotu funtzioaren balio bakoitza bere emaitzarekin",
            "Relaciona cada valor de la funció amb el seu resultat",
            "Relaciona cada valor da función co seu resultado",
        ),
        format!("f(x) = {def}"),
        tr(
            "Replace x with each number:",
            "Sustituye x por cada número:",
            "Ordeztu x zenbaki bakoitzaz:",
            "Substitueix x per cada nombre:",
            "Substitúe x por cada número:",
        ),
        pairs,
    )
}

/// Exact values of sin/cos/tan at special angles: (function, degrees, value text, value).
const SPECIAL: &[(&str, i64, &str, f64)] = &[
    ("sin", 30, "1/2", 0.5),
    ("sin", 45, "√2/2", std::f64::consts::FRAC_1_SQRT_2),
    ("sin", 60, "√3/2", 0.866_025_403_784_438_6),
    ("cos", 30, "√3/2", 0.866_025_403_784_438_6),
    ("cos", 45, "√2/2", std::f64::consts::FRAC_1_SQRT_2),
    ("cos", 60, "1/2", 0.5),
    ("tan", 30, "√3/3", 0.577_350_269_189_625_8),
    ("tan", 45, "1", 1.0),
    ("tan", 60, "√3", 1.732_050_807_568_877_2),
    ("sin", 0, "0", 0.0),
    ("sin", 90, "1", 1.0),
    ("cos", 0, "1", 1.0),
    ("cos", 90, "0", 0.0),
];

/// special_angles: match sin/cos/tan of special angles with their exact values.
pub(super) fn special_angles<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let pool = match t {
        0 => &SPECIAL[..6],
        1 => &SPECIAL[..9],
        _ => SPECIAL,
    };
    let picks = distinct(
        rng,
        size(t, 3, 4),
        |r| pool[r.gen_range(0..pool.len())],
        |s| s.2,
    );
    let pairs = picks
        .iter()
        .map(|&(f, deg, v, _)| {
            (
                format!("{f} {deg}°"),
                v.to_string(),
                format!("{f} {deg}° = {v}"),
            )
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each ratio with its exact value",
            "Relaciona cada razón con su valor exacto",
            "Lotu arrazoi bakoitza bere balio zehatzarekin",
            "Relaciona cada raó amb el seu valor exacte",
            "Relaciona cada razón co seu valor exacto",
        ),
        String::new(),
        tr(
            "Exact values:",
            "Valores exactos:",
            "Balio zehatzak:",
            "Valors exactes:",
            "Valores exactos:",
        ),
        pairs,
    )
}

/// `c·x^e` as written (`x^3`, `4x^3`, `6x`, `5`).
fn mono(c: i64, e: u32) -> String {
    let coef = if c == 1 && e > 0 {
        String::new()
    } else {
        c.to_string()
    };
    match e {
        0 => c.to_string(),
        1 => format!("{coef}x"),
        _ => format!("{coef}x^{e}"),
    }
}

/// derivative_power_rule: match each function with its derivative.
pub(super) fn derivative_power_rule<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let fs = distinct(
        rng,
        size(t, 3, 4),
        |r| -> (i64, u32) {
            let c = r.gen_range(1..=if t == 0 { 3 } else { 9 });
            (c, r.gen_range(2..=if t == 2 { 6 } else { 4 }))
        },
        |&(c, e)| (c * e as i64, e),
    );
    let pairs = fs
        .iter()
        .map(|&(c, e)| {
            let f = mono(c, e);
            let d = mono(c * e as i64, e - 1);
            let line = if c == 1 {
                format!("{f} → {d}")
            } else {
                format!(
                    "{f} → {e} × {c}{} = {d}",
                    if e == 2 {
                        "x".to_string()
                    } else {
                        format!("x^{}", e - 1)
                    }
                )
            };
            (f, d, line)
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each function with its derivative",
            "Relaciona cada función con su derivada",
            "Lotu funtzio bakoitza bere deribatuarekin",
            "Relaciona cada funció amb la seva derivada",
            "Relaciona cada función coa súa derivada",
        ),
        String::new(),
        tr(
            "Power rule: c·x^n → n·c·x^(n − 1).",
            "Regla de la potencia: c·x^n → n·c·x^(n − 1).",
            "Berreturaren erregela: c·x^n → n·c·x^(n − 1).",
            "Regla de la potència: c·x^n → n·c·x^(n − 1).",
            "Regra da potencia: c·x^n → n·c·x^(n − 1).",
        ),
        pairs,
    )
}

mod extra;
pub(super) use extra::{
    measurement_units as extra_measurement_units, money_change as extra_money_change,
    sequences as extra_sequences, time_clock as extra_time_clock,
    transformations as extra_transformations,
};
mod world12;
pub(super) use world12::{
    combined_events as stats_combined_events, mean_median_mode as stats_mean_median_mode,
    probability_basic as stats_probability_basic,
};
mod world14;
pub(super) use world14::{equations as exp_equations, logs as exp_logs, powers as exp_powers};
mod world15;
pub(super) use world15::{
    chain as calc_chain, integrals as calc_integrals, products as calc_products,
};
mod world16;
pub(super) use world16::{
    determinants as lm_determinants, logic as lm_logic,
    matrix_multiplication as lm_matrix_multiplication, matrix_operations as lm_matrix_operations,
    sets as lm_sets,
};
mod world17;
pub(super) use world17::{
    counts as alg3_counts, excluded as alg3_excluded, solutions as alg3_solutions,
};
mod linprog;
pub(super) use linprog::values as lp_values;
mod world18;
pub(super) use world18::{
    asymptotes as fun_asymptotes, domains as fun_domains, limits as fun_limits,
};
mod world13;
pub(super) use world13::{
    line_equations as coord_line_equations, vector_length_dot as coord_vector_length_dot,
    vectors_basic as coord_vectors_basic,
};

#[cfg(test)]
mod tests;
