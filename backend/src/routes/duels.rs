//! Friend duels (docs/API.md "Duels"). Pure rules live in `crate::duel`; answer checking and
//! review reuse the practice-session code. Every state change of a duel holds its row lock;
//! creation locks both users (id order) like friend requests.

use super::sessions::{
    check_stored, given_answer, parse_uuid, review_question, AnswerOut, AnswerReq, QuestionRow,
    ReviewQuestionOut, ReviewRow,
};
use crate::{
    auth::CurrentUser,
    avatar::Avatar,
    badges::{self, BadgeOut, Facts},
    duel::{
        self, DuelOut, DuelRecord, DuelStats, FriendBrief, Play, Reaction, Respond, SkillBrief,
        StartKind, Status, Transition,
    },
    error::{ApiJson, AppError, AppResult},
    figure::Figure,
    friends as fr, generators,
    l10n::L10n,
    progress::{load_curriculum, load_progress, Curriculum},
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{types::Json as SqlJson, PgConnection};
use std::collections::HashMap;
use uuid::Uuid;

// ------------------------------------------------------------------ loading helpers

async fn load_duel(conn: &mut PgConnection, id: Uuid, user: i64) -> AppResult<DuelRecord> {
    sqlx::query_as(duel::DUEL_SQL)
        .bind(id)
        .bind(user)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::not_found("duel not found"))
}

async fn lock_duel(conn: &mut PgConnection, id: Uuid, user: i64) -> AppResult<DuelRecord> {
    sqlx::query_as(duel::LOCK_DUEL_SQL)
        .bind(id)
        .bind(user)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::not_found("duel not found"))
}

async fn load_plays(conn: &mut PgConnection, id: Uuid) -> Result<Vec<Play>, sqlx::Error> {
    sqlx::query_as(duel::PLAYS_OF_DUEL_SQL)
        .bind(id)
        .fetch_all(conn)
        .await
}

fn skill_brief(cur: &Curriculum, skill_id: i32) -> SkillBrief {
    let skill = cur.skills.iter().find(|s| s.id == skill_id);
    let world_key = skill
        .and_then(|s| cur.worlds.iter().find(|w| w.id == s.world_id))
        .map(|w| w.key.clone())
        .unwrap_or_default();
    SkillBrief {
        id: skill_id,
        key: skill.map(|s| s.key.clone()).unwrap_or_default(),
        world_key,
        title: skill
            .map(|s| s.title.0.clone())
            .unwrap_or_else(|| L10n::same("")),
    }
}

/// Views of several duels for `viewer` (batch-loads plays, reactions and the friends).
async fn build_views(
    conn: &mut PgConnection,
    cur: &Curriculum,
    viewer: i64,
    records: &[DuelRecord],
    now: DateTime<Utc>,
) -> AppResult<Vec<DuelOut>> {
    let ids: Vec<Uuid> = records.iter().map(|d| d.id).collect();
    let others: Vec<i64> = records.iter().map(|d| d.other(viewer)).collect();
    #[derive(sqlx::FromRow)]
    struct PlayRow {
        duel_id: Uuid,
        #[sqlx(flatten)]
        play: Play,
    }
    let plays: Vec<PlayRow> = sqlx::query_as(duel::PLAYS_SQL)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;
    let reactions: Vec<(Uuid, i64, String)> = sqlx::query_as(duel::REACTIONS_SQL)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;
    let briefs: Vec<(i64, String, i64, Option<serde_json::Value>)> =
        sqlx::query_as(duel::BRIEFS_SQL)
            .bind(&others)
            .fetch_all(&mut *conn)
            .await?;
    let briefs: HashMap<i64, (String, i64, Avatar)> = briefs
        .into_iter()
        .map(|(id, u, xp, av)| (id, (u, xp, Avatar::resolve(id, av.as_ref()))))
        .collect();
    let mut out = Vec::with_capacity(records.len());
    for d in records {
        let p: Vec<Play> = plays
            .iter()
            .filter(|r| r.duel_id == d.id)
            .map(|r| r.play.clone())
            .collect();
        let r: Vec<(i64, String)> = reactions
            .iter()
            .filter(|(id, _, _)| *id == d.id)
            .map(|(_, u, r)| (*u, r.clone()))
            .collect();
        let other = d.other(viewer);
        let (name, xp, avatar) = briefs
            .get(&other)
            .cloned()
            .unwrap_or_else(|| (String::new(), 0, Avatar::default_for(other)));
        if let Some(v) = duel::view(
            d,
            viewer,
            &p,
            &r,
            FriendBrief::new(name, xp, avatar),
            skill_brief(cur, d.skill_id),
            now,
        ) {
            out.push(v);
        }
    }
    Ok(out)
}

async fn view_one(
    conn: &mut PgConnection,
    cur: &Curriculum,
    viewer: i64,
    d: &DuelRecord,
) -> AppResult<DuelOut> {
    build_views(conn, cur, viewer, std::slice::from_ref(d), Utc::now())
        .await?
        .pop()
        .ok_or_else(|| AppError::not_found("duel not found"))
}

// ------------------------------------------------------------------ lifecycle

/// Brings a locked open duel up to date at `now`: closes plays past their deadline, then
/// finishes/expires the duel when due. On a finish both players get their duel badges (same
/// transaction). Returns the new badges per user.
async fn settle(
    conn: &mut PgConnection,
    d: &DuelRecord,
    now: DateTime<Utc>,
) -> AppResult<HashMap<i64, Vec<BadgeOut>>> {
    let mut awarded = HashMap::new();
    let status = d.status();
    if !status.is_open() {
        return Ok(awarded);
    }
    for p in load_plays(&mut *conn, d.id).await? {
        if p.is_overdue(now) {
            sqlx::query(duel::CLOSE_PLAY_SQL)
                .bind(d.id)
                .bind(p.user_id)
                .bind(now)
                .execute(&mut *conn)
                .await?;
        }
    }
    let plays = load_plays(&mut *conn, d.id).await?;
    let find = |uid: i64| plays.iter().find(|p| p.user_id == uid);
    match duel::resolve(
        status,
        d.expires_at,
        find(d.challenger_id),
        find(d.challenged_id),
        now,
    ) {
        Transition::Stay => {}
        Transition::Expire { ended_at } => {
            sqlx::query(duel::EXPIRE_DUEL_SQL)
                .bind(d.id)
                .bind(ended_at)
                .execute(&mut *conn)
                .await?;
        }
        Transition::Finish {
            winner,
            forfeit,
            ended_at,
        } => {
            sqlx::query(duel::FINISH_DUEL_SQL)
                .bind(d.id)
                .bind(winner.as_str())
                .bind(forfeit)
                .bind(if forfeit { "forfeit" } else { "played" })
                .bind(ended_at)
                .execute(&mut *conn)
                .await?;
            for uid in [d.challenger_id, d.challenged_id] {
                let new: Vec<BadgeOut> = badges::award(&mut *conn, uid)
                    .await?
                    .into_iter()
                    .map(|(def, at)| BadgeOut::new(def, Some(at), &Facts::default()))
                    .collect();
                awarded.insert(uid, new);
            }
        }
    }
    Ok(awarded)
}

/// Closes every due duel of a user (expired phases, plays past their deadline). Idempotent.
pub(crate) async fn sweep_user(st: &AppState, user_id: i64, now: DateTime<Utc>) -> AppResult<()> {
    let ids: Vec<Uuid> = sqlx::query_scalar(duel::DUE_SQL)
        .bind(user_id)
        .bind(now)
        .fetch_all(&st.pool)
        .await?;
    for id in ids {
        let mut tx = st.pool.begin().await?;
        let d = lock_duel(&mut tx, id, user_id).await?;
        settle(&mut tx, &d, now).await?;
        tx.commit().await?;
    }
    Ok(())
}

// ------------------------------------------------------------------ friend lookup

/// The friend named `raw` (trimmed, username-shaped, case-insensitive): (id, username).
async fn find_user(st: &AppState, raw: &str) -> AppResult<(i64, String)> {
    let username = fr::normalize_username(raw)?;
    sqlx::query_as(fr::FIND_USER_SQL)
        .bind(username)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::not_found("user not found"))
}

async fn are_friends(conn: &mut PgConnection, a: i64, b: i64) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(duel::ARE_FRIENDS_SQL)
        .bind(a)
        .bind(b)
        .fetch_one(conn)
        .await
}

// ------------------------------------------------------------------ skills both can open

#[derive(Deserialize)]
pub struct SkillsQuery {
    friend: Option<String>,
}

#[derive(Serialize)]
pub struct SkillsOut {
    friend: String,
    skills: Vec<SkillBrief>,
}

/// Skill ids unlocked for both, in curriculum order.
fn common_skills(
    cur: &Curriculum,
    a: &std::collections::HashSet<i32>,
    b: &std::collections::HashSet<i32>,
) -> Vec<SkillBrief> {
    cur.skills
        .iter()
        .filter(|s| a.contains(&s.id) && b.contains(&s.id))
        .map(|s| skill_brief(cur, s.id))
        .collect()
}

pub async fn skills(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<SkillsQuery>,
) -> AppResult<Json<SkillsOut>> {
    let raw = q
        .friend
        .ok_or_else(|| AppError::validation("friend is required"))?;
    let (friend_id, friend_name) = find_user(&st, &raw).await?;
    if friend_id == user.id {
        return Err(AppError::validation("you can't challenge yourself"));
    }
    let mut conn = st.pool.acquire().await?;
    if !are_friends(&mut conn, user.id, friend_id).await? {
        return Err(AppError::NotFriends);
    }
    let cur = load_curriculum(&st.pool).await?;
    let mine = cur.unlocked(&load_progress(&mut conn, user.id).await?);
    let theirs = cur.unlocked(&load_progress(&mut conn, friend_id).await?);
    Ok(Json(SkillsOut {
        friend: friend_name,
        skills: common_skills(&cur, &mine, &theirs),
    }))
}

// ------------------------------------------------------------------ create / rematch

#[derive(Deserialize)]
pub struct CreateReq {
    friend: String,
    skill_id: i32,
}

#[derive(Serialize)]
pub struct DuelEnvelope {
    duel: DuelOut,
}

/// Creates a duel (all creation rules) and returns the challenger's view.
async fn create_duel(
    st: &AppState,
    me: i64,
    friend_id: i64,
    skill_id: i32,
    rematch_of: Option<Uuid>,
) -> AppResult<DuelOut> {
    if friend_id == me {
        return Err(AppError::validation("you can't challenge yourself"));
    }
    let now = Utc::now();
    // Close due duels of both players first, so expired ones neither count nor block the pair.
    sweep_user(st, me, now).await?;
    sweep_user(st, friend_id, now).await?;
    let cur = load_curriculum(&st.pool).await?;

    let mut tx = st.pool.begin().await?;
    let locked: Vec<i64> = sqlx::query_scalar(fr::LOCK_PAIR_SQL)
        .bind(me)
        .bind(friend_id)
        .fetch_all(&mut *tx)
        .await?;
    fr::check_caller_locked(&locked, me)?;
    let friends = are_friends(&mut tx, me, friend_id).await?;
    let skill = cur.skills.iter().find(|s| s.id == skill_id);
    let mut ctx = duel::CreateCtx {
        is_self: false,
        friends,
        skill_known: skill.is_some(),
        ..Default::default()
    };
    if friends && skill.is_some() {
        ctx.unlocked_for_me = cur
            .unlocked(&load_progress(&mut tx, me).await?)
            .contains(&skill_id);
        ctx.unlocked_for_friend = cur
            .unlocked(&load_progress(&mut tx, friend_id).await?)
            .contains(&skill_id);
        ctx.open_pair_duel = sqlx::query_scalar(duel::OPEN_PAIR_SQL)
            .bind(me)
            .bind(friend_id)
            .fetch_optional(&mut *tx)
            .await?;
        for (uid, slot) in [(me, &mut ctx.my_open), (friend_id, &mut ctx.friend_open)] {
            *slot = sqlx::query_scalar(duel::OPEN_COUNT_SQL)
                .bind(uid)
                .fetch_one(&mut *tx)
                .await?;
        }
    }
    duel::check_create(&ctx)?;
    let skill = skill.ok_or_else(|| AppError::not_found("skill not found"))?;

    let questions = {
        let mut rng = rand::thread_rng();
        generators::generate(&skill.key, &mut rng, duel::DUEL_QUESTIONS).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("no generator for skill {}", skill.key))
        })?
    };
    let id = Uuid::new_v4();
    sqlx::query(duel::INSERT_DUEL_SQL)
        .bind(id)
        .bind(me)
        .bind(friend_id)
        .bind(skill_id)
        .bind(questions.len() as i32)
        .bind(now)
        .bind(duel::pending_expiry(now))
        .bind(rematch_of)
        .execute(&mut *tx)
        .await?;
    for (i, q) in questions.into_iter().enumerate() {
        sqlx::query(duel::INSERT_QUESTION_SQL)
            .bind(Uuid::new_v4())
            .bind(id)
            .bind(i as i32)
            .bind(q.kind.as_str())
            .bind(q.input.as_str())
            .bind(q.lowest_terms)
            .bind(SqlJson(&q.prompt))
            .bind(&q.expression)
            .bind(q.choices.as_ref().map(SqlJson))
            .bind(&q.answer)
            .bind(q.explanation.as_ref().map(SqlJson))
            .bind(q.figure.as_ref().map(SqlJson))
            .bind(q.tolerance.as_deref())
            .execute(&mut *tx)
            .await?;
    }
    let d = load_duel(&mut tx, id, me).await?;
    let out = view_one(&mut tx, &cur, me, &d).await?;
    tx.commit().await?;
    Ok(out)
}

pub async fn create(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<CreateReq>,
) -> AppResult<(StatusCode, Json<DuelEnvelope>)> {
    let (friend_id, _) = find_user(&st, &req.friend).await?;
    let duel = create_duel(&st, user.id, friend_id, req.skill_id, None).await?;
    Ok((StatusCode::CREATED, Json(DuelEnvelope { duel })))
}

pub async fn rematch(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<(StatusCode, Json<DuelEnvelope>)> {
    let id = parse_uuid(&raw, "duel")?;
    sweep_user(&st, user.id, Utc::now()).await?;
    let d = load_duel(&mut *st.pool.acquire().await?, id, user.id).await?;
    duel::check_rematch(d.status())?;
    let duel = create_duel(&st, user.id, d.other(user.id), d.skill_id, Some(id)).await?;
    Ok((StatusCode::CREATED, Json(DuelEnvelope { duel })))
}

// ------------------------------------------------------------------ list / get

#[derive(Serialize)]
pub struct ListOut {
    duels: Vec<DuelOut>,
    stats: DuelStats,
    waiting: i64,
}

async fn load_stats(conn: &mut PgConnection, me: i64) -> AppResult<DuelStats> {
    let rows: Vec<duel::FinishedRow> = sqlx::query_as(duel::FINISHED_SQL)
        .bind(me)
        .fetch_all(&mut *conn)
        .await?;
    let friends: Vec<(i64, String, Option<serde_json::Value>)> =
        sqlx::query_as(duel::FRIEND_NAMES_SQL)
            .bind(me)
            .fetch_all(&mut *conn)
            .await?;
    let friends = friends
        .into_iter()
        .map(|(id, u, av)| (id, (u, Avatar::resolve(id, av.as_ref()))))
        .collect();
    Ok(duel::stats(me, &rows, &friends))
}

pub async fn list(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<ListOut>> {
    let now = Utc::now();
    sweep_user(&st, user.id, now).await?;
    let cur = load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    let records: Vec<DuelRecord> = sqlx::query_as(duel::LIST_SQL)
        .bind(user.id)
        .bind(duel::MAX_CLOSED_LISTED)
        .fetch_all(&mut *conn)
        .await?;
    let duels = build_views(&mut conn, &cur, user.id, &records, now).await?;
    let waiting = duels.iter().filter(|d| d.action.is_waiting()).count() as i64;
    let stats = load_stats(&mut conn, user.id).await?;
    Ok(Json(ListOut {
        duels,
        stats,
        waiting,
    }))
}

pub async fn get(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<DuelEnvelope>> {
    let id = parse_uuid(&raw, "duel")?;
    sweep_user(&st, user.id, Utc::now()).await?;
    let cur = load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    let d = load_duel(&mut conn, id, user.id).await?;
    Ok(Json(DuelEnvelope {
        duel: view_one(&mut conn, &cur, user.id, &d).await?,
    }))
}

// ------------------------------------------------------------------ accept / decline / cancel

async fn respond(
    st: &AppState,
    user_id: i64,
    raw: &str,
    action: Respond,
) -> AppResult<Json<DuelEnvelope>> {
    let id = parse_uuid(raw, "duel")?;
    let now = Utc::now();
    let cur = load_curriculum(&st.pool).await?;
    let mut tx = st.pool.begin().await?;
    let d = lock_duel(&mut tx, id, user_id).await?;
    settle(&mut tx, &d, now).await?;
    let d = load_duel(&mut tx, id, user_id).await?;
    let role = duel::role_of(d.challenger_id, d.challenged_id, user_id)
        .ok_or_else(|| AppError::not_found("duel not found"))?;
    duel::check_respond(action, role, d.status())?;
    match action {
        Respond::Accept => {
            sqlx::query(duel::ACCEPT_SQL)
                .bind(id)
                .bind(now)
                .bind(duel::active_expiry(now))
                .execute(&mut *tx)
                .await?;
        }
        Respond::Decline | Respond::Cancel => {
            let status = if action == Respond::Decline {
                Status::Declined
            } else {
                Status::Cancelled
            };
            sqlx::query(duel::CLOSE_PENDING_SQL)
                .bind(id)
                .bind(status.as_str())
                .bind(now)
                .execute(&mut *tx)
                .await?;
        }
    }
    let d = load_duel(&mut tx, id, user_id).await?;
    let duel = view_one(&mut tx, &cur, user_id, &d).await?;
    tx.commit().await?;
    Ok(Json(DuelEnvelope { duel }))
}

pub async fn accept(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<DuelEnvelope>> {
    respond(&st, user.id, &raw, Respond::Accept).await
}

pub async fn decline(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<DuelEnvelope>> {
    respond(&st, user.id, &raw, Respond::Decline).await
}

pub async fn cancel(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<DuelEnvelope>> {
    respond(&st, user.id, &raw, Respond::Cancel).await
}

// ------------------------------------------------------------------ play

#[derive(Serialize, sqlx::FromRow)]
pub struct DuelQuestionRow {
    id: Uuid,
    idx: i32,
    kind: String,
    input: String,
    prompt: SqlJson<L10n>,
    expression: String,
    choices: Option<SqlJson<Vec<String>>>,
    figure: Option<SqlJson<Value>>,
}

/// Practice question shape.
#[derive(Serialize)]
pub struct DuelQuestionOut {
    id: Uuid,
    index: i32,
    kind: String,
    input: String,
    prompt: L10n,
    expression: String,
    choices: Option<Vec<String>>,
    figure: Option<Figure>,
    /// `match` / `order` / `number_line` (cycle 21), only for that kind.
    #[serde(flatten)]
    interactive: crate::interactive::InteractiveOut,
}

impl From<DuelQuestionRow> for DuelQuestionOut {
    fn from(r: DuelQuestionRow) -> Self {
        let (choices, interactive) =
            crate::interactive::payload(&r.kind, &r.input, r.choices.map(|c| c.0));
        Self {
            id: r.id,
            index: r.idx,
            kind: r.kind,
            input: r.input,
            prompt: r.prompt.0,
            expression: r.expression,
            choices,
            figure: r.figure.and_then(|f| serde_json::from_value(f.0).ok()),
            interactive,
        }
    }
}

#[derive(Serialize)]
pub struct StartOut {
    duel_id: Uuid,
    total: i32,
    started_at: String,
    deadline: String,
    questions: Vec<DuelQuestionOut>,
}

pub async fn start(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<StartOut>> {
    let id = parse_uuid(&raw, "duel")?;
    let now = Utc::now();
    let mut tx = st.pool.begin().await?;
    let d = lock_duel(&mut tx, id, user.id).await?;
    settle(&mut tx, &d, now).await?;
    let d = load_duel(&mut tx, id, user.id).await?;
    let role = duel::role_of(d.challenger_id, d.challenged_id, user.id)
        .ok_or_else(|| AppError::not_found("duel not found"))?;
    let plays = load_plays(&mut tx, id).await?;
    let mine = plays.iter().find(|p| p.user_id == user.id);
    if duel::check_start(role, d.status(), mine)? == StartKind::New {
        sqlx::query(duel::INSERT_PLAY_SQL)
            .bind(id)
            .bind(user.id)
            .bind(now)
            .bind(duel::play_deadline(now, d.expires_at))
            .execute(&mut *tx)
            .await?;
    }
    let play = load_plays(&mut tx, id)
        .await?
        .into_iter()
        .find(|p| p.user_id == user.id)
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("duel play missing")))?;
    // Same rows for both players: the query has no user in it.
    let questions: Vec<DuelQuestionRow> = sqlx::query_as(duel::QUESTIONS_SQL)
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(StartOut {
        duel_id: id,
        total: d.total,
        started_at: duel::rfc3339(play.started_at),
        deadline: duel::rfc3339(play.deadline),
        questions: questions.into_iter().map(Into::into).collect(),
    }))
}

/// Duel answers never carry an explanation or a diagnosis.
fn duel_answer_out(correct: bool, answered: i64, correct_count: i64) -> AnswerOut {
    AnswerOut {
        correct,
        correct_answer: None,
        explanation: None,
        diagnosis: None,
        answered,
        correct_count,
    }
}

fn require_open(d: &DuelRecord) -> AppResult<()> {
    if d.status().is_open() {
        Ok(())
    } else {
        Err(AppError::DuelWrongState("this duel is over".into()))
    }
}

pub async fn answer(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
    ApiJson(req): ApiJson<AnswerReq>,
) -> AppResult<Json<AnswerOut>> {
    let id = parse_uuid(&raw, "duel")?;
    let given = given_answer(&req.answer)?;
    let now = Utc::now();
    let mut conn = st.pool.acquire().await?;
    let d = load_duel(&mut conn, id, user.id).await?;
    require_open(&d)?;
    let plays = load_plays(&mut conn, id).await?;
    duel::check_running(plays.iter().find(|p| p.user_id == user.id), now)?;
    let question_id = Uuid::parse_str(req.question_id.trim())
        .map_err(|_| AppError::not_found("question not found"))?;
    let q: QuestionRow = sqlx::query_as(duel::QUESTION_SQL)
        .bind(question_id)
        .bind(id)
        .bind(user.id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::not_found("question not found"))?;
    super::sessions::check_question_index(
        &mut *conn,
        super::sessions::DUEL_INDEX_SQL,
        req.question_index,
        question_id,
        id,
        Some(user.id),
    )
    .await?;
    if q.user_answer.is_some() {
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }
    // No hints during the duel: the diagnosis is only shown in the review afterwards.
    let (correct, _diagnosis) = check_stored(&q, &given)?;
    let inserted = sqlx::query(duel::ANSWER_SQL)
        .bind(question_id)
        .bind(user.id)
        .bind(id)
        .bind(&given)
        .bind(correct)
        .bind(now)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if inserted == 0 {
        // Lost a race: answered twice, finished or past the deadline meanwhile.
        let plays = load_plays(&mut conn, id).await?;
        duel::check_running(plays.iter().find(|p| p.user_id == user.id), Utc::now())?;
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }
    let (answered, correct_count): (i64, i64) = sqlx::query_as(duel::COUNTS_SQL)
        .bind(id)
        .bind(user.id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(Json(duel_answer_out(correct, answered, correct_count)))
}

#[derive(Serialize)]
pub struct FinishOut {
    duel: DuelOut,
    correct_count: i64,
    total: i64,
    duration_ms: i64,
    expired: bool,
    new_badges: Vec<BadgeOut>,
}

pub async fn finish(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<FinishOut>> {
    let id = parse_uuid(&raw, "duel")?;
    let now = Utc::now();
    let cur = load_curriculum(&st.pool).await?;
    let mut tx = st.pool.begin().await?;
    let d = lock_duel(&mut tx, id, user.id).await?;
    require_open(&d)?;
    let plays = load_plays(&mut tx, id).await?;
    match plays.iter().find(|p| p.user_id == user.id) {
        None => {
            return Err(AppError::DuelWrongState(
                "start the duel before finishing it".into(),
            ))
        }
        Some(p) if p.is_finished() => {
            return Err(AppError::DuelWrongState(
                "you already played this duel".into(),
            ))
        }
        Some(_) => {}
    }
    let (correct_count, duration_ms, expired): (i32, i64, bool) =
        sqlx::query_as(duel::CLOSE_PLAY_SQL)
            .bind(id)
            .bind(user.id)
            .bind(now)
            .fetch_one(&mut *tx)
            .await?;
    let mut awarded = settle(&mut tx, &d, now).await?;
    let d = load_duel(&mut tx, id, user.id).await?;
    let duel = view_one(&mut tx, &cur, user.id, &d).await?;
    tx.commit().await?;
    Ok(Json(FinishOut {
        duel,
        correct_count: correct_count as i64,
        total: d.total as i64,
        duration_ms,
        expired,
        new_badges: awarded.remove(&user.id).unwrap_or_default(),
    }))
}

// ------------------------------------------------------------------ review

#[derive(sqlx::FromRow)]
struct DuelReviewRow {
    #[sqlx(flatten)]
    q: ReviewRow,
    friend_correct: Option<bool>,
}

#[derive(Serialize)]
pub struct DuelReviewQuestionOut {
    #[serde(flatten)]
    q: ReviewQuestionOut,
    friend_correct: Option<bool>,
}

#[derive(Serialize)]
pub struct ReviewOut {
    duel_id: Uuid,
    finished: bool,
    total: i32,
    answered: i64,
    correct_count: i64,
    questions: Vec<DuelReviewQuestionOut>,
}

/// One reviewed question: no hints while the viewer's play runs; the friend's ✓/✗ only when
/// revealed.
fn duel_review_question(
    skill_key: &str,
    finished: bool,
    reveal: bool,
    r: DuelReviewRow,
) -> DuelReviewQuestionOut {
    let mut q = review_question(skill_key, finished, r.q);
    if !finished {
        q.explanation = None;
        q.diagnosis = None;
    }
    DuelReviewQuestionOut {
        q,
        friend_correct: if reveal { r.friend_correct } else { None },
    }
}

pub async fn review(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
) -> AppResult<Json<ReviewOut>> {
    let id = parse_uuid(&raw, "duel")?;
    sweep_user(&st, user.id, Utc::now()).await?;
    let cur = load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    let d = load_duel(&mut conn, id, user.id).await?;
    let status = d.status();
    let plays = load_plays(&mut conn, id).await?;
    let mine = plays.iter().find(|p| p.user_id == user.id);
    duel::check_review(status, mine)?;
    let finished = !status.is_open() || mine.is_some_and(Play::is_finished);
    let reveal = duel::reveal_friend(status);
    let friend_id: Option<i64> = reveal.then(|| d.other(user.id));
    let rows: Vec<DuelReviewRow> = sqlx::query_as(duel::REVIEW_SQL)
        .bind(id)
        .bind(user.id)
        .bind(friend_id)
        .fetch_all(&mut *conn)
        .await?;
    let skill_key = skill_brief(&cur, d.skill_id).key;
    let answered = rows.iter().filter(|r| r.q.user_answer.is_some()).count() as i64;
    let correct_count = rows.iter().filter(|r| r.q.correct == Some(true)).count() as i64;
    Ok(Json(ReviewOut {
        duel_id: id,
        finished,
        total: d.total,
        answered,
        correct_count,
        questions: rows
            .into_iter()
            .map(|r| duel_review_question(&skill_key, finished, reveal, r))
            .collect(),
    }))
}

// ------------------------------------------------------------------ reactions

#[derive(Deserialize)]
pub struct ReactionReq {
    reaction: Reaction,
}

pub async fn react(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(raw): Path<String>,
    ApiJson(req): ApiJson<ReactionReq>,
) -> AppResult<Json<DuelEnvelope>> {
    let id = parse_uuid(&raw, "duel")?;
    let now = Utc::now();
    let cur = load_curriculum(&st.pool).await?;
    let mut tx = st.pool.begin().await?;
    let d = lock_duel(&mut tx, id, user.id).await?;
    settle(&mut tx, &d, now).await?;
    let d = load_duel(&mut tx, id, user.id).await?;
    duel::check_reaction(d.status(), false)?;
    let inserted = sqlx::query(duel::REACT_SQL)
        .bind(id)
        .bind(user.id)
        .bind(req.reaction.as_str())
        .execute(&mut *tx)
        .await?
        .rows_affected();
    duel::check_reaction(d.status(), inserted == 0)?;
    let duel = view_one(&mut tx, &cur, user.id, &d).await?;
    tx.commit().await?;
    Ok(Json(DuelEnvelope { duel }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::{SkillRow, WorldRow};
    use std::collections::HashSet;

    fn cur() -> Curriculum {
        Curriculum {
            worlds: vec![WorldRow {
                id: 1,
                key: "numbers".into(),
                ord: 1,
                title: SqlJson(L10n::same("Numbers")),
                description: SqlJson(L10n::same("")),
            }],
            skills: (1..=4)
                .map(|i| SkillRow {
                    id: i,
                    key: format!("s{i}"),
                    world_id: 1,
                    ord: i,
                    title: SqlJson(L10n::same(format!("Skill {i}"))),
                    description: SqlJson(L10n::same("")),
                })
                .collect(),
        }
    }

    #[test]
    fn skills_both_can_open_in_curriculum_order() {
        let c = cur();
        let mine = HashSet::from([1, 2, 3]);
        let theirs = HashSet::from([3, 1]);
        let s = common_skills(&c, &mine, &theirs);
        assert_eq!(s.iter().map(|s| s.id).collect::<Vec<_>>(), vec![1, 3]);
        assert_eq!(s[0].world_key, "numbers");
        assert_eq!(s[1].key, "s3");
        assert!(common_skills(&c, &mine, &HashSet::new()).is_empty());
        let v = serde_json::to_value(&s[0]).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 4);
        assert_eq!(v["title"]["en"], "Skill 1");
    }

    #[test]
    fn duel_answers_have_no_hints() {
        let v = serde_json::to_value(duel_answer_out(false, 3, 2)).unwrap();
        assert!(v["explanation"].is_null() && v["diagnosis"].is_null());
        assert!(v["correct_answer"].is_null());
        assert_eq!(v.as_object().unwrap().len(), 6);
    }

    fn review_row(user_answer: Option<&str>, correct: Option<bool>) -> DuelReviewRow {
        DuelReviewRow {
            q: ReviewRow {
                id: Uuid::nil(),
                idx: 0,
                kind: "numeric".into(),
                input: Some("integer".into()),
                prompt: SqlJson(L10n::same("Solve")),
                expression: "47 + 38 = ?".into(),
                choices: None,
                answer: "85".into(),
                explanation: Some(SqlJson(L10n::same("47 + 38 = 85"))),
                user_answer: user_answer.map(str::to_string),
                correct,
                lowest_terms: false,
                figure: None,
                tolerance: None,
            },
            friend_correct: Some(true),
        }
    }

    #[test]
    fn review_hides_hints_while_playing_and_friend_until_revealed() {
        let v = serde_json::to_value(duel_review_question(
            "add_within_100",
            false,
            false,
            review_row(Some("75"), Some(false)),
        ))
        .unwrap();
        assert!(v["explanation"].is_null() && v["diagnosis"].is_null());
        assert!(v["friend_correct"].is_null());
        // Viewer done but duel not finished (friend still to play): still no friend ✓/✗.
        let v = serde_json::to_value(duel_review_question(
            "add_within_100",
            true,
            false,
            review_row(Some("75"), Some(false)),
        ))
        .unwrap();
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
        assert!(v["friend_correct"].is_null());
        // Finished duel: the friend's ✓/✗ (never their answer).
        let v = serde_json::to_value(duel_review_question(
            "add_within_100",
            true,
            true,
            review_row(Some("75"), Some(false)),
        ))
        .unwrap();
        assert_eq!(v["friend_correct"], true);
        assert_eq!(v.as_object().unwrap().len(), 14);
        assert!(v.get("friend_answer").is_none());
        // Unanswered while playing: no correct answer leaked.
        let v = serde_json::to_value(duel_review_question(
            "add_within_100",
            false,
            false,
            review_row(None, None),
        ))
        .unwrap();
        assert!(v["correct_answer"].is_null());
    }

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// Cycle 21: interactive questions send their structured field, never the encoded
    /// `choices` nor the answer.
    #[test]
    fn interactive_question_shape() {
        let out: DuelQuestionOut = DuelQuestionRow {
            id: Uuid::nil(),
            idx: 1,
            kind: "match".into(),
            input: "match".into(),
            prompt: SqlJson(L10n::same("Match")),
            expression: String::new(),
            choices: Some(SqlJson(strings(&["7 × 8", "6 × 9", "54", "56"]))),
            figure: None,
        }
        .into();
        let v = serde_json::to_value(out).unwrap();
        assert!(v["choices"].is_null());
        assert_eq!(
            v["match"],
            serde_json::json!({"left": ["7 × 8", "6 × 9"], "right": ["54", "56"]})
        );
        assert!(v.get("order").is_none() && v.get("number_line").is_none());
        assert!(v.get("answer").is_none());
        assert_eq!(v.as_object().unwrap().len(), 9);
    }

    fn order_review_row(user_answer: Option<&str>, correct: Option<bool>) -> DuelReviewRow {
        let mut r = review_row(user_answer, correct);
        r.q.kind = "order".into();
        r.q.input = Some("order".into());
        r.q.expression = String::new();
        r.q.choices = Some(SqlJson(strings(&["asc", "5", "−2", "3"])));
        r.q.answer = "1,2,0".into();
        r
    }

    #[test]
    fn interactive_review() {
        // Unanswered while playing: the items, no answer.
        let v = serde_json::to_value(duel_review_question(
            "compare_integers",
            false,
            false,
            order_review_row(None, None),
        ))
        .unwrap();
        assert!(v["correct_answer"].is_null() && v["choices"].is_null());
        assert_eq!(v["order"]["direction"], "asc");
        assert_eq!(v["order"]["items"], serde_json::json!(["5", "−2", "3"]));
        // Answered wrong: the arrangement in the same encoding, no diagnosis.
        let v = serde_json::to_value(duel_review_question(
            "compare_integers",
            true,
            true,
            order_review_row(Some("2,1,0"), Some(false)),
        ))
        .unwrap();
        assert_eq!(v["correct_answer"], "1,2,0");
        assert_eq!(v["your_answer"], "2,1,0");
        assert!(v["diagnosis"].is_null());
    }

    /// Cycle 21: the shared answer checker dispatches on the kind first; malformed answers
    /// are 400 `invalid_answer` (nothing is stored: the handlers check before writing).
    #[test]
    fn interactive_answers_are_checked_before_any_number_parsing() {
        let row = |kind: &str, choices: &[&str], answer: &str| QuestionRow {
            skill_key: "times_tables".into(),
            prompt: SqlJson(L10n::same("Match")),
            expression: String::new(),
            kind: kind.into(),
            choices: Some(SqlJson(strings(choices))),
            answer: answer.into(),
            explanation: None,
            user_answer: None,
            input: Some(kind.into()),
            lowest_terms: false,
            figure: None,
            tolerance: None,
        };
        let m = row("match", &["7 × 8", "6 × 9", "54", "56"], "1,0");
        assert_eq!(check_stored(&m, "1,0").unwrap(), (true, None));
        assert_eq!(check_stored(&m, "0,1").unwrap(), (false, None));
        for bad in ["", "1", "1.0", "1,1", "1,0,2", "x"] {
            let e = check_stored(&m, bad).unwrap_err();
            assert_eq!(e.code(), "invalid_answer", "{bad}");
            assert_eq!(e.status(), axum::http::StatusCode::BAD_REQUEST);
        }
        // Empty (after trimming) is the same 400 as for the other kinds of malformed answer,
        // but stays a `validation_error` for a plain question.
        let plain = row("numeric", &[], "85");
        assert_eq!(
            check_stored(&plain, "").unwrap_err().code(),
            "validation_error"
        );
        let n = row("number_line", &["0", "1", "1/4", "0", "1"], "3/4");
        assert_eq!(check_stored(&n, "0.75").unwrap(), (true, None));
        assert_eq!(check_stored(&n, "1/4").unwrap(), (false, None));
        assert_eq!(
            check_stored(&n, "0.7").unwrap_err().code(),
            "invalid_answer"
        );
        // Old kinds keep `validation_error`.
        let mut c = row("numeric", &[], "5");
        c.choices = None;
        c.input = Some("integer".into());
        assert_eq!(
            check_stored(&c, "five").unwrap_err().code(),
            "validation_error"
        );
    }

    #[test]
    fn review_sql_loads_the_friend_only_when_bound() {
        let s = duel::REVIEW_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(s.contains("f.question_id = q.id AND f.user_id = $3"), "{s}");
        assert!(
            !s.contains("f.user_answer"),
            "the friend's answers are never loaded"
        );
    }

    #[test]
    fn bodies() {
        assert!(serde_json::from_str::<CreateReq>(r#"{"friend":"bob","skill_id":3}"#).is_ok());
        for bad in [
            r#"{"friend":"bob"}"#,
            r#"{"skill_id":3}"#,
            r#"{"friend":"bob","skill_id":"3"}"#,
            r#"{"friend":5,"skill_id":3}"#,
        ] {
            assert!(serde_json::from_str::<CreateReq>(bad).is_err(), "{bad}");
        }
        for ok in ["well_played", "rematch", "good_game"] {
            let r: ReactionReq =
                serde_json::from_str(&format!(r#"{{"reaction":"{ok}"}}"#)).unwrap();
            assert_eq!(r.reaction.as_str(), ok);
        }
        // Reactions are a closed enum: no free text gets through.
        for bad in [
            r#"{"reaction":"hello friend"}"#,
            r#"{"reaction":"Well_played"}"#,
            r#"{"reaction":""}"#,
            r#"{"reaction":1}"#,
            r#"{"text":"hi"}"#,
        ] {
            assert!(serde_json::from_str::<ReactionReq>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn start_question_shape_matches_practice() {
        let out: DuelQuestionOut = DuelQuestionRow {
            id: Uuid::nil(),
            idx: 2,
            kind: "numeric".into(),
            input: "integer".into(),
            prompt: SqlJson(L10n::same("Solve")),
            expression: "1 + 1 = ?".into(),
            choices: None,
            figure: Some(SqlJson(serde_json::json!({"type": "blob"}))),
        }
        .into();
        let v = serde_json::to_value(out).unwrap();
        for k in [
            "id",
            "index",
            "kind",
            "input",
            "prompt",
            "expression",
            "choices",
            "figure",
        ] {
            assert!(v.get(k).is_some(), "{k}");
        }
        assert_eq!(v.as_object().unwrap().len(), 8);
        assert_eq!(v["index"], 2);
        assert!(v["figure"].is_null());
        assert!(v.get("answer").is_none());
    }
}
