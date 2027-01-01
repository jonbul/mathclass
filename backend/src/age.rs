//! Age and a parent's permission (cycle 57, GDPR article 8): in Spain, under 14 a parent or
//! guardian has to agree. Only the answer is kept, never a birth date.

use crate::error::AppError;
use serde::Deserialize;

/// Message of the 400 `validation_error` when somebody under 14 has no permission.
pub const PARENT_CONSENT_REQUIRED: &str = "PARENT_CONSENT_REQUIRED";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Group {
    #[serde(rename = "14plus")]
    Plus14,
    #[serde(rename = "under14")]
    Under14,
}

impl Group {
    pub fn key(self) -> &'static str {
        match self {
            Group::Plus14 => "14plus",
            Group::Under14 => "under14",
        }
    }
}

/// `{"group": "14plus" | "under14", "parent_consent": bool}`
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Age {
    group: Group,
    #[serde(default)]
    parent_consent: bool,
}

impl Age {
    /// The group to store; under 14 only with a parent's permission.
    pub fn check(self) -> Result<Group, AppError> {
        if self.group == Group::Under14 && !self.parent_consent {
            return Err(AppError::validation(PARENT_CONSENT_REQUIRED));
        }
        Ok(self.group)
    }
}

/// `SET` list that stores the group bound as `$n` (text; NULL leaves everything as it was).
macro_rules! set_age {
    ($n:literal) => {
        concat!(
            "age_group = COALESCE($",
            $n,
            ", age_group), ",
            "age_confirmed_at = CASE WHEN $",
            $n,
            "::TEXT IS NULL THEN age_confirmed_at ELSE now() END, ",
            "parent_consent_at = CASE WHEN $",
            $n,
            "::TEXT IS NULL THEN parent_consent_at ",
            "WHEN $",
            $n,
            " = 'under14' THEN now() END"
        )
    };
}
pub(crate) use set_age;

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Age, serde_json::Error> {
        serde_json::from_str(s)
    }

    #[test]
    fn under_14_needs_a_parent() {
        let ok = |s| parse(s).unwrap().check().map(Group::key).ok();
        assert_eq!(ok(r#"{"group":"14plus"}"#), Some("14plus"));
        assert_eq!(ok(r#"{"group":"under14"}"#), None);
        assert_eq!(ok(r#"{"group":"under14","parent_consent":false}"#), None);
        assert_eq!(
            ok(r#"{"group":"under14","parent_consent":true}"#),
            Some("under14")
        );
        for bad in [
            r#"{"group":"13"}"#,
            r#"{}"#,
            r#"{"group":"under14","parent_consent":"yes"}"#,
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
