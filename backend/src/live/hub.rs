//! The open rooms, in memory. Each room has its own task, the only owner of its [`Room`]; it is
//! reached through a queue, and what the REST endpoints need is a [`Summary`] that the task
//! refreshes. A client that doesn't read fast enough is dropped, never waited for.

use super::{
    guests::{GuestId, Tokens},
    make_questions, new_code,
    room::{close, Action, Effect, Finished, Identity, Key, MemberId, Room, Summary},
    Catalog, LiveQuestion, Settings, Timing, INSERT_MATCH_SQL, INSERT_PLAYERS_SQL, MAX_ROOMS,
};
use crate::error::{AppError, AppResult};
use sqlx::PgPool;
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};
use tokio::sync::{mpsc, oneshot, watch};
use uuid::Uuid;

/// Messages waiting for one client before it is dropped.
pub const CLIENT_QUEUE: usize = 64;
const ROOM_QUEUE: usize = 1024;
/// Rooms in one answer of the list of open rooms.
pub const MAX_LISTED: usize = 50;
/// "Try again later": the client was too slow and may reconnect.
const TOO_SLOW: u16 = 1013;

pub type MakeQuestions = fn(&Catalog, &Settings) -> Option<Vec<LiveQuestion>>;

pub enum ToClient {
    Text(String),
    Ping,
}

/// A connection as the room sees it.
pub struct Conn {
    pub id: u64,
    pub out: mpsc::Sender<ToClient>,
    /// Ends the connection with this code (dropped unused = the room is gone).
    pub close: oneshot::Sender<u16>,
}

pub enum ToRoom {
    Connect(Box<Identity>, Conn),
    Act(u64, Action),
    Refuse(u64, &'static str),
    RoundTrip(u64, Duration),
    Gone(u64),
}

/// An open room, seen from outside.
pub struct Entry {
    pub order: u64,
    pub catalog: Arc<Catalog>,
    /// People without an account may join.
    pub guests: bool,
    pub to_room: mpsc::Sender<ToRoom>,
    summary: Mutex<Summary>,
    tokens: Mutex<Tokens>,
    /// How long a token that nobody plays with is valid.
    token_ttl: Duration,
}

impl Entry {
    pub fn summary(&self) -> Summary {
        lock(&self.summary).clone()
    }

    /// The guest of this room with this token.
    pub fn guest(&self, token: &str) -> Option<GuestId> {
        let known = self.summary().guests;
        lock(&self.tokens).find(token, &known, self.token_ttl, Instant::now())
    }

    /// The token of a new guest: they join with it when they connect.
    pub fn new_guest(&self) -> String {
        let known = self.summary().guests;
        lock(&self.tokens).issue(&known, self.token_ttl, Instant::now())
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Hub {
    pub timing: Timing,
    make: MakeQuestions,
    pool: PgPool,
    rooms: Mutex<HashMap<String, Arc<Entry>>>,
    counter: AtomicU64,
    /// Open sockets and matches being saved.
    busy: AtomicUsize,
    stop: watch::Sender<bool>,
}

/// Counts as busy until dropped.
pub struct Busy(Arc<Hub>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.busy.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Forgets the room when its task ends, however it ends.
struct Registered(Arc<Hub>, String);

impl Registered {
    fn forget(&self) {
        lock(&self.0.rooms).remove(&self.1);
    }
}

impl Drop for Registered {
    fn drop(&mut self) {
        self.forget();
    }
}

impl Hub {
    pub fn new(pool: PgPool) -> Arc<Self> {
        Self::with(pool, Timing::DEFAULT, make_questions)
    }

    pub fn with(pool: PgPool, timing: Timing, make: MakeQuestions) -> Arc<Self> {
        Arc::new(Self {
            timing,
            make,
            pool,
            rooms: Mutex::default(),
            counter: AtomicU64::new(0),
            busy: AtomicUsize::new(0),
            stop: watch::channel(false).0,
        })
    }

    pub fn next_id(&self) -> u64 {
        self.counter.fetch_add(1, Ordering::Relaxed)
    }

    pub fn busy(self: &Arc<Self>) -> Busy {
        self.busy.fetch_add(1, Ordering::SeqCst);
        Busy(self.clone())
    }

    /// Opens a room and returns its code.
    pub fn create(
        self: &Arc<Self>,
        host: Identity,
        catalog: Arc<Catalog>,
        settings: Settings,
    ) -> AppResult<String> {
        let mut rooms = lock(&self.rooms);
        let hosted = rooms.iter().find(|(_, e)| {
            host.key.user().is_some() && lock(&e.summary).host_user == host.key.user()
        });
        if let Some((code, _)) = hosted {
            return Err(AppError::LiveRoomOpen { code: code.clone() });
        }
        if rooms.len() >= MAX_ROOMS || *self.stop.borrow() {
            return Err(AppError::LiveBusy);
        }
        let code = {
            let mut rng = rand::thread_rng();
            loop {
                let code = new_code(&mut rng);
                if !rooms.contains_key(&code) {
                    break code;
                }
            }
        };
        let make = {
            let (make, catalog) = (self.make, catalog.clone());
            Box::new(move |s: &Settings| make(&catalog, s))
        };
        let guests = settings.guests;
        let room = Room::new(
            code.clone(),
            self.timing,
            settings,
            host,
            make,
            Instant::now(),
        );
        let (to_room, queue) = mpsc::channel(ROOM_QUEUE);
        let entry = Arc::new(Entry {
            order: self.next_id(),
            catalog,
            guests,
            to_room,
            summary: Mutex::new(room.summary()),
            tokens: Mutex::default(),
            token_ttl: self.timing.guest_token,
        });
        rooms.insert(code.clone(), entry.clone());
        let registered = Registered(self.clone(), code.clone());
        tokio::spawn(run(registered, entry, room, queue));
        Ok(code)
    }

    /// The open room with this code (any case, spaces ignored).
    pub fn find(&self, code: &str) -> Option<(String, Arc<Entry>)> {
        let code = code.trim().to_ascii_uppercase();
        let entry = lock(&self.rooms).get(&code).cloned()?;
        Some((code, entry))
    }

    /// The same, for somebody without a session: a room without guests doesn't exist for them.
    pub fn find_with_guests(&self, code: &str) -> Option<(String, Arc<Entry>)> {
        self.find(code).filter(|(_, e)| e.guests)
    }

    /// The open room of this user: the one they host, else the newest they are in.
    pub fn room_of(&self, user: i64) -> Option<String> {
        lock(&self.rooms)
            .iter()
            .filter_map(|(code, e)| {
                let s = lock(&e.summary);
                let host = s.host_user == Some(user);
                (host || s.users.contains(&Key::User(user)))
                    .then(|| ((host, e.order), code.clone()))
            })
            .max()
            .map(|(_, code)| code)
    }

    /// The rooms this user may find in the list, the newest first.
    pub fn open_for(&self, user: i64) -> Vec<(String, Summary)> {
        let now = Instant::now();
        let mut found: Vec<_> = lock(&self.rooms)
            .iter()
            .filter_map(|(code, e)| {
                let s = lock(&e.summary);
                s.listed_for(Key::User(user), now)
                    .then(|| (e.order, code.clone(), s.clone()))
            })
            .collect();
        found.sort_by_key(|(order, ..)| std::cmp::Reverse(*order));
        found.truncate(MAX_LISTED);
        found.into_iter().map(|(_, code, s)| (code, s)).collect()
    }

    /// Matches being played.
    pub fn playing(&self) -> usize {
        lock(&self.rooms)
            .values()
            .filter(|e| lock(&e.summary).playing)
            .count()
    }

    /// Closes every room and accepts no more.
    pub fn shutdown(&self) {
        self.stop.send_replace(true);
    }

    /// Waits until the sockets are closed and the finished matches saved, at most `max`.
    pub async fn drained(&self, max: Duration) {
        let end = Instant::now() + max;
        while self.busy.load(Ordering::SeqCst) > 0 && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn save(self: &Arc<Self>, match_: Finished) {
        let busy = self.busy();
        let pool = self.pool.clone();
        tokio::spawn(async move {
            let _busy = busy;
            if let Err(e) = save(&pool, &match_).await {
                tracing::error!(error = %e, "live match not saved");
            }
        });
    }
}

async fn save(pool: &PgPool, m: &Finished) -> Result<(), sqlx::Error> {
    let id = Uuid::new_v4();
    let finished = chrono::Utc::now();
    let started = finished - chrono::Duration::from_std(m.lasted).unwrap_or_default();
    let mut tx = pool.begin().await?;
    sqlx::query(INSERT_MATCH_SQL)
        .bind(id)
        .bind(&m.settings.skill_ids)
        .bind(m.settings.questions as i32)
        .bind(m.rounds_played as i32)
        .bind(m.settings.pace.as_str())
        .bind(m.sudden_death)
        .bind(started)
        .bind(finished)
        .execute(&mut *tx)
        .await?;
    let p = &m.players;
    sqlx::query(INSERT_PLAYERS_SQL)
        .bind(id)
        .bind(p.iter().map(|p| p.user_id).collect::<Vec<_>>())
        .bind(p.iter().map(|p| p.score).collect::<Vec<_>>())
        .bind(p.iter().map(|p| p.position).collect::<Vec<_>>())
        .bind(p.iter().map(|p| p.winner).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

// ------------------------------------------------------------------ the room's task

struct Task {
    registered: Registered,
    entry: Arc<Entry>,
    room: Room,
    conns: HashMap<MemberId, Conn>,
}

async fn run(
    registered: Registered,
    entry: Arc<Entry>,
    room: Room,
    mut queue: mpsc::Receiver<ToRoom>,
) {
    let mut stop = registered.0.stop.subscribe();
    let mut task = Task {
        registered,
        entry,
        room,
        conns: HashMap::new(),
    };
    loop {
        let due = task.room.deadline();
        let timer = async {
            match due {
                Some(at) => tokio::time::sleep_until(at.into()).await,
                None => std::future::pending().await,
            }
        };
        // Messages before timers: an answer that is already here is judged first.
        tokio::select! {
            biased;
            _ = stop.wait_for(|s| *s) => {
                task.close_all();
                break;
            }
            msg = queue.recv() => match msg {
                Some(msg) => task.handle(msg),
                None => break,
            },
            _ = timer => task.room.tick(Instant::now()),
        }
        task.carry_out();
        if task.room.is_closed() {
            break;
        }
    }
}

impl Task {
    fn member_of(&self, conn: u64) -> Option<MemberId> {
        self.conns
            .iter()
            .find(|(_, c)| c.id == conn)
            .map(|(id, _)| *id)
    }

    fn handle(&mut self, msg: ToRoom) {
        let now = Instant::now();
        match msg {
            ToRoom::Connect(who, conn) => match self.room.connect(*who, now) {
                Ok(member) => {
                    if let Some(old) = self.conns.insert(member, conn) {
                        let _ = old.close.send(close::REPLACED);
                    }
                }
                Err(code) => {
                    let _ = conn.close.send(code);
                }
            },
            // Messages of a connection that was replaced or closed are ignored.
            ToRoom::Act(conn, action) => {
                if let Some(id) = self.member_of(conn) {
                    self.room.act(id, action, now);
                }
            }
            ToRoom::Refuse(conn, code) => {
                if let Some(id) = self.member_of(conn) {
                    self.room.error(id, code);
                }
            }
            ToRoom::RoundTrip(conn, rtt) => {
                if let Some(id) = self.member_of(conn) {
                    self.room.round_trip(id, rtt);
                }
            }
            ToRoom::Gone(conn) => {
                if let Some(id) = self.member_of(conn) {
                    self.conns.remove(&id);
                    self.room.disconnect(id, now);
                }
            }
        }
    }

    /// Carries out the effects; dropping a slow client causes new ones.
    fn carry_out(&mut self) {
        loop {
            // First what REST says, so that a client told something never reads older news there.
            *lock(&self.entry.summary) = self.room.summary();
            if self.room.is_closed() {
                self.registered.forget();
            }
            let effects = self.room.take_effects();
            if effects.is_empty() {
                return;
            }
            let mut slow = Vec::new();
            for e in effects {
                match e {
                    Effect::Send(id, msg) => {
                        if !self.send(id, ToClient::Text(msg.to_string())) {
                            slow.push(id);
                        }
                    }
                    Effect::Ping(id) => {
                        self.send(id, ToClient::Ping);
                    }
                    Effect::Close(id, code) => self.close(id, code),
                    Effect::Save(m) => self.registered.0.save(m),
                    Effect::CloseRoom => self.close_all(),
                }
            }
            for id in slow {
                self.close(id, TOO_SLOW);
                self.room.disconnect(id, Instant::now());
            }
        }
    }

    /// `false` = the queue of this client is full.
    fn send(&self, id: MemberId, msg: ToClient) -> bool {
        match self.conns.get(&id) {
            Some(c) => !matches!(c.out.try_send(msg), Err(mpsc::error::TrySendError::Full(_))),
            None => true,
        }
    }

    fn close(&mut self, id: MemberId, code: u16) {
        if let Some(c) = self.conns.remove(&id) {
            let _ = c.close.send(code);
        }
    }

    fn close_all(&mut self) {
        for (_, c) in self.conns.drain() {
            let _ = c.close.send(close::ROOM_CLOSED);
        }
    }
}
