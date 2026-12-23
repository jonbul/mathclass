//! Offline practice against a real Postgres (cycle 41): pack, sync, grading, anti-farming,
//! streak, weekly goal, export and delete — through the whole API stack.
//! Run when `TEST_DATABASE_URL` is set (see `weekly/db_tests.rs`).

use super::{expires_at, Signed};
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
use chrono::{DateTime, Days, Duration, NaiveDate, SubsecRound, Utc};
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

const PASSWORD: &str = "secret123";
const KEY: &[u8] = b"test-offline-secret-0123456789abcdef";

struct Player {
    app: Router,
    pool: PgPool,
    id: i64,
    username: String,
    cookie: String,
}

impl Player {
    async fn new(pool: &PgPool) -> Player {
        Self::with_limits(pool, RateLimits::DEFAULT).await
    }

    async fn with_limits(pool: &PgPool, rate_limits: RateLimits) -> Player {
        let username = format!("o41_{}", &Uuid::new_v4().simple().to_string()[..12]);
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
            rate_limits,
            offline_secret: KEY.to_vec(),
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

    async fn pack(&self) -> Value {
        let (s, v) = self.call("POST", "/api/offline/pack", None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    async fn sync(&self, pack_id: &Value, results: Vec<Value>) -> (StatusCode, Value) {
        self.call(
            "POST",
            "/api/offline/sync",
            Some(json!({"pack_id": pack_id, "results": results})),
        )
        .await
    }

    /// Syncs one result and returns its entry.
    async fn sync_one(&self, pack_id: &Value, result: Value) -> Value {
        let (s, v) = self.sync(pack_id, vec![result]).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["results"][0].clone()
    }

    async fn me(&self) -> Value {
        let (s, v) = self.call("GET", "/api/auth/me", None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v["user"].clone()
    }

    async fn scalar(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql)
            .bind(self.id)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
}

/// The stored answers of an offline session, in index order.
async fn stored_answers(pool: &PgPool, session: &Value) -> Vec<(String, String)> {
    let id: Uuid = session["offline_session_id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, answer FROM offline_questions WHERE offline_session_id = $1 ORDER BY idx",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    rows.into_iter().map(|(i, a)| (i.to_string(), a)).collect()
}

/// A result for `session`: the first `right` answers right, the rest wrong ("999999"), played
/// from `finished - 30 s` to `finished`.
async fn result(pool: &PgPool, session: &Value, right: usize, finished: DateTime<Utc>) -> Value {
    let answers: Vec<Value> = stored_answers(pool, session)
        .await
        .into_iter()
        .enumerate()
        .map(|(i, (id, a))| {
            let given = if i < right { a } else { "999999".to_string() };
            json!({"question_id": id, "answer": given})
        })
        .collect();
    json!({
        "offline_session_id": session["offline_session_id"],
        "signature": session["signature"],
        "started_at": finished - Duration::seconds(30),
        "finished_at": finished,
        "answers": answers,
    })
}

/// Moves a pack's issue time back by `days` and re-signs its sessions (as the server would
/// have signed them then).
async fn age_pack(p: &Player, pack: &mut Value, days: i64) {
    let pack_id: Uuid = pack["pack_id"].as_str().unwrap().parse().unwrap();
    let issued: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE offline_packs SET created_at = created_at - make_interval(days => $2),
                expires_at = expires_at - make_interval(days => $2)
         WHERE id = $1 RETURNING created_at",
    )
    .bind(pack_id)
    .bind(days as i32)
    .fetch_one(&p.pool)
    .await
    .unwrap();
    for s in pack["sessions"].as_array_mut().unwrap() {
        let sid: Uuid = s["offline_session_id"].as_str().unwrap().parse().unwrap();
        let qids: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM offline_questions WHERE offline_session_id = $1 ORDER BY idx",
        )
        .bind(sid)
        .fetch_all(&p.pool)
        .await
        .unwrap();
        s["signature"] = json!(Signed {
            offline_session_id: sid,
            pack_id,
            user_id: p.id,
            skill_id: s["skill_id"].as_i64().unwrap() as i32,
            expires_at: expires_at(issued),
            question_ids: &qids,
        }
        .sign(KEY));
    }
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

fn first(pack: &Value) -> Value {
    pack["sessions"][0].clone()
}

fn keys_in(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                out.push(k.clone());
                keys_in(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| keys_in(x, out)),
        _ => {}
    }
}

// ------------------------------------------------------------------ pack

#[tokio::test]
async fn pack_has_signed_sessions_without_answers() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let pack = p.pack().await;
    let sessions = pack["sessions"].as_array().unwrap();
    // A new player has one unlocked skill: its 3 sessions.
    assert_eq!(sessions.len(), 3, "{pack}");
    assert!(serde_json::to_vec(&pack["sessions"]).unwrap().len() <= super::PACK_MAX_BYTES);
    assert_eq!(pack["min_ms_per_answer"], 1000);
    let issued: DateTime<Utc> = serde_json::from_value(pack["issued_at"].clone()).unwrap();
    let expires: DateTime<Utc> = serde_json::from_value(pack["expires_at"].clone()).unwrap();
    let until: DateTime<Utc> = serde_json::from_value(pack["sync_until"].clone()).unwrap();
    assert_eq!(expires - issued, Duration::days(7));
    assert_eq!(until - expires, Duration::days(7));
    let mut keys = Vec::new();
    keys_in(&pack, &mut keys);
    for banned in [
        "answer",
        "correct_answer",
        "explanation",
        "diagnosis",
        "tolerance",
        "lowest_terms",
        "correct",
    ] {
        assert!(!keys.iter().any(|k| k == banned), "{banned} in the pack");
    }
    for s in sessions {
        assert_eq!(s["total"], 10);
        assert_eq!(s["questions"].as_array().unwrap().len(), 10);
        assert_eq!(s["signature"].as_str().unwrap().len(), 64);
        let q = &s["questions"][0];
        for k in ["id", "index", "kind", "input", "prompt", "expression"] {
            assert!(q.get(k).is_some(), "{k}");
        }
        // The answers are stored server-side, for the same question ids.
        let stored = stored_answers(&pool, s).await;
        assert_eq!(stored.len(), 10);
        for (i, (id, _)) in stored.iter().enumerate() {
            assert_eq!(s["questions"][i]["id"], json!(id));
        }
    }
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM offline_sessions WHERE user_id = $1")
            .await,
        3
    );
    // Nothing is credited or started by a pack.
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM practice_sessions WHERE user_id = $1")
            .await,
        0
    );
    // A locked or unknown skill.
    let locked: i32 = sqlx::query_scalar(
        "SELECT s.id FROM skills s JOIN worlds w ON w.id = s.world_id
         ORDER BY w.ord DESC, s.ord DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, _) = p
        .call(
            "POST",
            &format!("/api/offline/pack?skill_id={locked}"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = p
        .call("POST", "/api/offline/pack?skill_id=99999999", None)
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // Only the 5 newest packs are kept.
    for _ in 0..5 {
        p.pack().await;
    }
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM offline_packs WHERE user_id = $1")
            .await,
        5
    );
}

#[tokio::test]
async fn pack_requests_are_rate_limited() {
    let pool = pool_or_skip!();
    let mut limits = RateLimits::DEFAULT;
    limits.offline_pack = Limit {
        max: 2,
        window: std::time::Duration::from_secs(3600),
    };
    let p = Player::with_limits(&pool, limits).await;
    p.pack().await;
    p.pack().await;
    let (s, v) = p.call("POST", "/api/offline/pack", None).await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert_eq!(v["error"], "rate_limited");
    // Unauthenticated: 401.
    let req = Request::builder()
        .method("POST")
        .uri("/api/offline/pack")
        .body(Body::empty())
        .unwrap();
    let res = p.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

// ------------------------------------------------------------------ grading

#[tokio::test]
async fn sync_grades_by_the_stored_questions() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let pack = p.pack().await;
    let s = first(&pack);
    let finished = Utc::now() - Duration::minutes(1);
    let mut r = result(&pool, &s, 8, finished).await;
    // One malformed answer (graded wrong, never a rejection) and the client's own "correct"
    // flags are ignored (nothing but the answer text is read).
    r["answers"][9]["answer"] = json!("abc");
    r["answers"][0]["correct"] = json!(true);
    let out = p.sync_one(&pack["pack_id"], r).await;
    assert_eq!(out["status"], "credited", "{out}");
    assert!(out["error"].is_null());
    assert_eq!(out["backdated"], true);
    assert_eq!(out["skill_id"], s["skill_id"]);
    let res = &out["result"];
    assert_eq!(res["kind"], "practice");
    assert_eq!(res["correct_count"], 8);
    assert_eq!(res["total"], 10);
    assert_eq!(res["stars"], 2);
    assert_eq!(res["xp_gained"], 80);
    assert_eq!(res["new_record"], false);
    assert_eq!(res["duration_ms"], 30_000);
    assert_eq!(res["streak_days"], 1);
    assert_eq!(res["credited_on"], json!(finished.date_naive()));
    assert!(res["new_cosmetics"].is_array());
    assert!(res["new_badges"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["key"] == "first_session"));
    // The review: a finished practice session with the correct answers, same question ids.
    let sid = out["session_id"].as_str().unwrap();
    let (st, rv) = p
        .call("GET", &format!("/api/sessions/{sid}/review"), None)
        .await;
    assert_eq!(st, StatusCode::OK, "{rv}");
    assert_eq!(rv["finished"], true);
    assert_eq!(rv["kind"], "practice");
    assert_eq!(rv["answered"], 10);
    assert_eq!(rv["correct_count"], 8);
    let stored = stored_answers(&pool, &s).await;
    for (i, q) in rv["questions"].as_array().unwrap().iter().enumerate() {
        assert_eq!(q["id"], json!(stored[i].0));
        assert_eq!(q["correct_answer"], json!(stored[i].1));
        assert_eq!(q["correct"], i < 8);
    }
    assert_eq!(rv["questions"][9]["your_answer"], "abc");
    // Stars and XP like online; no best time from the device clock.
    let me = p.me().await;
    assert_eq!(me["xp"], 80);
    let (stars, best): (i16, Option<i64>) = sqlx::query_as(
        "SELECT stars, best_time_ms FROM skill_progress WHERE user_id = $1 AND skill_id = $2",
    )
    .bind(p.id)
    .bind(s["skill_id"].as_i64().unwrap() as i32)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((stars, best), (2, None));
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM practice_sessions WHERE user_id = $1 AND offline")
            .await,
        1
    );
    // The best-time backfill ignores offline sessions too.
    crate::progress::backfill_best_times(&pool).await.unwrap();
    assert_eq!(
        p.scalar(
            "SELECT COUNT(*) FROM skill_progress WHERE user_id = $1 AND best_time_ms IS NOT NULL"
        )
        .await,
        0
    );
    // The wrong answers feed "Fix my mistakes".
    let (st, m) = p.call("GET", "/api/mistakes", None).await;
    assert_eq!(st, StatusCode::OK, "{m}");
    assert!(!m["topics"].as_array().unwrap().is_empty(), "{m}");

    // A replay of the same skill from the same pack is graded normally (no new stars).
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &pack["sessions"][1], 5, finished).await,
        )
        .await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["result"]["stars"], 0);
    assert_eq!(out["result"]["xp_gained"], 50);
    // Partly answered (unanswered left out) and empty answers.
    let mut r = result(&pool, &pack["sessions"][2], 10, finished).await;
    let kept = r["answers"][0].clone();
    let blank = json!({"question_id": r["answers"][1]["question_id"].clone(), "answer": ""});
    r["answers"] = json!([kept, blank]);
    let out = p.sync_one(&pack["pack_id"], r).await;
    assert_eq!(out["result"]["correct_count"], 1);
    let sid = out["session_id"].as_str().unwrap();
    let (_, rv) = p
        .call("GET", &format!("/api/sessions/{sid}/review"), None)
        .await;
    assert_eq!(rv["answered"], 1);
}

// ------------------------------------------------------------------ integrity

#[tokio::test]
async fn tampered_sessions_are_rejected() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let pack = p.pack().await;
    let s0 = first(&pack);
    let s1 = pack["sessions"][1].clone();
    let finished = Utc::now() - Duration::minutes(1);
    let good = result(&pool, &s0, 10, finished).await;
    // Flipped signature character; another session's signature; garbage.
    let sig = s0["signature"].as_str().unwrap();
    let flipped = format!(
        "{}{}",
        if sig.starts_with('a') { "b" } else { "a" },
        &sig[1..]
    );
    for bad in [json!(flipped), s1["signature"].clone(), json!("nothex")] {
        let mut r = good.clone();
        r["signature"] = bad;
        let out = p.sync_one(&pack["pack_id"], r).await;
        assert_eq!(
            (out["status"].as_str(), out["error"].as_str()),
            (Some("rejected"), Some("bad_signature")),
            "{out}"
        );
        assert!(out["result"].is_null());
    }
    // Answers for questions of another session.
    let mut r = good.clone();
    r["answers"] = result(&pool, &s1, 10, finished).await["answers"].clone();
    let out = p.sync_one(&pack["pack_id"], r).await;
    assert_eq!(out["error"], "invalid_answers", "{out}");
    // Nothing was credited by any of these.
    assert_eq!(p.me().await["xp"], 0);
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM practice_sessions WHERE user_id = $1")
            .await,
        0
    );
    // Unknown session id, malformed id, bad request shapes.
    let mut r = good.clone();
    r["offline_session_id"] = json!(Uuid::new_v4());
    assert_eq!(
        p.sync_one(&pack["pack_id"], r).await["error"],
        "unknown_session"
    );
    let mut r = good.clone();
    r["offline_session_id"] = json!("nope");
    assert_eq!(
        p.sync_one(&pack["pack_id"], r).await["error"],
        "unknown_session"
    );
    let (st, _) = p.sync(&pack["pack_id"], vec![]).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = p
        .sync(&pack["pack_id"], vec![good.clone(), good.clone()])
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = p.sync(&json!(Uuid::new_v4()), vec![good.clone()]).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    // The untampered result still works afterwards.
    let out = p.sync_one(&pack["pack_id"], good).await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["result"]["correct_count"], 10);
}

#[tokio::test]
async fn foreign_sessions_are_rejected() {
    let pool = pool_or_skip!();
    let a = Player::new(&pool).await;
    let b = Player::new(&pool).await;
    let pack_a = a.pack().await;
    let pack_b = b.pack().await;
    let r = result(
        &pool,
        &first(&pack_a),
        10,
        Utc::now() - Duration::minutes(1),
    )
    .await;
    // B with A's pack: not found.
    let (st, v) = b.sync(&pack_a["pack_id"], vec![r.clone()]).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "{v}");
    // B with B's pack but A's session: unknown.
    let out = b.sync_one(&pack_b["pack_id"], r.clone()).await;
    assert_eq!(out["error"], "unknown_session");
    assert_eq!(b.me().await["xp"], 0);
    // A's own sync is unaffected.
    assert_eq!(
        a.sync_one(&pack_a["pack_id"], r).await["status"],
        "credited"
    );
}

#[tokio::test]
async fn a_session_is_credited_once_even_when_syncs_race() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let pack = p.pack().await;
    let r = result(&pool, &first(&pack), 10, Utc::now() - Duration::minutes(1)).await;
    let (x, y) = tokio::join!(
        p.sync(&pack["pack_id"], vec![r.clone()]),
        p.sync(&pack["pack_id"], vec![r.clone()])
    );
    assert_eq!((x.0, y.0), (StatusCode::OK, StatusCode::OK));
    let mut statuses = vec![
        x.1["results"][0]["status"].as_str().unwrap().to_string(),
        y.1["results"][0]["status"].as_str().unwrap().to_string(),
    ];
    statuses.sort();
    assert_eq!(statuses, ["credited", "rejected"], "{} {}", x.1, y.1);
    let (ok, dup) = if x.1["results"][0]["status"] == "credited" {
        (&x.1, &y.1)
    } else {
        (&y.1, &x.1)
    };
    assert_eq!(dup["results"][0]["error"], "already_synced");
    assert_eq!(
        dup["results"][0]["session_id"],
        ok["results"][0]["session_id"]
    );
    // XP once: 10 × 10 + 20 bonus.
    assert_eq!(p.me().await["xp"], 120);
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM xp_events WHERE user_id = $1 AND session_id IS NOT NULL")
            .await,
        1
    );
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM practice_sessions WHERE user_id = $1")
            .await,
        1
    );
    // A later, sequential double sync is rejected too.
    let out = p.sync_one(&pack["pack_id"], r).await;
    assert_eq!(out["error"], "already_synced");
    assert_eq!(out["session_id"], ok["results"][0]["session_id"]);
    assert_eq!(p.me().await["xp"], 120);
}

#[tokio::test]
async fn expired_and_implausible_results_are_rejected() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let now = Utc::now();
    let mut pack = p.pack().await;
    let s = first(&pack);
    let reject = |v: &Value, code: &str| {
        assert_eq!(
            (v["status"].as_str(), v["error"].as_str()),
            (Some("rejected"), Some(code)),
            "{v}"
        );
    };
    // Finished before started.
    let mut r = result(&pool, &s, 10, now - Duration::minutes(1)).await;
    r["started_at"] = json!(now);
    reject(&p.sync_one(&pack["pack_id"], r).await, "implausible_timing");
    // Too fast: 10 answers in 5 s.
    let mut r = result(&pool, &s, 10, now - Duration::minutes(1)).await;
    r["started_at"] = json!(now - Duration::minutes(1) - Duration::seconds(5));
    reject(&p.sync_one(&pack["pack_id"], r).await, "implausible_timing");
    // In the future.
    let r = result(&pool, &s, 10, now + Duration::hours(1)).await;
    reject(&p.sync_one(&pack["pack_id"], r).await, "implausible_timing");
    // Started before the pack was issued.
    let mut r = result(&pool, &s, 10, now - Duration::minutes(1)).await;
    r["started_at"] = json!(now - Duration::hours(2));
    reject(&p.sync_one(&pack["pack_id"], r).await, "implausible_timing");

    // Played after the pack expired: issued 8 days ago, finished 1 hour ago.
    age_pack(&p, &mut pack, 8).await;
    let s = first(&pack);
    let r = result(&pool, &s, 10, now - Duration::hours(1)).await;
    reject(&p.sync_one(&pack["pack_id"], r).await, "expired");
    // Synced after sync_until: issued 16 days ago (finished 14 days ago, inside the window).
    age_pack(&p, &mut pack, 8).await;
    let s = first(&pack);
    let r = result(&pool, &s, 10, now - Duration::days(14)).await;
    reject(&p.sync_one(&pack["pack_id"], r.clone()).await, "expired");
    // None of them credited anything.
    assert_eq!(p.me().await["xp"], 0);
    assert_eq!(
        p.scalar(
            "SELECT COUNT(*) FROM offline_sessions WHERE user_id = $1 AND synced_at IS NOT NULL"
        )
        .await,
        0
    );
    // The hourly purge removes packs 1 day past sync_until.
    assert!(super::purge_expired(&pool).await.unwrap() >= 1);
    assert_eq!(
        p.scalar("SELECT COUNT(*) FROM offline_packs WHERE user_id = $1")
            .await,
        0
    );
    let (st, _) = p.sync(&pack["pack_id"], vec![r]).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

// ------------------------------------------------------------------ when it counts

#[tokio::test]
async fn the_offline_day_counts_for_the_streak() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let mut pack = p.pack().await;
    age_pack(&p, &mut pack, 3).await;
    // Streak 3, last active 2 days ago: broken today unless the offline day counts.
    let two_ago = today() - Days::new(2);
    sqlx::query("UPDATE users SET streak_days = 3, last_active_date = $2 WHERE id = $1")
        .bind(p.id)
        .bind(two_ago)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(p.me().await["streak_days"], 0);
    let yesterday = today() - Days::new(1);
    let finished = yesterday.and_hms_opt(12, 0, 0).unwrap().and_utc();
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &first(&pack), 6, finished).await,
        )
        .await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["backdated"], true);
    assert_eq!(out["credited_at"], json!(finished));
    assert_eq!(out["result"]["credited_on"], json!(yesterday));
    assert_eq!(out["result"]["streak_days"], 4);
    let me = p.me().await;
    assert_eq!(me["streak_days"], 4);
    let last: Option<NaiveDate> =
        sqlx::query_scalar("SELECT last_active_date FROM users WHERE id = $1")
            .bind(p.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(last, Some(yesterday));
    // The session and its XP event are dated at the offline finish.
    let sid: Uuid = out["session_id"].as_str().unwrap().parse().unwrap();
    let (fin, created): (DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(
        "SELECT ps.finished_at, x.created_at FROM practice_sessions ps
         JOIN xp_events x ON x.session_id = ps.id WHERE ps.id = $1",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((fin, created), (finished, finished));

    // Played today online meanwhile, then an older offline day syncs: the streak is unchanged.
    sqlx::query("UPDATE users SET streak_days = 1, last_active_date = $2 WHERE id = $1")
        .bind(p.id)
        .bind(today())
        .execute(&pool)
        .await
        .unwrap();
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &pack["sessions"][1], 6, finished).await,
        )
        .await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["result"]["streak_days"], 1);
    assert_eq!(p.me().await["streak_days"], 1);
}

#[tokio::test]
async fn old_results_count_at_sync_time() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let mut pack = p.pack().await;
    age_pack(&p, &mut pack, 10).await;
    let finished = Utc::now() - Duration::days(9);
    let before = Utc::now();
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &first(&pack), 10, finished).await,
        )
        .await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["backdated"], false);
    let at: DateTime<Utc> = serde_json::from_value(out["credited_at"].clone()).unwrap();
    assert!(at >= before, "{at} {before}");
    assert_eq!(out["result"]["credited_on"], json!(today()));
    assert_eq!(out["result"]["streak_days"], 1);
}

#[tokio::test]
async fn weekly_goal_and_shields_are_credited() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let (st, v) = p
        .call(
            "PATCH",
            "/api/me",
            Some(json!({"weekly_goal": {"kind": "sessions", "target": 3}})),
        )
        .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let pack = p.pack().await;
    // Two sessions this week, then the third reaches the goal: bonus XP and a shield.
    for (i, n) in [(0usize, 1), (1, 2)] {
        let out = p
            .sync_one(
                &pack["pack_id"],
                result(&pool, &pack["sessions"][i], 6, Utc::now()).await,
            )
            .await;
        assert_eq!(out["result"]["weekly_progress"]["value"], n, "{out}");
        assert_eq!(out["result"]["weekly_goal_reached_now"], false);
    }
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &pack["sessions"][2], 6, Utc::now()).await,
        )
        .await;
    let res = &out["result"];
    assert_eq!(res["weekly_goal_reached_now"], true, "{out}");
    assert_eq!(res["shield_earned"], true);
    assert_eq!(res["weekly_bonus_xp"], 30);
    assert_eq!(res["streak_shields"], 1);
    assert_eq!(
        res["weekly_progress"]["week_start"],
        json!(crate::weekly::week_start(today()))
    );

    // Shields are spent by a credited day too: last active 2 days before the offline day.
    let pack = p.pack().await;
    sqlx::query("UPDATE users SET streak_days = 5, last_active_date = $2 WHERE id = $1")
        .bind(p.id)
        .bind(today() - Days::new(2))
        .execute(&pool)
        .await
        .unwrap();
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &first(&pack), 6, Utc::now() - Duration::minutes(1)).await,
        )
        .await;
    assert_eq!(out["result"]["shields_spent"], 1, "{out}");
    assert_eq!(out["result"]["streak_days"], 6);
    assert_eq!(out["result"]["streak_shields"], 0);
}

#[tokio::test]
async fn a_backdated_session_counts_for_its_own_week() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let mut pack = p.pack().await;
    age_pack(&p, &mut pack, 7).await;
    // Last Sunday 23:00 UTC: always within the last 7 days, always the previous week.
    let monday = crate::weekly::week_start(today());
    let sunday = monday - Days::new(1);
    let finished = sunday.and_hms_opt(23, 0, 0).unwrap().and_utc();
    let out = p
        .sync_one(
            &pack["pack_id"],
            result(&pool, &first(&pack), 6, finished).await,
        )
        .await;
    assert_eq!(out["status"], "credited", "{out}");
    assert_eq!(out["backdated"], true);
    let last_monday = crate::weekly::week_start(sunday);
    assert_eq!(
        out["result"]["weekly_progress"]["week_start"],
        json!(last_monday)
    );
    let rows: Vec<(NaiveDate, i32, i32)> = sqlx::query_as(
        "SELECT week_start, sessions, stars FROM weekly_goals WHERE user_id = $1 ORDER BY week_start",
    )
    .bind(p.id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows, vec![(last_monday, 1, 1)]);
}

// ------------------------------------------------------------------ your data

#[tokio::test]
async fn export_and_delete_cover_the_offline_data() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    let pack = p.pack().await;
    let finished = (Utc::now() - Duration::minutes(1)).trunc_subsecs(6);
    p.sync_one(
        &pack["pack_id"],
        result(&pool, &first(&pack), 9, finished).await,
    )
    .await;
    let (st, v) = p.call("GET", "/api/me/export", None).await;
    assert_eq!(st, StatusCode::OK);
    let list = v["offline_sessions"].as_array().unwrap();
    assert_eq!(list.len(), 3, "{v}");
    let synced: Vec<&Value> = list.iter().filter(|s| s["synced_at"].is_string()).collect();
    assert_eq!(synced.len(), 1);
    assert_eq!(synced[0]["credited_at"], json!(finished));
    assert!(list.iter().all(|s| s["skill_key"].is_string()
        && s["issued_at"].is_string()
        && s["expires_at"].is_string()));
    let sessions = v["sessions"]["list"].as_array().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0]["offline"], true);
    // No stored answers or signatures in the export.
    let mut keys = Vec::new();
    keys_in(&v["offline_sessions"], &mut keys);
    assert!(!keys.iter().any(|k| k == "answer" || k == "signature"));

    let (st, v) = p
        .call(
            "DELETE",
            "/api/me",
            Some(json!({"password": PASSWORD, "confirm": p.username})),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT, "{v}");
    for t in ["offline_packs", "offline_sessions"] {
        assert_eq!(
            p.scalar(&format!("SELECT COUNT(*) FROM {t} WHERE user_id = $1"))
                .await,
            0,
            "{t}"
        );
    }
    let qids: Vec<Uuid> = pack["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["questions"].as_array().unwrap().iter())
        .map(|q| q["id"].as_str().unwrap().parse().unwrap())
        .collect();
    assert_eq!(qids.len(), 30);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM offline_questions WHERE id = ANY($1)")
        .bind(&qids)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Regression (cycle 41 CI): saving a lesson for offline use (`?prefetch=1`) must not count as
/// opening it — the skill keeps its "New" badge; a real visit still opens it.
#[tokio::test]
async fn lesson_prefetch_does_not_open_the_skill() {
    let pool = pool_or_skip!();
    let p = Player::new(&pool).await;
    // a skill of a content update (only those are recorded as opened), unlocked by a progress row
    let skill: i32 = sqlx::query_scalar("SELECT id FROM skills WHERE key = 'read_charts'")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO skill_progress (user_id, skill_id, stars, best_score) VALUES ($1, $2, 0, 0)",
    )
    .bind(p.id)
    .bind(skill)
    .execute(&pool)
    .await
    .unwrap();
    let opened = "SELECT count(*) FROM content_opened WHERE user_id = $1 AND kind = 'skill' AND key = 'read_charts'";
    let (s, v) = p
        .call(
            "GET",
            &format!("/api/skills/{skill}/lesson?prefetch=1"),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["title"].is_object(), "{v}");
    assert_eq!(p.scalar(opened).await, 0, "a prefetch opened the skill");
    let (s, v) = p
        .call("GET", &format!("/api/skills/{skill}/lesson"), None)
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(p.scalar(opened).await, 1, "a real visit opens the skill");
}
