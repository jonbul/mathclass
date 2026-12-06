//! Suggestions: private feedback from users to the admins. Pure validation rules + SQL.

use chrono::{DateTime, Utc};
use serde::Serialize;

pub const TEXT_MIN_CHARS: usize = 10;
pub const TEXT_MAX_CHARS: usize = 1000;
pub const REASON_MAX_CHARS: usize = 1000;
/// Pending suggestions a user may have at the same time.
pub const MAX_PENDING: i64 = 5;
/// Rows returned by `GET /api/suggestions/mine` (newest first).
pub const MINE_LIMIT: i64 = 100;
/// Rows returned by `GET /api/admin/suggestions` (newest first).
pub const ADMIN_LIMIT: i64 = 500;

pub const TOO_MANY_PENDING: &str =
    "you already have 5 pending suggestions; wait until they are reviewed";

pub const STATUSES: [&str; 3] = ["pending", "accepted", "rejected"];

/// Allowed characters: anything except control characters other than newline / CR / tab.
fn has_bad_control(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}

/// Trimmed suggestion text, 10–1000 characters, no control characters.
pub fn validate_text(text: &str) -> Result<String, String> {
    let t = text.trim();
    let n = t.chars().count();
    if n < TEXT_MIN_CHARS {
        return Err(format!(
            "text must be at least {TEXT_MIN_CHARS} characters long"
        ));
    }
    if n > TEXT_MAX_CHARS {
        return Err(format!(
            "text must be at most {TEXT_MAX_CHARS} characters long"
        ));
    }
    if has_bad_control(t) {
        return Err("text contains invalid characters".into());
    }
    Ok(t.to_string())
}

/// Whether a user with `pending` pending suggestions may submit another one.
pub fn can_submit(pending: i64) -> bool {
    pending < MAX_PENDING
}

/// `status` filter of the admin list: omitted → `all`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Status(&'static str),
}

pub fn parse_filter(q: Option<&str>) -> Result<Filter, &'static str> {
    match q {
        None | Some("all") => Ok(Filter::All),
        Some(s) => STATUSES
            .iter()
            .find(|v| **v == s)
            .map(|v| Filter::Status(v))
            .ok_or("status must be pending, accepted, rejected or all"),
    }
}

impl Filter {
    /// Value for the SQL `($1::TEXT IS NULL OR status = $1)` filter.
    pub fn sql_value(self) -> Option<&'static str> {
        match self {
            Filter::All => None,
            Filter::Status(s) => Some(s),
        }
    }
}

/// A validated admin review: new status and the reason to store (trimmed, `None` when empty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub status: &'static str,
    pub reason: Option<String>,
}

pub fn validate_review(status: &str, reason: Option<&str>) -> Result<Review, String> {
    let status = match status {
        "accepted" => "accepted",
        "rejected" => "rejected",
        _ => return Err("status must be accepted or rejected".into()),
    };
    let reason = reason.map(str::trim).filter(|r| !r.is_empty());
    if let Some(r) = reason {
        if r.chars().count() > REASON_MAX_CHARS {
            return Err(format!(
                "reason must be at most {REASON_MAX_CHARS} characters long"
            ));
        }
        if has_bad_control(r) {
            return Err("reason contains invalid characters".into());
        }
    }
    if status == "rejected" && reason.is_none() {
        return Err("a reason is required when rejecting a suggestion".into());
    }
    Ok(Review {
        status,
        reason: reason.map(str::to_string),
    })
}

// ------------------------------------------------------------------ rows / API shapes

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Row {
    pub id: i64,
    pub text: String,
    pub status: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub username: String,
    pub locale: String,
}

fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// `Suggestion` in docs/API.md (what the author sees).
#[derive(Debug, Clone, Serialize)]
pub struct SuggestionOut {
    pub id: i64,
    pub text: String,
    pub status: String,
    pub reason: Option<String>,
    pub created_at: String,
    pub reviewed_at: Option<String>,
}

/// `AdminSuggestion`: `Suggestion` + author username + locale.
#[derive(Debug, Clone, Serialize)]
pub struct AdminSuggestionOut {
    #[serde(flatten)]
    pub base: SuggestionOut,
    pub username: String,
    pub locale: String,
}

impl Row {
    pub fn to_out(&self) -> SuggestionOut {
        SuggestionOut {
            id: self.id,
            text: self.text.clone(),
            status: self.status.clone(),
            reason: self.reason.clone(),
            created_at: rfc3339(self.created_at),
            reviewed_at: self.reviewed_at.map(rfc3339),
        }
    }

    pub fn to_admin_out(&self) -> AdminSuggestionOut {
        AdminSuggestionOut {
            base: self.to_out(),
            username: self.username.clone(),
            locale: self.locale.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub pending: i64,
    pub accepted: i64,
    pub rejected: i64,
}

impl Counts {
    pub fn from_rows(rows: &[(String, i64)]) -> Self {
        let mut c = Counts::default();
        for (status, n) in rows {
            match status.as_str() {
                "pending" => c.pending += n,
                "accepted" => c.accepted += n,
                "rejected" => c.rejected += n,
                _ => {}
            }
        }
        c
    }
}

const SELECT: &str = "SELECT s.id, s.text, s.status, s.reason, s.created_at, s.reviewed_at,
            u.username, s.locale
     FROM suggestions s JOIN users u ON u.id = s.user_id";

pub fn insert_sql() -> String {
    format!(
        "WITH s AS (INSERT INTO suggestions (user_id, text, locale)
                     VALUES ($1, $2, $3) RETURNING *)
         {}",
        SELECT.replace("FROM suggestions s", "FROM s")
    )
}

pub const PENDING_COUNT_SQL: &str =
    "SELECT COUNT(*) FROM suggestions WHERE user_id = $1 AND status = 'pending'";

/// Only the caller's own rows (never other users').
pub fn mine_sql() -> String {
    format!(
        "{SELECT} WHERE s.user_id = $1 ORDER BY s.created_at DESC, s.id DESC LIMIT {MINE_LIMIT}"
    )
}

pub fn admin_list_sql() -> String {
    format!(
        "{SELECT} WHERE ($1::TEXT IS NULL OR s.status = $1)
         ORDER BY s.created_at DESC, s.id DESC LIMIT {ADMIN_LIMIT}"
    )
}

pub const COUNTS_SQL: &str = "SELECT status, COUNT(*) FROM suggestions GROUP BY status";

pub fn review_sql() -> String {
    format!(
        "WITH s AS (UPDATE suggestions SET status = $2, reason = $3, reviewed_at = now(),
                        reviewed_by = $4
                     WHERE id = $1 RETURNING *)
         {}",
        SELECT.replace("FROM suggestions s", "FROM s")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_length_is_counted_after_trim_in_characters() {
        assert!(validate_text("short").is_err());
        assert!(validate_text("   123456789   ").is_err()); // 9 chars after trim
        assert_eq!(validate_text("  1234567890  ").unwrap(), "1234567890");
        // Multi-byte characters count once each.
        assert!(validate_text("ñññññññññ").is_err());
        assert!(validate_text("ññññññññññ").is_ok());
        assert!(validate_text(&"a".repeat(1000)).is_ok());
        assert!(validate_text(&"é".repeat(1000)).is_ok());
        assert!(validate_text(&"a".repeat(1001)).is_err());
        assert!(validate_text(&format!("  {}  ", "a".repeat(1000))).is_ok());
        assert!(validate_text("").is_err());
        let e = validate_text("abc").unwrap_err();
        assert_eq!(e, "text must be at least 10 characters long");
    }

    #[test]
    fn text_control_characters() {
        assert!(validate_text("line one\nline two\tok").is_ok());
        assert!(validate_text("windows\r\nnewline ok").is_ok());
        assert!(validate_text("null byte \0 here").is_err());
        assert!(validate_text("bell \u{7} character").is_err());
    }

    #[test]
    fn pending_limit() {
        assert!(can_submit(0));
        assert!(can_submit(4));
        assert!(!can_submit(5));
        assert!(!can_submit(9));
        assert!(TOO_MANY_PENDING.contains('5'));
        let s = PENDING_COUNT_SQL;
        assert!(s.contains("user_id = $1") && s.contains("status = 'pending'"));
    }

    #[test]
    fn filters() {
        assert_eq!(parse_filter(None), Ok(Filter::All));
        assert_eq!(parse_filter(Some("all")), Ok(Filter::All));
        assert_eq!(parse_filter(Some("pending")), Ok(Filter::Status("pending")));
        assert_eq!(
            parse_filter(Some("accepted")).unwrap().sql_value(),
            Some("accepted")
        );
        assert_eq!(
            parse_filter(Some("rejected")).unwrap().sql_value(),
            Some("rejected")
        );
        assert_eq!(Filter::All.sql_value(), None);
        assert!(parse_filter(Some("")).is_err());
        assert!(parse_filter(Some("Pending")).is_err());
        assert!(parse_filter(Some("done")).is_err());
    }

    #[test]
    fn reject_requires_reason() {
        assert!(validate_review("rejected", None).is_err());
        assert!(validate_review("rejected", Some("")).is_err());
        assert_eq!(
            validate_review("rejected", Some("   ")).unwrap_err(),
            "a reason is required when rejecting a suggestion"
        );
        assert_eq!(
            validate_review("rejected", Some("  Already planned  ")).unwrap(),
            Review {
                status: "rejected",
                reason: Some("Already planned".into())
            }
        );
    }

    #[test]
    fn accept_reason_is_optional() {
        assert_eq!(
            validate_review("accepted", None).unwrap(),
            Review {
                status: "accepted",
                reason: None
            }
        );
        assert_eq!(
            validate_review("accepted", Some("  ")).unwrap().reason,
            None
        );
        assert_eq!(
            validate_review("accepted", Some("Thanks!")).unwrap().reason,
            Some("Thanks!".into())
        );
        assert!(validate_review("accepted", Some(&"a".repeat(1001))).is_err());
        assert!(validate_review("accepted", Some(&"a".repeat(1000))).is_ok());
        assert!(validate_review("accepted", Some("bad \0")).is_err());
    }

    #[test]
    fn review_status_values() {
        for s in ["pending", "", "ACCEPTED", "all", "done"] {
            assert_eq!(
                validate_review(s, Some("x")).unwrap_err(),
                "status must be accepted or rejected"
            );
        }
    }

    #[test]
    fn counts_from_rows() {
        let c = Counts::from_rows(&[
            ("pending".into(), 3),
            ("rejected".into(), 2),
            ("weird".into(), 9),
        ]);
        assert_eq!(
            c,
            Counts {
                pending: 3,
                accepted: 0,
                rejected: 2
            }
        );
        assert_eq!(
            serde_json::to_value(c).unwrap(),
            serde_json::json!({"pending": 3, "accepted": 0, "rejected": 2})
        );
    }

    fn row() -> Row {
        Row {
            id: 7,
            text: "More fraction games".into(),
            status: "rejected".into(),
            reason: Some("Already there".into()),
            created_at: DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            reviewed_at: None,
            username: "ana".into(),
            locale: "eu".into(),
        }
    }

    #[test]
    fn output_shapes() {
        let v = serde_json::to_value(row().to_out()).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"id": 7, "text": "More fraction games", "status": "rejected",
                "reason": "Already there", "created_at": "2026-12-01T10:00:00Z",
                "reviewed_at": null})
        );
        // The author's view never exposes the username / locale.
        assert!(v.get("username").is_none());
        let a = serde_json::to_value(row().to_admin_out()).unwrap();
        assert_eq!(a["username"], "ana");
        assert_eq!(a["locale"], "eu");
        assert_eq!(a["id"], 7);
        assert!(a["reviewed_at"].is_null());
        assert_eq!(a.as_object().unwrap().len(), 8);
    }

    #[test]
    fn sql_scopes() {
        let norm = |s: String| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let mine = norm(mine_sql());
        assert!(mine.contains("WHERE s.user_id = $1"), "{mine}");
        assert!(mine.contains("ORDER BY s.created_at DESC, s.id DESC LIMIT 100"));
        let admin = norm(admin_list_sql());
        assert!(admin.contains("($1::TEXT IS NULL OR s.status = $1)"));
        assert!(admin.contains("LIMIT 500"));
        let ins = norm(insert_sql());
        assert!(ins.contains("FROM s JOIN users u"), "{ins}");
        let rev = norm(review_sql());
        assert!(rev.contains("reviewed_at = now()"));
        assert!(rev.contains("WHERE id = $1 RETURNING *"));
        assert!(rev.contains("FROM s JOIN users u"));
    }
}
