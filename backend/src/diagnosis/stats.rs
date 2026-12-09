//! World 12 (statistics & probability): a stored question recovered as structured data from its
//! expression, English prompt and figure (docs/API.md "World 12 notation"), solved independently
//! of the generators, plus the mistake heuristics.

use super::problem::{gcd, int_tok, q};
use super::{eval, inverted, l5, n, par, rs, Cand, Given};
use crate::answer::Ratio;
use crate::figure::Figure;
use crate::l10n::L10n;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "mean_median_mode",
    "range_spread",
    "read_charts",
    "pie_charts",
    "probability_basic",
    "combined_events",
];

/// How a probability is to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PForm {
    Fraction,
    Percent,
    Decimal,
    /// One of the likelihood words (choice).
    Likely,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stats {
    Mean(Vec<i64>),
    Median(Vec<i64>),
    Mode(Vec<i64>),
    /// The list without its `?`, and the mean of the whole list.
    MissingMean {
        known: Vec<i64>,
        mean: i64,
    },
    Range(Vec<i64>),
    MissingRange {
        known: Vec<i64>,
        range: i64,
        largest: bool,
    },
    Spread {
        sets: Vec<(String, Vec<i64>)>,
        most: bool,
    },
    /// `±value` terms of a chart sum (`🍎 − 🍌 = ?`).
    ChartSum(Vec<(i64, i64)>),
    /// Pie chart: the asked sector's angle; `count` = Some(n people) for counts.
    Pie {
        angle: i64,
        percent: bool,
        count: Option<i64>,
    },
    /// `fav` of `total` equally likely outcomes (`total` = 360 for unequal spinner sectors).
    Prob {
        fav: i64,
        total: i64,
        form: PForm,
    },
    /// Number of outcomes of independent parts (2 = coin, 6 = die).
    Outcomes(Vec<i64>),
    /// Two independent events: P = p1 × p2 (`fav`/`total` = the counted answer).
    Both {
        p1: Ratio,
        p2: Ratio,
    },
    /// Two dice: an outcome count out of 36 (sums, doubles).
    Dice2 {
        fav: i64,
    },
    /// One counter: A or B (mutually exclusive).
    Or {
        a: i64,
        b: i64,
        total: i64,
    },
    /// Two counters of the same kind, with or without replacement.
    Draw2 {
        k: i64,
        total: i64,
        with: bool,
    },
}

// ------------------------------------------------------------------ parsing helpers

fn ints(s: &str) -> Option<Vec<i64>> {
    s.split(", ").map(int_tok).collect()
}

/// A data list with exactly one `?`: the other numbers.
fn ints_with_hole(s: &str) -> Option<Vec<i64>> {
    let parts: Vec<&str> = s.split(", ").collect();
    (parts.iter().filter(|p| **p == "?").count() == 1).then_some(())?;
    parts
        .into_iter()
        .filter(|p| *p != "?")
        .map(int_tok)
        .collect()
}

/// The whole number right after `marker` in `text` (`… is 6.` → 6).
fn num_after(text: &str, marker: &str) -> Option<i64> {
    let rest = &text[text.find(marker)? + marker.len()..];
    let tok: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '−' || *c == '-')
        .collect();
    int_tok(&tok)
}

/// The text between `start` and the next `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let i = text.find(start)? + start.len();
    let j = text[i..].find(end)? + i;
    Some(&text[i..j])
}

/// A bag `3 🔴, 5 🟦` → [(counter, count)].
fn bag(s: &str) -> Option<Vec<(String, i64)>> {
    s.split(", ")
        .map(|p| {
            let (k, c) = p.split_once(' ')?;
            let k: i64 = k.parse().ok()?;
            (k > 0 && !c.is_empty() && !c.contains(' ')).then(|| (c.to_string(), k))
        })
        .collect()
}

/// A die event in the English forms of docs/API.md → the faces it holds for.
fn die_faces(ev: &str) -> Option<Vec<i64>> {
    let all = 1..=6i64;
    let ev = ev.trim();
    Some(match ev {
        "an even number" => all.filter(|x| x % 2 == 0).collect(),
        "an odd number" => all.filter(|x| x % 2 == 1).collect(),
        "a multiple of 3" => all.filter(|x| x % 3 == 0).collect(),
        "a number from 1 to 6" => all.collect(),
        _ => {
            if let Some(k) = ev.strip_prefix("a number greater than ") {
                let k: i64 = k.parse().ok()?;
                all.filter(|x| *x > k).collect()
            } else if let Some(k) = ev.strip_prefix("a number less than ") {
                let k: i64 = k.parse().ok()?;
                all.filter(|x| *x < k).collect()
            } else if let Some(k) = ev.strip_prefix("a number that is not ") {
                let k: i64 = k.parse().ok()?;
                all.filter(|x| *x != k).collect()
            } else {
                let k: i64 = ev.strip_prefix("a ")?.parse().ok()?;
                all.filter(|x| *x == k).collect()
            }
        }
    })
}

/// The asked event of "… probability of getting X?" / "How likely is it to get X?".
fn getting(p: &str) -> Option<&str> {
    between(p, "probability of getting ", "?").or_else(|| between(p, "likely is it to get ", "?"))
}

fn pform(e: &str, p: &str) -> PForm {
    if p.contains("How likely") {
        PForm::Likely
    } else if e.ends_with("?%") {
        PForm::Percent
    } else if p.contains("as a decimal") {
        PForm::Decimal
    } else {
        PForm::Fraction
    }
}

/// Recover the problem behind a world 12 question. `None` for anything unexpected.
pub fn parse(key: &str, e: &str, p: &str, fig: Option<&Figure>) -> Option<Stats> {
    let e = e.trim();
    use Stats as S;
    Some(match key {
        "mean_median_mode" => {
            if p.contains("mean of these numbers is ") {
                S::MissingMean {
                    known: ints_with_hole(e)?,
                    mean: num_after(p, "mean of these numbers is ")?,
                }
            } else {
                let v = ints(e)?;
                (v.len() >= 2).then_some(())?;
                if p.contains("the mean") {
                    S::Mean(v)
                } else if p.contains("the median") {
                    S::Median(v)
                } else if p.contains("the mode") {
                    S::Mode(v)
                } else {
                    return None;
                }
            }
        }
        "range_spread" => {
            if e.contains(": ") {
                let sets: Option<Vec<(String, Vec<i64>)>> = e
                    .split("; ")
                    .map(|s| {
                        let (name, d) = s.split_once(": ")?;
                        Some((name.to_string(), ints(d)?))
                    })
                    .collect();
                let most = if p.contains("most spread") {
                    true
                } else if p.contains("least spread") {
                    false
                } else {
                    return None;
                };
                S::Spread { sets: sets?, most }
            } else if e.contains('?') {
                S::MissingRange {
                    known: ints_with_hole(e)?,
                    range: num_after(p, "range of the data is ")?,
                    largest: if p.contains("is the largest") {
                        true
                    } else if p.contains("is the smallest") {
                        false
                    } else {
                        return None;
                    },
                }
            } else {
                S::Range(ints(e)?)
            }
        }
        "read_charts" => {
            let (cats, vals) = match fig? {
                Figure::BarChart {
                    categories, values, ..
                }
                | Figure::Table {
                    categories, values, ..
                } => (categories, values),
                _ => return None,
            };
            let body = e.strip_suffix(" = ?")?;
            let toks: Vec<&str> = body.split(' ').collect();
            let mut terms = Vec::new();
            let mut sign = 1;
            for (k, t) in toks.iter().enumerate() {
                if k % 2 == 1 {
                    sign = match *t {
                        "+" => 1,
                        "−" => -1,
                        _ => return None,
                    };
                } else {
                    let j = cats.iter().position(|c| c == t)?;
                    terms.push((sign, vals[j]));
                }
            }
            (toks.len() % 2 == 1).then_some(())?;
            S::ChartSum(terms)
        }
        "pie_charts" => {
            let Figure::PieChart { sectors, .. } = fig? else {
                return None;
            };
            let (count, rest) = match e.strip_prefix("n = ") {
                Some(r) => {
                    let (nn, rest) = r.split_once(" → ")?;
                    (Some(int_tok(nn)?), rest)
                }
                None => (None, e),
            };
            let (label, percent) = if let Some(l) = rest.strip_suffix(" = ?%") {
                (l, true)
            } else {
                (rest.strip_suffix(" = ?")?, false)
            };
            (!(percent && count.is_some())).then_some(())?;
            let angle: i64 = sectors
                .iter()
                .filter(|s| s.label == label)
                .map(|s| s.angle)
                .sum();
            (angle > 0 && sectors.iter().map(|s| s.angle).sum::<i64>() == 360).then_some(())?;
            S::Pie {
                angle,
                percent,
                count,
            }
        }
        "probability_basic" => {
            let form = pform(e, p);
            if let Some(rest) = e.strip_prefix("🎲 → P") {
                (rest == " = ?" || rest == " = ?%").then_some(())?;
                let faces = die_faces(getting(p)?)?;
                S::Prob {
                    fav: faces.len() as i64,
                    total: 6,
                    form,
                }
            } else if let Some(rest) = e.strip_prefix("🪙 → P") {
                (rest == " = ?").then_some(())?;
                let ev = getting(p)?;
                (ev == "heads" || ev == "tails").then_some(())?;
                S::Prob {
                    fav: 1,
                    total: 2,
                    form,
                }
            } else if let Some((b, asked)) = e.split_once(" → P(") {
                let b = bag(b)?;
                let c = asked.split_once(')')?.0;
                let fav = b.iter().find(|(x, _)| x == c).map(|(_, k)| *k).unwrap_or(0);
                S::Prob {
                    fav,
                    total: b.iter().map(|(_, k)| k).sum(),
                    form,
                }
            } else {
                let c = e.strip_prefix("P(")?.split_once(')')?.0;
                let Figure::PieChart {
                    sectors,
                    spinner: true,
                } = fig?
                else {
                    return None;
                };
                let equal = sectors.iter().all(|s| s.angle == sectors[0].angle);
                if equal {
                    S::Prob {
                        fav: sectors.iter().filter(|s| s.label == c).count() as i64,
                        total: sectors.len() as i64,
                        form,
                    }
                } else {
                    S::Prob {
                        fav: sectors
                            .iter()
                            .filter(|s| s.label == c)
                            .map(|s| s.angle)
                            .sum(),
                        total: 360,
                        form,
                    }
                }
            }
        }
        "combined_events" => {
            let (exp, asked) = e.split_once(" → ")?;
            if asked == "n = ?" {
                let parts: Option<Vec<i64>> = exp
                    .split(' ')
                    .map(|x| match x {
                        "🪙" => Some(2),
                        "🎲" => Some(6),
                        _ => None,
                    })
                    .collect();
                return Some(S::Outcomes(parts?));
            }
            (asked == "P = ?").then_some(())?;
            match exp {
                "🪙 🎲" => {
                    let ev = getting(p)?;
                    let (face, die) = ev.split_once(" and ")?;
                    (face == "heads" || face == "tails").then_some(())?;
                    let faces = die_faces(die)?;
                    S::Both {
                        p1: q(1, 2),
                        p2: q(faces.len() as i64, 6),
                    }
                }
                "🎲 🎲" => {
                    let ev = getting(p)?;
                    if ev == "the same number on both dice" {
                        S::Dice2 { fav: 6 }
                    } else if let Some(s) = ev.strip_prefix("a total of ") {
                        let s: i64 = s.parse().ok()?;
                        let fav = (1..=6)
                            .flat_map(|a| (1..=6).map(move |b| a + b))
                            .filter(|x| *x == s)
                            .count() as i64;
                        S::Dice2 { fav }
                    } else {
                        let one = ev.strip_suffix(" on both dice")?;
                        let c = die_faces(one)?.len() as i64;
                        S::Both {
                            p1: q(c, 6),
                            p2: q(c, 6),
                        }
                    }
                }
                "🪙 🪙" | "🪙 🪙 🪙" => {
                    let ev = getting(p)?;
                    let coins = exp.split(' ').count() as i64;
                    let outcomes = 1i64 << coins;
                    let fav = match (ev, coins) {
                        ("two heads" | "two tails", 2) => 1,
                        ("one head and one tail", 2) => 2,
                        ("three heads", 3) => 1,
                        _ => return None,
                    };
                    S::Prob {
                        fav,
                        total: outcomes,
                        form: PForm::Fraction,
                    }
                }
                _ => {
                    let b = bag(exp)?;
                    let total: i64 = b.iter().map(|(_, k)| k).sum();
                    let count = |c: &str| b.iter().find(|(x, _)| x == c).map(|(_, k)| *k);
                    if let Some(both) = between(p, "both are ", "?") {
                        S::Draw2 {
                            k: count(both)?,
                            total,
                            with: !p.contains("without"),
                        }
                    } else {
                        let ev = between(p, "that it is ", "?")?;
                        let (a, bb) = ev.split_once(" or ")?;
                        S::Or {
                            a: count(a)?,
                            b: count(bb)?,
                            total,
                        }
                    }
                }
            }
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------ solving

fn sum(v: &[i64]) -> i64 {
    v.iter().sum()
}

fn sorted(v: &[i64]) -> Vec<i64> {
    let mut s = v.to_vec();
    s.sort_unstable();
    s
}

fn median(v: &[i64]) -> Ratio {
    let s = sorted(v);
    let k = s.len();
    if k % 2 == 1 {
        eval::int(s[k / 2])
    } else {
        q(s[k / 2 - 1] + s[k / 2], 2)
    }
}

fn middle_as_written(v: &[i64]) -> Ratio {
    let k = v.len();
    if k % 2 == 1 {
        eval::int(v[k / 2])
    } else {
        q(v[k / 2 - 1] + v[k / 2], 2)
    }
}

/// The most frequent value, when exactly one value is the most frequent (and repeats).
fn mode(v: &[i64]) -> Option<i64> {
    let freq = |x: i64| v.iter().filter(|y| **y == x).count();
    let top = v.iter().map(|x| freq(*x)).max()?;
    let mut tops: Vec<i64> = v.iter().copied().filter(|x| freq(*x) == top).collect();
    tops.sort_unstable();
    tops.dedup();
    (top >= 2 && tops.len() == 1).then(|| tops[0])
}

fn range(v: &[i64]) -> i64 {
    v.iter().max().unwrap_or(&0) - v.iter().min().unwrap_or(&0)
}

impl Stats {
    /// The correct answer (numbers, a likelihood word, a set letter).
    pub fn answer(&self) -> Option<super::problem::Ans> {
        use super::problem::Ans;
        use Stats as S;
        let num = |r: Ratio| Some(Ans::Num(r));
        match self {
            S::Mean(v) => num(q(sum(v), v.len() as i64)),
            S::Median(v) => num(median(v)),
            S::Mode(v) => num(eval::int(mode(v)?)),
            S::MissingMean { known, mean } => {
                num(eval::int(mean * (known.len() as i64 + 1) - sum(known)))
            }
            S::Range(v) => num(eval::int(range(v))),
            S::MissingRange {
                known,
                range,
                largest,
            } => {
                let v = if *largest {
                    known.iter().min()? + range
                } else {
                    known.iter().max()? - range
                };
                // The missing value really is the largest / smallest.
                let ok = if *largest {
                    known.iter().all(|x| *x < v)
                } else {
                    known.iter().all(|x| *x > v)
                };
                ok.then_some(Ans::Num(eval::int(v)))
            }
            S::Spread { sets, most } => {
                let rs: Vec<i64> = sets.iter().map(|(_, v)| range(v)).collect();
                let best = if *most {
                    *rs.iter().max()?
                } else {
                    *rs.iter().min()?
                };
                let hits: Vec<&String> = sets
                    .iter()
                    .zip(&rs)
                    .filter(|(_, r)| **r == best)
                    .map(|((nm, _), _)| nm)
                    .collect();
                (hits.len() == 1).then(|| Ans::Text(hits[0].clone()))
            }
            S::ChartSum(terms) => num(eval::int(terms.iter().map(|(s, v)| s * v).sum())),
            S::Pie {
                angle,
                percent,
                count,
            } => {
                let f = q(*angle, 360);
                match (percent, count) {
                    (true, _) => num(eval::mul(f, eval::int(100))?),
                    (false, Some(people)) => num(eval::mul(f, eval::int(*people))?),
                    _ => num(f),
                }
            }
            S::Prob { fav, total, form } => {
                let p = q(*fav, *total);
                match form {
                    PForm::Percent => num(eval::mul(p, eval::int(100))?),
                    PForm::Likely => Some(Ans::Text(likelihood(p).into())),
                    _ => num(p),
                }
            }
            S::Outcomes(parts) => num(eval::int(parts.iter().product())),
            S::Both { p1, p2 } => num(eval::mul(*p1, *p2)?),
            S::Dice2 { fav } => num(q(*fav, 36)),
            S::Or { a, b, total } => num(q(a + b, *total)),
            S::Draw2 { k, total, with } => num(draw2(*k, *total, *with)),
        }
    }
}

fn draw2(k: i64, total: i64, with: bool) -> Ratio {
    if with {
        q(k * k, total * total)
    } else {
        q(k * (k - 1), total * (total - 1))
    }
}

/// The likelihood word of a probability (docs/API.md "Choice labels").
fn likelihood(p: Ratio) -> &'static str {
    if p.num == 0 {
        "impossible"
    } else if p.num == p.den {
        "certain"
    } else if p.num * 2 == p.den {
        "even_chance"
    } else if p.num * 2 < p.den {
        "unlikely"
    } else {
        "likely"
    }
}

// ------------------------------------------------------------------ heuristics

/// `a/b = c/d` (or `a/b` when it does not simplify).
fn frac_line(a: i64, b: i64) -> String {
    if gcd(a, b) == 1 {
        format!("{a}/{b}")
    } else {
        format!("{a}/{b} = {}", rs(q(a, b)))
    }
}

fn list(v: &[i64]) -> String {
    v.iter().map(|x| n(*x)).collect::<Vec<_>>().join(", ")
}

/// Decimal form of a ratio for messages (`6.4`), or `a/b`.
fn ds(r: Ratio) -> String {
    super::ds(r)
}

fn mean_msg(v: &[i64], wrong: i64) -> L10n {
    let k = v.len();
    let s = sum(v);
    let m = ds(q(s, k as i64));
    l5!(
        "Divide the total by the number of values: there are {k} values, so {s} ÷ {k} = {m}, not ÷ {wrong}.",
        "Divide el total entre el número de valores: hay {k} valores, así que {s} ÷ {k} = {m}, no ÷ {wrong}.",
        "Zatitu guztizkoa balio kopuruaz: {k} balio daude; beraz, {s} ÷ {k} = {m}, ez ÷ {wrong}.",
        "Divideix el total entre el nombre de valors: hi ha {k} valors, així que {s} ÷ {k} = {m}, no ÷ {wrong}.",
        "Divide o total entre o número de valores: hai {k} valores, así que {s} ÷ {k} = {m}, non ÷ {wrong}.",
    )
}

fn prob_text(fav: i64, total: i64, form: PForm) -> String {
    let p = q(fav, total);
    match form {
        PForm::Percent => format!("{}%", ds(eval::mul(p, eval::int(100)).unwrap_or(p))),
        PForm::Decimal => format!("{} = {}", frac_line(fav, total), ds(p)),
        _ => frac_line(fav, total),
    }
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Stats(st) = p else {
        return;
    };
    use Stats as S;
    match st {
        S::Mean(v) => {
            let k = v.len() as i64;
            let s = sum(v);
            for w in [k - 1, k + 1] {
                out.push(Cand::num("mean_wrong_count", q(s, w), mean_msg(v, w)));
            }
            let m = ds(q(s, k));
            let msg = l5!(
                "The mean is the total divided by the number of values, not the middle or the most common value: {s} ÷ {k} = {m}.",
                "La media es el total dividido entre el número de valores, no el valor central ni el más frecuente: {s} ÷ {k} = {m}.",
                "Batez bestekoa guztizkoa zati balio kopurua da, ez erdiko balioa edo ohikoena: {s} ÷ {k} = {m}.",
                "La mitjana és el total dividit entre el nombre de valors, no el valor central ni el més freqüent: {s} ÷ {k} = {m}.",
                "A media é o total dividido entre o número de valores, non o valor central nin o máis frecuente: {s} ÷ {k} = {m}.",
            );
            out.push(Cand::num("mode_median_confused", median(v), msg.clone()));
            if let Some(mo) = mode(v) {
                out.push(Cand::int("mode_median_confused", mo, msg));
            }
        }
        S::Median(v) => {
            let srt = list(&sorted(v));
            let md = ds(median(v));
            out.push(Cand::num(
                "median_not_sorted",
                middle_as_written(v),
                l5!(
                    "Sort the values first: {srt}. Then the middle is {md}.",
                    "Primero ordena los valores: {srt}. Entonces el centro es {md}.",
                    "Lehenik ordenatu balioak: {srt}. Orduan, erdikoa {md} da.",
                    "Primer ordena els valors: {srt}. Aleshores el centre és {md}.",
                    "Primeiro ordena os valores: {srt}. Entón o centro é {md}.",
                ),
            ));
            let msg = l5!(
                "The median is the middle value of the sorted list ({srt}), not the most common value or the mean: {md}.",
                "La mediana es el valor central de la lista ordenada ({srt}), no el más frecuente ni la media: {md}.",
                "Mediana zerrenda ordenatuaren ({srt}) erdiko balioa da, ez ohikoena edo batez bestekoa: {md}.",
                "La mediana és el valor central de la llista ordenada ({srt}), no el més freqüent ni la mitjana: {md}.",
                "A mediana é o valor central da lista ordenada ({srt}), non o máis frecuente nin a media: {md}.",
            );
            if let Some(mo) = mode(v) {
                out.push(Cand::int("mode_median_confused", mo, msg.clone()));
            }
            out.push(Cand::num(
                "mode_median_confused",
                q(sum(v), v.len() as i64),
                msg,
            ));
        }
        S::Mode(v) => {
            let Some(mo) = mode(v) else { return };
            let times = v.iter().filter(|x| **x == mo).count();
            let msg = l5!(
                "The mode is the value that appears most often, not the middle value or the mean: {mo} ({times} times).",
                "La moda es el valor que más se repite, no el valor central ni la media: {mo} ({times} veces).",
                "Moda gehien errepikatzen den balioa da, ez erdiko balioa edo batez bestekoa: {mo} ({times} aldiz).",
                "La moda és el valor que més es repeteix, no el valor central ni la mitjana: {mo} ({times} vegades).",
                "A moda é o valor que máis se repite, non o valor central nin a media: {mo} ({times} veces).",
            );
            out.push(Cand::num("mode_median_confused", median(v), msg.clone()));
            out.push(Cand::num(
                "mode_median_confused",
                q(sum(v), v.len() as i64),
                msg,
            ));
        }
        S::MissingMean { known, mean } => {
            let k = known.len() as i64 + 1;
            let s = sum(known);
            let t = mean * k;
            let x = t - s;
            out.push(Cand::int(
                "mean_wrong_count",
                mean * (k - 1) - s,
                l5!(
                    "Count the missing number too: there are {k} numbers, so the total is {mean} × {k} = {t}, and {t} − {s} = {x}.",
                    "Cuenta también el número que falta: hay {k} números, así que el total es {mean} × {k} = {t}, y {t} − {s} = {x}.",
                    "Zenbatu falta den zenbakia ere: {k} zenbaki daude; beraz, guztira {mean} × {k} = {t} da, eta {t} − {s} = {x}.",
                    "Compta també el nombre que falta: hi ha {k} nombres, així que el total és {mean} × {k} = {t}, i {t} − {s} = {x}.",
                    "Conta tamén o número que falta: hai {k} números, así que o total é {mean} × {k} = {t}, e {t} − {s} = {x}.",
                ),
            ));
        }
        S::Range(v) => {
            let (mx, mn) = (*v.iter().max().unwrap_or(&0), *v.iter().min().unwrap_or(&0));
            let line = format!("{} − {} = {}", n(mx), par(mn), n(mx - mn));
            out.push(Cand::int(
                "range_is_max",
                mx,
                l5!(
                    "The range is the largest value minus the smallest: {line}.",
                    "El recorrido es el valor mayor menos el menor: {line}.",
                    "Ibiltartea balio handiena ken txikiena da: {line}.",
                    "El recorregut és el valor més gran menys el més petit: {line}.",
                    "O percorrido é o valor maior menos o menor: {line}.",
                ),
            ));
        }
        S::Spread { sets, most } => {
            let Some(super::problem::Ans::Text(right)) = st.answer() else {
                return;
            };
            let maxes: Vec<i64> = sets.iter().map(|(_, v)| *v.iter().max().unwrap()).collect();
            let best = *maxes.iter().max().unwrap();
            let by_value: Vec<&String> = sets
                .iter()
                .zip(&maxes)
                .filter(|(_, m)| **m == best)
                .map(|((nm, _), _)| nm)
                .collect();
            // "Most spread out" read as "has the biggest values".
            if *most && by_value.len() == 1 {
                out.push(Cand::text(
                    "range_is_max",
                    by_value[0].clone(),
                    l5!(
                        "Compare the ranges (largest − smallest of each set), not the values themselves: the answer is {right}.",
                        "Compara los recorridos (mayor − menor de cada conjunto), no los valores: la respuesta es {right}.",
                        "Alderatu ibiltarteak (multzo bakoitzaren handiena − txikiena), ez balioak: erantzuna {right} da.",
                        "Compara els recorreguts (el més gran − el més petit de cada conjunt), no els valors: la resposta és {right}.",
                        "Compara os percorridos (maior − menor de cada conxunto), non os valores: a resposta é {right}.",
                    ),
                ));
            }
        }
        S::ChartSum(terms) => {
            if let [(1, a), (-1, b)] = terms.as_slice() {
                let d = a - b;
                out.push(Cand::int(
                    "wrong_operation",
                    a + b,
                    l5!(
                        "“How many more” is a difference: subtract, {a} − {b} = {d}.",
                        "«¿Cuántos más?» es una diferencia: resta, {a} − {b} = {d}.",
                        "«Zenbat gehiago?» kendura bat da: kendu, {a} − {b} = {d}.",
                        "«Quants més?» és una diferència: resta, {a} − {b} = {d}.",
                        "«Cantos máis?» é unha diferenza: resta, {a} − {b} = {d}.",
                    ),
                ));
            }
        }
        S::Pie {
            angle,
            percent,
            count,
        } => {
            let a = *angle;
            let f = frac_line(a, 360);
            match (percent, count) {
                (true, _) => {
                    let pc = ds(eval::mul(q(a, 360), eval::int(100)).unwrap_or(q(0, 1)));
                    out.push(Cand::int(
                        "used_angle",
                        a,
                        l5!(
                            "{a}° is the angle of the sector. As a share of the circle: {f} = {pc}%.",
                            "{a}° es el ángulo del sector. Como parte del círculo: {f} = {pc} %.",
                            "{a}° sektorearen angelua da. Zirkuluaren zati gisa: {f} = % {pc}.",
                            "{a}° és l’angle del sector. Com a part del cercle: {f} = {pc} %.",
                            "{a}° é o ángulo do sector. Como parte do círculo: {f} = {pc} %.",
                        ),
                    ));
                    let rest = 100 - (a * 100 / 360);
                    if (a * 100) % 360 == 0 {
                        out.push(Cand::int(
                            "complement",
                            rest,
                            l5!(
                                "That is the rest of the circle. The sector itself: {f} = {pc}%.",
                                "Eso es el resto del círculo. El sector: {f} = {pc} %.",
                                "Hori zirkuluaren gainerakoa da. Sektorea bera: {f} = % {pc}.",
                                "Això és la resta del cercle. El sector: {f} = {pc} %.",
                                "Iso é o resto do círculo. O sector: {f} = {pc} %.",
                            ),
                        ));
                    }
                }
                (false, Some(people)) => {
                    let c = ds(eval::mul(q(a, 360), eval::int(*people)).unwrap_or(q(0, 1)));
                    let fr = rs(q(a, 360));
                    out.push(Cand::int(
                        "used_angle",
                        a,
                        l5!(
                            "{a}° is the angle, not the number of people. The sector is {f} of the circle, and {fr} of {people} is {c}.",
                            "{a}° es el ángulo, no el número de personas. El sector es {f} del círculo, y {fr} de {people} es {c}.",
                            "{a}° angelua da, ez pertsona kopurua. Sektorea zirkuluaren {f} da, eta {people}ren {fr} {c} da.",
                            "{a}° és l’angle, no el nombre de persones. El sector és {f} del cercle, i {fr} de {people} és {c}.",
                            "{a}° é o ángulo, non o número de persoas. O sector é {f} do círculo, e {fr} de {people} é {c}.",
                        ),
                    ));
                }
                _ => {
                    let o = 360 - a;
                    if o > 0 {
                        let rf = frac_line(o, 360);
                        out.push(Cand::num(
                            "complement",
                            q(o, 360),
                            l5!(
                                "{rf} is the rest of the circle. The sector itself: {f}.",
                                "{rf} es el resto del círculo. El sector: {f}.",
                                "{rf} zirkuluaren gainerakoa da. Sektorea bera: {f}.",
                                "{rf} és la resta del cercle. El sector: {f}.",
                                "{rf} é o resto do círculo. O sector: {f}.",
                            ),
                        ));
                        out.push(Cand::num(
                            "part_over_part",
                            q(a, o),
                            l5!(
                                "Compare the sector with the whole circle (360°), not with the rest ({o}°): {f}.",
                                "Compara el sector con el círculo entero (360°), no con el resto ({o}°): {f}.",
                                "Alderatu sektorea zirkulu osoarekin (360°), ez gainerakoarekin ({o}°): {f}.",
                                "Compara el sector amb el cercle sencer (360°), no amb la resta ({o}°): {f}.",
                                "Compara o sector co círculo enteiro (360°), non co resto ({o}°): {f}.",
                            ),
                        ));
                    }
                }
            }
        }
        S::Prob { fav, total, form } => {
            if *form == PForm::Likely {
                return;
            }
            let (fv, tt) = (*fav, *total);
            let pt = prob_text(fv, tt, *form);
            // Unequal spinner sectors (degrees): no "count" mistakes.
            if tt != 360 {
                out.push(Cand::int(
                    "probability_as_count",
                    fv,
                    l5!(
                        "{fv} is how many outcomes are favourable. The probability is that number out of all {tt}: {pt}.",
                        "{fv} es cuántos resultados son favorables. La probabilidad es ese número entre el total, {tt}: {pt}.",
                        "{fv} da zenbat emaitza diren aldekoak. Probabilitatea kopuru hori zati guztizkoa da ({tt}): {pt}.",
                        "{fv} és quants resultats són favorables. La probabilitat és aquest nombre entre el total, {tt}: {pt}.",
                        "{fv} é cantos resultados son favorables. A probabilidade é ese número entre o total, {tt}: {pt}.",
                    ),
                ));
            }
            if *form == PForm::Percent {
                return;
            }
            let o = tt - fv;
            if o > 0 && fv > 0 {
                out.push(Cand::num(
                    "part_over_part",
                    q(fv, o),
                    l5!(
                        "Divide by the total ({tt}), not by the other outcomes ({o}): {pt}.",
                        "Divide entre el total ({tt}), no entre los otros resultados ({o}): {pt}.",
                        "Zatitu guztizkoaz ({tt}), ez gainerako emaitzez ({o}): {pt}.",
                        "Divideix entre el total ({tt}), no entre els altres resultats ({o}): {pt}.",
                        "Divide entre o total ({tt}), non entre os outros resultados ({o}): {pt}.",
                    ),
                ));
            }
            if fv > 0 {
                out.push(Cand::num("fraction_inverted", q(tt, fv), inverted(&pt)));
            }
            if o > 0 {
                out.push(Cand::num(
                    "complement",
                    q(o, tt),
                    l5!(
                        "That is the probability of the other outcomes. The asked event: {pt}.",
                        "Esa es la probabilidad de los otros resultados. El suceso pedido: {pt}.",
                        "Hori gainerako emaitzen probabilitatea da. Eskatutako gertaera: {pt}.",
                        "Aquesta és la probabilitat dels altres resultats. L’esdeveniment demanat: {pt}.",
                        "Esa é a probabilidade dos outros resultados. O suceso pedido: {pt}.",
                    ),
                ));
            }
        }
        S::Outcomes(parts) => {
            let line = format!(
                "{} = {}",
                parts
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" × "),
                parts.iter().product::<i64>()
            );
            out.push(Cand::int(
                "added_not_multiplied",
                sum(parts),
                l5!(
                    "Each outcome of one part goes with every outcome of the others: multiply, {line}, do not add.",
                    "Cada resultado de una parte va con todos los de las otras: multiplica, {line}, no sumes.",
                    "Zati baten emaitza bakoitza besteen emaitza guztiekin doa: biderkatu, {line}, ez batu.",
                    "Cada resultat d’una part va amb tots els de les altres: multiplica, {line}, no sumis.",
                    "Cada resultado dunha parte vai con todos os das outras: multiplica, {line}, non sumes.",
                ),
            ));
        }
        S::Both { p1, p2 } => {
            let Some(prod) = eval::mul(*p1, *p2) else {
                return;
            };
            let line = format!("{} × {} = {}", rs(*p1), rs(*p2), rs(prod));
            if let Some(s) = eval::add(*p1, *p2) {
                out.push(Cand::num(
                    "added_not_multiplied",
                    s,
                    l5!(
                        "Both things must happen and they are independent: multiply the probabilities, {line}.",
                        "Tienen que pasar las dos cosas y son independientes: multiplica las probabilidades, {line}.",
                        "Bi gauzek gertatu behar dute, eta independenteak dira: biderkatu probabilitateak, {line}.",
                        "Han de passar totes dues coses i són independents: multiplica les probabilitats, {line}.",
                        "Teñen que pasar as dúas cousas e son independentes: multiplica as probabilidades, {line}.",
                    ),
                ));
            }
        }
        S::Dice2 { .. } | S::MissingRange { .. } => {}
        S::Or { a, b, total } => {
            let pr = q(a * b, total * total);
            let line = format!("{a}/{total} + {b}/{total} = {}", frac_line(a + b, *total));
            out.push(Cand::num(
                "wrong_operation",
                pr,
                l5!(
                    "One counter cannot be both at once, so add the probabilities (do not multiply): {line}.",
                    "Una ficha no puede ser las dos cosas a la vez, así que suma las probabilidades (no multipliques): {line}.",
                    "Fitxa bat ezin da bi gauzak aldi berean izan; beraz, batu probabilitateak (ez biderkatu): {line}.",
                    "Una fitxa no pot ser les dues coses alhora, així que suma les probabilitats (no multipliquis): {line}.",
                    "Unha ficha non pode ser as dúas cousas á vez, así que suma as probabilidades (non multipliques): {line}.",
                ),
            ));
        }
        S::Draw2 { k, total, with } => {
            let (k, t) = (*k, *total);
            let right = rs(draw2(k, t, *with));
            let msg = if *with {
                l5!(
                    "The first counter goes back, so the second draw is again out of all {t}: {k}/{t} × {k}/{t} = {right}.",
                    "La primera ficha vuelve a la bolsa, así que la segunda se saca otra vez entre las {t}: {k}/{t} × {k}/{t} = {right}.",
                    "Lehenengo fitxa itzuli egiten da; beraz, bigarrena berriro {t} fitxen artetik ateratzen da: {k}/{t} × {k}/{t} = {right}.",
                    "La primera fitxa torna a la bossa, així que la segona es treu un altre cop d’entre les {t}: {k}/{t} × {k}/{t} = {right}.",
                    "A primeira ficha volve á bolsa, así que a segunda sácase outra vez entre as {t}: {k}/{t} × {k}/{t} = {right}.",
                )
            } else {
                let (k1, t1) = (k - 1, t - 1);
                l5!(
                    "The first counter is not put back: for the second draw there is one less of that kind and one counter less, {k}/{t} × {k1}/{t1} = {right}.",
                    "La primera ficha no se devuelve: para la segunda hay una menos de ese tipo y una ficha menos, {k}/{t} × {k1}/{t1} = {right}.",
                    "Lehenengo fitxa ez da itzultzen: bigarrenerako mota horretako bat gutxiago eta fitxa bat gutxiago daude, {k}/{t} × {k1}/{t1} = {right}.",
                    "La primera fitxa no es torna: per a la segona n’hi ha una menys d’aquest tipus i una fitxa menys, {k}/{t} × {k1}/{t1} = {right}.",
                    "A primeira ficha non se devolve: para a segunda hai unha menos dese tipo e unha ficha menos, {k}/{t} × {k1}/{t1} = {right}.",
                )
            };
            out.push(Cand::num("replacement_ignored", draw2(k, t, !*with), msg));
        }
    }
}
