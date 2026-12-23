//! Question generators, one per skill key. Difficulty ramps up within a session
//! (first questions easy, last ones hardest) and numeric / multiple-choice questions are mixed.

pub use crate::answer::Input;
use crate::figure::Figure;
use crate::l10n::L10n;
use crate::session_rules::SessionRules;
use crate::word_problems;
use rand::seq::SliceRandom;
use rand::Rng;

pub(crate) mod extra;
mod interactive;
pub(crate) mod linprog;
#[cfg(test)]
mod tests_extra;
#[cfg(test)]
mod tests_linprog;
#[cfg(test)]
mod tests_triangles;
#[cfg(test)]
mod tests_w12;
#[cfg(test)]
mod tests_w13;
#[cfg(test)]
mod tests_w14;
#[cfg(test)]
mod tests_w15;
#[cfg(test)]
mod tests_w16;
#[cfg(test)]
mod tests_w17;
#[cfg(test)]
mod tests_w18;
pub(crate) mod triangles;
mod world10;
mod world11;
pub(crate) mod world12;
pub(crate) mod world13;
pub(crate) mod world14;
pub(crate) mod world15;
pub(crate) mod world16;
pub(crate) mod world17;
pub(crate) mod world18;
mod world4;
mod world5;
mod world6;
mod world7;
mod world8;
mod world9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Numeric,
    Choice,
    /// Interactive kinds (cycle 21), see `crate::interactive`.
    Match,
    Order,
    NumberLine,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Numeric => "numeric",
            Kind::Choice => "choice",
            Kind::Match => crate::interactive::MATCH,
            Kind::Order => crate::interactive::ORDER,
            Kind::NumberLine => crate::interactive::NUMBER_LINE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Question {
    pub kind: Kind,
    pub prompt: L10n,
    pub expression: String,
    /// Choice questions: the options. Interactive questions (cycle 21): the encoded structured
    /// data (see `crate::interactive`), never sent as `choices`.
    pub choices: Option<Vec<String>>,
    pub answer: String,
    pub explanation: Option<L10n>,
    /// Which keys the UI should offer.
    pub input: Input,
    /// Server-side only: a correct answer must be fully reduced (`2/3`, not `4/6`).
    pub lowest_terms: bool,
    /// Drawing shown with the question (world 8).
    pub figure: Option<Figure>,
    /// Server-side only: numeric tolerance (decimal string), see docs/API.md.
    pub tolerance: Option<String>,
}

impl Question {
    /// Require the answer in lowest terms.
    fn lowest(mut self) -> Self {
        self.lowest_terms = true;
        self
    }

    /// Attach a figure.
    fn with_figure(mut self, f: Figure) -> Self {
        self.figure = Some(f);
        self
    }

    /// Accept numbers within `tol` of the answer.
    fn with_tolerance(mut self, tol: impl Into<String>) -> Self {
        self.tolerance = Some(tol.into());
        self
    }
}

/// Questions per practice session.
pub const QUESTIONS_PER_SESSION: usize = 10;

const MINUS: &str = "\u{2212}";

mod prompts {
    use crate::l10n::L10n;
    pub fn solve() -> L10n {
        L10n::new("Solve", "Resuelve", "Ebatzi", "Resol", "Resolve")
    }
    pub fn how_many_stars() -> L10n {
        L10n::new(
            "How many stars are there?",
            "¿Cuántas estrellas hay?",
            "Zenbat izar daude?",
            "Quantes estrelles hi ha?",
            "Cantas estrelas hai?",
        )
    }
    pub fn next_number() -> L10n {
        L10n::new(
            "Which number comes next?",
            "¿Qué número va después?",
            "Zein zenbaki dator ondoren?",
            "Quin nombre va després?",
            "Que número vai despois?",
        )
    }
    pub fn previous_number() -> L10n {
        L10n::new(
            "Which number comes before?",
            "¿Qué número va antes?",
            "Zein zenbaki dago aurretik?",
            "Quin nombre va abans?",
            "Que número vai antes?",
        )
    }
    pub fn between_number() -> L10n {
        L10n::new(
            "Which number is in between?",
            "¿Qué número está en medio?",
            "Zein zenbaki dago tartean?",
            "Quin nombre hi ha al mig?",
            "Que número está no medio?",
        )
    }
    pub fn compare_sign() -> L10n {
        L10n::new(
            "Choose the correct sign: <, > or =",
            "Elige el signo correcto: <, > o =",
            "Aukeratu ikur zuzena: <, > edo =",
            "Tria el signe correcte: <, > o =",
            "Escolle o signo correcto: <, > ou =",
        )
    }
    pub fn biggest() -> L10n {
        L10n::new(
            "Which number is the biggest?",
            "¿Cuál es el número mayor?",
            "Zein da zenbakirik handiena?",
            "Quin és el nombre més gran?",
            "Cal é o número maior?",
        )
    }
    pub fn smallest() -> L10n {
        L10n::new(
            "Which number is the smallest?",
            "¿Cuál es el número menor?",
            "Zein da zenbakirik txikiena?",
            "Quin és el nombre més petit?",
            "Cal é o número menor?",
        )
    }
    pub fn tens() -> L10n {
        L10n::new(
            "How many tens does this number have?",
            "¿Cuántas decenas tiene este número?",
            "Zenbat hamarreko ditu zenbaki honek?",
            "Quantes desenes té aquest nombre?",
            "Cantas decenas ten este número?",
        )
    }
    pub fn ones() -> L10n {
        L10n::new(
            "How many ones does this number have?",
            "¿Cuántas unidades tiene este número?",
            "Zenbat unitate ditu zenbaki honek?",
            "Quantes unitats té aquest nombre?",
            "Cantas unidades ten este número?",
        )
    }
    pub fn hundreds() -> L10n {
        L10n::new(
            "How many hundreds does this number have?",
            "¿Cuántas centenas tiene este número?",
            "Zenbat ehuneko ditu zenbaki honek?",
            "Quantes centenes té aquest nombre?",
            "Cantas centenas ten este número?",
        )
    }
    pub fn sequence() -> L10n {
        L10n::new(
            "Complete the sequence",
            "Completa la serie",
            "Osatu segida",
            "Completa la sèrie",
            "Completa a serie",
        )
    }
    pub fn missing() -> L10n {
        L10n::new(
            "Which number is missing?",
            "¿Qué número falta?",
            "Zein zenbaki falta da?",
            "Quin nombre falta?",
            "Que número falta?",
        )
    }
    pub fn remainder() -> L10n {
        L10n::new(
            "What is the remainder?",
            "¿Cuál es el resto?",
            "Zein da hondarra?",
            "Quin és el residu?",
            "Cal é o resto?",
        )
    }
    pub fn quotient() -> L10n {
        L10n::new(
            "What is the whole-number quotient (ignore the remainder)?",
            "¿Cuál es el cociente entero (sin contar el resto)?",
            "Zein da zatidura osoa (hondarra kontuan hartu gabe)?",
            "Quin és el quocient enter (sense tenir en compte el residu)?",
            "Cal é o cociente enteiro (sen contar o resto)?",
        )
    }
    pub fn tens_digit(x: i64) -> L10n {
        L10n::new(
            format!("What is the tens digit of {x}?"),
            format!("¿Cuál es la cifra de las decenas de {x}?"),
            format!("Zein da {x} zenbakiaren hamarrekoen zifra?"),
            format!("Quina és la xifra de les desenes de {x}?"),
            format!("Cal é a cifra das decenas de {x}?"),
        )
    }
}

/// Difficulty tier 0..=2 for question `index` of `count`.
pub(crate) fn tier(index: usize, count: usize) -> usize {
    (index * 3).checked_div(count).unwrap_or(0).min(2)
}

/// Every third question (1, 4, 7, …) is multiple choice for skills that are numeric by nature.
fn wants_choice(index: usize) -> bool {
    index % 3 == 1
}

/// Four distinct options (positive unless the answer is 0) including `answer`, shuffled.
fn numeric_choices<R: Rng + ?Sized>(rng: &mut R, answer: i64, spread: i64) -> Vec<String> {
    let spread = spread.max(2);
    let mut opts = vec![answer];
    let mut attempts = 0;
    while opts.len() < 4 && attempts < 100 {
        attempts += 1;
        let delta = rng.gen_range(1..=spread);
        let cand = if rng.gen_bool(0.5) {
            answer + delta
        } else {
            answer - delta
        };
        if cand >= answer.min(1) && !opts.contains(&cand) {
            opts.push(cand);
        }
    }
    let mut k = 1;
    while opts.len() < 4 {
        if !opts.contains(&(answer + k)) {
            opts.push(answer + k);
        }
        k += 1;
    }
    opts.shuffle(rng);
    opts.into_iter().map(|n| n.to_string()).collect()
}

/// Build a numeric question, or a multiple-choice one when `choice` is set.
fn numeric<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    answer: i64,
    spread: i64,
    explanation: Option<L10n>,
) -> Question {
    if choice {
        Question {
            kind: Kind::Choice,
            prompt,
            expression,
            choices: Some(numeric_choices(rng, answer, spread)),
            answer: answer.to_string(),
            explanation,
            input: Input::Choice,
            lowest_terms: false,
            figure: None,
            tolerance: None,
        }
    } else {
        typed(
            Input::Integer,
            prompt,
            expression,
            answer.to_string(),
            explanation,
        )
    }
}

/// A typed (non-choice) question expecting `input`.
pub(crate) fn typed(
    input: Input,
    prompt: L10n,
    expression: String,
    answer: String,
    explanation: Option<L10n>,
) -> Question {
    Question {
        kind: Kind::Numeric,
        prompt,
        expression,
        choices: None,
        answer,
        explanation,
        input,
        lowest_terms: false,
        figure: None,
        tolerance: None,
    }
}

pub(crate) fn choice_q(
    prompt: L10n,
    expression: String,
    choices: Vec<String>,
    answer: String,
    explanation: Option<L10n>,
) -> Question {
    Question {
        kind: Kind::Choice,
        prompt,
        expression,
        choices: Some(choices),
        answer,
        explanation,
        input: Input::Choice,
        lowest_terms: false,
        figure: None,
        tolerance: None,
    }
}

// ---------------------------------------------------------------- shared helpers (worlds 4–6)

fn tr(
    en: impl Into<String>,
    es: impl Into<String>,
    eu: impl Into<String>,
    ca: impl Into<String>,
    gl: impl Into<String>,
) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

/// Join two localized texts language by language with `sep`.
fn join(a: &L10n, sep: &str, b: &L10n) -> L10n {
    tr(
        format!("{}{sep}{}", a.en, b.en),
        format!("{}{sep}{}", a.es, b.es),
        format!("{}{sep}{}", a.eu, b.eu),
        format!("{}{sep}{}", a.ca, b.ca),
        format!("{}{sep}{}", a.gl, b.gl),
    )
}

pub(crate) fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub(crate) fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

/// Integer for display, with a real minus sign (−5).
fn int(n: i64) -> String {
    if n < 0 {
        format!("{MINUS}{}", -n)
    } else {
        n.to_string()
    }
}

/// Integer for display as a second operand: negatives in brackets, "(−5)".
fn par(n: i64) -> String {
    if n < 0 {
        format!("({})", int(n))
    } else {
        n.to_string()
    }
}

/// "n/d" as written.
fn frac(n: i64, d: i64) -> String {
    format!("{n}/{d}")
}

/// n/d in lowest terms, or a whole number when the denominator becomes 1.
fn frac_reduced(n: i64, d: i64) -> String {
    let g = gcd(n, d).max(1);
    let (n, d) = if d < 0 {
        (-n / g, -d / g)
    } else {
        (n / g, d / g)
    };
    if d == 1 {
        n.to_string()
    } else {
        frac(n, d)
    }
}

/// Exact decimal notation of n/d (with `.`), if it terminates within 6 places.
fn decimal_str(n: i64, d: i64) -> Option<String> {
    if d <= 0 {
        return None;
    }
    let mut scale = 1i64;
    let mut places = 0usize;
    while (n * scale) % d != 0 {
        scale *= 10;
        places += 1;
        if places > 6 {
            return None;
        }
    }
    let v = n * scale / d;
    if places == 0 {
        return Some(v.to_string());
    }
    let sign = if v < 0 { "-" } else { "" };
    let v = v.abs();
    let p = 10i64.pow(places as u32);
    Some(format!("{sign}{}.{:0places$}", v / p, v % p))
}

/// Catalan "de" before a number: elided before vowel sounds (d’1, d’11), "de" otherwise.
fn ca_de(n: i64) -> String {
    if n == 1 || n == 11 || (1_000_000..2_000_000).contains(&n) {
        format!("d’{n}")
    } else {
        format!("de {}", int(n))
    }
}

/// Localized percentage: "25%" (en), "25 %" (es, ca, gl), "% 25" (eu).
fn pct(p: i64) -> L10n {
    tr(
        format!("{p}%"),
        format!("{p} %"),
        format!("% {p}"),
        format!("{p} %"),
        format!("{p} %"),
    )
}

/// Answer plus up to three distractors with distinct values (by `answers_match`), shuffled.
fn pick_choices<R: Rng + ?Sized>(
    rng: &mut R,
    answer: String,
    candidates: Vec<String>,
) -> Vec<String> {
    use crate::answer::answers_match;
    let mut pool: Vec<String> = Vec::new();
    for c in candidates {
        if !answers_match(&answer, &c) && !pool.iter().any(|p| answers_match(p, &c)) {
            pool.push(c);
        }
    }
    pool.shuffle(rng);
    pool.truncate(3);
    pool.push(answer);
    pool.shuffle(rng);
    pool
}

/// Four choices: the answer and the first three distinct candidates (typical mistakes first),
/// shuffled.
pub(crate) fn ranked_choices<R: Rng + ?Sized>(
    rng: &mut R,
    answer: &str,
    cands: Vec<String>,
) -> Vec<String> {
    use crate::answer::answers_match;
    use rand::seq::SliceRandom;
    let mut out: Vec<String> = Vec::new();
    for c in cands {
        if out.len() < 3 && !answers_match(answer, &c) && !out.iter().any(|o| answers_match(o, &c))
        {
            out.push(c);
        }
    }
    out.push(answer.replace('-', MINUS));
    out.shuffle(rng);
    out
}

/// Four distinct integer options around `answer` (negatives allowed), including −answer.
fn int_choices<R: Rng + ?Sized>(rng: &mut R, answer: i64, spread: i64) -> Vec<String> {
    let spread = spread.max(2);
    let mut cands = Vec::new();
    if answer != 0 {
        cands.push(-answer);
    }
    for _ in 0..20 {
        let delta = rng.gen_range(1..=spread);
        cands.push(if rng.gen_bool(0.5) {
            answer + delta
        } else {
            answer - delta
        });
    }
    cands.extend([answer + 1, answer - 1, answer + 2]);
    let mut out = vec![answer];
    for c in cands {
        if out.len() < 4 && !out.contains(&c) {
            out.push(c);
        }
    }
    out.shuffle(rng);
    out.into_iter().map(int).collect()
}

// ---------------------------------------------------------------- world 1: numbers

fn count_to_20<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (lo, hi) = [(1, 10), (6, 15), (11, 20)][tier(i, n)];
    let count: i64 = rng.gen_range(lo..=hi);
    let groups: Vec<String> = (0..count)
        .collect::<Vec<_>>()
        .chunks(5)
        .map(|c| "★".repeat(c.len()))
        .collect();
    let expl = if count > 5 {
        let parts: Vec<String> = (0..count)
            .collect::<Vec<_>>()
            .chunks(5)
            .map(|c| c.len().to_string())
            .collect();
        Some(L10n::same(format!("{} = {count}", parts.join(" + "))))
    } else {
        None
    };
    numeric(
        rng,
        wants_choice(i),
        prompts::how_many_stars(),
        groups.join(" "),
        count,
        3,
        expl,
    )
}

fn before_after<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let max = [20, 50, 100][tier(i, n)];
    let x: i64 = rng.gen_range(1..max);
    let c = wants_choice(i);
    match rng.gen_range(0..3) {
        0 => numeric(
            rng,
            c,
            prompts::next_number(),
            format!("{x}, ?"),
            x + 1,
            3,
            Some(L10n::same(format!("{x} + 1 = {}", x + 1))),
        ),
        1 => numeric(
            rng,
            c,
            prompts::previous_number(),
            format!("?, {}", x + 1),
            x,
            3,
            Some(L10n::same(format!("{} {MINUS} 1 = {x}", x + 1))),
        ),
        _ => numeric(
            rng,
            c,
            prompts::between_number(),
            format!("{}, ?, {}", x - 1, x + 1),
            x,
            3,
            Some(L10n::same(format!("{}, {x}, {}", x - 1, x + 1))),
        ),
    }
}

fn compare_numbers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let max = [20, 100, 1000][tier(i, n)];
    if i.is_multiple_of(2) {
        let a: i64 = rng.gen_range(0..=max);
        let b: i64 = if rng.gen_ratio(1, 6) {
            a
        } else if rng.gen_bool(0.5) && a >= 10 {
            // swap digits / near values make it interesting
            (a + rng.gen_range(-9..=9)).clamp(0, max)
        } else {
            rng.gen_range(0..=max)
        };
        let sign = match a.cmp(&b) {
            std::cmp::Ordering::Less => "<",
            std::cmp::Ordering::Greater => ">",
            std::cmp::Ordering::Equal => "=",
        };
        choice_q(
            prompts::compare_sign(),
            format!("{a} ? {b}"),
            vec!["<".into(), "=".into(), ">".into()],
            sign.into(),
            Some(L10n::same(format!("{a} {sign} {b}"))),
        )
    } else {
        let mut nums: Vec<i64> = Vec::new();
        while nums.len() < 4 {
            let v = rng.gen_range(0..=max);
            if !nums.contains(&v) {
                nums.push(v);
            }
        }
        let biggest = rng.gen_bool(0.5);
        let ans = if biggest {
            *nums.iter().max().unwrap_or(&0)
        } else {
            *nums.iter().min().unwrap_or(&0)
        };
        let mut sorted = nums.clone();
        sorted.sort_unstable();
        let expl = sorted
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" < ");
        choice_q(
            if biggest {
                prompts::biggest()
            } else {
                prompts::smallest()
            },
            nums.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join("   "),
            nums.iter().map(|v| v.to_string()).collect(),
            ans.to_string(),
            Some(L10n::same(expl)),
        )
    }
}

/// Place-value units, used for correctly inflected "it has N tens" phrases.
#[derive(Debug, Clone, Copy)]
enum Unit {
    Ones,
    Tens,
    Hundreds,
}

/// Inflected place-value nouns of one language: (singular, plural).
type Forms = (&'static str, &'static str);

/// "it has N <unit>" in every language with correct singular/plural (and natural zero forms:
/// Basque partitive, Catalan "cap", Galician "ningunha").
fn has_units(n: i64, unit: Unit) -> L10n {
    // (en, es, ca, gl) as (singular, plural); eu as (noun, partitive).
    let (en, es, eu, ca, gl): (Forms, Forms, Forms, Forms, Forms) = match unit {
        Unit::Ones => (
            ("one", "ones"),
            ("unidad", "unidades"),
            ("unitate", "unitaterik"),
            ("unitat", "unitats"),
            ("unidade", "unidades"),
        ),
        Unit::Tens => (
            ("ten", "tens"),
            ("decena", "decenas"),
            ("hamarreko", "hamarrekorik"),
            ("desena", "desenes"),
            ("decena", "decenas"),
        ),
        Unit::Hundreds => (
            ("hundred", "hundreds"),
            ("centena", "centenas"),
            ("ehuneko", "ehunekorik"),
            ("centena", "centenes"),
            ("centena", "centenas"),
        ),
    };
    match n {
        0 => L10n::new(
            format!("it has 0 {}", en.1),
            format!("tiene 0 {}", es.1),
            format!("ez du {}", eu.1),
            format!("no té cap {}", ca.0),
            format!("non ten ningunha {}", gl.0),
        ),
        1 => L10n::new(
            format!("it has 1 {}", en.0),
            format!("tiene 1 {}", es.0),
            format!("{} 1 du", eu.0),
            format!("té 1 {}", ca.0),
            format!("ten 1 {}", gl.0),
        ),
        _ => L10n::new(
            format!("it has {n} {}", en.1),
            format!("tiene {n} {}", es.1),
            format!("{n} {} ditu", eu.0),
            format!("té {n} {}", ca.1),
            format!("ten {n} {}", gl.1),
        ),
    }
}

/// "43 = 40 + 3", or "40 = 4 × 10" when only one place is non-zero (no "+ 0" parts).
fn decompose(x: i64) -> String {
    let mut parts = Vec::new();
    let mut place = 1;
    let mut rest = x;
    while rest > 0 {
        let d = rest % 10;
        if d != 0 {
            parts.push((d, place));
        }
        rest /= 10;
        place *= 10;
    }
    parts.reverse();
    match parts.as_slice() {
        [] => format!("{x} = 0"),
        [(d, p)] if *p == 1 => format!("{x} = {d}"),
        [(d, p)] => format!("{x} = {d} × {p}"),
        _ => format!(
            "{x} = {}",
            parts
                .iter()
                .map(|(d, p)| (d * p).to_string())
                .collect::<Vec<_>>()
                .join(" + ")
        ),
    }
}

/// "<decomposition>, so it has N <unit>" in all three languages.
fn place_expl(x: i64, n: i64, unit: Unit) -> L10n {
    let d = decompose(x);
    let p = has_units(n, unit);
    L10n::new(
        format!("{d}, so {}", p.en),
        format!("{d}, así que {}", p.es),
        format!("{d}, beraz {}", p.eu),
        format!("{d}, per tant {}", p.ca),
        format!("{d}, polo tanto {}", p.gl),
    )
}

fn place_value<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let c = wants_choice(i);
    match tier(i, n) {
        0 | 1 => {
            let x: i64 = rng.gen_range(if tier(i, n) == 0 { 11..=50 } else { 20..=99 });
            let (t, o) = (x / 10, x % 10);
            if rng.gen_bool(0.5) {
                numeric(
                    rng,
                    c,
                    prompts::tens(),
                    x.to_string(),
                    t,
                    3,
                    Some(place_expl(x, t, Unit::Tens)),
                )
            } else {
                numeric(
                    rng,
                    c,
                    prompts::ones(),
                    x.to_string(),
                    o,
                    3,
                    Some(place_expl(x, o, Unit::Ones)),
                )
            }
        }
        _ => {
            let x: i64 = rng.gen_range(100..=999);
            let (h, t) = (x / 100, (x / 10) % 10);
            if rng.gen_bool(0.5) {
                numeric(
                    rng,
                    c,
                    prompts::hundreds(),
                    x.to_string(),
                    h,
                    3,
                    Some(place_expl(x, h, Unit::Hundreds)),
                )
            } else {
                // Ask for the tens *digit* (not the total number of tens), so wording and
                // answer agree.
                let d = decompose(x);
                numeric(
                    rng,
                    c,
                    prompts::tens_digit(x),
                    x.to_string(),
                    t,
                    3,
                    Some(L10n::new(
                        format!("{d}: the tens digit is {t}"),
                        format!("{d}: la cifra de las decenas es {t}"),
                        format!("{d}: hamarrekoen zifra {t} da"),
                        format!("{d}: la xifra de les desenes és {t}"),
                        format!("{d}: a cifra das decenas é {t}"),
                    )),
                )
            }
        }
    }
}

fn skip_counting<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let step: i64 = match tier(i, n) {
        0 => [2, 10][rng.gen_range(0..2)],
        1 => [2, 5, 10][rng.gen_range(0..3)],
        _ => [2, 3, 5, 10][rng.gen_range(0..4)],
    };
    let descending = tier(i, n) == 2 && rng.gen_bool(0.4);
    let start: i64 = step * rng.gen_range(0..=6);
    let mut seq: Vec<i64> = (0..5).map(|k| start + k * step).collect();
    if descending {
        seq.reverse();
    }
    let hole = if tier(i, n) == 0 {
        4
    } else {
        rng.gen_range(1..5)
    };
    let ans = seq[hole];
    let shown: Vec<String> = seq
        .iter()
        .enumerate()
        .map(|(k, v)| {
            if k == hole {
                "?".to_string()
            } else {
                v.to_string()
            }
        })
        .collect();
    let op = if descending { MINUS } else { "+" };
    numeric(
        rng,
        wants_choice(i),
        prompts::sequence(),
        shown.join(", "),
        ans,
        step,
        Some(L10n::same(format!(
            "{op}{step}: {}",
            seq.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    )
}

// ---------------------------------------------------------------- world 2: addition & subtraction

fn add_q<R: Rng + ?Sized>(rng: &mut R, i: usize, a: i64, b: i64) -> Question {
    let s = a + b;
    numeric(
        rng,
        wants_choice(i),
        prompts::solve(),
        format!("{a} + {b} = ?"),
        s,
        3,
        Some(L10n::same(format!("{a} + {b} = {s}"))),
    )
}

fn sub_q<R: Rng + ?Sized>(rng: &mut R, i: usize, a: i64, b: i64) -> Question {
    let d = a - b;
    numeric(
        rng,
        wants_choice(i),
        prompts::solve(),
        format!("{a} {MINUS} {b} = ?"),
        d,
        3,
        Some(L10n::same(format!(
            "{a} {MINUS} {b} = {d}  ({d} + {b} = {a})"
        ))),
    )
}

fn add_within_20<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let total_max = [10, 15, 20][tier(i, n)];
    let a = rng.gen_range(1..total_max);
    let b = rng.gen_range(1..=(total_max - a));
    add_q(rng, i, a, b)
}

fn sub_within_20<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let max = [10, 15, 20][tier(i, n)];
    let a = rng.gen_range(2..=max);
    let b = rng.gen_range(1..=a);
    sub_q(rng, i, a, b)
}

fn add_within_100<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    match tier(i, n) {
        // tens only, e.g. 30 + 40
        0 => {
            let a = 10 * rng.gen_range(1..=8);
            let b = 10 * rng.gen_range(1..=(9 - a / 10));
            add_q(rng, i, a, b)
        }
        // no carrying
        1 => {
            let (ta, oa) = (rng.gen_range(1..=7), rng.gen_range(0..=8));
            let (tb, ob) = (rng.gen_range(1..=(8 - ta)), rng.gen_range(0..=(9 - oa)));
            add_q(rng, i, ta * 10 + oa, tb * 10 + ob)
        }
        // carrying
        _ => {
            let (oa, ob) = loop {
                let (x, y) = (rng.gen_range(1..=9), rng.gen_range(1..=9));
                if x + y >= 10 {
                    break (x, y);
                }
            };
            let ta = rng.gen_range(1..=7);
            let tb = rng.gen_range(1..=(8 - ta));
            add_q(rng, i, ta * 10 + oa, tb * 10 + ob)
        }
    }
}

fn sub_within_100<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    match tier(i, n) {
        0 => {
            let a = 10 * rng.gen_range(2..=9);
            let b = 10 * rng.gen_range(1..(a / 10));
            sub_q(rng, i, a, b)
        }
        1 => {
            // no borrowing
            let (ta, oa) = (rng.gen_range(2..=9), rng.gen_range(1..=9));
            let (tb, ob) = (rng.gen_range(1..ta), rng.gen_range(0..=oa));
            sub_q(rng, i, ta * 10 + oa, tb * 10 + ob)
        }
        _ => {
            // borrowing: ones of b bigger than ones of a
            let ta = rng.gen_range(2..=9);
            let oa = rng.gen_range(0..=8);
            let ob = rng.gen_range((oa + 1)..=9);
            let tb = rng.gen_range(1..ta);
            sub_q(rng, i, ta * 10 + oa, tb * 10 + ob)
        }
    }
}

fn missing_number<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let max = [10, 20, 100][tier(i, n)];
    let a = rng.gen_range(1..max);
    let b = rng.gen_range(1..=(max - a));
    let s = a + b;
    let c = wants_choice(i);
    match rng.gen_range(0..4) {
        0 => numeric(
            rng,
            c,
            prompts::missing(),
            format!("{a} + ? = {s}"),
            b,
            3,
            Some(L10n::same(format!("{s} {MINUS} {a} = {b}"))),
        ),
        1 => numeric(
            rng,
            c,
            prompts::missing(),
            format!("? + {b} = {s}"),
            a,
            3,
            Some(L10n::same(format!("{s} {MINUS} {b} = {a}"))),
        ),
        2 => numeric(
            rng,
            c,
            prompts::missing(),
            format!("{s} {MINUS} ? = {a}"),
            b,
            3,
            Some(L10n::same(format!("{s} {MINUS} {a} = {b}"))),
        ),
        _ => numeric(
            rng,
            c,
            prompts::missing(),
            format!("? {MINUS} {b} = {a}"),
            s,
            3,
            Some(L10n::same(format!("{a} + {b} = {s}"))),
        ),
    }
}

// ---------------------------------------------------------------- world 3: multiplication & division

fn mul_q<R: Rng + ?Sized>(rng: &mut R, i: usize, a: i64, b: i64) -> Question {
    let p = a * b;
    let spread = (a.max(b)).max(3);
    numeric(
        rng,
        wants_choice(i),
        prompts::solve(),
        format!("{a} × {b} = ?"),
        p,
        spread,
        Some(L10n::same(format!("{a} × {b} = {p}"))),
    )
}

fn times_tables_2_5_10<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let table = match tier(i, n) {
        0 => [2, 10][rng.gen_range(0..2)],
        _ => [2, 5, 10][rng.gen_range(0..3)],
    };
    let k = match tier(i, n) {
        0 => rng.gen_range(1..=5),
        _ => rng.gen_range(1..=10),
    };
    if rng.gen_bool(0.5) {
        mul_q(rng, i, table, k)
    } else {
        mul_q(rng, i, k, table)
    }
}

fn times_tables<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let pool: &[i64] = match tier(i, n) {
        0 => &[2, 3, 4, 5, 10],
        1 => &[3, 4, 6, 7, 8, 9],
        _ => &[6, 7, 8, 9],
    };
    let table = pool[rng.gen_range(0..pool.len())];
    let k = rng.gen_range(2..=10);
    if rng.gen_bool(0.5) {
        mul_q(rng, i, table, k)
    } else {
        mul_q(rng, i, k, table)
    }
}

fn division_facts<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let pool: &[i64] = match tier(i, n) {
        0 => &[2, 5, 10],
        1 => &[2, 3, 4, 5, 10],
        _ => &[3, 4, 6, 7, 8, 9],
    };
    let d = pool[rng.gen_range(0..pool.len())];
    let q = rng.gen_range(1..=10);
    let a = d * q;
    numeric(
        rng,
        wants_choice(i),
        prompts::solve(),
        format!("{a} ÷ {d} = ?"),
        q,
        3,
        Some(L10n::same(format!("{a} ÷ {d} = {q}  ({q} × {d} = {a})"))),
    )
}

fn multiply_one_digit<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (a, b) = match tier(i, n) {
        0 => (
            10 * rng.gen_range(1..=9) + rng.gen_range(0..=3),
            rng.gen_range(2..=3),
        ),
        1 => (rng.gen_range(12..=99), rng.gen_range(2..=9)),
        _ => (rng.gen_range(100..=999), rng.gen_range(2..=9)),
    };
    let p = a * b;
    let expl = multiply_expl(a, b);
    numeric(
        rng,
        wants_choice(i),
        prompts::solve(),
        format!("{a} × {b} = ?"),
        p,
        10.max(b * 2),
        Some(L10n::same(expl)),
    )
}

/// "43 × 3 = 40 × 3 + 3 × 3 = 120 + 9 = 129"; the split is only shown when at least two
/// places of `a` are non-zero (no "90 × 3 = 90 × 3 + 0 × 3").
fn multiply_expl(a: i64, b: i64) -> String {
    let p = a * b;
    let mut parts = Vec::new();
    let mut place = 1;
    let mut rest = a;
    while rest > 0 {
        if rest % 10 != 0 {
            parts.push((rest % 10) * place);
        }
        rest /= 10;
        place *= 10;
    }
    parts.reverse();
    if parts.len() < 2 {
        return format!("{a} × {b} = {p}");
    }
    let split = parts
        .iter()
        .map(|v| format!("{v} × {b}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let partial = parts
        .iter()
        .map(|v| (v * b).to_string())
        .collect::<Vec<_>>()
        .join(" + ");
    format!("{a} × {b} = {split} = {partial} = {p}")
}

fn division_remainder<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (dmax, qmax) = [(5, 5), (9, 9), (9, 20)][tier(i, n)];
    let d = rng.gen_range(2..=dmax);
    let q = rng.gen_range(1..=qmax);
    let r = rng.gen_range(1..d);
    let a = d * q + r;
    let expl = Some(L10n::new(
        format!("{a} ÷ {d} = {q}, remainder {r}  ({a} = {d} × {q} + {r})"),
        format!("{a} ÷ {d} = {q}, resto {r}  ({a} = {d} × {q} + {r})"),
        format!("{a} ÷ {d} = {q}, hondarra {r}  ({a} = {d} × {q} + {r})"),
        format!("{a} ÷ {d} = {q}, residu {r}  ({a} = {d} × {q} + {r})"),
        format!("{a} ÷ {d} = {q}, resto {r}  ({a} = {d} × {q} + {r})"),
    ));
    if rng.gen_bool(0.5) {
        numeric(
            rng,
            wants_choice(i),
            prompts::remainder(),
            format!("{a} ÷ {d}"),
            r,
            2,
            expl,
        )
    } else {
        numeric(
            rng,
            wants_choice(i),
            prompts::quotient(),
            format!("{a} ÷ {d}"),
            q,
            2,
            expl,
        )
    }
}

type GenFn = fn(&mut dyn rand::RngCore, usize, usize) -> Question;

/// `"key" => generator` or `"key" => generator | interactive_variant` (cycle 21: the variant is
/// used at the positions picked by `interactive::slot`).
macro_rules! gen_table {
    (@call $r:ident, $i:ident, $n:ident, $f:path) => { $f($r, $i, $n) };
    (@call $r:ident, $i:ident, $n:ident, $f:path, $g:path) => {
        if interactive::slot($r, $i) { $g($r, $i, $n) } else { $f($r, $i, $n) }
    };
    (@has) => { false };
    (@has $g:path) => { true };
    ($($key:literal => $f:path $(| $g:path)?),* $(,)?) => {
        /// Skill keys that have a generator.
        #[cfg_attr(not(test), allow(dead_code))]
        pub const GENERATOR_KEYS: &[&str] = &[$($key),*];
        fn lookup(key: &str) -> Option<GenFn> {
            match key {
                $($key => Some(|r: &mut dyn rand::RngCore, i: usize, n: usize| {
                    gen_table!(@call r, i, n, $f $(, $g)?)
                }),)*
                _ => None,
            }
        }
        /// Whether the skill has interactive variants (cycle 21).
        #[cfg_attr(not(test), allow(dead_code))]
        pub fn has_interactive(key: &str) -> bool {
            match key {
                $($key => gen_table!(@has $($g)?),)*
                _ => false,
            }
        }
    };
}

gen_table! {
    "count_to_20" => count_to_20 | interactive::count_to_20,
    "before_after" => before_after | interactive::before_after,
    "compare_numbers" => compare_numbers | interactive::compare_numbers,
    "place_value" => place_value | interactive::place_value,
    "skip_counting" => skip_counting,
    "add_within_20" => add_within_20,
    "sub_within_20" => sub_within_20,
    "add_within_100" => add_within_100,
    "sub_within_100" => sub_within_100,
    "missing_number" => missing_number,
    "times_tables_2_5_10" => times_tables_2_5_10 | interactive::times_tables_2_5_10,
    "times_tables" => times_tables | interactive::times_tables,
    "division_facts" => division_facts | interactive::division_facts,
    "multiply_one_digit" => multiply_one_digit,
    "division_remainder" => division_remainder,
    "fraction_of_shape" => world4::fraction_of_shape | interactive::fraction_of_shape,
    "equivalent_fractions" => world4::equivalent_fractions | interactive::equivalent_fractions,
    "simplify_fractions" => world4::simplify_fractions,
    "compare_fractions" => world4::compare_fractions | interactive::compare_fractions,
    "add_sub_fractions" => world4::add_sub_fractions,
    "decimals_fractions" => world4::decimals_fractions | interactive::decimals_fractions,
    "percent_to_fraction_decimal" => world5::percent_to_fraction_decimal
        | interactive::percent_to_fraction_decimal,
    "percent_of_number" => world5::percent_of_number,
    "percent_change" => world5::percent_change,
    "ratios" => world5::ratios,
    "proportions" => world5::proportions,
    "compare_integers" => world6::compare_integers | interactive::compare_integers,
    "add_sub_integers" => world6::add_sub_integers | interactive::add_sub_integers,
    "mul_div_integers" => world6::mul_div_integers,
    "order_of_operations" => world6::order_of_operations,
    "powers" => world6::powers | interactive::powers,
    "square_roots" => world6::square_roots | interactive::square_roots,
    "evaluate_expressions" => world7::evaluate_expressions | interactive::evaluate_expressions,
    "simplify_like_terms" => world7::simplify_like_terms,
    "one_step_equations" => world7::one_step_equations | interactive::one_step_equations,
    "two_step_equations" => world7::two_step_equations,
    "equations_negatives_fractions" => world7::equations_negatives_fractions,
    "perimeter" => world8::perimeter,
    "area_rect_triangle" => world8::area_rect_triangle,
    "area_circle_circumference" => world8::area_circle_circumference,
    "angles" => world8::angles,
    // Cycle 37: inserted after `angles` (an extra skill, see `curriculum::INSERTED_SKILLS`).
    "triangle_angle_sum" => triangles::triangle_angle_sum,
    "pythagoras" => world8::pythagoras,
    "volume_cuboid" => world8::volume_cuboid,
    "expand_factorise" => world9::expand_factorise,
    "quadratic_equations" => world9::quadratic_equations,
    "linear_functions" => world9::linear_functions,
    "function_values" => world9::function_values | interactive::function_values,
    "simultaneous_equations" => world9::simultaneous_equations,
    "trig_ratios_right_triangle" => world10::trig_ratios_right_triangle,
    "find_side" => world10::find_side,
    "find_angle" => world10::find_angle,
    "special_angles" => world10::special_angles | interactive::special_angles,
    "sine_cosine_rule" => world10::sine_cosine_rule,
    "limits_basic" => world11::limits_basic,
    "derivative_power_rule" => world11::derivative_power_rule | interactive::derivative_power_rule,
    "tangent_slope" => world11::tangent_slope,
    "stationary_points" => world11::stationary_points,
    "integral_basic" => world11::integral_basic,
    "mean_median_mode" => world12::mean_median_mode | interactive::stats_mean_median_mode,
    "range_spread" => world12::range_spread,
    "read_charts" => world12::read_charts,
    "pie_charts" => world12::pie_charts,
    "probability_basic" => world12::probability_basic | interactive::stats_probability_basic,
    "combined_events" => world12::combined_events | interactive::stats_combined_events,
    // Cycle 26: extra skills appended to worlds 2, 3, 5, 7 and 8.
    "money_change" => extra::money_change | interactive::extra_money_change,
    "time_clock" => extra::time_clock | interactive::extra_time_clock,
    "measurement_units" => extra::measurement_units | interactive::extra_measurement_units,
    "sequences" => extra::sequences | interactive::extra_sequences,
    "transformations" => extra::transformations | interactive::extra_transformations,
    // Cycle 27: world 13, coordinate geometry & vectors.
    "distance_midpoint" => world13::distance_midpoint,
    "line_equations" => world13::line_equations | interactive::coord_line_equations,
    "circles_plane" => world13::circles_plane,
    "vectors_basic" => world13::vectors_basic | interactive::coord_vectors_basic,
    "vector_length_dot" => world13::vector_length_dot | interactive::coord_vector_length_dot,
    // Cycle 28: world 14, exponentials, logarithms & series.
    "powers_exponent_rules" => world14::powers_exponent_rules | interactive::exp_powers,
    "log_basics" => world14::log_basics | interactive::exp_logs,
    "exponential_equations" => world14::exponential_equations | interactive::exp_equations,
    "growth_decay" => world14::growth_decay,
    "series_sums" => world14::series_sums,
    "product_quotient_rule" => world15::product_quotient_rule | interactive::calc_products,
    "chain_rule" => world15::chain_rule | interactive::calc_chain,
    "optimisation" => world15::optimisation,
    "area_under_curve" => world15::area_under_curve | interactive::calc_integrals,
    "differential_equations_intro" => world15::differential_equations_intro,
    // Cycle 30: world 16, logic, sets & matrices.
    "sets_venn" => world16::sets_venn | interactive::lm_sets,
    "logic_truth_tables" => world16::logic_truth_tables | interactive::lm_logic,
    "matrix_operations" => world16::matrix_operations | interactive::lm_matrix_operations,
    "matrix_multiplication" => world16::matrix_multiplication
        | interactive::lm_matrix_multiplication,
    "determinants_systems" => world16::determinants_systems | interactive::lm_determinants,
    // Cycle 45: everyday word problems at the end of worlds 2, 3, 4, 5, 7 and 8.
    "problems_add_sub" => word_problems::problems_add_sub,
    "problems_mul_div" => word_problems::problems_mul_div,
    "problems_fractions" => word_problems::problems_fractions,
    "problems_percent" => word_problems::problems_percent,
    "problems_equations" => word_problems::problems_equations,
    "problems_geometry" => word_problems::problems_geometry,
    // Cycle 46: world 17, algebra III.
    "linear_systems_three" => world17::linear_systems_three,
    "ruffini_division" => world17::ruffini_division,
    "higher_degree_equations" => world17::higher_degree_equations | interactive::alg3_solutions,
    "biquadratic_equations" => world17::biquadratic_equations | interactive::alg3_counts,
    "rational_equations" => world17::rational_equations | interactive::alg3_excluded,
    "irrational_equations" => world17::irrational_equations,
    "nonlinear_systems" => world17::nonlinear_systems,
    // Cycle 49: linear programming, three extra skills of world 17.
    "linear_inequalities_plane" => linprog::linear_inequalities_plane,
    "feasible_region" => linprog::feasible_region,
    "linear_programming" => linprog::linear_programming | interactive::lp_values,
    // Cycle 48: world 18, the study of functions.
    "function_domain" => world18::function_domain | interactive::fun_domains,
    "limits_infinity" => world18::limits_infinity | interactive::fun_limits,
    "asymptotes" => world18::asymptotes | interactive::fun_asymptotes,
    "growth_intervals" => world18::growth_intervals,
    "curvature_inflection" => world18::curvature_inflection,
    "complete_graph" => world18::complete_graph,
    "area_between_curves" => world18::area_between_curves,
}

/// The prompt with decimals written the way each language writes them in prose (`12,98 €` in
/// es/eu/ca/gl, `12.98 €` in en). `expression`, `choices` and `answer` keep the canonical `.`;
/// the client localizes their display.
fn localized(mut q: Question) -> Question {
    q.prompt = q.prompt.with_locale_decimals();
    q
}

/// One question at position `i` of an `n`-question session (difficulty rises with `i`).
/// `None` if the skill has no generator.
pub fn generate_at<R: rand::RngCore>(
    skill_key: &str,
    rng: &mut R,
    i: usize,
    n: usize,
) -> Option<Question> {
    lookup(skill_key).map(|f| localized(f(rng, i, n)))
}

/// Generate `count` questions for a skill, easiest first, keeping the session rules (no
/// repeat, no two consecutive equal answers; see `session_rules`). `None` if the skill has no
/// generator.
pub fn generate<R: rand::RngCore>(
    skill_key: &str,
    rng: &mut R,
    count: usize,
) -> Option<Vec<Question>> {
    let f = lookup(skill_key)?;
    let mut rules = SessionRules::new();
    (0..count)
        .map(|i| rules.next_at(i, count, |p| Some(localized(f(rng, p, count)))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::{
        answers_match, check_answer, check_answer_tol, parse_number, parse_ratio, Ratio,
    };
    use crate::curriculum::WORLDS;
    use rand::{rngs::StdRng, SeedableRng};

    #[test]
    fn every_skill_has_a_generator() {
        for s in WORLDS.iter().flat_map(|w| w.skills.iter()) {
            assert!(
                GENERATOR_KEYS.contains(&s.key),
                "no generator for {}",
                s.key
            );
        }
    }

    #[test]
    fn generated_questions_are_consistent() {
        for seed in 0..200u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for key in GENERATOR_KEYS {
                let qs = generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap();
                assert_eq!(qs.len(), QUESTIONS_PER_SESSION);
                for q in &qs {
                    // Cycle 45: a word problem is all prompt.
                    assert!(
                        !q.expression.is_empty()
                            || matches!(q.kind, Kind::Match | Kind::Order)
                            || word_problems::KEYS.contains(key),
                        "{key}: {q:?}"
                    );
                    if NEW_KEYS.contains(key) {
                        assert!(q.explanation.is_some(), "{key}: no explanation {q:?}");
                    }
                    // The stored answer is accepted by the same check the API runs.
                    assert_eq!(
                        check_answer_tol(
                            q.input,
                            q.lowest_terms,
                            &q.answer,
                            &q.answer,
                            q.choices.as_deref(),
                            q.tolerance.as_deref(),
                        ),
                        Ok(true),
                        "{key}: {q:?}"
                    );
                    match q.kind {
                        Kind::Choice => {
                            assert_eq!(q.input, Input::Choice);
                            let ch = q.choices.as_ref().unwrap();
                            // Cycle 30: true/false questions have exactly the two choices.
                            let tf = ch.len() == 2 && ch[0] == "T" && ch[1] == "F";
                            assert!(ch.len() >= 3 || tf, "{key}: {:?}", q);
                            assert_eq!(
                                ch.iter().filter(|c| answers_match(&q.answer, c)).count(),
                                1,
                                "{key}: {:?}",
                                q
                            );
                            // No two choices are the same value.
                            for (a, x) in ch.iter().enumerate() {
                                for y in &ch[a + 1..] {
                                    assert!(!answers_match(x, y), "{key}: duplicate {ch:?}");
                                }
                            }
                        }
                        Kind::Numeric => {
                            // Cycle 30: matrix questions store their size as `choices`.
                            assert!(q.choices.is_none() || q.input == Input::Matrix);
                            assert_ne!(q.input, Input::Choice);
                            if q.input == Input::Matrix {
                                let m = crate::answer::parse_matrix(&q.answer);
                                assert!(m.is_some(), "{key}: {q:?}");
                                let m = m.unwrap();
                                assert_eq!(crate::answer::matrix_str(&m), q.answer);
                                assert_eq!(
                                    q.choices,
                                    Some(crate::interactive::matrix_choices(m.len(), m[0].len()))
                                );
                            } else if q.input == Input::Ratio {
                                assert!(parse_ratio(&q.answer).is_some(), "{key}: {q:?}");
                            } else if q.input == Input::Time {
                                // Cycle 26: `h:mm`, hour 1–12, in its canonical form.
                                let m = crate::answer::parse_time(&q.answer);
                                assert!(m.is_some(), "{key}: {q:?}");
                                assert_eq!(crate::answer::time_str(m.unwrap()), q.answer);
                            } else if q.input == Input::Point {
                                // Cycle 26: `(x, y)` with ASCII minus.
                                let p = crate::answer::parse_point(&q.answer);
                                assert!(p.is_some(), "{key}: {q:?}");
                                let (x, y) = p.unwrap();
                                assert_eq!(crate::answer::point_str(x, y), q.answer);
                            } else {
                                let v = parse_number(&q.answer).unwrap();
                                let negatives_ok = [
                                    "add_sub_integers",
                                    "mul_div_integers",
                                    "evaluate_expressions",
                                    "simplify_like_terms",
                                    "equations_negatives_fractions",
                                ]
                                .contains(key)
                                    || crate::diagnosis::adv::KEYS.contains(key)
                                    || *key == "range_spread"
                                    || *key == "sequences"
                                    || crate::diagnosis::coords::KEYS.contains(key)
                                    || crate::diagnosis::explog::KEYS.contains(key)
                                    || crate::diagnosis::advcalc::KEYS.contains(key)
                                    || crate::diagnosis::logicmat::KEYS.contains(key)
                                    || crate::diagnosis::algebra3::KEYS.contains(key)
                                    || crate::diagnosis::functions::KEYS.contains(key)
                                    || crate::diagnosis::linprog::KEYS.contains(key);
                                assert!(negatives_ok || v.num >= 0, "{key}: negative {:?}", q);
                            }
                        }
                        // Cycle 21: checked in depth in `interactive::tests`.
                        Kind::Match | Kind::Order | Kind::NumberLine => {
                            assert!(has_interactive(key), "{key}");
                            assert_eq!(q.input.as_str(), q.kind.as_str());
                            let ch = q.choices.as_deref().unwrap();
                            assert!(crate::interactive::decode(q.kind.as_str(), ch).is_some());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sessions_mix_kinds() {
        let mut rng = StdRng::seed_from_u64(7);
        let qs = generate("add_within_20", &mut rng, 10).unwrap();
        assert!(qs.iter().any(|q| q.kind == Kind::Choice));
        assert!(qs.iter().any(|q| q.kind == Kind::Numeric));
    }

    /// All texts (prompt + explanation, every language) of many generated sessions.
    fn all_texts() -> Vec<(String, String)> {
        let mut out = Vec::new();
        for seed in 0..300u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for key in GENERATOR_KEYS {
                for q in generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap() {
                    for l in std::iter::once(&q.prompt).chain(q.explanation.as_ref()) {
                        for t in l.all() {
                            out.push((key.to_string(), t.to_string()));
                        }
                    }
                }
            }
        }
        out
    }

    /// `needle` occurs in `text` not preceded by a digit (so "1 tens" doesn't match "11 tens").
    fn contains_word(text: &str, needle: &str) -> bool {
        text.match_indices(needle).any(|(i, _)| {
            !text[..i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_digit())
        })
    }

    #[test]
    fn singular_plural_is_correct() {
        let bad = [
            "1 tens",
            "1 ones",
            "1 hundreds",
            "1 decenas",
            "1 unidades",
            "1 centenas",
            "1 hamarreko ditu",
            "1 unitate ditu",
            "1 ehuneko ditu",
            "0 hamarreko ditu",
            "0 unitate ditu",
            "1 desenes",
            "1 unitats",
            "1 centenes",
            "té 0 ",
            "ten 0 ",
        ];
        for (key, t) in all_texts() {
            for b in bad {
                assert!(!contains_word(&t, b), "{key}: {t:?} contains {b:?}");
            }
        }
    }

    #[test]
    fn has_units_forms() {
        let one = has_units(1, Unit::Tens);
        assert_eq!(
            (one.en.as_str(), one.es.as_str(), one.eu.as_str()),
            ("it has 1 ten", "tiene 1 decena", "hamarreko 1 du")
        );
        let many = has_units(3, Unit::Ones);
        assert_eq!(
            (many.en.as_str(), many.es.as_str(), many.eu.as_str()),
            ("it has 3 ones", "tiene 3 unidades", "3 unitate ditu")
        );
        assert_eq!(has_units(0, Unit::Ones).eu, "ez du unitaterik");
        assert_eq!(has_units(1, Unit::Hundreds).es, "tiene 1 centena");
    }

    #[test]
    fn catalan_and_galician_unit_forms() {
        let t1 = has_units(1, Unit::Tens);
        let t3 = has_units(3, Unit::Tens);
        assert_eq!(
            (t1.ca.as_str(), t3.ca.as_str()),
            ("té 1 desena", "té 3 desenes")
        );
        assert_eq!(
            (t1.gl.as_str(), t3.gl.as_str()),
            ("ten 1 decena", "ten 3 decenas")
        );
        let o1 = has_units(1, Unit::Ones);
        let o7 = has_units(7, Unit::Ones);
        assert_eq!(
            (o1.ca.as_str(), o7.ca.as_str()),
            ("té 1 unitat", "té 7 unitats")
        );
        assert_eq!(
            (o1.gl.as_str(), o7.gl.as_str()),
            ("ten 1 unidade", "ten 7 unidades")
        );
        let h1 = has_units(1, Unit::Hundreds);
        let h9 = has_units(9, Unit::Hundreds);
        assert_eq!(
            (h1.ca.as_str(), h9.ca.as_str()),
            ("té 1 centena", "té 9 centenes")
        );
        assert_eq!(
            (h1.gl.as_str(), h9.gl.as_str()),
            ("ten 1 centena", "ten 9 centenas")
        );
        let z = has_units(0, Unit::Ones);
        assert_eq!(z.ca, "no té cap unitat");
        assert_eq!(z.gl, "non ten ningunha unidade");
        assert_eq!(has_units(0, Unit::Tens).ca, "no té cap desena");
        assert_eq!(
            place_expl(43, 4, Unit::Tens).ca,
            "43 = 40 + 3, per tant té 4 desenes"
        );
        assert_eq!(
            place_expl(31, 1, Unit::Ones).gl,
            "31 = 30 + 1, polo tanto ten 1 unidade"
        );
    }

    #[test]
    fn every_text_has_five_non_empty_languages() {
        let mut prompts = 0;
        for seed in 0..300u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for key in GENERATOR_KEYS {
                for q in generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap() {
                    for l in std::iter::once(&q.prompt).chain(q.explanation.as_ref()) {
                        for t in l.all() {
                            assert!(!t.trim().is_empty(), "{key}: {l:?}");
                        }
                    }
                    // Prompts are real translations, not copies of the Spanish text.
                    let p = &q.prompt;
                    assert!(p.ca != p.es && p.gl != p.es && p.ca != p.gl, "{key}: {p:?}");
                    let v = serde_json::to_value(p).unwrap();
                    assert_eq!(v.as_object().unwrap().len(), 5);
                    prompts += 1;
                }
            }
        }
        assert_eq!(prompts, 300 * GENERATOR_KEYS.len() * QUESTIONS_PER_SESSION);
    }

    #[test]
    fn catalan_and_galician_use_their_own_maths_words() {
        for (key, t) in all_texts() {
            // Spanish-only spellings must not leak into ca/gl texts (checked on all texts, so
            // only words that are wrong in every language except Spanish/English are listed).
            for bad in ["desenas", "quocients", "cocient ", "unidads"] {
                assert!(!t.contains(bad), "{key}: {t:?}");
            }
        }
        let mut rng = StdRng::seed_from_u64(3);
        let qs = generate("division_remainder", &mut rng, 30).unwrap();
        for q in &qs {
            let e = q.explanation.as_ref().unwrap();
            assert!(e.ca.contains("residu") && e.gl.contains("resto"), "{e:?}");
        }
    }

    #[test]
    fn no_useless_zero_breakdowns() {
        for (key, t) in all_texts() {
            assert!(
                key.starts_with("ruffini") || !contains_word(&t, "0 × "),
                "{key}: {t:?}"
            );
            // World 13 midpoints write both terms of each sum, even a zero (`(8 + 0) ÷ 2`).
            let midpoint = key.starts_with("distance_midpoint") && t.starts_with("M = ((");
            // World 14 arithmetic sums write first + last, even a last term of 0.
            let series = key.starts_with("series_sums") && t.contains(" × (");
            // Ruffini's table (world 17) writes every product and sum, zeros too.
            let table = key.starts_with("ruffini") || key.starts_with("higher_degree");
            // Linear programming (cycle 49) puts both coordinates of a point in, zeros too.
            let coordinates = crate::diagnosis::linprog::KEYS
                .iter()
                .any(|k| key.starts_with(k));
            let plus_zero = !midpoint
                && !coordinates
                && !series
                && !table
                && t.match_indices("+ 0")
                    // `+ 0.80 €` (cycle 26 money) is a decimal, not a useless zero.
                    .any(|(i, m)| {
                        !t[i + m.len()..]
                            .starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
                    });
            assert!(!plus_zero, "{key}: {t:?}");
        }
        assert_eq!(multiply_expl(90, 3), "90 × 3 = 270");
        assert_eq!(
            multiply_expl(43, 3),
            "43 × 3 = 40 × 3 + 3 × 3 = 120 + 9 = 129"
        );
        assert_eq!(
            multiply_expl(305, 2),
            "305 × 2 = 300 × 2 + 5 × 2 = 600 + 10 = 610"
        );
        assert_eq!(decompose(40), "40 = 4 × 10");
        assert_eq!(decompose(43), "43 = 40 + 3");
        assert_eq!(decompose(305), "305 = 300 + 5");
    }

    #[test]
    fn three_digit_tens_question_asks_for_the_digit() {
        let mut seen = 0;
        for seed in 0..100u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for q in generate("place_value", &mut rng, QUESTIONS_PER_SESSION).unwrap() {
                if q.input.is_interactive() {
                    continue;
                }
                let x: i64 = q.expression.parse().unwrap();
                if x >= 100 && q.prompt.en.contains("ten") {
                    seen += 1;
                    assert_eq!(q.prompt.en, format!("What is the tens digit of {x}?"));
                    assert!(q.prompt.es.contains("cifra de las decenas"));
                    assert!(q.prompt.eu.contains("hamarrekoen zifra"));
                    assert_eq!(
                        q.prompt.ca,
                        format!("Quina és la xifra de les desenes de {x}?")
                    );
                    assert_eq!(q.prompt.gl, format!("Cal é a cifra das decenas de {x}?"));
                    assert_eq!(q.answer, ((x / 10) % 10).to_string());
                }
                // "How many tens" is only asked where the count equals the digit.
                if q.prompt.en.starts_with("How many tens") {
                    assert!(x < 100, "{:?}", q);
                }
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn quotient_prompt_says_to_ignore_remainder() {
        let mut seen = 0;
        for seed in 0..50u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            for q in generate("division_remainder", &mut rng, QUESTIONS_PER_SESSION).unwrap() {
                if q.prompt.en.contains("quotient") {
                    seen += 1;
                    assert!(
                        q.prompt.en.contains("whole-number")
                            && q.prompt.en.contains("ignore the remainder")
                    );
                    assert!(q.prompt.es.contains("entero") && q.prompt.es.contains("resto"));
                    assert!(q.prompt.eu.contains("osoa") && q.prompt.eu.contains("hondarra"));
                    assert!(
                        q.prompt.ca.contains("quocient enter") && q.prompt.ca.contains("residu")
                    );
                    assert!(
                        q.prompt.gl.contains("cociente enteiro") && q.prompt.gl.contains("resto")
                    );
                }
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn unknown_skill() {
        let mut rng = StdRng::seed_from_u64(1);
        assert!(generate("nope", &mut rng, 10).is_none());
    }

    // ------------------------------------------------------------ worlds 4–6

    const NEW_KEYS: &[&str] = &[
        "fraction_of_shape",
        "equivalent_fractions",
        "simplify_fractions",
        "compare_fractions",
        "add_sub_fractions",
        "decimals_fractions",
        "percent_to_fraction_decimal",
        "percent_of_number",
        "percent_change",
        "ratios",
        "proportions",
        "compare_integers",
        "add_sub_integers",
        "mul_div_integers",
        "order_of_operations",
        "powers",
        "square_roots",
        "evaluate_expressions",
        "simplify_like_terms",
        "one_step_equations",
        "two_step_equations",
        "equations_negatives_fractions",
        "perimeter",
        "area_rect_triangle",
        "area_circle_circumference",
        "angles",
        "pythagoras",
        "volume_cuboid",
    ];

    /// Cycle 11: a figure called a rectangle never has equal sides (that is a square), and a
    /// square is always drawn with equal-side marks.
    #[test]
    fn rectangles_are_never_squares() {
        let mut rects = 0;
        for key in ["perimeter", "area_rect_triangle"] {
            for q in sessions(key, 400) {
                if let Some(Figure::Rect {
                    w, h, equal_sides, ..
                }) = &q.figure
                {
                    let says_rect = q.prompt.en.contains("rectangle");
                    if says_rect {
                        rects += 1;
                        assert!(!equal_sides, "{q:?}");
                        assert_ne!(w, h, "rectangle with equal sides: {q:?}");
                    }
                    if *equal_sides {
                        assert_eq!(w, h, "{q:?}");
                    }
                }
            }
        }
        assert!(rects > 500, "{rects}");
    }

    /// Cycle 11: "in terms of π" never writes a coefficient of 1 (`π`, not `1π`).
    #[test]
    fn pi_terms_never_write_one() {
        let mut ones = 0;
        for q in sessions("area_circle_circumference", 600) {
            let Some(choices) = &q.choices else { continue };
            for t in choices
                .iter()
                .chain([&q.answer])
                .map(String::as_str)
                .chain(q.explanation.iter().flat_map(|e| e.all()))
            {
                for (i, _) in t.match_indices('π') {
                    let before = &t[..i];
                    let digit_before = before.chars().last().is_some_and(|c| c.is_ascii_digit());
                    if digit_before {
                        let num: String = before
                            .chars()
                            .rev()
                            .take_while(|c| c.is_ascii_digit())
                            .collect();
                        assert_ne!(num, "1", "1π in {t:?}");
                    }
                }
            }
            if q.answer == "π" || choices.iter().any(|c| c == "π") {
                ones += 1;
            }
        }
        assert!(ones > 0, "r = 1 or a π choice never generated");
        assert_eq!(crate::diagnosis::geometry::pi_term(1), "π");
        assert_eq!(crate::diagnosis::geometry::pi_term(16), "16π");
    }

    /// The classic (typed / choice) questions of many sessions; the interactive ones (cycle
    /// 21) are checked in `interactive::tests`.
    fn sessions(key: &str, seeds: u64) -> Vec<Question> {
        (0..seeds)
            .flat_map(|seed| {
                let mut rng = StdRng::seed_from_u64(seed);
                generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap()
            })
            .filter(|q| !q.input.is_interactive())
            .collect()
    }

    fn value(s: &str) -> Ratio {
        parse_number(s).unwrap_or_else(|| panic!("not a number: {s:?}"))
    }

    /// Evaluate "p/q" or "x" (U+2212 allowed) exactly.
    fn frac_value(s: &str) -> (i128, i128) {
        let r = value(s);
        (r.num, r.den)
    }

    /// Pull the integers out of a string (U+2212 / '-' as sign).
    fn ints(s: &str) -> Vec<i64> {
        let s = s.replace('\u{2212}', "-");
        let mut out = Vec::new();
        let mut cur = String::new();
        for c in s.chars().chain(std::iter::once(' ')) {
            if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
                cur.push(c);
            } else {
                if cur != "-" && !cur.is_empty() {
                    out.push(cur.parse().unwrap());
                }
                cur.clear();
                if c == '-' {
                    cur.push(c);
                }
            }
        }
        out
    }

    #[test]
    fn new_skills_registered_with_typed_inputs() {
        for k in NEW_KEYS {
            assert!(GENERATOR_KEYS.contains(k), "{k}");
        }
        let input_of =
            |key: &str| -> Vec<Input> { sessions(key, 50).iter().map(|q| q.input).collect() };
        assert!(input_of("simplify_fractions").contains(&Input::Fraction));
        assert!(input_of("decimals_fractions").contains(&Input::Decimal));
        assert!(input_of("decimals_fractions").contains(&Input::Fraction));
        assert!(input_of("ratios").contains(&Input::Ratio));
        assert!(input_of("add_sub_integers").contains(&Input::Integer));
        assert!(input_of("compare_fractions")
            .iter()
            .all(|i| *i == Input::Choice));
        // Old skills are integer/choice only.
        assert!(input_of("times_tables")
            .iter()
            .all(|i| matches!(i, Input::Integer | Input::Choice)));
    }

    #[test]
    fn difficulty_rises_within_a_session() {
        // Last questions use bigger numbers than the first ones on average.
        for key in [
            "equivalent_fractions",
            "percent_of_number",
            "square_roots",
            "add_sub_integers",
        ] {
            let (mut first, mut last) = (0i64, 0i64);
            for seed in 0..200u64 {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = generate(key, &mut rng, QUESTIONS_PER_SESSION).unwrap();
                let size = |q: &Question| {
                    ints(&q.expression)
                        .iter()
                        .map(|v| v.abs())
                        .max()
                        .unwrap_or(0)
                };
                first += size(&qs[0]) + size(&qs[1]);
                last += size(&qs[8]) + size(&qs[9]);
            }
            assert!(last > first, "{key}: {first} vs {last}");
        }
    }

    #[test]
    fn simplify_fractions_needs_lowest_terms() {
        let mut typed_seen = 0;
        for q in sessions("simplify_fractions", 200) {
            let (a, b) = {
                let v = ints(&q.expression);
                (v[0], v[1])
            };
            let (n, d) = frac_value(&q.answer);
            // Same value, fully reduced, and not a whole number.
            assert_eq!(a as i128 * d, b as i128 * n, "{q:?}");
            assert_eq!(gcd(n as i64, d as i64), 1);
            assert!(d > 1);
            assert!(gcd(a, b) > 1, "question must be reducible: {q:?}");
            if q.kind == Kind::Numeric {
                typed_seen += 1;
                assert!(q.lowest_terms);
                let unreduced = format!("{a}/{b}");
                let check = |g: &str| check_answer(q.input, q.lowest_terms, &q.answer, g, None);
                assert_eq!(check(&unreduced), Ok(false), "{q:?}");
                assert_eq!(check(&format!("{}/{}", n * 2, d * 2)), Ok(false));
                assert_eq!(check(&q.answer), Ok(true));
            }
        }
        assert!(typed_seen > 100);
    }

    #[test]
    fn equivalent_fractions_answers() {
        for q in sessions("equivalent_fractions", 200) {
            // "p/q = ?/Q" — substitute the answer and both sides must be equal.
            let filled = q.expression.replace('?', &q.answer);
            let (l, r) = filled.split_once(" = ").unwrap();
            assert_eq!(value(l), value(r), "{q:?}");
        }
    }

    /// "a = a" with the same side on both sides of one `=`, e.g. "2/4 = 2/4" (sides end at
    /// `:` `;` `,` `→`).
    fn identity_in(text: &str) -> Option<String> {
        let delim = |c: char| matches!(c, ':' | ';' | ',' | '→');
        let parts: Vec<&str> = text.split(" = ").collect();
        parts.windows(2).find_map(|w| {
            let l = w[0].rsplit(delim).next().unwrap_or("").trim();
            let r = w[1].split(delim).next().unwrap_or("").trim();
            let r = r.trim_end_matches('.');
            (!l.is_empty() && l == r && l.chars().any(|c| c.is_ascii_digit()))
                .then(|| format!("{l} = {r}"))
        })
    }

    #[test]
    fn identity_detector() {
        assert_eq!(
            identity_in("4/4 = 2/4; 2/4 = 2/4 → x").as_deref(),
            Some("2/4 = 2/4")
        );
        assert_eq!(identity_in("by 3: 1 × 3 = 3 → 1/5 = 3/15"), None);
        assert_eq!(identity_in("1/2 = 2/4; both are 2/4"), None);
        assert_eq!(identity_in("so: 3 = 3."), Some("3 = 3".into()));
    }

    /// Cycle 15 leftover: equal-fraction explanations never repeat "2/4 = 2/4", and a
    /// comparison never shows the same fraction twice.
    #[test]
    fn fraction_explanations_have_no_identities() {
        for key in [
            "compare_fractions",
            "equivalent_fractions",
            "simplify_fractions",
        ] {
            for q in sessions(key, 300) {
                if key == "compare_fractions" {
                    let (l, r) = q.expression.split_once(" ? ").unwrap();
                    assert_ne!(l, r, "{q:?}");
                }
                for t in q.explanation.as_ref().unwrap().all() {
                    assert_eq!(identity_in(t), None, "{key}: {t}");
                }
            }
        }
        // The equivalent case (tier 2) is still generated, with the "both are" wording.
        let eq: Vec<_> = sessions("compare_fractions", 300)
            .into_iter()
            .filter(|q| q.answer == "=")
            .collect();
        assert!(eq.len() > 20, "{}", eq.len());
        assert!(eq
            .iter()
            .all(|q| q.explanation.as_ref().unwrap().en.contains("both are")));
    }

    #[test]
    fn compare_fractions_answers() {
        for q in sessions("compare_fractions", 200) {
            let (l, r) = q.expression.split_once(" ? ").unwrap();
            let (a, b) = frac_value(l);
            let (c, d) = frac_value(r);
            let expect = match (a * d).cmp(&(c * b)) {
                std::cmp::Ordering::Less => "<",
                std::cmp::Ordering::Greater => ">",
                std::cmp::Ordering::Equal => "=",
            };
            assert_eq!(q.answer, expect, "{q:?}");
        }
    }

    #[test]
    fn add_sub_fractions_answers() {
        let mut diff_den = 0;
        for q in sessions("add_sub_fractions", 200) {
            let e = q.expression.trim_end_matches(" = ?");
            let (l, op, r) = if let Some((l, r)) = e.split_once(" + ") {
                (l, '+', r)
            } else {
                let (l, r) = e.split_once(" \u{2212} ").unwrap();
                (l, '-', r)
            };
            let (a, b) = frac_value(l);
            let (c, d) = frac_value(r);
            let num = if op == '+' {
                a * d + c * b
            } else {
                a * d - c * b
            };
            let expect = Ratio::new(num, b * d).unwrap();
            assert!(expect.num > 0, "{q:?}");
            assert_eq!(value(&q.answer), expect, "{q:?}");
            // Answer is given simplified; any equivalent typed answer is accepted.
            assert!(crate::answer::is_lowest_terms(&q.answer), "{q:?}");
            if q.kind == Kind::Numeric {
                let unsimplified = format!("{}/{}", expect.num * 3, expect.den * 3);
                assert_eq!(
                    check_answer(q.input, q.lowest_terms, &q.answer, &unsimplified, None),
                    Ok(true)
                );
            }
            let raw_dens = (ints(l)[1], ints(r)[1]);
            if raw_dens.0 != raw_dens.1 {
                diff_den += 1;
                let ex = &q.explanation.as_ref().unwrap();
                assert!(ex.en.contains("Common denominator"), "{ex:?}");
                assert!(
                    ex.es.contains("Denominador común") && ex.eu.contains("Izendatzaile komuna")
                );
            }
        }
        assert!(diff_den > 100);
    }

    #[test]
    fn fraction_of_shape_answers() {
        for q in sessions("fraction_of_shape", 200) {
            let shaded = q.expression.matches('■').count() as i128;
            let total = q.expression.chars().count() as i128;
            let (n, d) = frac_value(&q.answer);
            let want = if q.prompt.en.contains("NOT") {
                total - shaded
            } else {
                shaded
            };
            assert_eq!(n * total, want * d, "{q:?}");
            // The bar carries the information; the prompt must not give the answer away.
            for t in q.prompt.all() {
                assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
            }
        }
    }

    #[test]
    fn fraction_of_shape_prompt_is_only_the_question() {
        let qs = sessions("fraction_of_shape", 50);
        let plain = qs.iter().find(|q| !q.prompt.en.contains("NOT")).unwrap();
        assert_eq!(plain.prompt.en, "What fraction of the bar is shaded?");
        assert_eq!(plain.prompt.es, "¿Qué fracción de la barra está coloreada?");
    }

    #[test]
    fn fraction_to_decimal_simplifies_first() {
        let e = world4::fraction_to_decimal_expl(6, 8, "0.75");
        assert!(e.en.ends_with("6/8 = 3/4 = 75/100 = 0.75"), "{}", e.en);
        assert!(e.en.starts_with("Simplify first"));
        for t in e.all() {
            assert!(t.contains("6/8 = 3/4 = 75/100 = 0.75"), "{t}");
        }
        // Already reduced: no simplification step.
        let e = world4::fraction_to_decimal_expl(3, 4, "0.75");
        assert!(e.en.ends_with(": 3/4 = 75/100 = 0.75"), "{}", e.en);
        assert!(e.en.starts_with("Find an equivalent"));
        // Simplifying straight to a power of ten: no repeated step.
        let e = world4::fraction_to_decimal_expl(4, 40, "0.1");
        assert!(e.en.ends_with(": 4/40 = 1/10 = 0.1"), "{}", e.en);
        // Every generated explanation chain is arithmetically consistent.
        for q in sessions("decimals_fractions", 300) {
            if !q.expression.contains('/') {
                continue;
            }
            let ex = q.explanation.as_ref().unwrap();
            let chain = ex.en.rsplit(": ").next().unwrap();
            let parts: Vec<&str> = chain.split(" = ").collect();
            let want = value(parts[parts.len() - 1]);
            for part in &parts {
                if let Some((a, b)) = part.split_once(" ÷ ") {
                    assert_eq!(value(&format!("{a}/{b}")), want, "{}", ex.en);
                } else {
                    assert_eq!(value(part), want, "{}", ex.en);
                }
            }
            if !parts[0].contains('/') {
                continue;
            }
            let (num, den) = parts[0].split_once('/').unwrap();
            let (rn, rd): (i128, i128) = (num.parse().unwrap(), den.parse().unwrap());
            let g = gcd(rn as i64, rd as i64);
            if g > 1 && ![10, 100, 1000].contains(&rd) {
                assert!(ex.en.starts_with("Simplify first"), "{}", ex.en);
                assert_eq!(
                    frac_value(parts[1]),
                    (rn / g as i128, rd / g as i128),
                    "{}",
                    ex.en
                );
            }
        }
    }

    #[test]
    fn percent_change_expression_shows_euros() {
        let qs = sessions("percent_change", 100);
        for q in &qs {
            assert!(q.expression.contains(" € "), "{}", q.expression);
            if !q.expression.contains('→') {
                assert!(q.expression.ends_with("% = ?"), "{}", q.expression);
            }
        }
        assert!(qs.iter().any(|q| q.expression.contains(" € + ")));
        assert!(qs
            .iter()
            .any(|q| q.expression.contains(&format!(" € {MINUS} "))));
    }

    /// Cycle 16: the percentage-change explanation never writes a fraction equal to itself
    /// ("50/100 = 50/100" when the price was 100 €).
    #[test]
    fn percent_change_has_no_tautological_fraction() {
        let qs = sessions("percent_change", 1500);
        let mut hundred = 0;
        for q in &qs {
            let Some(ex) = &q.explanation else { continue };
            for text in ex.all() {
                let words: Vec<&str> = text.split([' ', ';', ',']).collect();
                for w in words.windows(3) {
                    assert!(
                        !(w[1] == "=" && w[0] == w[2] && w[0].contains('/')),
                        "{text}"
                    );
                }
            }
            if q.expression.starts_with("100 € → ") {
                hundred += 1;
                assert!(ex.en.contains("/100, so"), "{}", ex.en);
            }
        }
        assert!(hundred > 0, "no 100 € change generated");
    }

    #[test]
    fn basque_percent_of_number_explanation() {
        let e = world5::percent_of_expl(90, 80, 72);
        assert_eq!(
            e.eu,
            "80 zenbakiaren % 10 hau da: 80 ÷ 10 = 8; beraz, % 90 hau da: 9 × 8 = 72"
        );
        // Generated "10 % first" explanations use the same wording.
        let mut seen = 0;
        for q in sessions("percent_of_number", 200) {
            let eu = &q.explanation.as_ref().unwrap().eu;
            if eu.contains("beraz") {
                seen += 1;
                assert!(eu.contains("zenbakiaren % 10 hau da: "), "{eu}");
                assert!(!eu.ends_with(" da"), "{eu}");
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn catalan_uses_es_sumen() {
        for (_, t) in all_texts() {
            assert!(!t.contains("se sumen"), "{t}");
            assert!(!t.contains("se resten"), "{t}");
        }
        let mut found = false;
        for q in sessions("add_sub_integers", 100)
            .into_iter()
            .chain(sessions("add_sub_fractions", 100))
        {
            if let Some(e) = &q.explanation {
                assert!(!e.ca.contains("se sumen"), "{}", e.ca);
                found |= e.ca.contains("es sumen");
            }
        }
        assert!(found);
    }

    #[test]
    fn compare_integers_equal_case_says_same_number() {
        let mut seen = false;
        for q in sessions("compare_integers", 400) {
            if q.answer != "=" {
                continue;
            }
            seen = true;
            let e = q.explanation.as_ref().unwrap();
            assert!(e.en.starts_with("Same number: "), "{}", e.en);
            assert!(e.es.starts_with("Es el mismo número: "));
            assert!(e.eu.starts_with("Zenbaki bera da: "));
            assert!(e.ca.starts_with("És el mateix nombre: "));
            assert!(e.gl.starts_with("É o mesmo número: "));
        }
        assert!(seen);
    }

    #[test]
    fn decimals_fractions_answers() {
        for q in sessions("decimals_fractions", 300) {
            let given = q.expression.trim_end_matches(" = ?");
            assert_eq!(value(given), value(&q.answer), "{q:?}");
            match q.input {
                Input::Decimal => assert!(!q.answer.contains('/')),
                Input::Fraction => {
                    assert!(q.lowest_terms);
                    assert!(crate::answer::is_lowest_terms(&q.answer));
                    // Typing the decimal back is not a fraction answer.
                    assert_eq!(
                        check_answer(q.input, true, &q.answer, given, None),
                        Ok(false)
                    );
                }
                _ => {}
            }
        }
    }

    #[test]
    fn percent_answers() {
        for q in sessions("percent_to_fraction_decimal", 300) {
            let e = q
                .expression
                .trim_end_matches(" = ?")
                .trim_end_matches(" = ?%");
            if let Some(p) = e.strip_suffix('%') {
                let p: i128 = p.parse().unwrap();
                assert_eq!(value(&q.answer), Ratio::new(p, 100).unwrap(), "{q:?}");
            } else {
                // decimal or fraction → percentage
                let v = value(e);
                assert_eq!(
                    Ratio::new(v.num * 100, v.den).unwrap(),
                    value(&q.answer),
                    "{q:?}"
                );
            }
        }
        for q in sessions("percent_of_number", 300) {
            let v = ints(&q.expression);
            assert_eq!(v[0] * v[1], value(&q.answer).num as i64 * 100, "{q:?}");
        }
        for q in sessions("percent_change", 300) {
            let v = ints(&q.expression);
            let ans = value(&q.answer).num as i64;
            if q.expression.contains('→') {
                let (a, b) = (v[0], v[1]);
                assert_eq!((b - a).abs() * 100, ans * a, "{q:?}");
            } else {
                let (price, p) = (v[0], v[1].abs());
                let d = price * p / 100;
                assert_eq!(price * p % 100, 0);
                let expect = if q.expression.contains('+') {
                    price + d
                } else {
                    price - d
                };
                assert_eq!(ans, expect, "{q:?}");
                assert!(q.prompt.en.contains(&format!("{price} euros")));
            }
        }
    }

    #[test]
    fn ratio_answers() {
        let mut typed = 0;
        for q in sessions("ratios", 300) {
            if q.input == Input::Ratio {
                typed += 1;
                assert!(q.lowest_terms);
                let v = ints(&q.expression.replace(':', " "));
                let (a, b) = parse_ratio(&q.answer).unwrap();
                assert_eq!(v[0] as i128 * b, v[1] as i128 * a, "{q:?}");
                assert_eq!(gcd(a as i64, b as i64), 1);
                let unreduced = format!("{}:{}", v[0], v[1]);
                assert_eq!(
                    check_answer(q.input, true, &q.answer, &unreduced, None),
                    Ok(false)
                );
                assert!(check_answer(q.input, true, &q.answer, "3/2", None).is_err());
            } else {
                // a:b = c:? → a·? = b·c
                let v = ints(&q.expression.replace(':', " "));
                let ans = value(&q.answer).num as i64;
                assert_eq!(v[0] * ans, v[1] * v[2], "{q:?}");
            }
        }
        assert!(typed > 100);
    }

    #[test]
    fn proportion_answers() {
        for q in sessions("proportions", 300) {
            let v = ints(&q.expression);
            let (a, total, b) = (v[0], v[1], v[2]);
            let ans = value(&q.answer).num as i64;
            assert_eq!(total * b, ans * a, "{q:?}");
            assert!(a >= 2 && b >= 2 && a != b);
            for t in q.prompt.all() {
                assert!(t.contains(&total.to_string()) && !t.contains('{'), "{t}");
            }
        }
    }

    #[test]
    fn integer_answers() {
        for q in sessions("add_sub_integers", 300) {
            let v = ints(&q.expression.replace(['(', ')'], " "));
            let ans = value(&q.answer).num as i64;
            let expect = if q.expression.contains(" + ") {
                v[0] + v[1]
            } else {
                v[0] - v[1]
            };
            assert_eq!(ans, expect, "{q:?}");
        }
        let mut neg = 0;
        for q in sessions("mul_div_integers", 300) {
            let v = ints(&q.expression.replace(['(', ')'], " "));
            let ans = value(&q.answer).num as i64;
            if q.expression.contains('×') {
                assert_eq!(ans, v[0] * v[1], "{q:?}");
            } else {
                assert_eq!(ans * v[1], v[0], "{q:?}");
            }
            if ans < 0 {
                neg += 1;
            }
            assert!(q
                .explanation
                .as_ref()
                .unwrap()
                .es
                .contains("Regla de los signos"));
        }
        assert!(neg > 100);
        for q in sessions("compare_integers", 300) {
            let v = ints(&q.expression);
            if q.expression.contains('?') {
                let expect = match v[0].cmp(&v[1]) {
                    std::cmp::Ordering::Less => "<",
                    std::cmp::Ordering::Greater => ">",
                    std::cmp::Ordering::Equal => "=",
                };
                assert_eq!(q.answer, expect, "{q:?}");
            } else {
                let ans = value(&q.answer).num as i64;
                let expect = if q.prompt.en.contains("biggest") {
                    *v.iter().max().unwrap()
                } else {
                    *v.iter().min().unwrap()
                };
                assert_eq!(ans, expect, "{q:?}");
            }
        }
    }

    /// Independent evaluator for the order-of-operations expressions (recursive descent).
    fn eval_expr(s: &str) -> i64 {
        let s: Vec<char> = s
            .replace('\u{2212}', "-")
            .replace('×', "*")
            .replace('÷', "/")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        fn expr(s: &[char], i: &mut usize) -> i64 {
            let mut v = term(s, i);
            while *i < s.len() && (s[*i] == '+' || s[*i] == '-') {
                let op = s[*i];
                *i += 1;
                let r = term(s, i);
                v = if op == '+' { v + r } else { v - r };
            }
            v
        }
        fn term(s: &[char], i: &mut usize) -> i64 {
            let mut v = power(s, i);
            while *i < s.len() && (s[*i] == '*' || s[*i] == '/') {
                let op = s[*i];
                *i += 1;
                let r = power(s, i);
                if op == '*' {
                    v *= r;
                } else {
                    assert_eq!(v % r, 0);
                    v /= r;
                }
            }
            v
        }
        fn power(s: &[char], i: &mut usize) -> i64 {
            let b = atom(s, i);
            if *i < s.len() && s[*i] == '^' {
                *i += 1;
                let e = atom(s, i);
                return b.pow(e as u32);
            }
            b
        }
        fn atom(s: &[char], i: &mut usize) -> i64 {
            if s[*i] == '(' {
                *i += 1;
                let v = expr(s, i);
                assert_eq!(s[*i], ')');
                *i += 1;
                return v;
            }
            let start = *i;
            while *i < s.len() && s[*i].is_ascii_digit() {
                *i += 1;
            }
            s[start..*i].iter().collect::<String>().parse().unwrap()
        }
        let mut i = 0;
        let v = expr(&s, &mut i);
        assert_eq!(i, s.len());
        v
    }

    #[test]
    fn order_of_operations_answers_and_steps() {
        let mut with_power = 0;
        for q in sessions("order_of_operations", 300) {
            let e = q.expression.trim_end_matches(" = ?");
            let ans = value(&q.answer).num as i64;
            assert_eq!(eval_expr(e), ans, "{q:?}");
            if e.contains('^') {
                with_power += 1;
            }
            // Every step of the chain has the same value.
            let ex = q.explanation.as_ref().unwrap();
            let chain = ex.en.split_once(": ").unwrap().1;
            let steps: Vec<&str> = chain.split(" = ").collect();
            assert!(steps.len() >= 3, "{chain}");
            assert_eq!(steps[0], e);
            for st in &steps {
                assert_eq!(eval_expr(st), ans, "{chain}");
            }
            for l in ex.all() {
                assert!(l.ends_with(&format!(" = {ans}")), "{l}");
            }
        }
        assert!(with_power > 20);
        assert_eq!(eval_expr("3 + 4 × 2"), 11);
        assert_eq!(eval_expr("(3 + 4) × 2"), 14);
    }

    #[test]
    fn powers_answers() {
        let (mut zero, mut one, mut ten, mut missing) = (0, 0, 0, 0);
        for q in sessions("powers", 400) {
            let ex = q.explanation.as_ref().unwrap();
            if q.expression.contains("^?") {
                missing += 1;
                let v = ints(&q.expression.replace('^', " "));
                let e = value(&q.answer).num as u32;
                assert_eq!(v[0].pow(e), v[1], "{q:?}");
                continue;
            }
            let v = ints(&q.expression.replace('^', " "));
            let (b, e) = (v[0], v[1] as u32);
            assert_eq!(value(&q.answer).num as i64, b.pow(e), "{q:?}");
            match e {
                0 => {
                    zero += 1;
                    assert!(
                        ex.en.contains("power of 0 is 1") && ex.es.contains("elevado a 0 es 1")
                    );
                }
                1 => {
                    one += 1;
                    assert!(ex.en.contains("power of 1 is itself"));
                }
                _ if b == 10 => {
                    ten += 1;
                    assert!(ex.en.contains("followed by"));
                }
                _ => assert!(ex.en.contains(" × "), "{ex:?}"),
            }
        }
        assert!(zero > 10 && one > 10 && ten > 10 && missing > 10);
    }

    #[test]
    fn square_root_answers() {
        let mut between = 0;
        for q in sessions("square_roots", 300) {
            let m = ints(&q.expression)[0];
            if q.kind == Kind::Choice && q.answer.contains('<') {
                between += 1;
                let v = ints(&q.answer);
                let (lo, hi) = (v[0], v[2]);
                assert_eq!(v[1], m);
                assert!(lo * lo < m && m < hi * hi && hi == lo + 1, "{q:?}");
            } else {
                let k = value(&q.answer).num as i64;
                assert_eq!(k * k, m, "{q:?}");
            }
        }
        assert!(between > 50);
    }

    #[test]
    fn new_skill_texts_in_five_languages_with_maths_vocabulary() {
        let lang_words: &[(&str, [&str; 5])] = &[
            (
                "simplify_fractions",
                [
                    "greatest common divisor",
                    "máximo común divisor",
                    "zatitzaile komunetako handiena",
                    "màxim comú divisor",
                    "máximo común divisor",
                ],
            ),
            (
                "equivalent_fractions",
                [
                    "numerator",
                    "numerador",
                    "zenbakitzailea",
                    "numerador",
                    "numerador",
                ],
            ),
            (
                "fraction_of_shape",
                [
                    "denominator",
                    "denominador",
                    "izendatzailea",
                    "denominador",
                    "denominador",
                ],
            ),
            (
                "powers",
                [
                    "exponent",
                    "exponente",
                    "berretzailea",
                    "exponent",
                    "expoñente",
                ],
            ),
        ];
        for (key, words) in lang_words {
            let qs = sessions(key, 100);
            for (li, w) in words.iter().enumerate() {
                assert!(
                    qs.iter().any(|q| {
                        let t = |l: &L10n| l.all()[li].to_lowercase();
                        t(&q.prompt).contains(w)
                            || q.explanation.as_ref().is_some_and(|e| t(e).contains(w))
                    }),
                    "{key}: language {li} never uses {w:?}"
                );
            }
        }
        let roots = sessions("square_roots", 50);
        let p = &roots
            .iter()
            .find(|q| q.kind == Kind::Numeric)
            .unwrap()
            .prompt;
        assert_eq!(
            p.all(),
            [
                "Calculate the square root",
                "Calcula la raíz cuadrada",
                "Kalkulatu erro karratua",
                "Calcula l’arrel quadrada",
                "Calcula a raíz cadrada"
            ]
        );
        for key in NEW_KEYS {
            for q in sessions(key, 100) {
                for l in std::iter::once(&q.prompt).chain(q.explanation.as_ref()) {
                    for (li, t) in l.all().iter().enumerate() {
                        assert!(!t.trim().is_empty(), "{key}: {l:?}");
                        assert!(!t.contains('{') && !t.contains('}'), "{key}: {t}");
                        if li == 3 {
                            // Catalan uses ’ and elides "de" before 1/11.
                            assert!(!t.contains('\''), "{key}: {t}");
                            for bad in ["de 1 ", "de 11 ", "de 1:", "de 11:", "de 1?", "de 11?"] {
                                assert!(!t.contains(bad), "{key}: {t}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn helpers() {
        assert_eq!(decimal_str(3, 4).as_deref(), Some("0.75"));
        assert_eq!(decimal_str(7, 4).as_deref(), Some("1.75"));
        assert_eq!(decimal_str(1, 8).as_deref(), Some("0.125"));
        assert_eq!(decimal_str(5, 100).as_deref(), Some("0.05"));
        assert_eq!(decimal_str(20, 10).as_deref(), Some("2"));
        assert_eq!(decimal_str(1, 3), None);
        assert_eq!(frac_reduced(10, 12), "5/6");
        assert_eq!(frac_reduced(12, 6), "2");
        assert_eq!(int(-5), "\u{2212}5");
        assert_eq!(par(-5), "(\u{2212}5)");
        assert_eq!(par(5), "5");
        assert_eq!(ca_de(1), "d’1");
        assert_eq!(ca_de(11), "d’11");
        assert_eq!(ca_de(8), "de 8");
        assert_eq!(ca_de(-1), "de \u{2212}1");
        assert_eq!(pct(25).eu, "% 25");
        assert_eq!(pct(25).es, "25 %");
        assert_eq!(lcm(4, 6), 12);
    }

    // -------------------------------------------------------------- cycle 10: worlds 7–8
    //
    // Independent checks: a small floating-point evaluator written here (not the diagnosis
    // parser), and geometry recomputed from the figure's labels.

    /// Value of an expression in x (`2x + 5`, `3(x − 2)`, `x^2`, `x/4`, `−x`) at `x`.
    fn fx(expr: &str, x: f64) -> f64 {
        struct E<'a> {
            c: &'a [char],
            i: usize,
            x: f64,
        }
        impl E<'_> {
            fn peek(&self) -> Option<char> {
                self.c.get(self.i).copied()
            }
            fn sum(&mut self) -> f64 {
                let mut v = self.product();
                while let Some(op) = self.peek() {
                    match op {
                        '+' => {
                            self.i += 1;
                            v += self.product();
                        }
                        '\u{2212}' | '-' => {
                            self.i += 1;
                            v -= self.product();
                        }
                        _ => break,
                    }
                }
                v
            }
            fn product(&mut self) -> f64 {
                let mut v = self.power();
                loop {
                    match self.peek() {
                        Some('×') => {
                            self.i += 1;
                            v *= self.power();
                        }
                        Some('÷') | Some('/') => {
                            self.i += 1;
                            v /= self.power();
                        }
                        // Juxtaposition: 2x, 3(…), x(…).
                        Some('x') | Some('(') => v *= self.power(),
                        _ => return v,
                    }
                }
            }
            fn power(&mut self) -> f64 {
                let b = self.atom();
                if self.peek() == Some('^') {
                    self.i += 1;
                    let e = self.atom();
                    return b.powf(e);
                }
                b
            }
            fn atom(&mut self) -> f64 {
                match self.peek().expect("expression ends early") {
                    '\u{2212}' | '-' => {
                        self.i += 1;
                        -self.power()
                    }
                    '(' => {
                        self.i += 1;
                        let v = self.sum();
                        assert_eq!(self.peek(), Some(')'));
                        self.i += 1;
                        v
                    }
                    'x' => {
                        self.i += 1;
                        self.x
                    }
                    _ => {
                        let st = self.i;
                        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                            self.i += 1;
                        }
                        let t: String = self.c[st..self.i].iter().collect();
                        t.parse().unwrap_or_else(|_| panic!("bad number at {st}"))
                    }
                }
            }
        }
        let c: Vec<char> = expr.chars().filter(|c| !c.is_whitespace()).collect();
        let mut e = E { c: &c, i: 0, x };
        let v = e.sum();
        assert_eq!(e.i, c.len(), "unparsed rest of {expr:?}");
        v
    }

    fn fval(s: &str) -> f64 {
        let r = parse_number(s).unwrap_or_else(|| panic!("not a number: {s}"));
        r.num as f64 / r.den as f64
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn evaluator_for_the_checks() {
        assert!(close(fx("2x + 5", 3.0), 11.0));
        assert!(close(fx("3(x − 2)", 4.0), 6.0));
        assert!(close(fx("x^2 − 4", -3.0), 5.0));
        assert!(close(fx("x/4 + 1", 8.0), 3.0));
        assert!(close(fx("−x + 3", 2.0), 1.0));
        assert!(close(fx("10 − 2x", -3.0), 16.0));
    }

    #[test]
    fn world_7_answers_satisfy_the_question() {
        let mut seen = std::collections::HashMap::new();
        for key in [
            "evaluate_expressions",
            "simplify_like_terms",
            "one_step_equations",
            "two_step_equations",
            "equations_negatives_fractions",
        ] {
            for q in sessions(key, 300) {
                assert!(q.figure.is_none() && q.tolerance.is_none(), "{q:?}");
                let e = q.expression.as_str();
                if let Some((xpart, rest)) = e.split_once(" → ") {
                    // x = v → expr = ?
                    let x = fval(xpart.strip_prefix("x = ").unwrap());
                    let expr = rest.strip_suffix(" = ?").unwrap();
                    assert!(close(fx(expr, x), fval(&q.answer)), "{q:?}");
                    *seen.entry("evaluate").or_insert(0) += 1;
                } else if q.kind == Kind::Choice && key == "simplify_like_terms" {
                    // The chosen form equals the expression for every x.
                    for x in [-3.0, 2.0, 5.0] {
                        assert!(close(fx(e, x), fx(&q.answer, x)), "{q:?}");
                    }
                    for c in q.choices.as_ref().unwrap() {
                        if *c != q.answer {
                            assert!(
                                !close(fx(e, 2.0), fx(c, 2.0)) || !close(fx(e, 5.0), fx(c, 5.0)),
                                "{q:?}"
                            );
                        }
                    }
                    *seen.entry("like_choice").or_insert(0) += 1;
                } else if e.contains('?') {
                    // lhs = ?x + k, lhs = ?x or lhs = ax + ?: fill in the answer.
                    let (lhs, rhs) = e.split_once(" = ").unwrap();
                    let a = format!("({})", q.answer.replace('-', "\u{2212}"));
                    let rhs = if rhs.contains("?x") {
                        rhs.replace("?x", &format!("{a}x"))
                    } else {
                        rhs.replace('?', &a)
                    };
                    for x in [-3.0, 2.0, 5.0] {
                        assert!(close(fx(lhs, x), fx(&rhs, x)), "{q:?}");
                    }
                    *seen.entry("like").or_insert(0) += 1;
                } else {
                    // An equation: the answer makes both sides equal, and it is the only one.
                    let (lhs, rhs) = e.split_once(" = ").unwrap();
                    let x = fval(&q.answer);
                    assert!(close(fx(lhs, x), fx(rhs, x)), "{q:?}");
                    assert!(!close(fx(lhs, x + 1.0), fx(rhs, x + 1.0)), "{q:?}");
                    let frac = parse_number(&q.answer).unwrap().den != 1;
                    *seen
                        .entry(if frac { "fraction" } else { "equation" })
                        .or_insert(0) += 1;
                    if x < 0.0 {
                        *seen.entry("negative").or_insert(0) += 1;
                    }
                    if key != "equations_negatives_fractions" {
                        assert!(!frac && x > 0.0, "{q:?}");
                    }
                }
            }
        }
        for k in [
            "evaluate",
            "like_choice",
            "like",
            "equation",
            "fraction",
            "negative",
        ] {
            assert!(seen.get(k).copied().unwrap_or(0) > 20, "{k}: {seen:?}");
        }
    }

    /// The number of a label (`"8 cm"` → 8); `None` for `x`.
    fn cm(fig: &Figure, key: &str) -> Option<f64> {
        fig.label(key)?.split_once(' ')?.0.parse().ok()
    }

    /// A label converted to cm (`"1.2 m"` → 120), for figures that mix units.
    fn in_cm(fig: &Figure, key: &str) -> Option<f64> {
        let (n, unit) = fig.label(key)?.split_once(' ')?;
        let v: f64 = n.parse().ok()?;
        Some(if unit == "m" { v * 100.0 } else { v })
    }

    /// The documented school value of π (3.14), written so clippy accepts it.
    const ROUGH_PI: f64 = 314.0 / 100.0;

    fn round1(v: f64) -> f64 {
        (v * 10.0).round() / 10.0
    }

    #[test]
    fn world_8_answers_follow_from_the_figure() {
        use crate::figure::{AngleKind, Position};
        let mut seen = std::collections::HashMap::new();
        for key in [
            "perimeter",
            "area_rect_triangle",
            "area_circle_circumference",
            "angles",
            "pythagoras",
            "volume_cuboid",
        ] {
            for q in sessions(key, 300) {
                let fig = q
                    .figure
                    .as_ref()
                    .unwrap_or_else(|| panic!("{key}: no figure"));
                let e = q.expression.as_str();
                let ans = &q.answer;
                // The number the question asks for, from the labels.
                let expect: f64 = match fig {
                    Figure::Rect {
                        w, h, equal_sides, ..
                    } => {
                        let unit = |k| fig.label(k).and_then(|l| l.split_once(' ')).map(|u| u.1);
                        let mixed =
                            unit("w").is_some() && unit("h").is_some() && unit("w") != unit("h");
                        if mixed {
                            *seen.entry("mixed units").or_insert(0) += 1;
                            assert!(q.prompt.en.contains("(in cm)"), "{q:?}");
                        }
                        let get = |k| if mixed { in_cm(fig, k) } else { cm(fig, k) };
                        let lw = get("w");
                        let lh = get("h").or(if *equal_sides { lw } else { None });
                        if let (Some(a), Some(b)) = (lw, lh) {
                            // The model sizes are the labels (in cm).
                            assert!(close(a, *w as f64) && close(b, *h as f64), "{q:?}");
                        }
                        match (key, e) {
                            ("perimeter", "P = ?") => 2.0 * (lw.unwrap() + lh.unwrap()),
                            ("area_rect_triangle", "A = ?") => lw.unwrap() * lh.unwrap(),
                            _ => {
                                // P = 36 cm, x = ? / A = 48 cm², x = ?: x is the w label.
                                assert_eq!(fig.label("w"), Some("x"), "{q:?}");
                                let total = fval(e.split(' ').nth(2).unwrap());
                                let x = fval(ans);
                                let other = if *equal_sides {
                                    x
                                } else {
                                    cm(fig, "h").unwrap()
                                };
                                let got = if e.starts_with("P = ") {
                                    2.0 * (x + other)
                                } else {
                                    x * other
                                };
                                assert!(close(got, total), "{q:?}");
                                *seen.entry("missing side").or_insert(0) += 1;
                                x
                            }
                        }
                    }
                    Figure::Lshape {
                        w, h, cut_w, cut_h, ..
                    } => {
                        assert!(w > cut_w && h > cut_h && *cut_w > 0 && *cut_h > 0);
                        for (k, v) in [
                            ("bottom", w),
                            ("left", h),
                            ("step_h", cut_w),
                            ("step_v", cut_h),
                        ] {
                            if let Some(l) = cm(fig, k) {
                                assert!(close(l, *v as f64), "{q:?}");
                            }
                        }
                        let (w, h, cw, ch) = (*w as f64, *h as f64, *cut_w as f64, *cut_h as f64);
                        // Walk round the six sides.
                        let p = w + (h - ch) + cw + ch + (w - cw) + h;
                        if e == "P = ?" {
                            p
                        } else {
                            w * h - cw * ch
                        }
                    }
                    Figure::Triangle {
                        points,
                        right_angle,
                        height,
                        ..
                    } => {
                        let side = |k| cm(fig, k);
                        if let Some(r) = right_angle.as_deref() {
                            // The marked corner really is a right angle in the drawing.
                            let i = ["A", "B", "C"].iter().position(|c| *c == r).unwrap();
                            let (p0, p1, p2) =
                                (points[i], points[(i + 1) % 3], points[(i + 2) % 3]);
                            let dot = (p1[0] - p0[0]) * (p2[0] - p0[0])
                                + (p1[1] - p0[1]) * (p2[1] - p0[1]);
                            assert!(dot.abs() < 1e-6, "{q:?}");
                        }
                        match key {
                            "perimeter" => {
                                side("AB").unwrap() + side("BC").unwrap() + side("CA").unwrap()
                            }
                            "area_rect_triangle" => {
                                let base = side("AB").unwrap();
                                let h = if *height {
                                    side("h").unwrap()
                                } else if right_angle.as_deref() == Some("A") {
                                    side("CA").unwrap()
                                } else {
                                    assert_eq!(right_angle.as_deref(), Some("B"));
                                    side("BC").unwrap()
                                };
                                base * h / 2.0
                            }
                            _ => {
                                assert_eq!(right_angle.as_deref(), Some("A"), "{q:?}");
                                let v = if fig.label("BC") == Some("x") {
                                    (side("AB").unwrap().powi(2) + side("CA").unwrap().powi(2))
                                        .sqrt()
                                } else {
                                    let leg = side("AB").or(side("CA")).unwrap();
                                    (side("BC").unwrap().powi(2) - leg.powi(2)).sqrt()
                                };
                                if close(v, v.round()) {
                                    *seen.entry("exact root").or_insert(0) += 1;
                                    v
                                } else {
                                    *seen.entry("rounded root").or_insert(0) += 1;
                                    if q.kind != Kind::Choice {
                                        assert_eq!(q.tolerance.as_deref(), Some("0.05"), "{q:?}");
                                    }
                                    round1(v)
                                }
                            }
                        }
                    }
                    Figure::Circle { .. } => {
                        let r = match (cm(fig, "r"), cm(fig, "d")) {
                            (Some(r), None) => r,
                            (None, Some(d)) => d / 2.0,
                            _ => panic!("{q:?}"),
                        };
                        assert!(close(r, *fig_r(fig) as f64), "{q:?}");
                        let k = if e == "A = ?" { r * r } else { 2.0 * r };
                        if let Some(m) = ans.strip_suffix('π') {
                            // In terms of π.
                            assert_eq!(q.kind, Kind::Choice);
                            *seen.entry("pi terms").or_insert(0) += 1;
                            assert_ne!(m, "1", "write π, not 1π: {q:?}");
                            let m = if m.is_empty() { "1" } else { m };
                            assert!(close(fval(m), k), "{q:?}");
                            continue;
                        }
                        *seen.entry("circle").or_insert(0) += 1;
                        let tol = fval(q.tolerance.as_deref().expect("circle without tolerance"));
                        let exact = std::f64::consts::PI * k;
                        // Documented: 3.14·k to 1 dp, and the π-calculator answer is accepted too.
                        assert!(close(fval(ans), round1(ROUGH_PI * k)), "{q:?}");
                        assert!((round1(exact) - fval(ans)).abs() <= tol + 1e-9, "{q:?}");
                        assert!(tol < 0.05 * k.max(10.0), "tolerance too wide: {q:?}");
                        round1(ROUGH_PI * k)
                    }
                    Figure::Angles {
                        kind,
                        known,
                        unknown,
                        position,
                    } => {
                        assert_eq!(unknown, "x");
                        let sum: i64 = known.iter().sum();
                        assert!(known.iter().all(|k| *k > 0));
                        let v = match kind {
                            AngleKind::Straight => 180 - sum,
                            AngleKind::Triangle => 180 - sum,
                            AngleKind::Point => 360 - sum,
                            AngleKind::Vertical => match position {
                                Some(Position::Opposite) => known[0],
                                Some(Position::Adjacent) => 180 - known[0],
                                None => panic!("{q:?}"),
                            },
                        };
                        assert!(v > 0, "{q:?}");
                        *seen.entry(format!("{kind:?}").leak() as &str).or_insert(0) += 1;
                        v as f64
                    }
                    Figure::Graph { .. }
                    | Figure::Graphs { .. }
                    | Figure::BarChart { .. }
                    | Figure::Table { .. }
                    | Figure::Ruffini { .. }
                    | Figure::PieChart { .. }
                    | Figure::Clock { .. }
                    | Figure::Coins { .. }
                    | Figure::Venn { .. } => unreachable!("{key}: {fig:?}"),
                    Figure::Cuboid { l, w, h, .. } => {
                        let ks = ["l", "w", "h"];
                        for (k, v) in ks.iter().zip([l, w, h]) {
                            if let Some(c) = cm(fig, k) {
                                assert!(close(c, *v as f64), "{q:?}");
                            }
                        }
                        if e == "V = ?" {
                            (l * w * h) as f64
                        } else {
                            let v = fval(e.split(' ').nth(2).unwrap());
                            let known: f64 = ks.iter().filter_map(|k| cm(fig, k)).product();
                            assert_eq!(ks.iter().filter(|k| fig.label(k) == Some("x")).count(), 1);
                            *seen.entry("missing edge").or_insert(0) += 1;
                            v / known
                        }
                    }
                };
                assert!(close(fval(ans), expect), "{key}: expected {expect}: {q:?}");
            }
        }
        for k in [
            "missing side",
            "exact root",
            "rounded root",
            "pi terms",
            "circle",
            "missing edge",
            "mixed units",
            "Straight",
            "Point",
            "Triangle",
            "Vertical",
        ] {
            assert!(seen.get(k).copied().unwrap_or(0) > 10, "{k}: {seen:?}");
        }
    }

    fn fig_r(fig: &Figure) -> &i64 {
        match fig {
            Figure::Circle { r, .. } => r,
            _ => unreachable!(),
        }
    }
}
/// Independent verification of the worlds 9–11 generators: every answer is re-derived from
/// the question text and figure with floating-point maths (`crate::testmath`), sharing no
/// code with the generators or with `diagnosis::adv` / `diagnosis::poly`.
#[cfg(test)]
mod independent_w911 {
    use super::{generate, Question};
    use crate::figure::Figure;
    use crate::testmath::{close, deriv, func, fval, simpson};
    use rand::{rngs::StdRng, SeedableRng};

    fn num(s: &str) -> Option<f64> {
        fval(&s.replace('-', "−"), None)
    }

    /// `{−3, 5}` → [−3, 5].
    fn set(s: &str) -> Option<Vec<f64>> {
        let inner = s.strip_prefix('{')?.strip_suffix('}')?;
        inner.split(", ").map(num).collect()
    }

    fn defs(left: &str) -> Vec<(char, String)> {
        left.split(", ")
            .map(|d| {
                let (head, body) = d.split_once(" = ").unwrap();
                (head.chars().next().unwrap(), body.to_string())
            })
            .collect()
    }

    /// Labels of a triangle figure: sides a = BC, b = CA, c = AB (`None` = unknown or
    /// unlabelled), angles at A, B, C (the right-angle mark counts as 90°), and the
    /// vertex/side carrying `x` or `θ`.
    struct Tri {
        sides: [Option<f64>; 3],
        angles: [Option<f64>; 3],
        unknown_side: Option<usize>,
        unknown_angle: Option<usize>,
        measured_sides: [f64; 3],
        measured_angles: [f64; 3],
    }

    fn tri(f: &Figure) -> Tri {
        let Figure::Triangle {
            points,
            right_angle,
            labels,
            angles,
            ..
        } = f
        else {
            panic!("not a triangle: {f:?}")
        };
        let d = |i: usize, j: usize| {
            ((points[i][0] - points[j][0]).powi(2) + (points[i][1] - points[j][1]).powi(2)).sqrt()
        };
        let ms = [d(1, 2), d(2, 0), d(0, 1)];
        let ang = |i: usize| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            ((ms[j].powi(2) + ms[k].powi(2) - ms[i].powi(2)) / (2.0 * ms[j] * ms[k]))
                .acos()
                .to_degrees()
        };
        let mut t = Tri {
            sides: [None; 3],
            angles: [None; 3],
            unknown_side: None,
            unknown_angle: None,
            measured_sides: ms,
            measured_angles: [ang(0), ang(1), ang(2)],
        };
        for (k, v) in labels.iter() {
            let i = ["BC", "CA", "AB"].iter().position(|s| s == k).unwrap();
            match v.strip_suffix(" cm") {
                Some(n) => t.sides[i] = num(n),
                None => {
                    assert_eq!(v, "x");
                    t.unknown_side = Some(i);
                }
            }
        }
        for (k, v) in angles.iter() {
            let i = ["A", "B", "C"].iter().position(|s| s == k).unwrap();
            match v.strip_suffix('°') {
                Some(n) => t.angles[i] = num(n),
                None => {
                    assert!(v == "x" || v == "θ", "{v}");
                    t.unknown_angle = Some(i);
                }
            }
        }
        if let Some(r) = right_angle {
            let i = ["A", "B", "C"].iter().position(|s| s == r).unwrap();
            t.angles[i] = Some(90.0);
        }
        t
    }

    /// Solve the whole triangle from its labels (angle sum, cosine rule, sine rule; an
    /// ambiguous sine-rule angle is resolved with the drawing).
    fn solve(t: &Tri) -> ([f64; 3], [f64; 3]) {
        let (mut s, mut a) = (t.sides, t.angles);
        let r = |d: f64| d.to_radians();
        for _ in 0..6 {
            if a.iter().flatten().count() == 2 {
                let sum: f64 = a.iter().flatten().sum();
                for v in a.iter_mut() {
                    if v.is_none() {
                        *v = Some(180.0 - sum);
                    }
                }
            }
            for i in 0..3 {
                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                if let (None, Some(b), Some(c), Some(x)) = (s[i], s[j], s[k], a[i]) {
                    s[i] = Some((b * b + c * c - 2.0 * b * c * r(x).cos()).sqrt());
                }
                if let (None, Some(x), Some(b), Some(c)) = (a[i], s[i], s[j], s[k]) {
                    a[i] = Some(
                        ((b * b + c * c - x * x) / (2.0 * b * c))
                            .acos()
                            .to_degrees(),
                    );
                }
            }
            if let Some(p) = (0..3).find(|&i| s[i].is_some() && a[i].is_some()) {
                let k = s[p].unwrap() / r(a[p].unwrap()).sin();
                for i in 0..3 {
                    match (s[i], a[i]) {
                        (None, Some(x)) => s[i] = Some(k * r(x).sin()),
                        (Some(x), None) => {
                            let acute = (x / k).asin().to_degrees();
                            let m = t.measured_angles[i];
                            a[i] = Some(if (m - acute).abs() <= (m - (180.0 - acute)).abs() {
                                acute
                            } else {
                                180.0 - acute
                            });
                        }
                        _ => {}
                    }
                }
            }
        }
        (
            s.map(|v| v.expect("side unsolved")),
            a.map(|v| v.expect("angle unsolved")),
        )
    }

    /// The predicate "this text is a right answer" for one question.
    fn checker(key: &str, q: &Question) -> Box<dyn Fn(&str) -> bool> {
        let e = q.expression.clone();
        let en = q.prompt.en.clone();
        let fig = q.figure.clone();
        let eq_num = |v: f64| {
            Box::new(move |s: &str| num(s).is_some_and(|g| close(g, v, 1e-9)))
                as Box<dyn Fn(&str) -> bool>
        };
        // World 10 rounded answers: the right value to 1 decimal place.
        let rounded = |v: f64| {
            Box::new(move |s: &str| num(s).is_some_and(|g| (g - v).abs() <= 0.05 + 1e-9))
                as Box<dyn Fn(&str) -> bool>
        };
        match key {
            "expand_factorise" => {
                if e.contains('?') {
                    Box::new(move |s: &str| {
                        let full = e.replace('?', &format!("({})", s.replace('-', "−")));
                        let (l, r) = full.split_once(" = ").unwrap();
                        [-2.5, 0.5, 1.7, 3.0].iter().all(|x| {
                            matches!((fval(l, Some(*x)), fval(r, Some(*x))), (Some(a), Some(b)) if close(a, b, 1e-9))
                        })
                    })
                } else {
                    assert!(en.contains("factorised"));
                    Box::new(move |s: &str| {
                        [-2.5, 0.5, 1.7, 3.0].iter().all(|x| {
                            matches!((fval(s, Some(*x)), fval(&e, Some(*x))), (Some(a), Some(b)) if close(a, b, 1e-9))
                        })
                    })
                }
            }
            "quadratic_equations" => {
                let (l, r) = e.split_once(" = ").unwrap();
                let p = |x: f64| fval(l, Some(x)).unwrap() - fval(r, Some(x)).unwrap();
                let (a, b, c) = (
                    (p(1.0) + p(-1.0) - 2.0 * p(0.0)) / 2.0,
                    (p(1.0) - p(-1.0)) / 2.0,
                    p(0.0),
                );
                assert!(
                    close(p(2.0), 4.0 * a + 2.0 * b + c, 1e-9),
                    "{e}: not quadratic"
                );
                let d = (b * b - 4.0 * a * c).sqrt();
                let mut roots = [(-b - d) / (2.0 * a), (-b + d) / (2.0 * a)];
                roots.sort_by(f64::total_cmp);
                assert!(roots[0] < roots[1], "{e}: two different roots");
                if en.contains("larger") {
                    eq_num(roots[1])
                } else if en.contains("smaller") {
                    eq_num(roots[0])
                } else {
                    assert!(en.contains("solutions"));
                    Box::new(move |s: &str| {
                        set(s).is_some_and(|v| {
                            v.len() == 2
                                && close(v[0], roots[0], 1e-9)
                                && close(v[1], roots[1], 1e-9)
                        })
                    })
                }
            }
            "linear_functions" => {
                let pts: Vec<(f64, f64)> = match &fig {
                    Some(Figure::Graph {
                        points,
                        poly,
                        tangent_at,
                        x_range,
                        y_range,
                        ..
                    }) => {
                        assert!(tangent_at.is_none() && points.len() == 2);
                        let pl = poly.clone().unwrap();
                        for p in points {
                            assert!(
                                close(pl[0] + pl[1] * p.x, p.y, 1e-9),
                                "{e}: point off the line"
                            );
                            assert!((x_range[0] as f64..=x_range[1] as f64).contains(&p.x));
                            assert!((y_range[0] as f64..=y_range[1] as f64).contains(&p.y));
                            let lab = format!("({}, {})", p.x, p.y).replace('-', "−");
                            assert_eq!(p.label.as_deref(), Some(lab.as_str()));
                        }
                        points.iter().map(|p| (p.x, p.y)).collect()
                    }
                    None => {
                        let left = e.split(" → ").next().unwrap();
                        let inner = left.strip_prefix('(').unwrap().strip_suffix(')').unwrap();
                        inner
                            .split("), (")
                            .map(|p| {
                                let (x, y) = p.split_once(", ").unwrap();
                                (num(x).unwrap(), num(y).unwrap())
                            })
                            .collect()
                    }
                    f => panic!("{e}: {f:?}"),
                };
                let m = (pts[1].1 - pts[0].1) / (pts[1].0 - pts[0].0);
                let b = pts[0].1 - m * pts[0].0;
                if let Some(Figure::Graph { poly: Some(pl), .. }) = &fig {
                    assert!(close(pl[0], b, 1e-9) && close(pl[1], m, 1e-9));
                }
                if e.ends_with("m = ?") {
                    eq_num(m)
                } else {
                    assert!(e.ends_with("b = ?"));
                    eq_num(b)
                }
            }
            "function_values" => {
                let (left, call) = e.split_once(" → ").unwrap();
                let ds = defs(left);
                let call = call.strip_suffix(" = ?").unwrap();
                let names: Vec<char> = call.chars().filter(|c| c.is_ascii_lowercase()).collect();
                let arg = num(call
                    .trim_start_matches(|c: char| c.is_ascii_lowercase() || c == '(')
                    .trim_end_matches(')'))
                .unwrap();
                let v = names.iter().rev().fold(arg, |v, n| {
                    let body = &ds.iter().find(|d| d.0 == *n).unwrap().1;
                    func(body)(v)
                });
                eq_num(v)
            }
            "simultaneous_equations" => {
                let (left, ask) = e.split_once(" → ").unwrap();
                // a·x + b·y = c by substitution: y → a number, x → fval's x.
                let rows: Vec<[f64; 3]> = left
                    .split(", ")
                    .map(|eq| {
                        let (l, r) = eq.split_once(" = ").unwrap();
                        let at = |x: f64, y: f64| {
                            fval(&l.replace('y', &format!("({y})")), Some(x)).unwrap()
                        };
                        let c0 = at(0.0, 0.0);
                        [at(1.0, 0.0) - c0, at(0.0, 1.0) - c0, num(r).unwrap() - c0]
                    })
                    .collect();
                let [a1, b1, c1] = rows[0];
                let [a2, b2, c2] = rows[1];
                let det = a1 * b2 - a2 * b1;
                assert!(det.abs() > 1e-9, "{e}: no unique solution");
                let (x, y) = ((c1 * b2 - c2 * b1) / det, (a1 * c2 - a2 * c1) / det);
                eq_num(if ask.starts_with("x") { x } else { y })
            }
            "trig_ratios_right_triangle" | "find_side" | "find_angle" | "sine_cosine_rule" => {
                let t = tri(fig.as_ref().unwrap());
                // The drawing matches the labels: one scale for all sides, the angles as marked.
                let (sides, angles) = solve(&t);
                let scale = sides[0] / t.measured_sides[0];
                for i in 0..3 {
                    assert!(
                        close(sides[i], t.measured_sides[i] * scale, 0.02),
                        "{e}: side {i} {sides:?} {:?}",
                        t.measured_sides
                    );
                    assert!(
                        (angles[i] - t.measured_angles[i]).abs() < 1.0,
                        "{e}: angle {i}"
                    );
                }
                assert!((angles.iter().sum::<f64>() - 180.0).abs() < 1e-6);
                if key == "trig_ratios_right_triangle" {
                    let v = t.unknown_angle.unwrap();
                    let x = angles[v].to_radians();
                    let r = if e.starts_with("sin") {
                        x.sin()
                    } else if e.starts_with("cos") {
                        x.cos()
                    } else {
                        x.tan()
                    };
                    eq_num(r)
                } else {
                    assert!(
                        t.unknown_side.is_some() != t.unknown_angle.is_some(),
                        "{e}: one unknown"
                    );
                    if key == "sine_cosine_rule" {
                        assert!(
                            angles.iter().all(|a| (a - 90.0).abs() > 1.0),
                            "{e}: right angle {fig:?}"
                        );
                        // Base angles below 90°: C is drawn above AB, between A and B.
                        assert!(
                            t.measured_angles[0] < 90.0 && t.measured_angles[1] < 90.0,
                            "{e}"
                        );
                    } else {
                        assert_eq!(t.angles[1], Some(90.0), "{e}: right angle at B");
                    }
                    match (t.unknown_side, t.unknown_angle) {
                        (Some(i), _) => rounded(sides[i]),
                        (_, Some(i)) => rounded(angles[i]),
                        _ => unreachable!(),
                    }
                }
            }
            "special_angles" => {
                let trig = |name: &str, d: f64| match name {
                    "sin" => d.to_radians().sin(),
                    "cos" => d.to_radians().cos(),
                    _ => d.to_radians().tan(),
                };
                if let Some((lhs, rest)) = e.split_once(" x = ") {
                    // `cos x = √2/2 → x = ?`: x between 0° and 90°.
                    let value = num(rest.split(" → ").next().unwrap()).unwrap();
                    let name = lhs.to_string();
                    Box::new(move |s: &str| {
                        num(s).is_some_and(|d| {
                            (0.0..=90.0).contains(&d) && close(trig(&name, d), value, 1e-9)
                        })
                    })
                } else {
                    let (name, d) = e.strip_suffix("° = ?").unwrap().split_once(' ').unwrap();
                    eq_num(trig(name, num(d).unwrap()))
                }
            }
            "limits_basic" => {
                let rest = e.strip_prefix("lim x→").unwrap();
                let (a, body) = rest.split_once(' ').unwrap();
                let (a, body) = (
                    num(a).unwrap(),
                    body.strip_suffix(" = ?").unwrap().to_string(),
                );
                let h = 1e-5;
                let f = move |x: f64| fval(&body, Some(x)).unwrap();
                let v = (f(a + h) + f(a - h)) / 2.0;
                Box::new(move |s: &str| num(s).is_some_and(|g| close(g, v, 1e-6)))
            }
            "derivative_power_rule" => {
                let (body, ask) = e
                    .strip_prefix("f(x) = ")
                    .unwrap()
                    .split_once(" → ")
                    .unwrap();
                let body = body.to_string();
                let ask = ask.to_string();
                Box::new(move |s: &str| {
                    let f = func(&body);
                    let Some(g) = num(s) else { return false };
                    if let Some(rhs) = ask.strip_prefix("f′(x) = ") {
                        // The claimed f′ must equal the numerical derivative everywhere.
                        let claimed = rhs.replace('?', &format!("({g})"));
                        [0.7, 1.3, 2.1, -1.6].iter().all(|t| {
                            fval(&claimed, Some(*t)).is_some_and(|c| close(c, deriv(&f, *t), 1e-6))
                        })
                    } else {
                        let a = num(ask
                            .strip_prefix("f′(")
                            .unwrap()
                            .strip_suffix(") = ?")
                            .unwrap())
                        .unwrap();
                        close(g, deriv(&f, a), 1e-6)
                    }
                })
            }
            "tangent_slope" => {
                let (left, ask) = e.split_once(" → ").unwrap();
                let (body, at) = left
                    .strip_prefix("f(x) = ")
                    .unwrap()
                    .rsplit_once(", x = ")
                    .unwrap();
                let (f, a) = (func(body), num(at).unwrap());
                assert!(en.contains(&format!("x = {at}")), "{en}");
                let Some(Figure::Graph {
                    poly: Some(pl),
                    points,
                    tangent_at,
                    ..
                }) = &fig
                else {
                    panic!("{e}: graph")
                };
                for t in [-1.5, 0.0, 0.7, 2.0] {
                    let pv: f64 = pl
                        .iter()
                        .enumerate()
                        .map(|(k, c)| c * f64::powi(t, k as i32))
                        .sum();
                    assert!(close(pv, f(t), 1e-9), "{e}: graph poly");
                }
                assert_eq!(*tangent_at, Some(a));
                assert!(points.len() == 1 && points[0].x == a && close(points[0].y, f(a), 1e-9));
                let m = deriv(&f, a);
                let v = if ask == "m = ?" { m } else { f(a) - m * a };
                Box::new(move |s: &str| num(s).is_some_and(|g| close(g, v, 1e-6)))
            }
            "stationary_points" => {
                let body = e
                    .strip_prefix("f(x) = ")
                    .unwrap()
                    .strip_suffix(" → x = ?")
                    .unwrap()
                    .to_string();
                let max = en.contains("maximum");
                assert!(max || en.contains("minimum"));
                Box::new(move |s: &str| {
                    let f = func(&body);
                    num(s).is_some_and(|x| {
                        let second = deriv(&|t| deriv(&f, t), x);
                        deriv(&f, x).abs() < 1e-6
                            && if max { second < -1e-3 } else { second > 1e-3 }
                    })
                })
            }
            "integral_basic" => {
                let rest = e.strip_prefix("∫_").unwrap();
                let (lo, rest) = rest.split_once('^').unwrap();
                let (hi, rest) = rest.split_once(' ').unwrap();
                let body = rest.strip_suffix(" dx = ?").unwrap();
                let v = simpson(&func(body), num(lo).unwrap(), num(hi).unwrap());
                Box::new(move |s: &str| num(s).is_some_and(|g| close(g, v, 1e-9)))
            }
            k => panic!("unexpected {k}"),
        }
    }

    #[test]
    fn worlds_9_to_11_answers_are_independently_right() {
        for key in crate::diagnosis::adv::KEYS {
            for seed in 0..60 {
                let mut rng = StdRng::seed_from_u64(seed);
                for q in generate(key, &mut rng, super::QUESTIONS_PER_SESSION).unwrap() {
                    // Interactive questions: re-solved in `interactive::tests`.
                    if q.input.is_interactive() {
                        continue;
                    }
                    let ok = checker(key, &q);
                    assert!(
                        ok(&q.answer),
                        "{key}: {:?} → {:?} is wrong",
                        q.expression,
                        q.answer
                    );
                    if let Some(ch) = &q.choices {
                        let right: Vec<&String> = ch.iter().filter(|c| ok(c)).collect();
                        assert_eq!(right.len(), 1, "{key}: {:?} choices {ch:?}", q.expression);
                        // The stored answer uses an ASCII minus, the choices U+2212.
                        assert!(ch.contains(&q.answer.replace('-', "−")), "{key}: {q:?}");
                    }
                    // Rounded answers carry the documented tolerance; exact ones none.
                    let tol = ["find_side", "find_angle", "sine_cosine_rule"].contains(key);
                    if q.choices.is_none() {
                        assert_eq!(q.tolerance.as_deref(), tol.then_some("0.1"), "{key}");
                    }
                }
            }
        }
    }
}
