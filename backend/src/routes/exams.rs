//! World skip exams (docs/API.md "World exams"). Pure rules live in `crate::exam`; answer
//! checking and review reuse the practice-session code.

use super::sessions::{
    check_stored, given_answer, parse_uuid, review_question, AnswerOut, AnswerReq, QuestionRow,
    ReviewQuestionOut, ReviewRow,
};
use crate::{
    auth::CurrentUser,
    badges::{self, BadgeOut, Facts},
    error::{ApiJson, AppError, AppResult},
    exam::{self, Attempt, ExamStatus, Reason, Review, WorldCtx},
    figure::Figure,
    l10n::L10n,
    progress::{load_curriculum, load_progress, Curriculum},
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{types::Json as SqlJson, PgConnection};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Serializes exam bookkeeping per user (start / finish / closing expired exams).
#[cfg(test)]
const LOCK_USER_SQL: &str = crate::auth::LOCK_CALLER_SQL;

// ------------------------------------------------------------------ status helpers

/// Exam status of every world (curriculum order).
pub(crate) fn world_statuses(
    cur: &Curriculum,
    completed: &HashSet<i32>,
    unlocked: &HashSet<i32>,
    passed: &HashMap<i32, DateTime<Utc>>,
    attempts: &[Attempt],
    now: DateTime<Utc>,
) -> Vec<ExamStatus> {
    let ids: Vec<Vec<i32>> = cur
        .worlds
        .iter()
        .map(|w| cur.world_skill_ids(w.id))
        .collect();
    cur.worlds
        .iter()
        .enumerate()
        .map(|(i, w)| {
            exam::status(
                &WorldCtx {
                    world_id: w.id,
                    world_key: &w.key,
                    skill_ids: &ids[i],
                    completed: completed.contains(&w.id),
                },
                unlocked,
                passed,
                attempts,
                now,
            )
        })
        .collect()
}

pub(crate) async fn load_attempts(
    conn: &mut PgConnection,
    user_id: i64,
    now: DateTime<Utc>,
) -> Result<Vec<Attempt>, sqlx::Error> {
    type Row = (
        Uuid,
        i32,
        String,
        DateTime<Utc>,
        Option<DateTime<Utc>>,
        Option<bool>,
    );
    let rows: Vec<Row> = sqlx::query_as(exam::ATTEMPTS_SQL)
        .bind(user_id)
        .bind(now)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, world_id, world_key, expires_at, finished_at, passed)| Attempt {
                id,
                world_id,
                world_key,
                expires_at,
                finished_at,
                passed,
            },
        )
        .collect())
}

pub(crate) async fn load_passed(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<HashMap<i32, DateTime<Utc>>, sqlx::Error> {
    let rows: Vec<(i32, DateTime<Utc>)> = sqlx::query_as(exam::PASSED_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().collect())
}

/// Close every exam of the user that expired unfinished (counts as an attempt with the
/// answers given in time). Idempotent.
pub(crate) async fn close_expired(
    st: &AppState,
    cur: &Curriculum,
    user_id: i64,
    now: DateTime<Utc>,
) -> AppResult<()> {
    let ids: Vec<Uuid> = sqlx::query_scalar(exam::EXPIRED_SQL)
        .bind(user_id)
        .bind(now)
        .fetch_all(&st.pool)
        .await?;
    for id in ids {
        let mut tx = st.pool.begin().await?;
        crate::auth::lock_caller(&mut tx, user_id).await?;
        if let Some(e) = load_exam(&mut tx, id, user_id).await? {
            if e.finished_at.is_none() {
                finalize(&mut tx, cur, user_id, id, &e, now).await?;
            }
        }
        tx.commit().await?;
    }
    Ok(())
}

/// Status of every world for a user (closes expired exams first).
pub(crate) async fn user_statuses(
    st: &AppState,
    cur: &Curriculum,
    user_id: i64,
) -> AppResult<Vec<ExamStatus>> {
    let now = Utc::now();
    close_expired(st, cur, user_id, now).await?;
    let mut conn = st.pool.acquire().await?;
    let progress = load_progress(&mut conn, user_id).await?;
    let unlocked = cur.unlocked(&progress);
    let passed = load_passed(&mut conn, user_id).await?;
    let attempts = load_attempts(&mut conn, user_id, now).await?;
    let completed = cur.completed_worlds(&progress);
    Ok(world_statuses(
        cur, &completed, &unlocked, &passed, &attempts, now,
    ))
}

fn world_index(cur: &Curriculum, key: &str) -> AppResult<usize> {
    cur.worlds
        .iter()
        .position(|w| w.key == key.trim())
        .ok_or_else(|| AppError::not_found("world not found"))
}

/// Why an exam can't start, as the documented error (`None` = may start).
pub(crate) fn start_error(s: &ExamStatus) -> Option<AppError> {
    let reason = s.reason?;
    Some(match reason {
        Reason::PreviousWorldLocked => {
            AppError::forbidden("reach this world before taking its exam")
        }
        Reason::Passed => AppError::ExamNotNeeded("you already passed this exam".into()),
        Reason::AlreadyUnlocked => {
            AppError::ExamNotNeeded("this world is already completed".into())
        }
        Reason::InProgress | Reason::OtherExamInProgress => match &s.active_exam {
            Some(a) => AppError::ExamInProgress {
                exam_id: a.exam_id.to_string(),
                world_key: a.world_key.clone(),
                expires_at: a.expires_at.clone(),
            },
            None => AppError::Internal(anyhow::anyhow!("exam in progress without exam")),
        },
        Reason::Cooldown => AppError::ExamCooldown {
            retry_at: s.retry_at.clone().unwrap_or_default(),
        },
    })
}

/// The same for repeating a finished world's exam to review it (cycle 58).
fn review_error(s: &ExamStatus) -> Option<AppError> {
    match (s.review, &s.active_exam) {
        (None, _) => Some(AppError::validation(
            "finish this world before repeating its exam",
        )),
        (Some(Review::Available), _) => None,
        (Some(_), Some(a)) => Some(AppError::ExamInProgress {
            exam_id: a.exam_id.to_string(),
            world_key: a.world_key.clone(),
            expires_at: a.expires_at.clone(),
        }),
        (Some(_), None) => Some(AppError::Internal(anyhow::anyhow!(
            "exam in progress without exam"
        ))),
    }
}

// ------------------------------------------------------------------ GET status

pub async fn status(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(world_key): Path<String>,
) -> AppResult<Json<ExamStatus>> {
    let cur = load_curriculum(&st.pool).await?;
    let i = world_index(&cur, &world_key)?;
    let mut statuses = user_statuses(&st, &cur, user.id).await?;
    Ok(Json(statuses.swap_remove(i)))
}

// ------------------------------------------------------------------ start

#[derive(Serialize)]
pub struct ExamQuestionOut {
    id: Uuid,
    index: i32,
    skill_id: i32,
    kind: &'static str,
    input: &'static str,
    prompt: L10n,
    expression: String,
    choices: Option<Vec<String>>,
    figure: Option<Figure>,
    /// `match` / `order` / `number_line` (cycle 21), only for that kind.
    #[serde(flatten)]
    interactive: crate::interactive::InteractiveOut,
}

#[derive(Serialize)]
pub struct ExamStartOut {
    exam_id: Uuid,
    world_id: i32,
    world_key: String,
    total: i32,
    started_at: String,
    expires_at: String,
    /// A finished world's exam repeated to review it (cycle 58).
    review: bool,
    questions: Vec<ExamQuestionOut>,
}

#[derive(Deserialize)]
pub struct StartQuery {
    #[serde(default)]
    review: bool,
}

pub async fn start(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(world_key): Path<String>,
    Query(StartQuery { review }): Query<StartQuery>,
) -> AppResult<Json<ExamStartOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let wi = world_index(&cur, &world_key)?;
    let world = &cur.worlds[wi];
    let now = Utc::now();
    close_expired(&st, &cur, user.id, now).await?;

    let skills: Vec<(i32, String)> = cur
        .skills
        .iter()
        .filter(|s| s.world_id == world.id)
        .map(|s| (s.id, s.key.clone()))
        .collect();

    let mut tx = st.pool.begin().await?;
    crate::auth::lock_caller(&mut tx, user.id).await?;
    let progress = load_progress(&mut tx, user.id).await?;
    let unlocked = cur.unlocked(&progress);
    let passed = load_passed(&mut tx, user.id).await?;
    let attempts = load_attempts(&mut tx, user.id, now).await?;
    let completed = cur.completed_worlds(&progress);
    let s = world_statuses(&cur, &completed, &unlocked, &passed, &attempts, now).swap_remove(wi);
    let refused = if review {
        review_error(&s)
    } else {
        start_error(&s)
    };
    if let Some(e) = refused {
        return Err(e);
    }

    let questions = {
        let mut rng = rand::thread_rng();
        exam::generate_exam(&skills, &mut rng).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("no generator for world {}", world.key))
        })?
    };
    let exam_id = Uuid::new_v4();
    let total = questions.len() as i32;
    let expires_at = now + exam::time_limit();
    sqlx::query(exam::INSERT_EXAM_SQL)
        .bind(exam_id)
        .bind(user.id)
        .bind(world.id)
        .bind(total)
        .bind(now)
        .bind(expires_at)
        .bind(review)
        .execute(&mut *tx)
        .await?;
    let mut out = Vec::with_capacity(questions.len());
    for (i, (skill_id, q)) in questions.into_iter().enumerate() {
        let qid = Uuid::new_v4();
        sqlx::query(exam::INSERT_QUESTION_SQL)
            .bind(qid)
            .bind(exam_id)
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
        out.push(ExamQuestionOut {
            id: qid,
            index: i as i32,
            skill_id,
            kind: q.kind.as_str(),
            input: q.input.as_str(),
            prompt: q.prompt,
            expression: q.expression,
            choices,
            figure: q.figure,
            interactive,
        });
    }
    tx.commit().await?;

    Ok(Json(ExamStartOut {
        exam_id,
        world_id: world.id,
        world_key: world.key.clone(),
        total,
        started_at: exam::rfc3339(now),
        expires_at: exam::rfc3339(expires_at),
        review,
        questions: out,
    }))
}

// ------------------------------------------------------------------ exam row

#[derive(sqlx::FromRow)]
pub(crate) struct ExamRow {
    world_id: i32,
    key: String,
    total: i32,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    passed: Option<bool>,
    expired: bool,
    review: bool,
}

async fn load_exam(
    conn: &mut PgConnection,
    exam_id: Uuid,
    user_id: i64,
) -> Result<Option<ExamRow>, sqlx::Error> {
    sqlx::query_as(exam::EXAM_SQL)
        .bind(exam_id)
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await
}

// ------------------------------------------------------------------ answer

pub async fn answer(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(exam_id): Path<String>,
    ApiJson(req): ApiJson<AnswerReq>,
) -> AppResult<Json<AnswerOut>> {
    let exam_id = parse_uuid(&exam_id, "exam")?;
    let given = given_answer(&req.answer)?;
    let now = Utc::now();
    let mut conn = st.pool.acquire().await?;
    let e = load_exam(&mut conn, exam_id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("exam not found"))?;
    if e.finished_at.is_some() {
        return Err(AppError::validation("this exam is already finished"));
    }
    if now >= e.expires_at {
        return Err(AppError::ExamExpired);
    }
    let question_id = Uuid::parse_str(req.question_id.trim())
        .map_err(|_| AppError::not_found("question not found"))?;
    let q: QuestionRow = sqlx::query_as(exam::QUESTION_SQL)
        .bind(question_id)
        .bind(exam_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::not_found("question not found"))?;
    super::sessions::check_question_index(
        &mut *conn,
        super::sessions::EXAM_INDEX_SQL,
        req.question_index,
        question_id,
        exam_id,
        None,
    )
    .await?;
    if q.user_answer.is_some() {
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }
    // No hints during the exam: the diagnosis is only shown in the review after finishing.
    let (correct, _diagnosis) = check_stored(&q, &given)?;
    let updated = sqlx::query(exam::ANSWER_SQL)
        .bind(&given)
        .bind(correct)
        .bind(question_id)
        .bind(exam_id)
        .bind(now)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if updated == 0 {
        // Lost a race: answered twice, finished or expired meanwhile.
        let e = load_exam(&mut conn, exam_id, user.id)
            .await?
            .ok_or_else(|| AppError::not_found("exam not found"))?;
        return Err(if e.finished_at.is_some() {
            AppError::validation("this exam is already finished")
        } else if Utc::now() >= e.expires_at {
            AppError::ExamExpired
        } else {
            AppError::validation("this question has already been answered")
        });
    }
    let (answered, correct_count): (i64, i64) = sqlx::query_as(exam::COUNTS_SQL)
        .bind(exam_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(Json(exam_answer_out(correct, answered, correct_count)))
}

/// Exam answers never carry an explanation or a diagnosis.
fn exam_answer_out(correct: bool, answered: i64, correct_count: i64) -> AnswerOut {
    AnswerOut {
        correct,
        correct_answer: None,
        explanation: None,
        diagnosis: None,
        answered,
        correct_count,
    }
}

// ------------------------------------------------------------------ finish

#[derive(Serialize)]
pub struct ExamFinishOut {
    exam_id: Uuid,
    world_id: i32,
    world_key: String,
    correct_count: i64,
    total: i64,
    passed: bool,
    expired: bool,
    unlocked_skill_ids: Vec<i32>,
    retry_at: Option<String>,
    new_badges: Vec<BadgeOut>,
    duration_ms: i64,
    review: bool,
}

/// Skills unlocked by a pass, in curriculum order.
fn newly_unlocked(cur: &Curriculum, before: &HashSet<i32>, after: &HashSet<i32>) -> Vec<i32> {
    cur.skills
        .iter()
        .map(|s| s.id)
        .filter(|id| after.contains(id) && !before.contains(id))
        .collect()
}

/// Close an exam: score, pass (12/12) → world unlock + badge, fail → cooldown. Must run in a
/// transaction that holds the user lock. A repeated exam (`review`) only gets its score.
/// Touches no XP, stars, best times or streaks.
async fn finalize(
    conn: &mut PgConnection,
    cur: &Curriculum,
    user_id: i64,
    exam_id: Uuid,
    e: &ExamRow,
    now: DateTime<Utc>,
) -> AppResult<ExamFinishOut> {
    let (_answered, correct_count): (i64, i64) = sqlx::query_as(exam::COUNTS_SQL)
        .bind(exam_id)
        .fetch_one(&mut *conn)
        .await?;
    let total = e.total as i64;
    let passed = exam::is_pass(correct_count, total);
    let before = cur.unlocked(&load_progress(&mut *conn, user_id).await?);
    let (finished_at, expired, duration_ms): (DateTime<Utc>, bool, i64) =
        sqlx::query_as(exam::FINISH_SQL)
            .bind(correct_count as i32)
            .bind(passed)
            .bind(exam_id)
            .bind(now)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| AppError::validation("this exam is already finished"))?;
    let mut unlocked_skill_ids = Vec::new();
    let mut new_badges = Vec::new();
    if passed && !e.review {
        sqlx::query(exam::UNLOCK_SQL)
            .bind(user_id)
            .bind(e.world_id)
            .bind(exam_id)
            .bind(finished_at)
            .execute(&mut *conn)
            .await?;
        let after = cur.unlocked(&load_progress(&mut *conn, user_id).await?);
        unlocked_skill_ids = newly_unlocked(cur, &before, &after);
        new_badges = badges::award(&mut *conn, user_id)
            .await?
            .into_iter()
            .map(|(def, at)| BadgeOut::new(def, Some(at), &Facts::default()))
            .collect();
    }
    Ok(ExamFinishOut {
        exam_id,
        world_id: e.world_id,
        world_key: e.key.clone(),
        correct_count,
        total,
        passed,
        expired,
        unlocked_skill_ids,
        retry_at: (!passed && !e.review).then(|| exam::rfc3339(finished_at + exam::cooldown())),
        new_badges,
        duration_ms,
        review: e.review,
    })
}

pub async fn finish(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(exam_id): Path<String>,
) -> AppResult<Json<ExamFinishOut>> {
    let exam_id = parse_uuid(&exam_id, "exam")?;
    let cur = load_curriculum(&st.pool).await?;
    let now = Utc::now();
    let mut tx = st.pool.begin().await?;
    crate::auth::lock_caller(&mut tx, user.id).await?;
    let e = load_exam(&mut tx, exam_id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("exam not found"))?;
    if e.finished_at.is_some() {
        return Err(AppError::validation("this exam is already finished"));
    }
    let out = finalize(&mut tx, &cur, user.id, exam_id, &e, now).await?;
    tx.commit().await?;
    Ok(Json(out))
}

// ------------------------------------------------------------------ review

#[derive(sqlx::FromRow)]
struct ExamReviewRow {
    #[sqlx(flatten)]
    q: ReviewRow,
    skill_id: i32,
    skill_key: String,
}

#[derive(Serialize)]
pub struct ExamReviewQuestionOut {
    #[serde(flatten)]
    q: ReviewQuestionOut,
    skill_id: i32,
}

#[derive(Serialize)]
pub struct ExamReviewOut {
    exam_id: Uuid,
    world_id: i32,
    world_key: String,
    finished: bool,
    passed: Option<bool>,
    expired: bool,
    review: bool,
    total: i32,
    answered: i64,
    correct_count: i64,
    started_at: String,
    expires_at: String,
    questions: Vec<ExamReviewQuestionOut>,
}

/// A reviewed exam question: like practice, but while the exam runs no explanation or
/// diagnosis is shown (no hints).
fn exam_review_question(finished: bool, r: ExamReviewRow) -> ExamReviewQuestionOut {
    let mut q = review_question(&r.skill_key, finished, r.q);
    if !finished {
        q.explanation = None;
        q.diagnosis = None;
    }
    ExamReviewQuestionOut {
        q,
        skill_id: r.skill_id,
    }
}

pub async fn review(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(exam_id): Path<String>,
) -> AppResult<Json<ExamReviewOut>> {
    let exam_id = parse_uuid(&exam_id, "exam")?;
    let mut conn = st.pool.acquire().await?;
    let e = load_exam(&mut conn, exam_id, user.id)
        .await?
        .ok_or_else(|| AppError::not_found("exam not found"))?;
    let rows: Vec<ExamReviewRow> = sqlx::query_as(exam::REVIEW_SQL)
        .bind(exam_id)
        .fetch_all(&mut *conn)
        .await?;
    let finished = e.finished_at.is_some();
    let answered = rows.iter().filter(|r| r.q.user_answer.is_some()).count() as i64;
    let correct_count = rows.iter().filter(|r| r.q.correct == Some(true)).count() as i64;
    Ok(Json(ExamReviewOut {
        exam_id,
        world_id: e.world_id,
        world_key: e.key,
        finished,
        passed: if finished { e.passed } else { None },
        expired: e.expired,
        review: e.review,
        total: e.total,
        answered,
        correct_count,
        started_at: exam::rfc3339(e.created_at),
        expires_at: exam::rfc3339(e.expires_at),
        questions: rows
            .into_iter()
            .map(|r| exam_review_question(finished, r))
            .collect(),
    }))
}

#[cfg(test)]
mod db_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        curriculum::WORLDS,
        progress::{SkillProgress, SkillRow, UserProgress, WorldRow},
    };
    use axum::{http::StatusCode, response::IntoResponse};
    use chrono::Duration;

    fn curriculum() -> Curriculum {
        let mut worlds = vec![];
        let mut skills = vec![];
        let mut id = 0;
        for (wi, w) in WORLDS.iter().enumerate() {
            worlds.push(WorldRow {
                id: wi as i32 + 1,
                key: w.key.into(),
                ord: wi as i32 + 1,
                title: SqlJson(L10n::same(w.key)),
                description: SqlJson(L10n::same("")),
            });
            for (si, s) in w.skills.iter().enumerate() {
                id += 1;
                skills.push(SkillRow {
                    id,
                    key: s.key.into(),
                    world_id: wi as i32 + 1,
                    ord: si as i32 + 1,
                    title: SqlJson(L10n::same(s.key)),
                    description: SqlJson(L10n::same("")),
                });
            }
        }
        Curriculum { worlds, skills }
    }

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-06T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn progress(stars: &[(i32, i16)], exam_worlds: &[i32]) -> UserProgress {
        UserProgress {
            skills: stars
                .iter()
                .map(|(id, s)| {
                    (
                        *id,
                        SkillProgress {
                            stars: *s,
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            exam_worlds: exam_worlds.iter().copied().collect(),
        }
    }

    fn reasons(cur: &Curriculum, p: &UserProgress, attempts: &[Attempt]) -> Vec<Option<Reason>> {
        let passed: HashMap<i32, DateTime<Utc>> =
            p.exam_worlds.iter().map(|w| (*w, now())).collect();
        world_statuses(
            cur,
            &cur.completed_worlds(p),
            &cur.unlocked(p),
            &passed,
            attempts,
            now(),
        )
        .into_iter()
        .map(|s| s.reason)
        .collect()
    }

    #[test]
    fn availability_per_world_for_a_new_user() {
        let cur = curriculum();
        let r = reasons(&cur, &UserProgress::default(), &[]);
        assert_eq!(r.len(), WORLDS.len());
        // World 1 is reached and has an exam; the other worlds are not reached yet.
        assert_eq!(r[0], None);
        for x in &r[1..] {
            assert_eq!(*x, Some(Reason::PreviousWorldLocked));
        }
    }

    /// Passed the world 1 exam as a new user: world 1 is skipped, world 2 is open (and its exam
    /// is available).
    #[test]
    fn new_user_passes_the_world_one_exam() {
        let cur = curriculum();
        let p = progress(&[], &[1]);
        let un = cur.unlocked(&p);
        assert!(cur.world_skill_ids(1).iter().all(|id| un.contains(id)));
        assert!(un.contains(&cur.world_skill_ids(2)[0]));
        assert!(!un.contains(&cur.world_skill_ids(3)[0]));
        let r = reasons(&cur, &p, &[]);
        assert_eq!(r[0], Some(Reason::Passed));
        assert_eq!(r[1], None);
        assert_eq!(r[2], Some(Reason::PreviousWorldLocked));
        // Stars are still 0 (the skip gives none).
        assert!(p.skills.is_empty());
    }

    /// The niconiconi case: passed the world 2 exam with 0 stars, so world 3 is open.
    #[test]
    fn passing_an_exam_skips_its_world_and_opens_the_next() {
        let cur = curriculum();
        let w2 = cur.world_skill_ids(2);
        let w3 = cur.world_skill_ids(3);
        let w4 = cur.world_skill_ids(4);
        let p = progress(&[], &[2]);
        let un = cur.unlocked(&p);
        assert!(w2.iter().all(|id| un.contains(id)));
        assert!(un.contains(&w3[0]), "world 3 is open");
        assert!(!un.contains(&w3[1]));
        assert!(!un.contains(&w4[0]));
        let r = reasons(&cur, &p, &[]);
        assert_eq!(r[1], Some(Reason::Passed));
        // World 3 is reached: its exam is available; world 4 is not.
        assert_eq!(r[2], None);
        assert_eq!(r[3], Some(Reason::PreviousWorldLocked));
        // World 1 was never played: its exam is still available (it is reached).
        assert_eq!(r[0], None);
        // World 3's own exam skips world 3 and opens world 4.
        let p = progress(&[], &[2, 3]);
        assert!(cur.unlocked(&p).contains(&w4[0]));
    }

    /// Old `world_unlocks` rows (the exam of the world that was unlocked) now also open the next
    /// world; nothing that was open before gets locked.
    #[test]
    fn old_exam_rows_only_unlock_more() {
        let cur = curriculum();
        for w in 1..=WORLDS.len() as i32 {
            let p = progress(&[], &[w]);
            let un = cur.unlocked(&p);
            let next = cur.world_skill_ids(w + 1);
            if let Some(first) = next.first() {
                assert!(
                    un.contains(first),
                    "world {w} exam must open world {}",
                    w + 1
                );
            }
        }
    }

    #[test]
    fn completed_world_needs_no_exam() {
        let cur = curriculum();
        let w1 = cur.world_skill_ids(1);
        let w2 = cur.world_skill_ids(2);
        let two = |ids: &[i32]| -> Vec<(i32, i16)> { ids.iter().map(|id| (*id, 2)).collect() };
        // Every non-extra skill of world 1 at 2 stars: completed.
        let p = progress(&two(&w1), &[]);
        let r = reasons(&cur, &p, &[]);
        assert_eq!(r[0], Some(Reason::AlreadyUnlocked));
        assert_eq!(r[1], None, "world 2 reached → its exam is available");
        // (cycle 45) without the word problems, world 2 stays completed: its exam is not offered.
        let old: Vec<i32> = w2[..w2.len() - 1].to_vec();
        let r = reasons(&cur, &progress(&two(&[w1.clone(), old].concat()), &[]), &[]);
        assert_eq!(r[1], Some(Reason::AlreadyUnlocked));
        // Unlocked but with a skill under 2 stars (grandfathered / chain): still skippable.
        let stars: Vec<(i32, i16)> = w1
            .iter()
            .chain(w2.iter().take(w2.len() - 3))
            .map(|id| (*id, 2))
            .collect();
        let r = reasons(&cur, &progress(&stars, &[]), &[]);
        assert_eq!(r[0], Some(Reason::AlreadyUnlocked));
        assert_eq!(r[1], None);
        assert_eq!(r[2], Some(Reason::PreviousWorldLocked));
    }

    #[test]
    fn start_errors_match_the_contract() {
        let cur = curriculum();
        let code = |s: &ExamStatus| {
            start_error(s).map(|e| {
                let st = e.status();
                (st, e.code())
            })
        };
        let statuses = |p: &UserProgress, a: &[Attempt]| {
            let passed: HashMap<i32, DateTime<Utc>> =
                p.exam_worlds.iter().map(|w| (*w, now())).collect();
            world_statuses(
                &cur,
                &cur.completed_worlds(p),
                &cur.unlocked(p),
                &passed,
                a,
                now(),
            )
        };
        let s = statuses(&UserProgress::default(), &[]);
        assert_eq!(code(&s[0]), None);
        assert_eq!(code(&s[1]), Some((StatusCode::FORBIDDEN, "forbidden")));
        assert_eq!(code(&s[2]), Some((StatusCode::FORBIDDEN, "forbidden")));
        let s = statuses(&progress(&[], &[2]), &[]);
        assert_eq!(code(&s[1]), Some((StatusCode::CONFLICT, "exam_not_needed")));
        // One active exam per user: starting another world's exam is refused.
        let active = Attempt {
            id: Uuid::nil(),
            world_id: 3,
            world_key: "multiplication_division".into(),
            expires_at: now() + Duration::minutes(10),
            finished_at: None,
            passed: None,
        };
        let s = statuses(&progress(&[], &[2]), std::slice::from_ref(&active));
        let e = start_error(&s[2]).unwrap();
        assert_eq!(e.code(), "exam_in_progress");
        // Cycle 12 leftover: the conflict carries the running exam's expiry.
        match &e {
            AppError::ExamInProgress { expires_at, .. } => {
                assert_eq!(expires_at, "2026-12-06T10:10:00Z")
            }
            other => panic!("{other:?}"),
        }
        let v = e.into_response();
        assert_eq!(v.status(), StatusCode::CONFLICT);
        let s = statuses(&UserProgress::default(), &[active]);
        assert_eq!(
            code(&s[0]),
            Some((StatusCode::CONFLICT, "exam_in_progress"))
        );
        // Cooldown after a fail.
        let failed = Attempt {
            id: Uuid::nil(),
            world_id: 2,
            world_key: "addition_subtraction".into(),
            expires_at: now(),
            finished_at: Some(now() - Duration::hours(1)),
            passed: Some(false),
        };
        let s = statuses(&progress(&[], &[1]), &[failed]);
        match start_error(&s[1]) {
            Some(AppError::ExamCooldown { retry_at }) => {
                assert_eq!(retry_at, "2026-12-07T09:00:00Z")
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn pass_unlocks_skills_in_curriculum_order() {
        let cur = curriculum();
        let before = cur.unlocked(&progress(&[], &[]));
        let after = cur.unlocked(&progress(&[], &[2]));
        // Cycle 31: the skipped world's skills plus the first skill of the next world.
        let mut expected = cur.world_skill_ids(2);
        expected.push(cur.world_skill_ids(3)[0]);
        assert_eq!(newly_unlocked(&cur, &before, &after), expected);
        assert!(newly_unlocked(&cur, &before, &before).is_empty());
    }

    #[test]
    fn exam_answers_have_no_hints() {
        let v = serde_json::to_value(exam_answer_out(false, 3, 2)).unwrap();
        assert_eq!(v["correct"], false);
        assert!(v["correct_answer"].is_null());
        assert!(v["explanation"].is_null() && v["diagnosis"].is_null());
        assert_eq!(v.as_object().unwrap().len(), 6);
    }

    fn review_row(user_answer: Option<&str>, correct: Option<bool>) -> ExamReviewRow {
        ExamReviewRow {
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
            skill_id: 9,
            skill_key: "add_within_100".into(),
        }
    }

    #[test]
    fn review_hides_hints_until_finished_then_shows_diagnoses() {
        let v = serde_json::to_value(exam_review_question(
            false,
            review_row(Some("75"), Some(false)),
        ))
        .unwrap();
        assert_eq!(v["skill_id"], 9);
        assert_eq!(v["your_answer"], "75");
        assert_eq!(v["correct_answer"], "85");
        assert!(v["explanation"].is_null());
        assert!(v["diagnosis"].is_null());
        let v = serde_json::to_value(exam_review_question(false, review_row(None, None))).unwrap();
        assert!(v["correct_answer"].is_null());
        // After finish: explanation and the diagnosis (per question skill).
        let v = serde_json::to_value(exam_review_question(
            true,
            review_row(Some("75"), Some(false)),
        ))
        .unwrap();
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
        assert!(v["explanation"].is_object());
        // Practice review shape + skill_id.
        assert_eq!(v.as_object().unwrap().len(), 14);
    }

    #[test]
    fn finish_out_has_no_stars_xp_or_record() {
        let v = serde_json::to_value(ExamFinishOut {
            exam_id: Uuid::nil(),
            world_id: 2,
            world_key: "addition_subtraction".into(),
            correct_count: 11,
            total: 12,
            passed: false,
            expired: false,
            unlocked_skill_ids: vec![],
            retry_at: Some("2026-12-07T10:00:00Z".into()),
            new_badges: vec![],
            duration_ms: 1000,
            review: false,
        })
        .unwrap();
        for k in [
            "stars",
            "xp_gained",
            "total_xp",
            "level",
            "level_up",
            "streak_days",
            "new_record",
        ] {
            assert!(v.get(k).is_none(), "{k}");
        }
        assert_eq!(v.as_object().unwrap().len(), 12);
        assert_eq!(v["retry_at"], "2026-12-07T10:00:00Z");
    }

    #[test]
    fn migration_is_additive_and_allows_one_active_exam() {
        let m = include_str!("../../migrations/0009_world_exams.sql");
        let up = m.to_uppercase().replace("ON DELETE", "");
        for bad in ["DROP ", "ALTER TABLE", "DELETE ", "UPDATE ", "TRUNCATE"] {
            assert!(!up.contains(bad), "{bad}");
        }
        assert!(m.contains("ON world_exams (user_id) WHERE finished_at IS NULL"));
        assert!(m.contains("CREATE UNIQUE INDEX IF NOT EXISTS world_exams_one_active_idx"));
        assert!(m.contains("PRIMARY KEY (user_id, world_id)"));
        assert!(LOCK_USER_SQL.ends_with("FOR UPDATE"));
    }
}
