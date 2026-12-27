//! Live Match (docs/API.md "Live Match"): room endpoints and the WebSocket of each player. The
//! rules live in `crate::live`; here a connection only reads, checks and forwards messages.

use crate::{
    auth::{cookie, guest_cookie, AnyUser, ClientIp, CurrentUser, RateLimiter, GUEST_COOKIE},
    avatar::Avatar,
    duel::Reaction,
    error::{ApiJson, AppError, AppResult},
    live::{
        self,
        guests::GuestId,
        hub::{Conn, Entry, Hub, ToClient, ToRoom, CLIENT_QUEUE},
        room::{close, Account, Action, Identity, Key},
        Catalog, Settings, Topic, MAX_PLAYERS,
    },
    models::User,
    progress::{load_curriculum, load_progress, Curriculum},
    state::AppState,
};
use axum::{
    extract::{
        rejection::PathRejection,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
        FromRequestParts, Path, State,
    },
    http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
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
        .filter_map(|s| {
            let world = cur.worlds.iter().find(|w| w.id == s.world_id)?;
            let topic = Topic {
                key: s.key.clone(),
                world_key: world.key.clone(),
                title: s.title.0.clone(),
            };
            Some((s.id, topic))
        })
        .collect())
}

async fn identity(st: &AppState, cur: &Curriculum, user: &User) -> AppResult<Identity> {
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    Ok(Identity {
        key: Key::User(user.id),
        account: Some(Account {
            name: user.username.clone(),
            avatar: Avatar::resolve(user.id, user.avatar.as_ref()),
        }),
        unlocked: cur.unlocked(&progress),
    })
}

fn within(limiter: &RateLimiter, key: &str) -> AppResult<()> {
    if limiter.check(key) {
        Ok(())
    } else {
        Err(AppError::RateLimited)
    }
}

/// Code lookups and socket opens (also of rooms that don't exist): the guard against guessing.
fn check_join_limit(st: &AppState, user_id: i64) -> AppResult<()> {
    within(&st.live_join_limiter, &format!("live-join|{user_id}"))
}

/// The code of the path. One that can't be read is an unknown one.
type CodePath = Result<Path<String>, PathRejection>;

fn code_of(path: CodePath) -> String {
    path.map(|Path(code)| code).unwrap_or_default()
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

/// Refuses requests that don't come from this very site.
pub struct SameOrigin;

impl FromRequestParts<AppState> for SameOrigin {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _: &AppState) -> Result<Self, AppError> {
        if same_origin(&parts.headers) {
            Ok(Self)
        } else {
            Err(AppError::forbidden("wrong origin"))
        }
    }
}

/// Somebody who may have a session, or a guest token of some room. The session always wins.
pub enum Visitor {
    Account(Box<AnyUser>),
    Guest(Option<String>),
}

impl FromRequestParts<AppState> for Visitor {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, st: &AppState) -> Result<Self, AppError> {
        match AnyUser::from_request_parts(parts, st).await {
            Ok(u) if u.user.must_change_password => Err(AppError::PasswordChangeRequired),
            Ok(u) => Ok(Self::Account(Box::new(u))),
            Err(AppError::Unauthorized) => Ok(Self::Guest(cookie(&parts.headers, GUEST_COOKIE))),
            Err(e) => Err(e),
        }
    }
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

/// The rooms whose host lets everybody find them. It never says who is there.
pub async fn open(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<Value>> {
    within(&st.live_open_limiter, &format!("live-open|{}", user.id))?;
    let rooms: Vec<Value> = st
        .live
        .open_for(user.id)
        .into_iter()
        .filter_map(|(code, s)| {
            let settings = s.settings?;
            Some(json!({
                "code": code,
                "skill_ids": settings.skill_ids,
                "questions": settings.questions,
                "pace": settings.pace.as_str(),
                "players": s.players,
                "max_players": MAX_PLAYERS,
            }))
        })
        .collect();
    Ok(Json(json!({ "rooms": rooms })))
}

#[derive(Deserialize)]
pub struct SettingsReq {
    skill_ids: Vec<i32>,
    questions: usize,
    pace: String,
    host_plays: bool,
    /// Missing: no guests in a new room, unchanged in an open one.
    #[serde(default)]
    guests: Option<bool>,
    /// Only for a new room (missing: not listed); an open one uses `open`.
    #[serde(default)]
    open: bool,
}

impl SettingsReq {
    fn check(self, catalog: &Catalog, guests: bool) -> AppResult<Settings> {
        Settings::check(
            catalog,
            self.skill_ids,
            self.questions,
            &self.pace,
            self.host_plays,
            self.guests.unwrap_or(guests),
            self.open,
        )
    }
}

pub async fn create(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<SettingsReq>,
) -> AppResult<(StatusCode, Json<Value>)> {
    within(&st.live_create_limiter, &format!("live-create|{}", user.id))?;
    let cur = load_curriculum(&st.pool).await?;
    let catalog = catalog(&cur).await?;
    let settings = req.check(&catalog, false)?;
    let host = identity(&st, &cur, &user).await?;
    let code = st.live.create(host, Arc::new(catalog), settings)?;
    Ok((StatusCode::CREATED, Json(json!({ "code": code }))))
}

pub async fn info(
    State(st): State<AppState>,
    ClientIp(ip): ClientIp,
    visitor: Visitor,
    code: CodePath,
) -> AppResult<Json<Value>> {
    let code = code_of(code);
    let not_found = || AppError::not_found("no open live match with this code");
    let (code, entry, who) = match &visitor {
        Visitor::Account(u) => {
            check_join_limit(&st, u.user.id)?;
            let (code, entry) = st.live.find(&code).ok_or_else(not_found)?;
            (code, entry, Some(Key::User(u.user.id)))
        }
        // Without a session, a room without guests is one more unknown code.
        Visitor::Guest(token) => {
            let found = st.live.find_with_guests(&code);
            let guest = known_guest(&found, token.as_deref());
            if guest.is_none() {
                let limiter = &st.live_guest_lookup_limiter;
                within(limiter, &format!("live-guest-lookup|{ip}"))?;
            }
            let (code, entry) = found.ok_or(AppError::Unauthorized)?;
            (code, entry, guest.map(Key::Guest))
        }
    };
    let s = entry.summary();
    let reason = s.reason(who);
    let member = who.is_some_and(|k| s.users.contains(&k));
    let (Some(host), Some(settings)) = (s.host, s.settings) else {
        return Err(not_found());
    };
    // Guests can't read the curriculum.
    let skills = matches!(visitor, Visitor::Guest(_)).then_some(settings.skills);
    Ok(Json(json!({
        "code": code,
        "host": host,
        "guests": settings.guests,
        "names_hidden": settings.hidden,
        "skills": skills,
        "phase": s.phase,
        "players": s.players,
        "max_players": MAX_PLAYERS,
        "skill_ids": settings.skill_ids,
        "questions": settings.questions,
        "pace": settings.pace.as_str(),
        "can_join": reason.is_none(),
        "member": member,
        "reason": reason,
    })))
}

/// A guest of this room who comes back: free, so that others at the same address never keep them out.
fn known_guest(found: &Option<(String, Arc<Entry>)>, token: Option<&str>) -> Option<GuestId> {
    let (_, entry) = found.as_ref()?;
    entry.guest(token?)
}

/// "Play as a guest": the cookie that opens the socket. The player joins when connecting.
pub async fn join_as_guest(
    State(st): State<AppState>,
    _: SameOrigin,
    ClientIp(ip): ClientIp,
    visitor: Visitor,
    code: CodePath,
) -> AppResult<Response> {
    let Visitor::Guest(token) = visitor else {
        return Err(AppError::AlreadyLoggedIn);
    };
    let found = st.live.find_with_guests(&code_of(code));
    let known = known_guest(&found, token.as_deref());
    if known.is_none() {
        let limiter = &st.live_guest_join_limiter;
        within(limiter, &format!("live-guest-join|{ip}"))?;
    }
    let (code, entry) = found.ok_or(AppError::Unauthorized)?;
    let who = known.map(Key::Guest);
    if let Some(reason) = entry.summary().reason(who) {
        return Err(AppError::LiveNotJoinable { reason });
    }
    let (status, token) = match token.filter(|_| known.is_some()) {
        Some(token) => (StatusCode::OK, token),
        None => (StatusCode::CREATED, entry.new_guest()),
    };
    let cookie = guest_cookie(&token, &code, st.config.cookie_secure);
    let headers = [
        (header::SET_COOKIE, cookie),
        (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((status, headers, Json(json!({ "code": code }))).into_response())
}

// ------------------------------------------------------------------ WebSocket

/// Who opens a socket.
pub enum Player {
    /// The user, and the hash of their session token to check it again later.
    Account(Box<AnyUser>),
    /// A guest of this very room.
    Guest(Arc<Entry>, GuestId),
}

impl FromRequestParts<AppState> for Player {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, st: &AppState) -> Result<Self, AppError> {
        SameOrigin::from_request_parts(parts, st).await?;
        let token = match Visitor::from_request_parts(parts, st).await? {
            Visitor::Account(u) => return Ok(Self::Account(u)),
            Visitor::Guest(token) => token.ok_or(AppError::Unauthorized)?,
        };
        let code = code_of(Path::from_request_parts(parts, st).await);
        let (_, entry) = st
            .live
            .find_with_guests(&code)
            .ok_or(AppError::Unauthorized)?;
        let id = entry.guest(&token).ok_or(AppError::Unauthorized)?;
        Ok(Self::Guest(entry, id))
    }
}

pub async fn socket(
    State(st): State<AppState>,
    player: Player,
    code: CodePath,
    ws: WebSocketUpgrade,
) -> AppResult<Response> {
    let (entry, who, session) = match player {
        Player::Account(u) => {
            check_join_limit(&st, u.user.id)?;
            let cur = load_curriculum(&st.pool).await?;
            let who = identity(&st, &cur, &u.user).await?;
            let entry = st.live.find(&code_of(code)).map(|(_, e)| e);
            (entry, who, Some(u.token_hash))
        }
        Player::Guest(entry, id) => {
            let key = format!("live-join|guest|{}|{id}", entry.order);
            within(&st.live_join_limiter, &key)?;
            (Some(entry), Identity::guest(id), None)
        }
    };
    Ok(ws
        .max_message_size(MAX_FRAME)
        .max_frame_size(MAX_FRAME)
        .on_upgrade(move |ws| connection(ws, st, entry, who, session)))
}

async fn connection(
    mut ws: WebSocket,
    st: AppState,
    entry: Option<Arc<Entry>>,
    who: Identity,
    session: Option<String>,
) {
    let _busy = st.live.busy();
    let code = match entry {
        Some(entry) => play(&mut ws, &st, &entry, who, session.as_deref()).await,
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
    session: Option<&str>,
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
    let session = async {
        match session {
            Some(hash) => session_ended(&st.pool, hash, st.live.timing.session_check).await,
            // A guest's token lasts as long as the room.
            None => std::future::pending().await,
        }
    };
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
                parse_message(t, &self.entry.catalog, self.entry.guests, now)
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
    Open {
        open: bool,
    },
    ShowName {
        show: bool,
    },
    Leave,
}

fn parse_message(
    text: &str,
    catalog: &Catalog,
    guests: bool,
    now: Instant,
) -> Result<Action, &'static str> {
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
            Action::Settings(s.check(catalog, guests).map_err(|_| "invalid_settings")?)
        }
        ClientMessage::Reaction { reaction } => Action::Reaction(reaction),
        ClientMessage::Open { open } => Action::Open(open),
        ClientMessage::ShowName { show } => Action::ShowName(show),
        ClientMessage::Leave => Action::Leave,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::l10n::L10n;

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
        let topic = Topic {
            key: "add_within_20".into(),
            world_key: "numbers".into(),
            title: L10n::same("Add"),
        };
        let catalog = Catalog::from([(4, topic)]);
        let parse = |t: &str| parse_message(t, &catalog, true, now);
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
        // "guests" missing: as it is.
        assert!(matches!(
            settings("[4]", 5, "quick"),
            Ok(Action::Settings(s)) if s.guests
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
