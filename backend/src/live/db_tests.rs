//! Live Match through real sockets and a real Postgres: the whole server on a local port, with
//! short times. Run when `TEST_DATABASE_URL` is set (see `weekly/db_tests.rs`).

use super::{
    hub::{Conn, Hub, ToClient, ToRoom, CLIENT_QUEUE},
    room::{close, Account, Action, Identity, Key},
    tests::{answer_of, check_anonymous, check_private, choice, typed},
    *,
};
use crate::{
    avatar::Avatar,
    config::{Config, Limit, RateLimits},
    routes::router,
    state::AppState,
    weekly::db_tests::test_pool,
};
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use sqlx::PgPool;
use std::{sync::Arc, time::Instant};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{
    tungstenite::{client::IntoClientRequest, Error as WsError, Message},
    MaybeTlsStream, WebSocketStream,
};
use tower::ServiceExt;

macro_rules! pool_or_skip {
    () => {
        match test_pool().await {
            Some(p) => p,
            None => return,
        }
    };
}

/// No message in this time = the test failed (never waited for when all goes well).
const PATIENCE: Duration = Duration::from_secs(10);

const FAST: Timing = Timing {
    countdown: Duration::from_millis(40),
    reveal: Duration::from_millis(60),
    sudden_intro: Duration::from_millis(40),
    drop_grace: Duration::from_millis(100),
    ..Timing::DEFAULT
};

/// Known answers: typed and choice questions in turn.
fn questions(_: &Catalog, s: &Settings) -> Option<Vec<LiveQuestion>> {
    let q = |r: usize| if r % 2 == 1 { typed(r) } else { choice(r) };
    Some((1..=s.questions + SUDDEN_QUESTIONS).map(q).collect())
}

struct Server {
    st: AppState,
    addr: String,
    skills: Vec<i32>,
    /// Stops like the real server does on SIGTERM.
    stop: tokio::sync::oneshot::Sender<()>,
    task: tokio::task::JoinHandle<()>,
}

struct User {
    id: i64,
    name: String,
    token: String,
}

async fn user(pool: &PgPool) -> User {
    let name = format!("l51_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let id = sqlx::query_scalar(
        "INSERT INTO users (email, username, password_hash) VALUES ($1, $2, 'x') RETURNING id",
    )
    .bind(format!("{name}@example.com"))
    .bind(&name)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = crate::auth::create_session(pool, id).await.unwrap();
    User { id, name, token }
}

async fn users(pool: &PgPool, n: usize) -> Vec<User> {
    let mut v = Vec::new();
    for _ in 0..n {
        v.push(user(pool).await);
    }
    v
}

impl Server {
    async fn start(pool: &PgPool, timing: Timing) -> Server {
        Self::with_limits(pool, timing, RateLimits::DEFAULT).await
    }

    async fn with_limits(pool: &PgPool, timing: Timing, rate_limits: RateLimits) -> Server {
        let config = Config {
            database_url: String::new(),
            bind_addr: "127.0.0.1:0".into(),
            app_version: "test".into(),
            cookie_secure: false,
            admin: None,
            claude_state_dir: "/nonexistent".into(),
            rate_limits,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        };
        let mut st = AppState::new(pool.clone(), config);
        st.live = Hub::with(pool.clone(), timing, questions);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let app = router(st.clone());
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let live = st.live.clone();
        let task = tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    if stopped.await.is_err() {
                        std::future::pending::<()>().await;
                    }
                    live.shutdown();
                })
                .await
                .unwrap();
        });
        let skills = sqlx::query_scalar(
            "SELECT id FROM skills WHERE key IN ('add_within_20', 'sub_within_20') ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap();
        Server {
            st,
            addr,
            skills,
            stop,
            task,
        }
    }

    async fn call(
        &self,
        u: &User,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut b = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, format!("mc_session={}", u.token));
        if body.is_some() {
            b = b.header(header::CONTENT_TYPE, "application/json");
        }
        let req = b
            .body(body.map_or(Body::empty(), |v| Body::from(v.to_string())))
            .unwrap();
        let res = router(self.st.clone()).oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn settings(&self) -> Value {
        json!({
            "skill_ids": self.skills, "questions": 5, "pace": "quick", "host_plays": true,
        })
    }

    async fn create(&self, u: &User) -> String {
        let (s, v) = self
            .call(u, "POST", "/api/live", Some(self.settings()))
            .await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        v["code"].as_str().unwrap().to_string()
    }

    async fn open(
        &self,
        code: &str,
        token: Option<&str>,
        origin: Option<&str>,
    ) -> Result<Client, u16> {
        self.open_with(code, token.map(|t| format!("mc_session={t}")), origin)
            .await
    }

    async fn open_with(
        &self,
        code: &str,
        cookie: Option<String>,
        origin: Option<&str>,
    ) -> Result<Client, u16> {
        let mut req = format!("ws://{}/api/live/{code}/ws", self.addr)
            .into_client_request()
            .unwrap();
        let h = req.headers_mut();
        if let Some(c) = cookie {
            h.insert("cookie", c.parse().unwrap());
        }
        if let Some(o) = origin {
            h.insert("origin", o.parse().unwrap());
        }
        match tokio_tungstenite::connect_async(req).await {
            Ok((ws, _)) => Ok(Client { ws, log: vec![] }),
            Err(WsError::Http(res)) => {
                let body = res.body().clone().unwrap_or_default();
                assert!(
                    res.status() != 401 || String::from_utf8_lossy(&body).contains("unauthorized")
                );
                Err(res.status().as_u16())
            }
            Err(e) => panic!("{e}"),
        }
    }

    async fn connect(&self, code: &str, u: &User) -> Client {
        let origin = format!("http://{}", self.addr);
        self.open(code, Some(&u.token), Some(&origin))
            .await
            .unwrap()
    }
}

struct Client {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    log: Vec<Value>,
}

impl Client {
    /// The next JSON message, or the close code (1006 = no goodbye).
    async fn next(&mut self) -> Result<Value, u16> {
        loop {
            let msg = tokio::time::timeout(PATIENCE, self.ws.next())
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "no message after {:#?}",
                        self.log.iter().rev().take(4).collect::<Vec<_>>()
                    )
                });
            match msg {
                Some(Ok(Message::Text(t))) => {
                    let v: Value = serde_json::from_str(&t).unwrap();
                    self.log.push(v.clone());
                    return Ok(v);
                }
                Some(Ok(Message::Close(f))) => return Err(f.map_or(1005, |f| f.code.into())),
                Some(Ok(_)) => {}
                Some(Err(_)) | None => return Err(1006),
            }
        }
    }

    async fn until(&mut self, what: impl Fn(&Value) -> bool) -> Value {
        loop {
            let v = self.next().await.expect("closed");
            if what(&v) {
                return v;
            }
        }
    }

    async fn phase(&mut self, phase: &str) -> Value {
        self.until(|v| v["phase"] == phase).await
    }

    async fn closed(&mut self) -> u16 {
        loop {
            if let Err(code) = self.next().await {
                return code;
            }
        }
    }

    async fn send(&mut self, v: Value) {
        self.ws
            .send(Message::Text(v.to_string().into()))
            .await
            .unwrap();
    }

    async fn error(&mut self) -> String {
        let v = self.until(|v| v["type"] == "error").await;
        v["code"].as_str().unwrap().to_string()
    }

    /// Plays every round this client may answer until the results. `right(round)` decides.
    async fn play(&mut self, right: impl Fn(u64) -> bool) -> Value {
        let mut done = 0;
        loop {
            let v = self.next().await.expect("closed");
            if v["phase"] == "results" {
                return v;
            }
            let round = v["round"].as_u64().unwrap_or(0);
            if v["phase"] != "question" || round <= done || v["me"]["tries_left"].is_null() {
                continue;
            }
            done = round;
            let answer = answer_of(round as usize);
            for _ in 0..v["me"]["tries_left"].as_u64().unwrap() {
                let given = if right(round) { answer.as_str() } else { "2" };
                self.send(json!({
                    "type": "answer", "round": round, "answer": given, "elapsed_ms": 1,
                }))
                .await;
                if right(round) {
                    break;
                }
            }
        }
    }
}

// ------------------------------------------------------------------ REST

#[tokio::test]
async fn rooms_over_rest() {
    let pool = pool_or_skip!();
    let limits = RateLimits {
        live_create: Limit {
            max: 7,
            ..RateLimits::DEFAULT.live_create
        },
        ..RateLimits::DEFAULT
    };
    let s = Server::with_limits(&pool, FAST, limits).await;
    let (ana, bea) = (user(&pool).await, user(&pool).await);
    let (_, v) = s.call(&ana, "GET", "/api/live/topics", None).await;
    let topics = v["skill_ids"].as_array().unwrap();
    assert_eq!(topics.len(), eligible_keys().len());
    assert!(s.skills.iter().all(|id| topics.contains(&json!(id))));

    for (field, bad) in [
        ("skill_ids", json!([])),
        ("skill_ids", json!([999_999])),
        ("questions", json!(7)),
        ("pace", json!("fast")),
        ("host_plays", json!("yes")),
    ] {
        let mut body = s.settings();
        body[field] = bad;
        let (st, v) = s.call(&ana, "POST", "/api/live", Some(body)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{field}");
        assert_eq!(v["error"], "validation_error");
    }
    assert_eq!(
        s.call(&ana, "GET", "/api/live/mine", None).await.1,
        json!({ "code": null })
    );
    let code = s.create(&ana).await;
    let (st, v) = s.call(&ana, "POST", "/api/live", Some(s.settings())).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(
        (&v["error"], &v["code"]),
        (&json!("live_room_open"), &json!(code))
    );
    assert_eq!(
        s.call(&ana, "GET", "/api/live/mine", None).await.1["code"],
        json!(code)
    );
    let uri = format!("/api/live/{}", code.to_lowercase());
    let (st, v) = s.call(&bea, "GET", &uri, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["code"], json!(code));
    assert_eq!(v["host"]["name"], json!(ana.name));
    assert!(v["host"]["avatar"].is_object());
    assert_eq!(
        (&v["phase"], &v["players"], &v["max_players"], &v["pace"]),
        (&json!("lobby"), &json!(1), &json!(30), &json!("quick"))
    );
    assert_eq!((&v["can_join"], &v["reason"]), (&json!(true), &Value::Null));
    let (st, v) = s.call(&bea, "GET", "/api/live/NOPE22", None).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::NOT_FOUND, &json!("not_found"))
    );

    // Both limits: creations (6 so far; a malformed body does not count), then lookups and connections together.
    s.call(&ana, "POST", "/api/live", Some(s.settings())).await;
    let (st, v) = s.call(&ana, "POST", "/api/live", Some(s.settings())).await;
    assert_eq!(
        (st, &v["error"]),
        (StatusCode::TOO_MANY_REQUESTS, &json!("rate_limited"))
    );
    drop(s.connect(&code, &bea).await);
    for _ in 0..57 {
        s.call(&bea, "GET", &uri, None).await;
    }
    assert_eq!(
        s.call(&bea, "GET", &uri, None).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
    let origin = format!("http://{}", s.addr);
    let refused = s.open(&code, Some(&bea.token), Some(&origin)).await;
    assert_eq!(refused.err(), Some(429));
}

// ------------------------------------------------------------------ a whole match

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_match_with_thirty_clients() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let players = users(&pool, 30).await;
    let code = s.create(&players[0]).await;
    let mut clients = Vec::new();
    for u in &players {
        clients.push(s.connect(&code, u).await);
    }
    let lobby = clients[0].until(|v| v["connected_count"] == 30).await;
    assert_eq!(lobby["players"].as_array().unwrap().len(), 30);
    assert_eq!(
        s.call(&players[0], "GET", "/api/health", None).await.1["live_matches"],
        0
    );
    clients[0].send(json!({ "type": "start" })).await;
    // Nobody answers yet, so the match is still there while we look.
    clients[0].phase("countdown").await;
    assert_eq!(
        s.call(&players[0], "GET", "/api/health", None).await.1["live_matches"],
        1
    );
    let (_, info) = s
        .call(&players[1], "GET", &format!("/api/live/{code}"), None)
        .await;
    assert_eq!(info["can_join"], true, "a member");
    let stranger = user(&pool).await;
    let (_, info) = s
        .call(&stranger, "GET", &format!("/api/live/{code}"), None)
        .await;
    assert_eq!(info["reason"], "started");

    let playing: Vec<_> = clients
        .into_iter()
        .enumerate()
        .map(|(i, mut c)| {
            tokio::spawn(async move {
                // Everybody at once; each one is wrong in some rounds.
                let last = c.play(|round| !(i as u64 + round).is_multiple_of(5)).await;
                (last, c)
            })
        })
        .collect();

    let mut total = 0;
    let mut winners = Vec::new();
    for (i, task) in playing.into_iter().enumerate() {
        let (last, c) = task.await.unwrap();
        total += last["me"]["score"].as_i64().unwrap();
        assert!(!last["top"].as_array().unwrap().is_empty());
        winners.push(last["winners"].clone());
        let me = last["me"]["id"].as_u64().unwrap() as u32;
        assert_eq!(me as usize, i + 1);
        for msg in &c.log {
            check_private(me, msg);
        }
        for round in 1..=5 {
            let seen = |phase: &str| {
                c.log
                    .iter()
                    .any(|m| m["phase"] == phase && m["round"] == round)
            };
            assert!(seen("question") && seen("reveal"), "round {round}");
        }
    }
    // 24 right answers per round: 5 + 3 + 2 + 21.
    assert_eq!(total, 5 * 31);
    assert!(winners.iter().all(|w| *w == winners[0]));
    assert!(!winners[0].as_array().unwrap().is_empty());

    s.st.live.drained(PATIENCE).await;
    let ids: Vec<i64> = players.iter().map(|u| u.id).collect();
    let (rows, points): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), SUM(score)::bigint FROM live_match_players WHERE user_id = ANY($1)",
    )
    .bind(&ids)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((rows, points), (30, 155));
    // Nothing else changes.
    let xp: i64 = sqlx::query_scalar("SELECT SUM(xp)::bigint FROM users WHERE id = ANY($1)")
        .bind(&ids)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(xp, 0);
}

#[tokio::test]
async fn saved_matches_are_exported_and_deleted_with_the_account() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 2).await;
    let code = s.create(&u[0]).await;
    let mut a = s.connect(&code, &u[0]).await;
    let mut b = s.connect(&code, &u[1]).await;
    a.until(|v| v["connected_count"] == 2).await;
    a.send(json!({ "type": "start" })).await;
    let (last, _) = tokio::join!(a.play(|_| true), b.play(|_| false));
    assert_eq!(last["winners"], json!([1]));
    assert_eq!(last["me"]["score"], 25);
    // The room goes on: play again, with other settings.
    a.send(json!({ "type": "again" })).await;
    b.phase("lobby").await;
    let mut other = s.settings();
    other["type"] = json!("settings");
    other["questions"] = json!(20);
    a.send(other).await;
    let v = b.until(|v| v["settings"]["questions"] == 20).await;
    assert_eq!(v["phase"], "lobby");
    s.st.live.drained(Duration::from_millis(300)).await;

    let (st, v) = s.call(&u[0], "GET", "/api/me/export", None).await;
    assert_eq!(st, StatusCode::OK);
    let m = &v["live_matches"][0];
    assert_eq!(m["skill_keys"].as_array().unwrap().len(), 2);
    assert_eq!(
        (&m["score"], &m["position"], &m["winner"], &m["players"]),
        (&json!(25), &json!(1), &json!(true), &json!(2))
    );
    assert_eq!(
        (&m["rounds_played"], &m["pace"]),
        (&json!(5), &json!("quick"))
    );
    assert!(!v.to_string().contains(&u[1].name), "nobody else is named");

    let mut tx = pool.begin().await.unwrap();
    crate::account::delete_account(&mut tx, u[0].id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let left: Vec<i64> =
        sqlx::query_scalar("SELECT user_id FROM live_match_players WHERE user_id = ANY($1)")
            .bind(vec![u[0].id, u[1].id])
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(left, [u[1].id]);
}

// ------------------------------------------------------------------ connections

#[tokio::test]
async fn who_may_connect() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 6).await;
    let code = s.create(&u[0]).await;
    let origin = format!("http://{}", s.addr);
    let good = Some(origin.as_str());
    let token = Some(u[1].token.as_str());
    for (token, origin, status) in [
        (token, Some("https://evil.example"), 403),
        (token, None, 403),
        (None, good, 401),
        (Some("nonsense"), good, 401),
    ] {
        assert_eq!(s.open(&code, token, origin).await.err(), Some(status));
    }
    sqlx::query("UPDATE users SET must_change_password = TRUE WHERE id = $1")
        .bind(u[5].id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        s.open(&code, Some(&u[5].token), good).await.err(),
        Some(403)
    );

    assert_eq!(
        s.connect("NOPE22", &u[1]).await.closed().await,
        close::NOT_FOUND
    );
    let mut host = s.connect(&code, &u[0]).await;
    host.phase("lobby").await;
    let mut first = s.connect(&code.to_lowercase(), &u[1]).await;
    first.phase("lobby").await;
    let mut second = s.connect(&code, &u[1]).await;
    assert_eq!(second.phase("lobby").await["me"]["id"], 2, "the same place");
    assert_eq!(first.closed().await, close::REPLACED);

    let mut third = s.connect(&code, &u[2]).await;
    third.phase("lobby").await;
    host.send(json!({ "type": "remove", "id": 3 })).await;
    assert_eq!(third.closed().await, close::REMOVED);
    assert_eq!(s.connect(&code, &u[2]).await.closed().await, close::REMOVED);
    host.send(json!({ "type": "lock", "locked": true })).await;
    second.until(|v| v["locked"] == true).await;
    assert_eq!(s.connect(&code, &u[3]).await.closed().await, close::LOCKED);
    host.send(json!({ "type": "start" })).await;
    second.phase("question").await;
    assert_eq!(s.connect(&code, &u[3]).await.closed().await, close::STARTED);
}

#[tokio::test]
async fn bad_and_too_many_messages() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 2).await;
    let code = s.create(&u[0]).await;
    let mut host = s.connect(&code, &u[0]).await;
    let mut c = s.connect(&code, &u[1]).await;
    c.send(json!({ "type": "start" })).await;
    assert_eq!(c.error().await, "not_host");
    c.send(json!({ "type": "hello" })).await;
    assert_eq!(c.error().await, "bad_message");
    c.send(json!({ "type": "answer", "round": 1, "answer": "9".repeat(1100) }))
        .await;
    assert_eq!(c.error().await, "bad_message");
    c.ws.send(Message::Binary(vec![1, 2, 3].into()))
        .await
        .unwrap();
    assert_eq!(c.error().await, "bad_message");
    // Far too fast.
    for _ in 0..40 {
        let msg = Message::Text(r#"{"type":"reaction","reaction":"good_game"}"#.into());
        if c.ws.send(msg).await.is_err() {
            break;
        }
    }
    assert_eq!(c.closed().await, close::TOO_MANY);
    // The room is fine, and the host sees the player go.
    host.until(|v| v["player_count"] == 2 && v["connected_count"] == 1)
        .await;
}

#[tokio::test]
async fn returning_to_the_same_round() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 3).await;
    let code = s.create(&u[0]).await;
    let mut a = s.connect(&code, &u[0]).await;
    let mut b = s.connect(&code, &u[1]).await;
    let c = s.connect(&code, &u[2]).await;
    a.until(|v| v["connected_count"] == 3).await;
    a.send(json!({ "type": "start" })).await;
    b.phase("question").await;
    b.send(json!({ "type": "answer", "round": 1, "answer": "1" }))
        .await;
    let v = b.until(|v| v["type"] == "answer_result").await;
    assert_eq!(
        (&v["correct"], &v["tries_left"]),
        (&json!(false), &json!(2))
    );
    drop(b);
    drop(c.ws);
    // The others are not waited for; the one who comes back plays on.
    a.until(|v| v["connected_count"] == 1).await;
    let mut b = s.connect(&code, &u[1]).await;
    let v = b.phase("question").await;
    assert_eq!(
        (&v["round"], &v["me"]["tries_left"]),
        (&json!(1), &json!(2))
    );
    b.send(json!({ "type": "answer", "round": 1, "answer": answer_of(1), "elapsed_ms": 5 }))
        .await;
    a.send(json!({ "type": "answer", "round": 1, "answer": answer_of(1), "elapsed_ms": 5 }))
        .await;
    let v = b.phase("reveal").await;
    assert_eq!(v["answer"], json!(answer_of(1)));
    assert!(v["me"]["points"].as_i64().unwrap() >= 3);
    a.send(json!({ "type": "end" })).await;
    b.phase("results").await;
    a.send(json!({ "type": "leave" })).await;
    assert_eq!(a.closed().await, close::ROOM_CLOSED);
    assert_eq!(
        b.until(|v| v["me"]["host"] == true).await["phase"],
        "results"
    );
    b.send(json!({ "type": "leave" })).await;
    assert_eq!(b.closed().await, close::ROOM_CLOSED);
    // A new room can be opened at once.
    s.create(&u[1]).await;
}

#[tokio::test]
async fn silent_connections_and_ended_sessions() {
    let pool = pool_or_skip!();
    let timing = Timing {
        ping_every: Duration::from_millis(100),
        silent: Duration::from_millis(2500),
        session_check: Duration::from_millis(50),
        ..FAST
    };
    let s = Server::start(&pool, timing).await;
    let u = users(&pool, 3).await;
    let code = s.create(&u[0]).await;
    let mut a = s.connect(&code, &u[0]).await;
    let mut b = s.connect(&code, &u[1]).await;
    // Never read again, so it never answers a ping.
    let _asleep = s.connect(&code, &u[2]).await;
    a.until(|v| v["connected_count"] == 3).await;
    let answering_pings = tokio::spawn(async move { b.closed().await });
    let start = Instant::now();
    let v = a.until(|v| v["connected_count"] == 2).await;
    assert!(start.elapsed() > Duration::from_millis(1000));
    assert_eq!(v["players"][2]["connected"], false);

    sqlx::query("DELETE FROM auth_sessions WHERE user_id = $1")
        .bind(u[1].id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(answering_pings.await.unwrap(), close::SESSION);
}

#[tokio::test]
async fn a_client_that_does_not_read_is_dropped() {
    let pool = pool_or_skip!();
    let hub = Hub::with(pool, FAST, questions);
    let who = |user_id| Identity {
        key: Key::User(user_id),
        account: Some(Account {
            name: format!("u{user_id}"),
            avatar: Avatar::default_for(user_id),
        }),
        unlocked: HashSet::new(),
    };
    let settings = Settings {
        skill_ids: vec![1],
        questions: 5,
        pace: Pace::Quick,
        host_plays: true,
        guests: false,
        open: false,
        hidden: false,
        skills: Value::Null,
    };
    let code = hub.create(who(1), Arc::default(), settings).unwrap();
    let (_, entry) = hub.find(&code).unwrap();
    let mut ends = Vec::new();
    for user in [1, 2] {
        let (out, inbox) = tokio::sync::mpsc::channel(CLIENT_QUEUE);
        let (close, closed) = tokio::sync::oneshot::channel();
        let conn = Conn {
            id: user as u64,
            out,
            close,
        };
        let join = ToRoom::Connect(Box::new(who(user)), conn);
        entry.to_room.send(join).await.unwrap();
        ends.push((inbox, closed));
    }
    let (_stuck, slow) = ends.pop().unwrap();
    let (mut inbox, mut fine) = ends.pop().unwrap();
    for i in 0..CLIENT_QUEUE + 5 {
        let lock = ToRoom::Act(1, Action::Lock(i % 2 == 0));
        entry.to_room.send(lock).await.unwrap();
        while let Some(ToClient::Text(t)) = inbox.recv().await {
            let v: Value = serde_json::from_str(&t).unwrap();
            if v["locked"] == (i % 2 == 0) {
                break;
            }
        }
    }
    let code = tokio::time::timeout(PATIENCE, slow).await.unwrap();
    assert_eq!(code.unwrap(), 1013);
    assert!(fine.try_recv().is_err(), "the other one stays");
}

#[tokio::test]
async fn stopping_the_server_closes_every_socket_at_once() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 2).await;
    let code = s.create(&u[0]).await;
    let mut a = s.connect(&code, &u[0]).await;
    let mut b = s.connect(&code, &u[1]).await;
    a.until(|v| v["connected_count"] == 2).await;
    let start = Instant::now();
    s.stop.send(()).unwrap();
    let (x, y, _) = tokio::join!(a.closed(), b.closed(), s.st.live.drained(PATIENCE));
    tokio::time::timeout(PATIENCE, s.task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((x, y), (close::ROOM_CLOSED, close::ROOM_CLOSED));
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_eq!(s.st.live.playing(), 0);
}

// ------------------------------------------------------------------ guests (cycle 52)

/// A user whose id can't be confused with another number of a message.
async fn known_user(pool: &PgPool) -> User {
    let mut u = user(pool).await;
    let id: i64 = rand::thread_rng().gen_range(700_000_000_000..800_000_000_000);
    let session = "UPDATE auth_sessions SET user_id = $2 WHERE user_id = $1";
    let mut tx = pool.begin().await.unwrap();
    let copy = "INSERT INTO users (id, email, username, password_hash)
         SELECT $2, 'x' || email, 'x' || username, 'x' FROM users WHERE id = $1";
    for sql in [copy, session, "DELETE FROM users WHERE id = $1 AND $2 > 0"] {
        sqlx::query(sql)
            .bind(u.id)
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    u.id = id;
    u.name = format!("x{}", u.name);
    u
}

/// A whole answer: what somebody without a session can compare.
#[derive(Debug, PartialEq)]
struct Raw {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Raw {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }

    fn set_cookie(&self) -> Option<&str> {
        let h = self.headers.iter().find(|(k, _)| k == "set-cookie")?;
        Some(&h.1)
    }

    /// `mc_guest=…` as the browser sends it back.
    fn guest(&self) -> String {
        let all = self.set_cookie().expect("a cookie");
        all.split(';').next().unwrap().to_string()
    }
}

impl Server {
    fn origin(&self) -> String {
        format!("http://{}", self.addr)
    }

    async fn raw(&self, method: &str, uri: &str, cookie: Option<&str>, ip: &str) -> Raw {
        let mut b = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::HOST, &self.addr)
            .header(header::ORIGIN, self.origin())
            .header("x-forwarded-for", ip);
        if let Some(c) = cookie {
            b = b.header(header::COOKIE, c);
        }
        let req = b.body(Body::empty()).unwrap();
        let res = router(self.st.clone()).oneshot(req).await.unwrap();
        let mut headers: Vec<_> = res
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap().to_string()))
            .collect();
        headers.sort();
        let status = res.status().as_u16();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(bytes.to_vec()).unwrap();
        Raw {
            status,
            headers,
            body,
        }
    }

    async fn create_with_guests(&self, u: &User) -> String {
        let mut settings = self.settings();
        settings["guests"] = json!(true);
        let (s, v) = self.call(u, "POST", "/api/live", Some(settings)).await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
        v["code"].as_str().unwrap().to_string()
    }

    async fn play_as_guest(&self, code: &str, cookie: Option<&str>) -> Raw {
        self.raw(
            "POST",
            &format!("/api/live/{code}/guest"),
            cookie,
            "10.0.0.1",
        )
        .await
    }

    async fn connect_guest(&self, code: &str, cookie: &str) -> Result<Client, u16> {
        self.open_with(code, Some(cookie.to_string()), Some(&self.origin()))
            .await
    }

    /// A new guest in the room.
    async fn guest(&self, code: &str) -> (String, Client) {
        let r = self.play_as_guest(code, None).await;
        assert_eq!(r.status, 201, "{}", r.body);
        let cookie = r.guest();
        let client = self.connect_guest(code, &cookie).await.unwrap();
        (cookie, client)
    }
}

/// Without a session, a room without guests can't be told from a code that doesn't exist.
#[tokio::test]
async fn nobody_without_a_session_learns_which_rooms_exist() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 3).await;
    let private = s.create(&u[0]).await;
    let guests = s.create_with_guests(&u[1]).await;
    let closed = s.create_with_guests(&u[2]).await;
    let (cookie, mut inside) = s.guest(&closed).await;
    let mut host = s.connect(&closed, &u[2]).await;
    inside.phase("lobby").await;
    inside.send(json!({ "type": "leave" })).await;
    assert_eq!(inside.closed().await, close::ROOM_CLOSED);
    host.send(json!({ "type": "leave" })).await;
    assert_eq!(host.closed().await, close::ROOM_CLOSED);

    let expired = format!("mc_session={}", "a".repeat(64));
    for (method, end) in [("GET", ""), ("POST", "/guest")] {
        for cookie in [None, Some(expired.as_str()), Some(cookie.as_str())] {
            let mut answers = Vec::new();
            for code in ["NOPE22", private.as_str(), &closed, "x", "%FF", "a%2Fb"] {
                let uri = format!("/api/live/{code}{end}");
                answers.push(s.raw(method, &uri, cookie, "10.0.0.1").await);
            }
            assert_eq!(answers[0].status, 401);
            assert_eq!(answers[0].json()["error"], "unauthorized");
            assert_eq!(answers[0].set_cookie(), None);
            for a in &answers {
                assert_eq!(a, &answers[0]);
            }
        }
    }
    for code in ["NOPE22", private.as_str(), &closed, "%FF"] {
        for c in ["", cookie.as_str()] {
            assert_eq!(s.connect_guest(code, c).await.err(), Some(401), "{code}");
        }
    }
    // The preview of a room with guests, in full.
    let r = s
        .raw("GET", &format!("/api/live/{guests}"), None, "10.0.0.1")
        .await;
    assert_eq!(r.status, 200);
    let v = r.json();
    assert_eq!(v["host"], json!({ "name": "P1", "avatar": null }));
    assert_eq!((&v["guests"], &v["can_join"]), (&json!(true), &json!(true)));
    assert_eq!(v["skills"].as_array().unwrap().len(), 2);
    assert_eq!(v["skills"][0]["id"], v["skill_ids"][0]);
    assert_eq!(v["skills"][0]["world_key"], "addition_subtraction");
    for lang in ["en", "es", "eu", "ca", "gl"] {
        assert!(!v["skills"][0]["title"][lang].as_str().unwrap().is_empty());
    }
    assert!(!r.body.contains(&u[1].name), "{}", r.body);
    // With a session: the same, and the other room as always.
    let (_, v) = s
        .call(&u[0], "GET", &format!("/api/live/{guests}"), None)
        .await;
    assert_eq!(v["host"], json!({ "name": "P1", "avatar": null }));
    let (_, v) = s
        .call(&u[1], "GET", &format!("/api/live/{private}"), None)
        .await;
    assert_eq!(v["host"]["name"], json!(u[0].name));
    assert_eq!((&v["guests"], &v["skills"]), (&json!(false), &Value::Null));
    let (st, _) = s.call(&u[1], "GET", "/api/live/%FF", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_match_with_guests_names_nobody() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let mut accounts = Vec::new();
    for _ in 0..3 {
        accounts.push(known_user(&pool).await);
    }
    let code = s.create_with_guests(&accounts[0]).await;
    let mut clients = Vec::new();
    let mut cookies = Vec::new();
    for i in 0..8 {
        if i % 3 == 0 {
            clients.push(s.connect(&code, &accounts[i / 3]).await);
        } else {
            let (cookie, client) = s.guest(&code).await;
            clients.push(client);
            cookies.push(cookie);
        }
        clients[i].phase("lobby").await;
    }
    clients[0].until(|v| v["connected_count"] == 8).await;
    clients[1]
        .send(json!({ "type": "reaction", "reaction": "good_game" }))
        .await;
    clients[0].until(|v| v["type"] == "reaction").await;
    clients[0].send(json!({ "type": "start" })).await;
    // A guest reloads the page during the match: preview, and back to the same place.
    clients[2].phase("countdown").await;
    let uri = format!("/api/live/{code}");
    let preview = s.raw("GET", &uri, Some(&cookies[1]), "10.0.0.1").await;
    assert_eq!(preview.json()["can_join"], true);
    assert_eq!(preview.json()["member"], true);
    let stranger = s.raw("GET", &uri, None, "10.0.0.1").await;
    assert_eq!(stranger.json()["reason"], "started");
    assert_eq!(stranger.json()["member"], false);
    let again = s.play_as_guest(&code, Some(&cookies[1])).await;
    assert_eq!((again.status, again.guest()), (200, cookies[1].clone()));
    let back = s.connect_guest(&code, &cookies[1]).await.unwrap();
    let old = std::mem::replace(&mut clients[2], back);
    assert_eq!({ old }.closed().await, close::REPLACED);

    let playing: Vec<_> = clients
        .into_iter()
        .enumerate()
        .map(|(i, mut c)| {
            tokio::spawn(async move {
                let last = c.play(|round| !(i as u64 + round).is_multiple_of(4)).await;
                (last, c)
            })
        })
        .collect();
    let mut position = Vec::new();
    let mut clients = Vec::new();
    for (i, task) in playing.into_iter().enumerate() {
        let (last, c) = task.await.unwrap();
        let me = &last["me"];
        assert_eq!(me["name"], json!(format!("P{}", i + 1)));
        assert_eq!(me["guest"], json!(i % 3 != 0));
        assert!(!last["top"].as_array().unwrap().is_empty());
        if i % 3 == 0 {
            position.push((me["score"].clone(), me["position"].clone()));
        }
        clients.push(c);
    }
    s.st.live.drained(PATIENCE).await;
    let mut texts = vec![preview.body, stranger.body, again.body];
    for (i, c) in clients.iter().enumerate() {
        for msg in &c.log {
            check_private(i as u32 + 1, msg);
            check_anonymous(msg);
            texts.push(msg.to_string());
        }
    }
    assert!(texts.len() > 100);
    for u in &accounts {
        for secret in [
            &u.name,
            &format!("{}@", u.name),
            &u.id.to_string(),
            &u.token,
        ] {
            assert!(
                texts.iter().all(|t| !t.contains(secret.as_str())),
                "{secret}"
            );
        }
    }
    let tokens: Vec<_> = cookies.iter().map(|c| &c[9..]).collect();
    assert!(texts.iter().all(|t| tokens.iter().all(|x| !t.contains(x))));

    // Stored: the accounts, and nobody else.
    let ids: Vec<i64> = accounts.iter().map(|u| u.id).collect();
    let rows: Vec<(i64, i32, Option<i32>)> = sqlx::query_as(
        "SELECT user_id, score, position FROM live_match_players WHERE match_id IN
            (SELECT match_id FROM live_match_players WHERE user_id = ANY($1))",
    )
    .bind(&ids)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 3);
    for (u, (score, place)) in accounts.iter().zip(&position) {
        let row = rows.iter().find(|r| r.0 == u.id).unwrap();
        assert_eq!((json!(row.1), json!(row.2)), (score.clone(), place.clone()));
        let (_, v) = s.call(u, "GET", "/api/me/export", None).await;
        assert_eq!(v["live_matches"].as_array().unwrap().len(), 1);
        let m = &v["live_matches"][0];
        assert_eq!((&m["score"], &m["position"]), (score, place));
        assert_eq!(m["players"], 3, "with an account");
    }
}

/// The token of a room opens that room's socket and nothing else.
#[tokio::test]
async fn a_guest_token_is_useless_elsewhere() {
    let pool = pool_or_skip!();
    let s = Server::start(&pool, FAST).await;
    let u = users(&pool, 2).await;
    let (one, other) = (
        s.create_with_guests(&u[0]).await,
        s.create_with_guests(&u[1]).await,
    );
    let (cookie, mut c) = s.guest(&one).await;
    assert_eq!(c.phase("lobby").await["me"]["id"], 2);
    assert_eq!(s.connect_guest(&other, &cookie).await.err(), Some(401));
    let r = s.play_as_guest(&other, Some(&cookie)).await;
    assert_eq!(r.status, 201, "a new token");
    assert_ne!(r.guest(), cookie);
    let token = &cookie["mc_guest=".len()..];
    let kept = crate::auth::token_hash(token);
    for bad in [&kept, &token.to_uppercase(), &token[1..], ""] {
        let bad = format!("mc_guest={bad}");
        assert_eq!(s.connect_guest(&one, &bad).await.err(), Some(401));
    }

    for as_session in [false, true] {
        let c = if as_session {
            format!("mc_session={token}; {cookie}")
        } else {
            cookie.clone()
        };
        for (method, uri) in [
            ("GET", "/api/auth/me"),
            ("GET", "/api/me/export"),
            ("GET", "/api/curriculum"),
            ("GET", "/api/live/mine"),
            ("GET", "/api/live/topics"),
            ("GET", "/api/friends"),
            ("GET", "/api/leaderboard"),
            ("GET", "/api/badges"),
            ("GET", "/api/duels"),
            ("GET", "/api/daily-challenge"),
            ("GET", "/api/classes"),
            ("GET", "/api/admin/suggestions"),
            ("POST", "/api/live"),
            ("POST", "/api/daily-challenge/start"),
            ("POST", "/api/skills/1/sessions"),
            ("DELETE", "/api/me"),
        ] {
            let r = s.raw(method, uri, Some(&c), "10.0.0.1").await;
            assert_eq!(
                (r.status, &r.json()["error"]),
                (401, &json!("unauthorized")),
                "{uri}"
            );
        }
    }
    let stored: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM auth_sessions WHERE token_hash = $1")
            .bind(&kept)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored, 0);

    // The socket checks the origin, also for guests, and so does asking for a token.
    let evil = Some("https://evil.example");
    let refused = s.open_with(&one, Some(cookie.clone()), evil).await;
    assert_eq!(refused.err(), Some(403));
    for origin in [None, evil] {
        let mut b = Request::post(format!("/api/live/{one}/guest")).header(header::HOST, &s.addr);
        if let Some(o) = origin {
            b = b.header(header::ORIGIN, o);
        }
        let req = b.body(Body::empty()).unwrap();
        let res = router(s.st.clone()).oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn who_gets_a_guest_token() {
    let pool = pool_or_skip!();
    let timing = Timing {
        guest_token: Duration::from_secs(1),
        ..FAST
    };
    let s = Server::start(&pool, timing).await;
    let u = users(&pool, 2).await;
    let code = s.create_with_guests(&u[0]).await;
    let mut host = s.connect(&code, &u[0]).await;
    let reason = |r: Raw| {
        assert_eq!(
            (r.status, &r.json()["error"]),
            (409, &json!("live_not_joinable"))
        );
        assert_eq!(r.set_cookie(), None);
        r.json()["reason"].as_str().unwrap().to_string()
    };

    // A session always wins, over any guest token too.
    let session = format!("mc_session={}", u[1].token);
    let r = s.play_as_guest(&code, Some(&session)).await;
    assert_eq!(
        (r.status, &r.json()["error"]),
        (409, &json!("already_logged_in"))
    );
    let first = s.play_as_guest(&code, None).await;
    assert_eq!(first.json(), json!({ "code": code }));
    let cookie = first.set_cookie().unwrap();
    assert!(cookie.ends_with(&format!(
        "; Path=/api/live/{code}; Max-Age=14400; HttpOnly; SameSite=Lax"
    )));
    let both = format!("{}; {session}", first.guest());
    let mut account = s.connect_guest(&code, &both).await.unwrap();
    assert_eq!(account.phase("lobby").await["me"]["guest"], false);

    // Unused it takes no place, and expires.
    let v = host.until(|v| v["connected_count"] == 2).await;
    assert_eq!(v["player_count"], 2);
    tokio::time::sleep(timing.guest_token).await;
    assert_eq!(
        s.connect_guest(&code, &first.guest()).await.err(),
        Some(401)
    );
    // Used it doesn't.
    let (cookie, mut guest) = s.guest(&code).await;
    assert_eq!(guest.phase("lobby").await["me"]["id"], 3);
    drop(guest);
    host.until(|v| v["connected_count"] == 2 && v["player_count"] == 3)
        .await;
    tokio::time::sleep(timing.guest_token).await;
    let mut guest = s.connect_guest(&code, &cookie).await.unwrap();
    assert_eq!(guest.phase("lobby").await["me"]["id"], 3);

    host.send(json!({ "type": "lock", "locked": true })).await;
    guest.until(|v| v["locked"] == true).await;
    assert_eq!(reason(s.play_as_guest(&code, None).await), "locked");
    assert_eq!(s.play_as_guest(&code, Some(&cookie)).await.status, 200);
    host.send(json!({ "type": "remove", "id": 3 })).await;
    assert_eq!(guest.closed().await, close::REMOVED);
    tokio::time::sleep(timing.guest_token).await;
    assert_eq!(
        reason(s.play_as_guest(&code, Some(&cookie)).await),
        "removed"
    );
    let mut back = s.connect_guest(&code, &cookie).await.unwrap();
    assert_eq!(back.closed().await, close::REMOVED);
    host.until(|v| v["locked"] == true).await;
    host.send(json!({ "type": "lock", "locked": false })).await;
    let mut all = Vec::new();
    host.until(|v| v["locked"] == false).await;
    for _ in 0..28 {
        all.push(s.guest(&code).await);
    }
    host.until(|v| v["connected_count"] == 30).await;
    assert_eq!(reason(s.play_as_guest(&code, None).await), "full");
    host.send(json!({ "type": "start" })).await;
    host.phase("countdown").await;
    assert_eq!(reason(s.play_as_guest(&code, None).await), "started");
    // The end of the room is the end of its tokens.
    s.st.live.shutdown();
    let (cookie, mut c) = all.pop().unwrap();
    assert_eq!(c.closed().await, close::ROOM_CLOSED);
    assert_eq!(s.connect_guest(&code, &cookie).await.err(), Some(401));
}

#[tokio::test]
async fn guest_limits() {
    let pool = pool_or_skip!();
    let max = |max| Limit {
        max,
        window: Duration::from_secs(60),
    };
    let limits = RateLimits {
        live_guest_lookup: max(5),
        live_guest_join: max(3),
        live_join: max(4),
        ..RateLimits::DEFAULT
    };
    let s = Server::with_limits(&pool, FAST, limits).await;
    let host = user(&pool).await;
    let code = s.create_with_guests(&host).await;
    let uri = format!("/api/live/{code}");
    // Unknown codes count the same, per address.
    for (i, uri) in [&uri, "/api/live/NOPE22", "/api/live/x", &uri, &uri]
        .into_iter()
        .enumerate()
    {
        let status = s.raw("GET", uri, None, "10.0.0.2").await.status;
        assert_eq!(status, if i == 1 || i == 2 { 401 } else { 200 });
    }
    for uri in [uri.as_str(), "/api/live/NOPE22"] {
        let r = s.raw("GET", uri, None, "10.0.0.2").await;
        assert_eq!(
            (r.status, &r.json()["error"]),
            (429, &json!("rate_limited"))
        );
    }
    assert_eq!(s.raw("GET", &uri, None, "10.0.0.3").await.status, 200);

    let join = format!("{uri}/guest");
    let cookie = s.raw("POST", &join, None, "10.0.0.2").await.guest();
    for _ in 0..6 {
        let r = s.raw("POST", &join, Some(&cookie), "10.0.0.2").await;
        assert_eq!(r.status, 200, "returning is free");
    }
    let unknown = "/api/live/NOPE22/guest";
    assert_eq!(s.raw("POST", unknown, None, "10.0.0.2").await.status, 401);
    let other = s.raw("POST", &join, None, "10.0.0.2").await;
    assert_eq!(other.status, 201);
    assert_eq!(s.raw("POST", &join, None, "10.0.0.2").await.status, 429);
    assert_eq!(s.raw("POST", unknown, None, "10.0.0.2").await.status, 429);
    let back = s.raw("POST", &join, Some(&cookie), "10.0.0.2").await;
    assert_eq!(back.status, 200, "whoever has a place comes back");
    let look = s.raw("GET", &uri, Some(&cookie), "10.0.0.2").await;
    assert_eq!(look.status, 200);

    // Sockets: per guest, not per address.
    for _ in 0..4 {
        assert!(s.connect_guest(&code, &cookie).await.is_ok());
    }
    assert_eq!(s.connect_guest(&code, &cookie).await.err(), Some(429));
    assert!(s.connect_guest(&code, &other.guest()).await.is_ok());
}

// ------------------------------------------------------------------ open rooms (cycle 55)

#[tokio::test]
async fn the_list_of_open_rooms() {
    let pool = pool_or_skip!();
    let limits = RateLimits {
        live_open: Limit {
            max: 6,
            window: Duration::from_secs(60),
        },
        ..RateLimits::DEFAULT
    };
    let s = Server::with_limits(&pool, FAST, limits).await;
    let u = users(&pool, 4).await;
    let list = async |who: &User| {
        let (st, v) = s.call(who, "GET", "/api/live/open", None).await;
        assert_eq!(st, StatusCode::OK, "{v}");
        v["rooms"].as_array().unwrap().clone()
    };
    // One only by its code and two open ones, the second with guests.
    s.create(&u[0]).await;
    let mut codes = Vec::new();
    for (host, guests) in [(&u[1], false), (&u[2], true)] {
        let mut settings = s.settings();
        settings["open"] = json!(true);
        settings["guests"] = json!(guests);
        let (st, v) = s.call(host, "POST", "/api/live", Some(settings)).await;
        assert_eq!(st, StatusCode::CREATED, "{v}");
        codes.push(v["code"].as_str().unwrap().to_string());
    }
    assert!(list(&u[3]).await.is_empty(), "nobody is there yet");
    let mut hosts = vec![
        s.connect(&codes[0], &u[1]).await,
        s.connect(&codes[1], &u[2]).await,
    ];
    for h in &mut hosts {
        h.phase("lobby").await;
    }
    let rooms = list(&u[3]).await;
    assert_eq!(
        rooms[0],
        json!({
            "code": codes[1], "skill_ids": s.skills, "questions": 5, "pace": "quick",
            "players": 1, "max_players": 30,
        }),
        "the newest first, and nothing about people"
    );
    assert_eq!((rooms.len(), &rooms[1]["code"]), (2, &json!(codes[0])));
    // The host doesn't find their own.
    assert_eq!(list(&u[1]).await.len(), 1);

    // The preview doesn't name the host, also when they show their name inside.
    hosts[0]
        .send(json!({ "type": "show_name", "show": true }))
        .await;
    let v = hosts[0].until(|v| v["me"]["shows_name"] == true).await;
    assert_eq!(v["me"]["name"], json!(u[1].name));
    let uri = format!("/api/live/{}", codes[0]);
    let (_, v) = s.call(&u[3], "GET", &uri, None).await;
    assert_eq!(
        (&v["host"]["name"], &v["names_hidden"], &v["guests"]),
        (&json!("P1"), &json!(true), &json!(false))
    );

    hosts[0]
        .send(json!({ "type": "open", "open": false }))
        .await;
    hosts[0].until(|v| v["settings"]["open"] == false).await;
    let rooms = list(&u[3]).await;
    assert_eq!((rooms.len(), &rooms[0]["code"]), (1, &json!(codes[1])));

    // Only with an account, and not too often.
    let r = s.raw("GET", "/api/live/open", None, "10.0.0.1").await;
    assert_eq!(r.status, 401);
    for _ in 0..3 {
        list(&u[3]).await;
    }
    let (st, _) = s.call(&u[3], "GET", "/api/live/open", None).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
}
