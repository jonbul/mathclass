//! Printable worksheets (cycle 38): a deterministic set of questions for one skill, in a
//! paper-friendly form (docs/API.md "Worksheets").
//!
//! Pure logic only (no database): the seed, the question generation and the conversion of every
//! practice question kind into something answerable with a pen. The route
//! (`routes::worksheets`) only checks access, the rate limit and wraps this.

use crate::{
    answer::{answers_match, Input},
    figure::Figure,
    generators::{self, Kind, Question},
    interactive::{self, Interactive, MatrixSize, NumberLineData},
    l10n::L10n,
    session_rules::SessionRules,
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Allowed `count` values (the first is the default).
pub const COUNTS: [usize; 2] = [10, 20];
/// Longest accepted seed.
pub const SEED_MAX_LEN: usize = 16;
/// Length of a server-made seed.
pub const NEW_SEED_LEN: usize = 6;
/// Rate limit: worksheets per user per window (every call counts).
pub const WORKSHEETS: usize = 60;
pub const WORKSHEETS_WINDOW_SECS: u64 = 600;
/// Candidates drawn at one position when one is not printable (never needed today: every
/// generator yields printable questions, asserted by the tests).
const PRINTABLE_TRIES: usize = 20;

pub const COUNT_RULES: &str = "count must be 10 or 20";
pub const SEED_RULES: &str = "seed must be 1 to 16 letters or digits";

/// `count` query value: absent/empty → 10; else exactly `10` or `20`.
pub fn parse_count(raw: Option<&str>) -> Result<usize, &'static str> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(COUNTS[0]),
        Some(s) => s
            .parse::<usize>()
            .ok()
            .filter(|c| COUNTS.contains(c))
            .ok_or(COUNT_RULES),
    }
}

/// `seed` query value: trimmed, uppercased, 1–16 of `A–Z` / `0–9`. `Ok(None)` = absent/empty
/// (the caller picks a new one).
pub fn parse_seed(raw: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let s = s.to_ascii_uppercase();
    let ok = s.len() <= SEED_MAX_LEN && s.chars().all(|c| c.is_ascii_alphanumeric());
    ok.then_some(Some(s)).ok_or(SEED_RULES)
}

/// A fresh seed: [`NEW_SEED_LEN`] characters of the join-code alphabet (no `I L O 0 1`).
pub fn new_seed<R: Rng + ?Sized>(rng: &mut R) -> String {
    let alphabet = crate::classroom::CODE_ALPHABET.as_bytes();
    (0..NEW_SEED_LEN)
        .map(|_| alphabet[rng.gen_range(0..alphabet.len())] as char)
        .collect()
}

/// The RNG of one sheet: depends only on the skill, the seed and the count.
fn sheet_rng(skill_key: &str, seed: &str, count: usize) -> StdRng {
    let digest = Sha256::digest(format!(
        "worksheet\u{1f}{skill_key}\u{1f}{seed}\u{1f}{count}"
    ));
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&digest);
    StdRng::from_seed(bytes)
}

// ------------------------------------------------------------------ paper form

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lettered {
    pub letter: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaperChoice {
    pub letter: String,
    pub text: String,
    pub label: Option<L10n>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaperMatch {
    /// Numbered 1, 2, … by the client.
    pub left: Vec<String>,
    pub right: Vec<Lettered>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaperOrder {
    pub items: Vec<Lettered>,
    pub direction: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaperAnswer {
    pub text: String,
    pub letter: Option<String>,
    pub label: Option<L10n>,
    pub letters: Option<Vec<String>>,
}

/// One question of a sheet (docs/API.md `WorksheetQuestion`): every key always present.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorksheetQuestion {
    pub number: usize,
    pub format: &'static str,
    pub input: &'static str,
    pub prompt: L10n,
    pub instruction: Option<L10n>,
    pub expression: String,
    pub figure: Option<Figure>,
    pub choices: Option<Vec<PaperChoice>>,
    #[serde(rename = "match")]
    pub match_: Option<PaperMatch>,
    pub order: Option<PaperOrder>,
    pub number_line: Option<NumberLineData>,
    pub matrix: Option<MatrixSize>,
    pub answer: PaperAnswer,
    pub working: Option<L10n>,
}

pub const WRITE: &str = "write";
pub const CHOICE: &str = "choice";
pub const MATRIX: &str = "matrix";

/// Every format a sheet question can have.
#[cfg_attr(not(test), allow(dead_code))]
pub const FORMATS: [&str; 6] = [
    WRITE,
    CHOICE,
    interactive::MATCH,
    interactive::ORDER,
    interactive::NUMBER_LINE,
    MATRIX,
];

/// Letter `A`, `B`, … of option `i` (at most 26 options).
fn letter(i: usize) -> Option<String> {
    (i < 26).then(|| char::from(b'A' + i as u8).to_string())
}

fn lettered(items: &[String]) -> Option<Vec<Lettered>> {
    items
        .iter()
        .enumerate()
        .map(|(i, t)| {
            Some(Lettered {
                letter: letter(i)?,
                text: t.clone(),
            })
        })
        .collect()
}

/// The fixed paper instruction of a format (`None` for `write`).
pub fn instruction(format: &str) -> Option<L10n> {
    let t = match format {
        CHOICE => L10n::new(
            "Circle the letter of the right answer.",
            "Rodea la letra de la respuesta correcta.",
            "Inguratu erantzun zuzenaren letra.",
            "Encercla la lletra de la resposta correcta.",
            "Rodea a letra da resposta correcta.",
        ),
        interactive::MATCH => L10n::new(
            "Write the letter of its partner next to each number.",
            "Escribe junto a cada número la letra de su pareja.",
            "Idatzi zenbaki bakoitzaren ondoan bere bikotearen letra.",
            "Escriu al costat de cada número la lletra de la seva parella.",
            "Escribe xunto a cada número a letra da súa parella.",
        ),
        interactive::ORDER => L10n::new(
            "Write the letters in the right order.",
            "Escribe las letras en el orden correcto.",
            "Idatzi letrak ordena zuzenean.",
            "Escriu les lletres en l’ordre correcte.",
            "Escribe as letras na orde correcta.",
        ),
        interactive::NUMBER_LINE => L10n::new(
            "Mark the answer on the number line with an arrow.",
            "Marca la respuesta en la recta numérica con una flecha.",
            "Markatu erantzuna zenbaki-zuzenean gezi batekin.",
            "Marca la resposta a la recta numèrica amb una fletxa.",
            "Marca a resposta na recta numérica cunha frecha.",
        ),
        MATRIX => L10n::new(
            "Write a number in every box of the matrix.",
            "Escribe un número en cada casilla de la matriz.",
            "Idatzi zenbaki bat matrizearen lauki bakoitzean.",
            "Escriu un nombre a cada casella de la matriu.",
            "Escribe un número en cada cela da matriz.",
        ),
        _ => return None,
    };
    Some(t)
}

/// The short text at the top of page 1.
pub fn sheet_instructions() -> L10n {
    L10n::new(
        "Answer every question in the space given. Show your working.",
        "Responde cada pregunta en el espacio indicado. Muestra tus cálculos.",
        "Erantzun galdera bakoitza emandako tokian. Erakutsi zure kalkuluak.",
        "Respon cada pregunta a l’espai indicat. Mostra els teus càlculs.",
        "Responde cada pregunta no espazo indicado. Amosa os teus cálculos.",
    )
}

fn nonempty(l: &L10n) -> bool {
    [&l.en, &l.es, &l.eu, &l.ca, &l.gl]
        .iter()
        .all(|s| !s.trim().is_empty())
}

fn plain_answer(text: String) -> PaperAnswer {
    PaperAnswer {
        text,
        letter: None,
        label: None,
        letters: None,
    }
}

/// The paper form of a generated question, numbered `number`. `None` when it can't be
/// answered with a pen (broken data, more than 26 options, an answer that isn't one of the
/// options…): the sheet then draws another candidate.
pub fn to_paper(number: usize, q: Question) -> Option<WorksheetQuestion> {
    if !nonempty(&q.prompt) || q.answer.trim().is_empty() {
        return None;
    }
    let kind = q.kind.as_str();
    let lowest_terms = q.lowest_terms;
    let stored = q.choices.clone();
    let (choices, inter) = interactive::payload(kind, q.input.as_str(), q.choices);
    let mut out = WorksheetQuestion {
        number,
        format: WRITE,
        input: q.input.as_str(),
        prompt: q.prompt,
        instruction: None,
        expression: q.expression,
        figure: q.figure,
        choices: None,
        match_: None,
        order: None,
        number_line: None,
        matrix: None,
        answer: plain_answer(q.answer.clone()),
        working: q.explanation.filter(nonempty),
    };
    match (q.kind, q.input) {
        (Kind::Numeric, Input::Matrix) => {
            let size = inter.matrix?;
            crate::answer::parse_matrix(&q.answer)
                .and_then(|m| crate::answer::reshape(m, size.rows, size.cols))?;
            out.format = MATRIX;
            out.matrix = Some(size);
        }
        (Kind::Numeric, input) => {
            if input.is_interactive() || input == Input::Choice || stored.is_some() {
                return None;
            }
        }
        (Kind::Choice, _) => {
            let choices = choices?;
            if !(2..=26).contains(&choices.len()) {
                return None;
            }
            // The correct option: the identical string, else the one equal by value.
            let exact: Vec<usize> = (0..choices.len())
                .filter(|&i| choices[i] == q.answer)
                .collect();
            let by_value: Vec<usize> = (0..choices.len())
                .filter(|&i| answers_match(&q.answer, &choices[i]))
                .collect();
            let idx = match (exact.as_slice(), by_value.as_slice()) {
                ([i], _) | ([], [i]) => *i,
                _ => return None,
            };
            let labels = inter.choice_labels;
            if labels.as_ref().is_some_and(|l| l.len() != choices.len()) {
                return None;
            }
            let label = |i: usize| labels.as_ref().map(|l| l[i].clone());
            out.format = CHOICE;
            out.answer = PaperAnswer {
                text: choices[idx].clone(),
                letter: letter(idx),
                label: label(idx),
                letters: None,
            };
            out.choices = Some(
                choices
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        Some(PaperChoice {
                            letter: letter(i)?,
                            text: c.clone(),
                            label: label(i),
                        })
                    })
                    .collect::<Option<_>>()?,
            );
        }
        (Kind::Match, _) | (Kind::Order, _) | (Kind::NumberLine, _) => {
            let data = stored
                .as_deref()
                .and_then(|c| interactive::decode(kind, c))?;
            match data {
                Interactive::Match(m) => {
                    let n = m.left.len();
                    if n < 2 || n != m.right.len() {
                        return None;
                    }
                    let perm = interactive::parse_permutation(&q.answer, n).ok()?;
                    let right = lettered(&m.right)?;
                    let letters: Vec<String> =
                        perm.iter().map(|&j| right[j].letter.clone()).collect();
                    let text = letters
                        .iter()
                        .enumerate()
                        .map(|(i, l)| format!("{} → {l}", i + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    out.answer = PaperAnswer {
                        text,
                        letter: None,
                        label: None,
                        letters: Some(letters),
                    };
                    out.match_ = Some(PaperMatch {
                        left: m.left,
                        right,
                    });
                }
                Interactive::Order(o) => {
                    let n = o.items.len();
                    if n < 2 {
                        return None;
                    }
                    let perm = interactive::parse_permutation(&q.answer, n).ok()?;
                    let items = lettered(&o.items)?;
                    let sep = if o.direction == "desc" { " > " } else { " < " };
                    out.answer = PaperAnswer {
                        text: perm
                            .iter()
                            .map(|&j| o.items[j].as_str())
                            .collect::<Vec<_>>()
                            .join(sep),
                        letter: None,
                        label: None,
                        letters: Some(perm.iter().map(|&j| items[j].letter.clone()).collect()),
                    };
                    out.order = Some(PaperOrder {
                        items,
                        direction: o.direction,
                    });
                }
                Interactive::NumberLine(n) => {
                    if interactive::check(kind, stored.as_deref(), &q.answer, &q.answer) != Ok(true)
                    {
                        return None;
                    }
                    out.number_line = Some(n);
                }
            }
            out.format = kind_format(kind);
        }
    }
    out.instruction = instruction(out.format);
    // a written answer that must be in lowest terms (the key shows that form): say so on paper
    if out.format == WRITE && lowest_terms && !asks_simplest(&out.prompt) {
        out.instruction = Some(simplest_form());
    }
    Some(out)
}

/// Whether a prompt already asks for the simplest form ("lowest terms" in English).
fn asks_simplest(prompt: &L10n) -> bool {
    let en = prompt.en.to_lowercase();
    en.contains("lowest terms") || en.contains("simplest form") || en.contains("simplif")
}

/// Paper instruction for a written fraction answer (cycle 38 QA): the key gives the simplest
/// form, so the sheet says so.
pub fn simplest_form() -> L10n {
    L10n::new(
        "Give the answer in its simplest form.",
        "Da el resultado en su forma más simple.",
        "Eman emaitza bere forma sinpleenean.",
        "Dona el resultat en la forma més simple.",
        "Dá o resultado na súa forma máis simple.",
    )
}

fn kind_format(kind: &str) -> &'static str {
    match kind {
        interactive::MATCH => interactive::MATCH,
        interactive::ORDER => interactive::ORDER,
        _ => interactive::NUMBER_LINE,
    }
}

/// The questions of a sheet: `count` printable questions of `skill_key` from `seed`, easiest
/// first, keeping the session rules. `None` if the skill has no generator.
pub fn questions(skill_key: &str, seed: &str, count: usize) -> Option<Vec<WorksheetQuestion>> {
    let mut rng = sheet_rng(skill_key, seed, count);
    // The skill must have a generator (checked once, so a missing one is `None`, not a short
    // sheet).
    generators::generate_at(skill_key, &mut StdRng::seed_from_u64(0), 0, count)?;
    let mut rules = SessionRules::new();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let q = rules.next_at(i, count, |p| {
            let mut last = None;
            for _ in 0..PRINTABLE_TRIES {
                let q = generators::generate_at(skill_key, &mut rng, p, count)?;
                if to_paper(0, q.clone()).is_some() {
                    return Some(q);
                }
                last = Some(q);
            }
            last
        })?;
        if let Some(p) = to_paper(i + 1, q) {
            out.push(p);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod db_tests;
