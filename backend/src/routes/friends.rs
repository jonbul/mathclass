//! `/api/friends…` handlers. Rules live in `crate::friends`; every write locks both user rows
//! (id order) first, so crossed requests and concurrent accepts serialize without deadlocks.

use crate::{
    auth::CurrentUser,
    error::{ApiJson, AppError, AppResult},
    friends::{
        self as fr, FriendOut, FriendRow, IncomingOut, IncomingRow, OutgoingOut, OutgoingRow,
    },
    leaderboard,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

#[derive(Deserialize)]
pub struct CreateReq {
    username: String,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum CreateOut {
    Pending { request: OutgoingOut },
    Accepted { friend: FriendOut },
}

#[derive(Serialize)]
pub struct FriendEnvelope {
    friend: FriendOut,
}

#[derive(Serialize)]
pub struct RequestsOut {
    incoming: Vec<IncomingOut>,
    outgoing: Vec<OutgoingOut>,
}

/// Locks both user rows (id order). The caller's row gone (account deleted meanwhile) → 401.
async fn lock_pair(conn: &mut PgConnection, a: i64, b: i64, caller: i64) -> AppResult<()> {
    let ids: Vec<i64> = sqlx::query_scalar(fr::LOCK_PAIR_SQL)
        .bind(a)
        .bind(b)
        .fetch_all(conn)
        .await?;
    fr::check_caller_locked(&ids, caller)
}

/// One friend of `me` with stats (inside the caller's transaction).
async fn load_friend(conn: &mut PgConnection, me: i64, friend: i64) -> AppResult<FriendOut> {
    let (start, end) = leaderboard::week_bounds(Utc::now());
    let row: FriendRow = sqlx::query_as(fr::FRIENDS_SQL)
        .bind(me)
        .bind(start)
        .bind(end)
        .bind(Some(friend))
        .fetch_one(conn)
        .await?;
    Ok(row.to_out(Utc::now().date_naive()))
}

/// Turns a pending request into a friendship (both rows already locked).
async fn accept(conn: &mut PgConnection, request_id: i64, from: i64, to: i64) -> AppResult<()> {
    sqlx::query(fr::DELETE_REQUEST_SQL)
        .bind(request_id)
        .execute(&mut *conn)
        .await?;
    let (a, b) = fr::ordered_pair(from, to);
    sqlx::query(fr::INSERT_FRIENDSHIP_SQL)
        .bind(a)
        .bind(b)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn create_request(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<CreateReq>,
) -> AppResult<Response> {
    if !st
        .friend_request_limiter
        .check(&format!("friend-request|{}", user.id))
    {
        return Err(fr::too_many_calls());
    }
    let username = fr::normalize_username(&req.username)?;
    let (target_id, target_name, target_avatar): (i64, String, Option<serde_json::Value>) =
        sqlx::query_as(fr::FIND_TARGET_SQL)
            .bind(username)
            .fetch_optional(&st.pool)
            .await?
            .ok_or_else(|| AppError::not_found("user not found"))?;
    if target_id == user.id {
        return Err(fr::RequestError::SelfTarget.into());
    }

    let mut tx = st.pool.begin().await?;
    lock_pair(&mut tx, user.id, target_id, user.id).await?;
    let (already_friends, outgoing_pending, incoming_request, outgoing_count): (
        bool,
        bool,
        Option<i64>,
        i64,
    ) = sqlx::query_as(fr::PAIR_STATE_SQL)
        .bind(user.id)
        .bind(target_id)
        .fetch_one(&mut *tx)
        .await?;
    let state = fr::PairState {
        already_friends,
        outgoing_pending,
        incoming_request,
        outgoing_count,
    };
    match fr::decide_request(user.id, target_id, &state)? {
        fr::RequestDecision::Create => {
            let (id, created_at): (i64, DateTime<Utc>) = sqlx::query_as(fr::INSERT_REQUEST_SQL)
                .bind(user.id)
                .bind(target_id)
                .fetch_one(&mut *tx)
                .await?;
            tx.commit().await?;
            let request = OutgoingRow {
                id,
                username: target_name,
                created_at,
                user_id: target_id,
                avatar: target_avatar,
            }
            .to_out();
            Ok((StatusCode::CREATED, Json(CreateOut::Pending { request })).into_response())
        }
        fr::RequestDecision::AcceptIncoming(request_id) => {
            accept(&mut tx, request_id, target_id, user.id).await?;
            let friend = load_friend(&mut tx, user.id, target_id).await?;
            tx.commit().await?;
            Ok((StatusCode::OK, Json(CreateOut::Accepted { friend })).into_response())
        }
    }
}

pub async fn list_requests(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<RequestsOut>> {
    let incoming: Vec<IncomingRow> = sqlx::query_as(fr::INCOMING_SQL)
        .bind(user.id)
        .bind(fr::MAX_INCOMING_LISTED)
        .fetch_all(&st.pool)
        .await?;
    let outgoing: Vec<OutgoingRow> = sqlx::query_as(fr::OUTGOING_SQL)
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(RequestsOut {
        incoming: incoming.iter().map(IncomingRow::to_out).collect(),
        outgoing: outgoing.iter().map(OutgoingRow::to_out).collect(),
    }))
}

/// Opens a transaction holding the request (and both users) locked after checking that the
/// caller may perform `action`. Returns the transaction and `(from, to)`.
async fn locked_request(
    st: &AppState,
    raw_id: &str,
    caller: i64,
    action: fr::RequestAction,
) -> AppResult<(sqlx::Transaction<'static, sqlx::Postgres>, i64, i64, i64)> {
    let id = fr::parse_request_id(raw_id)?;
    let mut tx = st.pool.begin().await?;
    // Users first (same order as request creation), then the request row.
    let parties: Option<(i64, i64)> =
        sqlx::query_as("SELECT from_user_id, to_user_id FROM friend_requests WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let (from, to) = parties.ok_or(fr::ActionError::NotFound)?;
    fr::check_action(action, from, to, caller)?;
    lock_pair(&mut tx, from, to, caller).await?;
    let locked: Option<(i64, i64)> = sqlx::query_as(fr::GET_REQUEST_SQL)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    // Answered or cancelled meanwhile → gone.
    if locked != Some((from, to)) {
        return Err(fr::ActionError::NotFound.into());
    }
    Ok((tx, id, from, to))
}

pub async fn accept_request(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<FriendEnvelope>> {
    let (mut tx, id, from, to) =
        locked_request(&st, &raw, user.id, fr::RequestAction::Accept).await?;
    accept(&mut tx, id, from, to).await?;
    let friend = load_friend(&mut tx, user.id, from).await?;
    tx.commit().await?;
    Ok(Json(FriendEnvelope { friend }))
}

async fn delete_request(
    st: &AppState,
    raw: &str,
    caller: i64,
    action: fr::RequestAction,
) -> AppResult<StatusCode> {
    let (mut tx, id, _, _) = locked_request(st, raw, caller, action).await?;
    sqlx::query(fr::DELETE_REQUEST_SQL)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn decline_request(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<StatusCode> {
    delete_request(&st, &raw, user.id, fr::RequestAction::Decline).await
}

pub async fn cancel_request(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<StatusCode> {
    delete_request(&st, &raw, user.id, fr::RequestAction::Cancel).await
}

pub async fn list_friends(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<Vec<FriendOut>>> {
    let (start, end) = leaderboard::week_bounds(Utc::now());
    let rows: Vec<FriendRow> = sqlx::query_as(fr::FRIENDS_SQL)
        .bind(user.id)
        .bind(start)
        .bind(end)
        .bind(None::<i64>)
        .fetch_all(&st.pool)
        .await?;
    let today = Utc::now().date_naive();
    let mut list: Vec<FriendOut> = rows.iter().map(|r| r.to_out(today)).collect();
    fr::sort_friends(&mut list);
    Ok(Json(list))
}

/// Removes the friendship and, in the same transaction (both users locked, like duel
/// creation), cancels every open duel between the two (cycle 12).
pub async fn remove_friend(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(username): Path<String>,
) -> AppResult<StatusCode> {
    let not_found = || AppError::not_found("friend not found");
    let other: Option<(i64, String)> = sqlx::query_as(fr::FIND_USER_SQL)
        .bind(username.trim())
        .fetch_optional(&st.pool)
        .await?;
    let (other_id, _) = other.ok_or_else(not_found)?;
    if other_id == user.id {
        return Err(not_found());
    }
    let mut tx = st.pool.begin().await?;
    lock_pair(&mut tx, user.id, other_id, user.id).await?;
    let removed: Option<i64> = sqlx::query_scalar(fr::DELETE_FRIENDSHIP_SQL)
        .bind(user.id)
        .bind(username.trim())
        .fetch_optional(&mut *tx)
        .await?;
    removed.ok_or_else(not_found)?;
    sqlx::query(crate::duel::UNFRIEND_CANCEL_SQL)
        .bind(user.id)
        .bind(other_id)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_response_shapes() {
        let pending = CreateOut::Pending {
            request: OutgoingOut {
                id: 3,
                username: "bob".into(),
                created_at: "2026-12-06T10:00:00Z".into(),
                avatar: crate::avatar::Avatar::default_for(9),
            },
        };
        assert_eq!(
            serde_json::to_value(pending).unwrap(),
            serde_json::json!({"status": "pending",
                "request": {"id": 3, "username": "bob", "created_at": "2026-12-06T10:00:00Z",
                            "avatar": crate::avatar::Avatar::default_for(9).to_json()}})
        );
        let accepted = CreateOut::Accepted {
            friend: FriendOut {
                username: "bob".into(),
                level: 1,
                xp: 0,
                weekly_xp: 0,
                streak_days: 0,
                stars_total: 0,
                badges_count: 0,
                last_active_date: None,
                since: "2026-12-06T10:00:00Z".into(),
                avatar: crate::avatar::Avatar::default_for(9),
            },
        };
        let v = serde_json::to_value(accepted).unwrap();
        assert_eq!(v["status"], "accepted");
        assert_eq!(v["friend"]["username"], "bob");
        assert!(v.get("request").is_none());
    }

    #[test]
    fn create_body_needs_a_username_string() {
        assert!(serde_json::from_str::<CreateReq>(r#"{"username": "bob"}"#).is_ok());
        for bad in [r#"{}"#, r#"{"username": 5}"#, r#"{"username": null}"#] {
            assert!(serde_json::from_str::<CreateReq>(bad).is_err(), "{bad}");
        }
    }
}
