//! Repeating a finished world's exam (cycle 58), against a real Postgres. Skipped without
//! `TEST_DATABASE_URL`, like the other database tests.

use crate::{config::Config, routes::router, state::AppState, weekly::db_tests::test_pool};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use sqlx::PgPool;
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
            format!("10.58.{}.{}", rand::random::<u8>(), rand::random::<u8>()),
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

/// Starts a repeated exam, answers `right` questions correctly (the rest wrong) and finishes it.
async fn repeat(pool: &PgPool, app: &Router, cookie: &str, right: usize) -> Value {
    let (st, e, _) = call(app, "POST", START, cookie, json!(null)).await;
    assert_eq!(st, StatusCode::OK, "{e}");
    assert_eq!(e["review"], true);
    let id = e["exam_id"].as_str().unwrap().to_string();
    // One at a time; the map says it is running.
    let (st, v, _) = call(app, "POST", START, cookie, json!(null)).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::CONFLICT, &json!("exam_in_progress"))
    );
    let (_, s, _) = call(app, "GET", STATUS, cookie, json!(null)).await;
    assert_eq!(s["review"], "in_progress");
    sqlx::query(
        "UPDATE exam_questions SET user_answer = answer, correct = (idx < $2), answered_at = now()
         WHERE exam_id = $1",
    )
    .bind(Uuid::parse_str(&id).unwrap())
    .bind(right as i32)
    .execute(pool)
    .await
    .unwrap();
    let (st, v, _) = call(
        app,
        "POST",
        &format!("/api/exams/{id}/finish"),
        cookie,
        json!(null),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["correct_count"], right);
    assert_eq!(v["review"], true);
    assert!(v["retry_at"].is_null(), "no waiting: {v}");
    assert_eq!(v["new_badges"], json!([]));
    assert_eq!(v["unlocked_skill_ids"], json!([]));
    v
}

const START: &str = "/api/worlds/numbers/exam/start?review=true";
const STATUS: &str = "/api/worlds/numbers/exam";

#[tokio::test]
async fn a_finished_world_can_repeat_its_exam_at_any_time() {
    let pool = pool_or_skip!();
    let app = app(&pool);
    let name = format!("r_{}", &Uuid::new_v4().simple().to_string()[..16]);
    let body = json!({"email": format!("{name}@example.com"), "username": name,
        "password": "secret123", "age": {"group": "14plus"}});
    let (st, v, cookie) = call(&app, "POST", "/api/auth/register", "", body).await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let uid = v["user"]["id"].as_i64().unwrap();

    // Not finished: only the exam that skips the world.
    let (_, s, _) = call(&app, "GET", STATUS, &cookie, json!(null)).await;
    assert!(s["available"] == true && s["review"].is_null(), "{s}");
    let (st, _, _) = call(&app, "POST", START, &cookie, json!(null)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    sqlx::query(
        "INSERT INTO skill_progress (user_id, skill_id, stars)
         SELECT $1, s.id, 2 FROM skills s JOIN worlds w ON w.id = s.world_id WHERE w.key = 'numbers'",
    )
    .bind(uid)
    .execute(&pool)
    .await
    .unwrap();
    let (_, s, _) = call(&app, "GET", STATUS, &cookie, json!(null)).await;
    assert_eq!(
        (&s["reason"], &s["review"]),
        (&json!("already_unlocked"), &json!("available"))
    );
    // Without ?review=true the old answer stays.
    let (st, v, _) = call(
        &app,
        "POST",
        "/api/worlds/numbers/exam/start",
        &cookie,
        json!(null),
    )
    .await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::CONFLICT, &json!("exam_not_needed"))
    );

    // Failed, then perfect, one after the other; the world is not marked "skipped by exam".
    assert_eq!(repeat(&pool, &app, &cookie, 7).await["passed"], false);
    assert_eq!(repeat(&pool, &app, &cookie, 12).await["passed"], true);
    let (unlocks, badges, xp): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM world_unlocks WHERE user_id = $1),
                (SELECT COUNT(*) FROM user_badges WHERE user_id = $1),
                (SELECT COUNT(*) FROM xp_events WHERE user_id = $1)",
    )
    .bind(uid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((unlocks, badges, xp), (0, 0, 0));
    let (_, data, _) = call(&app, "GET", "/api/me/export", &cookie, json!(null)).await;
    assert_eq!(data["exams"][0]["review"], true);

    // Left running until the time is up: closed as an attempt, and free to start again.
    call(&app, "POST", START, &cookie, json!(null)).await;
    sqlx::query("UPDATE world_exams SET created_at = now() - interval '1 hour', expires_at = now() - interval '30 minutes' WHERE user_id = $1 AND finished_at IS NULL")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();
    let (_, s, _) = call(&app, "GET", STATUS, &cookie, json!(null)).await;
    assert_eq!(s["review"], "available");
    assert!(s["retry_at"].is_null(), "{s}");
}
