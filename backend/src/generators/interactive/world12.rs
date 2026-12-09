//! Interactive variants of world 12 (cycle 24): order the data (mean/median/mode), match
//! counters with their probabilities, order them by likelihood, place a probability on a 0…1
//! line (probability_basic) and match experiments with their number of outcomes
//! (combined_events).

use super::{distinct, frac_reduced, match_q, number_line_q, order_q, size, Line, Style};
use crate::generators::world12::{bag_text, experiment, outcomes_line, random_bag, COUNTERS};
use crate::generators::{int, tier, tr, Question};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// mean_median_mode: order the data values (the first step of a median).
pub(in crate::generators) fn mean_median_mode<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let count = [4, 5, 5][t];
    let hi = [20, 50, 99][t];
    let vals = distinct(rng, count, |r| r.gen_range(1..=hi), |v| *v);
    let items = vals.iter().map(|v| (int(*v), *v as f64, None)).collect();
    order_q(
        rng,
        false,
        Some(tr(
            "Sorted data (the median is in the middle):",
            "Datos ordenados (la mediana está en el centro):",
            "Datu ordenatuak (mediana erdian dago):",
            "Dades ordenades (la mediana és al centre):",
            "Datos ordenados (a mediana está no centro):",
        )),
        items,
    )
}

/// The likelihood order prompt (probability_basic order variant).
pub(crate) fn likely_order_prompt() -> L10n {
    tr(
        "Order from least likely to most likely",
        "Ordena de menos probable a más probable",
        "Ordenatu probabilitate txikienetik handienera",
        "Ordena de menys probable a més probable",
        "Ordena de menos probable a máis probable",
    )
}

/// probability_basic: a bag; match counters ↔ probabilities, order them by likelihood, or place
/// one probability on a 0…1 line.
pub(in crate::generators) fn probability_basic<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let colours = size(t, 3, 4).min(if t == 2 { 4 } else { 3 });
    let bag = random_bag(rng, colours, if t == 0 { 6 } else { 8 }, 20);
    let total: i64 = bag.iter().map(|b| b.1).sum();
    let bt = bag_text(&bag);
    match rng.gen_range(0..3) {
        0 => {
            let pairs = bag
                .iter()
                .map(|(c, k)| {
                    let f = frac_reduced(*k, total);
                    let line = if f == format!("{k}/{total}") {
                        format!("{}: {f}", COUNTERS[*c])
                    } else {
                        format!("{}: {k}/{total} = {f}", COUNTERS[*c])
                    };
                    (COUNTERS[*c].to_string(), f, line)
                })
                .collect();
            match_q(
                rng,
                tr(
                    "Match each counter with the probability of taking it",
                    "Relaciona cada ficha con la probabilidad de sacarla",
                    "Lotu fitxa bakoitza hura ateratzeko probabilitatearekin",
                    "Relaciona cada fitxa amb la probabilitat de treure-la",
                    "Relaciona cada ficha coa probabilidade de sacala",
                ),
                bt,
                tr(
                    format!("There are {total} counters:"),
                    format!("Hay {total} fichas:"),
                    format!("{total} fitxa daude:"),
                    format!("Hi ha {total} fitxes:"),
                    format!("Hai {total} fichas:"),
                ),
                pairs,
            )
        }
        1 => {
            let items = bag
                .iter()
                .map(|(c, k)| {
                    (
                        COUNTERS[*c].to_string(),
                        *k as f64,
                        Some(format!("{} {k}/{total}", COUNTERS[*c])),
                    )
                })
                .collect();
            let mut q = order_q(
                rng,
                false,
                Some(tr(
                    "The more counters of a kind, the more likely:",
                    "Cuantas más fichas de un tipo, más probable:",
                    "Mota bateko zenbat eta fitxa gehiago, orduan eta probableagoa:",
                    "Com més fitxes d’un tipus, més probable:",
                    "Canto máis fichas dun tipo, máis probable:",
                )),
                items,
            );
            q.prompt = likely_order_prompt();
            q.expression = bt;
            q
        }
        _ => {
            let mut b = bag.clone();
            b.shuffle(rng);
            let (c, k) = b[0];
            let line = Line {
                m: 0,
                s: 1,
                d: total,
                ticks: total + 1,
                style: Style::Frac,
            };
            let labels: Vec<i64> = if total % 2 == 0 {
                vec![total / 2]
            } else {
                vec![]
            };
            let cs = COUNTERS[c];
            let st = super::steps(k);
            let expl = tr(
                format!("{k} of the {total} counters are {cs}: P({cs}) = {k}/{total}, {} of 1/{total} from 0.", st.en),
                format!("{k} de las {total} fichas son {cs}: P({cs}) = {k}/{total}, {} de 1/{total} desde el 0.", st.es),
                format!("{total} fitxetatik {k} dira {cs}: P({cs}) = {k}/{total}, 1/{total}eko {} 0tik.", st.eu),
                format!("{k} de les {total} fitxes són {cs}: P({cs}) = {k}/{total}, {} d’1/{total} des del 0.", st.ca),
                format!("{k} das {total} fichas son {cs}: P({cs}) = {k}/{total}, {} de 1/{total} desde o 0.", st.gl),
            );
            number_line_q(
                tr(
                    "Place the probability on the number line",
                    "Coloca la probabilidad en la recta numérica",
                    "Kokatu probabilitatea zuzen numerikoan",
                    "Col·loca la probabilitat a la recta numèrica",
                    "Coloca a probabilidade na recta numérica",
                ),
                format!("{bt} → P({cs})"),
                line,
                k,
                &labels,
                expl,
            )
        }
    }
}

/// combined_events: match each experiment with its number of possible outcomes.
pub(in crate::generators) fn combined_events<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    use crate::generators::world12::EXPERIMENTS;
    let t = tier(i, n);
    let mut pool: Vec<&str> = EXPERIMENTS.to_vec();
    pool.shuffle(rng);
    pool.truncate(size(t, 3, 4));
    let pairs = pool
        .iter()
        .map(|k| {
            (
                k.to_string(),
                experiment(k).0.to_string(),
                format!("{k}: {}", outcomes_line(k)),
            )
        })
        .collect();
    match_q(
        rng,
        tr(
            "Match each experiment with its number of possible outcomes",
            "Relaciona cada experimento con su número de resultados posibles",
            "Lotu esperimentu bakoitza bere emaitza posibleen kopuruarekin",
            "Relaciona cada experiment amb el seu nombre de resultats possibles",
            "Relaciona cada experimento co seu número de resultados posibles",
        ),
        String::new(),
        tr(
            "Multiply the outcomes of each part (🪙 = 2, 🎲 = 6):",
            "Multiplica los resultados de cada parte (🪙 = 2, 🎲 = 6):",
            "Biderkatu zati bakoitzaren emaitzak (🪙 = 2, 🎲 = 6):",
            "Multiplica els resultats de cada part (🪙 = 2, 🎲 = 6):",
            "Multiplica os resultados de cada parte (🪙 = 2, 🎲 = 6):",
        ),
        pairs,
    )
}
