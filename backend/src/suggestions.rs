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

/// Rows returned by `GET /api/suggestions/unseen`; also the most ids per `POST .../seen`.
pub const UNSEEN_LIMIT: usize = 100;
/// Longest `applied_version` (since cycle 19).
pub const VERSION_MAX_CHARS: usize = 40;

pub const STATUSES: [&str; 4] = ["pending", "accepted", "rejected", "applied"];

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
            .ok_or("status must be pending, accepted, rejected, applied or all"),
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

// ------------------------------------------------------------------ applied (cycle 19)

/// The version to store when marking a suggestion applied: `version` trimmed, or the running
/// build's version (cut to 40 characters) when omitted/empty. At most 40 characters, no control
/// characters.
pub fn validate_version(version: Option<&str>, running: &str) -> Result<String, String> {
    match version.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(running.trim().chars().take(VERSION_MAX_CHARS).collect()),
        Some(v) if v.chars().count() > VERSION_MAX_CHARS => Err(format!(
            "version must be at most {VERSION_MAX_CHARS} characters long"
        )),
        Some(v) if v.chars().any(char::is_control) => {
            Err("version contains invalid characters".into())
        }
        Some(v) => Ok(v.to_string()),
    }
}

/// Why a suggestion in `status` can't be marked applied (only `accepted` can).
pub fn not_appliable_message(status: &str) -> String {
    match status {
        "applied" => "this suggestion is already applied".into(),
        s => format!("only an accepted suggestion can be marked applied (it is {s})"),
    }
}

pub const APPLIED_IS_FINAL: &str = "an applied suggestion can't be reviewed again";

/// `ids` of `POST /api/suggestions/seen`: at most 100.
pub fn validate_seen_ids(ids: &[i64]) -> Result<(), String> {
    if ids.len() > UNSEEN_LIMIT {
        return Err(format!("ids must have at most {UNSEEN_LIMIT} entries"));
    }
    Ok(())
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
    pub applied_at: Option<DateTime<Utc>>,
    pub applied_version: Option<String>,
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
    pub applied_at: Option<String>,
    pub applied_version: Option<String>,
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
            applied_at: self.applied_at.map(rfc3339),
            applied_version: self.applied_version.clone(),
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
    pub applied: i64,
}

impl Counts {
    pub fn from_rows(rows: &[(String, i64)]) -> Self {
        let mut c = Counts::default();
        for (status, n) in rows {
            match status.as_str() {
                "pending" => c.pending += n,
                "accepted" => c.accepted += n,
                "rejected" => c.rejected += n,
                "applied" => c.applied += n,
                _ => {}
            }
        }
        c
    }
}

const SELECT: &str = "SELECT s.id, s.text, s.status, s.reason, s.created_at, s.reviewed_at,
            s.applied_at, s.applied_version, u.username, s.locale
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

/// The caller's own suggestions whose status changed since the author last saw it.
pub fn unseen_sql() -> String {
    format!(
        "{SELECT} WHERE s.user_id = $1 AND s.status <> 'pending'
           AND s.author_seen_status IS DISTINCT FROM s.status
         ORDER BY COALESCE(s.applied_at, s.reviewed_at, s.created_at) DESC, s.id DESC
         LIMIT {UNSEEN_LIMIT}"
    )
}

/// `$1` = caller, `$2` = ids: marks the current status seen (only the caller's own rows).
pub const SEEN_SQL: &str = "UPDATE suggestions SET author_seen_status = status
     WHERE user_id = $1 AND id = ANY($2) AND status <> 'pending'
       AND author_seen_status IS DISTINCT FROM status";

pub const STATUS_OF_SQL: &str = "SELECT status FROM suggestions WHERE id = $1";

/// Only `accepted` → `applied` (atomic: a concurrent second call updates nothing).
pub fn applied_sql() -> String {
    format!(
        "WITH s AS (UPDATE suggestions SET status = 'applied', applied_at = now(),
                        applied_version = $2
                     WHERE id = $1 AND status = 'accepted' RETURNING *)
         {}",
        SELECT.replace("FROM suggestions s", "FROM s")
    )
}

pub const COUNTS_SQL: &str = "SELECT status, COUNT(*) FROM suggestions GROUP BY status";

pub fn review_sql() -> String {
    format!(
        "WITH s AS (UPDATE suggestions SET status = $2, reason = $3, reviewed_at = now(),
                        reviewed_by = $4
                     WHERE id = $1 AND status <> 'applied' RETURNING *)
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
                rejected: 2,
                applied: 0
            }
        );
        assert_eq!(
            serde_json::to_value(c).unwrap(),
            serde_json::json!({"pending": 3, "accepted": 0, "rejected": 2, "applied": 0})
        );
        // Applied is counted on its own, never as accepted.
        let c = Counts::from_rows(&[("accepted".into(), 4), ("applied".into(), 7)]);
        assert_eq!((c.accepted, c.applied), (4, 7));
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
            applied_at: None,
            applied_version: None,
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
                "reviewed_at": null, "applied_at": null, "applied_version": null})
        );
        // The author's view never exposes the username / locale.
        assert!(v.get("username").is_none());
        let a = serde_json::to_value(row().to_admin_out()).unwrap();
        assert_eq!(a["username"], "ana");
        assert_eq!(a["locale"], "eu");
        assert_eq!(a["id"], 7);
        assert!(a["reviewed_at"].is_null());
        assert_eq!(a.as_object().unwrap().len(), 10);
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
        assert!(rev.contains("WHERE id = $1 AND status <> 'applied' RETURNING *"));
        assert!(rev.contains("FROM s JOIN users u"));
    }

    // ------------------------------------------------------------- cycle 19: applied

    fn norm(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn applied_is_a_status_and_a_filter() {
        assert!(STATUSES.contains(&"applied"));
        assert_eq!(parse_filter(Some("applied")), Ok(Filter::Status("applied")));
        assert_eq!(
            parse_filter(Some("nope")).unwrap_err(),
            "status must be pending, accepted, rejected, applied or all"
        );
        // A review can never set `applied` (only the dedicated endpoint does).
        assert_eq!(
            validate_review("applied", Some("x")).unwrap_err(),
            "status must be accepted or rejected"
        );
    }

    #[test]
    fn version_validation() {
        // Omitted / null / blank → the running build's version.
        assert_eq!(validate_version(None, "a1b2c3d").unwrap(), "a1b2c3d");
        assert_eq!(validate_version(Some(""), "a1b2c3d").unwrap(), "a1b2c3d");
        assert_eq!(validate_version(Some("   "), "dev").unwrap(), "dev");
        // A very long running version is cut to 40 characters.
        let long = "x".repeat(60);
        assert_eq!(validate_version(None, &long).unwrap().chars().count(), 40);
        // Given versions are trimmed, ≤ 40 characters (Unicode), no control characters.
        assert_eq!(
            validate_version(Some("  v1.2 (abc1234)  "), "dev").unwrap(),
            "v1.2 (abc1234)"
        );
        assert!(validate_version(Some(&"a".repeat(40)), "dev").is_ok());
        assert!(validate_version(Some(&"é".repeat(40)), "dev").is_ok());
        assert_eq!(
            validate_version(Some(&"a".repeat(41)), "dev").unwrap_err(),
            "version must be at most 40 characters long"
        );
        assert_eq!(
            validate_version(Some("v1\n2"), "dev").unwrap_err(),
            "version contains invalid characters"
        );
        assert!(validate_version(Some("v1\0"), "dev").is_err());
    }

    #[test]
    fn only_accepted_becomes_applied() {
        let sql = norm(&applied_sql());
        assert!(
            sql.contains("WHERE id = $1 AND status = 'accepted' RETURNING *"),
            "{sql}"
        );
        assert!(sql.contains("status = 'applied', applied_at = now(), applied_version = $2"));
        assert!(sql.contains("FROM s JOIN users u"));
        // The refusal messages for every non-accepted status (pending, rejected, applied).
        assert_eq!(
            not_appliable_message("pending"),
            "only an accepted suggestion can be marked applied (it is pending)"
        );
        assert_eq!(
            not_appliable_message("rejected"),
            "only an accepted suggestion can be marked applied (it is rejected)"
        );
        assert_eq!(
            not_appliable_message("applied"),
            "this suggestion is already applied"
        );
        // Applied is final: a review never touches an applied row.
        assert!(norm(&review_sql()).contains("status <> 'applied'"));
        assert_eq!(
            norm(STATUS_OF_SQL),
            "SELECT status FROM suggestions WHERE id = $1"
        );
    }

    #[test]
    fn applied_output_shape() {
        let mut r = row();
        r.status = "applied".into();
        r.applied_at = Some(
            DateTime::parse_from_rfc3339("2026-12-07T09:30:00Z")
                .unwrap()
                .with_timezone(&Utc),
        );
        r.applied_version = Some("a1b2c3d".into());
        let v = serde_json::to_value(r.to_out()).unwrap();
        assert_eq!(v["status"], "applied");
        assert_eq!(v["applied_at"], "2026-12-07T09:30:00Z");
        assert_eq!(v["applied_version"], "a1b2c3d");
        let a = serde_json::to_value(r.to_admin_out()).unwrap();
        assert_eq!(a["applied_version"], "a1b2c3d");
    }

    #[test]
    fn unseen_and_seen_are_per_user() {
        let unseen = norm(&unseen_sql());
        assert!(unseen.contains("WHERE s.user_id = $1"), "{unseen}");
        assert!(unseen.contains("s.status <> 'pending'"));
        assert!(unseen.contains("s.author_seen_status IS DISTINCT FROM s.status"));
        assert!(unseen.contains("LIMIT 100"));
        let seen = norm(SEEN_SQL);
        assert!(seen.contains("SET author_seen_status = status"));
        assert!(
            seen.contains("WHERE user_id = $1 AND id = ANY($2)"),
            "{seen}"
        );
        assert!(seen.contains("status <> 'pending'"));
        // Neither query can reach another user's rows: `$1` is always the caller.
        assert_eq!(unseen.matches("$1").count(), 1);
        assert!(!unseen.contains("$2"));
    }

    #[test]
    fn seen_ids_limit() {
        assert!(validate_seen_ids(&[]).is_ok());
        assert!(validate_seen_ids(&[1; 100]).is_ok());
        assert_eq!(
            validate_seen_ids(&[1; 101]).unwrap_err(),
            "ids must have at most 100 entries"
        );
    }

    /// The cycle-19 migration only widens the CHECK and adds columns: no row is deleted and no
    /// existing column (status, text, reason, timestamps) is rewritten.
    #[test]
    fn migration_0013_keeps_existing_rows() {
        let raw = include_str!("../migrations/0013_suggestion_applied.sql");
        let sql: String = raw
            .lines()
            .map(|l| l.split("--").next().unwrap())
            .collect::<Vec<_>>()
            .join(" ");
        let sql = norm(&sql);
        assert!(!sql.contains("DELETE"), "{sql}");
        assert!(!sql.contains("DROP COLUMN"));
        assert!(!sql.contains("DROP TABLE"));
        assert!(!sql.contains("TRUNCATE"));
        assert!(sql.contains("CHECK (status IN ('pending', 'accepted', 'rejected', 'applied'))"));
        for col in [
            "applied_at TIMESTAMPTZ",
            "applied_version TEXT",
            "author_seen_status TEXT",
        ] {
            assert!(
                sql.contains(&format!("ADD COLUMN IF NOT EXISTS {col}")),
                "{col}"
            );
        }
        // The only UPDATE writes the new column, never `status`.
        let updates: Vec<&str> = sql.split("UPDATE").skip(1).collect();
        assert_eq!(updates.len(), 1);
        assert!(updates[0]
            .trim_start()
            .starts_with("suggestions SET author_seen_status = status WHERE"));
        // Every status value of 0004 is still allowed.
        for s in ["pending", "accepted", "rejected"] {
            assert!(sql.contains(&format!("'{s}'")));
        }
    }
}
