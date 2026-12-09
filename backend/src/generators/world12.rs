//! World 12 — statistics & probability: mean/median/mode, range, bar charts/pictograms/tables,
//! pie charts, probability and combined events (docs/API.md, "World 12 notation"). Exact
//! answers; probabilities and pie-chart fractions in lowest terms.

use super::{choice_q, int, par, ranked_choices, tier, tr, typed, wants_choice, Input, Question};
use crate::answer::Ratio;
use crate::diagnosis::problem::{decimal, q as r, ratio_str};
use crate::figure::{Figure, Sector};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// Counters in bags (and spinner labels): different shapes and colours.
pub(crate) const COUNTERS: [&str; 5] = ["🔴", "🟦", "⭐", "💚", "🔶"];
pub(crate) const DIE: &str = "🎲";
pub(crate) const COIN: &str = "🪙";
/// Pictogram glyph.
pub(crate) const GLYPH: &str = "⭐";

/// The localized name of a chart category or counter emoji (for screen readers and captions).
pub(crate) fn name_of(emoji: &str) -> Option<L10n> {
    let [en, es, eu, ca, gl] = match emoji {
        "🍎" => ["apple", "manzana", "sagarra", "poma", "mazá"],
        "🍌" => ["banana", "plátano", "banana", "plàtan", "plátano"],
        "🍇" => ["grapes", "uvas", "mahatsa", "raïm", "uvas"],
        "🍓" => ["strawberry", "fresa", "marrubia", "maduixa", "amorodo"],
        "🍊" => ["orange", "naranja", "laranja", "taronja", "laranxa"],
        "🍐" => ["pear", "pera", "udarea", "pera", "pera"],
        "🐱" => ["cat", "gato", "katua", "gat", "gato"],
        "🐶" => ["dog", "perro", "txakurra", "gos", "can"],
        "🐰" => ["rabbit", "conejo", "untxia", "conill", "coello"],
        "🐟" => ["fish", "pez", "arraina", "peix", "peixe"],
        "🐦" => ["bird", "pájaro", "txoria", "ocell", "paxaro"],
        "🚲" => ["bike", "bicicleta", "bizikleta", "bicicleta", "bicicleta"],
        "🚌" => ["bus", "autobús", "autobusa", "autobús", "autobús"],
        "🚗" => ["car", "coche", "autoa", "cotxe", "coche"],
        "🚶" => ["on foot", "a pie", "oinez", "a peu", "a pé"],
        "🛴" => ["scooter", "patinete", "patinetea", "patinet", "patinete"],
        "🔴" => [
            "red circle",
            "círculo rojo",
            "borobil gorria",
            "cercle roig",
            "círculo vermello",
        ],
        "🟦" => [
            "blue square",
            "cuadrado azul",
            "lauki urdina",
            "quadrat blau",
            "cadrado azul",
        ],
        "⭐" => ["star", "estrella", "izarra", "estrella", "estrela"],
        "💚" => [
            "green heart",
            "corazón verde",
            "bihotz berdea",
            "cor verd",
            "corazón verde",
        ],
        "🔶" => [
            "orange diamond",
            "rombo naranja",
            "erronbo laranja",
            "rombe taronja",
            "rombo laranxa",
        ],
        _ => return None,
    };
    Some(tr(en, es, eu, ca, gl))
}

/// Names of all `cats` (empty when one is unknown, so the list always matches `categories`).
fn names_of(cats: &[&str]) -> Vec<L10n> {
    let v: Vec<L10n> = cats.iter().filter_map(|c| name_of(c)).collect();
    if v.len() == cats.len() {
        v
    } else {
        Vec::new()
    }
}

/// A pie sector (the name is that of its emoji label; none for numbers).
fn sector(label: &str, angle: i64, text: Option<String>) -> Sector {
    Sector {
        label: label.to_string(),
        angle,
        text,
        name: name_of(label),
    }
}

/// The likelihood choice keys, from probability 0 to 1 (docs/API.md "Choice labels").
pub const LIKELIHOOD: [&str; 5] = ["impossible", "unlikely", "even_chance", "likely", "certain"];

/// The likelihood key of a probability.
pub fn likelihood_of(p: Ratio) -> &'static str {
    let half = r(1, 2);
    if p.num == 0 {
        "impossible"
    } else if p == eval_one() {
        "certain"
    } else if p == half {
        "even_chance"
    } else if p.num * 2 < p.den {
        "unlikely"
    } else {
        "likely"
    }
}

/// The probabilities a likelihood-word question may use (docs/API.md "Likelihood words"):
/// exactly 0 and 1, exactly 1/2, 0.1 ≤ p ≤ 0.4 (unlikely) and 0.6 ≤ p ≤ 0.9 (likely). Nothing
/// strictly between 0.4 and 0.6 except 1/2, and nothing within 0.1 of 0 or 1 except 0 and 1.
pub fn likelihood_ok(p: Ratio) -> bool {
    if p.num == 0 || p == eval_one() || p == r(1, 2) {
        return true;
    }
    // Exact integer comparisons: 10p ∈ [1, 4] or [6, 9].
    let ten = p.num * 10;
    (p.den <= ten && ten <= 4 * p.den) || (6 * p.den <= ten && ten <= 9 * p.den)
}

fn eval_one() -> Ratio {
    r(1, 1)
}

/// Localized label of a likelihood key.
pub fn likelihood_label(key: &str) -> Option<L10n> {
    Some(match key {
        "impossible" => tr(
            "Impossible",
            "Imposible",
            "Ezinezkoa",
            "Impossible",
            "Imposible",
        ),
        "unlikely" => tr(
            "Unlikely",
            "Poco probable",
            "Ez oso probablea",
            "Poc probable",
            "Pouco probable",
        ),
        "even_chance" => tr(
            "Even chance",
            "Tan probable como no",
            "Aukera berdinak",
            "Tan probable com no",
            "Tan probable coma non",
        ),
        "likely" => tr("Likely", "Probable", "Probablea", "Probable", "Probable"),
        "certain" => tr("Certain", "Seguro", "Ziurra", "Segur", "Seguro"),
        _ => return None,
    })
}

// ------------------------------------------------------------------ shared helpers

/// A data list: `4, 8, −3, 5`.
pub(crate) fn list(v: &[i64]) -> String {
    v.iter().map(|x| int(*x)).collect::<Vec<_>>().join(", ")
}

/// `4 + 8 + (−3) + 5`.
fn sum_text(v: &[i64]) -> String {
    v.iter()
        .enumerate()
        .map(|(k, x)| if k == 0 { int(*x) } else { par(*x) })
        .collect::<Vec<_>>()
        .join(" + ")
}

/// A value as the answer string of `input` (`decimal`: `6.4`; otherwise `13/2`, `6`).
fn fmt(v: Ratio, input: Input) -> Option<String> {
    match input {
        Input::Decimal => decimal(v),
        Input::Integer => (v.den == 1).then(|| v.num.to_string()),
        _ => Some(ratio_str(v)),
    }
}

/// Which distractors are plausible for an answer.
#[derive(Clone, Copy)]
enum Dom {
    /// Any non-negative value.
    Any,
    /// A probability: 0 ≤ v ≤ 1 (fraction, decimal) or a percentage 0–100 (integer).
    Prob,
    /// Read off a drawing: `lo < v·scale < hi`, and every two options (and the answer) at least
    /// `gap` apart on that scale (a 20° pie angle, a few percent, a count).
    Seen {
        scale: f64,
        gap: f64,
        lo: f64,
        hi: f64,
    },
}

fn as_f64(v: Ratio) -> f64 {
    v.num as f64 / v.den as f64
}

/// Proper fractions with denominator ≤ 12, tenths or whole percentages: the last-resort
/// distractors, always of the answer's own kind.
fn pool(dom: Dom, input: Input) -> Vec<Ratio> {
    match (dom, input) {
        (_, Input::Decimal) => (1..10).map(|k| r(k, 10)).collect(),
        (Dom::Prob, Input::Integer) => (1..20).map(|k| r(5 * k, 1)).collect(),
        (Dom::Seen { lo, hi, .. }, Input::Integer) => {
            (lo as i64 + 1..hi as i64).map(|k| r(k, 1)).collect()
        }
        (_, Input::Integer) => Vec::new(),
        _ => (2..=12)
            .flat_map(|d| (1..d).map(move |n| r(n, d)))
            .collect(),
    }
}

/// A question with a number answer: typed (`Fraction` → lowest terms required) or, when
/// `choice`, four choices: the typical mistakes first, then `fallback` values.
#[allow(clippy::too_many_arguments)]
fn ans_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    input: Input,
    prompt: L10n,
    expression: String,
    ans: Ratio,
    mistakes: &[Ratio],
    fallback: &[Ratio],
    expl: L10n,
) -> Question {
    ans_dom(
        rng,
        choice,
        input,
        Dom::Any,
        prompt,
        expression,
        ans,
        mistakes,
        fallback,
        expl,
    )
}

/// [`ans_q`] with distractors restricted to the plausible values of `dom`.
#[allow(clippy::too_many_arguments)]
fn ans_dom<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    input: Input,
    dom: Dom,
    prompt: L10n,
    expression: String,
    ans: Ratio,
    mistakes: &[Ratio],
    fallback: &[Ratio],
    expl: L10n,
) -> Question {
    let a = fmt(ans, input).expect("answer in its input format");
    if choice {
        let mut fb: Vec<Ratio> = fallback.to_vec();
        fb.shuffle(rng);
        let mut extra = if matches!(dom, Dom::Any) {
            Vec::new()
        } else {
            pool(dom, input)
        };
        extra.shuffle(rng);
        let ok = |m: &Ratio| match dom {
            Dom::Any => m.num >= 0,
            Dom::Prob => {
                m.num >= 0
                    && match input {
                        Input::Integer => m.den == 1 && m.num <= 100,
                        _ => m.num <= m.den,
                    }
            }
            Dom::Seen { scale, lo, hi, .. } => {
                let x = as_f64(*m) * scale;
                lo < x && x < hi
            }
        };
        let mut kept: Vec<Ratio> = Vec::new();
        for m in mistakes.iter().chain(&fb).chain(&extra).filter(|m| ok(m)) {
            if let Dom::Seen { scale, gap, .. } = dom {
                let x = as_f64(*m) * scale;
                let far = |o: &Ratio| (as_f64(*o) * scale - x).abs() >= gap;
                if !far(&ans) || !kept.iter().all(far) {
                    continue;
                }
            }
            if fmt(*m, input).is_some() {
                kept.push(*m);
            }
        }
        let cands: Vec<String> = kept.iter().filter_map(|m| fmt(*m, input)).collect();
        let choices = ranked_choices(rng, &a, cands);
        choice_q(prompt, expression, choices, a, Some(expl))
    } else {
        let q = typed(input, prompt, expression, a, Some(expl));
        if input == Input::Fraction {
            q.lowest()
        } else {
            q
        }
    }
}

/// Whole numbers around `v` (never negative).
fn around(v: i64, steps: &[i64]) -> Vec<Ratio> {
    steps
        .iter()
        .map(|d| v + d)
        .filter(|x| *x >= 0)
        .map(|x| r(x, 1))
        .collect()
}

/// Fractions k/n, 0 ≤ k ≤ n (probability distractors).
fn over(n: i64) -> Vec<Ratio> {
    (0..=n).map(|k| r(k, n)).collect()
}

/// `a/b = c/d` when it simplifies, `a/b` alone otherwise.
fn simplify_line(k: i64, n: i64) -> String {
    let v = r(k, n);
    if v.den as i64 == n {
        format!("{k}/{n}")
    } else {
        format!("{k}/{n} = {}", ratio_str(v))
    }
}

/// Localized percentage (25%, 25 %, % 25).
fn pct(p: i64) -> L10n {
    super::pct(p)
}

// ------------------------------------------------------------------ mean_median_mode

pub(crate) fn mean_prompt() -> L10n {
    tr(
        "Find the mean of the data.",
        "Calcula la media de los datos.",
        "Kalkulatu datuen batez bestekoa.",
        "Calcula la mitjana de les dades.",
        "Calcula a media dos datos.",
    )
}

fn median_prompt() -> L10n {
    tr(
        "Find the median of the data.",
        "Calcula la mediana de los datos.",
        "Kalkulatu datuen mediana.",
        "Calcula la mediana de les dades.",
        "Calcula a mediana dos datos.",
    )
}

fn mode_prompt() -> L10n {
    tr(
        "Find the mode of the data.",
        "Calcula la moda de los datos.",
        "Kalkulatu datuen moda.",
        "Calcula la moda de les dades.",
        "Calcula a moda dos datos.",
    )
}

/// Median of a list (exact).
pub(crate) fn median_of(v: &[i64]) -> Ratio {
    let mut s = v.to_vec();
    s.sort_unstable();
    let n = s.len();
    if n % 2 == 1 {
        r(s[n / 2], 1)
    } else {
        r(s[n / 2 - 1] + s[n / 2], 2)
    }
}

/// The "median" of the list as written (no sorting).
pub(crate) fn unsorted_middle(v: &[i64]) -> Ratio {
    let n = v.len();
    if n % 2 == 1 {
        r(v[n / 2], 1)
    } else {
        r(v[n / 2 - 1] + v[n / 2], 2)
    }
}

/// The unique mode, if there is one.
pub(crate) fn mode_of(v: &[i64]) -> Option<i64> {
    let mut best: Option<(i64, usize)> = None;
    let mut tie = false;
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup();
    for x in s {
        let c = v.iter().filter(|y| **y == x).count();
        match best {
            Some((_, bc)) if c == bc => tie = true,
            Some((_, bc)) if c < bc => {}
            _ => {
                best = Some((x, c));
                tie = false;
            }
        }
    }
    best.filter(|(_, c)| *c >= 2 && !tie).map(|(x, _)| x)
}

fn mean_expl(v: &[i64]) -> L10n {
    let s: i64 = v.iter().sum();
    let n = v.len();
    let m = decimal(r(s, n as i64)).unwrap_or_default();
    let st = sum_text(v);
    tr(
        format!("Add the values: {st} = {s}. There are {n} values: {s} ÷ {n} = {m}."),
        format!("Suma los valores: {st} = {s}. Hay {n} valores: {s} ÷ {n} = {m}."),
        format!("Batu balioak: {st} = {s}. {n} balio daude: {s} ÷ {n} = {m}."),
        format!("Suma els valors: {st} = {s}. Hi ha {n} valors: {s} ÷ {n} = {m}."),
        format!("Suma os valores: {st} = {s}. Hai {n} valores: {s} ÷ {n} = {m}."),
    )
}

fn median_expl(v: &[i64]) -> L10n {
    let mut s = v.to_vec();
    s.sort_unstable();
    let sorted = list(&s);
    let n = s.len();
    let md = decimal(median_of(v)).unwrap_or_default();
    if n % 2 == 1 {
        tr(
            format!("Sort the values: {sorted}. The middle value is {md}."),
            format!("Ordena los valores: {sorted}. El valor central es {md}."),
            format!("Ordenatu balioak: {sorted}. Erdiko balioa {md} da."),
            format!("Ordena els valors: {sorted}. El valor central és {md}."),
            format!("Ordena os valores: {sorted}. O valor central é {md}."),
        )
    } else {
        let (a, b) = (s[n / 2 - 1], s[n / 2]);
        let line = format!("({a} + {b}) ÷ 2 = {md}");
        tr(
            format!("Sort the values: {sorted}. The two middle values are {a} and {b}: {line}."),
            format!(
                "Ordena los valores: {sorted}. Los dos valores centrales son {a} y {b}: {line}."
            ),
            format!("Ordenatu balioak: {sorted}. Erdiko bi balioak {a} eta {b} dira: {line}."),
            format!("Ordena els valors: {sorted}. Els dos valors centrals són {a} i {b}: {line}."),
            format!("Ordena os valores: {sorted}. Os dous valores centrais son {a} e {b}: {line}."),
        )
    }
}

fn mode_expl(v: &[i64], m: i64) -> L10n {
    let k = v.iter().filter(|x| **x == m).count();
    tr(
        format!("{m} appears {k} times, more often than any other value."),
        format!("{m} aparece {k} veces, más que cualquier otro valor."),
        format!("{m} {k} aldiz agertzen da, beste edozein balio baino gehiagotan."),
        format!("{m} apareix {k} vegades, més que cap altre valor."),
        format!("{m} aparece {k} veces, máis ca calquera outro valor."),
    )
}

/// `n` whole numbers in `lo..=hi`.
fn data<R: Rng + ?Sized>(rng: &mut R, n: usize, lo: i64, hi: i64) -> Vec<i64> {
    (0..n).map(|_| rng.gen_range(lo..=hi)).collect()
}

/// Shuffled so that the list is not sorted (when it has two different values).
fn unsorted<R: Rng + ?Sized>(rng: &mut R, v: &mut [i64]) {
    v.shuffle(rng);
    let sorted = |v: &[i64]| v.windows(2).all(|w| w[0] <= w[1]);
    let mut tries = 0;
    while (sorted(v) || v.windows(2).all(|w| w[0] >= w[1])) && tries < 20 {
        v.shuffle(rng);
        tries += 1;
    }
}

fn data_size<R: Rng + ?Sized>(rng: &mut R, t: usize) -> (usize, i64, i64) {
    match t {
        0 => (5, 1, 10),
        1 => (rng.gen_range(6..=7), 1, 20),
        _ => (rng.gen_range(7..=9), 10, 60),
    }
}

pub(super) fn mean_median_mode<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let what = rng.gen_range(0..if t == 2 { 4 } else { 3 });
    let (size, lo, hi) = data_size(rng, t);
    match what {
        0 => {
            // Mean: a whole number on the easiest level, at most 1 decimal place after.
            let v = loop {
                let v = data(rng, size, lo, hi);
                let s: i64 = v.iter().sum();
                let ok = if t == 0 {
                    s % size as i64 == 0
                } else {
                    (s * 10) % size as i64 == 0
                };
                if ok && v.iter().any(|x| *x != v[0]) {
                    break v;
                }
            };
            let s: i64 = v.iter().sum();
            let n = v.len() as i64;
            let ans = r(s, n);
            let mut ms = vec![r(s, n - 1), r(s, n + 1), median_of(&v)];
            if let Some(m) = mode_of(&v) {
                ms.push(r(m, 1));
            }
            ms.push(r(s, 1));
            let fb = [r(s + n, n), r(s - n, n), r(s + 2 * n, n), r(s + 5, n)];
            ans_q(
                rng,
                choice,
                Input::Decimal,
                mean_prompt(),
                list(&v),
                ans,
                &ms,
                &fb,
                mean_expl(&v),
            )
        }
        1 => {
            let mut v = data(rng, size, lo, hi);
            unsorted(rng, &mut v);
            let ans = median_of(&v);
            let s: i64 = v.iter().sum();
            let mut ms = vec![unsorted_middle(&v)];
            if let Some(m) = mode_of(&v) {
                ms.push(r(m, 1));
            }
            ms.push(r(s, v.len() as i64));
            let a = (ans.num / ans.den) as i64;
            let fb: Vec<Ratio> = around(a, &[1, -1, 2, -2, 3]);
            ans_q(
                rng,
                choice,
                Input::Decimal,
                median_prompt(),
                list(&v),
                ans,
                &ms,
                &fb,
                median_expl(&v),
            )
        }
        2 => {
            // Exactly one value repeated (2 or 3 times), the others all different.
            let reps = if t == 0 { 2 } else { rng.gen_range(2..=3) };
            let m = rng.gen_range(lo..=hi);
            let mut v = vec![m; reps];
            while v.len() < size {
                let x = rng.gen_range(lo..=hi);
                if !v.contains(&x) {
                    v.push(x);
                }
            }
            unsorted(rng, &mut v);
            let s: i64 = v.iter().sum();
            let mut ms = vec![median_of(&v), r(s, v.len() as i64), r(reps as i64, 1)];
            ms.push(r(*v.iter().max().unwrap(), 1));
            let fb: Vec<Ratio> = v.iter().map(|x| r(*x, 1)).collect();
            ans_q(
                rng,
                choice,
                Input::Integer,
                mode_prompt(),
                list(&v),
                r(m, 1),
                &ms,
                &fb,
                mode_expl(&v, m),
            )
        }
        _ => {
            // Missing value from the mean.
            let size = rng.gen_range(5..=7);
            let (v, mean, x) = loop {
                let v = data(rng, size - 1, 2, 20);
                let s: i64 = v.iter().sum();
                let mean = rng.gen_range(5..=15);
                let x = mean * size as i64 - s;
                if (1..=30).contains(&x) {
                    break (v, mean, x);
                }
            };
            let pos = rng.gen_range(0..size);
            let mut shown: Vec<String> = v.iter().map(|x| int(*x)).collect();
            shown.insert(pos, "?".into());
            let s: i64 = v.iter().sum();
            let total = mean * size as i64;
            let prompt = tr(
                format!("The mean of these numbers is {mean}. What is the missing number?"),
                format!("La media de estos números es {mean}. ¿Cuál es el número que falta?"),
                format!("Zenbaki hauen batez bestekoa {mean} da. Zein da falta den zenbakia?"),
                format!("La mitjana d’aquests nombres és {mean}. Quin és el nombre que falta?"),
                format!("A media destes números é {mean}. Cal é o número que falta?"),
            );
            let expl = tr(
                format!("The total must be {mean} × {size} = {total}. The others add up to {s}: {total} − {s} = {x}."),
                format!("El total debe ser {mean} × {size} = {total}. Los demás suman {s}: {total} − {s} = {x}."),
                format!("Guztira {mean} × {size} = {total} izan behar du. Besteen batura {s} da: {total} − {s} = {x}."),
                format!("El total ha de ser {mean} × {size} = {total}. Els altres sumen {s}: {total} − {s} = {x}."),
                format!("O total debe ser {mean} × {size} = {total}. Os demais suman {s}: {total} − {s} = {x}."),
            );
            let ms = [r(mean * (size as i64 - 1) - s, 1), r(mean, 1), r(total, 1)];
            ans_q(
                rng,
                choice,
                Input::Integer,
                prompt,
                shown.join(", "),
                r(x, 1),
                &ms,
                &around(x, &[1, -1, 2, -2, 5]),
                expl,
            )
        }
    }
}

// ------------------------------------------------------------------ range_spread

fn range_prompt() -> L10n {
    tr(
        "Find the range of the data.",
        "Calcula el recorrido de los datos.",
        "Kalkulatu datuen ibiltartea.",
        "Calcula el recorregut de les dades.",
        "Calcula o percorrido dos datos.",
    )
}

fn range_expl(mx: i64, mn: i64) -> L10n {
    let (a, b, rr) = (int(mx), int(mn), int(mx - mn));
    let line = format!("{a} − {} = {rr}", par(mn));
    tr(
        format!("The largest value is {a} and the smallest is {b}: {line}."),
        format!("El valor mayor es {a} y el menor, {b}: {line}."),
        format!("Balio handiena {a} da, eta txikiena, {b}: {line}."),
        format!("El valor més gran és {a} i el més petit, {b}: {line}."),
        format!("O valor maior é {a} e o menor, {b}: {line}."),
    )
}

pub(super) fn range_spread<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if t == 2 && choice {
        return spread_choice(rng);
    }
    let (size, lo, hi) = match t {
        0 => (rng.gen_range(5..=6), 1, 30),
        1 => (rng.gen_range(5..=7), -9, 15),
        _ => (rng.gen_range(6..=8), 10, 99),
    };
    // Distinct values (a unique largest and smallest).
    let mut v: Vec<i64> = Vec::new();
    while v.len() < size {
        let x = rng.gen_range(lo..=hi);
        if !v.contains(&x) {
            v.push(x);
        }
    }
    if t == 1 && v.iter().all(|x| *x >= 0) {
        v[0] = -rng.gen_range(1..=9);
        if v[1..].contains(&v[0]) {
            v[0] = lo - 1;
        }
    }
    unsorted(rng, &mut v);
    let (mx, mn) = (*v.iter().max().unwrap(), *v.iter().min().unwrap());
    let range = mx - mn;
    if t >= 1 && rng.gen_bool(0.35) {
        // The missing value is the largest or the smallest.
        let largest = rng.gen_bool(0.5);
        let target = if largest { mx } else { mn };
        let shown: Vec<String> = v
            .iter()
            .map(|x| if *x == target { "?".into() } else { int(*x) })
            .collect();
        let (w_en, w_es, w_eu, w_ca, w_gl) = if largest {
            ("largest", "el mayor", "handiena", "el més gran", "o maior")
        } else {
            (
                "smallest",
                "el menor",
                "txikiena",
                "el més petit",
                "o menor",
            )
        };
        let prompt = tr(
            format!("The range of the data is {range} and the missing number is the {w_en}. What is the missing number?"),
            format!("El recorrido de los datos es {range} y el número que falta es {w_es}. ¿Cuál es el número que falta?"),
            format!("Datuen ibiltartea {range} da, eta falta den zenbakia {w_eu} da. Zein da falta den zenbakia?"),
            format!("El recorregut de les dades és {range} i el nombre que falta és {w_ca}. Quin és el nombre que falta?"),
            format!("O percorrido dos datos é {range} e o número que falta é {w_gl}. Cal é o número que falta?"),
        );
        let (expl, ms) = if largest {
            let line = format!("{} + {range} = {}", int(mn), int(mx));
            (
                tr(
                    format!("Largest = smallest + range: {line}."),
                    format!("Mayor = menor + recorrido: {line}."),
                    format!("Handiena = txikiena + ibiltartea: {line}."),
                    format!("El més gran = el més petit + recorregut: {line}."),
                    format!("Maior = menor + percorrido: {line}."),
                ),
                vec![range, mx + range, mn - range],
            )
        } else {
            let line = format!("{} − {range} = {}", int(mx), int(mn));
            (
                tr(
                    format!("Smallest = largest − range: {line}."),
                    format!("Menor = mayor − recorrido: {line}."),
                    format!("Txikiena = handiena − ibiltartea: {line}."),
                    format!("El més petit = el més gran − recorregut: {line}."),
                    format!("Menor = maior − percorrido: {line}."),
                ),
                vec![range, mx + range, range - mx],
            )
        };
        return int_q(rng, choice, prompt, shown.join(", "), target, &ms, expl);
    }
    let last_first = (v[v.len() - 1] - v[0]).abs();
    int_q(
        rng,
        choice,
        range_prompt(),
        list(&v),
        range,
        &[mx, mx + mn, last_first],
        range_expl(mx, mn),
    )
}

/// Whole-number question (answers may be negative): typed `integer` or 4 choices.
fn int_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    ans: i64,
    mistakes: &[i64],
    expl: L10n,
) -> Question {
    let a = ans.to_string();
    if choice {
        let mut cands: Vec<String> = mistakes.iter().map(|m| int(*m)).collect();
        let mut fb = vec![ans + 1, ans - 1, ans + 2, ans - 2, ans + 10];
        fb.shuffle(rng);
        cands.extend(fb.into_iter().map(int));
        let choices = ranked_choices(rng, &a, cands);
        choice_q(prompt, expression, choices, a, Some(expl))
    } else {
        typed(Input::Integer, prompt, expression, a, Some(expl))
    }
}

fn spread_choice<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let most = rng.gen_bool(0.5);
    let size = rng.gen_range(4..=5);
    let sets: Vec<Vec<i64>> = loop {
        let sets: Vec<Vec<i64>> = (0..3)
            .map(|_| {
                let mut v = data(rng, size, 1, 20);
                unsorted(rng, &mut v);
                v
            })
            .collect();
        let rs: Vec<i64> = sets.iter().map(|s| spread(s)).collect();
        if rs[0] != rs[1] && rs[1] != rs[2] && rs[0] != rs[2] && rs.iter().all(|x| *x > 0) {
            break sets;
        }
    };
    let names = ["A", "B", "C"];
    let ranges: Vec<i64> = sets.iter().map(|s| spread(s)).collect();
    let best = (0..3)
        .max_by_key(|k| if most { ranges[*k] } else { -ranges[*k] })
        .unwrap();
    let expression = sets
        .iter()
        .zip(names)
        .map(|(s, nm)| format!("{nm}: {}", list(s)))
        .collect::<Vec<_>>()
        .join("; ");
    let prompt = if most {
        tr(
            "Which set of data is the most spread out (largest range)?",
            "¿Qué conjunto de datos está más disperso (mayor recorrido)?",
            "Zein datu-multzo dago sakabanatuen (ibiltarte handiena)?",
            "Quin conjunt de dades és més dispers (recorregut més gran)?",
            "Que conxunto de datos está máis disperso (maior percorrido)?",
        )
    } else {
        tr(
            "Which set of data is the least spread out (smallest range)?",
            "¿Qué conjunto de datos está menos disperso (menor recorrido)?",
            "Zein datu-multzo dago gutxien sakabanatuta (ibiltarte txikiena)?",
            "Quin conjunt de dades és menys dispers (recorregut més petit)?",
            "Que conxunto de datos está menos disperso (menor percorrido)?",
        )
    };
    let lines = sets
        .iter()
        .zip(names)
        .map(|(s, nm)| {
            let (mx, mn) = (*s.iter().max().unwrap(), *s.iter().min().unwrap());
            format!("{nm}: {mx} − {mn} = {}", mx - mn)
        })
        .collect::<Vec<_>>()
        .join("; ");
    let b = names[best];
    let expl = if most {
        tr(
            format!("Ranges: {lines}. {b} has the largest range."),
            format!("Recorridos: {lines}. {b} tiene el mayor recorrido."),
            format!("Ibiltarteak: {lines}. {b} multzoak du ibiltarte handiena."),
            format!("Recorreguts: {lines}. {b} té el recorregut més gran."),
            format!("Percorridos: {lines}. {b} ten o maior percorrido."),
        )
    } else {
        tr(
            format!("Ranges: {lines}. {b} has the smallest range."),
            format!("Recorridos: {lines}. {b} tiene el menor recorrido."),
            format!("Ibiltarteak: {lines}. {b} multzoak du ibiltarte txikiena."),
            format!("Recorreguts: {lines}. {b} té el recorregut més petit."),
            format!("Percorridos: {lines}. {b} ten o menor percorrido."),
        )
    };
    choice_q(
        prompt,
        expression,
        names.iter().map(|s| s.to_string()).collect(),
        b.to_string(),
        Some(expl),
    )
}

pub(crate) fn spread(v: &[i64]) -> i64 {
    v.iter().max().unwrap() - v.iter().min().unwrap()
}

// ------------------------------------------------------------------ charts (shared)

pub(crate) struct Theme {
    pub cats: &'static [&'static str],
    thing: [&'static str; 5],
}

pub(crate) const THEMES: &[Theme] = &[
    Theme {
        cats: &["🍎", "🍌", "🍇", "🍓", "🍊", "🍐"],
        thing: ["fruit", "fruta", "fruta", "fruita", "froita"],
    },
    Theme {
        cats: &["🐱", "🐶", "🐰", "🐟", "🐦"],
        thing: ["pet", "mascota", "maskota", "mascota", "mascota"],
    },
    Theme {
        cats: &["🚲", "🚌", "🚗", "🚶", "🛴"],
        thing: [
            "way to get to school",
            "forma de ir al colegio",
            "eskolara joateko modua",
            "manera d’anar a l’escola",
            "forma de ir ao colexio",
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Chart {
    Bar,
    Pictogram,
    Table,
    Pie,
}

/// "The bar chart shows the votes of a class for their favourite fruit."
fn context(chart: Chart, th: &Theme) -> L10n {
    let [en, es, eu, ca, gl] = match chart {
        Chart::Bar => [
            "bar chart",
            "El gráfico de barras",
            "Barra-grafikoak",
            "El gràfic de barres",
            "O gráfico de barras",
        ],
        Chart::Pictogram => [
            "pictogram",
            "El pictograma",
            "Piktogramak",
            "El pictograma",
            "O pictograma",
        ],
        Chart::Table => ["table", "La tabla", "Taulak", "La taula", "A táboa"],
        Chart::Pie => [
            "pie chart",
            "El gráfico de sectores",
            "Sektore-grafikoak",
            "El gràfic de sectors",
            "O gráfico de sectores",
        ],
    };
    let [ten, tes, teu, tca, tgl] = th.thing;
    tr(
        format!("The {en} shows the votes of a class for their favourite {ten}."),
        format!("{es} muestra los votos de una clase sobre su {tes} favorita."),
        format!("{eu} klase baten botoak erakusten ditu ({teu} gogokoena)."),
        format!("{ca} mostra els vots d’una classe sobre la seva {tca} preferida."),
        format!("{gl} mostra os votos dunha clase sobre a súa {tgl} favorita."),
    )
}

fn with_context(ctx: &L10n, q: L10n) -> L10n {
    super::join(ctx, " ", &q)
}

/// `k` distinct categories of a random theme.
fn pick_cats<R: Rng + ?Sized>(rng: &mut R, k: usize) -> (&'static Theme, Vec<&'static str>) {
    let th = &THEMES[rng.gen_range(0..THEMES.len())];
    let mut cats: Vec<&str> = th.cats.to_vec();
    cats.shuffle(rng);
    cats.truncate(k.min(th.cats.len()));
    (th, cats)
}

// ------------------------------------------------------------------ read_charts

pub(super) fn read_charts<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let k = match t {
        0 => rng.gen_range(3..=4),
        1 => rng.gen_range(4..=5),
        _ => rng.gen_range(4..=6),
    };
    let (th, cats) = pick_cats(rng, k);
    let k = cats.len();
    let roll = rng.gen_range(0..10);
    let chart = match t {
        0 if roll < 7 => Chart::Bar,
        0 => Chart::Table,
        1 if roll < 5 => Chart::Pictogram,
        1 => Chart::Bar,
        _ if roll < 6 => Chart::Bar,
        _ if roll < 8 => Chart::Pictogram,
        _ => Chart::Table,
    };
    // Values: distinct, ≥ 1 unit, on a tick or halfway (bar), whole or half glyphs (pictogram).
    let (unit, top, axis_step, glyph_value) = match chart {
        Chart::Bar => match t {
            0 => {
                let s = *[1, 2].choose(rng).unwrap();
                (s, if s == 1 { 9 } else { 16 }, s, None)
            }
            1 => {
                let s = *[2, 5].choose(rng).unwrap();
                (s, s * 8, s, None)
            }
            _ => {
                let s = *[10, 20].choose(rng).unwrap();
                (s / 2, s * 7, s, None)
            }
        },
        Chart::Pictogram => {
            let g = *[2, 4, 5, 10].choose(rng).unwrap();
            let unit = if g % 2 == 0 && t == 2 { g / 2 } else { g };
            (unit, g * 7, g, Some(g))
        }
        Chart::Table => (1, if t == 0 { 15 } else { 60 }, 5, None),
        Chart::Pie => unreachable!(),
    };
    let max_units = (top / unit).max(k as i64 + 1);
    let mut units: Vec<i64> = (1..=max_units).collect();
    units.shuffle(rng);
    let values: Vec<i64> = units[..k].iter().map(|u| u * unit).collect();
    let vmax = *values.iter().max().unwrap();
    let axis_max = (vmax / axis_step + 1) * axis_step;
    let figure = match chart {
        Chart::Table => Figure::Table {
            categories: cats.iter().map(|c| c.to_string()).collect(),
            values: values.clone(),
            category_names: names_of(&cats),
        },
        _ => Figure::BarChart {
            categories: cats.iter().map(|c| c.to_string()).collect(),
            values: values.clone(),
            axis_max,
            axis_step,
            glyph: glyph_value.map(|_| GLYPH.to_string()),
            glyph_value,
            category_names: names_of(&cats),
        },
    };
    // What is asked.
    let form = match t {
        0 => {
            if rng.gen_bool(0.7) {
                0
            } else {
                1
            }
        }
        1 => rng.gen_range(0..3),
        _ => rng.gen_range(1..4),
    };
    let (a, b) = {
        let mut idx: Vec<usize> = (0..k).collect();
        idx.shuffle(rng);
        // a has the larger value (differences are positive).
        if values[idx[0]] >= values[idx[1]] {
            (idx[0], idx[1])
        } else {
            (idx[1], idx[0])
        }
    };
    let (ca, cb) = (cats[a], cats[b]);
    let (va, vb) = (values[a], values[b]);
    let total: i64 = values.iter().sum();
    let (expression, question, ans, ms, line) = match form {
        0 => (
            format!("{ca} = ?"),
            tr(
                format!("How many votes did {ca} get?"),
                format!("¿Cuántos votos ha recibido {ca}?"),
                format!("Zenbat boto jaso ditu {ca} aukerak?"),
                format!("Quants vots ha rebut {ca}?"),
                format!("Cantos votos recibiu {ca}?"),
            ),
            va,
            vec![va + unit, va - unit, vb, va + axis_step],
            format!("{ca} = {va}"),
        ),
        1 => (
            format!("{ca} − {cb} = ?"),
            tr(
                format!("How many more votes did {ca} get than {cb}?"),
                format!("¿Cuántos votos más ha recibido {ca} que {cb}?"),
                format!("Zenbat boto gehiago jaso ditu {ca} aukerak {cb} aukerak baino?"),
                format!("Quants vots més ha rebut {ca} que {cb}?"),
                format!("Cantos votos máis recibiu {ca} ca {cb}?"),
            ),
            va - vb,
            vec![va + vb, va, va - vb + unit],
            format!("{ca} = {va}, {cb} = {vb}: {va} − {vb} = {}", va - vb),
        ),
        2 => (
            format!("{ca} + {cb} = ?"),
            tr(
                format!("How many votes did {ca} and {cb} get together?"),
                format!("¿Cuántos votos han recibido {ca} y {cb} juntos?"),
                format!("Zenbat boto jaso dituzte {ca} eta {cb} aukerek guztira?"),
                format!("Quants vots han rebut {ca} i {cb} junts?"),
                format!("Cantos votos recibiron {ca} e {cb} xuntos?"),
            ),
            va + vb,
            vec![va - vb, va + vb + unit, va + vb - unit],
            format!("{ca} = {va}, {cb} = {vb}: {va} + {vb} = {}", va + vb),
        ),
        _ => {
            let parts: Vec<String> = cats.iter().map(|c| c.to_string()).collect();
            let sum: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            (
                parts.join(" + ") + " = ?",
                tr(
                    "How many votes were there in total?",
                    "¿Cuántos votos hubo en total?",
                    "Zenbat boto egon ziren guztira?",
                    "Quants vots hi va haver en total?",
                    "Cantos votos houbo en total?",
                ),
                total,
                vec![total - values[k - 1], total + unit, total - unit, k as i64],
                format!("{} = {total}", sum.join(" + ")),
            )
        }
    };
    let lead = match chart {
        Chart::Bar => tr(
            "Read each bar against the axis:",
            "Lee cada barra en el eje:",
            "Irakurri barra bakoitza ardatzean:",
            "Llegeix cada barra a l’eix:",
            "Le cada barra no eixe:",
        ),
        Chart::Pictogram => {
            let g = glyph_value.unwrap_or(1);
            tr(
                format!("Each {GLYPH} is worth {g}:"),
                format!("Cada {GLYPH} vale {g}:"),
                format!("{GLYPH} bakoitzak {g} balio du:"),
                format!("Cada {GLYPH} val {g}:"),
                format!("Cada {GLYPH} vale {g}:"),
            )
        }
        _ => tr(
            "From the table:",
            "En la tabla:",
            "Taulan:",
            "A la taula:",
            "Na táboa:",
        ),
    };
    let expl = super::join(&lead, " ", &L10n::same(format!("{line}.")));
    let prompt = with_context(&context(chart, th), question);
    let ms: Vec<i64> = ms.into_iter().filter(|m| *m >= 0).collect();
    int_q(rng, wants_choice(i), prompt, expression, ans, &ms, expl).with_figure(figure)
}

// ------------------------------------------------------------------ pie_charts

/// `units` split into `parts` positive whole numbers.
fn partition<R: Rng + ?Sized>(rng: &mut R, units: i64, parts: usize) -> Vec<i64> {
    let mut cuts: Vec<i64> = Vec::new();
    while cuts.len() < parts - 1 {
        let c = rng.gen_range(1..units);
        if !cuts.contains(&c) {
            cuts.push(c);
        }
    }
    cuts.sort_unstable();
    let mut out = Vec::new();
    let mut prev = 0;
    for c in cuts.into_iter().chain([units]) {
        out.push(c - prev);
        prev = c;
    }
    out
}

pub(super) fn pie_charts<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let total_units: i64 = match t {
        0 => *[4, 8].choose(rng).unwrap(),
        1 => *[5, 6, 10, 12].choose(rng).unwrap(),
        _ => *[8, 10, 12, 20].choose(rng).unwrap(),
    };
    let parts = rng.gen_range(3..=(total_units as usize).clamp(3, 5));
    let (th, cats) = pick_cats(rng, parts);
    let parts = cats.len();
    let units = partition(rng, total_units, parts);
    let deg = 360 / total_units;
    let asked = rng.gen_range(0..parts);
    let k = units[asked];
    let angle = k * deg;
    let percent_ok = (100 * k) % total_units == 0;
    // 0 fraction, 1 percentage, 2 count.
    let form = match t {
        0 => {
            if rng.gen_bool(0.6) {
                0
            } else if percent_ok && rng.gen_bool(0.5) {
                1
            } else {
                2
            }
        }
        _ => {
            let f = rng.gen_range(0..3);
            if f == 1 && !percent_ok {
                2
            } else {
                f
            }
        }
    };
    // Texts on the other sectors: none (t0), angles (t1), percentages (t2, when whole).
    let all_pct_ok = units.iter().all(|u| (100 * u) % total_units == 0);
    let style = match t {
        0 => 0,
        1 => 1,
        _ => {
            if all_pct_ok {
                2
            } else {
                1
            }
        }
    };
    // A percentage question never shows the others as percentages (that would be 100 − sum
    // only); it shows angles.
    let style = if form == 1 && style == 2 { 1 } else { style };
    let sectors: Vec<Sector> = cats
        .iter()
        .zip(&units)
        .enumerate()
        .map(|(j, (c, u))| {
            let text = if j == asked {
                None
            } else {
                match style {
                    1 => Some(format!("{}°", u * deg)),
                    2 => Some(format!("{}%", 100 * u / total_units)),
                    _ => None,
                }
            };
            sector(c, u * deg, text)
        })
        .collect();
    let figure = Figure::PieChart {
        sectors,
        spinner: false,
    };
    let c = cats[asked];
    let f = r(k, total_units);
    let fs = ratio_str(f);
    let others: i64 = 360 - angle;
    // How the asked sector's share is found.
    let share = match style {
        0 => {
            let line = simplify_line(k, total_units);
            tr(
                format!("{c} is {k} of {total_units} equal parts of the circle: {line}."),
                format!("{c} ocupa {k} de las {total_units} partes iguales del círculo: {line}."),
                format!("{c} aukerak zirkuluaren {total_units} zati berdinetatik {k} hartzen ditu: {line}."),
                format!("{c} ocupa {k} de les {total_units} parts iguals del cercle: {line}."),
                format!("{c} ocupa {k} das {total_units} partes iguais do círculo: {line}."),
            )
        }
        2 => {
            let o = 100 - 100 * k / total_units;
            let p = 100 - o;
            let line = format!("100% − {o}% = {p}%");
            tr(
                format!("The other sectors add up to {o}%, so {c} has {line}."),
                format!("Los otros sectores suman {o} %, así que {c} tiene {line}."),
                format!("Beste sektoreen batura % {o} da; beraz, {c} aukerak {line} du."),
                format!("Els altres sectors sumen {o} %, així que {c} té {line}."),
                format!("Os outros sectores suman {o} %, así que {c} ten {line}."),
            )
        }
        _ => {
            let line = format!("360° − {others}° = {angle}°, {}", simplify_line(angle, 360));
            tr(
                format!("The other angles add up to {others}°, so {c} has {line}."),
                format!("Los otros ángulos suman {others}°, así que {c} tiene {line}."),
                format!("Beste angeluen batura {others}° da; beraz, {c} aukerak {line} du."),
                format!("Els altres angles sumen {others}°, així que {c} té {line}."),
                format!("Os outros ángulos suman {others}°, así que {c} ten {line}."),
            )
        }
    };
    let ctx = context(Chart::Pie, th);
    match form {
        0 => {
            let question = tr(
                format!("What fraction of the votes did {c} get? Write it in lowest terms."),
                format!("¿Qué fracción de los votos ha recibido {c}? Escríbela como fracción irreducible."),
                format!("Botoen zer zati jaso du {c} aukerak? Idatzi zatiki laburtezin gisa."),
                format!("Quina fracció dels vots ha rebut {c}? Escriu-la com a fracció irreductible."),
                format!("Que fracción dos votos recibiu {c}? Escríbea como fracción irredutible."),
            );
            let ms = [
                r(total_units - k, total_units),
                r(k, (total_units - k).max(1)),
                r(total_units, k),
            ];
            ans_dom(
                rng,
                wants_choice(i),
                Input::Fraction,
                Dom::Seen {
                    scale: 360.0,
                    gap: 20.0,
                    lo: 0.0,
                    hi: 360.0,
                },
                with_context(&ctx, question),
                format!("{c} = ?"),
                f,
                &ms,
                &over(total_units),
                share,
            )
            .with_figure(figure)
        }
        1 => {
            let p = 100 * k / total_units;
            let question = tr(
                format!("What percentage of the votes did {c} get?"),
                format!("¿Qué porcentaje de los votos ha recibido {c}?"),
                format!("Botoen zer ehuneko jaso du {c} aukerak?"),
                format!("Quin percentatge dels vots ha rebut {c}?"),
                format!("Que porcentaxe dos votos recibiu {c}?"),
            );
            let pc = pct(p);
            let tail = tr(
                format!("{fs} = {}.", pc.en),
                format!("{fs} = {}.", pc.es),
                format!("{fs} = {}.", pc.eu),
                format!("{fs} = {}.", pc.ca),
                format!("{fs} = {}.", pc.gl),
            );
            let expl = super::join(&share, " ", &tail);
            ans_dom(
                rng,
                wants_choice(i),
                Input::Integer,
                Dom::Seen {
                    scale: 1.0,
                    gap: 6.0,
                    lo: 0.0,
                    hi: 100.0,
                },
                with_context(&ctx, question),
                format!("{c} = ?%"),
                r(p, 1),
                &[r(100 - p, 1)],
                &around(p, &[5, -5, 10, -10, 20]),
                expl,
            )
            .with_figure(figure)
        }
        _ => {
            let m = if t == 0 {
                rng.gen_range(2..=5)
            } else {
                rng.gen_range(2..=8)
            };
            let people = total_units / crate::diagnosis::problem::gcd(k, total_units) * m;
            let count = people * k / total_units;
            let question = tr(
                format!("{people} pupils voted. How many votes did {c} get?"),
                format!("Votaron {people} alumnos. ¿Cuántos votos ha recibido {c}?"),
                format!("{people} ikaslek bozkatu zuten. Zenbat boto jaso ditu {c} aukerak?"),
                format!("Van votar {people} alumnes. Quants vots ha rebut {c}?"),
                format!("Votaron {people} alumnos. Cantos votos recibiu {c}?"),
            );
            let line = format!("{fs} × {people} = {count}");
            let tail = tr(
                format!("{fs} of {people}: {line}."),
                format!("{fs} de {people}: {line}."),
                format!("{people}ren {fs}: {line}."),
                format!("{fs} de {people}: {line}."),
                format!("{fs} de {people}: {line}."),
            );
            let expl = super::join(&share, " ", &tail);
            ans_dom(
                rng,
                wants_choice(i),
                Input::Integer,
                Dom::Seen {
                    scale: 1.0,
                    gap: 1.0,
                    lo: 0.0,
                    hi: people as f64,
                },
                with_context(&ctx, question),
                format!("n = {people} → {c} = ?"),
                r(count, 1),
                &[r(people - count, 1), r(k, 1)],
                &around(count, &[1, -1, 2, -2, 5]),
                expl,
            )
            .with_figure(figure)
        }
    }
}

// ------------------------------------------------------------------ probability (shared)

/// A bag: counts per counter (in `COUNTERS` order, zeros skipped when written).
pub(crate) fn bag_text(bag: &[(usize, i64)]) -> String {
    bag.iter()
        .map(|(c, k)| format!("{k} {}", COUNTERS[*c]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `colours` different counters with distinct counts ≥ 1, total ≤ `max_total`.
pub(crate) fn random_bag<R: Rng + ?Sized>(
    rng: &mut R,
    colours: usize,
    max_count: i64,
    max_total: i64,
) -> Vec<(usize, i64)> {
    loop {
        let mut idx: Vec<usize> = (0..COUNTERS.len()).collect();
        idx.shuffle(rng);
        let mut counts: Vec<i64> = Vec::new();
        while counts.len() < colours {
            let c = rng.gen_range(1..=max_count);
            if !counts.contains(&c) {
                counts.push(c);
            }
        }
        if counts.iter().sum::<i64>() <= max_total {
            let mut bag: Vec<(usize, i64)> = idx[..colours].iter().copied().zip(counts).collect();
            bag.sort_unstable_by_key(|(c, _)| *c);
            return bag;
        }
    }
}

/// An event on one die (docs/API.md: the English forms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DieEv {
    Eq(i64),
    Even,
    Odd,
    Gt(i64),
    Lt(i64),
    Mult3,
    Not(i64),
    Any,
}

impl DieEv {
    pub fn holds(self, x: i64) -> bool {
        match self {
            DieEv::Eq(k) => x == k,
            DieEv::Even => x % 2 == 0,
            DieEv::Odd => x % 2 == 1,
            DieEv::Gt(k) => x > k,
            DieEv::Lt(k) => x < k,
            DieEv::Mult3 => x % 3 == 0,
            DieEv::Not(k) => x != k,
            DieEv::Any => (1..=6).contains(&x),
        }
    }

    pub fn count(self) -> i64 {
        (1..=6).filter(|x| self.holds(*x)).count() as i64
    }

    /// `[en, es, eu, ca, gl]` noun phrase ("an even number").
    pub fn phrase(self) -> [String; 5] {
        match self {
            DieEv::Eq(k) => [
                format!("a {k}"),
                format!("un {k}"),
                format!("{k} bat"),
                format!("un {k}"),
                format!("un {k}"),
            ],
            DieEv::Even => [
                "an even number".into(),
                "un número par".into(),
                "zenbaki bikoiti bat".into(),
                "un nombre parell".into(),
                "un número par".into(),
            ],
            DieEv::Odd => [
                "an odd number".into(),
                "un número impar".into(),
                "zenbaki bakoiti bat".into(),
                "un nombre senar".into(),
                "un número impar".into(),
            ],
            DieEv::Gt(k) => [
                format!("a number greater than {k}"),
                format!("un número mayor que {k}"),
                format!("{k} baino zenbaki handiago bat"),
                format!("un nombre més gran que {k}"),
                format!("un número maior ca {k}"),
            ],
            DieEv::Lt(k) => [
                format!("a number less than {k}"),
                format!("un número menor que {k}"),
                format!("{k} baino zenbaki txikiago bat"),
                format!("un nombre més petit que {k}"),
                format!("un número menor ca {k}"),
            ],
            DieEv::Mult3 => [
                "a multiple of 3".into(),
                "un múltiplo de 3".into(),
                "3ren multiplo bat".into(),
                "un múltiple de 3".into(),
                "un múltiplo de 3".into(),
            ],
            DieEv::Not(k) => [
                format!("a number that is not {k}"),
                format!("un número que no sea {k}"),
                format!("{k} ez den zenbaki bat"),
                format!("un nombre que no sigui {k}"),
                format!("un número que non sexa {k}"),
            ],
            DieEv::Any => [
                "a number from 1 to 6".into(),
                "un número del 1 al 6".into(),
                "1etik 6ra arteko zenbaki bat".into(),
                "un nombre de l’1 al 6".into(),
                "un número do 1 ao 6".into(),
            ],
        }
    }
}

fn die_setup() -> L10n {
    tr(
        "You roll a fair die.",
        "Lanzas un dado normal.",
        "Dado arrunt bat botatzen duzu.",
        "Llances un dau normal.",
        "Lanzas un dado normal.",
    )
}

fn coin_setup() -> L10n {
    tr(
        "You toss a fair coin.",
        "Lanzas una moneda.",
        "Txanpon bat botatzen duzu.",
        "Llances una moneda.",
        "Lanzas unha moeda.",
    )
}

fn bag_setup() -> L10n {
    tr(
        "A bag has these counters. You take one without looking.",
        "Una bolsa tiene estas fichas. Sacas una sin mirar.",
        "Poltsa batean fitxa hauek daude. Bat ateratzen duzu begiratu gabe.",
        "Una bossa té aquestes fitxes. En treus una sense mirar.",
        "Unha bolsa ten estas fichas. Sacas unha sen mirar.",
    )
}

/// "What is the probability of getting {ev}?" (or "How likely is it to get {ev}?").
fn get_question(ev: &[String; 5], likely: bool) -> L10n {
    let [en, es, eu, ca, gl] = ev;
    if likely {
        tr(
            format!("How likely is it to get {en}?"),
            format!("¿Qué probabilidad hay de sacar {es}?"),
            format!("Zenbateko probabilitatea dago {eu} ateratzeko?"),
            format!("Quina probabilitat hi ha de treure {ca}?"),
            format!("Que probabilidade hai de sacar {gl}?"),
        )
    } else {
        tr(
            format!("What is the probability of getting {en}?"),
            format!("¿Cuál es la probabilidad de sacar {es}?"),
            format!("Zein da {eu} ateratzeko probabilitatea?"),
            format!("Quina és la probabilitat de treure {ca}?"),
            format!("Cal é a probabilidade de sacar {gl}?"),
        )
    }
}

/// "What is the probability that it is {c}?" for a bag / a spinner label.
fn is_question(c: &str, likely: bool, spinner: bool) -> L10n {
    match (spinner, likely) {
        (false, false) => tr(
            format!("What is the probability that it is {c}?"),
            format!("¿Cuál es la probabilidad de que sea {c}?"),
            format!("Zein da {c} izateko probabilitatea?"),
            format!("Quina és la probabilitat que sigui {c}?"),
            format!("Cal é a probabilidade de que sexa {c}?"),
        ),
        (false, true) => tr(
            format!("How likely is it that it is {c}?"),
            format!("¿Qué probabilidad hay de que sea {c}?"),
            format!("Zenbateko probabilitatea dago {c} izateko?"),
            format!("Quina probabilitat hi ha que sigui {c}?"),
            format!("Que probabilidade hai de que sexa {c}?"),
        ),
        (true, false) => tr(
            format!("The spinner is spun once. What is the probability that it lands on {c}?"),
            format!("Se gira la ruleta una vez. ¿Cuál es la probabilidad de que caiga en {c}?"),
            format!("Erruleta behin biratzen da. Zein da {c} gainean gelditzeko probabilitatea?"),
            format!(
                "Es fa girar la ruleta una vegada. Quina és la probabilitat que s’aturi a {c}?"
            ),
            format!("Xírase a ruleta unha vez. Cal é a probabilidade de que pare en {c}?"),
        ),
        (true, true) => tr(
            format!("The spinner is spun once. How likely is it that it lands on {c}?"),
            format!("Se gira la ruleta una vez. ¿Qué probabilidad hay de que caiga en {c}?"),
            format!(
                "Erruleta behin biratzen da. Zenbateko probabilitatea dago {c} gainean gelditzeko?"
            ),
            format!(
                "Es fa girar la ruleta una vegada. Quina probabilitat hi ha que s’aturi a {c}?"
            ),
            format!("Xírase a ruleta unha vez. Que probabilidade hai de que pare en {c}?"),
        ),
    }
}

/// How the answer is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Fraction,
    Percent,
    Decimal,
}

fn form_tail(f: Form) -> L10n {
    match f {
        Form::Fraction => tr(
            "Write it as a fraction in lowest terms.",
            "Escríbela como fracción irreducible.",
            "Idatzi zatiki laburtezin gisa.",
            "Escriu-la com a fracció irreductible.",
            "Escríbea como fracción irredutible.",
        ),
        Form::Percent => tr(
            "Write it as a percentage.",
            "Escríbela como porcentaje.",
            "Idatzi ehuneko gisa.",
            "Escriu-la com a percentatge.",
            "Escríbea como porcentaxe.",
        ),
        Form::Decimal => tr(
            "Write it as a decimal.",
            "Escríbela como número decimal.",
            "Idatzi zenbaki hamartar gisa.",
            "Escriu-la com a nombre decimal.",
            "Escríbea como número decimal.",
        ),
    }
}

/// Which forms a probability can be written in.
fn form_for<R: Rng + ?Sized>(rng: &mut R, t: usize, p: Ratio) -> Form {
    let pct_ok = (p.num * 100) % p.den == 0;
    let dec_ok = decimal(p).is_some_and(|d| d.len() <= 5);
    match t {
        0 => Form::Fraction,
        1 => {
            if pct_ok && rng.gen_bool(0.3) {
                Form::Percent
            } else {
                Form::Fraction
            }
        }
        _ => match rng.gen_range(0..3) {
            1 if pct_ok => Form::Percent,
            2 if dec_ok => Form::Decimal,
            _ => Form::Fraction,
        },
    }
}

/// "P(🟦) = 5/10 = 1/2" in the right form, with the reason line.
#[allow(clippy::too_many_arguments)]
fn prob_answer<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    form: Form,
    prompt: L10n,
    expression: String,
    fav: i64,
    total: i64,
    reason: L10n,
    extra_mistakes: &[Ratio],
) -> Question {
    let p = r(fav, total);
    let line = simplify_line(fav, total);
    let mut ms: Vec<Ratio> = vec![
        r(fav, 1),
        r(fav, (total - fav).max(1)),
        r(total - fav, total),
    ];
    if fav > 0 {
        ms.push(r(total, fav));
    }
    ms.extend_from_slice(extra_mistakes);
    match form {
        Form::Fraction => {
            let expl = super::join(&reason, " ", &L10n::same(format!("P = {line}.")));
            ans_dom(
                rng,
                choice,
                Input::Fraction,
                Dom::Prob,
                prompt,
                expression,
                p,
                &ms,
                &over(total),
                expl,
            )
        }
        Form::Percent => {
            let pc = (p.num * 100 / p.den) as i64;
            let pp = pct(pc);
            let expl = super::join(
                &reason,
                " ",
                &tr(
                    format!("P = {line} = {}.", pp.en),
                    format!("P = {line} = {}.", pp.es),
                    format!("P = {line} = {}.", pp.eu),
                    format!("P = {line} = {}.", pp.ca),
                    format!("P = {line} = {}.", pp.gl),
                ),
            );
            let pms: Vec<Ratio> = vec![r(100 - pc, 1)];
            ans_dom(
                rng,
                choice,
                Input::Integer,
                Dom::Prob,
                prompt,
                expression,
                r(pc, 1),
                &pms,
                &around(pc, &[5, -5, 10, -10, 20]),
                expl,
            )
        }
        Form::Decimal => {
            let d = decimal(p).unwrap_or_default();
            let expl = super::join(&reason, " ", &L10n::same(format!("P = {line} = {d}.")));
            let fb: Vec<Ratio> = over(total)
                .into_iter()
                .filter(|x| decimal(*x).is_some())
                .collect();
            ans_dom(
                rng,
                choice,
                Input::Decimal,
                Dom::Prob,
                prompt,
                expression,
                p,
                &ms,
                &fb,
                expl,
            )
        }
    }
}

/// A likelihood choice question (choices: all five keys, in order).
fn likelihood_q(prompt: L10n, expression: String, p: Ratio, reason: L10n) -> Question {
    let key = likelihood_of(p);
    let label = likelihood_label(key).unwrap();
    let ps = ratio_str(p);
    let tail = tr(
        format!("P = {ps}: {}.", label.en.to_lowercase()),
        format!("P = {ps}: {}.", label.es.to_lowercase()),
        format!("P = {ps}: {}.", label.eu.to_lowercase()),
        format!("P = {ps}: {}.", label.ca.to_lowercase()),
        format!("P = {ps}: {}.", label.gl.to_lowercase()),
    );
    choice_q(
        prompt,
        expression,
        LIKELIHOOD.iter().map(|s| s.to_string()).collect(),
        key.to_string(),
        Some(super::join(&reason, " ", &tail)),
    )
}

/// Why a die event has its probability: the favourable faces out of 6.
fn die_reason(ev: DieEv) -> L10n {
    let faces: Vec<String> = (1..=6)
        .filter(|x| ev.holds(*x))
        .map(|x| x.to_string())
        .collect();
    let fav = faces.len();
    let [en, es, eu, ca, gl] = ev.phrase();
    if fav == 0 {
        return tr(
            format!("A die only has the numbers 1 to 6, so it can never give {en}: 0 of 6."),
            format!("Un dado solo tiene los números del 1 al 6, así que nunca puede salir {es}: 0 de 6."),
            format!("Dado batek 1etik 6ra arteko zenbakiak baino ez ditu; beraz, ezin da inoiz atera {eu}: 6tik 0."),
            format!("Un dau només té els nombres de l’1 al 6, així que mai no pot sortir {ca}: 0 de 6."),
            format!("Un dado só ten os números do 1 ao 6, así que nunca pode saír {gl}: 0 de 6."),
        );
    }
    let fs = faces.join(", ");
    tr(
        format!("The 6 faces are equally likely and {fav} of them give {en}: {fs}."),
        format!("Las 6 caras son igual de probables y {fav} dan {es}: {fs}."),
        format!("6 aldeek aukera berdina dute, eta horietatik {fav}ek ematen dute {eu}: {fs}."),
        format!("Les 6 cares són igual de probables i {fav} donen {ca}: {fs}."),
        format!("As 6 caras son igual de probables e {fav} dan {gl}: {fs}."),
    )
}

// ------------------------------------------------------------------ probability_basic

pub(super) fn probability_basic<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let likely = t == 0 && choice;
    let source = match t {
        0 => rng.gen_range(0..3),
        1 => rng.gen_range(0..4),
        _ => rng.gen_range(1..4),
    };
    match source {
        // Die (or, on the easiest level, sometimes a coin).
        0 => {
            if t == 0 && rng.gen_bool(0.25) {
                let heads = rng.gen_bool(0.5);
                let face = if heads {
                    ["heads", "cara", "aurkia", "cara", "cara"]
                } else {
                    ["tails", "cruz", "ifrentzua", "creu", "cruz"]
                };
                let ev = face.map(String::from);
                let prompt = super::join(&coin_setup(), " ", &get_question(&ev, likely));
                let expression = format!("{COIN} → P = ?");
                let reason = tr(
                    format!(
                        "A coin has 2 equally likely sides and 1 of them is {}.",
                        face[0]
                    ),
                    format!(
                        "Una moneda tiene 2 caras igual de probables y 1 es {}.",
                        face[1]
                    ),
                    format!(
                        "Txanponak aukera berdineko 2 alde ditu, eta horietako 1 da {}.",
                        face[2]
                    ),
                    format!(
                        "Una moneda té 2 cares igual de probables i 1 és {}.",
                        face[3]
                    ),
                    format!(
                        "Unha moeda ten 2 caras igual de probables e 1 é {}.",
                        face[4]
                    ),
                );
                if likely {
                    return likelihood_q(prompt, expression, r(1, 2), reason);
                }
                let prompt = super::join(&prompt, " ", &form_tail(Form::Fraction));
                return prob_answer(
                    rng,
                    choice,
                    Form::Fraction,
                    prompt,
                    expression,
                    1,
                    2,
                    reason,
                    &[],
                );
            }
            let ev = match (t, rng.gen_range(0..6)) {
                (0, 0) => DieEv::Eq(7),
                (0, 1) => DieEv::Any,
                (0, 2) => DieEv::Even,
                (0, 3) => DieEv::Odd,
                (0, _) => DieEv::Eq(rng.gen_range(1..=6)),
                (_, 0) => DieEv::Gt(rng.gen_range(2..=4)),
                (_, 1) => DieEv::Lt(rng.gen_range(3..=5)),
                (_, 2) => DieEv::Mult3,
                (_, 3) => DieEv::Not(rng.gen_range(1..=6)),
                (_, 4) => DieEv::Even,
                _ => DieEv::Odd,
            };
            let fav = ev.count();
            let p = r(fav, 6);
            let ph = ev.phrase();
            let reason = die_reason(ev);
            if likely {
                let prompt = super::join(&die_setup(), " ", &get_question(&ph, true));
                return likelihood_q(prompt, format!("{DIE} → P = ?"), p, reason);
            }
            let form = form_for(rng, t, p);
            let expression = if form == Form::Percent {
                format!("{DIE} → P = ?%")
            } else {
                format!("{DIE} → P = ?")
            };
            let prompt = super::join(
                &super::join(&die_setup(), " ", &get_question(&ph, false)),
                " ",
                &form_tail(form),
            );
            prob_answer(rng, choice, form, prompt, expression, fav, 6, reason, &[])
        }
        // Bag of counters.
        1 | 2 => {
            let colours = match t {
                0 => 2,
                1 => rng.gen_range(2..=3),
                _ => rng.gen_range(3..=4),
            };
            let max_count = if t == 0 { 5 } else { 8 };
            let (bag, asked, fav, total) = loop {
                let mut bag = random_bag(rng, colours, max_count, 20);
                let total: i64 = bag.iter().map(|b| b.1).sum();
                // The asked counter (on the easiest level sometimes one not in the bag, or a bag
                // of one kind only).
                let (asked, fav) = if likely && rng.gen_bool(0.3) {
                    if rng.gen_bool(0.5) {
                        let missing = (0..COUNTERS.len())
                            .find(|c| bag.iter().all(|b| b.0 != *c))
                            .unwrap();
                        (missing, 0)
                    } else {
                        bag.truncate(1);
                        (bag[0].0, bag[0].1)
                    }
                } else {
                    let b = bag[rng.gen_range(0..bag.len())];
                    (b.0, b.1)
                };
                let total = if bag.len() == 1 { bag[0].1 } else { total };
                if !likely || likelihood_ok(r(fav, total)) {
                    break (bag, asked, fav, total);
                }
            };
            let c = COUNTERS[asked];
            let expression = format!("{} → P({c}) = ?", bag_text(&bag));
            let reason = tr(
                format!("There are {total} counters and {fav} of them are {c}."),
                format!("Hay {total} fichas y {fav} son {c}."),
                format!("{total} fitxa daude, eta horietatik {fav} dira {c}."),
                format!("Hi ha {total} fitxes i {fav} són {c}."),
                format!("Hai {total} fichas e {fav} son {c}."),
            );
            if likely {
                let prompt = super::join(&bag_setup(), " ", &is_question(c, true, false));
                return likelihood_q(prompt, expression, r(fav, total), reason);
            }
            let form = form_for(rng, t, r(fav, total));
            let expression = if form == Form::Percent {
                format!("{} → P({c}) = ?%", bag_text(&bag))
            } else {
                expression
            };
            let prompt = super::join(
                &super::join(&bag_setup(), " ", &is_question(c, false, false)),
                " ",
                &form_tail(form),
            );
            prob_answer(
                rng,
                choice,
                form,
                prompt,
                expression,
                fav,
                total,
                reason,
                &[],
            )
        }
        // Spinner.
        _ => {
            let (sectors, c, deg, equal, fav, total) = loop {
                let (sectors, labels): (Vec<Sector>, Vec<String>) = if t < 2 || rng.gen_bool(0.4) {
                    let parts = *[3, 4, 5, 6, 8].choose(rng).unwrap();
                    let numbers = rng.gen_bool(0.4);
                    let kinds = rng.gen_range(2..=3usize.min(parts as usize - 1));
                    let names: Vec<String> = if numbers {
                        (1..=kinds).map(|x| x.to_string()).collect()
                    } else {
                        let mut c: Vec<&str> = COUNTERS.to_vec();
                        c.shuffle(rng);
                        c[..kinds].iter().map(|s| s.to_string()).collect()
                    };
                    // Every name at least once.
                    let mut ls: Vec<String> = names.clone();
                    while ls.len() < parts as usize {
                        ls.push(names[rng.gen_range(0..kinds)].clone());
                    }
                    ls.shuffle(rng);
                    let a = 360 / parts;
                    (ls.iter().map(|l| sector(l, a, None)).collect(), names)
                } else {
                    // Unequal sectors: angles in eighths or twelfths.
                    let units = *[8, 12].choose(rng).unwrap();
                    let parts = rng.gen_range(3..=4);
                    let us = partition(rng, units, parts);
                    let mut c: Vec<&str> = COUNTERS.to_vec();
                    c.shuffle(rng);
                    (
                        us.iter()
                            .zip(&c)
                            .map(|(u, l)| {
                                sector(l, u * 360 / units, Some(format!("{}°", u * 360 / units)))
                            })
                            .collect(),
                        c[..parts].iter().map(|s| s.to_string()).collect(),
                    )
                };
                let c = labels[rng.gen_range(0..labels.len())].clone();
                // The asked label's sectors never carry a text.
                let sectors: Vec<Sector> = sectors
                    .into_iter()
                    .map(|s| Sector {
                        text: if s.label == c { None } else { s.text },
                        ..s
                    })
                    .collect();
                let deg: i64 = sectors
                    .iter()
                    .filter(|s| s.label == c)
                    .map(|s| s.angle)
                    .sum();
                let equal = sectors.iter().all(|s| s.angle == sectors[0].angle);
                let (fav, total) = if equal {
                    (
                        sectors.iter().filter(|s| s.label == c).count() as i64,
                        sectors.len() as i64,
                    )
                } else {
                    (deg, 360)
                };
                if !likely || likelihood_ok(r(fav, total)) {
                    break (sectors, c, deg, equal, fav, total);
                }
            };
            let figure = Figure::PieChart {
                sectors,
                spinner: true,
            };
            let expression = format!("P({c}) = ?");
            let reason = if equal {
                tr(
                    format!("{fav} of the {total} equal sectors are {c}."),
                    format!("{fav} de los {total} sectores iguales son {c}."),
                    format!("{total} sektore berdinetatik {fav} dira {c}."),
                    format!("{fav} dels {total} sectors iguals són {c}."),
                    format!("{fav} dos {total} sectores iguais son {c}."),
                )
            } else {
                tr(
                    format!("The sectors of {c} add up to {deg}° of 360°."),
                    format!("Los sectores de {c} suman {deg}° de 360°."),
                    format!("{c} sektoreen batura 360°-tik {deg}° da."),
                    format!("Els sectors de {c} sumen {deg}° de 360°."),
                    format!("Os sectores de {c} suman {deg}° de 360°."),
                )
            };
            if likely {
                let prompt = is_question(&c, true, true);
                return likelihood_q(prompt, expression, r(fav, total), reason).with_figure(figure);
            }
            let form = form_for(rng, t, r(fav, total));
            let expression = if form == Form::Percent {
                format!("P({c}) = ?%")
            } else {
                expression
            };
            let prompt = super::join(&is_question(&c, false, true), " ", &form_tail(form));
            prob_answer(
                rng,
                choice,
                form,
                prompt,
                expression,
                fav,
                total,
                reason,
                &[],
            )
            .with_figure(figure)
        }
    }
}

// ------------------------------------------------------------------ combined_events

/// Experiments: (expression, number of outcomes, setup sentence).
pub(crate) fn experiment(kind: &str) -> (i64, L10n) {
    match kind {
        "🪙 🪙" => (
            4,
            tr(
                "You toss two coins.",
                "Lanzas dos monedas.",
                "Bi txanpon botatzen dituzu.",
                "Llances dues monedes.",
                "Lanzas dúas moedas.",
            ),
        ),
        "🪙 🎲" => (
            12,
            tr(
                "You toss a coin and roll a die.",
                "Lanzas una moneda y un dado.",
                "Txanpon bat eta dado bat botatzen dituzu.",
                "Llances una moneda i un dau.",
                "Lanzas unha moeda e un dado.",
            ),
        ),
        "🎲 🎲" => (
            36,
            tr(
                "You roll two dice.",
                "Lanzas dos dados.",
                "Bi dado botatzen dituzu.",
                "Llances dos daus.",
                "Lanzas dous dados.",
            ),
        ),
        "🪙 🪙 🪙" => (
            8,
            tr(
                "You toss three coins.",
                "Lanzas tres monedas.",
                "Hiru txanpon botatzen dituzu.",
                "Llances tres monedes.",
                "Lanzas tres moedas.",
            ),
        ),
        _ => (
            24,
            tr(
                "You toss two coins and roll a die.",
                "Lanzas dos monedas y un dado.",
                "Bi txanpon eta dado bat botatzen dituzu.",
                "Llances dues monedes i un dau.",
                "Lanzas dúas moedas e un dado.",
            ),
        ),
    }
}

/// All experiments used by `combined_events` (expression form).
pub(crate) const EXPERIMENTS: [&str; 5] = ["🪙 🪙", "🪙 🎲", "🎲 🎲", "🪙 🪙 🪙", "🪙 🪙 🎲"];

/// `2 × 6 = 12` for an experiment.
pub(crate) fn outcomes_line(kind: &str) -> String {
    let parts: Vec<&str> = kind
        .split(' ')
        .map(|p| if p == COIN { "2" } else { "6" })
        .collect();
    format!("{} = {}", parts.join(" × "), experiment(kind).0)
}

fn prob_q_tail() -> L10n {
    form_tail(Form::Fraction)
}

pub(super) fn combined_events<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(1..4),
        _ => rng.gen_range(2..5),
    };
    match form {
        // How many outcomes.
        0 => {
            let kind = *EXPERIMENTS.choose(rng).unwrap();
            let (n_out, setup) = experiment(kind);
            let prompt = super::join(
                &setup,
                " ",
                &tr(
                    "How many different outcomes are possible?",
                    "¿Cuántos resultados distintos son posibles?",
                    "Zenbat emaitza desberdin daude?",
                    "Quants resultats diferents són possibles?",
                    "Cantos resultados distintos son posibles?",
                ),
            );
            let line = outcomes_line(kind);
            let expl = tr(
                format!("Each outcome of one part goes with each outcome of the others, so multiply: {line}."),
                format!("Cada resultado de una parte va con cada resultado de las otras, así que multiplica: {line}."),
                format!("Zati baten emaitza bakoitza besteen emaitza bakoitzarekin doa; beraz, biderkatu: {line}."),
                format!("Cada resultat d’una part va amb cada resultat de les altres, així que multiplica: {line}."),
                format!("Cada resultado dunha parte vai con cada resultado das outras, así que multiplica: {line}."),
            );
            let added: i64 = kind.split(' ').map(|p| if p == COIN { 2 } else { 6 }).sum();
            ans_q(
                rng,
                choice,
                Input::Integer,
                prompt,
                format!("{kind} → n = ?"),
                r(n_out, 1),
                &[r(added, 1), r(n_out / 2, 1), r(n_out * 2, 1)],
                &around(n_out, &[2, -2, 4, 6]),
                expl,
            )
        }
        // Coin and die: heads and an event.
        1 => {
            let heads = rng.gen_bool(0.5);
            let face = if heads {
                ["heads", "cara", "aurkia", "cara", "cara"]
            } else {
                ["tails", "cruz", "ifrentzua", "creu", "cruz"]
            };
            let ev = match rng.gen_range(0..4) {
                0 => DieEv::Eq(rng.gen_range(1..=6)),
                1 => DieEv::Even,
                2 => DieEv::Gt(rng.gen_range(2..=4)),
                _ => DieEv::Odd,
            };
            let ph = ev.phrase();
            let both: [String; 5] = [
                format!("{} and {}", face[0], ph[0]),
                format!("{} y {}", face[1], ph[1]),
                format!("{} eta {}", face[2], ph[2]),
                format!("{} i {}", face[3], ph[3]),
                format!("{} e {}", face[4], ph[4]),
            ];
            let (_, setup) = experiment("🪙 🎲");
            let prompt = super::join(
                &super::join(&setup, " ", &get_question(&both, false)),
                " ",
                &prob_q_tail(),
            );
            let fav = ev.count();
            let p = r(fav, 12);
            let pd = ratio_str(r(fav, 6));
            let line = format!("1/2 × {pd} = {}", ratio_str(p));
            let expl = tr(
                format!("P({}) = 1/2 and P({}) = {pd}. The coin and the die are independent, so multiply: {line}.", face[0], ph[0]),
                format!("P({}) = 1/2 y P({}) = {pd}. La moneda y el dado son independientes, así que multiplica: {line}.", face[1], ph[1]),
                format!("P({}) = 1/2 eta P({}) = {pd}. Txanpona eta dadoa independenteak dira; beraz, biderkatu: {line}.", face[2], ph[2]),
                format!("P({}) = 1/2 i P({}) = {pd}. La moneda i el dau són independents, així que multiplica: {line}.", face[3], ph[3]),
                format!("P({}) = 1/2 e P({}) = {pd}. A moeda e o dado son independentes, así que multiplica: {line}.", face[4], ph[4]),
            );
            let added = eval_add(r(1, 2), r(fav, 6));
            ans_dom(
                rng,
                choice,
                Input::Fraction,
                Dom::Prob,
                prompt,
                format!("{COIN} {DIE} → P = ?"),
                p,
                &[added, r(fav, 1), r(fav, 6), r(fav + 1, 12)],
                &over(12),
                expl,
            )
        }
        // Two dice, or two coins.
        2 => {
            if rng.gen_bool(0.3) {
                let (ph, fav, total, three) = match rng.gen_range(0..4) {
                    0 => (
                        [
                            "two heads",
                            "dos caras",
                            "bi aurki",
                            "dues cares",
                            "dúas caras",
                        ],
                        1,
                        4,
                        false,
                    ),
                    1 => (
                        [
                            "two tails",
                            "dos cruces",
                            "bi ifrentzu",
                            "dues creus",
                            "dúas cruces",
                        ],
                        1,
                        4,
                        false,
                    ),
                    2 => (
                        [
                            "one head and one tail",
                            "una cara y una cruz",
                            "aurki bat eta ifrentzu bat",
                            "una cara i una creu",
                            "unha cara e unha cruz",
                        ],
                        2,
                        4,
                        false,
                    ),
                    _ => (
                        [
                            "three heads",
                            "tres caras",
                            "hiru aurki",
                            "tres cares",
                            "tres caras",
                        ],
                        1,
                        8,
                        true,
                    ),
                };
                let kind = if three { "🪙 🪙 🪙" } else { "🪙 🪙" };
                let (_, setup) = experiment(kind);
                let ev = ph.map(String::from);
                let prompt = super::join(
                    &super::join(&setup, " ", &get_question(&ev, false)),
                    " ",
                    &prob_q_tail(),
                );
                let list = if three {
                    "HHH, HHT, HTH, HTT, THH, THT, TTH, TTT".to_string()
                } else {
                    "HH, HT, TH, TT".to_string()
                };
                let line = simplify_line(fav, total);
                let expl = tr(
                    format!("The outcomes are {list} (H = heads, T = tails): {fav} of {total}. P = {line}."),
                    format!("Los resultados son {list} (H = cara, T = cruz): {fav} de {total}. P = {line}."),
                    format!("Emaitzak hauek dira: {list} (H = aurkia, T = ifrentzua): {total}tik {fav}. P = {line}."),
                    format!("Els resultats són {list} (H = cara, T = creu): {fav} de {total}. P = {line}."),
                    format!("Os resultados son {list} (H = cara, T = cruz): {fav} de {total}. P = {line}."),
                );
                let ms = if three {
                    vec![r(1, 2), r(3, 2), r(1, 6), r(1, 3)]
                } else {
                    vec![r(1, 2), r(1, 1), r(1, 3), r(1, 4)]
                };
                return ans_dom(
                    rng,
                    choice,
                    Input::Fraction,
                    Dom::Prob,
                    prompt,
                    format!("{kind} → P = ?"),
                    r(fav, total),
                    &ms,
                    &over(total),
                    expl,
                );
            }
            let (ev_text, fav, expl_line, added): ([String; 5], i64, String, Option<Ratio>) =
                match rng.gen_range(0..if t == 1 { 2 } else { 3 }) {
                    0 => {
                        let ev = match rng.gen_range(0..4) {
                            0 => DieEv::Eq(rng.gen_range(1..=6)),
                            1 => DieEv::Even,
                            2 => DieEv::Gt(rng.gen_range(3..=4)),
                            _ => DieEv::Mult3,
                        };
                        let ph = ev.phrase();
                        let c = ev.count();
                        let p1 = ratio_str(r(c, 6));
                        let p = r(c * c, 36);
                        (
                            [
                                format!("{} on both dice", ph[0]),
                                format!("{} en los dos dados", ph[1]),
                                format!("{} bi dadoetan", ph[2]),
                                format!("{} als dos daus", ph[3]),
                                format!("{} nos dous dados", ph[4]),
                            ],
                            c * c,
                            format!("{p1} × {p1} = {}", ratio_str(p)),
                            Some(eval_add(r(c, 6), r(c, 6))),
                        )
                    }
                    1 => (
                        [
                            "the same number on both dice".into(),
                            "el mismo número en los dos dados".into(),
                            "zenbaki bera bi dadoetan".into(),
                            "el mateix nombre als dos daus".into(),
                            "o mesmo número nos dous dados".into(),
                        ],
                        6,
                        "(1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6): 6/36 = 1/6".into(),
                        Some(r(1, 36)),
                    ),
                    _ => {
                        let s = rng.gen_range(3..=11);
                        let pairs: Vec<String> = (1..=6)
                            .filter(|a| (1..=6).contains(&(s - a)))
                            .map(|a| format!("({a}, {})", s - a))
                            .collect();
                        let c = pairs.len() as i64;
                        (
                            [
                                format!("a total of {s}"),
                                format!("una suma de {s}"),
                                format!("guztira {s}"),
                                format!("una suma de {s}"),
                                format!("unha suma de {s}"),
                            ],
                            c,
                            format!("{}: {}", pairs.join(", "), simplify_line(c, 36)),
                            None,
                        )
                    }
                };
            let (_, setup) = experiment("🎲 🎲");
            let prompt = super::join(
                &super::join(&setup, " ", &get_question(&ev_text, false)),
                " ",
                &prob_q_tail(),
            );
            let expl = tr(
                format!("There are 6 × 6 = 36 equally likely outcomes. {expl_line}."),
                format!("Hay 6 × 6 = 36 resultados igual de probables. {expl_line}."),
                format!("6 × 6 = 36 emaitza daude, guztiak aukera berdinekoak. {expl_line}."),
                format!("Hi ha 6 × 6 = 36 resultats igual de probables. {expl_line}."),
                format!("Hai 6 × 6 = 36 resultados igual de probables. {expl_line}."),
            );
            let mut ms: Vec<Ratio> = added.into_iter().collect();
            ms.extend([r(fav, 1), r(fav, 6), r(fav, 12)]);
            ans_dom(
                rng,
                choice,
                Input::Fraction,
                Dom::Prob,
                prompt,
                format!("{DIE} {DIE} → P = ?"),
                r(fav, 36),
                &ms,
                &over(36)
                    .into_iter()
                    .filter(|x| x.den <= 12)
                    .collect::<Vec<_>>(),
                expl,
            )
        }
        // One counter: A or B (mutually exclusive, add).
        3 => {
            let colours = rng.gen_range(3..=4);
            let bag = random_bag(rng, colours, 8, 20);
            let total: i64 = bag.iter().map(|b| b.1).sum();
            let mut pick: Vec<(usize, i64)> = bag.clone();
            pick.shuffle(rng);
            let (a, b) = (pick[0], pick[1]);
            let (ca, cb) = (COUNTERS[a.0], COUNTERS[b.0]);
            let fav = a.1 + b.1;
            let prompt = super::join(
                &super::join(
                    &bag_setup(),
                    " ",
                    &tr(
                        format!("What is the probability that it is {ca} or {cb}?"),
                        format!("¿Cuál es la probabilidad de que sea {ca} o {cb}?"),
                        format!("Zein da {ca} edo {cb} izateko probabilitatea?"),
                        format!("Quina és la probabilitat que sigui {ca} o {cb}?"),
                        format!("Cal é a probabilidade de que sexa {ca} ou {cb}?"),
                    ),
                ),
                " ",
                &prob_q_tail(),
            );
            let line = format!(
                "{}/{total} + {}/{total} = {}",
                a.1,
                b.1,
                simplify_line(fav, total)
            );
            let expl = tr(
                format!("A counter cannot be {ca} and {cb} at the same time, so add: {line}."),
                format!("Una ficha no puede ser {ca} y {cb} a la vez, así que suma: {line}."),
                format!("Fitxa bat ezin da {ca} eta {cb} izan aldi berean; beraz, batu: {line}."),
                format!("Una fitxa no pot ser {ca} i {cb} alhora, així que suma: {line}."),
                format!("Unha ficha non pode ser {ca} e {cb} á vez, así que suma: {line}."),
            );
            let mult = r(a.1 * b.1, total * total);
            ans_dom(
                rng,
                choice,
                Input::Fraction,
                Dom::Prob,
                prompt,
                format!("{} → P = ?", bag_text(&bag)),
                r(fav, total),
                &[mult, r(fav, 1), r(total - fav, total), r(fav, total * 2)],
                &over(total),
                expl,
            )
        }
        // Two counters, with or without replacement.
        _ => {
            let bag = random_bag(rng, 2, 7, 12);
            let total: i64 = bag.iter().map(|b| b.1).sum();
            let (c, k) = loop {
                let b = bag[rng.gen_range(0..2)];
                if b.1 >= 2 {
                    break (COUNTERS[b.0], b.1);
                }
            };
            let with = rng.gen_bool(0.5);
            let setup = if with {
                tr(
                    "A bag has these counters. You take one, put it back, and take another one.",
                    "Una bolsa tiene estas fichas. Sacas una, la devuelves y sacas otra.",
                    "Poltsa batean fitxa hauek daude. Bat ateratzen duzu, itzuli egiten duzu eta beste bat ateratzen duzu.",
                    "Una bossa té aquestes fitxes. En treus una, la tornes a posar i en treus una altra.",
                    "Unha bolsa ten estas fichas. Sacas unha, devólvela e sacas outra.",
                )
            } else {
                tr(
                    "A bag has these counters. You take two, one after the other, without putting the first one back.",
                    "Una bolsa tiene estas fichas. Sacas dos, una detrás de otra, sin devolver la primera.",
                    "Poltsa batean fitxa hauek daude. Bi ateratzen dituzu, bata bestearen atzetik, lehenengoa itzuli gabe.",
                    "Una bossa té aquestes fitxes. En treus dues, una darrere l’altra, sense tornar a posar la primera.",
                    "Unha bolsa ten estas fichas. Sacas dúas, unha detrás doutra, sen devolver a primeira.",
                )
            };
            let question = tr(
                format!("What is the probability that both are {c}?"),
                format!("¿Cuál es la probabilidad de que las dos sean {c}?"),
                format!("Zein da biak {c} izateko probabilitatea?"),
                format!("Quina és la probabilitat que totes dues siguin {c}?"),
                format!("Cal é a probabilidade de que as dúas sexan {c}?"),
            );
            let prompt = super::join(&super::join(&setup, " ", &question), " ", &prob_q_tail());
            let p_with = r(k * k, total * total);
            let p_without = r(k * (k - 1), total * (total - 1));
            let (ans, other, line) = if with {
                (
                    p_with,
                    p_without,
                    format!("{k}/{total} × {k}/{total} = {}", ratio_str(p_with)),
                )
            } else {
                (
                    p_without,
                    p_with,
                    format!(
                        "{k}/{total} × {}/{} = {}",
                        k - 1,
                        total - 1,
                        ratio_str(p_without)
                    ),
                )
            };
            let expl = if with {
                tr(
                    format!("The counter goes back, so the second draw is like the first: {line}."),
                    format!("La ficha vuelve a la bolsa, así que la segunda extracción es como la primera: {line}."),
                    format!("Fitxa poltsara itzultzen da; beraz, bigarren ateraldia lehenengoa bezalakoa da: {line}."),
                    format!("La fitxa torna a la bossa, així que la segona extracció és com la primera: {line}."),
                    format!("A ficha volve á bolsa, así que a segunda extracción é coma a primeira: {line}."),
                )
            } else {
                tr(
                    format!("After the first {c}, there is one {c} less and one counter less: {line}."),
                    format!("Después del primer {c}, queda un {c} menos y una ficha menos: {line}."),
                    format!("Lehenengo {c} atera ondoren, {c} bat gutxiago eta fitxa bat gutxiago geratzen dira: {line}."),
                    format!("Després del primer {c}, queda un {c} menys i una fitxa menys: {line}."),
                    format!("Despois do primeiro {c}, queda un {c} menos e unha ficha menos: {line}."),
                )
            };
            ans_dom(
                rng,
                choice,
                Input::Fraction,
                Dom::Prob,
                prompt,
                format!("{} → P = ?", bag_text(&bag)),
                ans,
                &[other, eval_add(r(k, total), r(k, total)), r(k, total)],
                &over(total * total)
                    .into_iter()
                    .filter(|x| x.den <= 20)
                    .collect::<Vec<_>>(),
                expl,
            )
        }
    }
}

fn eval_add(a: Ratio, b: Ratio) -> Ratio {
    crate::diagnosis::eval::add(a, b).unwrap_or(a)
}
