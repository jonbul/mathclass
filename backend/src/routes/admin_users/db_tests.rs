//! Password reset by an administrator (cycle 47), against a real Postgres. Skipped without
//! `TEST_DATABASE_URL`, like the other database tests.

use super::*;
use crate::{
    config::{Config, Limit, RateLimits},
    routes::router,
    weekly::db_tests::test_pool,
};
use axum::{
    body::{to_bytes, Body},
    http::{HeaderMap, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use sqlx::PgPool;
use std::sync::{Arc, Mutex};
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

const RESET: &str = "/api/admin/users/reset-password";
const FIND: &str = "/api/admin/users/find";
const OLD: &str = "secret123";
const NEW: &str = "my-own-new-pass";

fn app(pool: &PgPool, limits: RateLimits) -> Router {
    router(AppState::new(
        pool.clone(),
        Config {
            database_url: String::new(),
            bind_addr: "127.0.0.1:0".into(),
            app_version: "test".into(),
            cookie_secure: false,
            admin: None,
            claude_state_dir: "/nonexistent".into(),
            rate_limits: limits,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        },
    ))
}

/// A new user (mixed-case name) with a session: (id, username, cookie).
async fn user(pool: &PgPool, admin: bool) -> (i64, String, String) {
    let name = format!("W47_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, username, password_hash, is_admin)
         VALUES (lower($1), $2, $3, $4) RETURNING id",
    )
    .bind(format!("{name}@example.com"))
    .bind(&name)
    .bind(a::hash_password_blocking(OLD).unwrap())
    .bind(admin)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = a::create_session(pool, id).await.unwrap();
    (id, name, format!("mc_session={token}"))
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Value,
) -> (StatusCode, HeaderMap, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, v)
}

/// The temporary password of a successful reset.
async fn reset(app: &Router, admin: &str, login: &str) -> String {
    let (st, h, v) = call(app, "POST", RESET, admin, json!({ "login": login })).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    v["temporary_password"].as_str().unwrap().to_string()
}

/// Log in: (status, session cookie, body).
async fn login(app: &Router, login: &str, password: &str) -> (StatusCode, String, Value) {
    let body = json!({ "login": login, "password": password });
    let (st, h, v) = call(app, "POST", "/api/auth/login", "", body).await;
    let cookie = h
        .get(header::SET_COOKIE)
        .map(|c| c.to_str().unwrap().split(';').next().unwrap().to_string())
        .unwrap_or_default();
    (st, cookie, v)
}

async fn change(app: &Router, cookie: &str, from: &str, to: &str) -> (StatusCode, Value) {
    let body = json!({ "current_password": from, "new_password": to });
    let (st, _, v) = call(app, "POST", "/api/auth/change-password", cookie, body).await;
    (st, v)
}

async fn expire(pool: &PgPool, id: i64) {
    sqlx::query(
        "UPDATE users SET temp_password_expires_at = now() - interval '1 second' WHERE id = $1",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

#[test]
fn temporary_passwords_are_random_and_easy_to_dictate() {
    let bits = (GROUPS * GROUP_LEN) as f64 * (ALPHABET.len() as f64).log2();
    assert!(bits >= 60.0, "{bits}");
    let mut seen = std::collections::HashSet::new();
    for _ in 0..500 {
        let p = temp_password();
        assert_eq!(p.len(), 17);
        assert!(!p.contains(['0', 'o', 'O', '1', 'l', 'I', 'i']), "{p}");
        assert!(crate::routes::auth::validate_password(&p).is_ok());
        assert!(seen.insert(p));
    }
}

/// No handler may read the hash directly: it would accept an expired temporary password.
#[test]
fn password_checks_go_through_valid_password_hash() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/routes");
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs") {
            let src = std::fs::read_to_string(&p).unwrap();
            assert!(!src.contains("password_hash.clone()"), "{p:?}");
        }
    }
}

#[tokio::test]
async fn whole_flow_by_email_and_by_username() {
    let pool = pool_or_skip!();
    let app = app(&pool, RateLimits::DEFAULT);
    let (_, _, admin) = user(&pool, true).await;
    for by_email in [true, false] {
        let (id, name, old_session) = user(&pool, false).await;
        let typed = if by_email {
            format!("  {}@EXAMPLE.com ", name.to_uppercase())
        } else {
            name.to_uppercase()
        };
        let (st, _, v) = call(&app, "POST", FIND, &admin, json!({ "login": typed })).await;
        assert_eq!((st, v), (StatusCode::OK, json!({ "username": name })));
        // Looking up changes nothing.
        assert_eq!(login(&app, &name, OLD).await.0, StatusCode::OK);

        let (st, _, v) = call(&app, "POST", RESET, &admin, json!({ "login": typed })).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(v["username"], name);
        assert_eq!(v.as_object().unwrap().len(), 3);
        let expires =
            chrono::DateTime::parse_from_rfc3339(v["expires_at"].as_str().unwrap()).unwrap();
        let left = expires.with_timezone(&Utc) - Utc::now();
        assert!(left <= Duration::hours(72) && left > Duration::hours(71));
        let temp = v["temporary_password"].as_str().unwrap();

        // Only a hash is stored; every session is closed; the old password is gone.
        let row: String = sqlx::query_scalar("SELECT to_jsonb(u)::text FROM users u WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(!row.contains(temp) && row.contains("$argon2id$"));
        let me = call(&app, "GET", "/api/auth/me", &old_session, Value::Null).await;
        assert_eq!(me.0, StatusCode::UNAUTHORIZED);
        assert_eq!(
            login(&app, &name, OLD).await.0,
            StatusCode::UNAUTHORIZED,
            "old password"
        );

        // Logged in with it: nothing works until the password is changed.
        let (st, cookie, v) = login(&app, &name, temp).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(v["user"]["must_change_password"], true);
        let delete = json!({ "password": temp, "confirm": name });
        for (method, uri, body) in [
            ("GET", "/api/curriculum", Value::Null),
            ("GET", "/api/me/export", Value::Null),
            ("GET", "/api/me/stats", Value::Null),
            ("GET", "/api/friends", Value::Null),
            ("POST", "/api/offline/pack", json!({})),
            ("PATCH", "/api/me", json!({ "locale": "es" })),
            ("DELETE", "/api/me", delete),
        ] {
            let (st, _, v) = call(&app, method, uri, &cookie, body).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "{method} {uri}");
            assert_eq!(v["error"], "password_change_required", "{method} {uri}");
        }
        // The temporary password can't be kept, and a wrong one is refused.
        assert_eq!(
            change(&app, &cookie, temp, temp).await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            change(&app, &cookie, OLD, NEW).await.0,
            StatusCode::UNAUTHORIZED
        );
        let (st, v) = change(&app, &cookie, temp, NEW).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(v["user"]["must_change_password"], false);
        let cur = call(&app, "GET", "/api/curriculum", &cookie, Value::Null).await;
        assert_eq!(cur.0, StatusCode::OK);
        // The user's own password never expires, and the temporary one is dead.
        let expiry: Option<chrono::DateTime<Utc>> =
            sqlx::query_scalar("SELECT temp_password_expires_at FROM users WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(expiry, None);
        assert_eq!(login(&app, &name, NEW).await.0, StatusCode::OK);
        assert_eq!(
            login(&app, &name, temp).await.0,
            StatusCode::UNAUTHORIZED,
            "temporary password after the change"
        );
    }
}

#[tokio::test]
async fn an_expired_password_fails_like_a_wrong_one_everywhere() {
    let pool = pool_or_skip!();
    let app = app(&pool, RateLimits::DEFAULT);
    let (_, _, admin) = user(&pool, true).await;
    let (id, name, _) = user(&pool, false).await;
    let temp = reset(&app, &admin, &name).await;
    let (_, cookie, _) = login(&app, &name, &temp).await;
    expire(&pool, id).await;

    let (st, _, expired) = login(&app, &name, &temp).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(expired, login(&app, &name, "not-the-password").await.2);
    // A session opened in time can't use it either.
    let (st, v) = change(&app, &cookie, &temp, NEW).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(v["error"], "invalid_credentials");
    // Nor account deletion, even without the "must change" gate in front of it.
    sqlx::query("UPDATE users SET must_change_password = FALSE WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let body = json!({ "password": temp, "confirm": name });
    let (st, _, v) = call(&app, "DELETE", "/api/me", &cookie, body).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(v["error"], "invalid_credentials");

    // A new reset works again.
    let again = reset(&app, &admin, &name).await;
    assert_eq!(login(&app, &name, &again).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_second_reset_replaces_the_first() {
    let pool = pool_or_skip!();
    let app = app(&pool, RateLimits::DEFAULT);
    let (_, _, admin) = user(&pool, true).await;
    let (_, name, _) = user(&pool, false).await;
    let first = reset(&app, &admin, &name).await;
    let (_, cookie, _) = login(&app, &name, &first).await;
    let second = reset(&app, &admin, &name).await;
    assert_ne!(first, second);
    let me = call(&app, "GET", "/api/auth/me", &cookie, Value::Null).await;
    assert_eq!(me.0, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&app, &name, &first).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&app, &name, &second).await.0, StatusCode::OK);
}

#[tokio::test]
async fn who_may_reset_whom() {
    let pool = pool_or_skip!();
    let app = app(&pool, RateLimits::DEFAULT);
    let (_, admin_name, admin) = user(&pool, true).await;
    let (_, other_admin, _) = user(&pool, true).await;
    let (_, name, player) = user(&pool, false).await;
    for uri in [FIND, RESET] {
        let post = |cookie, login: &str| call(&app, "POST", uri, cookie, json!({ "login": login }));
        let (st, _, v) = post(&player, &name).await;
        assert_eq!(
            (st, &v["error"]),
            (StatusCode::FORBIDDEN, &json!("forbidden"))
        );
        for target in [&admin_name, &other_admin] {
            let (st, _, v) = post(&admin, target).await;
            assert_eq!(st, StatusCode::FORBIDDEN);
            assert_eq!(v["error"], "admin_cannot_reset");
        }
        assert_eq!(
            post(&admin, "nobody_here_47").await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(post(&admin, "  ").await.0, StatusCode::BAD_REQUEST);
    }
    // Nobody's password changed.
    for n in [&admin_name, &other_admin, &name] {
        assert_eq!(login(&app, n, OLD).await.0, StatusCode::OK);
    }
}

#[tokio::test]
async fn resets_are_rate_limited_per_administrator() {
    let pool = pool_or_skip!();
    let mut limits = RateLimits::DEFAULT;
    limits.password_reset = Limit {
        max: 2,
        window: std::time::Duration::from_secs(600),
    };
    let app = app(&pool, limits);
    let (_, _, admin) = user(&pool, true).await;
    let (_, _, other) = user(&pool, true).await;
    for uri in [FIND, RESET] {
        let post = |cookie| {
            call(
                &app,
                "POST",
                uri,
                cookie,
                json!({ "login": "nobody_here_47" }),
            )
        };
        assert_eq!(post(&admin).await.0, StatusCode::NOT_FOUND);
        assert_eq!(post(&admin).await.0, StatusCode::NOT_FOUND);
        let (st, _, v) = post(&admin).await;
        assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(v["error"], "rate_limited");
        assert_eq!(post(&other).await.0, StatusCode::NOT_FOUND);
    }
}

#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Everything logged, at the most detailed level, during a reset, a login and a change.
#[tokio::test]
async fn logs_say_who_reset_whom_and_nothing_secret() {
    let pool = pool_or_skip!();
    let app = app(&pool, RateLimits::DEFAULT).layer(tower_http::trace::TraceLayer::new_for_http());
    let (admin_id, admin_name, admin) = user(&pool, true).await;
    // Once unrecorded: `tracing` remembers per log line whether anyone listens, and a test
    // running at the same time may be the first to reach one. Then ask again, with a listener.
    let (_, warm_up, _) = user(&pool, false).await;
    flow(&app, &admin, &warm_up).await;
    let logs = Logs::default();
    let writer = logs.clone();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish(),
    );
    // A test that starts a log line at that very moment can still silence it: once more, then.
    // Everything logged in every try is checked for secrets.
    let mut temps = Vec::new();
    let (id, name, text) = loop {
        tracing::callsite::rebuild_interest_cache();
        let (id, name, _) = user(&pool, false).await;
        temps.push(flow(&app, &admin, &name).await);
        let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
        let logged = text.contains(&format!("user_id={id}")) && text.contains(RESET);
        if logged || temps.len() == 5 {
            break (id, name, text);
        }
    };
    assert!(text.contains(RESET), "requests are logged too");
    let line = text
        .lines()
        .rfind(|l| l.contains("password reset by an administrator"))
        .expect("the reset is logged");
    assert!(line.contains(&format!("by={admin_name}")), "{line}");
    assert!(line.contains(&format!("by_id={admin_id}")), "{line}");
    assert!(line.contains(&format!("user_id={id}")), "{line}");
    assert!(!line.contains(&name), "{line}");
    assert!(
        !temps.iter().any(|t| text.contains(t))
            && !text.contains(NEW)
            && !text.contains("$argon2id$v")
    );
}

/// Reset, login, own password; returns the temporary one.
async fn flow(app: &Router, admin: &str, name: &str) -> String {
    let temp = reset(app, admin, name).await;
    let (_, cookie, _) = login(app, name, &temp).await;
    assert_eq!(change(app, &cookie, &temp, NEW).await.0, StatusCode::OK);
    temp
}

/// Cycle 50: guessing one password for many login names from one address is stopped, while
/// correct logins never use up that limit.
#[tokio::test]
async fn password_spraying_from_one_address_is_limited() {
    let pool = pool_or_skip!();
    let app = app(
        &pool,
        RateLimits {
            login: Limit {
                max: 1000,
                ..RateLimits::DEFAULT.login
            },
            login_failures: Limit {
                max: 3,
                ..RateLimits::DEFAULT.login_failures
            },
            ..RateLimits::DEFAULT
        },
    );
    let (_, name, _) = user(&pool, false).await;
    for _ in 0..5 {
        assert_eq!(login(&app, &name, OLD).await.0, StatusCode::OK);
    }
    for i in 0..3 {
        let other = format!("nobody_{i}");
        let st = login(&app, &other, OLD).await.0;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let st = login(&app, "nobody_4", OLD).await.0;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
}
