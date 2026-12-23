//! Interactive question kinds (cycle 21): `match`, `order` and `number_line`.
//!
//! Storage: no new column. The structured data of an interactive question travels in the
//! question's `choices` (a JSON array of strings, as stored in every `*_questions.choices`
//! column), read according to the question's `kind`:
//! * `match`: `left ++ right` (both lists have the same length);
//! * `order`: `[direction, items…]` (`direction` = `asc` | `desc`);
//! * `number_line`: `[min, max, step, labels…]`.
//!
//! [`decode`] turns that back into [`Interactive`], [`payload`] into the API fields (the
//! encoded `choices` are never sent to clients), and [`check`] validates and checks an answer.
//! Answers are index lists (`"2,0,1"`) for match/order and are **never** parsed as numbers
//! (`"1,0"` is not the decimal 1.0); a number-line answer is a number that must be a tick.

use crate::answer::{parse_number, Ratio};
use serde::Serialize;

pub const MATCH: &str = "match";
pub const ORDER: &str = "order";
pub const NUMBER_LINE: &str = "number_line";

/// Most ticks a number line may have (min and max included).
pub const MAX_TICKS: i128 = 21;

/// Whether a stored `kind` is one of the interactive kinds.
pub fn is_interactive(kind: &str) -> bool {
    matches!(kind, MATCH | ORDER | NUMBER_LINE)
}

/// Whether a stored `kind` has an opaque (index-list) answer: match and order.
pub fn has_index_answer(kind: &str) -> bool {
    matches!(kind, MATCH | ORDER)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchData {
    pub left: Vec<String>,
    pub right: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OrderData {
    pub items: Vec<String>,
    /// `asc` | `desc`.
    pub direction: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NumberLineData {
    pub min: String,
    pub max: String,
    pub step: String,
    pub labels: Vec<String>,
}

/// The structured data of an interactive question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Interactive {
    Match(MatchData),
    Order(OrderData),
    NumberLine(NumberLineData),
}

impl Interactive {
    /// The stored `kind`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn kind(&self) -> &'static str {
        match self {
            Interactive::Match(_) => MATCH,
            Interactive::Order(_) => ORDER,
            Interactive::NumberLine(_) => NUMBER_LINE,
        }
    }

    /// The `choices` encoding (see the module docs).
    pub fn encode(&self) -> Vec<String> {
        match self {
            Interactive::Match(m) => m.left.iter().chain(&m.right).cloned().collect(),
            Interactive::Order(o) => std::iter::once(o.direction.clone())
                .chain(o.items.iter().cloned())
                .collect(),
            Interactive::NumberLine(n) => [n.min.clone(), n.max.clone(), n.step.clone()]
                .into_iter()
                .chain(n.labels.iter().cloned())
                .collect(),
        }
    }
}

/// Reads the `choices` encoding of a question of `kind`. `None` for other kinds or a broken
/// encoding.
pub fn decode(kind: &str, choices: &[String]) -> Option<Interactive> {
    match kind {
        MATCH => {
            if choices.is_empty() || !choices.len().is_multiple_of(2) {
                return None;
            }
            let (l, r) = choices.split_at(choices.len() / 2);
            Some(Interactive::Match(MatchData {
                left: l.to_vec(),
                right: r.to_vec(),
            }))
        }
        ORDER => {
            let (dir, items) = choices.split_first()?;
            if !matches!(dir.as_str(), "asc" | "desc") || items.is_empty() {
                return None;
            }
            Some(Interactive::Order(OrderData {
                items: items.to_vec(),
                direction: dir.clone(),
            }))
        }
        NUMBER_LINE => {
            if choices.len() < 3 {
                return None;
            }
            Some(Interactive::NumberLine(NumberLineData {
                min: choices[0].clone(),
                max: choices[1].clone(),
                step: choices[2].clone(),
                labels: choices[3..].to_vec(),
            }))
        }
        _ => None,
    }
}

/// The interactive fields of the question payload (each present only for its kind).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct InteractiveOut {
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_: Option<MatchData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<OrderData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_line: Option<NumberLineData>,
    /// Choice questions whose choices are likelihood keys (cycle 24): their localized labels,
    /// same order as `choices`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice_labels: Option<Vec<crate::l10n::L10n>>,
    /// `input: "matrix"` questions (cycle 30): the size of the matrix to type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix: Option<MatrixSize>,
}

/// Rows × columns of a matrix answer (cycle 30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MatrixSize {
    pub rows: usize,
    pub cols: usize,
}

/// The stored `choices` of an `input: "matrix"` question: `[rows, cols]` (never sent).
pub fn matrix_choices(rows: usize, cols: usize) -> Vec<String> {
    vec![rows.to_string(), cols.to_string()]
}

fn matrix_size(choices: &[String]) -> Option<MatrixSize> {
    let [r, c] = choices else { return None };
    let (rows, cols) = (r.parse().ok()?, c.parse().ok()?);
    let ok = |v: usize| (1..=crate::answer::MAX_MATRIX_SIDE).contains(&v);
    (ok(rows) && ok(cols)).then_some(MatrixSize { rows, cols })
}

/// Localized labels for `choices` when every choice is a likelihood key (docs/API.md "Choice
/// labels"); `None` otherwise.
pub fn choice_labels(choices: &[String]) -> Option<Vec<crate::l10n::L10n>> {
    if choices.is_empty() {
        return None;
    }
    let likelihood: Option<Vec<_>> = choices
        .iter()
        .map(|c| crate::generators::world12::likelihood_label(c))
        .collect();
    // Cycle 27: inside / on / outside a circle.
    likelihood
        .or_else(|| {
            choices
                .iter()
                .map(|c| crate::generators::world13::position_label(c))
                .collect()
        })
        // Cycle 30: true/false keys, and sizes mixed with `not_defined`.
        .or_else(|| crate::generators::world16::choice_labels(choices))
        // Cycle 48: words and statements about a function, letters of graphs.
        .or_else(|| crate::generators::world18::choice_labels(choices))
        // Cycle 49: why a point is a solution, how an inequality is drawn.
        .or_else(|| crate::generators::linprog::choice_labels(choices))
}

/// API view of a question's stored `choices`: `(choices, interactive fields)`. Interactive
/// questions send `choices: null` and their structured field instead.
pub fn payload(
    kind: &str,
    input: &str,
    choices: Option<Vec<String>>,
) -> (Option<Vec<String>>, InteractiveOut) {
    if input == crate::answer::Input::Matrix.as_str() {
        let out = InteractiveOut {
            matrix: choices.as_deref().and_then(matrix_size),
            ..Default::default()
        };
        return (None, out);
    }
    if !is_interactive(kind) {
        let out = InteractiveOut {
            choice_labels: choices.as_deref().and_then(choice_labels),
            ..Default::default()
        };
        return (choices, out);
    }
    let mut out = InteractiveOut::default();
    match choices.as_deref().and_then(|c| decode(kind, c)) {
        Some(Interactive::Match(m)) => out.match_ = Some(m),
        Some(Interactive::Order(o)) => out.order = Some(o),
        Some(Interactive::NumberLine(n)) => out.number_line = Some(n),
        None => {}
    }
    (None, out)
}

/// The items that identify an interactive question regardless of their shuffled order (for
/// the session rules' fingerprint). `None` for other kinds.
pub fn identity(kind: &str, choices: Option<&[String]>) -> Option<String> {
    if !is_interactive(kind) {
        return None;
    }
    let mut c: Vec<String> = match choices.and_then(|c| decode(kind, c)) {
        Some(Interactive::Match(m)) => {
            let mut l = m.left;
            l.sort();
            let mut r = m.right;
            r.sort();
            l.into_iter().chain(["|".to_string()]).chain(r).collect()
        }
        Some(Interactive::Order(o)) => {
            let mut items = o.items;
            items.sort();
            std::iter::once(o.direction).chain(items).collect()
        }
        Some(Interactive::NumberLine(n)) => vec![n.min, n.max, n.step],
        None => choices.map(<[String]>::to_vec).unwrap_or_default(),
    };
    c.insert(0, kind.to_string());
    Some(c.join("\u{1e}"))
}

/// Parses an index list `"2,0,1"` that must be a permutation of `0..n`.
pub fn parse_permutation(given: &str, n: usize) -> Result<Vec<usize>, &'static str> {
    let parts: Vec<&str> = given.trim().split(',').map(str::trim).collect();
    if parts.len() != n {
        return Err("answer must list every item exactly once");
    }
    let mut seen = vec![false; n];
    let mut out = Vec::with_capacity(n);
    for p in parts {
        if p.is_empty() || p.len() > 3 || !p.chars().all(|c| c.is_ascii_digit()) {
            return Err("answer must be item numbers separated by commas");
        }
        let i: usize = p
            .parse()
            .map_err(|_| "answer must be item numbers separated by commas")?;
        if i >= n {
            return Err("answer refers to an item that does not exist");
        }
        if seen[i] {
            return Err("answer must list every item exactly once");
        }
        seen[i] = true;
        out.push(i);
    }
    Ok(out)
}

/// `(a − b) / c` as an exact rational (`None` on overflow or c = 0).
fn sub_div(a: Ratio, b: Ratio, c: Ratio) -> Option<Ratio> {
    let num = a
        .num
        .checked_mul(b.den)?
        .checked_sub(b.num.checked_mul(a.den)?)?;
    let den = a.den.checked_mul(b.den)?;
    // (num/den) / (c.num/c.den)
    Ratio::new(num.checked_mul(c.den)?, den.checked_mul(c.num)?)
}

/// The tick index of `v` on a line (`min`, `step`, tick count): `Some(k)` when v = min + k·step.
pub fn tick_index(v: Ratio, min: Ratio, step: Ratio, ticks: i128) -> Option<i128> {
    let k = sub_div(v, min, step)?;
    (k.den == 1 && k.num >= 0 && k.num < ticks).then_some(k.num)
}

/// `(min, step, number of ticks)` of a number line, if it is well formed (step > 0,
/// max = min + k·step, at most [`MAX_TICKS`] ticks).
pub fn line_ticks(n: &NumberLineData) -> Option<(Ratio, Ratio, i128)> {
    let (min, max, step) = (
        parse_number(&n.min)?,
        parse_number(&n.max)?,
        parse_number(&n.step)?,
    );
    if step.num <= 0 {
        return None;
    }
    let k = sub_div(max, min, step)?;
    (k.den == 1 && k.num >= 1 && k.num < MAX_TICKS).then_some((min, step, k.num + 1))
}

/// Validates and checks an answer to an interactive question (`kind`, its stored `choices`
/// and canonical `expected` answer). `Err` = malformed (400 `invalid_answer`, the question is
/// not consumed). Match/order answers are compared as index lists, never as numbers.
pub fn check(
    kind: &str,
    choices: Option<&[String]>,
    expected: &str,
    given: &str,
) -> Result<bool, &'static str> {
    let data = choices
        .and_then(|c| decode(kind, c))
        .ok_or("this question cannot be answered")?;
    match data {
        Interactive::Match(m) => {
            let g = parse_permutation(given, m.left.len())?;
            Ok(parse_permutation(expected, m.left.len()).is_ok_and(|e| e == g))
        }
        Interactive::Order(o) => {
            let g = parse_permutation(given, o.items.len())?;
            Ok(parse_permutation(expected, o.items.len()).is_ok_and(|e| e == g))
        }
        Interactive::NumberLine(n) => {
            let (min, step, ticks) = line_ticks(&n).ok_or("this question cannot be answered")?;
            let v = parse_number(given).ok_or("answer must be a number on the line")?;
            if tick_index(v, min, step, ticks).is_none() {
                return Err("answer must be one of the ticks of the line");
            }
            Ok(parse_number(expected) == Some(v))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn match_choices() -> Vec<String> {
        s(&["7 × 8", "6 × 9", "4 × 7", "54", "28", "56"])
    }

    #[test]
    fn encoding_round_trips() {
        let all = [
            Interactive::Match(MatchData {
                left: s(&["a", "b", "c"]),
                right: s(&["1", "2", "3"]),
            }),
            Interactive::Order(OrderData {
                items: s(&["3/4", "1/2", "5/6"]),
                direction: "desc".into(),
            }),
            Interactive::NumberLine(NumberLineData {
                min: "0".into(),
                max: "1".into(),
                step: "1/4".into(),
                labels: s(&["0", "1"]),
            }),
        ];
        for d in all {
            assert_eq!(decode(d.kind(), &d.encode()), Some(d.clone()));
            assert!(is_interactive(d.kind()));
        }
        assert!(!is_interactive("numeric") && !is_interactive("choice"));
        assert_eq!(decode("choice", &s(&["1", "2"])), None);
        assert_eq!(decode(MATCH, &s(&["a", "b", "c"])), None);
        assert_eq!(decode(ORDER, &s(&["up", "1", "2"])), None);
        assert_eq!(decode(NUMBER_LINE, &s(&["0", "1"])), None);
    }

    #[test]
    fn payload_hides_the_encoding() {
        let (c, out) = payload(MATCH, MATCH, Some(match_choices()));
        assert_eq!(c, None);
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v["match"]["left"][0], "7 × 8");
        assert_eq!(v["match"]["right"][2], "56");
        assert!(v.get("order").is_none() && v.get("number_line").is_none());
        let (c, out) = payload("choice", "choice", Some(s(&["1", "2"])));
        assert_eq!(c, Some(s(&["1", "2"])));
        assert_eq!(serde_json::to_value(&out).unwrap(), serde_json::json!({}));
        let (_, out) = payload(ORDER, ORDER, Some(s(&["asc", "3", "1", "2"])));
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v["order"]["direction"], "asc");
        assert_eq!(v["order"]["items"], serde_json::json!(["3", "1", "2"]));
        let (_, out) = payload(
            NUMBER_LINE,
            NUMBER_LINE,
            Some(s(&["-2", "2", "1", "-2", "0", "2"])),
        );
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(
            v["number_line"],
            serde_json::json!({"min": "-2", "max": "2", "step": "1", "labels": ["-2", "0", "2"]})
        );
    }

    /// Cycle 24: likelihood-word choices carry their localized labels, in choice order.
    #[test]
    fn likelihood_choices_carry_labels() {
        let keys = crate::generators::world12::LIKELIHOOD;
        let ch: Vec<String> = keys.iter().map(|k| k.to_string()).collect();
        let (c, out) = payload("choice", "choice", Some(ch.clone()));
        assert_eq!(c, Some(ch));
        let v = serde_json::to_value(&out).unwrap();
        let labels = v["choice_labels"].as_array().unwrap();
        assert_eq!(labels.len(), 5);
        assert_eq!(labels[0]["en"], "Impossible");
        assert_eq!(labels[4]["en"], "Certain");
        assert_eq!(labels[2]["es"], "Tan probable como no");
        // Mixed or ordinary choices: no labels; interactive kinds: none either.
        assert!(choice_labels(&s(&["likely", "3"])).is_none());
        assert!(choice_labels(&[]).is_none());
        let (_, out) = payload(ORDER, ORDER, Some(s(&["asc", "3", "1", "2"])));
        assert!(out.choice_labels.is_none());
    }

    /// Cycle 30: matrix questions send their size (never the stored choices); true/false and
    /// size choices carry labels.
    #[test]
    fn matrix_size_and_world_16_labels() {
        let (c, out) = payload("numeric", "matrix", Some(matrix_choices(2, 3)));
        assert!(c.is_none());
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v, serde_json::json!({"matrix": {"rows": 2, "cols": 3}}));
        // Unreadable stored sizes: no field, still no choices.
        let (c, out) = payload("numeric", "matrix", Some(s(&["9", "x"])));
        assert!(c.is_none() && out.matrix.is_none());
        let (_, out) = payload("numeric", "integer", None);
        assert!(serde_json::to_value(&out)
            .unwrap()
            .as_object()
            .unwrap()
            .is_empty());
        let (_, out) = payload("choice", "choice", Some(s(&["T", "F"])));
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v["choice_labels"][0]["en"], "True (T)");
        assert_eq!(v["choice_labels"][0]["es"], "Verdadero (V)");
        assert_eq!(v["choice_labels"][0]["eu"], "Egia (E)");
        assert_eq!(v["choice_labels"][1]["ca"], "Fals (F)");
        let (_, out) = payload(
            "choice",
            "choice",
            Some(s(&["2 × 4", "not_defined", "3 × 3"])),
        );
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v["choice_labels"][0]["gl"], "2 × 4");
        assert_eq!(v["choice_labels"][1]["en"], "Not defined");
        assert_eq!(v["choice_labels"][1]["ca"], "No està definit");
        assert!(choice_labels(&s(&["T", "3"])).is_none());
    }

    /// Cycle 27: circle position choices carry their labels too; mixed sets do not.
    #[test]
    fn position_choices_carry_labels() {
        let ch = s(&["inside", "on", "outside"]);
        let (_, out) = payload("choice", "choice", Some(ch));
        let v = serde_json::to_value(&out).unwrap();
        let labels = v["choice_labels"].as_array().unwrap();
        assert_eq!(labels.len(), 3);
        assert_eq!(labels[0]["en"], "Inside the circle");
        assert_eq!(labels[1]["es"], "Sobre la circunferencia");
        assert_eq!(labels[2]["ca"], "Fora de la circumferència");
        assert!(choice_labels(&s(&["inside", "likely"])).is_none());
        assert!(choice_labels(&s(&["on", "3"])).is_none());
    }

    #[test]
    fn match_answers() {
        let c = match_choices();
        let ch = |g: &str| check(MATCH, Some(&c), "2,0,1", g);
        assert_eq!(ch("2,0,1"), Ok(true));
        assert_eq!(ch(" 2, 0, 1 "), Ok(true));
        assert_eq!(ch("0,2,1"), Ok(false));
        assert_eq!(ch("1,0,2"), Ok(false));
        // Malformed: wrong count, repeated, out of range, not indices, numbers.
        for bad in [
            "2,0", "2,0,1,3", "2,2,1", "2,0,3", "a,b,c", "2;0;1", "2.0,1", "", ",,", "-1,0,1",
            "1.5", "2,0,1,", "+2,0,1",
        ] {
            assert!(ch(bad).is_err(), "{bad:?} must be malformed");
        }
    }

    /// `"1,0"` is never read as the decimal 1.0 (Spanish decimal comma).
    #[test]
    fn index_lists_are_never_numbers() {
        let c = s(&["a", "b", "1", "2"]);
        // A 2-item match whose answer is "1,0".
        assert_eq!(check(MATCH, Some(&c), "1,0", "1,0"), Ok(true));
        assert_eq!(
            check(MATCH, Some(&c), "1,0", "1"),
            Err("answer must list every item exactly once")
        );
        assert_eq!(
            check(MATCH, Some(&c), "1,0", "1.0").map_err(|_| ()),
            Err(())
        );
        assert_eq!(check(MATCH, Some(&c), "1,0", "0,1"), Ok(false));
        let o = s(&["asc", "2", "1"]);
        assert_eq!(check(ORDER, Some(&o), "1,0", "1,0"), Ok(true));
        assert!(check(ORDER, Some(&o), "1,0", "1").is_err());
        assert!(check(ORDER, Some(&o), "1,0", "1.0").is_err());
    }

    #[test]
    fn order_answers() {
        let c = s(&["desc", "3", "1", "5", "2"]);
        let ch = |g: &str| check(ORDER, Some(&c), "2,0,3,1", g);
        assert_eq!(ch("2,0,3,1"), Ok(true));
        assert_eq!(ch("1,3,0,2"), Ok(false));
        for bad in ["2,0,3", "2,0,3,3", "2,0,3,4", "x", "2,0,3,1,1"] {
            assert!(ch(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn number_line_answers() {
        let c = s(&["0", "1", "1/4", "0", "1/2", "1"]);
        let ch = |g: &str| check(NUMBER_LINE, Some(&c), "3/4", g);
        assert_eq!(ch("3/4"), Ok(true));
        assert_eq!(ch("0.75"), Ok(true));
        assert_eq!(ch("0,75"), Ok(true));
        assert_eq!(ch("6/8"), Ok(true));
        assert_eq!(ch("1/4"), Ok(false));
        assert_eq!(ch("1"), Ok(false));
        assert_eq!(ch("0"), Ok(false));
        for bad in ["0.7", "5/4", "-1/4", "abc", "1/3", "2"] {
            assert!(ch(bad).is_err(), "{bad:?}");
        }
        let c = s(&["-10", "10", "1", "-10", "-5", "0", "5", "10"]);
        let ch = |g: &str| check(NUMBER_LINE, Some(&c), "-3", g);
        assert_eq!(ch("-3"), Ok(true));
        assert_eq!(ch("−3"), Ok(true));
        assert_eq!(ch("3"), Ok(false));
        assert!(ch("-3.5").is_err() && ch("11").is_err());
        let c = s(&["0", "1", "0.1", "0", "0.5", "1"]);
        assert_eq!(check(NUMBER_LINE, Some(&c), "0.6", "3/5"), Ok(true));
        assert_eq!(check(NUMBER_LINE, Some(&c), "0.6", "0.60"), Ok(true));
        assert!(check(NUMBER_LINE, Some(&c), "0.6", "0.65").is_err());
    }

    #[test]
    fn broken_storage_is_never_a_crash() {
        assert!(check(MATCH, None, "0,1", "0,1").is_err());
        assert!(check(NUMBER_LINE, Some(&s(&["0", "1", "0"])), "1", "1").is_err());
        assert!(check(NUMBER_LINE, Some(&s(&["0", "100", "1"])), "1", "1").is_err());
    }

    #[test]
    fn line_shape() {
        let n = |a: &str, b: &str, st: &str| NumberLineData {
            min: a.into(),
            max: b.into(),
            step: st.into(),
            labels: vec![],
        };
        assert_eq!(line_ticks(&n("0", "20", "1")).map(|t| t.2), Some(21));
        assert_eq!(line_ticks(&n("0", "2", "1/4")).map(|t| t.2), Some(9));
        assert_eq!(line_ticks(&n("0", "21", "1")), None);
        assert_eq!(line_ticks(&n("0", "1", "0.3")), None);
        assert_eq!(line_ticks(&n("1", "0", "1/4")), None);
    }

    #[test]
    fn identity_ignores_shuffles() {
        let a = identity(MATCH, Some(&s(&["a", "b", "1", "2"])));
        let b = identity(MATCH, Some(&s(&["b", "a", "2", "1"])));
        assert_eq!(a, b);
        assert_ne!(a, identity(ORDER, Some(&s(&["asc", "a", "b"]))));
        assert_ne!(
            identity(ORDER, Some(&s(&["asc", "a", "b"]))),
            identity(ORDER, Some(&s(&["desc", "a", "b"])))
        );
        assert_eq!(identity("numeric", None), None);
    }
}
