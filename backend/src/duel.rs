//! Friend duels: pure rules (creation checks, lifecycle/expiry/forfeit, scoring and tie-break,
//! what each player may see, actions, stats) and the SQL they use. See "Duels" in docs/API.md.
//!
//! Duels never touch XP, stars, best times, streaks or leaderboards: no statement here reads or
//! writes `users`, `skill_progress`, `practice_sessions`, `session_questions` or `xp_events` (a
//! unit test checks the SQL). No free text between users: reactions are a closed enum.

use crate::{avatar::Avatar, error::AppError, game, generators::QUESTIONS_PER_SESSION, l10n::L10n};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Questions per duel (same as a practice session).
pub const DUEL_QUESTIONS: usize = QUESTIONS_PER_SESSION;
/// A challenge not accepted within this time expires.
pub const PENDING_HOURS: i64 = 48;
/// An accepted duel must be played within this time (else forfeit / expiry).
pub const ACTIVE_HOURS: i64 = 72;
/// One play lasts at most this long.
pub const PLAY_MINUTES: i64 = 30;
/// Max open (pending + active) duels per user, both sides counted.
pub const MAX_OPEN: i64 = 5;
/// Closed duels listed by `GET /api/duels`.
pub const MAX_CLOSED_LISTED: i64 = 50;

pub fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

// ------------------------------------------------------------------ enums

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Active,
    Finished,
    Declined,
    Cancelled,
    Expired,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Finished => "finished",
            Self::Declined => "declined",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pending" => Self::Pending,
            "active" => Self::Active,
            "finished" => Self::Finished,
            "declined" => Self::Declined,
            "cancelled" => Self::Cancelled,
            "expired" => Self::Expired,
            _ => return None,
        })
    }

    pub fn is_open(self) -> bool {
        matches!(self, Self::Pending | Self::Active)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Challenger,
    Challenged,
}

/// Who won a finished duel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    Challenger,
    Challenged,
    Draw,
}

impl Winner {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Challenger => "challenger",
            Self::Challenged => "challenged",
            Self::Draw => "draw",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "challenger" => Self::Challenger,
            "challenged" => Self::Challenged,
            "draw" => Self::Draw,
            _ => return None,
        })
    }

    /// The result seen from one side.
    pub fn outcome_for(self, role: Role) -> Outcome {
        match (self, role) {
            (Self::Draw, _) => Outcome::Draw,
            (Self::Challenger, Role::Challenger) | (Self::Challenged, Role::Challenged) => {
                Outcome::Win
            }
            _ => Outcome::Loss,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Win,
    Loss,
    Draw,
}

/// The only thing a player can "say": a fixed enum, never text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reaction {
    WellPlayed,
    Rematch,
    GoodGame,
}

impl Reaction {
    pub const ALL: [Reaction; 3] = [Self::WellPlayed, Self::Rematch, Self::GoodGame];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::WellPlayed => "well_played",
            Self::Rematch => "rematch",
            Self::GoodGame => "good_game",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Respond,
    Play,
    Resume,
    Wait,
    None,
}

impl Action {
    /// Counts in `duels_waiting`.
    pub fn is_waiting(self) -> bool {
        matches!(self, Self::Respond | Self::Play | Self::Resume)
    }
}

// ------------------------------------------------------------------ plays and scoring

/// One player's play.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Play {
    pub user_id: i64,
    pub started_at: DateTime<Utc>,
    pub deadline: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub correct_count: Option<i32>,
    pub duration_ms: Option<i64>,
}

impl Play {
    pub fn is_finished(&self) -> bool {
        self.finished_at.is_some()
    }

    /// Running but past its deadline: must be closed with the answers given.
    pub fn is_overdue(&self, now: DateTime<Utc>) -> bool {
        self.finished_at.is_none() && now >= self.deadline
    }

    /// (score, time) once finished.
    pub fn score(&self) -> Option<(i64, i64)> {
        match (self.finished_at, self.correct_count, self.duration_ms) {
            (Some(_), Some(c), Some(ms)) => Some((c as i64, ms)),
            _ => None,
        }
    }
}

/// A play ends after `PLAY_MINUTES`, and never after the duel's own deadline.
pub fn play_deadline(started: DateTime<Utc>, duel_expires: DateTime<Utc>) -> DateTime<Utc> {
    (started + Duration::minutes(PLAY_MINUTES)).min(duel_expires)
}

pub fn pending_expiry(created: DateTime<Utc>) -> DateTime<Utc> {
    created + Duration::hours(PENDING_HOURS)
}

pub fn active_expiry(accepted: DateTime<Utc>) -> DateTime<Utc> {
    accepted + Duration::hours(ACTIVE_HOURS)
}

/// More correct answers wins; equal → shorter time wins; equal again → draw.
pub fn winner(challenger: (i64, i64), challenged: (i64, i64)) -> Winner {
    let (c_score, c_ms) = challenger;
    let (d_score, d_ms) = challenged;
    match c_score.cmp(&d_score).then(d_ms.cmp(&c_ms)) {
        std::cmp::Ordering::Greater => Winner::Challenger,
        std::cmp::Ordering::Less => Winner::Challenged,
        std::cmp::Ordering::Equal => Winner::Draw,
    }
}

/// What has to happen to an open duel at `now` (its overdue plays already closed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Stay,
    /// Finished with a result; `ended_at` = when.
    Finish {
        winner: Winner,
        forfeit: bool,
        ended_at: DateTime<Utc>,
    },
    /// No result (pending not accepted in time, or nobody played).
    Expire {
        ended_at: DateTime<Utc>,
    },
}

pub fn resolve(
    status: Status,
    expires_at: DateTime<Utc>,
    challenger: Option<&Play>,
    challenged: Option<&Play>,
    now: DateTime<Utc>,
) -> Transition {
    let c = challenger.and_then(Play::score);
    let d = challenged.and_then(Play::score);
    match status {
        Status::Pending if now >= expires_at => Transition::Expire {
            ended_at: expires_at,
        },
        Status::Active => match (c, d) {
            (Some(c), Some(d)) => Transition::Finish {
                winner: winner(c, d),
                forfeit: false,
                ended_at: now.min(expires_at),
            },
            _ if now < expires_at => Transition::Stay,
            (Some(_), None) => Transition::Finish {
                winner: Winner::Challenger,
                forfeit: true,
                ended_at: expires_at,
            },
            (None, Some(_)) => Transition::Finish {
                winner: Winner::Challenged,
                forfeit: true,
                ended_at: expires_at,
            },
            (None, None) => Transition::Expire {
                ended_at: expires_at,
            },
        },
        _ => Transition::Stay,
    }
}

// ------------------------------------------------------------------ creation rules

/// Everything the creation rules look at (loaded with both users locked).
#[derive(Debug, Clone, Default)]
pub struct CreateCtx {
    pub is_self: bool,
    pub friends: bool,
    pub skill_known: bool,
    pub unlocked_for_me: bool,
    pub unlocked_for_friend: bool,
    pub open_pair_duel: Option<Uuid>,
    pub my_open: i64,
    pub friend_open: i64,
}

/// Contract order: yourself → not friends → unknown skill → locked → pair duel exists → limits.
pub fn check_create(c: &CreateCtx) -> Result<(), AppError> {
    if c.is_self {
        return Err(AppError::validation("you can't challenge yourself"));
    }
    if !c.friends {
        return Err(AppError::NotFriends);
    }
    if !c.skill_known {
        return Err(AppError::not_found("skill not found"));
    }
    let locked_for = match (c.unlocked_for_me, c.unlocked_for_friend) {
        (true, true) => None,
        (false, true) => Some("you"),
        (true, false) => Some("friend"),
        (false, false) => Some("both"),
    };
    if let Some(who) = locked_for {
        return Err(AppError::DuelSkillLocked {
            locked_for: who.into(),
        });
    }
    if let Some(id) = c.open_pair_duel {
        return Err(AppError::DuelExists {
            duel_id: id.to_string(),
        });
    }
    if c.my_open >= MAX_OPEN {
        return Err(AppError::TooManyDuels {
            limit_for: "you".into(),
        });
    }
    if c.friend_open >= MAX_OPEN {
        return Err(AppError::TooManyDuels {
            limit_for: "friend".into(),
        });
    }
    Ok(())
}

// ------------------------------------------------------------------ permissions

pub fn role_of(challenger_id: i64, challenged_id: i64, caller: i64) -> Option<Role> {
    if caller == challenger_id {
        Some(Role::Challenger)
    } else if caller == challenged_id {
        Some(Role::Challenged)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Respond {
    Accept,
    Decline,
    Cancel,
}

/// Accept/decline: the challenged player; cancel: the challenger; only while pending.
pub fn check_respond(action: Respond, role: Role, status: Status) -> Result<(), AppError> {
    let allowed = match action {
        Respond::Accept | Respond::Decline => Role::Challenged,
        Respond::Cancel => Role::Challenger,
    };
    if role != allowed {
        return Err(AppError::forbidden("you can't do that with this duel"));
    }
    if status != Status::Pending {
        return Err(AppError::DuelWrongState(
            "this duel is no longer waiting for an answer".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartKind {
    New,
    Resume,
}

/// Whether the caller may start (or resume) their play. Overdue plays must be closed first.
pub fn check_start(role: Role, status: Status, mine: Option<&Play>) -> Result<StartKind, AppError> {
    let open_for_me = match status {
        Status::Active => true,
        Status::Pending => role == Role::Challenger,
        _ => false,
    };
    if !open_for_me {
        return Err(AppError::DuelWrongState(match status {
            Status::Pending => "accept the duel before playing".into(),
            _ => "this duel is over".into(),
        }));
    }
    match mine {
        None => Ok(StartKind::New),
        Some(p) if p.is_finished() => Err(AppError::DuelWrongState(
            "you already played this duel".into(),
        )),
        Some(_) => Ok(StartKind::Resume),
    }
}

/// Answer/finish need a running play.
pub fn check_running(mine: Option<&Play>, now: DateTime<Utc>) -> Result<(), AppError> {
    match mine {
        None => Err(AppError::DuelWrongState(
            "start the duel before answering".into(),
        )),
        Some(p) if p.is_finished() => Err(AppError::DuelWrongState(
            "you already played this duel".into(),
        )),
        Some(p) if now >= p.deadline => Err(AppError::DuelExpired),
        Some(_) => Ok(()),
    }
}

/// The questions (with answers) may be shown to the caller: their play started, or the duel
/// is closed.
pub fn check_review(status: Status, mine: Option<&Play>) -> Result<(), AppError> {
    if mine.is_some() || !status.is_open() {
        Ok(())
    } else {
        Err(AppError::DuelWrongState(
            "start the duel to see its questions".into(),
        ))
    }
}

/// Reactions only on finished duels, one per player.
pub fn check_reaction(status: Status, already: bool) -> Result<(), AppError> {
    if status != Status::Finished {
        return Err(AppError::DuelWrongState(
            "you can react once the duel is finished".into(),
        ));
    }
    if already {
        return Err(AppError::AlreadyReacted);
    }
    Ok(())
}

pub fn check_rematch(status: Status) -> Result<(), AppError> {
    if status == Status::Finished {
        Ok(())
    } else {
        Err(AppError::DuelWrongState(
            "a rematch needs a finished duel".into(),
        ))
    }
}

/// What the viewer can do next.
pub fn action(role: Role, status: Status, mine: Option<&Play>, now: DateTime<Utc>) -> Action {
    if !status.is_open() {
        return Action::None;
    }
    if status == Status::Pending && role == Role::Challenged {
        return Action::Respond;
    }
    match mine {
        None => Action::Play,
        Some(p) if !p.is_finished() && now < p.deadline => Action::Resume,
        Some(_) => Action::Wait,
    }
}

/// The friend's numbers, outcome, reactions and ✓/✗ are only shown once the duel is finished.
pub fn reveal_friend(status: Status) -> bool {
    status == Status::Finished
}

// ------------------------------------------------------------------ view

/// A duel row (`DUEL_COLUMNS`).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DuelRecord {
    pub id: Uuid,
    pub challenger_id: i64,
    pub challenged_id: i64,
    pub skill_id: i32,
    pub total: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub result: Option<String>,
    pub forfeit: bool,
    pub end_reason: Option<String>,
    pub rematch_of: Option<Uuid>,
}

impl DuelRecord {
    pub fn status(&self) -> Status {
        Status::parse(&self.status).unwrap_or(Status::Expired)
    }

    pub fn other(&self, me: i64) -> i64 {
        if me == self.challenger_id {
            self.challenged_id
        } else {
            self.challenger_id
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FriendBrief {
    pub username: String,
    pub level: i64,
    /// Since cycle 40.
    pub avatar: Avatar,
}

impl FriendBrief {
    pub fn new(username: String, xp: i64, avatar: Avatar) -> Self {
        Self {
            username,
            level: game::level_for_xp(xp),
            avatar,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkillBrief {
    pub id: i32,
    pub key: String,
    pub world_key: String,
    pub title: L10n,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayState {
    NotStarted,
    Playing,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DuelSide {
    pub state: PlayState,
    pub correct_count: Option<i64>,
    pub duration_ms: Option<i64>,
    pub deadline: Option<String>,
}

/// `own`: the viewer's side (deadline shown); `reveal`: numbers may be shown.
pub fn side(play: Option<&Play>, own: bool, reveal: bool) -> DuelSide {
    let state = match play {
        None => PlayState::NotStarted,
        Some(p) if p.is_finished() => PlayState::Finished,
        Some(_) => PlayState::Playing,
    };
    let score = play.and_then(Play::score).filter(|_| reveal);
    DuelSide {
        state,
        correct_count: score.map(|s| s.0),
        duration_ms: score.map(|s| s.1),
        deadline: play
            .filter(|p| own && !p.is_finished())
            .map(|p| rfc3339(p.deadline)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reactions {
    pub me: Option<Reaction>,
    pub friend: Option<Reaction>,
}

/// `Duel` in docs/API.md.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DuelOut {
    pub id: Uuid,
    pub status: Status,
    pub role: Role,
    pub friend: FriendBrief,
    pub skill: SkillBrief,
    pub total: i32,
    pub created_at: String,
    pub accepted_at: Option<String>,
    pub expires_at: Option<String>,
    pub ended_at: Option<String>,
    pub action: Action,
    pub me: DuelSide,
    pub friend_side: DuelSide,
    pub outcome: Option<Outcome>,
    pub forfeit: bool,
    pub end_reason: Option<String>,
    pub reactions: Reactions,
    pub rematch_of: Option<Uuid>,
}

/// Builds the viewer's view of a duel. `plays` / `reactions` may hold both players' rows: what
/// the viewer may not see is dropped here.
pub fn view(
    d: &DuelRecord,
    viewer: i64,
    plays: &[Play],
    reactions: &[(i64, String)],
    friend: FriendBrief,
    skill: SkillBrief,
    now: DateTime<Utc>,
) -> Option<DuelOut> {
    let role = role_of(d.challenger_id, d.challenged_id, viewer)?;
    let other = d.other(viewer);
    let status = d.status();
    let reveal = reveal_friend(status);
    let mine = plays.iter().find(|p| p.user_id == viewer);
    let theirs = plays.iter().find(|p| p.user_id == other);
    let reaction_of = |uid: i64| {
        reactions
            .iter()
            .find(|(u, _)| *u == uid)
            .and_then(|(_, r)| Reaction::parse(r))
    };
    Some(DuelOut {
        id: d.id,
        status,
        role,
        friend,
        skill,
        total: d.total,
        created_at: rfc3339(d.created_at),
        accepted_at: d.accepted_at.map(rfc3339),
        expires_at: status.is_open().then(|| rfc3339(d.expires_at)),
        ended_at: d.ended_at.map(rfc3339),
        action: action(role, status, mine, now),
        me: side(mine, true, true),
        friend_side: side(theirs, false, reveal),
        outcome: if reveal {
            d.result
                .as_deref()
                .and_then(Winner::parse)
                .map(|w| w.outcome_for(role))
        } else {
            None
        },
        forfeit: d.forfeit,
        end_reason: d.end_reason.clone(),
        reactions: Reactions {
            me: reaction_of(viewer),
            friend: if reveal { reaction_of(other) } else { None },
        },
        rematch_of: d.rematch_of,
    })
}

// ------------------------------------------------------------------ stats

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Record {
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
}

impl Record {
    fn add(&mut self, o: Outcome) {
        match o {
            Outcome::Win => self.wins += 1,
            Outcome::Loss => self.losses += 1,
            Outcome::Draw => self.draws += 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeadToHead {
    pub username: String,
    #[serde(flatten)]
    pub record: Record,
    /// Since cycle 40.
    pub avatar: Avatar,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DuelStats {
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
    pub played: i64,
    pub head_to_head: Vec<HeadToHead>,
}

/// One finished duel of the user: (challenger, challenged, result).
pub type FinishedRow = (i64, i64, String);

/// Stats over the user's finished duels; head-to-head only for current friends
/// (`friends`: id → username and avatar), sorted by username (case-insensitive).
pub fn stats(me: i64, rows: &[FinishedRow], friends: &HashMap<i64, (String, Avatar)>) -> DuelStats {
    let mut total = Record::default();
    let mut per: HashMap<i64, Record> = HashMap::new();
    for (c, d, result) in rows {
        let (Some(role), Some(w)) = (role_of(*c, *d, me), Winner::parse(result)) else {
            continue;
        };
        let o = w.outcome_for(role);
        total.add(o);
        let other = if role == Role::Challenger { *d } else { *c };
        per.entry(other).or_default().add(o);
    }
    let mut head_to_head: Vec<HeadToHead> = per
        .into_iter()
        .filter_map(|(id, record)| {
            friends.get(&id).map(|(u, avatar)| HeadToHead {
                username: u.clone(),
                record,
                avatar: avatar.clone(),
            })
        })
        .collect();
    head_to_head.sort_by(|a, b| {
        a.username
            .to_lowercase()
            .cmp(&b.username.to_lowercase())
            .then_with(|| a.username.cmp(&b.username))
    });
    DuelStats {
        wins: total.wins,
        losses: total.losses,
        draws: total.draws,
        played: total.wins + total.losses + total.draws,
        head_to_head,
    }
}

// ------------------------------------------------------------------ SQL

/// Participant check in the query: someone else's duel is "not found".
pub const DUEL_SQL: &str = "SELECT id, challenger_id, challenged_id, skill_id, total, status,
            created_at, accepted_at, expires_at, ended_at, result, forfeit, end_reason, rematch_of
     FROM duels WHERE id = $1 AND (challenger_id = $2 OR challenged_id = $2)";

/// Same, locking the row (every state change of a duel holds this lock).
pub const LOCK_DUEL_SQL: &str = "SELECT id, challenger_id, challenged_id, skill_id, total, status,
            created_at, accepted_at, expires_at, ended_at, result, forfeit, end_reason, rematch_of
     FROM duels WHERE id = $1 AND (challenger_id = $2 OR challenged_id = $2) FOR UPDATE";

/// The user's open duels that need closing at $2 (phase over, or a play past its deadline).
pub const DUE_SQL: &str = "SELECT d.id FROM duels d
     WHERE (d.challenger_id = $1 OR d.challenged_id = $1)
       AND d.status IN ('pending', 'active')
       AND (d.expires_at <= $2
            OR EXISTS (SELECT 1 FROM duel_plays p
                       WHERE p.duel_id = d.id AND p.finished_at IS NULL AND p.deadline <= $2))";

/// The caller's duels: every open one plus the most recent closed ones ($2 = limit).
pub const LIST_SQL: &str = "(SELECT id, challenger_id, challenged_id, skill_id, total, status,
            created_at, accepted_at, expires_at, ended_at, result, forfeit, end_reason, rematch_of
      FROM duels WHERE (challenger_id = $1 OR challenged_id = $1)
        AND status IN ('pending', 'active'))
     UNION ALL
     (SELECT id, challenger_id, challenged_id, skill_id, total, status,
            created_at, accepted_at, expires_at, ended_at, result, forfeit, end_reason, rematch_of
      FROM duels WHERE (challenger_id = $1 OR challenged_id = $1)
        AND status NOT IN ('pending', 'active')
      ORDER BY created_at DESC, id DESC LIMIT $2)
     ORDER BY created_at DESC, id DESC";

pub const PLAYS_SQL: &str =
    "SELECT duel_id, user_id, started_at, deadline, finished_at, correct_count, duration_ms
     FROM duel_plays WHERE duel_id = ANY($1)";

pub const PLAYS_OF_DUEL_SQL: &str =
    "SELECT user_id, started_at, deadline, finished_at, correct_count, duration_ms
     FROM duel_plays WHERE duel_id = $1";

pub const REACTIONS_SQL: &str =
    "SELECT duel_id, user_id, reaction FROM duel_reactions WHERE duel_id = ANY($1)";

/// Username, XP (for the level) and avatar (cycle 40) of the other players, in one query.
pub const BRIEFS_SQL: &str = "SELECT id, username, xp, avatar FROM users WHERE id = ANY($1)";

/// Opens a play (idempotent: the first start wins).
pub const INSERT_PLAY_SQL: &str =
    "INSERT INTO duel_plays (duel_id, user_id, started_at, deadline) VALUES ($1, $2, $3, $4)
     ON CONFLICT (duel_id, user_id) DO NOTHING";

/// Closes a running play at $3 (capped at its deadline) with the answers given; returns
/// (correct, duration ms, expired).
pub const CLOSE_PLAY_SQL: &str = "UPDATE duel_plays p
     SET finished_at = LEAST($3::TIMESTAMPTZ, p.deadline),
         correct_count = (SELECT COUNT(*) FROM duel_answers a
                          WHERE a.duel_id = p.duel_id AND a.user_id = p.user_id AND a.correct),
         duration_ms = GREATEST(0, (EXTRACT(EPOCH FROM (LEAST($3::TIMESTAMPTZ, p.deadline)
                                                         - p.started_at)) * 1000)::BIGINT)
     WHERE p.duel_id = $1 AND p.user_id = $2 AND p.finished_at IS NULL
     RETURNING p.correct_count, p.duration_ms, ($3::TIMESTAMPTZ > p.deadline)";

/// The questions, the same for both players (no user in the query).
pub const QUESTIONS_SQL: &str = "SELECT id, idx, kind, input, prompt, expression, choices, figure
     FROM duel_questions WHERE duel_id = $1 ORDER BY idx";

/// One question with the caller's ($3) answer, in the practice `QuestionRow` shape.
pub const QUESTION_SQL: &str =
    "SELECT sk.key AS skill_key, q.prompt, q.expression, q.kind, q.choices, q.answer,
            q.explanation, a.user_answer, q.input, q.lowest_terms, q.figure, q.tolerance
     FROM duel_questions q
     JOIN duels d ON d.id = q.duel_id
     JOIN skills sk ON sk.id = d.skill_id
     LEFT JOIN duel_answers a ON a.question_id = q.id AND a.user_id = $3
     WHERE q.id = $1 AND q.duel_id = $2";

/// Records an answer only while the caller's play runs ($6 = now).
pub const ANSWER_SQL: &str =
    "INSERT INTO duel_answers (question_id, user_id, duel_id, user_answer, correct, answered_at)
     SELECT $1, $2, $3, $4, $5, $6
     WHERE EXISTS (SELECT 1 FROM duel_plays p
                   WHERE p.duel_id = $3 AND p.user_id = $2
                     AND p.finished_at IS NULL AND p.deadline > $6)
     ON CONFLICT (question_id, user_id) DO NOTHING";

pub const COUNTS_SQL: &str = "SELECT COUNT(*), COUNT(*) FILTER (WHERE correct)
     FROM duel_answers WHERE duel_id = $1 AND user_id = $2";

/// Review rows of the caller ($2); `friend_correct` joins the friend ($3) only when the caller
/// may see it — the route binds NULL otherwise, so nothing of the friend is even loaded.
pub const REVIEW_SQL: &str =
    "SELECT q.id, q.idx, q.kind, q.input, q.prompt, q.expression, q.choices, q.answer,
            q.explanation, a.user_answer, a.correct, q.lowest_terms, q.figure, q.tolerance,
            f.correct AS friend_correct
     FROM duel_questions q
     LEFT JOIN duel_answers a ON a.question_id = q.id AND a.user_id = $2
     LEFT JOIN duel_answers f ON f.question_id = q.id AND f.user_id = $3
     WHERE q.duel_id = $1 ORDER BY q.idx";

pub const INSERT_DUEL_SQL: &str =
    "INSERT INTO duels (id, challenger_id, challenged_id, skill_id, total, created_at, expires_at,
                        rematch_of)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)";

pub const INSERT_QUESTION_SQL: &str = "INSERT INTO duel_questions
       (id, duel_id, idx, kind, input, lowest_terms, prompt, expression, choices, answer,
        explanation, figure, tolerance)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)";

/// Open duels of a user (both sides).
pub const OPEN_COUNT_SQL: &str = "SELECT COUNT(*) FROM duels
     WHERE (challenger_id = $1 OR challenged_id = $1) AND status IN ('pending', 'active')";

/// The open duel between two users, if any (either direction).
pub const OPEN_PAIR_SQL: &str = "SELECT id FROM duels
     WHERE LEAST(challenger_id, challenged_id) = LEAST($1::BIGINT, $2::BIGINT)
       AND GREATEST(challenger_id, challenged_id) = GREATEST($1::BIGINT, $2::BIGINT)
       AND status IN ('pending', 'active')";

pub const ARE_FRIENDS_SQL: &str = "SELECT EXISTS (SELECT 1 FROM friendships
     WHERE user_a = LEAST($1::BIGINT, $2::BIGINT) AND user_b = GREATEST($1::BIGINT, $2::BIGINT))";

/// The caller's current friends: id → username, avatar (cycle 40).
pub const FRIEND_NAMES_SQL: &str = "SELECT u.id, u.username, u.avatar FROM friendships f
     JOIN users u ON u.id = CASE WHEN f.user_a = $1 THEN f.user_b ELSE f.user_a END
     WHERE f.user_a = $1 OR f.user_b = $1";

pub const ACCEPT_SQL: &str = "UPDATE duels SET status = 'active', accepted_at = $2, expires_at = $3
     WHERE id = $1 AND status = 'pending'";

/// Decline / cancel ($2 = 'declined' | 'cancelled', also the end reason).
pub const CLOSE_PENDING_SQL: &str = "UPDATE duels SET status = $2, end_reason = $2, ended_at = $3
     WHERE id = $1 AND status = 'pending'";

pub const FINISH_DUEL_SQL: &str = "UPDATE duels
     SET status = 'finished', result = $2, forfeit = $3, end_reason = $4, ended_at = $5
     WHERE id = $1 AND status IN ('pending', 'active')";

pub const EXPIRE_DUEL_SQL: &str =
    "UPDATE duels SET status = 'expired', end_reason = 'expired', ended_at = $2
     WHERE id = $1 AND status IN ('pending', 'active')";

/// Unfriending cancels every open duel of the pair.
pub const UNFRIEND_CANCEL_SQL: &str =
    "UPDATE duels SET status = 'cancelled', end_reason = 'unfriended', ended_at = $3
     WHERE LEAST(challenger_id, challenged_id) = LEAST($1::BIGINT, $2::BIGINT)
       AND GREATEST(challenger_id, challenged_id) = GREATEST($1::BIGINT, $2::BIGINT)
       AND status IN ('pending', 'active')";

pub const REACT_SQL: &str = "INSERT INTO duel_reactions (duel_id, user_id, reaction)
     VALUES ($1, $2, $3) ON CONFLICT (duel_id, user_id) DO NOTHING";

/// The user's finished duels (for stats).
pub const FINISHED_SQL: &str = "SELECT challenger_id, challenged_id, result FROM duels
     WHERE (challenger_id = $1 OR challenged_id = $1) AND status = 'finished'
       AND result IS NOT NULL";

/// `User.duels_waiting` without closing anything: open, unexpired duels where the user has to
/// respond, play or resume (mirrors [`action`]).
pub const WAITING_SQL: &str = "SELECT COUNT(*) FROM duels d
     LEFT JOIN duel_plays p ON p.duel_id = d.id AND p.user_id = $1
     WHERE d.status IN ('pending', 'active') AND d.expires_at > now()
       AND ((d.status = 'pending' AND d.challenged_id = $1)
            OR ((d.challenger_id = $1 OR (d.status = 'active' AND d.challenged_id = $1))
                AND (p.started_at IS NULL OR (p.finished_at IS NULL AND p.deadline > now()))))";

/// Every statement a duel runs (for the "no XP / stars / streak" test).
#[cfg(test)]
pub const ALL_SQL: &[&str] = &[
    DUEL_SQL,
    LOCK_DUEL_SQL,
    DUE_SQL,
    LIST_SQL,
    PLAYS_SQL,
    PLAYS_OF_DUEL_SQL,
    REACTIONS_SQL,
    INSERT_PLAY_SQL,
    CLOSE_PLAY_SQL,
    QUESTIONS_SQL,
    QUESTION_SQL,
    ANSWER_SQL,
    COUNTS_SQL,
    REVIEW_SQL,
    INSERT_DUEL_SQL,
    INSERT_QUESTION_SQL,
    OPEN_COUNT_SQL,
    OPEN_PAIR_SQL,
    ARE_FRIENDS_SQL,
    ACCEPT_SQL,
    CLOSE_PENDING_SQL,
    FINISH_DUEL_SQL,
    EXPIRE_DUEL_SQL,
    UNFRIEND_CANCEL_SQL,
    REACT_SQL,
    FINISHED_SQL,
    WAITING_SQL,
];

#[cfg(test)]
mod tests;
