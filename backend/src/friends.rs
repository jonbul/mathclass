//! Friends: mutual friendships created by request + accept. Pure rules (request decision,
//! request-action permissions, list shapes and ordering) live here and are unit-tested; the
//! HTTP handlers in `routes/friends.rs` load the state inside a transaction and apply them.
//!
//! Never any free text between users: only usernames and numbers are exposed.

use crate::{avatar::Avatar, error::AppError, game};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;

/// Max pending outgoing requests per user.
pub const MAX_PENDING_OUTGOING: i64 = 20;
/// Max `POST /api/friends/requests` calls per user per hour.
pub const REQUESTS_PER_HOUR: usize = 30;
/// Max incoming requests listed by `GET /api/friends/requests`.
pub const MAX_INCOMING_LISTED: i64 = 200;

pub const TOO_MANY_PENDING: &str =
    "you already have 20 pending friend requests; cancel one to send a new one";
pub const TOO_MANY_CALLS: &str = "too many friend requests, try again later";

/// Error for the hourly call limiter: time-based, so plain 429 `rate_limited` (unlike the
/// pending limit, which is `too_many_pending`).
pub fn too_many_calls() -> AppError {
    AppError::TooManyRequests(TOO_MANY_CALLS.into())
}

/// `username` of `POST /api/friends/requests`: trimmed, then it must look like a username
/// (3–24 chars `[A-Za-z0-9_]`), else 400 `validation_error`.
pub fn normalize_username(raw: &str) -> Result<&str, AppError> {
    let u = raw.trim();
    crate::routes::validate_username(u)?;
    Ok(u)
}

/// The two ids of a friendship in storage order (`user_a < user_b`).
pub fn ordered_pair(x: i64, y: i64) -> (i64, i64) {
    if x < y {
        (x, y)
    } else {
        (y, x)
    }
}

/// What is already there between the caller and the target (loaded with both rows locked).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PairState {
    pub already_friends: bool,
    /// The caller already sent the target a request that is still pending.
    pub outgoing_pending: bool,
    /// Id of a pending request from the target to the caller.
    pub incoming_request: Option<i64>,
    /// The caller's pending outgoing requests (all targets).
    pub outgoing_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestDecision {
    /// Insert a new pending request.
    Create,
    /// The target already asked the caller: accept that request instead.
    AcceptIncoming(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    SelfTarget,
    AlreadyFriends,
    AlreadyPending,
    TooManyPending,
}

impl From<RequestError> for AppError {
    fn from(e: RequestError) -> Self {
        match e {
            RequestError::SelfTarget => AppError::CannotFriendSelf,
            RequestError::AlreadyFriends => AppError::AlreadyFriends,
            RequestError::AlreadyPending => AppError::RequestPending,
            RequestError::TooManyPending => AppError::TooManyPending(TOO_MANY_PENDING.into()),
        }
    }
}

/// Rules for a new request, in contract order: yourself → already friends → your own pending
/// request → their pending request (auto-accept, never limited) → pending limit → create.
pub fn decide_request(
    me_id: i64,
    target_id: i64,
    s: &PairState,
) -> Result<RequestDecision, RequestError> {
    if me_id == target_id {
        return Err(RequestError::SelfTarget);
    }
    if s.already_friends {
        return Err(RequestError::AlreadyFriends);
    }
    if s.outgoing_pending {
        return Err(RequestError::AlreadyPending);
    }
    if let Some(id) = s.incoming_request {
        return Ok(RequestDecision::AcceptIncoming(id));
    }
    if s.outgoing_count >= MAX_PENDING_OUTGOING {
        return Err(RequestError::TooManyPending);
    }
    Ok(RequestDecision::Create)
}

/// Actions on an existing request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestAction {
    Accept,
    Decline,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    NotFound,
    Forbidden,
}

impl From<ActionError> for AppError {
    fn from(e: ActionError) -> Self {
        match e {
            ActionError::NotFound => AppError::not_found("friend request not found"),
            ActionError::Forbidden => {
                AppError::forbidden("you can't do that with this friend request")
            }
        }
    }
}

/// Accept/decline: recipient only. Cancel: sender only. Outsiders → not found (the request's
/// existence isn't revealed); the wrong side → forbidden.
pub fn check_action(
    action: RequestAction,
    from_user_id: i64,
    to_user_id: i64,
    caller: i64,
) -> Result<(), ActionError> {
    let allowed = match action {
        RequestAction::Accept | RequestAction::Decline => to_user_id,
        RequestAction::Cancel => from_user_id,
    };
    if caller == allowed {
        Ok(())
    } else if caller == from_user_id || caller == to_user_id {
        Err(ActionError::Forbidden)
    } else {
        Err(ActionError::NotFound)
    }
}

/// Request id from the path: a positive integer, anything else is simply not found.
pub fn parse_request_id(raw: &str) -> Result<i64, ActionError> {
    raw.parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or(ActionError::NotFound)
}

fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

// ------------------------------------------------------------------ shapes

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct IncomingRow {
    pub id: i64,
    pub username: String,
    pub xp: i64,
    pub created_at: DateTime<Utc>,
    /// The sender (cycle 40: their avatar, loaded in the same query).
    pub user_id: i64,
    pub avatar: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IncomingOut {
    pub id: i64,
    pub username: String,
    pub level: i64,
    pub created_at: String,
    pub avatar: Avatar,
}

impl IncomingRow {
    pub fn to_out(&self) -> IncomingOut {
        IncomingOut {
            id: self.id,
            username: self.username.clone(),
            level: game::level_for_xp(self.xp),
            created_at: rfc3339(self.created_at),
            avatar: Avatar::resolve(self.user_id, self.avatar.as_ref()),
        }
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OutgoingRow {
    pub id: i64,
    pub username: String,
    pub created_at: DateTime<Utc>,
    /// The recipient (cycle 40: their avatar).
    pub user_id: i64,
    pub avatar: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutgoingOut {
    pub id: i64,
    pub username: String,
    pub created_at: String,
    pub avatar: Avatar,
}

impl OutgoingRow {
    pub fn to_out(&self) -> OutgoingOut {
        OutgoingOut {
            id: self.id,
            username: self.username.clone(),
            created_at: rfc3339(self.created_at),
            avatar: Avatar::resolve(self.user_id, self.avatar.as_ref()),
        }
    }
}

/// A friend with stats, as loaded by [`FRIENDS_SQL`].
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FriendRow {
    pub username: String,
    pub xp: i64,
    pub weekly_xp: i64,
    pub streak_days: i32,
    pub last_active_date: Option<NaiveDate>,
    /// Shields held (cycle 36): keep the shown streak alive; the count itself is not shown.
    pub streak_shields: i32,
    pub stars_total: i64,
    pub badges_count: i64,
    pub since: DateTime<Utc>,
    /// Cycle 40: the friend's avatar (same query).
    pub user_id: i64,
    pub avatar: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FriendOut {
    pub username: String,
    pub level: i64,
    pub xp: i64,
    pub weekly_xp: i64,
    pub streak_days: i32,
    pub stars_total: i64,
    pub badges_count: i64,
    pub last_active_date: Option<String>,
    pub since: String,
    pub avatar: Avatar,
}

impl FriendRow {
    /// API shape; `today` (UTC) decides whether the stored streak is still alive.
    pub fn to_out(&self, today: NaiveDate) -> FriendOut {
        FriendOut {
            username: self.username.clone(),
            level: game::level_for_xp(self.xp),
            xp: self.xp,
            weekly_xp: self.weekly_xp,
            streak_days: game::shielded_effective_streak(
                self.last_active_date,
                self.streak_days,
                self.streak_shields,
                today,
            ),
            stars_total: self.stars_total,
            badges_count: self.badges_count,
            last_active_date: self
                .last_active_date
                .map(|d| d.format("%Y-%m-%d").to_string()),
            since: rfc3339(self.since),
            avatar: Avatar::resolve(self.user_id, self.avatar.as_ref()),
        }
    }
}

/// Friends list order: weekly XP desc, then username (case-insensitive, then exact).
pub fn sort_friends(list: &mut [FriendOut]) {
    list.sort_by(|a, b| {
        b.weekly_xp
            .cmp(&a.weekly_xp)
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
            .then_with(|| a.username.cmp(&b.username))
    });
}

// ------------------------------------------------------------------ SQL

/// Target lookup (case-insensitive, matches the unique `lower(username)` index).
pub const FIND_USER_SQL: &str = "SELECT id, username FROM users WHERE lower(username) = lower($1)";

/// Like [`FIND_USER_SQL`] plus the stored avatar (cycle 40: the new request's `avatar`).
pub const FIND_TARGET_SQL: &str =
    "SELECT id, username, avatar FROM users WHERE lower(username) = lower($1)";

/// Locks both user rows in id order: serializes every request/accept between the pair (crossed
/// requests) and the caller's pending-limit check.
pub const LOCK_PAIR_SQL: &str = "SELECT id FROM users WHERE id IN ($1, $2) ORDER BY id FOR UPDATE";

/// After [`LOCK_PAIR_SQL`]: the caller's own row missing (account deleted while the request
/// ran) → 401 `unauthorized` (cycle 16), not a foreign-key failure (500) later on.
pub fn check_caller_locked(locked: &[i64], caller: i64) -> crate::error::AppResult<()> {
    if locked.contains(&caller) {
        Ok(())
    } else {
        Err(crate::error::AppError::Unauthorized)
    }
}

/// `PairState` for caller $1 and target $2 (`incoming_request` = their request to me).
pub const PAIR_STATE_SQL: &str = "SELECT
       EXISTS (SELECT 1 FROM friendships
               WHERE user_a = LEAST($1::BIGINT, $2::BIGINT)
                 AND user_b = GREATEST($1::BIGINT, $2::BIGINT)) AS already_friends,
       EXISTS (SELECT 1 FROM friend_requests
               WHERE from_user_id = $1 AND to_user_id = $2) AS outgoing_pending,
       (SELECT id FROM friend_requests
        WHERE from_user_id = $2 AND to_user_id = $1) AS incoming_request,
       (SELECT COUNT(*) FROM friend_requests WHERE from_user_id = $1) AS outgoing_count";

pub const INSERT_REQUEST_SQL: &str = "INSERT INTO friend_requests (from_user_id, to_user_id)
     VALUES ($1, $2) RETURNING id, created_at";

/// A request with its two sides (locked for the action).
pub const GET_REQUEST_SQL: &str =
    "SELECT from_user_id, to_user_id FROM friend_requests WHERE id = $1 FOR UPDATE";

pub const DELETE_REQUEST_SQL: &str = "DELETE FROM friend_requests WHERE id = $1";

/// Friendship insert ($1 < $2); idempotent.
pub const INSERT_FRIENDSHIP_SQL: &str = "INSERT INTO friendships (user_a, user_b) VALUES ($1, $2)
     ON CONFLICT (user_a, user_b) DO NOTHING";

/// Removes the friendship between $1 and the user named $2 (case-insensitive); returns a row
/// only when there was one.
pub const DELETE_FRIENDSHIP_SQL: &str = "DELETE FROM friendships f USING users u
     WHERE lower(u.username) = lower($2) AND u.id <> $1
       AND f.user_a = LEAST($1::BIGINT, u.id) AND f.user_b = GREATEST($1::BIGINT, u.id)
     RETURNING f.user_a";

pub const INCOMING_COUNT_SQL: &str = "SELECT COUNT(*) FROM friend_requests WHERE to_user_id = $1";

pub const INCOMING_SQL: &str = "SELECT r.id, u.username, u.xp, r.created_at, u.id AS user_id,
            u.avatar
     FROM friend_requests r JOIN users u ON u.id = r.from_user_id
     WHERE r.to_user_id = $1
     ORDER BY r.created_at DESC, r.id DESC
     LIMIT $2";

pub const OUTGOING_SQL: &str = "SELECT r.id, u.username, r.created_at, u.id AS user_id, u.avatar
     FROM friend_requests r JOIN users u ON u.id = r.to_user_id
     WHERE r.from_user_id = $1
     ORDER BY r.created_at DESC, r.id DESC";

/// Friends of $1 with their stats; `weekly_xp` = XP events in [$2, $3). Optional $4 restricts
/// to one friend (NULL = all).
pub const FRIENDS_SQL: &str = "SELECT u.username, u.xp, u.streak_days, u.last_active_date,
            u.streak_shields, f.created_at AS since, u.id AS user_id, u.avatar,
            COALESCE((SELECT SUM(e.amount) FROM xp_events e
                      WHERE e.user_id = u.id AND e.created_at >= $2 AND e.created_at < $3),
                     0)::BIGINT AS weekly_xp,
            COALESCE((SELECT SUM(p.stars) FROM skill_progress p WHERE p.user_id = u.id),
                     0)::BIGINT AS stars_total,
            (SELECT COUNT(*) FROM user_badges b WHERE b.user_id = u.id) AS badges_count
     FROM friendships f
     JOIN users u ON u.id = CASE WHEN f.user_a = $1 THEN f.user_b ELSE f.user_a END
     WHERE (f.user_a = $1 OR f.user_b = $1) AND ($4::BIGINT IS NULL OR u.id = $4)";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_lookup_of_existing_bad_name_still_valid() {
        // Lookups must not apply the new-username filter (existing users keep working).
        assert_eq!(normalize_username(" fuck_you ").unwrap(), "fuck_you");
        assert_eq!(normalize_username("puta_99").unwrap(), "puta_99");
    }

    fn state() -> PairState {
        PairState::default()
    }

    #[test]
    fn new_request_is_created() {
        assert_eq!(decide_request(1, 2, &state()), Ok(RequestDecision::Create));
        let s = PairState {
            outgoing_count: MAX_PENDING_OUTGOING - 1,
            ..state()
        };
        assert_eq!(decide_request(1, 2, &s), Ok(RequestDecision::Create));
    }

    #[test]
    fn cannot_add_yourself() {
        assert_eq!(
            decide_request(7, 7, &state()),
            Err(RequestError::SelfTarget)
        );
        // Self wins over everything else.
        let s = PairState {
            already_friends: true,
            outgoing_count: 99,
            ..state()
        };
        assert_eq!(decide_request(7, 7, &s), Err(RequestError::SelfTarget));
    }

    #[test]
    fn already_friends_is_rejected() {
        let s = PairState {
            already_friends: true,
            incoming_request: Some(3),
            ..state()
        };
        assert_eq!(decide_request(1, 2, &s), Err(RequestError::AlreadyFriends));
    }

    #[test]
    fn duplicate_outgoing_is_rejected() {
        let s = PairState {
            outgoing_pending: true,
            outgoing_count: 1,
            ..state()
        };
        assert_eq!(decide_request(1, 2, &s), Err(RequestError::AlreadyPending));
        // Reported as pending even at the limit (the duplicate is the real reason).
        let s = PairState {
            outgoing_pending: true,
            outgoing_count: MAX_PENDING_OUTGOING,
            ..state()
        };
        assert_eq!(decide_request(1, 2, &s), Err(RequestError::AlreadyPending));
    }

    #[test]
    fn crossed_request_is_auto_accepted_even_at_the_limit() {
        let s = PairState {
            incoming_request: Some(42),
            ..state()
        };
        assert_eq!(
            decide_request(1, 2, &s),
            Ok(RequestDecision::AcceptIncoming(42))
        );
        let s = PairState {
            incoming_request: Some(42),
            outgoing_count: MAX_PENDING_OUTGOING,
            ..state()
        };
        assert_eq!(
            decide_request(1, 2, &s),
            Ok(RequestDecision::AcceptIncoming(42))
        );
    }

    #[test]
    fn pending_limit() {
        for n in [MAX_PENDING_OUTGOING, MAX_PENDING_OUTGOING + 5] {
            let s = PairState {
                outgoing_count: n,
                ..state()
            };
            assert_eq!(decide_request(1, 2, &s), Err(RequestError::TooManyPending));
        }
        assert_eq!(MAX_PENDING_OUTGOING, 20);
    }

    #[test]
    fn request_errors_map_to_contract_codes() {
        let cases = [
            (RequestError::SelfTarget, 400, "cannot_friend_self"),
            (RequestError::AlreadyFriends, 409, "already_friends"),
            (RequestError::AlreadyPending, 409, "request_pending"),
            (RequestError::TooManyPending, 429, "too_many_pending"),
        ];
        for (e, status, code) in cases {
            let a: AppError = e.into();
            assert_eq!(a.status().as_u16(), status, "{e:?}");
            assert_eq!(a.code(), code, "{e:?}");
        }
        let a: AppError = RequestError::TooManyPending.into();
        assert_eq!(a.to_string(), TOO_MANY_PENDING);
        assert!(TOO_MANY_PENDING.contains("cancel"));
        // The hourly limiter stays `rate_limited` (both are 429).
        let rl = too_many_calls();
        assert_eq!(rl.status().as_u16(), 429);
        assert_eq!(rl.code(), "rate_limited");
        assert_eq!(rl.to_string(), TOO_MANY_CALLS);
    }

    #[test]
    fn hourly_rate_limit() {
        use crate::auth::RateLimiter;
        use std::time::Duration;
        assert_eq!(REQUESTS_PER_HOUR, 30);
        let rl = RateLimiter::new(REQUESTS_PER_HOUR, Duration::from_secs(3600));
        for _ in 0..REQUESTS_PER_HOUR {
            assert!(rl.check("friend-request|1"));
        }
        assert!(!rl.check("friend-request|1"));
        // Per user.
        assert!(rl.check("friend-request|2"));
    }

    #[test]
    fn accept_and_decline_are_for_the_recipient_only() {
        // Request from 1 to 2.
        for action in [RequestAction::Accept, RequestAction::Decline] {
            assert_eq!(check_action(action, 1, 2, 2), Ok(()), "{action:?}");
            assert_eq!(
                check_action(action, 1, 2, 1),
                Err(ActionError::Forbidden),
                "{action:?}"
            );
            assert_eq!(
                check_action(action, 1, 2, 3),
                Err(ActionError::NotFound),
                "{action:?}"
            );
        }
    }

    #[test]
    fn cancel_is_for_the_sender_only() {
        assert_eq!(check_action(RequestAction::Cancel, 1, 2, 1), Ok(()));
        assert_eq!(
            check_action(RequestAction::Cancel, 1, 2, 2),
            Err(ActionError::Forbidden)
        );
        assert_eq!(
            check_action(RequestAction::Cancel, 1, 2, 9),
            Err(ActionError::NotFound)
        );
    }

    #[test]
    fn action_errors_map_to_contract_codes() {
        let a: AppError = ActionError::NotFound.into();
        assert_eq!((a.status().as_u16(), a.code()), (404, "not_found"));
        let a: AppError = ActionError::Forbidden.into();
        assert_eq!((a.status().as_u16(), a.code()), (403, "forbidden"));
    }

    #[test]
    fn request_ids() {
        assert_eq!(parse_request_id("12"), Ok(12));
        for bad in ["", "abc", "0", "-3", " 1", "1.5", "99999999999999999999"] {
            assert_eq!(parse_request_id(bad), Err(ActionError::NotFound), "{bad:?}");
        }
    }

    #[test]
    fn usernames_are_trimmed_and_validated() {
        assert_eq!(normalize_username("  Bob_1 ").unwrap(), "Bob_1");
        for bad in ["", "   ", "ab", "bad name", "a-b-c", &"x".repeat(25)] {
            let e = normalize_username(bad).unwrap_err();
            assert_eq!(e.code(), "validation_error", "{bad:?}");
        }
    }

    #[test]
    fn friendships_are_stored_once_per_pair() {
        assert_eq!(ordered_pair(5, 2), (2, 5));
        assert_eq!(ordered_pair(2, 5), (2, 5));
        // Removal works from either side: the SQL uses LEAST/GREATEST of both ids.
        assert!(DELETE_FRIENDSHIP_SQL.contains("LEAST($1::BIGINT, u.id)"));
        assert!(DELETE_FRIENDSHIP_SQL.contains("GREATEST($1::BIGINT, u.id)"));
        assert!(DELETE_FRIENDSHIP_SQL.contains("lower(u.username) = lower($2)"));
        // The friends list looks at both columns.
        assert!(FRIENDS_SQL.contains("f.user_a = $1 OR f.user_b = $1"));
        // Both user rows are locked in a fixed order (no deadlock between crossed requests).
        assert!(LOCK_PAIR_SQL.contains("ORDER BY id FOR UPDATE"));
        // Cycle 16: the caller's own row gone (account deleted meanwhile) → 401.
        assert!(check_caller_locked(&[3, 7], 7).is_ok());
        let e = check_caller_locked(&[3], 7).unwrap_err();
        assert_eq!(e.status().as_u16(), 401);
        assert!(check_caller_locked(&[], 7).is_err());
    }

    #[test]
    fn incoming_count_query_counts_received_requests() {
        assert!(INCOMING_COUNT_SQL.contains("COUNT(*)"));
        assert!(INCOMING_COUNT_SQL.contains("to_user_id = $1"));
        assert!(!INCOMING_COUNT_SQL.contains("from_user_id"));
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn row(name: &str, weekly: i64) -> FriendRow {
        FriendRow {
            username: name.into(),
            xp: 900,
            weekly_xp: weekly,
            streak_days: 4,
            last_active_date: Some(day("2026-12-05")),
            streak_shields: 0,
            stars_total: 17,
            badges_count: 5,
            since: DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            user_id: 77,
            avatar: None,
        }
    }

    #[test]
    fn friend_stats_shape() {
        let out = row("Bob", 80).to_out(day("2026-12-06"));
        assert_eq!(
            serde_json::to_value(&out).unwrap(),
            serde_json::json!({
                "username": "Bob", "level": 4, "xp": 900, "weekly_xp": 80, "streak_days": 4,
                "stars_total": 17, "badges_count": 5, "last_active_date": "2026-12-05",
                "since": "2026-12-01T10:00:00Z", "avatar": Avatar::default_for(77).to_json()
            })
        );
    }

    #[test]
    fn friend_streak_is_the_current_one() {
        // Last active two days ago: the streak is broken.
        assert_eq!(row("a", 0).to_out(day("2026-12-07")).streak_days, 0);
        // Cycle 36: one shield bridges that one missed day; two missed days need two.
        let mut r = row("a", 0);
        r.streak_shields = 1;
        assert_eq!(r.to_out(day("2026-12-07")).streak_days, 4);
        assert_eq!(r.to_out(day("2026-12-08")).streak_days, 0);
        r.streak_shields = 2;
        assert_eq!(r.to_out(day("2026-12-08")).streak_days, 4);
        // Never active: null date, zero streak.
        let mut r = row("a", 0);
        r.last_active_date = None;
        r.streak_days = 0;
        let out = r.to_out(day("2026-12-07"));
        assert_eq!(out.last_active_date, None);
        assert_eq!(out.streak_days, 0);
        assert_eq!(
            serde_json::to_value(&out).unwrap()["last_active_date"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn friends_sorted_by_weekly_xp_then_username() {
        let today = day("2026-12-06");
        let mut list: Vec<FriendOut> = [("zoe", 10), ("Bea", 50), ("ana", 50), ("carl", 0)]
            .iter()
            .map(|(n, w)| row(n, *w).to_out(today))
            .collect();
        sort_friends(&mut list);
        let got: Vec<&str> = list.iter().map(|f| f.username.as_str()).collect();
        assert_eq!(got, ["ana", "Bea", "zoe", "carl"]);
    }

    #[test]
    fn request_shapes() {
        let t = DateTime::parse_from_rfc3339("2026-12-06T09:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let inc = IncomingRow {
            id: 12,
            username: "bob".into(),
            xp: 450,
            created_at: t,
            user_id: 5,
            avatar: Some(serde_json::json!({"face": "tone_2", "hair": "bun",
                "hair_color": "blue", "eyes": "happy", "mouth": "open", "accessory": "crown",
                "background": "planet_numbers", "frame": "gold"})),
        };
        assert_eq!(
            serde_json::to_value(inc.to_out()).unwrap(),
            serde_json::json!({"id": 12, "username": "bob", "level": 3,
                               "created_at": "2026-12-06T09:30:00Z",
                               "avatar": {"face": "tone_2", "hair": "bun",
                "hair_color": "blue", "eyes": "happy", "mouth": "open", "accessory": "crown",
                "background": "planet_numbers", "frame": "gold"}})
        );
        let out = OutgoingRow {
            id: 13,
            username: "cid".into(),
            created_at: t,
            user_id: 6,
            avatar: None,
        };
        assert_eq!(
            serde_json::to_value(out.to_out()).unwrap(),
            serde_json::json!({"id": 13, "username": "cid", "created_at": "2026-12-06T09:30:00Z",
                               "avatar": Avatar::default_for(6).to_json()})
        );
    }
}
