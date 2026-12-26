//! Live Match (docs/API.md "Live Match"): room endpoints and the WebSocket of each player. The
//! rules live in `crate::live`; here a connection only reads, checks and forwards messages.

use crate::{
    auth::{AnyUser, CurrentUser},
    avatar::Avatar,
    duel::Reaction,
    error::{ApiJson, AppError, AppResult},
    live::{
        self,
        hub::{Conn, Entry, Hub, ToClient, ToRoom, CLIENT_QUEUE},
        room::{close, Action, Identity},
        Catalog, Settings, MAX_PLAYERS,
    },
    models::User,
    progress::{load_curriculum, load_progress, Curriculum},
    state::AppState,
};
use axum::{
    extract::{
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
        FromRequestParts, Path, State,
    },
    http::{header, request::Parts, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{mpsc, oneshot};

/// Client messages: at most this long…
const MAX_MESSAGE: usize = 1024;
/// …anything over this ends the connection without being read.
const MAX_FRAME: usize = 16 * 1024;
/// About 10 messages per second, with short bursts.
const PER_SECOND: f64 = 10.0;
const BURST: f64 = 20.0;
/// A client that doesn't take a message in this time is gone.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(1);

// ------------------------------------------------------------------ helpers

/// Playable topics of the curriculum.
async fn catalog(cur: &Curriculum) -> AppResult<Catalog> {
    // The first call works out which topics can be played.
    let keys = tokio::task::spawn_blocking(live::eligible_keys)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    Ok(cur
        .skills
        .iter()
        .filter(|s| keys.contains(s.key.as_str()))
        .map(|s| (s.id, s.key.clone()))
        .collect())
}

async fn identity(st: &AppState, cur: &Curriculum, user: &User) -> AppResult<Identity> {
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    Ok(Identity {
        user_id: user.id,
        name: user.username.clone(),
        avatar: Avatar::resolve(user.id, user.avatar.as_ref()),
        unlocked: cur.unlocked(&progress),
    })
}

/// Code lookups and socket opens (also of rooms that don't exist): the guard against guessing.
fn check_join_limit(st: &AppState, user_id: i64) -> AppResult<()> {
    if st.live_join_limiter.check(&format!("live-join|{user_id}")) {
        Ok(())
    } else {
        Err(AppError::RateLimited)
    }
}

/// `Origin` is this very site: a page of another site can't use the player's cookie.
fn same_origin(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    let (Some(origin), Some(host)) = (text(header::ORIGIN), text(header::HOST)) else {
        return false;
    };
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    let port = match scheme {
        "https" => ":443",
        "http" => ":80",
        _ => return false,
    };
    let bare = |a: &str| {
        let a = a.to_ascii_lowercase();
        a.strip_suffix(port).map(str::to_string).unwrap_or(a)
    };
    !authority.is_empty() && bare(authority) == bare(host)
}

// ------------------------------------------------------------------ REST

#[derive(Serialize)]
pub struct TopicsOut {
    skill_ids: Vec<i32>,
}

pub async fn topics(
    State(st): State<AppState>,
    CurrentUser(_): CurrentUser,
) -> AppResult<Json<TopicsOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let catalog = catalog(&cur).await?;
    Ok(Json(TopicsOut {
        skill_ids: cur
            .skills
            .iter()
            .map(|s| s.id)
            .filter(|id| catalog.contains_key(id))
            .collect(),
    }))
}

pub async fn mine(State(st): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    Json(json!({ "code": st.live.room_of(user.id) }))
}

#[derive(Deserialize)]
pub struct SettingsReq {
    skill_ids: Vec<i32>,
    questions: usize,
    pace: String,
    host_plays: bool,
}

impl SettingsReq {
    fn check(self, catalog: &Catalog) -> AppResult<Settings> {
        Settings::check(
            catalog,
            self.skill_ids,
            self.questions,
            &self.pace,
            self.host_plays,
        )
    }
}

pub async fn create(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<SettingsReq>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if !st
        .live_create_limiter
        .check(&format!("live-create|{}", user.id))
    {
        return Err(AppError::RateLimited);
    }
    let cur = load_curriculum(&st.pool).await?;
    let catalog = catalog(&cur).await?;
    let settings = req.check(&catalog)?;
    let host = identity(&st, &cur, &user).await?;
    let code = st.live.create(host, Arc::new(catalog), settings)?;
    Ok((StatusCode::CREATED, Json(json!({ "code": code }))))
}

pub async fn info(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(code): Path<String>,
) -> AppResult<Json<Value>> {
    check_join_limit(&st, user.id)?;
    let not_found = || AppError::not_found("no open live match with this code");
    let (code, entry) = st.live.find(&code).ok_or_else(not_found)?;
    let s = entry.summary();
    let reason = s.reason(user.id);
    let (Some((name, avatar)), Some(settings)) = (s.host, s.settings) else {
        return Err(not_found());
    };
    Ok(Json(json!({
        "code": code,
        "host": { "name": name, "avatar": avatar },
        "phase": s.phase,
        "players": s.players,
        "max_players": MAX_PLAYERS,
        "skill_ids": settings.skill_ids,
        "questions": settings.questions,
        "pace": settings.pace.as_str(),
        "can_join": reason.is_none(),
        "reason": reason,
    })))
}

// ------------------------------------------------------------------ WebSocket

/// The caller and the hash of their session token, to check it again later.
pub struct Player {
    user: User,
    token_hash: String,
}

impl FromRequestParts<AppState> for Player {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, st: &AppState) -> Result<Self, AppError> {
        if !same_origin(&parts.headers) {
            return Err(AppError::forbidden("wrong origin"));
        }
        let AnyUser { user, token_hash } = AnyUser::from_request_parts(parts, st).await?;
        if user.must_change_password {
            return Err(AppError::PasswordChangeRequired);
        }
        Ok(Self { user, token_hash })
    }
}

pub async fn socket(
    State(st): State<AppState>,
    player: Player,
    Path(code): Path<String>,
    ws: WebSocketUpgrade,
) -> AppResult<Response> {
    check_join_limit(&st, player.user.id)?;
    let cur = load_curriculum(&st.pool).await?;
    let who = identity(&st, &cur, &player.user).await?;
    Ok(ws
        .max_message_size(MAX_FRAME)
        .max_frame_size(MAX_FRAME)
        .on_upgrade(move |ws| connection(ws, st, code, who, player.token_hash)))
}

async fn connection(
    mut ws: WebSocket,
    st: AppState,
    code: String,
    who: Identity,
    token_hash: String,
) {
    let _busy = st.live.busy();
    let code = match st.live.find(&code) {
        Some((_, entry)) => play(&mut ws, &st, &entry, who, &token_hash).await,
        None => Some(close::NOT_FOUND),
    };
    let Some(code) = code else {
        return;
    };
    // Say why, and give the client a moment to read it before the connection goes.
    let goodbye = async {
        let frame = CloseFrame {
            code,
            reason: "".into(),
        };
        if ws.send(Message::Close(Some(frame))).await.is_ok() {
            while let Some(Ok(_)) = ws.recv().await {}
        }
    };
    let _ = tokio::time::timeout(CLOSE_TIMEOUT, goodbye).await;
}

/// Joins the room and stays until one side ends it. `Some` = close code to send.
async fn play(
    ws: &mut WebSocket,
    st: &AppState,
    entry: &Entry,
    who: Identity,
    token_hash: &str,
) -> Option<u16> {
    let id = st.live.next_id();
    let (out, inbox) = mpsc::channel(CLIENT_QUEUE);
    let (close, closed) = oneshot::channel();
    let join = ToRoom::Connect(Box::new(who), Conn { id, out, close });
    if entry.to_room.send(join).await.is_err() {
        return Some(close::NOT_FOUND);
    }
    let mut pump = Pump {
        ws,
        entry,
        id,
        pings: VecDeque::new(),
        ping_number: 0,
        tokens: BURST,
        refilled: Instant::now(),
    };
    let session = session_ended(&st.pool, token_hash, st.live.timing.session_check);
    let code = pump.run(&st.live, inbox, closed, session).await;
    let _ = entry.to_room.send(ToRoom::Gone(id)).await;
    code
}

/// Returns once the login session is no longer valid.
async fn session_ended(pool: &PgPool, token_hash: &str, every: Duration) {
    loop {
        tokio::time::sleep(every).await;
        let valid: Result<bool, _> = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM auth_sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.expires_at > now() AND NOT u.must_change_password)",
        )
        .bind(token_hash)
        .fetch_one(pool)
        .await;
        // A database hiccup never throws anybody out.
        if matches!(valid, Ok(false)) {
            return;
        }
    }
}

struct Pump<'a> {
    ws: &'a mut WebSocket,
    entry: &'a Entry,
    id: u64,
    /// Pings on their way.
    pings: VecDeque<(u64, Instant)>,
    ping_number: u64,
    tokens: f64,
    refilled: Instant,
}

impl Pump<'_> {
    async fn run(
        &mut self,
        hub: &Hub,
        mut inbox: mpsc::Receiver<ToClient>,
        mut closed: oneshot::Receiver<u16>,
        session: impl std::future::Future<Output = ()>,
    ) -> Option<u16> {
        tokio::pin!(session);
        let every = hub.timing.ping_every;
        let mut ping = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
        let mut heard = Instant::now();
        loop {
            let silent = tokio::time::Instant::from_std(heard + hub.timing.silent);
            let msg = tokio::select! {
                biased;
                // Dropped without a code: the room is gone.
                code = &mut closed => return Some(code.unwrap_or(close::ROOM_CLOSED)),
                () = &mut session => return Some(close::SESSION),
                _ = tokio::time::sleep_until(silent) => return None,
                got = self.ws.recv() => {
                    let Some(Ok(msg)) = got else {
                        return None;
                    };
                    heard = Instant::now();
                    match self.read(msg, heard) {
                        Read::Room(msg) => {
                            if self.entry.to_room.send(msg).await.is_err() {
                                return Some(close::ROOM_CLOSED);
                            }
                            continue;
                        }
                        Read::Nothing => continue,
                        Read::TooMany => return Some(close::TOO_MANY),
                        Read::Bye => return None,
                    }
                }
                _ = ping.tick() => self.ping(),
                out = inbox.recv() => match out {
                    Some(ToClient::Text(t)) => Message::Text(t.into()),
                    Some(ToClient::Ping) => self.ping(),
                    // The room let go of this connection: `closed` says why.
                    None => return Some((&mut closed).await.unwrap_or(close::ROOM_CLOSED)),
                },
            };
            tokio::select! {
                biased;
                code = &mut closed => return Some(code.unwrap_or(close::ROOM_CLOSED)),
                sent = tokio::time::timeout(SEND_TIMEOUT, self.ws.send(msg)) => {
                    if !matches!(sent, Ok(Ok(()))) {
                        return None;
                    }
                }
            }
        }
    }

    fn ping(&mut self) -> Message {
        self.ping_number += 1;
        if self.pings.len() == 8 {
            self.pings.pop_front();
        }
        self.pings.push_back((self.ping_number, Instant::now()));
        Message::Ping(self.ping_number.to_be_bytes().to_vec().into())
    }

    fn read(&mut self, msg: Message, now: Instant) -> Read {
        if let Message::Pong(data) = &msg {
            let number = <[u8; 8]>::try_from(&data[..]).map(u64::from_be_bytes).ok();
            if let Some(i) = self.pings.iter().position(|(n, _)| Some(*n) == number) {
                let sent = self.pings.drain(..=i).next_back().map_or(now, |(_, at)| at);
                return Read::Room(ToRoom::RoundTrip(self.id, now - sent));
            }
        }
        if matches!(msg, Message::Close(_)) {
            return Read::Bye;
        }
        let since = now.duration_since(self.refilled).as_secs_f64();
        self.refilled = now;
        self.tokens = (self.tokens + since * PER_SECOND).min(BURST);
        if self.tokens < 1.0 {
            return Read::TooMany;
        }
        self.tokens -= 1.0;
        let action = match &msg {
            Message::Ping(_) | Message::Pong(_) => return Read::Nothing,
            Message::Text(t) if t.len() <= MAX_MESSAGE => {
                parse_message(t, &self.entry.catalog, now)
            }
            _ => Err("bad_message"),
        };
        Read::Room(match action {
            Ok(a) => ToRoom::Act(self.id, a),
            Err(code) => ToRoom::Refuse(self.id, code),
        })
    }
}

enum Read {
    Room(ToRoom),
    Nothing,
    TooMany,
    Bye,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMessage {
    Answer {
        round: usize,
        answer: Value,
        #[serde(default)]
        elapsed_ms: Value,
    },
    Start,
    Lock {
        locked: bool,
    },
    Remove {
        id: u32,
    },
    End,
    Again,
    Settings(SettingsReq),
    Reaction {
        reaction: Reaction,
    },
    Leave,
}

fn parse_message(text: &str, catalog: &Catalog, now: Instant) -> Result<Action, &'static str> {
    let msg: ClientMessage = serde_json::from_str(text).map_err(|_| "bad_message")?;
    Ok(match msg {
        ClientMessage::Answer {
            round,
            answer,
            elapsed_ms,
        } => Action::Answer {
            round,
            answer,
            elapsed_ms: elapsed_ms.as_u64(),
            arrived: now,
        },
        ClientMessage::Start => Action::Start,
        ClientMessage::Lock { locked } => Action::Lock(locked),
        ClientMessage::Remove { id } => Action::Remove(id),
        ClientMessage::End => Action::End,
        ClientMessage::Again => Action::Again,
        ClientMessage::Settings(s) => {
            Action::Settings(s.check(catalog).map_err(|_| "invalid_settings")?)
        }
        ClientMessage::Reaction { reaction } => Action::Reaction(reaction),
        ClientMessage::Leave => Action::Leave,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_must_be_this_host() {
        let check = |origin: Option<&str>, host: &str| {
            let mut h = HeaderMap::new();
            if let Some(o) = origin {
                h.insert(header::ORIGIN, o.parse().unwrap());
            }
            h.insert(header::HOST, host.parse().unwrap());
            same_origin(&h)
        };
        for (origin, host) in [
            ("https://mathclass.example", "mathclass.example"),
            ("https://mathclass.example", "MathClass.example:443"),
            ("https://10.0.0.2:10000", "10.0.0.2:10000"),
            ("http://localhost:8080", "localhost:8080"),
            ("http://localhost", "localhost:80"),
        ] {
            assert!(check(Some(origin), host), "{origin} {host}");
        }
        for (origin, host) in [
            ("https://evil.example", "mathclass.example"),
            (
                "https://mathclass.example.evil.example",
                "mathclass.example",
            ),
            ("https://mathclass.example:444", "mathclass.example"),
            ("https://", "mathclass.example"),
            ("null", "mathclass.example"),
            ("file://mathclass.example", "mathclass.example"),
        ] {
            assert!(!check(Some(origin), host), "{origin} {host}");
        }
        assert!(!check(None, "mathclass.example"));
    }

    #[test]
    fn client_messages() {
        let now = Instant::now();
        let catalog = Catalog::from([(4, "add_within_20".to_string())]);
        let parse = |t: &str| parse_message(t, &catalog, now);
        for (text, elapsed) in [
            (
                r#"{"type":"answer","round":2,"answer":"5","elapsed_ms":1200}"#,
                Some(1200),
            ),
            (r#"{"type":"answer","round":2,"answer":5}"#, None),
            (
                r#"{"type":"answer","round":2,"answer":"5","elapsed_ms":-3}"#,
                None,
            ),
            (
                r#"{"type":"answer","round":2,"answer":"5","elapsed_ms":"x"}"#,
                None,
            ),
        ] {
            match parse(text) {
                Ok(Action::Answer {
                    round: 2,
                    elapsed_ms,
                    ..
                }) => assert_eq!(elapsed_ms, elapsed, "{text}"),
                other => panic!("{text}: {other:?}"),
            }
        }
        for bad in [
            "",
            "x",
            "[]",
            "{}",
            r#"{"type":"chat","text":"hi"}"#,
            r#"{"type":"reaction","reaction":"hello"}"#,
            r#"{"type":"answer"}"#,
            r#"{"type":"remove","id":-1}"#,
        ] {
            assert_eq!(parse(bad).unwrap_err(), "bad_message", "{bad}");
        }
        let settings = |ids: &str, questions: u8, pace: &str| {
            parse(&format!(
                r#"{{"type":"settings","skill_ids":{ids},"questions":{questions},"pace":"{pace}","host_plays":true}}"#
            ))
        };
        assert!(matches!(
            settings("[4]", 5, "quick"),
            Ok(Action::Settings(_))
        ));
        for (ids, questions, pace) in [
            ("[]", 5, "quick"),
            ("[4,4]", 5, "quick"),
            ("[9]", 5, "quick"),
            ("[4]", 6, "quick"),
            ("[4]", 5, "slow"),
        ] {
            assert_eq!(
                settings(ids, questions, pace).unwrap_err(),
                "invalid_settings"
            );
        }
    }
}
