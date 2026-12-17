//! Worksheets (cycle 38) against a real Postgres: access rules, determinism through the API,
//! the rate limit and "no state is touched". Skipped without `TEST_DATABASE_URL` (CI sets it and
//! `REQUIRE_DB_TESTS`), like the other database tests.

use crate::{
    config::{Config, Limit, RateLimits},
    routes::router,
    state::AppState,
    weekly::db_tests::test_pool,
};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use serde_json::Value;
use sqlx::PgPool;
use std::time::Duration;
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

struct User {
    app: Router,
    pool: PgPool,
    id: i64,
    cookie: String,
}

impl User {
    async fn new(pool: &PgPool, limits: RateLimits) -> User {
        let username = format!("w38_{}", &Uuid::new_v4().simple().to_string()[..12]);
        let hash = crate::auth::hash_password_blocking("secret123").unwrap();
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO users (email, username, password_hash) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(format!("{username}@example.com"))
        .bind(&username)
        .bind(hash)
        .fetch_one(pool)
        .await
        .unwrap();
        let token = crate::auth::create_session(pool, id).await.unwrap();
        let config = Config {
            database_url: String::new(),
            bind_addr: "127.0.0.1:0".into(),
            app_version: "test".into(),
            cookie_secure: false,
            admin: None,
            claude_state_dir: "/nonexistent".into(),
            rate_limits: limits,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        };
        User {
            app: router(AppState::new(pool.clone(), config)),
            pool: pool.clone(),
            id,
            cookie: format!("mc_session={token}"),
        }
    }

    async fn player(pool: &PgPool) -> User {
        User::new(pool, RateLimits::DEFAULT).await
    }

    async fn teacher(pool: &PgPool) -> User {
        let u = User::player(pool).await;
        sqlx::query("UPDATE users SET is_teacher = true WHERE id = $1")
            .bind(u.id)
            .execute(pool)
            .await
            .unwrap();
        u
    }

    async fn call(&self, method: &str, uri: &str) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &self.cookie)
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn sheet(&self, skill: i32, query: &str) -> (StatusCode, Value) {
        self.call("GET", &format!("/api/skills/{skill}/worksheet{query}"))
            .await
    }

    /// Every row that belongs to this user, in every table with a `user_id` column (plus the
    /// questions of the user's sessions), and the `users` row itself, as JSON text.
    async fn snapshot(&self) -> Vec<(String, String)> {
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT table_name::text FROM information_schema.columns
             WHERE table_schema = 'public' AND column_name = 'user_id' ORDER BY 1",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap();
        assert!(tables.len() > 10, "{tables:?}");
        let mut out = Vec::new();
        let mut queries: Vec<(String, String)> = tables
            .into_iter()
            .map(|t| {
                let q = format!(
                    "SELECT COALESCE(jsonb_agg(to_jsonb(x) ORDER BY to_jsonb(x)::text), '[]')::text
                     FROM \"{t}\" x WHERE x.user_id = $1"
                );
                (t, q)
            })
            .collect();
        queries.push((
            "users".into(),
            "SELECT to_jsonb(u)::text FROM users u WHERE u.id = $1".into(),
        ));
        queries.push((
            "session_questions".into(),
            "SELECT COALESCE(jsonb_agg(to_jsonb(q) ORDER BY q.id), '[]')::text
             FROM session_questions q JOIN practice_sessions s ON s.id = q.session_id
             WHERE s.user_id = $1"
                .into(),
        ));
        for (t, q) in queries {
            let v: String = sqlx::query_scalar(&q)
                .bind(self.id)
                .fetch_one(&self.pool)
                .await
                .unwrap();
            out.push((t, v));
        }
        out
    }
}

/// The first two skills of the curriculum (the first is unlocked for a new player, the second
/// is locked) and the last one.
async fn skills(pool: &PgPool) -> (i32, i32, i32) {
    let ids: Vec<i32> = sqlx::query_scalar(
        "SELECT s.id FROM skills s JOIN worlds w ON w.id = s.world_id ORDER BY w.ord, s.ord",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    (ids[0], ids[1], *ids.last().unwrap())
}

fn questions(v: &Value) -> &Vec<Value> {
    v["questions"].as_array().unwrap()
}

#[tokio::test]
async fn auth_is_required() {
    let pool = pool_or_skip!();
    let u = User::player(&pool).await;
    let (s1, _, _) = skills(&pool).await;
    for cookie in ["", "mc_session=nope"] {
        let req = Request::get(format!("/api/skills/{s1}/worksheet"))
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let res = u.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["error"], "unauthorized");
    }
    // A user who must change the password is refused too.
    sqlx::query("UPDATE users SET must_change_password = true WHERE id = $1")
        .bind(u.id)
        .execute(&pool)
        .await
        .unwrap();
    let (st, v) = u.sheet(s1, "").await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{v}");
    assert_eq!(v["error"], "password_change_required");
}

#[tokio::test]
async fn players_get_unlocked_skills_only_teachers_any() {
    let pool = pool_or_skip!();
    let (s1, s2, last) = skills(&pool).await;
    let p = User::player(&pool).await;
    let (st, v) = p.sheet(s1, "").await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["skill_id"], s1);
    assert_eq!(v["count"], 10);
    assert_eq!(questions(&v).len(), 10);
    assert!(v["title"]["eu"].is_string() && v["world"]["title"]["gl"].is_string());
    assert!(v["instructions"]["ca"].as_str().unwrap().contains('’'));
    for locked in [s2, last] {
        let (st, v) = p.sheet(locked, "?seed=ABC").await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{v}");
        assert_eq!(v["error"], "forbidden");
    }
    let (st, v) = p.sheet(999_999, "").await;
    assert_eq!(
        (st, v["error"].as_str()),
        (StatusCode::NOT_FOUND, Some("not_found"))
    );
    let (st, _) = p.call("GET", "/api/skills/abc/worksheet").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    for bad in [
        "?count=15",
        "?count=x",
        "?seed=a-b",
        "?seed=ABCDEFGHIJKLMNOPQ",
    ] {
        let (st, v) = p.sheet(s1, bad).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad} {v}");
        assert_eq!(v["error"], "validation_error");
    }

    // Once the first skill has 2 stars the second opens for the player.
    sqlx::query(
        "INSERT INTO skill_progress (user_id, skill_id, stars, best_score) VALUES ($1, $2, 2, 80)",
    )
    .bind(p.id)
    .bind(s1)
    .execute(&pool)
    .await
    .unwrap();
    let (st, v) = p.sheet(s2, "").await;
    assert_eq!(st, StatusCode::OK, "{v}");

    // A teacher may print any skill, even locked ones.
    let t = User::teacher(&pool).await;
    for skill in [s1, s2, last] {
        let (st, v) = t.sheet(skill, "?count=20").await;
        assert_eq!(st, StatusCode::OK, "{v}");
        assert_eq!(questions(&v).len(), 20);
    }
}

#[tokio::test]
async fn same_seed_same_sheet_for_everyone() {
    let pool = pool_or_skip!();
    let (s1, _, last) = skills(&pool).await;
    let p = User::player(&pool).await;
    let t = User::teacher(&pool).await;
    let (_, a) = p.sheet(s1, "?count=20&seed=k7p2qx").await;
    let (_, b) = p.sheet(s1, "?count=20&seed=K7P2QX").await;
    let (_, c) = t.sheet(s1, "?seed=K7P2QX&count=20").await;
    assert_eq!(a["seed"], "K7P2QX");
    assert_eq!(questions(&a).len(), 20);
    assert_eq!(a, b);
    assert_eq!(a, c, "a teacher and a pupil get the same sheet");
    let (_, d) = p.sheet(s1, "?count=20&seed=K7P2QY").await;
    assert_ne!(questions(&a), questions(&d));
    // No seed: a new 6-character one, which reproduces the sheet.
    let (_, e) = t.sheet(last, "").await;
    let seed = e["seed"].as_str().unwrap().to_string();
    assert_eq!(seed.len(), 6);
    let (_, f) = t.sheet(last, &format!("?seed={seed}&count=10")).await;
    assert_eq!(e, f);
}

#[tokio::test]
async fn nothing_is_written() {
    let pool = pool_or_skip!();
    let (s1, s2, _) = skills(&pool).await;
    let p = User::player(&pool).await;
    // Some state first: a finished session (progress, XP, streak, weekly progress, mistakes).
    let (st, v) = p.call("POST", &format!("/api/skills/{s1}/sessions")).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let sid: Uuid = v["session_id"].as_str().unwrap().parse().unwrap();
    sqlx::query(
        "UPDATE session_questions SET user_answer = answer, correct = (idx < 8), answered_at = now()
         WHERE session_id = $1",
    )
    .bind(sid)
    .execute(&pool)
    .await
    .unwrap();
    let (st, v) = p.call("POST", &format!("/api/sessions/{sid}/finish")).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    sqlx::query(
        "UPDATE users SET weekly_goal_kind = 'sessions', weekly_goal_target = 3 WHERE id = $1",
    )
    .bind(p.id)
    .execute(&pool)
    .await
    .unwrap();

    let before = p.snapshot().await;
    assert!(
        before
            .iter()
            .any(|(t, v)| t == "skill_progress" && v != "[]"),
        "{before:?}"
    );
    for q in ["", "?count=20", "?seed=ABC", "?count=20&seed=XYZ"] {
        let (st, v) = p.sheet(s1, q).await;
        assert_eq!(st, StatusCode::OK, "{v}");
    }
    let (st, _) = p.sheet(s2 + 100_000, "").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let after = p.snapshot().await;
    assert_eq!(before.len(), after.len());
    for ((t, b), (_, a)) in before.iter().zip(&after) {
        assert_eq!(b, a, "table {t} changed");
    }

    // The same for a teacher printing a locked skill.
    let t = User::teacher(&pool).await;
    let before = t.snapshot().await;
    let (st, _) = t.sheet(s2, "?count=20").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(before, t.snapshot().await);
}

#[tokio::test]
async fn rate_limited_per_user() {
    let pool = pool_or_skip!();
    let (s1, _, _) = skills(&pool).await;
    let limits = RateLimits {
        worksheets: Limit {
            max: 3,
            window: Duration::from_secs(600),
        },
        ..RateLimits::DEFAULT
    };
    let p = User::new(&pool, limits).await;
    // Every call counts, also invalid ones.
    let (st, _) = p.sheet(s1, "?count=7").await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    for _ in 0..2 {
        let (st, _) = p.sheet(s1, "").await;
        assert_eq!(st, StatusCode::OK);
    }
    let (st, v) = p.sheet(s1, "").await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert_eq!(v["error"], "rate_limited");
    // Another user on the same app is not affected.
    let other_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, username, password_hash) VALUES ($1, $2, 'x') RETURNING id",
    )
    .bind(format!("w38o_{}@example.com", p.id))
    .bind(format!("w38o_{}", p.id))
    .fetch_one(&pool)
    .await
    .unwrap();
    let token = crate::auth::create_session(&pool, other_id).await.unwrap();
    let other = User {
        app: p.app.clone(),
        pool: pool.clone(),
        id: other_id,
        cookie: format!("mc_session={token}"),
    };
    let (st, _) = other.sheet(s1, "").await;
    assert_eq!(st, StatusCode::OK);
}
