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
