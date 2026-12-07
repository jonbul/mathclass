//! Localized text: `{"en": ..., "es": ..., "eu": ..., "ca": ..., "gl": ...}`.

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct L10n {
    pub en: String,
    pub es: String,
    pub eu: String,
    pub ca: String,
    pub gl: String,
}

/// Wire/DB shape accepted on read. Rows written before Catalan/Galician existed (e.g. questions
/// of a practice session started before the upgrade) only have `en`/`es`/`eu`; the missing
/// languages fall back to Spanish so the API always returns all five fields.
#[derive(Deserialize)]
struct L10nRaw {
    en: String,
    es: String,
    eu: String,
    #[serde(default)]
    ca: Option<String>,
    #[serde(default)]
    gl: Option<String>,
}

impl<'de> Deserialize<'de> for L10n {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let r = L10nRaw::deserialize(d)?;
        let fallback = |v: Option<String>, es: &str| match v {
            Some(s) if !s.is_empty() => s,
            _ => es.to_string(),
        };
        Ok(L10n {
            ca: fallback(r.ca, &r.es),
            gl: fallback(r.gl, &r.es),
            en: r.en,
            es: r.es,
            eu: r.eu,
        })
    }
}

impl L10n {
    pub fn new(
        en: impl Into<String>,
        es: impl Into<String>,
        eu: impl Into<String>,
        ca: impl Into<String>,
        gl: impl Into<String>,
    ) -> Self {
        Self {
            en: en.into(),
            es: es.into(),
            eu: eu.into(),
            ca: ca.into(),
            gl: gl.into(),
        }
    }

    /// Same text in every language (formulas, numbers).
    pub fn same(s: impl Into<String>) -> Self {
        let s = s.into();
        Self {
            en: s.clone(),
            es: s.clone(),
            eu: s.clone(),
            ca: s.clone(),
            gl: s,
        }
    }

    /// All texts in `LOCALES` order.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn all(&self) -> [&str; 5] {
        [&self.en, &self.es, &self.eu, &self.ca, &self.gl]
    }
}

impl L10n {
    /// The same texts with decimals written the way each language writes them in prose
    /// (cycle 15, for explanations and diagnosis messages): `en` unchanged, `es`/`eu`/`ca`/`gl`
    /// through `comma_decimals`.
    pub fn with_locale_decimals(&self) -> L10n {
        L10n {
            en: self.en.clone(),
            es: comma_decimals(&self.es),
            eu: comma_decimals(&self.eu),
            ca: comma_decimals(&self.ca),
            gl: comma_decimals(&self.gl),
        }
    }
}

/// Decimal comma for prose: every `.` between two digits becomes `,` (`0.75` → `0,75`). When at
/// least one decimal was converted, every `, ` separating two numbers becomes `; ` so lists
/// and coordinates stay readable (`(2.5, 3)` → `(2,5; 3)`). Text without such a decimal is
/// returned unchanged.
pub fn comma_decimals(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(|ch| ch.is_ascii_digit());
    let mut out: Vec<char> = Vec::with_capacity(c.len());
    let mut converted = false;
    for (i, &ch) in c.iter().enumerate() {
        if ch == '.' && i > 0 && digit(i - 1) && digit(i + 1) {
            out.push(',');
            converted = true;
        } else {
            out.push(ch);
        }
    }
    if !converted {
        return s.to_string();
    }
    let num_start = |i: usize| match out.get(i) {
        Some(d) if d.is_ascii_digit() => true,
        Some('-' | '−') => out.get(i + 1).is_some_and(|d| d.is_ascii_digit()),
        _ => false,
    };
    let mut res = String::with_capacity(out.len() + 4);
    for i in 0..out.len() {
        let list_sep = out[i] == ','
            && i > 0
            && out[i - 1].is_ascii_digit()
            && out.get(i + 1) == Some(&' ')
            && num_start(i + 2);
        res.push(if list_sep { ';' } else { out[i] });
    }
    res
}

/// `serialize_with` for prose texts whose decimals follow the language (explanations,
/// diagnosis messages).
pub fn ser_locale_decimals<S: serde::Serializer>(l: &L10n, s: S) -> Result<S::Ok, S::Error> {
    l.with_locale_decimals().serialize(s)
}

/// `ser_locale_decimals` for an optional text.
pub fn ser_locale_decimals_opt<S: serde::Serializer>(
    l: &Option<L10n>,
    s: S,
) -> Result<S::Ok, S::Error> {
    l.as_ref().map(L10n::with_locale_decimals).serialize(s)
}

/// Supported UI locales.
pub const LOCALES: [&str; 5] = ["en", "es", "eu", "ca", "gl"];

/// Validation message for an unsupported locale.
pub const LOCALE_ERROR: &str = "locale must be one of en, es, eu, ca, gl";

pub fn is_valid_locale(s: &str) -> bool {
    LOCALES.contains(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_include_catalan_and_galician() {
        for l in ["en", "es", "eu", "ca", "gl"] {
            assert!(is_valid_locale(l), "{l}");
        }
        for l in ["", "fr", "CA", "gl-ES", "ca ", "pt"] {
            assert!(!is_valid_locale(l), "{l:?}");
        }
        for l in LOCALES {
            assert!(LOCALE_ERROR.contains(l));
        }
    }

    #[test]
    fn serializes_all_five_fields() {
        let v = serde_json::to_value(L10n::new("a", "b", "c", "d", "e")).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"en": "a", "es": "b", "eu": "c", "ca": "d", "gl": "e"})
        );
        let s = serde_json::to_value(L10n::same("7")).unwrap();
        assert_eq!(s.as_object().unwrap().len(), 5);
    }

    #[test]
    fn decimal_commas_in_prose() {
        assert_eq!(
            comma_decimals("3.14 × 16 = 50.24 ≈ 50.2"),
            "3,14 × 16 = 50,24 ≈ 50,2"
        );
        assert_eq!(comma_decimals("0.75 = 75/100"), "0,75 = 75/100");
        assert_eq!(comma_decimals("−0.5 y -2.25"), "−0,5 y -2,25");
        // Lists and coordinates: the separator becomes "; " (only between numbers).
        assert_eq!(comma_decimals("(2.5, 3)"), "(2,5; 3)");
        assert_eq!(comma_decimals("1.5, 2.25, −3 eta 4"), "1,5; 2,25; −3 eta 4");
        assert_eq!(comma_decimals("x = 2.5, so y = 3"), "x = 2,5, so y = 3");
        // Nothing converted: unchanged, including integer lists and sentence ends.
        for t in [
            "1, 2, 3",
            "Es 5. Luego 3.",
            "x = 4, y = 5",
            "...",
            "2,5 ya",
            "",
            "a.b",
            "x^2 + 5x",
        ] {
            assert_eq!(comma_decimals(t), t);
        }
        assert_eq!(comma_decimals("Es 5. 3.5 es"), "Es 5. 3,5 es");
    }

    #[test]
    fn locale_decimals_keep_english() {
        let l = L10n::new("0.5, 1", "0.5, 1", "0.5, 1", "0.5, 1", "0.5, 1");
        let v = serde_json::to_value(l.with_locale_decimals()).unwrap();
        assert_eq!(v["en"], "0.5, 1");
        for k in ["es", "eu", "ca", "gl"] {
            assert_eq!(v[k], "0,5; 1", "{k}");
        }
        #[derive(Serialize)]
        struct W {
            #[serde(serialize_with = "ser_locale_decimals")]
            a: L10n,
            #[serde(serialize_with = "ser_locale_decimals_opt")]
            b: Option<L10n>,
            #[serde(serialize_with = "ser_locale_decimals_opt")]
            c: Option<L10n>,
        }
        let v = serde_json::to_value(W {
            a: L10n::same("1.5"),
            b: Some(L10n::same("2.5")),
            c: None,
        })
        .unwrap();
        assert_eq!(
            (&v["a"]["en"], &v["a"]["gl"]),
            (&"1.5".into(), &"1,5".into())
        );
        assert_eq!(
            (&v["b"]["en"], &v["b"]["eu"]),
            (&"2.5".into(), &"2,5".into())
        );
        assert!(v["c"].is_null());
    }

    #[test]
    fn roundtrip() {
        let l = L10n::new("a", "b", "c", "d", "e");
        let back: L10n = serde_json::from_value(serde_json::to_value(&l).unwrap()).unwrap();
        assert_eq!(back, l);
    }

    #[test]
    fn legacy_three_language_rows_fall_back_to_spanish() {
        let l: L10n =
            serde_json::from_str(r#"{"en":"Solve","es":"Resuelve","eu":"Ebatzi"}"#).unwrap();
        assert_eq!(l.ca, "Resuelve");
        assert_eq!(l.gl, "Resuelve");
        assert_eq!(l.all().len(), 5);
        let empty: L10n =
            serde_json::from_str(r#"{"en":"a","es":"b","eu":"c","ca":"","gl":"x"}"#).unwrap();
        assert_eq!((empty.ca.as_str(), empty.gl.as_str()), ("b", "x"));
        assert!(serde_json::from_str::<L10n>(r#"{"en":"a","es":"b"}"#).is_err());
    }
}
