//! Localized text: `{"en": ..., "es": ..., "eu": ...}`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct L10n {
    pub en: String,
    pub es: String,
    pub eu: String,
}

impl L10n {
    pub fn new(en: impl Into<String>, es: impl Into<String>, eu: impl Into<String>) -> Self {
        Self {
            en: en.into(),
            es: es.into(),
            eu: eu.into(),
        }
    }

    /// Same text in every language (formulas, numbers).
    pub fn same(s: impl Into<String>) -> Self {
        let s = s.into();
        Self {
            en: s.clone(),
            es: s.clone(),
            eu: s,
        }
    }
}

/// Supported UI locales.
pub const LOCALES: [&str; 3] = ["en", "es", "eu"];

pub fn is_valid_locale(s: &str) -> bool {
    LOCALES.contains(&s)
}
