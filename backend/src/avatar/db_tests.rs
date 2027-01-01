//! Avatars & cosmetics (cycle 40) against a real Postgres: PATCH validation, the toast exactly
//! once (also with concurrent finishes), every payload carrying the avatar, export/delete and
//! the migration backfill. Skipped without `TEST_DATABASE_URL` (CI sets it and
//! `REQUIRE_DB_TESTS`), like the other database tests.

use super::{unlocked_parts, Avatar, PART_LOCKED, PART_UNKNOWN};
use crate::{config::Config, routes::router, state::AppState, weekly::db_tests::test_pool};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use sqlx::PgPool;
use std::collections::HashSet;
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

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(method).uri(uri);
    if !cookie.is_empty() {
        b = b.header(header::COOKIE, cookie);
    }
    if body.is_some() {
        b = b.header(header::CONTENT_TYPE, "application/json");
    }
    let req = b
        .body(body.map_or(Body::empty(), |v| Body::from(v.to_string())))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let v = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, v)
}

struct Player {
    app: Router,
    pool: PgPool,
    id: i64,
    name: String,
    cookie: String,
}

impl Player {
    async fn new(pool: &PgPool) -> Player {
        let name = format!("a40_{}", &Uuid::new_v4().simple().to_string()[..12]);
        let hash = crate::auth::hash_password_blocking("secret123").unwrap();
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO users (email, username, password_hash) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(format!("{name}@example.com"))
        .bind(&name)
        .bind(hash)
        .fetch_one(pool)
        .await
        .unwrap();
        let token = crate::auth::create_session(pool, id).await.unwrap();
        Player {
            app: app(pool),
            pool: pool.clone(),
            id,
            name,
            cookie: format!("mc_session={token}"),
        }
    }

    async fn call(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        send(&self.app, method, uri, &self.cookie, body).await
    }

    async fn ok(&self, method: &str, uri: &str, body: Option<Value>) -> Value {
        let (s, v) = self.call(method, uri, body).await;
        assert!(s.is_success(), "{method} {uri}: {s} {v}");
        v
    }

    async fn me(&self) -> Value {
        self.ok("GET", "/api/auth/me", None).await["user"].clone()
    }

    async fn badges(&self, keys: &[&str]) {
        sqlx::query(
            "INSERT INTO user_badges (user_id, badge_key) SELECT $1, k FROM UNNEST($2::TEXT[]) k
             ON CONFLICT DO NOTHING",
        )
        .bind(self.id)
        .bind(keys.iter().map(|k| k.to_string()).collect::<Vec<_>>())
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn start(&self) -> Uuid {
        let skill = first_skill(&self.pool).await;
        let v = self
            .ok("POST", &format!("/api/skills/{skill}/sessions"), None)
            .await;
        let id: Uuid = v["session_id"].as_str().unwrap().parse().unwrap();
        sqlx::query(
            "UPDATE session_questions SET user_answer = answer, correct = true, answered_at = now()
             WHERE session_id = $1",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn finish(&self, id: Uuid) -> Value {
        self.ok("POST", &format!("/api/sessions/{id}/finish"), None)
            .await
    }

    async fn cosmetics(&self) -> HashSet<String> {
        sqlx::query_scalar::<_, String>("SELECT part_id FROM user_cosmetics WHERE user_id = $1")
            .bind(self.id)
            .fetch_all(&self.pool)
            .await
            .unwrap()
            .into_iter()
            .collect()
    }
}

async fn first_skill(pool: &PgPool) -> i32 {
    sqlx::query_scalar(
        "SELECT s.id FROM skills s JOIN worlds w ON w.id = s.world_id ORDER BY w.ord, s.ord LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

fn look(accessory: &str, background: &str, frame: &str) -> Value {
    json!({"face": "tone_5", "hair": "afro", "hair_color": "pink", "eyes": "wink",
           "mouth": "grin", "accessory": accessory, "background": background, "frame": frame})
}

#[tokio::test]
async fn patch_validates_parts_and_unlocks() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    // An existing player without a stored avatar gets the id-derived default.
    assert_eq!(p.me().await["avatar"], Avatar::default_for(p.id).to_json());

    let free = look("bow", "night", "none");
    let v = p
        .ok("PATCH", "/api/me", Some(json!({"avatar": free})))
        .await;
    assert_eq!(v["user"]["avatar"], free);
    assert_eq!(p.me().await["avatar"], free);

    let bad = |a: Value| json!({"avatar": a, "locale": "gl"});
    for (body, msg) in [
        (bad(look("Crown", "night", "none")), PART_UNKNOWN),
        (bad(look("bow", "planet_mars", "none")), PART_UNKNOWN),
        (bad(look("crown", "night", "none")), PART_LOCKED),
        (bad(look("bow", "planet_numbers", "none")), PART_LOCKED),
        (bad(look("bow", "night", "gold")), PART_LOCKED),
        (bad(look("star_clip", "night", "none")), PART_LOCKED),
    ] {
        let (s, v) = p.call("PATCH", "/api/me", Some(body)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
        assert_eq!(v["error"], "validation_error");
        assert_eq!(v["message"], msg);
    }
    for body in [
        json!({"avatar": {"face": "tone_1"}}),
        json!({"avatar": "crown"}),
        json!({"avatar": {"face": "tone_1", "hair": "afro", "hair_color": "pink", "eyes": "wink",
               "mouth": "grin", "accessory": "bow", "background": "sky", "frame": "none",
               "hat": "x"}}),
    ] {
        let (s, v) = p.call("PATCH", "/api/me", Some(body)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
        assert_eq!(v["error"], "validation_error");
    }
    // Nothing changed, the locale of the rejected PATCHes neither.
    let me = p.me().await;
    assert_eq!(me["avatar"], free);
    assert_eq!(me["locale"], "en");

    // Earning the badges unlocks the parts.
    p.badges(&["streak_7", "level_10", "world_complete_1"])
        .await;
    let full = look("star_clip", "planet_numbers", "gold");
    let v = p
        .ok("PATCH", "/api/me", Some(json!({"avatar": full})))
        .await;
    assert_eq!(v["user"]["avatar"], full);
    // null goes back to the default.
    let v = p
        .ok("PATCH", "/api/me", Some(json!({"avatar": null})))
        .await;
    assert_eq!(v["user"]["avatar"], Avatar::default_for(p.id).to_json());

    // The catalogue endpoint shows the state.
    let parts = p.ok("GET", "/api/me/avatar-parts", None).await;
    let find = |cat: &str, id: &str| {
        parts["categories"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == cat)
            .unwrap()["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(find("accessory", "star_clip")["unlocked"], true);
    assert_eq!(find("accessory", "crown")["unlocked"], false);
    assert_eq!(
        find("accessory", "crown")["progress"],
        json!({"current": 1, "target": 3})
    );
    assert_eq!(find("frame", "gold")["unlocked"], true);
    assert_eq!(parts["avatar"], Avatar::default_for(p.id).to_json());
}

#[tokio::test]
async fn new_players_get_a_stored_random_avatar() {
    let pool = pool_or_skip!();
    let app = app(&pool);
    let name = format!("a40r_{}", &Uuid::new_v4().simple().to_string()[..10]);
    let req = Request::post("/api/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-real-ip", format!("10.40.{}.1", rand::random::<u8>()))
        .body(Body::from(
            json!({"email": format!("{name}@example.com"), "username": name,
                   "password": "secret123"})
            .to_string(),
        ))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let v: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    let stored: Option<Value> =
        sqlx::query_scalar("SELECT avatar FROM users WHERE lower(username) = lower($1)")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    let stored = stored.expect("stored at registration");
    assert_eq!(v["user"]["avatar"], stored);
    let a: Avatar = serde_json::from_value(stored).unwrap();
    assert!(a.validate(&HashSet::new()).is_ok());
    assert_eq!(a.frame, "none");
}

#[tokio::test]
async fn each_unlock_is_announced_exactly_once() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let s = p.start().await;
    assert_eq!(p.finish(s).await["new_cosmetics"], json!([]));
    // A badge earned elsewhere (here: inserted) is announced by the next finish, once.
    p.badges(&["streak_7"]).await;
    let s = p.start().await;
    assert_eq!(p.finish(s).await["new_cosmetics"], json!(["star_clip"]));
    let s = p.start().await;
    assert_eq!(p.finish(s).await["new_cosmetics"], json!([]));

    // Two concurrent finishes: exactly one announces the new unlocks.
    p.badges(&["level_10", "world_complete_1"]).await;
    let (a, b) = (p.start().await, p.start().await);
    let (ra, rb) = tokio::join!(p.finish(a), p.finish(b));
    let mut lists = [ra["new_cosmetics"].clone(), rb["new_cosmetics"].clone()];
    lists.sort_by_key(|l| l.as_array().unwrap().len());
    assert_eq!(lists[0], json!([]));
    assert_eq!(lists[1], json!(["planet_numbers", "gold"]));
    assert_eq!(
        p.cosmetics().await,
        ["star_clip", "planet_numbers", "gold"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    );
}

#[tokio::test]
async fn every_user_payload_carries_the_avatar() {
    let pool = pool_or_skip!();
    let (ana, bea, cid) = (
        Player::new(&pool).await,
        Player::new(&pool).await,
        Player::new(&pool).await,
    );
    let bea_look = look("cap", "rose", "none");
    bea.ok("PATCH", "/api/me", Some(json!({"avatar": bea_look})))
        .await;
    let ana_default = Avatar::default_for(ana.id).to_json();
    let cid_default = Avatar::default_for(cid.id).to_json();

    // Friend requests: outgoing (create + list) and incoming.
    let v = ana
        .ok(
            "POST",
            "/api/friends/requests",
            Some(json!({"username": bea.name})),
        )
        .await;
    assert_eq!(v["request"]["avatar"], bea_look);
    let v = ana.ok("GET", "/api/friends/requests", None).await;
    assert_eq!(v["outgoing"][0]["avatar"], bea_look);
    let v = bea.ok("GET", "/api/friends/requests", None).await;
    assert_eq!(v["incoming"][0]["avatar"], ana_default);
    let id = v["incoming"][0]["id"].as_i64().unwrap();
    let v = bea
        .ok("POST", &format!("/api/friends/requests/{id}/accept"), None)
        .await;
    assert_eq!(v["friend"]["avatar"], ana_default);
    let v = ana.ok("GET", "/api/friends", None).await;
    assert_eq!(v[0]["avatar"], bea_look);

    // Leaderboards (friends scope lists everybody in the circle, also at 0 XP).
    for period in ["week", "all"] {
        let v = ana
            .ok(
                "GET",
                &format!("/api/leaderboard?period={period}&scope=friends"),
                None,
            )
            .await;
        let entries = v["entries"].as_array().unwrap();
        let of = |n: &str| entries.iter().find(|e| e["username"] == n).unwrap()["avatar"].clone();
        assert_eq!(of(&bea.name), bea_look, "{period}");
        assert_eq!(of(&ana.name), ana_default, "{period}");
    }
    // Global scope: lots of XP this week so bea is surely in the top 50 of the shared test DB.
    sqlx::query("INSERT INTO xp_events (user_id, amount, created_at) VALUES ($1, 5000000, now())")
        .bind(bea.id)
        .execute(&pool)
        .await
        .unwrap();
    // Hidden there until they choose to appear (cycle 57).
    sqlx::query("UPDATE users SET xp = xp + 5000000, show_on_leaderboard = TRUE WHERE id = $1")
        .bind(bea.id)
        .execute(&pool)
        .await
        .unwrap();
    let v = ana.ok("GET", "/api/leaderboard?period=week", None).await;
    let e = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["username"] == bea.name.as_str())
        .expect("bea on the global board")
        .clone();
    assert_eq!(e["avatar"], bea_look);

    // Duels: the friend's avatar on both sides.
    let skill = first_skill(&pool).await;
    let v = ana
        .ok(
            "POST",
            "/api/duels",
            Some(json!({"friend": bea.name, "skill_id": skill})),
        )
        .await;
    assert_eq!(v["duel"]["friend"]["avatar"], bea_look);
    let v = bea.ok("GET", "/api/duels", None).await;
    assert_eq!(v["duels"][0]["friend"]["avatar"], ana_default);

    // The teacher's class roster.
    sqlx::query("UPDATE users SET is_teacher = true WHERE id = $1")
        .bind(cid.id)
        .execute(&pool)
        .await
        .unwrap();
    let v = cid
        .ok(
            "POST",
            "/api/teacher/classes",
            Some(json!({"name": "Avatar 40"})),
        )
        .await;
    let class_id = v["class"]["id"].as_i64().unwrap();
    let code = v["class"]["join_code"].as_str().unwrap().to_string();
    let v = bea
        .ok("POST", "/api/classes/preview", Some(json!({"code": code})))
        .await;
    assert!(v["shared"].as_array().unwrap().contains(&json!("avatar")));
    bea.ok(
        "POST",
        "/api/classes/join",
        Some(json!({"code": code, "accept_privacy": true})),
    )
    .await;
    let v = cid
        .ok("GET", &format!("/api/teacher/classes/{class_id}"), None)
        .await;
    assert_eq!(v["pupils"][0]["username"], bea.name.as_str());
    assert_eq!(v["pupils"][0]["avatar"], bea_look);
    assert_eq!(cid.me().await["avatar"], cid_default);
}

#[tokio::test]
async fn export_and_delete() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let v = p.ok("GET", "/api/me/export", None).await;
    assert_eq!(
        v["avatar"],
        json!({"avatar": Avatar::default_for(p.id).to_json(), "is_default": true,
               "unlocked": []})
    );
    p.badges(&["level_10"]).await;
    let s = p.start().await;
    assert_eq!(p.finish(s).await["new_cosmetics"], json!(["gold"]));
    let chosen = look("none", "sky", "gold");
    p.ok("PATCH", "/api/me", Some(json!({"avatar": chosen})))
        .await;
    let v = p.ok("GET", "/api/me/export", None).await;
    assert_eq!(v["avatar"]["avatar"], chosen);
    assert_eq!(v["avatar"]["is_default"], false);
    assert_eq!(v["avatar"]["unlocked"][0]["id"], "gold");
    assert!(v["avatar"]["unlocked"][0]["announced_at"].is_string());

    let (s, v) = p
        .call(
            "DELETE",
            "/api/me",
            Some(json!({"password": "secret123", "confirm": p.name})),
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    assert!(p.cosmetics().await.is_empty());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(p.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Migration 0018's silent backfill gives existing players exactly what the Rust rules say.
/// (Run scoped to this player: other tests share the database.)
#[tokio::test]
async fn migration_backfill_matches_the_rules() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let keys = [
        "world_complete_1",
        "world_complete_4",
        "world_complete_16",
        "streak_7",
        "level_5",
        "first_session",
        "sessions_10",
        "mastery_world_1",
    ];
    p.badges(&keys).await;
    let m = include_str!("../../migrations/0018_avatars.sql");
    let insert = &m[m.find("INSERT INTO user_cosmetics").unwrap()..];
    let scoped = format!(
        "WITH mine AS (SELECT * FROM user_badges WHERE user_id = {}) {}",
        p.id,
        insert.replace("FROM user_badges", "FROM mine")
    );
    sqlx::raw_sql(&scoped).execute(&pool).await.unwrap();
    let earned: HashSet<String> = keys.iter().map(|k| k.to_string()).collect();
    let want: HashSet<String> = unlocked_parts(&earned)
        .into_iter()
        .map(str::to_string)
        .collect();
    assert_eq!(
        want,
        [
            "crown",
            "star_clip",
            "planet_numbers",
            "planet_fractions_decimals",
            "planet_logic_matrices"
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    );
    assert_eq!(p.cosmetics().await, want);
    // 10 badges → headphones, also through the SQL; idempotent.
    p.badges(&["stars_10", "level_10"]).await;
    sqlx::raw_sql(&scoped).execute(&pool).await.unwrap();
    sqlx::raw_sql(&scoped).execute(&pool).await.unwrap();
    let mut earned = earned;
    earned.extend(["stars_10".to_string(), "level_10".to_string()]);
    let want: HashSet<String> = unlocked_parts(&earned)
        .into_iter()
        .map(str::to_string)
        .collect();
    assert!(want.contains("headphones") && want.contains("gold"));
    assert_eq!(p.cosmetics().await, want);
}
