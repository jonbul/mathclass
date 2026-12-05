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
        L10n::new("Solve", "Resuelve", "Ebatzi")
    }
    pub fn how_many_stars() -> L10n {
        L10n::new(
            "How many stars are there?",
            "¿Cuántas estrellas hay?",
            "Zenbat izar daude?",
        )
    }
    pub fn next_number() -> L10n {
        L10n::new(
            "Which number comes next?",
            "¿Qué número va después?",
            "Zein zenbaki dator ondoren?",
        )
    }
    pub fn previous_number() -> L10n {
        L10n::new(
            "Which number comes before?",
            "¿Qué número va antes?",
            "Zein zenbaki dago aurretik?",
        )
    }
    pub fn between_number() -> L10n {
        L10n::new(
            "Which number is in between?",
            "¿Qué número está en medio?",
            "Zein zenbaki dago tartean?",
        )
    }
    pub fn compare_sign() -> L10n {
        L10n::new(
            "Choose the correct sign: <, > or =",
            "Elige el signo correcto: <, > o =",
            "Aukeratu ikur zuzena: <, > edo =",
        )
    }
    pub fn biggest() -> L10n {
        L10n::new(
            "Which number is the biggest?",
            "¿Cuál es el número mayor?",
            "Zein da zenbakirik handiena?",
        )
    }
    pub fn smallest() -> L10n {
        L10n::new(
            "Which number is the smallest?",
            "¿Cuál es el número menor?",
            "Zein da zenbakirik txikiena?",
        )
    }
    pub fn tens() -> L10n {
        L10n::new(
            "How many tens does this number have?",
            "¿Cuántas decenas tiene este número?",
            "Zenbat hamarreko ditu zenbaki honek?",
        )
    }
    pub fn ones() -> L10n {
        L10n::new(
            "How many ones does this number have?",
            "¿Cuántas unidades tiene este número?",
            "Zenbat unitate ditu zenbaki honek?",
        )
    }
    pub fn hundreds() -> L10n {
        L10n::new(
            "How many hundreds does this number have?",
            "¿Cuántas centenas tiene este número?",
            "Zenbat ehuneko ditu zenbaki honek?",
        )
    }
    pub fn sequence() -> L10n {
        L10n::new("Complete the sequence", "Completa la serie", "Osatu segida")
    }
    pub fn missing() -> L10n {
        L10n::new(
            "Which number is missing?",
            "¿Qué número falta?",
            "Zein zenbaki falta da?",
        )
    }
    pub fn remainder() -> L10n {
        L10n::new(
            "What is the remainder?",
            "¿Cuál es el resto?",
            "Zein da hondarra?",
        )
    }
    pub fn quotient() -> L10n {
        L10n::new(
            "What is the quotient?",
            "¿Cuál es el cociente?",
            "Zein da zatidura?",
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
                    Some(L10n::new(
                        format!("{x} = {} + {o}, so it has {t} tens", t * 10),
                        format!("{x} = {} + {o}, así que tiene {t} decenas", t * 10),
                        format!("{x} = {} + {o}, beraz {t} hamarreko ditu", t * 10),
                    )),
                )
            } else {
                numeric(
                    rng,
                    c,
                    prompts::ones(),
                    x.to_string(),
                    o,
                    3,
                    Some(L10n::new(
                        format!("{x} = {} + {o}, so it has {o} ones", t * 10),
                        format!("{x} = {} + {o}, así que tiene {o} unidades", t * 10),
                        format!("{x} = {} + {o}, beraz {o} unitate ditu", t * 10),
                    )),
                )
            }
        }
        _ => {
            let x: i64 = rng.gen_range(100..=999);
            let (h, t, o) = (x / 100, (x / 10) % 10, x % 10);
            let decomposition = format!("{x} = {} + {} + {o}", h * 100, t * 10);
            if rng.gen_bool(0.5) {
                numeric(
                    rng,
                    c,
                    prompts::hundreds(),
                    x.to_string(),
                    h,
                    3,
                    Some(L10n::new(
                        format!("{decomposition}, so it has {h} hundreds"),
                        format!("{decomposition}, así que tiene {h} centenas"),
                        format!("{decomposition}, beraz {h} ehuneko ditu"),
                    )),
                )
            } else {
                // "tens" in the full sense: how many tens fit in the tens digit position
                numeric(
                    rng,
                    c,
                    prompts::tens(),
                    x.to_string(),
                    t,
                    3,
                    Some(L10n::new(
                        format!("{decomposition}: the tens digit is {t}"),
                        format!("{decomposition}: la cifra de las decenas es {t}"),
                        format!("{decomposition}: hamarrekoen zifra {t} da"),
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
    let (t, o) = (a - a % 10, a % 10);
    let expl = if a < 100 {
        format!(
            "{a} × {b} = {t} × {b} + {o} × {b} = {} + {} = {p}",
            t * b,
            o * b
        )
    } else {
        format!("{a} × {b} = {p}")
    };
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

fn division_remainder<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let (dmax, qmax) = [(5, 5), (9, 9), (9, 20)][tier(i, n)];
    let d = rng.gen_range(2..=dmax);
    let q = rng.gen_range(1..=qmax);
    let r = rng.gen_range(1..d);
    let a = d * q + r;
    let expl = Some(L10n::same(format!("{a} = {d} × {q} + {r}")));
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

    #[test]
    fn unknown_skill() {
        let mut rng = StdRng::seed_from_u64(1);
        assert!(generate("nope", &mut rng, 10).is_none());
    }
}
