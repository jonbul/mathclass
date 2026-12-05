//! Question generators, one per skill key. Difficulty ramps up within a session
//! (first questions easy, last ones hardest) and numeric / multiple-choice questions are mixed.

use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Numeric,
    Choice,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Numeric => "numeric",
            Kind::Choice => "choice",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Question {
    pub kind: Kind,
    pub prompt: L10n,
    pub expression: String,
    pub choices: Option<Vec<String>>,
    pub answer: String,
    pub explanation: Option<L10n>,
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
fn tier(index: usize, count: usize) -> usize {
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
        }
    } else {
        Question {
            kind: Kind::Numeric,
            prompt,
            expression,
            choices: None,
            answer: answer.to_string(),
            explanation,
        }
    }
}

fn choice_q(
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
    }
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

macro_rules! gen_table {
    ($($key:literal => $f:ident),* $(,)?) => {
        /// Skill keys that have a generator.
        #[cfg_attr(not(test), allow(dead_code))]
        pub const GENERATOR_KEYS: &[&str] = &[$($key),*];
        fn lookup(key: &str) -> Option<GenFn> {
            match key {
                $($key => Some(|r: &mut dyn rand::RngCore, i: usize, n: usize| $f(r, i, n)),)*
                _ => None,
            }
        }
    };
}

gen_table! {
    "count_to_20" => count_to_20,
    "before_after" => before_after,
    "compare_numbers" => compare_numbers,
    "place_value" => place_value,
    "skip_counting" => skip_counting,
    "add_within_20" => add_within_20,
    "sub_within_20" => sub_within_20,
    "add_within_100" => add_within_100,
    "sub_within_100" => sub_within_100,
    "missing_number" => missing_number,
    "times_tables_2_5_10" => times_tables_2_5_10,
    "times_tables" => times_tables,
    "division_facts" => division_facts,
    "multiply_one_digit" => multiply_one_digit,
    "division_remainder" => division_remainder,
}

/// Generate `count` questions for a skill, easiest first. `None` if the skill has no generator.
pub fn generate<R: rand::RngCore>(
    skill_key: &str,
    rng: &mut R,
    count: usize,
) -> Option<Vec<Question>> {
    let f = lookup(skill_key)?;
    Some((0..count).map(|i| f(rng, i, count)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::{answers_match, parse_number};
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
                    assert!(!q.expression.is_empty());
                    assert!(answers_match(&q.answer, &q.answer));
                    match q.kind {
                        Kind::Choice => {
                            let ch = q.choices.as_ref().unwrap();
                            assert!(ch.len() >= 3, "{key}: {:?}", q);
                            assert_eq!(
                                ch.iter().filter(|c| answers_match(&q.answer, c)).count(),
                                1,
                                "{key}: {:?}",
                                q
                            );
                        }
                        Kind::Numeric => {
                            assert!(q.choices.is_none());
                            let v = parse_number(&q.answer).unwrap();
                            assert!(v.num >= 0, "{key}: negative answer {:?}", q);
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
            assert!(!contains_word(&t, "0 × "), "{key}: {t:?}");
            let plus_zero = t
                .match_indices("+ 0")
                .any(|(i, m)| !t[i + m.len()..].starts_with(|c: char| c.is_ascii_digit()));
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
}
