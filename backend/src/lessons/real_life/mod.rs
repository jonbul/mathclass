//! "In real life" (cycle 39, player suggestion 13): for every lesson, 1 or 2 short, concrete
//! situations where the topic is actually used, in all five languages, optionally with a tiny
//! worked "try it" whose answer the client shows only on request, plus one icon key from a
//! fixed set (docs/API.md "Lessons": `real_life`, `real_life_icon`).
//!
//! Text arrays are `[en, es, eu, ca, gl]` like the rest of the lessons. Every example stores the
//! arithmetic behind its answer (`calc`) and the value the answer shows (`value`); both are
//! only read by the tests, which evaluate `calc` independently and check that every language's
//! answer shows `value` (with the locale's decimal comma).

mod advanced;
mod basic;

use super::T;
use crate::l10n::L10n;
use serde::Serialize;

/// A tiny worked example: one question, its answer in words.
#[cfg_attr(not(test), allow(dead_code))]
pub struct RealExample {
    pub question: T,
    pub answer: T,
    /// The arithmetic that gives the answer (test-only), in the practice notation the test
    /// evaluator reads (`300 ÷ 4 × 6`, `√(5^2 − 3^2)`, `ln 2 ÷ ln 1.05`, `20 × tan 35°`); for a
    /// vector answer one expression per component, separated by `;`.
    pub calc: &'static str,
    /// The value the answer shows (test-only): `450`, `0.75` (shown `0,75` in es/eu/ca/gl),
    /// `−11`, a fraction `3/4`, or a vector `(5, 3)`. Rounded values are checked to their
    /// number of decimals.
    pub value: &'static str,
}

pub struct RealLife {
    pub text: T,
    pub example: Option<RealExample>,
}

pub struct RealLifeDef {
    pub key: &'static str,
    pub icon: &'static str,
    pub items: &'static [RealLife],
}

/// The fixed icon keys (docs/API.md); the client maps them to emoji.
#[cfg_attr(not(test), allow(dead_code))]
pub const ICONS: &[&str] = &[
    "shopping", "cooking", "sport", "travel", "time", "building", "games", "tech", "science",
    "nature", "music", "health", "jobs", "weather", "money", "space",
];

/// A situation without an example.
pub const fn text(text: T) -> RealLife {
    RealLife {
        text,
        example: None,
    }
}

/// A situation with a worked example.
pub const fn ex(
    text: T,
    question: T,
    answer: T,
    calc: &'static str,
    value: &'static str,
) -> RealLife {
    RealLife {
        text,
        example: Some(RealExample {
            question,
            answer,
            calc,
            value,
        }),
    }
}

/// All entries, curriculum order.
pub fn all() -> impl Iterator<Item = &'static RealLifeDef> {
    basic::ENTRIES.iter().chain(advanced::ENTRIES.iter())
}

pub fn find(key: &str) -> Option<&'static RealLifeDef> {
    all().find(|d| d.key == key)
}

fn l(t: &T) -> L10n {
    L10n::new(t[0], t[1], t[2], t[3], t[4])
}

#[derive(Debug, Serialize)]
pub struct RealExampleOut {
    question: L10n,
    answer: L10n,
}

#[derive(Debug, Serialize)]
pub struct RealLifeOut {
    text: L10n,
    example: Option<RealExampleOut>,
}

/// The lesson's `real_life` and `real_life_icon` (empty and `"science"` for an unknown key,
/// which the tests rule out for every curriculum skill).
pub fn out(key: &str) -> (Vec<RealLifeOut>, &'static str) {
    let Some(def) = find(key) else {
        return (Vec::new(), "science");
    };
    let items = def
        .items
        .iter()
        .map(|r| RealLifeOut {
            text: l(&r.text),
            example: r.example.as_ref().map(|e| RealExampleOut {
                question: l(&e.question),
                answer: l(&e.answer),
            }),
        })
        .collect();
    (items, def.icon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curriculum::WORLDS;
    use std::collections::{HashMap, HashSet};

    const TEXT_LEN: std::ops::RangeInclusive<usize> = 20..=320;
    const QUESTION_LEN: std::ops::RangeInclusive<usize> = 10..=240;
    const ANSWER_LEN: std::ops::RangeInclusive<usize> = 1..=160;
    /// About 15% of the 90 skills.
    const VARIETY_CAP: usize = 13;

    fn texts(d: &RealLifeDef) -> Vec<&T> {
        let mut v = Vec::new();
        for r in d.items {
            v.push(&r.text);
            if let Some(e) = &r.example {
                v.push(&e.question);
                v.push(&e.answer);
            }
        }
        v
    }

    #[test]
    fn every_skill_has_one_or_two_entries_in_curriculum_order() {
        let skills: Vec<&str> = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter().map(|s| s.key))
            .collect();
        let keys: Vec<&str> = all().map(|d| d.key).collect();
        assert_eq!(
            keys, skills,
            "real-life entries must follow curriculum order"
        );
        assert_eq!(keys.len(), 103);
        for d in all() {
            assert!((1..=2).contains(&d.items.len()), "{}: items", d.key);
            assert!(ICONS.contains(&d.icon), "{}: icon {}", d.key, d.icon);
            assert!(super::super::find(d.key).is_some(), "{}: no lesson", d.key);
        }
        // Most lessons have a worked "try it".
        let with_example = all()
            .filter(|d| d.items.iter().any(|r| r.example.is_some()))
            .count();
        assert!(
            with_example >= 80,
            "only {with_example} lessons with an example"
        );
    }

    #[test]
    fn five_languages_non_empty_and_length_bounded() {
        for d in all() {
            for r in d.items {
                let mut fields = vec![(&r.text, &TEXT_LEN)];
                if let Some(e) = &r.example {
                    fields.push((&e.question, &QUESTION_LEN));
                    fields.push((&e.answer, &ANSWER_LEN));
                }
                for (t, len) in fields {
                    for (lang, s) in t.iter().enumerate() {
                        assert!(!s.trim().is_empty(), "{}: empty lang {lang}", d.key);
                        assert_eq!(s.trim(), *s, "{}: padded {s:?}", d.key);
                        let n = s.chars().count();
                        assert!(len.contains(&n), "{} [{lang}]: {n} chars: {s:?}", d.key);
                    }
                    // Real translations, not copies (short formula-only answers aside).
                    if t[1].chars().filter(|c| c.is_alphabetic()).count() > 12 {
                        assert_ne!(t[2], t[1], "{}: eu = es {t:?}", d.key);
                        assert_ne!(t[3], t[1], "{}: ca = es {t:?}", d.key);
                        assert_ne!(t[4], t[1], "{}: gl = es {t:?}", d.key);
                        assert_ne!(t[4], t[0], "{}: gl = en {t:?}", d.key);
                    }
                }
            }
        }
    }

    #[test]
    fn catalan_apostrophe_and_typography() {
        let mut elisions = 0;
        for d in all() {
            for t in texts(d) {
                assert!(
                    !t[3].contains('\''),
                    "{}: ca ASCII apostrophe: {}",
                    d.key,
                    t[3]
                );
                elisions += t[3].matches('’').count();
                for s in t.iter() {
                    // U+2212 minus before numbers, no `*`, no `^` (plain text, no MathText).
                    let ascii_minus = s.char_indices().any(|(i, c)| {
                        c == '-' && s[i + 1..].starts_with(|x: char| x.is_ascii_digit())
                    });
                    assert!(!ascii_minus, "{}: ASCII minus in {s:?}", d.key);
                    assert!(!s.contains('*') && !s.contains('^'), "{}: {s:?}", d.key);
                }
                // es/eu/ca/gl prose uses the decimal comma.
                for (lang, s) in t.iter().enumerate().skip(1) {
                    let c: Vec<char> = s.chars().collect();
                    for w in c.windows(3) {
                        assert!(
                            !(w[0].is_ascii_digit() && w[1] == '.' && w[2].is_ascii_digit()),
                            "{} [{lang}]: decimal point in {s:?}",
                            d.key
                        );
                    }
                }
                // Basque: a percentage is never followed straight by another number.
                let w: Vec<&str> = t[2].split_whitespace().collect();
                for i in 0..w.len().saturating_sub(2) {
                    if w[i] == "%" && w[i + 1].chars().all(|c| c.is_ascii_digit()) {
                        let next = w[i + 2];
                        assert!(
                            next != "%" && !next.starts_with(|c: char| c.is_ascii_digit()),
                            "{}: awkward percentages in {:?}",
                            d.key,
                            t[2]
                        );
                    }
                }
            }
        }
        // Catalan really elides with ’ (l’, d’, s’…), so the rule above is not vacuous.
        assert!(elisions >= 60, "only {elisions} Catalan elisions");
    }

    /// `value` written as the answer shows it in a language: `0.75` → `0,75` outside English.
    fn shown(value: &str, lang: usize) -> String {
        if lang == 0 || value.contains('/') || value.starts_with('(') {
            value.to_string()
        } else {
            value.replace('.', ",")
        }
    }

    /// The answer with thousands separators between digits removed (`11,460` in English,
    /// `11 460` with a space or no-break space elsewhere).
    fn digits_joined(s: &str, lang: usize) -> String {
        let c: Vec<char> = s.chars().collect();
        let mut out = String::new();
        for (i, ch) in c.iter().enumerate() {
            let sep = if lang == 0 {
                *ch == ','
            } else {
                *ch == ' ' || *ch == '\u{a0}' || *ch == '\u{202f}'
            };
            let between = i > 0
                && c[i - 1].is_ascii_digit()
                && c.get(i + 1).is_some_and(|n| n.is_ascii_digit())
                && c.get(i + 4).is_none_or(|n| !n.is_ascii_digit());
            if !(sep && between) {
                out.push(*ch);
            }
        }
        out
    }

    /// Decimals of a plain value (`0.40` → 2), for the rounding tolerance.
    fn decimals(v: &str) -> i32 {
        v.split_once('.').map_or(0, |(_, d)| d.len() as i32)
    }

    fn check_value(calc: &str, value: &str) -> Result<(), String> {
        let eval = |s: &str| {
            crate::testmath::fval(s, None).ok_or_else(|| format!("cannot evaluate {s:?}"))
        };
        if let Some(inner) = value.strip_prefix('(').and_then(|v| v.strip_suffix(')')) {
            let want: Vec<&str> = inner.split(", ").collect();
            let got: Vec<&str> = calc.split(';').collect();
            if want.len() != got.len() {
                return Err(format!("{calc:?} vs {value:?}: components"));
            }
            for (c, v) in got.iter().zip(want) {
                check_value(c.trim(), v)?;
            }
            return Ok(());
        }
        let (got, want) = (eval(calc)?, eval(value)?);
        let tol = if value.contains('/') {
            1e-9
        } else {
            0.5 * 10f64.powi(-decimals(value)) + 1e-9
        };
        if (got - want).abs() > tol {
            return Err(format!("{calc} = {got}, but the answer says {value}"));
        }
        Ok(())
    }

    #[test]
    fn example_answers_are_checked() {
        // The checker itself rejects wrong values.
        assert!(check_value("300 ÷ 4 × 6", "450").is_ok());
        assert!(check_value("300 ÷ 4 × 6", "400").is_err());
        assert!(check_value("3.14 × 70", "219.8").is_ok());
        assert!(check_value("6 × sin 70°", "5.6").is_ok());
        assert!(check_value("6 × sin 70°", "5.7").is_err());
        assert!(check_value("3/8 − 5/16", "1/16").is_ok());
        assert!(check_value("3 + 2; 4 + (−1)", "(5, 3)").is_ok());
        assert!(check_value("3 + 2; 4 + (−1)", "(5, 4)").is_err());
        assert_eq!(digits_joined("About 11,460 years", 0), "About 11460 years");
        assert_eq!(digits_joined("Unos 11\u{a0}460 años", 1), "Unos 11460 años");
        assert_eq!(digits_joined("5, 3 y 0,75", 1), "5, 3 y 0,75");
        let mut checked = 0;
        for d in all() {
            for r in d.items {
                let Some(e) = &r.example else { continue };
                if let Err(err) = check_value(e.calc, e.value) {
                    panic!("{}: {err}", d.key);
                }
                for lang in 0..5 {
                    let want = shown(e.value, lang);
                    let ans = digits_joined(e.answer[lang], lang);
                    assert!(
                        ans.contains(&want),
                        "{} [{lang}]: answer {:?} does not show {want}",
                        d.key,
                        e.answer[lang]
                    );
                }
                checked += 1;
            }
        }
        assert!(checked >= 80, "only {checked} examples checked");
    }

    #[test]
    fn no_duplicate_texts_across_skills() {
        for lang in 0..5 {
            let mut seen: HashMap<&str, &str> = HashMap::new();
            for d in all() {
                for t in texts(d) {
                    if let Some(other) = seen.insert(t[lang], d.key) {
                        panic!("{} and {other} share [{lang}] {:?}", d.key, t[lang]);
                    }
                }
            }
        }
    }

    /// Theme words of the English texts (situations, not maths words).
    const THEMES: &[(&str, &[&str])] = &[
        (
            "money",
            &[
                "€", "euro", "euros", "price", "prices", "cost", "costs", "pay", "pays",
            ],
        ),
        (
            "shopping",
            &["shop", "shops", "shopping", "buy", "buys", "sale", "sales"],
        ),
        (
            "cooking",
            &[
                "recipe", "recipes", "cake", "pizza", "flour", "kitchen", "cook",
            ],
        ),
        (
            "sport",
            &[
                "football",
                "basketball",
                "team",
                "match",
                "race",
                "races",
                "coach",
                "coaches",
            ],
        ),
        (
            "travel",
            &[
                "bus", "car", "taxi", "train", "plane", "trip", "road", "map", "maps",
            ],
        ),
        (
            "weather",
            &[
                "temperature",
                "temperatures",
                "rain",
                "rainfall",
                "forecast",
                "forecasts",
            ],
        ),
        (
            "games",
            &["game", "games", "dice", "cards", "board", "puzzle"],
        ),
        (
            "tech",
            &[
                "phone",
                "phones",
                "computer",
                "computers",
                "app",
                "apps",
                "chip",
            ],
        ),
        ("school", &["school", "class", "teacher", "teachers"]),
        ("building", &["wall", "roof", "builders", "tiles", "room"]),
    ];

    fn words(s: &str) -> Vec<String> {
        s.split(|c: char| !(c.is_alphanumeric() || c == '€'))
            // `45 €` and `3€` both count as the word `€`.
            .map(|w| {
                w.trim_start_matches(|c: char| c.is_ascii_digit())
                    .to_lowercase()
            })
            .filter(|w| !w.is_empty())
            .collect()
    }

    #[test]
    fn situations_are_varied() {
        let total = all().count();
        // Icons: no key on more than ~15% of the skills, and most of the set is used.
        let mut icons: HashMap<&str, usize> = HashMap::new();
        for d in all() {
            *icons.entry(d.icon).or_default() += 1;
        }
        for (icon, n) in &icons {
            assert!(*n <= VARIETY_CAP, "icon {icon} on {n} of {total} skills");
        }
        assert!(icons.len() >= 14, "only {} icons used", icons.len());
        // Theme words in the English texts.
        for (theme, ws) in THEMES {
            let skills: Vec<&str> = all()
                .filter(|d| {
                    texts(d)
                        .iter()
                        .any(|t| words(t[0]).iter().any(|w| ws.contains(&w.as_str())))
                })
                .map(|d| d.key)
                .collect();
            assert!(
                skills.len() <= VARIETY_CAP,
                "theme {theme} on {} skills: {skills:?}",
                skills.len()
            );
        }
        assert_eq!(words("Pay 45 € or 3€."), ["pay", "€", "or", "€"]);
    }

    /// Advanced worlds (9–16) get genuinely technical uses: every one of these topics names the
    /// situation the spec asks for.
    #[test]
    fn advanced_topics_have_convincing_uses() {
        let en = |k: &str| {
            texts(find(k).unwrap())
                .iter()
                .map(|t| t[0])
                .collect::<Vec<_>>()
                .join(" ")
        };
        for (key, must) in [
            ("log_basics", "decibels"),
            ("log_basics", "Earthquake"),
            ("exponential_equations", "compound interest"),
            ("matrix_operations", "photo"),
            ("derivative_power_rule", "acceleration"),
            ("circles_plane", "Positioning systems"),
            ("sets_venn", "databases"),
            ("logic_truth_tables", "logic gates"),
            ("determinants_systems", "circuit"),
            ("ruffini_division", "calculators"),
            ("nonlinear_systems", "parabola"),
            ("series_sums", "loan"),
            ("sine_cosine_rule", "triangulation"),
            ("growth_decay", "half-life"),
        ] {
            assert!(en(key).contains(must), "{key}: {must:?} missing");
        }
        let unique: HashSet<&str> = all().map(|d| d.key).collect();
        assert_eq!(unique.len(), 103);
    }

    #[test]
    fn serializes_the_api_shape() {
        let (items, icon) = out("add_within_100");
        assert_eq!(icon, "sport");
        let v = serde_json::to_value(&items).unwrap();
        let first = &v[0];
        assert_eq!(first.as_object().unwrap().len(), 2);
        for lang in ["en", "es", "eu", "ca", "gl"] {
            assert!(first["text"][lang].is_string(), "{lang}");
            assert!(first["example"]["question"][lang].is_string(), "{lang}");
            assert!(first["example"]["answer"][lang].is_string(), "{lang}");
        }
        assert_eq!(first["example"].as_object().unwrap().len(), 2);
        // An item without an example has `example: null`.
        let (items, _) = out("compare_integers");
        let v = serde_json::to_value(&items).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 2);
        assert!(v[1]["example"].is_null());
        assert!(v[1].get("example").is_some());
        // Unknown key: nothing (never happens for curriculum skills).
        assert!(out("nope").0.is_empty());
    }
}
