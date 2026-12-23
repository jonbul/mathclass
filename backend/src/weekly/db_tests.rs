//! Integration tests against a real Postgres (cycle 36): the whole API stack (router, auth
//! cookie, finish transaction, PATCH, export, delete) on a migrated database.
//!
//! They run when `TEST_DATABASE_URL` is set (CI sets it with a Postgres service, and
//! `REQUIRE_DB_TESTS=1` so they can't be skipped silently there); without it they are skipped.

use crate::{config::Config, routes::router, state::AppState};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use chrono::{Days, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower::ServiceExt;
use uuid::Uuid;

static SETUP: tokio::sync::Mutex<bool> = tokio::sync::Mutex::const_new(false);

pub(crate) async fn test_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        assert!(
            std::env::var("REQUIRE_DB_TESTS").is_err(),
            "REQUIRE_DB_TESTS is set but TEST_DATABASE_URL is not"
        );
        eprintln!("TEST_DATABASE_URL not set: database test skipped");
        return None;
    };
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&url)
        .await
        .expect("connect to TEST_DATABASE_URL");
    let mut done = SETUP.lock().await;
    if !*done {
        crate::db::migrate(&pool).await.expect("migrate");
        crate::curriculum::seed(&pool)
            .await
            .expect("seed curriculum");
        *done = true;
    }
    Some(pool)
}

macro_rules! pool_or_skip {
    () => {
        match test_pool().await {
            Some(p) => p,
            None => return,
        }
    };
}

const PASSWORD: &str = "secret123";

struct Player {
    app: Router,
    pool: PgPool,
    id: i64,
    username: String,
    cookie: String,
}

impl Player {
    async fn new(pool: &PgPool) -> Player {
        let username = format!("w36_{}", &Uuid::new_v4().simple().to_string()[..12]);
        let hash = crate::auth::hash_password_blocking(PASSWORD).unwrap();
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
            rate_limits: crate::config::RateLimits::DEFAULT,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        };
        Player {
            app: router(AppState::new(pool.clone(), config)),
            pool: pool.clone(),
            id,
            username,
            cookie: format!("mc_session={token}"),
        }
    }

    async fn call(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut b = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &self.cookie);
        if body.is_some() {
            b = b.header(header::CONTENT_TYPE, "application/json");
        }
        let req = b
            .body(body.map_or(Body::empty(), |v| Body::from(v.to_string())))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let v = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, v)
    }

    async fn me(&self) -> Value {
        let (s, v) = self.call("GET", "/api/auth/me", None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["user"].clone()
    }

    async fn set_goal(&self, goal: Value) -> Value {
        let (s, v) = self
            .call("PATCH", "/api/me", Some(json!({ "weekly_goal": goal })))
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    /// Starts a practice session on `skill`, answers `answered` questions (`correct` of them
    /// right) and returns the session id.
    async fn start(&self, skill: i32, answered: i32, correct: i32) -> Uuid {
        let (s, v) = self
            .call("POST", &format!("/api/skills/{skill}/sessions"), None)
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let id: Uuid = v["session_id"].as_str().unwrap().parse().unwrap();
        sqlx::query(
            "UPDATE session_questions
             SET user_answer = answer, correct = (idx < $2), answered_at = now()
             WHERE session_id = $1 AND idx < $3",
        )
        .bind(id)
        .bind(correct)
        .bind(answered)
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn finish(&self, id: Uuid) -> Value {
        let (s, v) = self
            .call("POST", &format!("/api/sessions/{id}/finish"), None)
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    /// A practice session with `correct` of 10 right (all answered).
    async fn play(&self, skill: i32, correct: i32) -> Value {
        let id = self.start(skill, 10, correct).await;
        self.finish(id).await
    }

    async fn scalar(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql)
            .bind(self.id)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn bonus_events(&self) -> i64 {
        self.scalar(
            "SELECT COUNT(*) FROM xp_events WHERE user_id = $1 AND weekly_goal_week IS NOT NULL",
        )
        .await
    }

    async fn exec(&self, sql: &str) {
        sqlx::query(sql)
            .bind(self.id)
            .execute(&self.pool)
            .await
            .unwrap();
    }
}

/// The first two skills of the curriculum (the first is unlocked for a new player; the second
/// after 2 stars on the first).
async fn skills(pool: &PgPool) -> (i32, i32) {
    let ids: Vec<i32> = sqlx::query_scalar(
        "SELECT s.id FROM skills s JOIN worlds w ON w.id = s.world_id
         ORDER BY w.ord, s.ord LIMIT 2",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    (ids[0], ids[1])
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

fn monday() -> String {
    super::week_start(today()).to_string()
}

// ------------------------------------------------------------------ reaching the goal

#[tokio::test]
async fn goal_is_reached_once_with_bonus_and_shield() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    let user = p.me().await;
    assert!(user["weekly_goal"].is_null());
    assert_eq!(
        user["weekly_progress"],
        json!({"week_start": monday(), "value": 0, "reached": false})
    );
    assert_eq!(user["streak_shields"], 0);
    assert!(user["shield_used_notice"].is_null());

    let v = p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    assert_eq!(
        v["user"]["weekly_goal"],
        json!({"kind": "sessions", "target": 3})
    );
    assert_eq!(v["weekly_goal_reached_now"], false);
    for n in 1..=2 {
        let f = p.play(s1, 5).await;
        assert_eq!(f["weekly_progress"]["value"], n);
        assert_eq!(f["weekly_goal_reached_now"], false);
        assert_eq!(f["weekly_bonus_xp"], 0);
    }
    let xp_before = p.me().await["xp"].as_i64().unwrap();
    let f = p.play(s1, 5).await;
    assert_eq!(
        f["weekly_progress"],
        json!({"week_start": monday(), "value": 3, "reached": true})
    );
    assert_eq!(f["weekly_goal_reached_now"], true);
    assert_eq!(f["shield_earned"], true);
    assert_eq!(f["weekly_bonus_xp"], 30);
    assert_eq!(f["streak_shields"], 1);
    let session_xp = f["xp_gained"].as_i64().unwrap();
    assert_eq!(f["total_xp"].as_i64().unwrap(), xp_before + session_xp + 30);
    // A fourth session: nothing more this week.
    let f = p.play(s1, 5).await;
    assert_eq!(f["weekly_goal_reached_now"], false);
    assert_eq!(f["shield_earned"], false);
    assert_eq!(f["weekly_bonus_xp"], 0);
    assert_eq!(f["weekly_progress"]["value"], 4);
    let user = p.me().await;
    assert_eq!(user["weekly_progress"]["reached"], true);
    assert_eq!(user["streak_shields"], 1);
    assert_eq!(p.bonus_events().await, 1);
    // The bonus is an XP event like any other: users.xp = the sum of the XP history.
    assert_eq!(
        p.scalar("SELECT xp FROM users WHERE id = $1").await,
        p.scalar("SELECT SUM(amount)::BIGINT FROM xp_events WHERE user_id = $1")
            .await
    );
    // Changing the goal after reaching it gives nothing again.
    let v = p.set_goal(json!({"kind": "sessions", "target": 7})).await;
    assert_eq!(v["weekly_goal_reached_now"], false);
    assert_eq!(v["user"]["weekly_progress"]["reached"], true);
    assert_eq!(p.bonus_events().await, 1);
}

/// Concurrent finishes that both complete the goal: exactly one reaches it.
#[tokio::test]
async fn racing_finishes_reach_the_goal_exactly_once() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    p.play(s1, 5).await;
    p.play(s1, 5).await;
    let mut ids = Vec::new();
    for _ in 0..4 {
        ids.push(p.start(s1, 10, 5).await);
    }
    let (a, b, c, d) = tokio::join!(
        p.finish(ids[0]),
        p.finish(ids[1]),
        p.finish(ids[2]),
        p.finish(ids[3])
    );
    let all = [a, b, c, d];
    let reached = all
        .iter()
        .filter(|f| f["weekly_goal_reached_now"] == true)
        .count();
    assert_eq!(reached, 1, "{all:?}");
    assert_eq!(all.iter().filter(|f| f["shield_earned"] == true).count(), 1);
    assert_eq!(p.bonus_events().await, 1);
    assert_eq!(p.me().await["streak_shields"], 1);
    assert_eq!(p.me().await["weekly_progress"]["value"], 6);
}

/// The SQL guards hold on their own (without the user row lock): a second reach of the same
/// week updates nothing, even when it races the first, and the bonus event is unique.
#[tokio::test]
async fn reach_sql_is_once_per_week_even_without_the_lock() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let week = super::week_start(today());
    sqlx::query(
        "INSERT INTO weekly_goals (user_id, week_start, sessions, goal_kind, goal_target)
         VALUES ($1, $2, 3, 'sessions', 3)",
    )
    .bind(p.id)
    .bind(week)
    .execute(&pool)
    .await
    .unwrap();
    let mut tx1 = pool.begin().await.unwrap();
    let first: Option<NaiveDate> = sqlx::query_scalar(super::REACH_SQL)
        .bind(p.id)
        .bind(week)
        .bind(30)
        .fetch_optional(&mut *tx1)
        .await
        .unwrap();
    assert_eq!(first, Some(week));
    // The second one blocks on the row until the first commits, then sees it reached.
    let pool2 = pool.clone();
    let id = p.id;
    let second = tokio::spawn(async move {
        let mut tx2 = pool2.begin().await.unwrap();
        let r: Option<NaiveDate> = sqlx::query_scalar(super::REACH_SQL)
            .bind(id)
            .bind(week)
            .bind(30)
            .fetch_optional(&mut *tx2)
            .await
            .unwrap();
        tx2.commit().await.unwrap();
        r
    });
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    tx1.commit().await.unwrap();
    assert_eq!(second.await.unwrap(), None);
    for expected in [1, 0] {
        let n = sqlx::query(super::BONUS_XP_EVENT_SQL)
            .bind(p.id)
            .bind(30i64)
            .bind(week)
            .execute(&pool)
            .await
            .unwrap()
            .rows_affected();
        assert_eq!(n, expected);
    }
}

// ------------------------------------------------------------------ what counts

#[tokio::test]
async fn what_counts_is_what_counts_for_the_streak() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, s2) = skills(&pool).await;
    // No goal: finishes behave as before (no bonus, no shield), progress is still counted.
    let f = p.play(s1, 8).await; // 2 stars (risen 2)
    assert_eq!(f["stars"], 2);
    assert_eq!(f["weekly_goal_reached_now"], false);
    assert_eq!(f["weekly_bonus_xp"], 0);
    assert_eq!(f["streak_shields"], 0);
    assert_eq!(f["weekly_progress"]["value"], 1);
    assert_eq!(f["total_xp"], f["xp_gained"]);
    // An empty session (0 answered) doesn't count.
    let id = p.start(s1, 0, 0).await;
    let f = p.finish(id).await;
    assert_eq!(f["weekly_progress"]["value"], 1);
    // A "Fix my mistakes" session counts one session and no stars.
    let id = p.start(s1, 10, 10).await;
    sqlx::query("UPDATE practice_sessions SET kind = 'mistakes' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let f = p.finish(id).await;
    assert_eq!(f["kind"], "mistakes");
    assert_eq!(f["weekly_progress"]["value"], 2);
    // Stars: only rises. 3 stars on s1 (+1), a replay at 3 stars (+0), a worse one (+0).
    p.play(s1, 10).await;
    p.play(s1, 10).await;
    p.play(s1, 6).await;
    let stars = || async {
        sqlx::query_as::<_, (i32, i32)>(
            "SELECT sessions, stars FROM weekly_goals WHERE user_id = $1 AND week_start = $2",
        )
        .bind(p.id)
        .bind(super::week_start(today()))
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    assert_eq!(stars().await, (5, 3));
    // A stars goal shows the stars; 5 stars are reached by 2 new stars on the next skill.
    let v = p.set_goal(json!({"kind": "stars", "target": 5})).await;
    assert_eq!(v["user"]["weekly_progress"]["value"], 3);
    assert_eq!(v["weekly_goal_reached_now"], false);
    let f = p.play(s2, 8).await;
    assert_eq!(f["weekly_progress"]["value"], 5);
    assert_eq!(f["weekly_goal_reached_now"], true);
    // Daily challenges, exams, duels and lessons write nothing weekly (see the unit test);
    // the streak and the week moved together: one active day.
    assert_eq!(p.me().await["streak_days"], 1);
}

// ------------------------------------------------------------------ PATCH

#[tokio::test]
async fn patch_weekly_goal_is_validated() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    for bad in [
        json!({"kind": "sessions", "target": 4}),
        json!({"kind": "stars", "target": 7}),
        json!({"kind": "Sessions", "target": 3}),
        json!({"kind": "xp", "target": 3}),
        json!({"kind": "sessions", "target": "3"}),
        json!({"kind": "sessions", "target": 3.5}),
        json!({"kind": "sessions"}),
        json!({"target": 3}),
        json!({"kind": "sessions", "target": 3, "x": 1}),
        json!("sessions"),
        json!(3),
        json!([]),
        json!(true),
    ] {
        let (s, v) = p
            .call("PATCH", "/api/me", Some(json!({ "weekly_goal": bad })))
            .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}: {v}");
        assert_eq!(v["error"], "validation_error", "{bad}");
    }
    assert!(p.me().await["weekly_goal"].is_null());
    // A bad goal rejects the whole PATCH (nothing else changes either).
    let (s, _) = p
        .call(
            "PATCH",
            "/api/me",
            Some(json!({"theme": "dark", "weekly_goal": {"kind": "stars", "target": 3}})),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(p.me().await["theme"], "system");
    for (kind, target) in [
        ("sessions", 3),
        ("sessions", 5),
        ("sessions", 7),
        ("stars", 5),
        ("stars", 10),
        ("stars", 20),
    ] {
        let v = p.set_goal(json!({"kind": kind, "target": target})).await;
        assert_eq!(
            v["user"]["weekly_goal"],
            json!({"kind": kind, "target": target})
        );
    }
    // Omitted = unchanged (also with other fields), null = cleared.
    let (s, v) = p
        .call("PATCH", "/api/me", Some(json!({"theme": "dark"})))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        v["user"]["weekly_goal"],
        json!({"kind": "stars", "target": 20})
    );
    assert_eq!(v["weekly_goal_reached_now"], false);
    let v = p.set_goal(Value::Null).await;
    assert!(v["user"]["weekly_goal"].is_null());
    assert_eq!(v["user"]["theme"], "dark");
    // Unauthenticated → 401.
    let mut anon = Player::new(&pool).await;
    anon.cookie = "mc_session=nope".into();
    let (s, _) = anon
        .call("PATCH", "/api/me", Some(json!({"weekly_goal": null})))
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

/// Setting a goal that this week's progress already meets reaches it right away (once).
#[tokio::test]
async fn setting_a_met_goal_reaches_it_once() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    for _ in 0..3 {
        p.play(s1, 5).await;
    }
    assert_eq!(p.bonus_events().await, 0);
    let xp = p.me().await["xp"].as_i64().unwrap();
    let v = p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    assert_eq!(v["weekly_goal_reached_now"], true);
    assert_eq!(v["shield_earned"], true);
    assert_eq!(v["weekly_bonus_xp"], 30);
    assert_eq!(v["user"]["xp"].as_i64().unwrap(), xp + 30);
    assert_eq!(v["user"]["streak_shields"], 1);
    // Clearing and setting it again: still once.
    p.set_goal(Value::Null).await;
    let v = p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    assert_eq!(v["weekly_goal_reached_now"], false);
    assert_eq!(p.bonus_events().await, 1);
}

// ------------------------------------------------------------------ shields

#[tokio::test]
async fn shields_are_capped_at_two() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    p.exec("UPDATE users SET streak_shields = 2 WHERE id = $1")
        .await;
    p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    let mut last = Value::Null;
    for _ in 0..3 {
        last = p.play(s1, 5).await;
    }
    assert_eq!(last["weekly_goal_reached_now"], true);
    assert_eq!(last["weekly_bonus_xp"], 30);
    assert_eq!(last["shield_earned"], false);
    assert_eq!(last["streak_shields"], 2);
    // The database refuses a third shield too.
    let r = sqlx::query("UPDATE users SET streak_shields = 3 WHERE id = $1")
        .bind(p.id)
        .execute(&pool)
        .await;
    assert!(r.is_err());
}

#[tokio::test]
async fn one_missed_day_spends_one_shield_and_shows_a_notice() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    p.exec(
        "UPDATE users SET streak_days = 5, last_active_date = (now() AT TIME ZONE 'UTC')::date - 2,
                streak_shields = 1 WHERE id = $1",
    )
    .await;
    // Before playing, the shield keeps the shown streak alive.
    let user = p.me().await;
    assert_eq!(user["streak_days"], 5);
    assert_eq!(user["streak_shields"], 1);
    let f = p.play(s1, 5).await;
    assert_eq!(f["streak_days"], 6);
    assert_eq!(f["shields_spent"], 1);
    assert_eq!(f["streak_shields"], 0);
    let user = p.me().await;
    assert_eq!(user["shield_used_notice"], 5);
    assert_eq!(user["streak_shields"], 0);
    // Playing again today spends nothing more; the notice stays until acknowledged.
    let f = p.play(s1, 5).await;
    assert_eq!(
        (f["streak_days"].clone(), f["shields_spent"].clone()),
        (json!(6), json!(0))
    );
    for _ in 0..2 {
        let (s, v) = p.call("POST", "/api/me/shield-notice/seen", None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert!(v["user"]["shield_used_notice"].is_null());
    }
    assert!(p.me().await["shield_used_notice"].is_null());
}

#[tokio::test]
async fn two_missed_days_with_one_shield_break_the_streak() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    p.exec(
        "UPDATE users SET streak_days = 5, last_active_date = (now() AT TIME ZONE 'UTC')::date - 3,
                streak_shields = 1 WHERE id = $1",
    )
    .await;
    assert_eq!(p.me().await["streak_days"], 0);
    let f = p.play(s1, 5).await;
    assert_eq!(f["streak_days"], 1);
    assert_eq!(f["shields_spent"], 0);
    assert_eq!(f["streak_shields"], 1);
    assert!(p.me().await["shield_used_notice"].is_null());
    // Two missed days with two shields: both are spent.
    p.exec(
        "UPDATE users SET streak_days = 5, last_active_date = (now() AT TIME ZONE 'UTC')::date - 3,
                streak_shields = 2 WHERE id = $1",
    )
    .await;
    let f = p.play(s1, 5).await;
    assert_eq!(
        (f["streak_days"].clone(), f["shields_spent"].clone()),
        (json!(6), json!(2))
    );
    assert_eq!(f["streak_shields"], 0);
}

/// Racing finishes after a missed day: the shield is spent once.
#[tokio::test]
async fn a_shield_is_never_spent_twice() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    let a = p.start(s1, 10, 5).await;
    let b = p.start(s1, 10, 5).await;
    let c = p.start(s1, 10, 5).await;
    p.exec(
        "UPDATE users SET streak_days = 3, last_active_date = (now() AT TIME ZONE 'UTC')::date - 2,
                streak_shields = 2 WHERE id = $1",
    )
    .await;
    let (x, y, z) = tokio::join!(p.finish(a), p.finish(b), p.finish(c));
    let spent: i64 = [&x, &y, &z]
        .iter()
        .map(|f| f["shields_spent"].as_i64().unwrap())
        .sum();
    assert_eq!(spent, 1);
    let user = p.me().await;
    assert_eq!(user["streak_shields"], 1);
    assert_eq!(user["streak_days"], 4);
}

// ------------------------------------------------------------------ history, export, delete

#[tokio::test]
async fn weekly_history_lists_eight_weeks() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    let week = super::week_start(today());
    let last = week - Days::new(7);
    sqlx::query(
        "INSERT INTO weekly_goals (user_id, week_start, sessions, stars, goal_kind, goal_target,
                                   reached_at, reached_kind, reached_target, bonus_xp)
         VALUES ($1, $2, 6, 2, 'sessions', 5, now(), 'sessions', 5, 30)",
    )
    .bind(p.id)
    .bind(last)
    .execute(&pool)
    .await
    .unwrap();
    p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    p.play(s1, 5).await;
    let (s, v) = p.call("GET", "/api/me/weekly-history", None).await;
    assert_eq!(s, StatusCode::OK);
    let weeks = v["weeks"].as_array().unwrap();
    assert_eq!(weeks.len(), 8);
    assert_eq!(
        weeks[7],
        json!({"week_start": week.to_string(), "goal": {"kind": "sessions", "target": 3},
               "value": 1, "reached": false})
    );
    assert_eq!(
        weeks[6],
        json!({"week_start": last.to_string(), "goal": {"kind": "sessions", "target": 5},
               "value": 6, "reached": true})
    );
    assert!(weeks[0]["goal"].is_null());
    // Last week's progress is not this week's.
    assert_eq!(p.me().await["weekly_progress"]["value"], 1);
}

#[tokio::test]
async fn export_and_delete_cover_the_weekly_data() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (s1, _) = skills(&pool).await;
    p.set_goal(json!({"kind": "sessions", "target": 3})).await;
    for _ in 0..3 {
        p.play(s1, 5).await;
    }
    p.exec("UPDATE users SET shield_used_notice = 4 WHERE id = $1")
        .await;
    let (s, v) = p.call("GET", "/api/me/export", None).await;
    assert_eq!(s, StatusCode::OK);
    let w = &v["weekly_goals"];
    assert_eq!(w["goal"], json!({"kind": "sessions", "target": 3}));
    assert_eq!(w["streak_shields"], 1);
    assert_eq!(w["shield_used_notice"], 4);
    let weeks = w["weeks"].as_array().unwrap();
    assert_eq!(weeks.len(), 1);
    assert_eq!(weeks[0]["week_start"], monday());
    assert_eq!(weeks[0]["sessions"], 3);
    assert_eq!(weeks[0]["bonus_xp"], 30);
    assert!(weeks[0]["reached_at"].is_string());
    let sources: Vec<&str> = v["xp_history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["source"].as_str().unwrap())
        .collect();
    assert_eq!(sources.iter().filter(|s| **s == "weekly_goal").count(), 1);
    assert_eq!(sources.iter().filter(|s| **s == "practice").count(), 3);

    let (s, v) = p
        .call(
            "DELETE",
            "/api/me",
            Some(json!({"password": PASSWORD, "confirm": p.username})),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM weekly_goals WHERE user_id = $1")
            .await,
        0
    );
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM xp_events WHERE user_id = $1")
            .await,
        0
    );
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM users WHERE id = $1").await,
        0
    );
}
