//! One Live Match room: a pure state machine. Every event brings its time (`now`); the results
//! are the [`Effect`]s to carry out and the next [`Room::deadline`] at which to call
//! [`Room::tick`]. No clock, no IO, no database.
//!
//! What a player may know is decided in one place, [`Room::state_for`]: the answer only in the
//! reveal, never the scores or positions below the top 3. In a room with guests nobody's name or avatar
//! even gets in: [`Public::of`] is the only way to a [`Member`]'s.

use super::{guests::GuestId, LiveQuestion, Settings, Timing, MAX_PLAYERS, SUDDEN_QUESTIONS};
use crate::{
    avatar::Avatar,
    duel::Reaction,
    routes::sessions::{check_plain, given_answer},
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashSet, VecDeque},
    time::{Duration, Instant},
};

/// Number of a member in the room (never the user id).
pub type MemberId = u32;

/// WebSocket close codes (the client never reconnects after one of these).
pub mod close {
    pub const ROOM_CLOSED: u16 = 4000;
    pub const REPLACED: u16 = 4001;
    pub const REMOVED: u16 = 4003;
    pub const NOT_FOUND: u16 = 4004;
    pub const STARTED: u16 = 4005;
    pub const FULL: u16 = 4006;
    pub const LOCKED: u16 = 4007;
    pub const TOO_MANY: u16 = 4008;
    pub const SESSION: u16 = 4010;
}

const POINTS: [i32; 3] = [5, 3, 2];
const TOP_PLACES: usize = 3;
const TOP_ENTRIES: usize = 5;
const RTT_SAMPLES: usize = 5;
/// How long an open room stays in the list without its host: a phone drops the connection when the
/// host looks at another app.
pub(super) const LISTED_WITHOUT_HOST: Duration = Duration::from_secs(120);
const REACTION_EVERY: Duration = Duration::from_secs(1);

/// Who somebody is for the room: the same key returns to the same place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    User(i64),
    Guest(GuestId),
}

impl Key {
    pub fn user(self) -> Option<i64> {
        match self {
            Self::User(id) => Some(id),
            Self::Guest(_) => None,
        }
    }

    pub fn guest(self) -> Option<GuestId> {
        match self {
            Self::Guest(id) => Some(id),
            Self::User(_) => None,
        }
    }
}

/// Who is behind a connection. Of an account's name and avatar, others only see what
/// [`Public::of`] lets through.
#[derive(Debug, Clone)]
pub struct Identity {
    pub key: Key,
    /// `None` for a guest.
    pub account: Option<Account>,
    /// Skills the player has unlocked (to tell which topics are new to them).
    pub unlocked: HashSet<i32>,
}

#[derive(Debug, Clone)]
pub struct Account {
    pub name: String,
    pub avatar: Avatar,
}

impl Identity {
    pub fn guest(id: GuestId) -> Self {
        Self {
            key: Key::Guest(id),
            account: None,
            unlocked: HashSet::new(),
        }
    }
}

/// How everybody sees a member.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Public {
    pub name: String,
    pub avatar: Option<Avatar>,
}

impl Public {
    /// The one place that decides it. Where names are hidden everybody is a number, so that nobody
    /// can tell who has an account, nor who anybody is, unless they show it themselves.
    fn of(id: MemberId, account: Option<Account>, hidden: bool) -> Self {
        match account {
            Some(a) if !hidden => Self {
                name: a.name,
                avatar: Some(a.avatar),
            },
            _ => Self {
                name: format!("P{id}"),
                avatar: None,
            },
        }
    }
}

/// A checked client message.
#[derive(Debug, Clone)]
pub enum Action {
    Answer {
        round: usize,
        answer: Value,
        elapsed_ms: Option<u64>,
        /// When the message reached the server.
        arrived: Instant,
    },
    Start,
    Lock(bool),
    Remove(MemberId),
    End,
    Again,
    Settings(Settings),
    Reaction(Reaction),
    /// Listed, or not any more.
    Open(bool),
    /// Where names are hidden: the others see mine.
    ShowName(bool),
    Leave,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Send(MemberId, Value),
    /// Measure this connection's round trip.
    Ping(MemberId),
    Close(MemberId, u16),
    Save(Finished),
    /// The room is over: close every connection and forget it.
    CloseRoom,
}

/// A finished match, to be stored.
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    pub settings: Settings,
    pub rounds_played: usize,
    pub sudden_death: bool,
    pub lasted: Duration,
    pub players: Vec<FinishedPlayer>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FinishedPlayer {
    pub user_id: i64,
    pub score: i32,
    pub position: Option<i32>,
    pub winner: bool,
}

/// What the REST endpoints need to know, without asking the room's task.
#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub host_user: Option<i64>,
    pub host: Option<Public>,
    pub users: HashSet<Key>,
    /// Left the match being played (or a lobby where they still are the host); they may still return.
    pub away: HashSet<Key>,
    pub removed: HashSet<Key>,
    /// Guests with a place in the room or its results, or removed from it: their token stays valid.
    pub guests: HashSet<GuestId>,
    pub phase: &'static str,
    /// A match is being played (not the lobby nor the results).
    pub playing: bool,
    pub players: usize,
    /// No place for somebody new (an absent player gives theirs up).
    pub full: bool,
    pub locked: bool,
    /// Since when the host is not connected.
    pub host_gone: Option<Instant>,
    pub settings: Option<Settings>,
}

impl Summary {
    /// Whether `who`, who is not in it, finds this room in the list of open rooms.
    pub fn listed_for(&self, who: Key, now: Instant) -> bool {
        self.settings.as_ref().is_some_and(|s| s.open)
            && self
                .host_gone
                .is_none_or(|since| now < since + LISTED_WITHOUT_HOST)
            && self.phase == "lobby"
            && !self.users.contains(&who)
            && !self.away.contains(&who)
            && self.reason(Some(who)).is_none()
    }

    /// Why `who` (`None` = somebody new) can't join. `None` = they can.
    pub fn reason(&self, who: Option<Key>) -> Option<&'static str> {
        let among = |set: &HashSet<Key>| who.is_some_and(|k| set.contains(&k));
        if among(&self.removed) {
            Some("removed")
        } else if among(&self.users) || among(&self.away) {
            None
        } else if self.phase != "lobby" {
            Some("started")
        } else if self.locked {
            Some("locked")
        } else if self.full {
            Some("full")
        } else {
            None
        }
    }
}

/// This round's play of one member.
#[derive(Debug, Clone, Default)]
struct Play {
    tries_left: u8,
    tried: bool,
    done: bool,
    /// Effective answer time and arrival order of the correct answer.
    correct: Option<(Duration, u32)>,
    points: Option<i32>,
}

#[derive(Debug)]
struct Member {
    id: MemberId,
    key: Key,
    public: Public,
    account: Option<Account>,
    /// Shows their name where names are hidden.
    shows_name: bool,
    unlocked: HashSet<i32>,
    plays: bool,
    connected: bool,
    /// Since when the connection is lost (or the room exists, for a host who never connected).
    gone_since: Instant,
    /// Left on purpose (or removed in the results): not listed any more.
    left: bool,
    /// Left before the end: out of the ranking unless they come back in time.
    withdrawn: bool,
    score: i32,
    in_sudden: bool,
    rtt: VecDeque<Duration>,
    last_reaction: Option<Instant>,
    play: Play,
}

impl Member {
    fn present(&self, now: Instant, t: &Timing) -> bool {
        !self.left && (self.connected || now < self.gone_since + t.drop_grace)
    }

    /// Members with an account: only they can be the host.
    fn has_account(&self) -> bool {
        self.key.user().is_some()
    }

    fn refresh_public(&mut self, hidden: bool) {
        self.public = Public::of(self.id, self.account.clone(), hidden && !self.shows_name);
    }

    /// Median of the last round trips (none yet: zero).
    fn round_trip(&self) -> Duration {
        let mut v: Vec<Duration> = self.rtt.iter().copied().collect();
        v.sort();
        v.get(v.len() / 2).copied().unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Lobby,
    Countdown {
        ends: Instant,
    },
    Question {
        sent: Instant,
        /// When the time shown to the players runs out.
        ends: Instant,
        /// Effective answer times after this don't count.
        limit: Instant,
        /// Nothing is waited for after this.
        hard_end: Instant,
        first_correct: bool,
    },
    Reveal {
        ends: Instant,
    },
    SuddenIntro {
        ends: Instant,
        /// Already waiting for the other tied players.
        waiting: bool,
    },
    Results,
}

impl Phase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Lobby => "lobby",
            Self::Countdown { .. } => "countdown",
            Self::Question { .. } => "question",
            Self::Reveal { .. } => "reveal",
            Self::SuddenIntro { .. } => "sudden_intro",
            Self::Results => "results",
        }
    }
}

/// Who must get a new `state` when the event is done.
#[derive(Debug, Default)]
struct Dirty {
    all: bool,
    some: BTreeSet<MemberId>,
}

pub type Maker = Box<dyn Fn(&Settings) -> Option<Vec<LiveQuestion>> + Send>;

pub struct Room {
    code: String,
    timing: Timing,
    settings: Settings,
    make: Maker,
    locked: bool,
    members: Vec<Member>,
    removed: HashSet<Key>,
    host: MemberId,
    next_id: MemberId,
    phase: Phase,
    /// The room closes by itself at this time (lobby and results).
    idle_ends: Instant,
    questions: Vec<LiveQuestion>,
    /// 1-based, 0 in the lobby.
    round: usize,
    rounds_played: usize,
    /// Round before the first sudden death question.
    sudden_from: Option<usize>,
    /// Winner of the sudden death.
    champion: Option<MemberId>,
    winners: Vec<MemberId>,
    started: Instant,
    answers: u32,
    closed: bool,
    /// Everything due until here has been carried out.
    settled: Instant,
    dirty: Dirty,
    /// Who was present and `(answered, answering, ends)` the last time clients were told.
    told_presence: Vec<MemberId>,
    told_progress: Option<(usize, usize, Instant)>,
    out: Vec<Effect>,
}

impl Room {
    pub fn new(
        code: String,
        timing: Timing,
        settings: Settings,
        host: Identity,
        make: Maker,
        now: Instant,
    ) -> Self {
        let mut room = Self {
            code,
            timing,
            make,
            locked: false,
            members: Vec::new(),
            removed: HashSet::new(),
            host: 1,
            next_id: 1,
            phase: Phase::Lobby,
            idle_ends: now + timing.idle,
            questions: Vec::new(),
            round: 0,
            rounds_played: 0,
            sudden_from: None,
            champion: None,
            winners: Vec::new(),
            started: now,
            answers: 0,
            closed: false,
            settled: now,
            dirty: Dirty::default(),
            told_presence: Vec::new(),
            told_progress: None,
            out: Vec::new(),
            settings,
        };
        let plays = room.settings.host_plays;
        room.add_member(host, plays, now);
        room.told_presence = room.presence(now);
        room
    }

    fn add_member(&mut self, who: Identity, plays: bool, now: Instant) -> MemberId {
        let id = self.next_id;
        self.next_id += 1;
        self.members.push(Member {
            id,
            key: who.key,
            public: Public::of(id, who.account.clone(), self.settings.hidden),
            account: who.account,
            shows_name: false,
            unlocked: who.unlocked,
            plays,
            connected: false,
            gone_since: now,
            left: false,
            withdrawn: false,
            score: 0,
            in_sudden: false,
            rtt: VecDeque::new(),
            last_reaction: None,
            play: Play::default(),
        });
        id
    }

    // -------------------------------------------------------------- small views

    fn member(&self, id: MemberId) -> Option<&Member> {
        self.members.iter().find(|m| m.id == id)
    }

    fn member_mut(&mut self, id: MemberId) -> Option<&mut Member> {
        self.members.iter_mut().find(|m| m.id == id)
    }

    fn players(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.plays && !m.withdrawn)
    }

    fn playing(&self) -> bool {
        !matches!(self.phase, Phase::Lobby | Phase::Results)
    }

    fn in_sudden_round(&self) -> bool {
        self.sudden_from.is_some_and(|r| self.round > r)
    }

    /// Whether `m` answers this round.
    fn answers_now(&self, m: &Member) -> bool {
        m.plays && !m.left && (self.sudden_from.is_none() || m.in_sudden)
    }

    fn question(&self) -> Option<&LiveQuestion> {
        self.questions.get(self.round.checked_sub(1)?)
    }

    fn presence(&self, now: Instant) -> Vec<MemberId> {
        self.members
            .iter()
            .filter(|m| m.present(now, &self.timing))
            .map(|m| m.id)
            .collect()
    }

    /// `(answered, answering)`: absent players who haven't finished are not expected.
    fn progress(&self, now: Instant) -> (usize, usize) {
        let mut answered = 0;
        let mut answering = 0;
        for m in self.members.iter().filter(|m| self.answers_now(m)) {
            answered += usize::from(m.play.done);
            answering += usize::from(m.play.done || m.present(now, &self.timing));
        }
        (answered, answering)
    }

    /// Order of the ranking: points, then the sudden death.
    fn rank_key(&self, m: &Member) -> (i32, bool) {
        (m.score, self.champion == Some(m.id))
    }

    /// 1-based; `None` before anyone has scored, or for somebody who doesn't play.
    fn position(&self, m: &Member) -> Option<usize> {
        if !m.plays || m.withdrawn || self.players().all(|p| p.score == 0) {
            return None;
        }
        let mine = self.rank_key(m);
        Some(1 + self.players().filter(|p| self.rank_key(p) > mine).count())
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn summary(&self) -> Summary {
        let host = self
            .member(self.host)
            .or_else(|| self.members.iter().find(|m| !m.left && m.has_account()));
        // The final ranking stays without who left the match.
        let final_ = |m: &Member| self.phase == Phase::Results && m.withdrawn;
        let waits = |m: &Member| self.settings.guests && m.id == self.host && !final_(m);
        Summary {
            host_user: host.filter(|h| !h.left).and_then(|h| h.key.user()),
            // Outside the room a hidden name stays hidden, also when the host shows it inside (and
            // the room goes on when everybody with an account is gone).
            host: if self.settings.hidden {
                Some(Public::of(host.map_or(self.host, |h| h.id), None, true))
            } else {
                host.map(|h| h.public.clone())
            },
            users: self
                .members
                .iter()
                .filter(|m| !m.left)
                .map(|m| m.key)
                .collect(),
            away: self
                .members
                .iter()
                .filter(|m| m.left && (self.playing() || waits(m)))
                .map(|m| m.key)
                .collect(),
            removed: self.removed.clone(),
            guests: self
                .members
                .iter()
                .map(|m| m.key)
                .chain(self.removed.iter().copied())
                .filter_map(Key::guest)
                .collect(),
            phase: self.phase.as_str(),
            playing: self.playing() && !self.closed,
            players: self.players().count(),
            full: self.players().count() >= MAX_PLAYERS
                && self.longest_absent(self.settled).is_none(),
            locked: self.locked,
            host_gone: host.filter(|h| !h.connected).map(|h| h.gone_since),
            settings: Some(self.settings.clone()),
        }
    }

    // -------------------------------------------------------------- events

    /// A connection of `who`: joins the room or returns to it. `Err` = close code.
    pub fn connect(&mut self, who: Identity, now: Instant) -> Result<MemberId, u16> {
        self.advance(now);
        if self.closed {
            return Err(close::NOT_FOUND);
        }
        if self.removed.contains(&who.key) {
            return Err(close::REMOVED);
        }
        // Guests only come this far in rooms that let them in; to be sure:
        if who.key.guest().is_some() && !self.settings.guests {
            return Err(close::NOT_FOUND);
        }
        let known = self
            .members
            .iter()
            .find(|m| m.key == who.key)
            .map(|m| (m.id, m.withdrawn));
        let id = match known {
            // The ranking is final.
            Some((_, true)) if self.phase == Phase::Results => return Err(close::STARTED),
            Some((id, _)) => id,
            None if self.phase != Phase::Lobby => return Err(close::STARTED),
            None if self.locked => return Err(close::LOCKED),
            None => {
                if self.players().count() >= MAX_PLAYERS && !self.evict_absent(now) {
                    return Err(close::FULL);
                }
                self.add_member(who.clone(), true, now)
            }
        };
        let hidden = self.settings.hidden;
        let returns = self.member(id).is_some_and(|m| m.left);
        if let Some(m) = self.member_mut(id) {
            m.account = who.account;
            m.refresh_public(hidden);
            m.unlocked = who.unlocked;
            m.connected = true;
            m.left = false;
            m.withdrawn = false;
            m.rtt.clear();
        }
        if returns && self.phase == Phase::Lobby {
            // The host, to a lobby that may be full by now.
            self.assign_places(now);
            self.dirty.all = true;
        }
        self.out.push(Effect::Ping(id));
        self.dirty.some.insert(id);
        if known.is_none() {
            self.dirty.all = true;
        }
        self.settle(now);
        Ok(id)
    }

    /// Who gives up their place in a full lobby: whoever has been disconnected the longest.
    fn longest_absent(&self, now: Instant) -> Option<MemberId> {
        self.members
            .iter()
            .filter(|m| m.plays && m.id != self.host && !m.present(now, &self.timing))
            .min_by_key(|m| m.gone_since)
            .map(|m| m.id)
    }

    fn evict_absent(&mut self, now: Instant) -> bool {
        let gone = self.longest_absent(now);
        if let Some(id) = gone {
            self.members.retain(|m| m.id != id);
        }
        gone.is_some()
    }

    pub fn disconnect(&mut self, id: MemberId, now: Instant) {
        if let Some(m) = self.member_mut(id).filter(|m| m.connected) {
            m.connected = false;
            m.gone_since = now;
        }
        self.settle(now);
    }

    pub fn round_trip(&mut self, id: MemberId, rtt: Duration) {
        if let Some(m) = self.member_mut(id) {
            if m.rtt.len() == RTT_SAMPLES {
                m.rtt.pop_front();
            }
            m.rtt.push_back(rtt);
        }
    }

    /// Something is due.
    pub fn tick(&mut self, now: Instant) {
        self.settle(now);
    }

    pub fn error(&mut self, id: MemberId, code: &str) {
        self.out
            .push(Effect::Send(id, json!({ "type": "error", "code": code })));
    }

    pub fn act(&mut self, id: MemberId, action: Action, now: Instant) {
        // An answer is judged before the time that passed while it waited for its turn.
        if !matches!(action, Action::Answer { .. }) {
            self.advance(now);
        }
        if self.closed || self.member(id).is_none_or(|m| m.left) {
            return;
        }
        let result = match action {
            Action::Answer {
                round,
                answer,
                elapsed_ms,
                arrived,
            } => {
                self.answer(id, round, &answer, elapsed_ms, arrived);
                Ok(())
            }
            Action::Reaction(r) => {
                self.react(id, r, now);
                Ok(())
            }
            Action::Leave => {
                self.leave(id, now);
                Ok(())
            }
            Action::ShowName(show) => self.show_name(id, show),
            _ if id != self.host => Err("not_host"),
            Action::Start => self.start(now),
            Action::Lock(locked) => {
                self.locked = locked;
                self.dirty.all = true;
                Ok(())
            }
            Action::Open(open) => self.set_open(open),
            Action::Remove(who) => self.remove(who),
            Action::End if self.playing() => {
                self.finish(None, now);
                Ok(())
            }
            Action::Again if self.phase == Phase::Results => {
                self.again(now);
                Ok(())
            }
            Action::Settings(s) if self.phase == Phase::Lobby => self.change_settings(s, now),
            Action::End | Action::Again | Action::Settings(_) => Err("wrong_phase"),
        };
        if let Err(code) = result {
            self.error(id, code);
        }
        self.settle(now);
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.out)
    }

    // -------------------------------------------------------------- actions

    fn start(&mut self, now: Instant) -> Result<(), &'static str> {
        if self.phase != Phase::Lobby {
            return Err("wrong_phase");
        }
        let ready = self
            .players()
            .filter(|m| m.present(now, &self.timing))
            .count();
        if ready < 2 {
            return Err("not_enough_players");
        }
        self.questions = (self.make)(&self.settings)
            .filter(|q| q.len() >= self.settings.questions + SUDDEN_QUESTIONS)
            .ok_or("internal")?;
        self.started = now;
        self.next_round(now);
        Ok(())
    }

    /// Only a room made open: elsewhere the players show their names to people they know.
    fn set_open(&mut self, open: bool) -> Result<(), &'static str> {
        if self.phase != Phase::Lobby {
            return Err("wrong_phase");
        }
        if open && !self.settings.hidden {
            return Err("invalid_settings");
        }
        self.settings.open = open;
        self.dirty.all = true;
        Ok(())
    }

    /// Each player decides about their own name, before the match. A guest has none to show.
    fn show_name(&mut self, id: MemberId, show: bool) -> Result<(), &'static str> {
        if self.phase != Phase::Lobby {
            return Err("wrong_phase");
        }
        let hidden = self.settings.hidden;
        let m = self
            .member_mut(id)
            .filter(|m| hidden && m.has_account())
            .ok_or("invalid_settings")?;
        m.shows_name = show;
        m.refresh_public(hidden);
        self.dirty.all = true;
        Ok(())
    }

    fn change_settings(&mut self, s: Settings, now: Instant) -> Result<(), &'static str> {
        let host = self.host;
        let others = self.players().filter(|m| m.id != host).count();
        if s.host_plays && others >= MAX_PLAYERS {
            return Err("room_full");
        }
        // Nobody finds their name shown, or hidden, half-way.
        if s.guests != self.settings.guests {
            return Err("invalid_settings");
        }
        self.settings = Settings {
            // Not changed here: see `set_open`.
            open: self.settings.open,
            hidden: self.settings.hidden,
            ..s
        };
        self.assign_places(now);
        self.dirty.all = true;
        Ok(())
    }

    /// In the lobby everybody plays, except a host who only hosts. A former host who only hosted takes a
    /// place: if there is none, an absent player goes, or else the new host only hosts.
    fn assign_places(&mut self, now: Instant) {
        let (host, host_plays) = (self.host, self.settings.host_plays);
        for m in &mut self.members {
            m.plays = m.id != host || host_plays;
        }
        if self.players().count() > MAX_PLAYERS && !self.evict_absent(now) {
            self.settings.host_plays = false;
            if let Some(h) = self.member_mut(host) {
                h.plays = false;
            }
        }
    }

    fn remove(&mut self, who: MemberId) -> Result<(), &'static str> {
        if who == self.host {
            return Err("bad_message");
        }
        let user = self.member(who).map(|m| m.key).ok_or("unknown_player")?;
        self.removed.insert(user);
        self.drop_member(who, true);
        self.out.push(Effect::Close(who, close::REMOVED));
        self.dirty.all = true;
        Ok(())
    }

    fn leave(&mut self, id: MemberId, now: Instant) {
        // A guest can't lead: a lobby whose last account goes has nobody to start it (cycle 52).
        if self.settings.guests
            && self.phase == Phase::Lobby
            && id == self.host
            && !self
                .members
                .iter()
                .any(|m| m.id != id && m.connected && m.has_account())
        {
            return self.close_room();
        }
        self.out.push(Effect::Close(id, close::ROOM_CLOSED));
        self.drop_member(id, false);
        if let Some(m) = self.member_mut(id) {
            m.gone_since = now;
        }
        self.dirty.all = true;
    }

    /// The lobby forgets who goes; a match keeps the points of who left, in case they return,
    /// and the results keep the ranking as it ended.
    fn drop_member(&mut self, id: MemberId, removed: bool) {
        let results = self.phase == Phase::Results;
        if self.phase == Phase::Lobby || (removed && !results) {
            self.members.retain(|m| m.id != id);
        } else if let Some(m) = self.member_mut(id) {
            m.left = true;
            m.connected = false;
            m.withdrawn |= !results;
        }
    }

    fn react(&mut self, id: MemberId, reaction: Reaction, now: Instant) {
        if !matches!(
            self.phase,
            Phase::Lobby | Phase::Reveal { .. } | Phase::Results
        ) {
            return;
        }
        let Some(m) = self.member_mut(id) else {
            return;
        };
        if m.last_reaction.is_some_and(|t| now < t + REACTION_EVERY) {
            return;
        }
        m.last_reaction = Some(now);
        let msg = json!({
            "type": "reaction", "id": id, "name": m.public.name, "reaction": reaction,
        });
        self.broadcast(&msg);
    }

    fn broadcast(&mut self, msg: &Value) {
        let to = self.members.iter().filter(|m| m.connected);
        self.out.extend(to.map(|m| Effect::Send(m.id, msg.clone())));
    }

    fn again(&mut self, now: Instant) {
        self.members.retain(|m| !m.left);
        for m in &mut self.members {
            m.score = 0;
            m.in_sudden = false;
            m.play = Play::default();
        }
        self.assign_places(now);
        self.questions.clear();
        self.round = 0;
        self.rounds_played = 0;
        self.sudden_from = None;
        self.champion = None;
        self.winners.clear();
        self.idle_ends = now + self.timing.idle;
        self.phase = Phase::Lobby;
        self.dirty.all = true;
    }

    /// Late, repeated and out of place answers are ignored without an error.
    fn answer(
        &mut self,
        id: MemberId,
        round: usize,
        answer: &Value,
        elapsed_ms: Option<u64>,
        arrived: Instant,
    ) {
        let Phase::Question {
            sent,
            ends,
            limit,
            hard_end,
            first_correct,
        } = self.phase
        else {
            return;
        };
        let timing = self.timing;
        let sudden = self.in_sudden_round();
        let Some(m) = self.member(id) else {
            return;
        };
        if round != self.round || !self.answers_now(m) || m.play.done || arrived > hard_end {
            return;
        }
        // The device's own time, as far as this connection's delay can explain it.
        let server = arrived.saturating_duration_since(sent);
        let allowance = (m.round_trip() + timing.jitter).min(timing.late);
        let effective = elapsed_ms.map_or(server, |ms| {
            Duration::from_millis(ms).clamp(server.saturating_sub(allowance), server)
        });
        if sent + effective > limit {
            return;
        }
        let Some(q) = self.question() else {
            return;
        };
        let checked = given_answer(answer).and_then(|given| {
            check_plain(
                q.input,
                q.lowest_terms,
                &q.answer,
                &given,
                q.choices.as_deref(),
                q.tolerance.as_deref(),
            )
        });
        let Ok(correct) = checked else {
            self.out.push(Effect::Send(
                id,
                json!({ "type": "invalid_answer", "round": round }),
            ));
            return;
        };
        self.answers += 1;
        let order = self.answers;
        let Some(m) = self.member_mut(id) else {
            return;
        };
        m.play.tried = true;
        if correct {
            m.play.correct = Some((effective, order));
            m.play.done = true;
        } else {
            m.play.tries_left = m.play.tries_left.saturating_sub(1);
            m.play.done = m.play.tries_left == 0;
        }
        let tries_left = m.play.tries_left;
        self.out.push(Effect::Send(
            id,
            json!({
                "type": "answer_result", "round": round, "correct": correct,
                "tries_left": tries_left,
            }),
        ));
        if correct && !first_correct {
            self.phase = if sudden {
                // Only an earlier answer still on its way can change the winner.
                let hard_end = hard_end.min(arrived + timing.late);
                Phase::Question {
                    sent,
                    ends: ends.min(hard_end),
                    limit,
                    hard_end,
                    first_correct: true,
                }
            } else {
                let ends = ends.min(arrived + timing.pace(self.settings.pace).1);
                Phase::Question {
                    sent,
                    ends,
                    limit: ends,
                    hard_end: ends + timing.late,
                    first_correct: true,
                }
            };
        }
    }

    // -------------------------------------------------------------- phases

    fn next_round(&mut self, now: Instant) {
        self.round += 1;
        self.phase = Phase::Countdown {
            ends: now + self.timing.countdown,
        };
        self.reset_plays();
        for m in self.members.iter().filter(|m| m.connected) {
            self.out.push(Effect::Ping(m.id));
        }
        self.dirty.all = true;
    }

    fn reset_plays(&mut self) {
        let tries = match self.question() {
            Some(_) if self.in_sudden_round() => 1,
            Some(q) => q.tries(),
            None => 0,
        };
        for m in &mut self.members {
            m.play = Play {
                tries_left: tries,
                ..Play::default()
            };
        }
    }

    fn ask(&mut self, now: Instant) {
        let ends = now + self.timing.pace(self.settings.pace).0;
        self.phase = Phase::Question {
            sent: now,
            ends,
            limit: ends,
            hard_end: ends + self.timing.late,
            first_correct: false,
        };
        self.dirty.all = true;
    }

    /// Correct answers of this round, fastest first.
    fn correct_order(&self) -> Vec<MemberId> {
        let mut v: Vec<_> = self
            .members
            .iter()
            .filter(|m| self.answers_now(m))
            .filter_map(|m| m.play.correct.map(|c| (c, m.id)))
            .collect();
        v.sort();
        v.into_iter().map(|(_, id)| id).collect()
    }

    fn reveal(&mut self, now: Instant) {
        let order = self.correct_order();
        if self.in_sudden_round() {
            self.champion = order.first().copied();
        } else {
            for m in self.members.iter_mut().filter(|m| m.plays && !m.withdrawn) {
                m.play.points = Some(0);
            }
            for (i, id) in order.into_iter().enumerate() {
                let points = POINTS.get(i).copied().unwrap_or(1);
                if let Some(m) = self.member_mut(id) {
                    m.play.points = Some(points);
                    m.score += points;
                }
            }
        }
        self.rounds_played = self.round;
        self.phase = Phase::Reveal {
            ends: now + self.timing.reveal,
        };
        self.dirty.all = true;
    }

    /// Members sharing the best score (nobody when it is 0).
    fn leaders(&self) -> Vec<MemberId> {
        let best = self.players().map(|m| m.score).max().unwrap_or(0);
        self.players()
            .filter(|m| best > 0 && m.score == best)
            .map(|m| m.id)
            .collect()
    }

    /// Tied players still in the sudden death.
    fn tied(&self) -> Vec<&Member> {
        self.players().filter(|m| m.in_sudden).collect()
    }

    fn after_reveal(&mut self, now: Instant) {
        if self
            .champion
            .is_some_and(|c| self.players().any(|m| m.id == c))
        {
            return self.finish(self.champion, now);
        }
        self.champion = None;
        match self.sudden_from {
            Some(from) if self.round - from >= SUDDEN_QUESTIONS => self.finish(None, now),
            Some(_) => self.next_sudden(now, false),
            None if self.round < self.settings.questions => self.next_round(now),
            None => {
                let leaders = self.leaders();
                if leaders.len() < 2 {
                    return self.finish(None, now);
                }
                for m in &mut self.members {
                    m.in_sudden = leaders.contains(&m.id);
                }
                self.sudden_from = Some(self.round);
                self.phase = Phase::SuddenIntro {
                    ends: now + self.timing.sudden_intro,
                    waiting: false,
                };
                self.dirty.all = true;
            }
        }
    }

    /// The next sudden death question, or the wait for the tied players who are not here.
    fn next_sudden(&mut self, now: Instant, waited: bool) {
        let tied = self.tied();
        let here: Vec<MemberId> = tied.iter().filter(|m| m.connected).map(|m| m.id).collect();
        match (tied.len(), here.len()) {
            (0, _) => self.finish(None, now),
            (1, _) => {
                let id = tied[0].id;
                self.finish(Some(id), now)
            }
            (_, 2..) => self.next_round(now),
            (_, 1) if waited => self.finish(Some(here[0]), now),
            (_, _) if waited => self.finish(None, now),
            _ => {
                self.phase = Phase::SuddenIntro {
                    ends: now + self.timing.sudden_wait,
                    waiting: true,
                };
                self.dirty.all = true;
            }
        }
    }

    fn finish(&mut self, champion: Option<MemberId>, now: Instant) {
        self.champion = champion;
        self.winners = match champion {
            Some(c) => vec![c],
            None => self.leaders(),
        };
        self.phase = Phase::Results;
        self.idle_ends = now + self.timing.idle;
        self.dirty.all = true;
        // Only accounts: nothing about a guest is ever stored.
        let players: Vec<FinishedPlayer> = self
            .players()
            .filter_map(|m| {
                Some(FinishedPlayer {
                    user_id: m.key.user()?,
                    score: m.score,
                    position: self.position(m).map(|p| p as i32),
                    winner: self.winners.contains(&m.id),
                })
            })
            .collect();
        if self.rounds_played > 0 && !players.is_empty() {
            self.out.push(Effect::Save(Finished {
                settings: self.settings.clone(),
                rounds_played: self.rounds_played,
                sudden_death: self.sudden_from.is_some(),
                lasted: now.saturating_duration_since(self.started),
                players,
            }));
        }
    }

    fn close_room(&mut self) {
        self.closed = true;
        self.out.push(Effect::CloseRoom);
    }

    fn host_gone(&self) -> Duration {
        if self.phase == Phase::Lobby {
            self.timing.host_gone_lobby
        } else {
            self.timing.host_gone
        }
    }

    /// The host left, or has been gone for too long: the first of those connected takes over, never
    /// a guest. With nobody to do it, the role waits.
    fn check_host(&mut self, now: Instant) {
        let gone = match self.member(self.host) {
            Some(h) => h.left || (!h.connected && now >= h.gone_since + self.host_gone()),
            None => true,
        };
        if !gone {
            return;
        }
        let Some(next) = self
            .members
            .iter()
            .find(|m| m.connected && !m.left && m.has_account())
        else {
            return;
        };
        self.host = next.id;
        // During a match everybody keeps their part; a new host in the lobby plays.
        self.settings.host_plays = self.phase == Phase::Lobby || next.plays;
        if self.phase == Phase::Lobby {
            self.assign_places(now);
        }
        self.dirty.all = true;
    }

    /// Nobody with an account is here to lead the room.
    fn host_away(&self, now: Instant) -> bool {
        self.settings.guests
            && !self
                .members
                .iter()
                .any(|m| m.has_account() && m.present(now, &self.timing))
    }

    fn everybody_gone(&self) -> bool {
        self.members.iter().all(|m| !m.connected)
    }

    fn last_seen(&self) -> Option<Instant> {
        self.members
            .iter()
            .filter(|m| !m.left)
            .map(|m| m.gone_since)
            .max()
    }

    /// Carries out everything due at `now`.
    fn advance(&mut self, now: Instant) {
        self.settled = now;
        // Every step moves to a phase that ends later, so this stops; the bound is a safety net.
        for _ in 0..8 {
            if self.closed {
                return;
            }
            let idle = !self.playing() && now >= self.idle_ends;
            let abandoned = self.members.iter().all(|m| m.left)
                || (self.phase != Phase::Lobby
                    && self.everybody_gone()
                    && self
                        .last_seen()
                        .is_none_or(|t| now >= t + self.timing.empty));
            if idle || abandoned {
                return self.close_room();
            }
            self.check_host(now);
            let before = self.phase;
            match self.phase {
                Phase::Countdown { ends } if now >= ends => self.ask(now),
                Phase::Question { ends, hard_end, .. } if self.round_over(ends, hard_end, now) => {
                    self.reveal(now)
                }
                Phase::Reveal { ends } if now >= ends => self.after_reveal(now),
                Phase::SuddenIntro { ends, waiting } => {
                    let here = self.tied().iter().filter(|m| m.connected).count();
                    if now >= ends || (waiting && here >= 2) || self.tied().len() < 2 {
                        self.next_sudden(now, waiting);
                    }
                }
                _ => {}
            }
            if self.phase == before {
                return;
            }
        }
    }

    fn round_over(&self, ends: Instant, hard_end: Instant, now: Instant) -> bool {
        let here = |m: &&Member| self.answers_now(m) && m.present(now, &self.timing);
        let expected = self.members.iter().filter(here).count();
        let thinking = self
            .members
            .iter()
            .filter(here)
            .filter(|m| !m.play.done)
            .count();
        // With nobody here the time simply runs, so that they can come back.
        now >= hard_end || (thinking == 0 && (expected > 0 || now >= ends))
    }

    /// Advances and then tells the clients what changed.
    fn settle(&mut self, now: Instant) {
        self.advance(now);
        if self.closed {
            return;
        }
        let presence = self.presence(now);
        if presence != self.told_presence {
            if self.playing() {
                // Only the host sees who is connected during a match.
                self.dirty.some.insert(self.host);
            } else {
                self.dirty.all = true;
            }
            self.told_presence = presence;
        }
        let dirty = std::mem::take(&mut self.dirty);
        let to: Vec<MemberId> = self
            .members
            .iter()
            .filter(|m| m.connected && (dirty.all || dirty.some.contains(&m.id)))
            .map(|m| m.id)
            .collect();
        for id in to {
            if let Some(state) = self.state_for(id, now) {
                self.out.push(Effect::Send(id, state));
            }
        }
        if let Phase::Question { ends, .. } = self.phase {
            let (answered, answering) = self.progress(now);
            let progress = Some((answered, answering, ends));
            if progress != self.told_progress && !dirty.all {
                self.broadcast(&json!({
                    "type": "progress", "answered": answered, "answering": answering,
                    "ends_in_ms": millis_left(ends, now),
                }));
            }
            self.told_progress = progress;
        } else {
            self.told_progress = None;
        }
    }

    /// When to call [`Self::tick`] next (it may be past already, if the last event took long).
    pub fn deadline(&self) -> Option<Instant> {
        if self.closed {
            return None;
        }
        let t = &self.timing;
        let mut at = Vec::new();
        match self.phase {
            Phase::Lobby | Phase::Results => at.push(self.idle_ends),
            Phase::Countdown { ends }
            | Phase::Reveal { ends }
            | Phase::SuddenIntro { ends, .. } => at.push(ends),
            Phase::Question { ends, hard_end, .. } => at.extend([ends, hard_end]),
        }
        for m in self.members.iter().filter(|m| !m.connected && !m.left) {
            at.push(m.gone_since + t.drop_grace);
            if m.id == self.host {
                at.push(m.gone_since + self.host_gone());
            }
        }
        if self.phase != Phase::Lobby && self.everybody_gone() {
            at.extend(self.last_seen().map(|s| s + t.empty));
        }
        at.into_iter().filter(|x| *x > self.settled).min()
    }

    // -------------------------------------------------------------- what a player sees

    fn topics(&self, me: &Member) -> Value {
        let is_host = me.id == self.host;
        let new_to = |id: &i32| {
            self.players()
                .filter(|m| m.has_account() && !m.unlocked.contains(id))
                .count()
        };
        self.settings
            .skill_ids
            .iter()
            .map(|id| {
                json!({
                    "skill_id": id,
                    "new_to_me": me.has_account() && !me.unlocked.contains(id),
                    "new_to": is_host.then(|| new_to(id)),
                })
            })
            .collect()
    }

    /// Positions 1–3 with points, and how many more share them.
    fn top(&self) -> (Value, usize) {
        let mut v: Vec<(usize, &Member)> = self
            .players()
            .filter(|m| m.score > 0)
            .filter_map(|m| Some((self.position(m)?, m)))
            .filter(|(p, _)| *p <= TOP_PLACES)
            .collect();
        v.sort_by_key(|(p, m)| (*p, Reverse(m.score), m.id));
        let more = v.len().saturating_sub(TOP_ENTRIES);
        let top = v
            .iter()
            .take(TOP_ENTRIES)
            .map(|(position, m)| {
                json!({
                    "id": m.id, "name": m.public.name, "avatar": m.public.avatar,
                    "score": m.score, "position": position,
                })
            })
            .collect();
        (top, more)
    }

    /// The personal snapshot of one member.
    pub fn state_for(&self, id: MemberId, now: Instant) -> Option<Value> {
        let me = self.member(id)?;
        let is_host = id == self.host;
        let lobby = self.phase == Phase::Lobby;
        let results = self.phase == Phase::Results;
        let asking = matches!(self.phase, Phase::Question { .. });
        let reveal = matches!(self.phase, Phase::Reveal { .. });
        let mine = (asking || reveal) && self.answers_now(me);
        let q = self.question().filter(|_| asking || reveal);
        let ends = match self.phase {
            Phase::Countdown { ends }
            | Phase::Question { ends, .. }
            | Phase::Reveal { ends }
            | Phase::SuddenIntro { ends, .. } => Some(ends),
            Phase::Lobby | Phase::Results => None,
        };
        let correct = if me.play.correct.is_some() {
            Some(true)
        } else {
            (me.play.done || (reveal && me.play.tried)).then_some(false)
        };
        let players: Option<Value> = (lobby || results || is_host).then(|| {
            self.members
                .iter()
                .filter(|m| !m.left)
                .map(|m| {
                    let mut p = json!({
                        "id": m.id, "name": m.public.name, "avatar": m.public.avatar,
                        "host": m.id == self.host, "plays": m.plays,
                        "connected": m.present(now, &self.timing),
                    });
                    if self.settings.guests && is_host {
                        p["guest"] = json!(!m.has_account());
                    }
                    p
                })
                .collect()
        });
        let first = self
            .correct_order()
            .first()
            .and_then(|id| self.member(*id))
            .filter(|_| reveal)
            .map(|m| json!({ "id": m.id, "name": m.public.name }));
        let (answered, answering) = self.progress(now);
        let (top, top_more) = self.top();
        let sudden_round = self
            .sudden_from
            .filter(|from| !results && self.round > *from)
            .map(|from| self.round - from);
        Some(json!({
            "type": "state",
            "code": self.code,
            "phase": self.phase.as_str(),
            "me": {
                "id": id,
                "name": me.public.name,
                "guest": !me.has_account(),
                "shows_name": me.shows_name,
                "host": is_host,
                "plays": me.plays,
                "score": me.score,
                "position": self.position(me),
                "tries_left": mine.then_some(me.play.tries_left),
                "done": mine && me.play.done,
                "correct": correct.filter(|_| mine),
                "points": me.play.points.filter(|_| reveal),
                "in_sudden_death": me.in_sudden,
            },
            "settings": {
                "skill_ids": self.settings.skill_ids,
                "questions": self.settings.questions,
                "pace": self.settings.pace.as_str(),
                "host_plays": self.settings.host_plays,
                "guests": self.settings.guests,
                "open": self.settings.open,
                "names_hidden": self.settings.hidden,
            },
            "host_away": self.host_away(now),
            // Guests can't read the curriculum.
            "skills": (!me.has_account()).then_some(&self.settings.skills),
            "locked": self.locked,
            "max_players": MAX_PLAYERS,
            "player_count": self.players().count(),
            "connected_count": self.players().filter(|m| m.present(now, &self.timing)).count(),
            "players": players,
            "topics": lobby.then(|| self.topics(me)),
            "round": (!lobby).then_some(self.round),
            "sudden_death": self.sudden_from.is_some(),
            "sudden_round": sudden_round,
            "ends_in_ms": ends.map(|e| millis_left(e, now)),
            "question": q.map(|q| &q.public),
            "answered": (asking || reveal).then_some(answered),
            "answering": (asking || reveal).then_some(answering),
            "answer": q.filter(|_| reveal).map(|q| &q.answer),
            "explanation": q.filter(|_| reveal).map(|q| &q.explanation),
            "round_first": first,
            "top": (!lobby).then_some(top),
            "top_more": (!lobby).then_some(top_more),
            "winners": results.then_some(&self.winners),
            "expires_in_ms": (lobby || results).then(|| millis_left(self.idle_ends, now)),
        }))
    }
}

fn millis_left(at: Instant, now: Instant) -> u64 {
    at.saturating_duration_since(now).as_millis() as u64
}
