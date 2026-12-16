//! Daily challenge (docs/API.md "Daily challenge"). Pure rules and SQL live in `crate::daily`;
//! answer checking and review reuse the practice-session code (like world exams).

use super::sessions::{
    check_stored, given_answer, parse_uuid, review_question, stored_figure, AnswerOut, AnswerReq,
    QuestionRow, ReviewQuestionOut, ReviewRow,
};
use crate::{
    auth::CurrentUser,
    badges::{self, BadgeOut, Facts},
    daily::{self, ChallengeRow, DailyStatus, SkillInfo, StartAction, Streak},
    error::{ApiJson, AppError, AppResult},
    figure::Figure,
    game,
    l10n::L10n,
    progress::{load_curriculum, load_progress, Curriculum, UserProgress},
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;
use sqlx::{types::Json as SqlJson, PgConnection};
use std::collections::HashMap;
use uuid::Uuid;

// ------------------------------------------------------------------ helpers

/// Every skill with what the question mix looks at (curriculum order).
pub(crate) fn skill_infos(
    cur: &Curriculum,
    progress: &UserProgress,
    last_practised: &HashMap<i32, DateTime<Utc>>,
) -> Vec<SkillInfo> {
    cur.skills
        .iter()
        .map(|s| SkillInfo {
            id: s.id,
            key: s.key.clone(),
            world_index: cur
                .worlds
                .iter()
                .position(|w| w.id == s.world_id)
                .unwrap_or(usize::MAX),
            stars: progress.get(&s.id).map_or(0, |p| p.stars),
            last_practised: last_practised.get(&s.id).copied(),
            exam_world: progress.exam_worlds.contains(&s.world_id),
        })
        .collect()
}

/// Brand-new player: nothing practised and no exam passed (→ world 1 questions only).
pub(crate) fn is_new_player(progress: &UserProgress) -> bool {
    progress.skills.is_empty() && progress.exam_worlds.is_empty()
}

/// The skills today's challenge may use for this user.
async fn user_pool(
    conn: &mut PgConnection,
    cur: &Curriculum,
    user_id: i64,
) -> AppResult<Vec<SkillInfo>> {
    let progress = load_progress(&mut *conn, user_id).await?;
    let unlocked = cur.unlocked(&progress);
    let last: Vec<(i32, Option<DateTime<Utc>>)> = sqlx::query_as(daily::LAST_PRACTISED_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    let last: HashMap<i32, DateTime<Utc>> = last
        .into_iter()
        .filter_map(|(id, t)| t.map(|t| (id, t)))
        .collect();
    Ok(daily::pool(
        &skill_infos(cur, &progress, &last),
        &unlocked,
        is_new_player(&progress),
    ))
}

async fn load_challenge(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: i64,
) -> Result<Option<ChallengeRow>, sqlx::Error> {
    sqlx::query_as(daily::CHALLENGE_SQL)
        .bind(id)
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await
}

async fn load_today(
    conn: &mut PgConnection,
    user_id: i64,
    day: NaiveDate,
) -> Result<Option<ChallengeRow>, sqlx::Error> {
    sqlx::query_as(daily::TODAY_SQL)
        .bind(user_id)
        .bind(day)
        .fetch_optional(&mut *conn)
        .await
}

async fn counts(conn: &mut PgConnection, id: Uuid) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(daily::COUNTS_SQL)
        .bind(id)
        .fetch_one(&mut *conn)
        .await
}

async fn load_streak(
    conn: &mut PgConnection,
    user_id: i64,
    now: DateTime<Utc>,
) -> Result<Streak, sqlx::Error> {
    let days: Vec<NaiveDate> = sqlx::query_scalar(daily::STREAK_DAYS_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(daily::streak(&days, daily::day_of(now)))
}

/// Locks the caller's row (`daily::LOCK_USER_SQL`); a row deleted meanwhile → 401.
async fn lock_user(conn: &mut PgConnection, user_id: i64) -> AppResult<()> {
    crate::auth::lock_caller(conn, user_id).await
}

/// Close every challenge of the user that expired unfinished (with the answers given in time;
/// gives the XP when completed). Idempotent.
pub(crate) async fn close_expired(
    st: &AppState,
    user_id: i64,
    now: DateTime<Utc>,
) -> AppResult<()> {
    let ids: Vec<Uuid> = sqlx::query_scalar(daily::EXPIRED_SQL)
        .bind(user_id)
        .bind(now)
        .fetch_all(&st.pool)
        .await?;
    for id in ids {
        let mut tx = st.pool.begin().await?;
        lock_user(&mut tx, user_id).await?;
        if let Some(c) = load_challenge(&mut tx, id, user_id).await? {
            if c.finished_at.is_none() {
                finalize(&mut tx, user_id, &c, now).await?;
            }
        }
        tx.commit().await?;
    }
    Ok(())
}

// ------------------------------------------------------------------ GET status

pub async fn status(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<DailyStatus>> {
    let now = Utc::now();
    close_expired(&st, user.id, now).await?;
    let mut conn = st.pool.acquire().await?;
    let today = load_today(&mut conn, user.id, daily::day_of(now)).await?;
    let (answered, correct) = match &today {
        Some(c) => counts(&mut conn, c.id).await?,
        None => (0, 0),
    };
    let streak = load_streak(&mut conn, user.id, now).await?;
    Ok(Json(daily::status(
        now,
        today.as_ref().map(|c| (c, answered, correct)),
        streak,
    )))
}

// ------------------------------------------------------------------ start

#[derive(Debug, Serialize)]
pub struct DailyQuestionOut {
    id: Uuid,
    index: i32,
    skill_id: i32,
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

#[derive(Debug, Serialize)]
pub struct DailyStartOut {
    challenge_id: Uuid,
    day: String,
    total: i32,
    resumed: bool,
    started_at: String,
    expires_at: String,
    questions: Vec<DailyQuestionOut>,
}

#[derive(sqlx::FromRow)]
struct StoredQuestion {
    id: Uuid,
    idx: i32,
    skill_id: i32,
    kind: String,
    input: String,
    prompt: SqlJson<L10n>,
    expression: String,
    choices: Option<SqlJson<Vec<String>>>,
    figure: Option<SqlJson<Value>>,
}

fn start_out(c: &ChallengeRow, resumed: bool, questions: Vec<DailyQuestionOut>) -> DailyStartOut {
    DailyStartOut {
        challenge_id: c.id,
        day: c.day.to_string(),
        total: c.total,
        resumed,
        started_at: daily::rfc3339(c.created_at),
        expires_at: daily::rfc3339(c.expires_at),
        questions,
    }
}

/// Start (or resume) today's challenge. Holds the user lock, so a double start returns the same
/// challenge; the unique (user, day) row backs that up.
pub async fn start(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<DailyStartOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let now = Utc::now();
    close_expired(&st, user.id, now).await?;
    let day = daily::day_of(now);

    let mut tx = st.pool.begin().await?;
    lock_user(&mut tx, user.id).await?;
    let today = load_today(&mut tx, user.id, day).await?;
    let action = daily::start_action(today.as_ref(), now);
    if action == StartAction::Done {
        return Err(AppError::DailyDone);
    }
    if let Some(c) = today.filter(|_| action == StartAction::Resume) {
        let rows: Vec<StoredQuestion> = sqlx::query_as(daily::START_QUESTIONS_SQL)
            .bind(c.id)
            .fetch_all(&mut *tx)
            .await?;
        tx.commit().await?;
        let questions = rows
            .into_iter()
            .map(|q| {
                let (choices, interactive) =
                    crate::interactive::payload(&q.kind, &q.input, q.choices.map(|c| c.0));
                DailyQuestionOut {
                    id: q.id,
                    index: q.idx,
                    skill_id: q.skill_id,
                    kind: q.kind,
                    input: q.input,
                    prompt: q.prompt.0,
                    expression: q.expression,
                    choices,
                    figure: stored_figure(q.figure),
                    interactive,
                }
            })
            .collect();
        return Ok(Json(start_out(&c, true, questions)));
    }

    let pool = user_pool(&mut tx, &cur, user.id).await?;
    let questions = {
        let mut rng = rand::thread_rng();
        daily::generate(&pool, now, &mut rng)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("no daily challenge questions")))?
    };
    let c = ChallengeRow {
        id: Uuid::new_v4(),
        day,
        total: questions.len() as i32,
        created_at: now,
        expires_at: now + daily::time_limit(),
        finished_at: None,
        correct_count: None,
        completed: false,
        expired: false,
        xp_gained: None,
    };
    let inserted = sqlx::query(daily::INSERT_CHALLENGE_SQL)
        .bind(c.id)
        .bind(user.id)
        .bind(c.day)
        .bind(c.total)
        .bind(c.created_at)
        .bind(c.expires_at)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if inserted == 0 {
        // Cannot happen while the user row is locked; never create a second challenge.
        return Err(AppError::Internal(anyhow::anyhow!(
            "daily challenge already exists"
        )));
    }
    let mut out = Vec::with_capacity(questions.len());
    for (i, (skill_id, q)) in questions.into_iter().enumerate() {
        let qid = Uuid::new_v4();
        sqlx::query(daily::INSERT_QUESTION_SQL)
            .bind(qid)
            .bind(c.id)
            .bind(i as i32)
            .bind(skill_id)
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
        let (choices, interactive) =
            crate::interactive::payload(q.kind.as_str(), q.input.as_str(), q.choices);
        out.push(DailyQuestionOut {
            id: qid,
            index: i as i32,
            skill_id,
            kind: q.kind.as_str().to_string(),
            input: q.input.as_str().to_string(),
            prompt: q.prompt,
            expression: q.expression,
            choices,
            figure: q.figure,
            interactive,
        });
    }
    tx.commit().await?;
    Ok(Json(start_out(&c, false, out)))
}

// ------------------------------------------------------------------ answer

/// Daily answers never carry an explanation or a diagnosis (no hints during play).
fn daily_answer_out(correct: bool, answered: i64, correct_count: i64) -> AnswerOut {
    AnswerOut {
        correct,
        correct_answer: None,
        explanation: None,
        diagnosis: None,
        answered,
        correct_count,
    }
}

pub async fn answer(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
    ApiJson(req): ApiJson<AnswerReq>,
) -> AppResult<Json<AnswerOut>> {
    let id = parse_uuid(&id, "daily challenge")?;
    let given = given_answer(&req.answer)?;
    let now = Utc::now();
    let mut conn = st.pool.acquire().await?;
    let c = load_challenge(&mut conn, id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("daily challenge not found"))?;
    if c.finished_at.is_some() {
        return Err(AppError::validation(
            "this daily challenge is already finished",
        ));
    }
    if now >= c.expires_at {
        return Err(AppError::DailyExpired);
    }
    let question_id = Uuid::parse_str(req.question_id.trim())
        .map_err(|_| AppError::not_found("question not found"))?;
    let q: QuestionRow = sqlx::query_as(daily::QUESTION_SQL)
        .bind(question_id)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::not_found("question not found"))?;
    super::sessions::check_question_index(
        &mut *conn,
        super::sessions::DAILY_INDEX_SQL,
        req.question_index,
        question_id,
        id,
        None,
    )
    .await?;
    if q.user_answer.is_some() {
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }
    let (correct, _diagnosis) = check_stored(&q, &given)?;
    let updated = sqlx::query(daily::ANSWER_SQL)
        .bind(&given)
        .bind(correct)
        .bind(question_id)
        .bind(id)
        .bind(now)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if updated == 0 {
        // Lost a race: answered twice, finished or expired meanwhile.
        let c = load_challenge(&mut conn, id, user.id)
            .await?
            .ok_or_else(|| AppError::not_found("daily challenge not found"))?;
        return Err(if c.finished_at.is_some() {
            AppError::validation("this daily challenge is already finished")
        } else if Utc::now() >= c.expires_at {
            AppError::DailyExpired
        } else {
            AppError::validation("this question has already been answered")
        });
    }
    let (answered, correct_count) = counts(&mut conn, id).await?;
    Ok(Json(daily_answer_out(correct, answered, correct_count)))
}

// ------------------------------------------------------------------ finish

#[derive(Debug, Serialize)]
pub struct DailyFinishOut {
    challenge_id: Uuid,
    day: String,
    correct_count: i64,
    total: i64,
    completed: bool,
    expired: bool,
    xp_gained: i64,
    total_xp: i64,
    level: i64,
    level_up: bool,
    streak: Streak,
    new_badges: Vec<BadgeOut>,
    duration_ms: i64,
}

/// Close a challenge: score, XP (once: `FINISH_SQL` only updates an unfinished row), XP event,
/// daily streak and badges. Must run in a transaction holding the user lock. Touches no stars,
/// best times, practice streak or sessions.
async fn finalize(
    conn: &mut PgConnection,
    user_id: i64,
    c: &ChallengeRow,
    now: DateTime<Utc>,
) -> AppResult<DailyFinishOut> {
    let (answered, correct_count) = counts(&mut *conn, c.id).await?;
    let (completed, xp) = daily::reward(answered, correct_count);
    let (finished_at, expired, duration_ms): (DateTime<Utc>, bool, i64) =
        sqlx::query_as(daily::FINISH_SQL)
            .bind(correct_count as i32)
            .bind(completed)
            .bind(xp as i32)
            .bind(c.id)
            .bind(now)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| AppError::validation("this daily challenge is already finished"))?;
    let total_xp: i64 = sqlx::query_scalar(daily::ADD_XP_SQL)
        .bind(xp)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    if xp > 0 {
        sqlx::query(daily::XP_EVENT_SQL)
            .bind(user_id)
            .bind(xp)
            .bind(finished_at)
            .bind(c.id)
            .execute(&mut *conn)
            .await?;
    }
    let streak = load_streak(&mut *conn, user_id, now).await?;
    let new_badges = badges::award(&mut *conn, user_id)
        .await?
        .into_iter()
        .map(|(def, at)| BadgeOut::new(def, Some(at), &Facts::default()))
        .collect();
    Ok(finish_out(
        c,
        correct_count,
        (completed, expired, xp),
        total_xp,
        streak,
        new_badges,
        duration_ms,
    ))
}

fn finish_out(
    c: &ChallengeRow,
    correct_count: i64,
    (completed, expired, xp): (bool, bool, i64),
    total_xp: i64,
    streak: Streak,
    new_badges: Vec<BadgeOut>,
    duration_ms: i64,
) -> DailyFinishOut {
    let level = game::level_for_xp(total_xp);
    DailyFinishOut {
        challenge_id: c.id,
        day: c.day.to_string(),
        correct_count,
        total: c.total as i64,
        completed,
        expired,
        xp_gained: xp,
        total_xp,
        level,
        level_up: level > game::level_for_xp(total_xp - xp),
        streak,
        new_badges,
        duration_ms,
    }
}

pub async fn finish(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<DailyFinishOut>> {
    let id = parse_uuid(&id, "daily challenge")?;
    let now = Utc::now();
    let mut tx = st.pool.begin().await?;
    lock_user(&mut tx, user.id).await?;
    let c = load_challenge(&mut tx, id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("daily challenge not found"))?;
    if c.finished_at.is_some() {
        return Err(AppError::validation(
            "this daily challenge is already finished",
        ));
    }
    let out = finalize(&mut tx, user.id, &c, now).await?;
    tx.commit().await?;
    Ok(Json(out))
}

// ------------------------------------------------------------------ review

#[derive(sqlx::FromRow)]
struct DailyReviewRow {
    #[sqlx(flatten)]
    q: ReviewRow,
    skill_id: i32,
    skill_key: String,
}

#[derive(Serialize)]
pub struct DailyReviewQuestionOut {
    #[serde(flatten)]
    q: ReviewQuestionOut,
    skill_id: i32,
}

#[derive(Serialize)]
pub struct DailyReviewOut {
    challenge_id: Uuid,
    day: String,
    finished: bool,
    completed: bool,
    expired: bool,
    total: i32,
    answered: i64,
    correct_count: i64,
    xp_gained: Option<i64>,
    started_at: String,
    expires_at: String,
    questions: Vec<DailyReviewQuestionOut>,
}

/// While the challenge runs no explanation or diagnosis is shown (no hints).
fn daily_review_question(finished: bool, r: DailyReviewRow) -> DailyReviewQuestionOut {
    let mut q = review_question(&r.skill_key, finished, r.q);
    if !finished {
        q.explanation = None;
        q.diagnosis = None;
    }
    DailyReviewQuestionOut {
        q,
        skill_id: r.skill_id,
    }
}

pub async fn review(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<DailyReviewOut>> {
    let id = parse_uuid(&id, "daily challenge")?;
    let mut conn = st.pool.acquire().await?;
    let c = load_challenge(&mut conn, id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("daily challenge not found"))?;
    let rows: Vec<DailyReviewRow> = sqlx::query_as(daily::REVIEW_SQL)
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    let finished = c.finished_at.is_some();
    let answered = rows.iter().filter(|r| r.q.user_answer.is_some()).count() as i64;
    let correct_count = rows.iter().filter(|r| r.q.correct == Some(true)).count() as i64;
    Ok(Json(DailyReviewOut {
        challenge_id: c.id,
        day: c.day.to_string(),
        finished,
        completed: c.completed,
        expired: c.expired,
        total: c.total,
        answered,
        correct_count,
        xp_gained: if finished {
            Some(c.xp_gained.unwrap_or(0) as i64)
        } else {
            None
        },
        started_at: daily::rfc3339(c.created_at),
        expires_at: daily::rfc3339(c.expires_at),
        questions: rows
            .into_iter()
            .map(|r| daily_review_question(finished, r))
            .collect(),
    }))
}

#[cfg(test)]
mod tests;
