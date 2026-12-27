//! API error type mapped to the contract's `{"error": code, "message": text}` JSON.

use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::de::DeserializeOwned;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("invalid login or password")]
    InvalidCredentials,
    #[error("authentication required")]
    Unauthorized,
    #[error("you must change your password first")]
    PasswordChangeRequired,
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("email already registered")]
    EmailTaken,
    #[error("username already taken")]
    UsernameTaken,
    #[error("you can't add yourself as a friend")]
    CannotFriendSelf,
    #[error("you are already friends")]
    AlreadyFriends,
    #[error("a friend request to this user is already pending")]
    RequestPending,
    /// 429 `too_many_pending`: a count limit that frees up when the user cancels something.
    #[error("{0}")]
    TooManyPending(String),
    #[error("too many attempts, try again later")]
    RateLimited,
    /// 429 `rate_limited` with a specific message (e.g. too many pending suggestions).
    #[error("{0}")]
    TooManyRequests(String),
    /// 409: the world is already unlocked (exam passed or every skill open).
    #[error("{0}")]
    ExamNotNeeded(String),
    /// 409: another exam is running (extra fields `exam_id`, `world_key`, `expires_at`).
    #[error("an exam is already in progress")]
    ExamInProgress {
        exam_id: String,
        world_key: String,
        expires_at: String,
    },
    /// 409: the exam's 30 minutes are over.
    #[error("this exam has expired")]
    ExamExpired,
    /// 429: a failed exam of this world is cooling down (extra field `retry_at`).
    #[error("you can retry this exam at {retry_at}")]
    ExamCooldown { retry_at: String },
    /// 403: duels are only between friends.
    #[error("you can only duel your friends")]
    NotFriends,
    /// 409: the skill is not unlocked for one of the players (extra field `locked_for`).
    #[error("this skill is not unlocked for both players")]
    DuelSkillLocked { locked_for: String },
    /// 409: the pair already has an open duel (extra field `duel_id`).
    #[error("you already have an open duel with this friend")]
    DuelExists { duel_id: String },
    /// 409: the duel (or the caller's play) is not in a state that allows this.
    #[error("{0}")]
    DuelWrongState(String),
    /// 409: the answer was written for another question than `question_id` (cycle 31; extra
    /// field `current_index`: the first unanswered question, null when all are answered).
    #[error("this is not the question you are answering; reload to continue")]
    QuestionMismatch { current_index: Option<i32> },
    /// 409: the play's time is over.
    #[error("your time for this duel is over")]
    DuelExpired,
    /// 409: one reaction per player.
    #[error("you already reacted to this duel")]
    AlreadyReacted,
    /// 429: 5 open duels (extra field `limit_for`: `you` | `friend`).
    #[error("too many open duels; finish one first")]
    TooManyDuels { limit_for: String },
    /// 409: today's daily challenge is already finished (or expired).
    #[error("today's daily challenge is already done; come back tomorrow")]
    DailyDone,
    /// 409: the daily challenge's 15 minutes are over.
    #[error("the time for this daily challenge is over")]
    DailyExpired,
    /// 409: no open mistake topic to practise (since cycle 16).
    #[error("there are no mistakes to fix right now")]
    NoMistakes,
    /// 409: the suggestion's status doesn't allow this (since cycle 19: only `accepted` can
    /// become `applied`; `applied` is final).
    #[error("{0}")]
    SuggestionWrongState(String),
    /// 403: the admin account can't be deleted (since cycle 15).
    #[error("the admin account cannot be deleted")]
    AdminCannotDelete,
    /// 403: an administrator's password is never reset from the admin page (since cycle 47).
    #[error("administrators' passwords can't be reset here; use change password")]
    AdminCannotReset,
    /// 400: `confirm` is not the account's username (since cycle 15).
    #[error("type your username to confirm")]
    ConfirmMismatch,
    /// 400: a malformed answer to an interactive question (since cycle 21; the question is not
    /// consumed).
    #[error("{0}")]
    InvalidAnswer(String),
    /// 409 `limit_reached` (cycle 33, classroom count limits; extra fields `limit`, `max`).
    #[error("limit reached: at most {max} ({limit})")]
    LimitReached { limit: &'static str, max: i64 },
    /// 409: a teacher can't join their own class (cycle 33).
    #[error("you can't join your own class")]
    OwnClass,
    /// 409: already a member of the class (cycle 33).
    #[error("you are already in this class")]
    AlreadyMember,
    /// 409: the class is archived (read-only) (cycle 33).
    #[error("this class is archived")]
    ClassArchived,
    /// 409: the same skill / exam is already an open assignment of the class (cycle 33).
    #[error("this is already an open assignment of the class")]
    AssignmentExists,
    /// 409: the assignment is already closed (cycle 33).
    #[error("this assignment is already closed")]
    AssignmentClosed,
    /// 409: the caller already hosts an open Live Match room (extra field `code`; cycle 51).
    #[error("you already have an open live match")]
    LiveRoomOpen { code: String },
    /// 429: too many Live Match rooms on the server (cycle 51).
    #[error("too many live matches right now; try again in a few minutes")]
    LiveBusy,
    /// 409: a guest can't join this Live Match room now (extra field `reason`; cycle 52).
    #[error("you can't join this live match")]
    LiveNotJoinable { reason: &'static str },
    /// 409: somebody with a session plays with their account, never as a guest (cycle 52).
    #[error("you are already logged in")]
    AlreadyLoggedIn,
    #[error("method not allowed")]
    MethodNotAllowed,
    #[error("request body is too large")]
    PayloadTooLarge,
    #[error("internal error")]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation_error",
            Self::InvalidCredentials => "invalid_credentials",
            Self::Unauthorized => "unauthorized",
            Self::PasswordChangeRequired => "password_change_required",
            Self::Forbidden(_) => "forbidden",
            Self::NotFound(_) => "not_found",
            Self::EmailTaken => "email_taken",
            Self::UsernameTaken => "username_taken",
            Self::CannotFriendSelf => "cannot_friend_self",
            Self::AlreadyFriends => "already_friends",
            Self::RequestPending => "request_pending",
            Self::TooManyPending(_) => "too_many_pending",
            Self::RateLimited | Self::TooManyRequests(_) => "rate_limited",
            Self::ExamNotNeeded(_) => "exam_not_needed",
            Self::ExamInProgress { .. } => "exam_in_progress",
            Self::ExamExpired => "exam_expired",
            Self::QuestionMismatch { .. } => "question_mismatch",
            Self::ExamCooldown { .. } => "exam_cooldown",
            Self::NotFriends => "not_friends",
            Self::DuelSkillLocked { .. } => "duel_skill_locked",
            Self::DuelExists { .. } => "duel_exists",
            Self::DuelWrongState(_) => "duel_wrong_state",
            Self::DuelExpired => "duel_expired",
            Self::AlreadyReacted => "already_reacted",
            Self::TooManyDuels { .. } => "too_many_duels",
            Self::DailyDone => "daily_done",
            Self::DailyExpired => "daily_expired",
            Self::NoMistakes => "no_mistakes",
            Self::SuggestionWrongState(_) => "suggestion_wrong_state",
            Self::AdminCannotDelete => "admin_cannot_delete",
            Self::AdminCannotReset => "admin_cannot_reset",
            Self::ConfirmMismatch => "confirm_mismatch",
            Self::InvalidAnswer(_) => "invalid_answer",
            Self::LimitReached { .. } => "limit_reached",
            Self::OwnClass => "own_class",
            Self::AlreadyMember => "already_member",
            Self::ClassArchived => "class_archived",
            Self::AssignmentExists => "assignment_exists",
            Self::AssignmentClosed => "assignment_closed",
            Self::LiveRoomOpen { .. } => "live_room_open",
            Self::LiveBusy => "live_busy",
            Self::LiveNotJoinable { .. } => "live_not_joinable",
            Self::AlreadyLoggedIn => "already_logged_in",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::PayloadTooLarge => "payload_too_large",
            Self::Internal(_) => "internal",
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_)
            | Self::CannotFriendSelf
            | Self::ConfirmMismatch
            | Self::InvalidAnswer(_) => StatusCode::BAD_REQUEST,
            Self::InvalidCredentials | Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::PasswordChangeRequired
            | Self::Forbidden(_)
            | Self::NotFriends
            | Self::AdminCannotDelete
            | Self::AdminCannotReset => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::EmailTaken
            | Self::UsernameTaken
            | Self::AlreadyFriends
            | Self::RequestPending
            | Self::ExamNotNeeded(_)
            | Self::ExamInProgress { .. }
            | Self::ExamExpired
            | Self::QuestionMismatch { .. }
            | Self::DuelSkillLocked { .. }
            | Self::DuelExists { .. }
            | Self::DuelWrongState(_)
            | Self::DuelExpired
            | Self::AlreadyReacted
            | Self::DailyDone
            | Self::DailyExpired
            | Self::NoMistakes
            | Self::SuggestionWrongState(_)
            | Self::LimitReached { .. }
            | Self::OwnClass
            | Self::AlreadyMember
            | Self::ClassArchived
            | Self::AssignmentExists
            | Self::AssignmentClosed
            | Self::LiveRoomOpen { .. }
            | Self::LiveNotJoinable { .. }
            | Self::AlreadyLoggedIn => StatusCode::CONFLICT,
            Self::RateLimited
            | Self::TooManyRequests(_)
            | Self::TooManyPending(_)
            | Self::ExamCooldown { .. }
            | Self::TooManyDuels { .. }
            | Self::LiveBusy => StatusCode::TOO_MANY_REQUESTS,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Every foreign key that references `users` (Postgres default names `<table>_<column>_fkey`;
/// a test parses the migrations and fails if one is missing or extra).
pub const USER_FK_CONSTRAINTS: &[&str] = &[
    "auth_sessions_user_id_fkey",
    "class_members_user_id_fkey",
    "classes_teacher_id_fkey",
    "content_opened_user_id_fkey",
    "content_update_seen_user_id_fkey",
    "daily_challenges_user_id_fkey",
    "duel_answers_user_id_fkey",
    "duel_plays_user_id_fkey",
    "duel_reactions_user_id_fkey",
    "duels_challenged_id_fkey",
    "duels_challenger_id_fkey",
    "friend_requests_from_user_id_fkey",
    "friend_requests_to_user_id_fkey",
    "friendships_user_a_fkey",
    "friendships_user_b_fkey",
    "lesson_views_user_id_fkey",
    "live_match_players_user_id_fkey",
    "mistake_fixes_user_id_fkey",
    "offline_packs_user_id_fkey",
    "offline_sessions_user_id_fkey",
    "practice_sessions_user_id_fkey",
    "skill_progress_user_id_fkey",
    "suggestions_reviewed_by_fkey",
    "suggestions_user_id_fkey",
    "user_badges_user_id_fkey",
    "user_cosmetics_user_id_fkey",
    "weekly_goals_user_id_fkey",
    "world_exams_user_id_fkey",
    "world_unlocks_user_id_fkey",
    "xp_events_user_id_fkey",
];

/// SQLSTATE `foreign_key_violation`.
const FK_VIOLATION: &str = "23503";

/// A write that references a user row that no longer exists: the account was deleted while
/// the request ran (after its session check). That is 401 `unauthorized`, not a server error
/// (cycle 16). Other foreign-key violations stay internal errors.
pub fn is_deleted_user_fk(code: Option<&str>, constraint: Option<&str>) -> bool {
    code == Some(FK_VIOLATION) && constraint.is_some_and(|c| USER_FK_CONSTRAINTS.contains(&c))
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        if let Some(db) = e.as_database_error() {
            if is_deleted_user_fk(db.code().as_deref(), db.constraint()) {
                return Self::Unauthorized;
            }
        }
        Self::Internal(e.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::Internal(e) = &self {
            tracing::error!(error = ?e, "internal error");
        }
        let mut body = json!({ "error": self.code(), "message": self.to_string() });
        match &self {
            Self::ExamInProgress {
                exam_id,
                world_key,
                expires_at,
            } => {
                body["exam_id"] = json!(exam_id);
                body["world_key"] = json!(world_key);
                body["expires_at"] = json!(expires_at);
            }
            Self::ExamCooldown { retry_at } => body["retry_at"] = json!(retry_at),
            Self::QuestionMismatch { current_index } => {
                body["current_index"] = json!(current_index)
            }
            Self::DuelSkillLocked { locked_for } => body["locked_for"] = json!(locked_for),
            Self::LiveRoomOpen { code } => body["code"] = json!(code),
            Self::LiveNotJoinable { reason } => body["reason"] = json!(reason),
            Self::DuelExists { duel_id } => body["duel_id"] = json!(duel_id),
            Self::TooManyDuels { limit_for } => body["limit_for"] = json!(limit_for),
            Self::LimitReached { limit, max } => {
                body["limit"] = json!(limit);
                body["max"] = json!(max);
            }
            _ => {}
        }
        (self.status(), Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;

/// JSON body extractor whose rejections are mapped to `validation_error` with a short, stable
/// message (see [`body_error_message`]); never serde internals.
pub struct ApiJson<T>(pub T);

pub const INVALID_BODY: &str = "Invalid request body";

/// `application/json` or any `application/*+json` (parameters such as charset allowed).
fn is_json_content_type(headers: &axum::http::HeaderMap) -> bool {
    let Some(ct) = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let mime = ct
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    mime == "application/json" || (mime.starts_with("application/") && mime.ends_with("+json"))
}

/// Short message for a body that failed to deserialize: names the field when known.
pub fn body_error_message(err: &serde_path_to_error::Error<serde_json::Error>) -> String {
    let inner = err.inner();
    if !inner.is_data() {
        return INVALID_BODY.to_string();
    }
    let path = err.path().to_string();
    let field = (path != ".").then_some(path);
    let text = inner.to_string();
    if let Some(rest) = text.strip_prefix("missing field `") {
        if let Some(name) = rest.split('`').next() {
            let full = match &field {
                Some(p) => format!("{p}.{name}"),
                None => name.to_string(),
            };
            return format!("{INVALID_BODY}: missing field \"{full}\"");
        }
    }
    match field {
        Some(p) => format!("{INVALID_BODY}: invalid field \"{p}\""),
        None => INVALID_BODY.to_string(),
    }
}

/// Deserialize a JSON body (used by [`ApiJson`]; separate for unit tests).
pub fn parse_json_body<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, AppError> {
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let value: T = serde_path_to_error::deserialize(&mut de)
        .map_err(|e| AppError::Validation(body_error_message(&e)))?;
    // Trailing garbage after the JSON value.
    de.end()
        .map_err(|_| AppError::Validation(INVALID_BODY.to_string()))?;
    Ok(value)
}

impl<S, T> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        if !is_json_content_type(req.headers()) {
            return Err(AppError::Validation(format!(
                "{INVALID_BODY}: expected Content-Type: application/json"
            )));
        }
        let bytes = match Bytes::from_request(req, state).await {
            Ok(b) => b,
            Err(rej) if rej.status() == StatusCode::PAYLOAD_TOO_LARGE => {
                return Err(AppError::PayloadTooLarge)
            }
            Err(_) => return Err(AppError::Validation(INVALID_BODY.to_string())),
        };
        parse_json_body(&bytes).map(ApiJson)
    }
}

/// Contract error code for a framework-generated error status.
fn code_for_status(status: StatusCode) -> &'static str {
    match status {
        StatusCode::UNAUTHORIZED => "unauthorized",
        StatusCode::FORBIDDEN => "forbidden",
        StatusCode::NOT_FOUND => "not_found",
        StatusCode::METHOD_NOT_ALLOWED => "method_not_allowed",
        StatusCode::PAYLOAD_TOO_LARGE => "payload_too_large",
        StatusCode::TOO_MANY_REQUESTS => "rate_limited",
        s if s.is_server_error() => "internal",
        _ => "validation_error",
    }
}

/// Middleware (`axum::middleware::map_response`): any error response that isn't already
/// contract JSON (e.g. axum's 405 or 413) is rewritten to `{"error","message"}`. Status and
/// other headers (such as `Allow`) are kept.
pub async fn json_errors(res: Response) -> Response {
    let status = res.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return res;
    }
    let is_json = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if is_json {
        return res;
    }
    let (mut parts, _) = res.into_parts();
    parts.headers.remove(header::CONTENT_TYPE);
    parts.headers.remove(header::CONTENT_LENGTH);
    let message = status
        .canonical_reason()
        .unwrap_or("error")
        .to_ascii_lowercase();
    let body = Json(json!({ "error": code_for_status(status), "message": message }));
    (parts, body).into_response()
}

/// Fallback for known routes called with the wrong method.
pub async fn method_not_allowed_fallback() -> AppError {
    AppError::MethodNotAllowed
}

/// Fallback for unknown routes.
pub async fn not_found_fallback() -> AppError {
    AppError::not_found("no such endpoint")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cycle 16: a write racing an account deletion (FK to the deleted user) is 401; any
    /// other foreign-key violation (or other DB error) stays 500.
    #[test]
    fn fk_violation_on_a_users_fk_is_unauthorized() {
        for c in [
            "practice_sessions_user_id_fkey",
            "lesson_views_user_id_fkey",
            "friend_requests_from_user_id_fkey",
            "duels_challenger_id_fkey",
        ] {
            assert!(is_deleted_user_fk(Some("23503"), Some(c)), "{c}");
        }
        assert!(!is_deleted_user_fk(
            Some("23503"),
            Some("session_questions_session_id_fkey")
        ));
        assert!(!is_deleted_user_fk(
            Some("23503"),
            Some("practice_sessions_skill_id_fkey")
        ));
        assert!(!is_deleted_user_fk(Some("23503"), None));
        assert!(!is_deleted_user_fk(
            Some("23505"),
            Some("practice_sessions_user_id_fkey")
        ));
        assert!(!is_deleted_user_fk(
            None,
            Some("practice_sessions_user_id_fkey")
        ));
        // Non-database errors are untouched.
        let e: AppError = sqlx::Error::PoolTimedOut.into();
        assert_eq!(e.status().as_u16(), 500);
        let e: AppError = sqlx::Error::RowNotFound.into();
        assert_eq!(e.status().as_u16(), 500);
    }
    use axum::body::to_bytes;

    async fn body_json(res: Response) -> serde_json::Value {
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn plain_error_responses_become_json() {
        let res = (StatusCode::PAYLOAD_TOO_LARGE, "length limit exceeded").into_response();
        let res = json_errors(res).await;
        assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let v = body_json(res).await;
        assert_eq!(v["error"], "payload_too_large");

        let res = json_errors(StatusCode::METHOD_NOT_ALLOWED.into_response()).await;
        assert_eq!(body_json(res).await["error"], "method_not_allowed");

        let res = json_errors(StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response()).await;
        assert_eq!(res.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(body_json(res).await["error"], "validation_error");
    }

    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Body {
        text: String,
        flag: Option<bool>,
        nested: Option<Nested>,
    }
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct Nested {
        n: i32,
    }

    fn msg(body: &str) -> String {
        match parse_json_body::<Body>(body.as_bytes()) {
            Err(AppError::Validation(m)) => m,
            other => panic!("expected validation error, got {other:?}"),
        }
    }

    #[test]
    fn body_errors_are_short_and_name_the_field() {
        assert!(parse_json_body::<Body>(br#"{"text":"hi"}"#).is_ok());
        assert_eq!(msg("not json"), "Invalid request body");
        assert_eq!(msg(r#"{"text":"#), "Invalid request body");
        assert_eq!(msg(r#"{"text":"a"} x"#), "Invalid request body");
        assert_eq!(msg(""), "Invalid request body");
        assert_eq!(msg("5"), "Invalid request body");
        assert_eq!(msg("\"x\""), "Invalid request body");
        assert_eq!(msg("{}"), r#"Invalid request body: missing field "text""#);
        assert_eq!(
            msg(r#"{"text":1}"#),
            r#"Invalid request body: invalid field "text""#
        );
        assert_eq!(
            msg(r#"{"text":"a","flag":"true"}"#),
            r#"Invalid request body: invalid field "flag""#
        );
        assert_eq!(
            msg(r#"{"text":"a","nested":{}}"#),
            r#"Invalid request body: missing field "nested.n""#
        );
        assert_eq!(
            msg(r#"{"text":"a","nested":{"n":"x"}}"#),
            r#"Invalid request body: invalid field "nested.n""#
        );
        // No serde internals leak.
        for b in ["{}", r#"{"text":1}"#, "nope", r#"{"text":"a","flag":2}"#] {
            let m = msg(b);
            assert!(!m.contains("line"), "{m}");
            assert!(!m.contains("expected"), "{m}");
        }
    }

    #[test]
    fn json_content_types() {
        let h = |v: &'static str| {
            let mut m = axum::http::HeaderMap::new();
            m.insert(
                header::CONTENT_TYPE,
                axum::http::HeaderValue::from_static(v),
            );
            m
        };
        assert!(is_json_content_type(&h("application/json")));
        assert!(is_json_content_type(&h("application/json; charset=utf-8")));
        assert!(is_json_content_type(&h("Application/JSON")));
        assert!(is_json_content_type(&h("application/merge-patch+json")));
        assert!(!is_json_content_type(&h("text/plain")));
        assert!(!is_json_content_type(&axum::http::HeaderMap::new()));
    }

    #[tokio::test]
    async fn exam_errors_carry_extra_fields() {
        let res = AppError::ExamCooldown {
            retry_at: "2026-12-07T10:00:00Z".into(),
        }
        .into_response();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        let v = body_json(res).await;
        assert_eq!(v["error"], "exam_cooldown");
        assert_eq!(v["retry_at"], "2026-12-07T10:00:00Z");
        assert!(v["message"]
            .as_str()
            .unwrap()
            .contains("2026-12-07T10:00:00Z"));
        let res = AppError::ExamInProgress {
            exam_id: "abc".into(),
            world_key: "geometry".into(),
            expires_at: "2026-12-06T10:30:00Z".into(),
        }
        .into_response();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        let v = body_json(res).await;
        // Cycle 12 leftover: the remaining time of the running exam can be shown.
        assert_eq!(v["expires_at"], "2026-12-06T10:30:00Z");
        assert_eq!(
            (
                v["error"].as_str(),
                v["exam_id"].as_str(),
                v["world_key"].as_str()
            ),
            (Some("exam_in_progress"), Some("abc"), Some("geometry"))
        );
        let v = body_json(AppError::ExamExpired.into_response()).await;
        assert_eq!(v["error"], "exam_expired");
        assert_eq!(v.as_object().unwrap().len(), 2);
        let res = AppError::QuestionMismatch {
            current_index: Some(4),
        }
        .into_response();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        let v = body_json(res).await;
        assert_eq!(
            (v["error"].as_str(), v["current_index"].as_i64()),
            (Some("question_mismatch"), Some(4))
        );
        let v = body_json(
            AppError::QuestionMismatch {
                current_index: None,
            }
            .into_response(),
        )
        .await;
        assert!(v["current_index"].is_null());
        let res = AppError::ExamNotNeeded("already unlocked".into()).into_response();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        assert_eq!(body_json(res).await["error"], "exam_not_needed");
    }

    #[tokio::test]
    async fn duel_errors_match_the_contract() {
        type Case = (
            AppError,
            StatusCode,
            &'static str,
            Option<(&'static str, &'static str)>,
        );
        let cases: Vec<Case> = vec![
            (
                AppError::NotFriends,
                StatusCode::FORBIDDEN,
                "not_friends",
                None,
            ),
            (
                AppError::DuelSkillLocked {
                    locked_for: "friend".into(),
                },
                StatusCode::CONFLICT,
                "duel_skill_locked",
                Some(("locked_for", "friend")),
            ),
            (
                AppError::DuelExists {
                    duel_id: "d1".into(),
                },
                StatusCode::CONFLICT,
                "duel_exists",
                Some(("duel_id", "d1")),
            ),
            (
                AppError::DuelWrongState("over".into()),
                StatusCode::CONFLICT,
                "duel_wrong_state",
                None,
            ),
            (
                AppError::DuelExpired,
                StatusCode::CONFLICT,
                "duel_expired",
                None,
            ),
            (
                AppError::AlreadyReacted,
                StatusCode::CONFLICT,
                "already_reacted",
                None,
            ),
            (
                AppError::TooManyDuels {
                    limit_for: "you".into(),
                },
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_duels",
                Some(("limit_for", "you")),
            ),
            (
                AppError::DailyDone,
                StatusCode::CONFLICT,
                "daily_done",
                None,
            ),
            (
                AppError::DailyExpired,
                StatusCode::CONFLICT,
                "daily_expired",
                None,
            ),
            (
                AppError::NoMistakes,
                StatusCode::CONFLICT,
                "no_mistakes",
                None,
            ),
            (
                AppError::InvalidAnswer("bad".into()),
                StatusCode::BAD_REQUEST,
                "invalid_answer",
                None,
            ),
        ];
        for (e, status, code, extra) in cases {
            let res = e.into_response();
            assert_eq!(res.status(), status, "{code}");
            let v = body_json(res).await;
            assert_eq!(v["error"], code);
            assert!(v["message"].is_string());
            match extra {
                Some((k, val)) => {
                    assert_eq!(v[k], val, "{code}");
                    assert_eq!(v.as_object().unwrap().len(), 3, "{code}");
                }
                None => assert_eq!(v.as_object().unwrap().len(), 2, "{code}"),
            }
        }
    }

    #[tokio::test]
    async fn json_and_success_responses_untouched() {
        let res = json_errors(AppError::forbidden("locked").into_response()).await;
        let v = body_json(res).await;
        assert_eq!(v["error"], "forbidden");
        assert_eq!(v["message"], "locked");

        let res = json_errors((StatusCode::OK, "hi").into_response()).await;
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&bytes[..], b"hi");
    }
}
