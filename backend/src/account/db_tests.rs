//! Age, parents' permission and inactive accounts (cycle 57), against a real Postgres. Skipped
//! without `TEST_DATABASE_URL`, like the other database tests.

use super::*;
use crate::{config::Config, routes::router, state::AppState, weekly::db_tests::test_pool};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

macro_rules! pool_or_skip {
    () => {
        match test_pool().await {
            Some(p) => p,
            None => return,
        }
    };
}

fn app(pool: &PgPool) -> Router {
    router(AppState::new(
        pool.clone(),
        Config {
            database_url: String::new(),
            bind_addr: "127.0.0.1:0".into(),
            app_version: "test".into(),
            cookie_secure: false,
            admin: None,
            claude_state_dir: "/nonexistent".into(),
            rate_limits: crate::config::RateLimits::DEFAULT,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        },
    ))
}

/// One call; the answer and its session cookie, if it sets one.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Value,
) -> (StatusCode, Value, String) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .header(
            "x-real-ip",
            format!("10.57.{}.{}", rand::random::<u8>(), rand::random::<u8>()),
        )
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|c| c.to_str().unwrap().split(';').next().unwrap().to_string())
        .unwrap_or_default();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    )
}

fn signup(age: Option<Value>) -> (String, Value) {
    let name = format!("g_{}", &Uuid::new_v4().simple().to_string()[..16]);
    let mut v =
        json!({"email": format!("{name}@example.com"), "username": name, "password": "secret123"});
    if let Some(a) = age {
        v["age"] = a;
    }
    (name, v)
}

#[tokio::test]
async fn sign_up_asks_for_the_age() {
    let pool = pool_or_skip!();
    let app = app(&pool);
    const REG: &str = "/api/auth/register";

    // 14 or older: nothing else to ask, and hidden from the leaderboards.
    let (_, body) = signup(Some(json!({"group": "14plus"})));
    let (st, v, cookie) = call(&app, "POST", REG, "", body).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["user"]["needs_age"], false);
    assert_eq!(v["user"]["show_on_leaderboard"], false);
    let (_, data, _) = call(&app, "GET", "/api/me/export", &cookie, json!(null)).await;
    assert_eq!(data["profile"]["age_group"], "14plus", "{data}");
    assert!(data["profile"]["age_confirmed_at"].is_string());
    assert!(data["profile"]["parent_consent_at"].is_null());

    // Under 14: only with a parent's permission; without it nothing is stored.
    let (name, mut body) = signup(Some(json!({"group": "under14"})));
    let (st, v, _) = call(&app, "POST", REG, "", body.clone()).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(v["message"], crate::age::PARENT_CONSENT_REQUIRED);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = $1")
        .bind(&name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    body["age"]["parent_consent"] = json!(true);
    let (st, v, cookie) = call(&app, "POST", REG, "", body).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let (_, data, _) = call(&app, "GET", "/api/me/export", &cookie, json!(null)).await;
    assert!(data["profile"]["parent_consent_at"].is_string(), "{data}");
}

#[tokio::test]
async fn players_from_before_are_asked_once() {
    let pool = pool_or_skip!();
    let app = app(&pool);
    let (_, body) = signup(None);
    let (st, v, cookie) = call(&app, "POST", "/api/auth/register", "", body).await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(v["user"]["needs_age"], true);

    let (st, _, _) = call(
        &app,
        "PATCH",
        "/api/me",
        &cookie,
        json!({"age": {"group": "under14"}}),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let answer =
        json!({"age": {"group": "under14", "parent_consent": true}, "show_on_leaderboard": true});
    let (st, v, _) = call(&app, "PATCH", "/api/me", &cookie, answer).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["user"]["needs_age"], false);
    assert_eq!(v["user"]["show_on_leaderboard"], true);

    // Other settings leave the answer alone.
    let (_, v, _) = call(&app, "PATCH", "/api/me", &cookie, json!({"theme": "dark"})).await;
    assert_eq!(v["user"]["needs_age"], false);
    let (_, data, _) = call(&app, "GET", "/api/me/export", &cookie, json!(null)).await;
    assert_eq!(data["profile"]["age_group"], "under14");
    assert!(data["profile"]["parent_consent_at"].is_string());
}

#[tokio::test]
async fn only_accounts_unused_for_two_years_are_deleted() {
    let pool = pool_or_skip!();
    let app = app(&pool);
    // (what is old, deleted?)
    let long_ago = "now() - interval '24 months 2 days'";
    let cases = [
        (
            "gone",
            format!("last_login_at = {long_ago}, last_active_date = ({long_ago})::DATE"),
            false,
            true,
        ),
        (
            "teacher",
            format!("last_login_at = {long_ago}, is_teacher = TRUE"),
            false,
            true,
        ),
        (
            "recent login",
            format!("last_active_date = ({long_ago})::DATE"),
            false,
            false,
        ),
        (
            "recent play",
            format!("last_login_at = {long_ago}, last_active_date = CURRENT_DATE"),
            false,
            false,
        ),
        (
            "logged in now",
            format!("last_login_at = {long_ago}"),
            true,
            false,
        ),
        (
            "admin",
            format!("last_login_at = {long_ago}, is_admin = TRUE"),
            false,
            false,
        ),
    ];
    let mut ids = Vec::new();
    for (what, set, session, _) in &cases {
        let (_, body) = signup(Some(json!({"group": "14plus"})));
        let (st, v, _) = call(&app, "POST", "/api/auth/register", "", body).await;
        assert_eq!(st, StatusCode::CREATED, "{what}");
        let id = v["user"]["id"].as_i64().unwrap();
        sqlx::query(&format!("UPDATE users SET {set} WHERE id = $1"))
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        if !session {
            sqlx::query("DELETE FROM auth_sessions WHERE user_id = $1")
                .bind(id)
                .execute(&pool)
                .await
                .unwrap();
        }
        ids.push(id);
    }
    assert!(purge_inactive(&pool).await.unwrap() >= 2);
    for ((what, _, _, deleted), id) in cases.iter().zip(ids) {
        let left: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(left, !deleted, "{what}");
    }
}
