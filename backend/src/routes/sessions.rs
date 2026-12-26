use crate::{
    answer::{check_answer_tol, Input},
    auth::{caller_row, lock_caller, CurrentUser},
    badges::{self, BadgeOut, Facts},
    diagnosis::{self, Diagnosis, QuestionView},
    error::{ApiJson, AppError, AppResult},
    figure::Figure,
    game,
    generators::{self, Kind, QUESTIONS_PER_SESSION},
    interactive::{self, InteractiveOut},
    l10n::L10n,
    mistakes::{self as mk, TopicKey},
    progress::{load_curriculum, load_progress},
    state::AppState,
    weekly,
};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json as SqlJson;
use uuid::Uuid;

use super::mistakes::{self as mroutes, AnswerTopicOut, FixedTopicOut, QuestionTopicOut};

pub(crate) fn parse_uuid(s: &str, what: &str) -> AppResult<Uuid> {
    Uuid::parse_str(s.trim()).map_err(|_| AppError::not_found(format!("{what} not found")))
}

// ------------------------------------------------------------------ start

#[derive(Serialize)]
pub struct QuestionOut {
    id: Uuid,
    index: i32,
    kind: &'static str,
    input: &'static str,
    prompt: L10n,
    expression: String,
    choices: Option<Vec<String>>,
    figure: Option<Figure>,
    /// `match` / `order` / `number_line` (cycle 21), only for that kind.
    #[serde(flatten)]
    interactive: InteractiveOut,
}

impl QuestionOut {
    pub(crate) fn new(id: Uuid, index: i32, q: generators::Question) -> Self {
        let (choices, interactive) =
            interactive::payload(q.kind.as_str(), q.input.as_str(), q.choices);
        Self {
            id,
            index,
            kind: q.kind.as_str(),
            input: q.input.as_str(),
            prompt: q.prompt,
            expression: q.expression,
            choices,
            figure: q.figure,
            interactive,
        }
    }
}

/// Session kinds (`practice_sessions.kind`, since cycle 16).
pub(crate) const KIND_PRACTICE: &str = "practice";
pub(crate) const KIND_MISTAKES: &str = "mistakes";

#[derive(Serialize)]
pub struct StartOut {
    session_id: Uuid,
    /// Always `practice` here (since cycle 16).
    kind: &'static str,
    skill_id: i32,
    total: i32,
    questions: Vec<QuestionOut>,
}

pub async fn start(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(skill_id): Path<String>,
) -> AppResult<Json<StartOut>> {
    let skill_id: i32 = skill_id
        .trim()
        .parse()
        .map_err(|_| AppError::not_found("skill not found"))?;
    let cur = load_curriculum(&st.pool).await?;
    let skill = cur
        .skills
        .iter()
        .find(|s| s.id == skill_id)
        .ok_or_else(|| AppError::not_found("skill not found"))?;
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    if !cur.unlocked(&progress).contains(&skill_id) {
        return Err(AppError::forbidden("this skill is still locked"));
    }

    let questions = {
        let mut rng = rand::thread_rng();
        generators::generate(&skill.key, &mut rng, QUESTIONS_PER_SESSION).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("no generator for skill {}", skill.key))
        })?
    };

    let session_id = Uuid::new_v4();
    let total = questions.len() as i32;
    let mut tx = st.pool.begin().await?;
    // Re-check the caller under a lock: an account deleted meanwhile is 401 (cycle 16).
    lock_caller(&mut tx, user.id).await?;
    sqlx::query(
        "INSERT INTO practice_sessions (id, user_id, skill_id, total) VALUES ($1, $2, $3, $4)",
    )
    .bind(session_id)
    .bind(user.id)
    .bind(skill_id)
    .bind(total)
    .execute(&mut *tx)
    .await?;

    let mut out = Vec::with_capacity(questions.len());
    for (i, q) in questions.into_iter().enumerate() {
        let qid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO session_questions
               (id, session_id, idx, kind, prompt, expression, choices, answer, explanation,
                input, lowest_terms, figure, tolerance)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(qid)
        .bind(session_id)
        .bind(i as i32)
        .bind(q.kind.as_str())
        .bind(SqlJson(&q.prompt))
        .bind(&q.expression)
        .bind(q.choices.as_ref().map(SqlJson))
        .bind(&q.answer)
        .bind(q.explanation.as_ref().map(SqlJson))
        .bind(q.input.as_str())
        .bind(q.lowest_terms)
        .bind(q.figure.as_ref().map(SqlJson))
        .bind(q.tolerance.as_deref())
        .execute(&mut *tx)
        .await?;
        out.push(QuestionOut::new(qid, i as i32, q));
    }
    tx.commit().await?;
    // Cycle 24: starting a session opens the skill (clears its `is_new`).
    crate::content_updates::mark_skill_opened(&st.pool, user.id, &skill.key).await?;

    Ok(Json(StartOut {
        session_id,
        kind: KIND_PRACTICE,
        skill_id,
        total,
        questions: out,
    }))
}

// ------------------------------------------------------------------ answer

#[derive(Deserialize)]
pub struct AnswerReq {
    pub(crate) question_id: String,
    /// Normally a string; numbers are accepted too.
    pub(crate) answer: Value,
    /// Cycle 31: the `index` of the question the client is showing. When present and different
    /// from the stored index of `question_id` → 409 `question_mismatch`. Absent = no check.
    #[serde(default)]
    pub(crate) question_index: Option<i32>,
}

/// `(idx of the question, first unanswered idx)` for a question of a session
/// (`$1` question id, `$2` session id).
pub(crate) const SESSION_INDEX_SQL: &str = "SELECT q.idx,
            (SELECT MIN(o.idx) FROM session_questions o
             WHERE o.session_id = $2 AND o.user_answer IS NULL)
     FROM session_questions q WHERE q.id = $1 AND q.session_id = $2";

/// Same for an exam (`$1` question id, `$2` exam id).
pub(crate) const EXAM_INDEX_SQL: &str = "SELECT q.idx,
            (SELECT MIN(o.idx) FROM exam_questions o
             WHERE o.exam_id = $2 AND o.user_answer IS NULL)
     FROM exam_questions q WHERE q.id = $1 AND q.exam_id = $2";

/// Same for a daily challenge (`$1` question id, `$2` challenge id).
pub(crate) const DAILY_INDEX_SQL: &str = "SELECT q.idx,
            (SELECT MIN(o.idx) FROM daily_questions o
             WHERE o.challenge_id = $2 AND o.user_answer IS NULL)
     FROM daily_questions q WHERE q.id = $1 AND q.challenge_id = $2";

/// Same for a duel, for the caller (`$1` question id, `$2` duel id, `$3` user id): answers live
/// in `duel_answers`.
pub(crate) const DUEL_INDEX_SQL: &str = "SELECT q.idx,
            (SELECT MIN(o.idx) FROM duel_questions o
             WHERE o.duel_id = $2
               AND NOT EXISTS (SELECT 1 FROM duel_answers a
                               WHERE a.question_id = o.id AND a.user_id = $3))
     FROM duel_questions q WHERE q.id = $1 AND q.duel_id = $2";

/// Pure rule: a mismatch when the client sent an index that differs from the question's.
pub(crate) fn index_mismatch(
    sent: Option<i32>,
    actual: i32,
    current: Option<i32>,
) -> Option<AppError> {
    match sent {
        Some(i) if i != actual => Some(AppError::QuestionMismatch {
            current_index: current,
        }),
        _ => None,
    }
}

/// Rejects an answer written for another question (cycle 31). No-op without `question_index`.
/// `user_id` is only bound by the duel statement (`$3`).
pub(crate) async fn check_question_index<'e>(
    ex: impl sqlx::PgExecutor<'e>,
    sql: &'static str,
    sent: Option<i32>,
    question_id: Uuid,
    container_id: Uuid,
    user_id: Option<i64>,
) -> AppResult<()> {
    if sent.is_none() {
        return Ok(());
    }
    let mut q = sqlx::query_as::<_, (i32, Option<i32>)>(sql)
        .bind(question_id)
        .bind(container_id);
    if let Some(u) = user_id {
        q = q.bind(u);
    }
    if let Some((actual, current)) = q.fetch_optional(ex).await? {
        if let Some(e) = index_mismatch(sent, actual, current) {
            return Err(e);
        }
    }
    Ok(())
}

#[derive(Serialize)]
pub struct AnswerOut {
    pub(crate) correct: bool,
    /// `null` in exam, daily and duel runs (answers are revealed only in the review).
    pub(crate) correct_answer: Option<String>,
    /// Decimals follow the language (cycle 15).
    #[serde(serialize_with = "crate::l10n::ser_locale_decimals_opt")]
    pub(crate) explanation: Option<L10n>,
    pub(crate) diagnosis: Option<Diagnosis>,
    pub(crate) answered: i64,
    pub(crate) correct_count: i64,
}

#[derive(sqlx::FromRow)]
pub(crate) struct QuestionRow {
    pub(crate) skill_key: String,
    pub(crate) prompt: SqlJson<L10n>,
    pub(crate) expression: String,
    pub(crate) kind: String,
    pub(crate) choices: Option<SqlJson<Vec<String>>>,
    pub(crate) answer: String,
    pub(crate) explanation: Option<SqlJson<L10n>>,
    pub(crate) user_answer: Option<String>,
    pub(crate) input: Option<String>,
    pub(crate) lowest_terms: bool,
    pub(crate) figure: Option<SqlJson<Value>>,
    pub(crate) tolerance: Option<String>,
}

/// A stored figure; rows from before cycle 10 (NULL) or anything unreadable → none.
pub(crate) fn stored_figure(v: Option<SqlJson<Value>>) -> Option<Figure> {
    v.and_then(|j| serde_json::from_value(j.0).ok())
}

/// Answer format of a stored question; rows from before the `input` column fall back to the
/// old behaviour (choice, or any number).
pub(crate) fn question_input(kind: &str, input: Option<&str>) -> Input {
    input
        .and_then(Input::parse)
        .unwrap_or(if kind == Kind::Choice.as_str() {
            Input::Choice
        } else {
            Input::Integer
        })
}

/// The submitted answer as text (trimmed; numbers accepted), at most 64 characters. May be empty
/// here: [`check_stored`] rejects an empty answer by the question's kind (interactive →
/// `invalid_answer`, others → `validation_error`).
pub(crate) fn given_answer(v: &Value) -> AppResult<String> {
    let given = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => return Err(AppError::validation("answer must be a string")),
    };
    if given.chars().count() > 64 {
        return Err(AppError::validation("answer is too long"));
    }
    Ok(given)
}

/// Whether an answer (see [`given_answer`]) to a question that is not interactive is correct;
/// malformed → `validation_error`. Practice, exams, duels… and live matches all judge here.
pub(crate) fn check_plain(
    input: Input,
    lowest_terms: bool,
    answer: &str,
    given: &str,
    choices: Option<&[String]>,
    tolerance: Option<&str>,
) -> AppResult<bool> {
    if given.is_empty() {
        return Err(AppError::validation("answer must not be empty"));
    }
    check_answer_tol(input, lowest_terms, answer, given, choices, tolerance)
        .map_err(AppError::validation)
}

/// Checks an answer against a stored question: `(correct, diagnosis)`. Malformed answers →
/// `validation_error` (the question is not consumed).
pub(crate) fn check_stored(q: &QuestionRow, given: &str) -> AppResult<(bool, Option<Diagnosis>)> {
    // Interactive questions (cycle 21) first, before any numeric parsing: malformed →
    // 400 `invalid_answer`, no diagnosis.
    if interactive::is_interactive(&q.kind) {
        if given.is_empty() {
            return Err(AppError::InvalidAnswer("answer must not be empty".into()));
        }
        let correct = interactive::check(
            &q.kind,
            q.choices.as_ref().map(|c| c.0.as_slice()),
            &q.answer,
            given,
        )
        .map_err(|m| AppError::InvalidAnswer(m.to_string()))?;
        return Ok((correct, None));
    }
    let figure = stored_figure(q.figure.clone());
    let correct = check_plain(
        question_input(&q.kind, q.input.as_deref()),
        q.lowest_terms,
        &q.answer,
        given,
        q.choices.as_ref().map(|c| c.0.as_slice()),
        q.tolerance.as_deref(),
    )?;
    let diagnosis = if correct {
        None
    } else {
        diagnose_stored(
            &q.skill_key,
            &StoredQ {
                prompt: &q.prompt.0,
                expression: &q.expression,
                kind: &q.kind,
                input: q.input.as_deref(),
                lowest_terms: q.lowest_terms,
                answer: &q.answer,
                choices: q.choices.as_ref().map(|c| c.0.as_slice()),
                figure: figure.as_ref(),
                tolerance: q.tolerance.as_deref(),
            },
            given,
        )
    };
    Ok((correct, diagnosis))
}

/// Answer response: practice, or practice + the question's `topic` (mistakes sessions).
#[derive(Serialize)]
#[serde(untagged)]
pub enum AnswerResp {
    Practice(AnswerOut),
    Mistakes {
        #[serde(flatten)]
        base: AnswerOut,
        topic: AnswerTopicOut,
    },
}

/// The question (with its skill: the question's own in mistakes sessions, else the session's).
const ANSWER_QUESTION_SQL: &str =
    "SELECT sk.key AS skill_key, q.prompt, q.expression, q.kind, q.choices, q.answer,
            q.explanation, q.user_answer, q.input, q.lowest_terms, q.figure, q.tolerance
     FROM session_questions q
     JOIN practice_sessions ps ON ps.id = q.session_id
     JOIN skills sk ON sk.id = COALESCE(q.skill_id, ps.skill_id)
     WHERE q.id = $1 AND q.session_id = $2";

const COUNTS_SQL: &str =
    "SELECT COUNT(*) FILTER (WHERE user_answer IS NOT NULL), COUNT(*) FILTER (WHERE correct)
     FROM session_questions WHERE session_id = $1";

/// `(finished, kind)` of a session of the caller.
const SESSION_STATE_SQL: &str =
    "SELECT finished_at IS NOT NULL, kind FROM practice_sessions WHERE id = $1 AND user_id = $2";

fn check_open(state: Option<(bool, String)>) -> AppResult<String> {
    match state {
        None => Err(AppError::not_found("session not found")),
        Some((true, _)) => Err(AppError::validation("this session is already finished")),
        Some((false, kind)) => Ok(kind),
    }
}

fn parse_question_id(raw: &str) -> AppResult<Uuid> {
    Uuid::parse_str(raw.trim()).map_err(|_| AppError::not_found("question not found"))
}

fn already_answered() -> AppError {
    AppError::validation("this question has already been answered")
}

pub async fn answer(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(session_id): Path<String>,
    ApiJson(req): ApiJson<AnswerReq>,
) -> AppResult<Json<AnswerResp>> {
    let session_id = parse_uuid(&session_id, "session")?;
    let given = given_answer(&req.answer)?;

    let state: Option<(bool, String)> = sqlx::query_as(SESSION_STATE_SQL)
        .bind(session_id)
        .bind(user.id)
        .fetch_optional(&st.pool)
        .await?;
    if check_open(state)? == KIND_MISTAKES {
        return answer_mistakes(
            &st,
            user.id,
            session_id,
            &req.question_id,
            req.question_index,
            &given,
        )
        .await;
    }

    let question_id = parse_question_id(&req.question_id)?;
    let q: QuestionRow = sqlx::query_as(ANSWER_QUESTION_SQL)
        .bind(question_id)
        .bind(session_id)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::not_found("question not found"))?;
    check_question_index(
        &st.pool,
        SESSION_INDEX_SQL,
        req.question_index,
        question_id,
        session_id,
        None,
    )
    .await?;

    if q.user_answer.is_some() {
        return Err(already_answered());
    }
    let (correct, diagnosis) = check_stored(&q, &given)?;
    // Guard against concurrent double answers.
    let updated = sqlx::query(
        "UPDATE session_questions SET user_answer = $1, correct = $2, answered_at = now()
         WHERE id = $3 AND session_id = $4 AND user_answer IS NULL",
    )
    .bind(&given)
    .bind(correct)
    .bind(question_id)
    .bind(session_id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if updated == 0 {
        return Err(already_answered());
    }

    let (answered, correct_count): (i64, i64) = sqlx::query_as(COUNTS_SQL)
        .bind(session_id)
        .fetch_one(&st.pool)
        .await?;

    Ok(Json(AnswerResp::Practice(AnswerOut {
        correct,
        correct_answer: Some(q.answer),
        explanation: q.explanation.map(|e| e.0),
        diagnosis,
        answered,
        correct_count,
    })))
}

/// An answer in a mistakes session: one transaction with the user row locked (serializes the
/// fixed-topic bookkeeping; a deleted account → 401), then the topic's new status.
async fn answer_mistakes(
    st: &AppState,
    user_id: i64,
    session_id: Uuid,
    raw_question_id: &str,
    question_index: Option<i32>,
    given: &str,
) -> AppResult<Json<AnswerResp>> {
    let cur = load_curriculum(&st.pool).await?;
    let mut tx = st.pool.begin().await?;
    lock_caller(&mut tx, user_id).await?;
    // Re-check under the lock (a concurrent finish).
    let state: Option<(bool, String)> = sqlx::query_as(SESSION_STATE_SQL)
        .bind(session_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
    check_open(state)?;
    let question_id = parse_question_id(raw_question_id)?;
    let q: QuestionRow = sqlx::query_as(ANSWER_QUESTION_SQL)
        .bind(question_id)
        .bind(session_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("question not found"))?;
    check_question_index(
        &mut *tx,
        SESSION_INDEX_SQL,
        question_index,
        question_id,
        session_id,
        None,
    )
    .await?;
    if q.user_answer.is_some() {
        return Err(already_answered());
    }
    let (skill_id, topic_code): (Option<i32>, Option<String>) =
        sqlx::query_as("SELECT skill_id, topic_code FROM session_questions WHERE id = $1")
            .bind(question_id)
            .fetch_one(&mut *tx)
            .await?;
    let (correct, diagnosis) = check_stored(&q, given)?;
    let updated = sqlx::query(mk::ANSWER_SQL)
        .bind(given)
        .bind(correct)
        .bind(question_id)
        .bind(session_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if updated == 0 {
        return Err(already_answered());
    }
    let key = TopicKey {
        skill_id: skill_id.unwrap_or_default(),
        code: topic_code,
    };
    let topic = mroutes::after_answer(&mut tx, &cur, user_id, session_id, key, Utc::now()).await?;
    let (answered, correct_count): (i64, i64) = sqlx::query_as(COUNTS_SQL)
        .bind(session_id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(AnswerResp::Mistakes {
        base: AnswerOut {
            correct,
            correct_answer: Some(q.answer),
            explanation: q.explanation.map(|e| e.0),
            diagnosis,
            answered,
            correct_count,
        },
        topic,
    }))
}

/// The stored fields of a question that the diagnosis needs.
struct StoredQ<'a> {
    prompt: &'a L10n,
    expression: &'a str,
    kind: &'a str,
    input: Option<&'a str>,
    lowest_terms: bool,
    answer: &'a str,
    choices: Option<&'a [String]>,
    figure: Option<&'a Figure>,
    tolerance: Option<&'a str>,
}

/// Diagnosis of a wrong answer to a stored question (same heuristics for answer and review).
fn diagnose_stored(skill_key: &str, q: &StoredQ, given: &str) -> Option<Diagnosis> {
    diagnosis::diagnose(
        &QuestionView {
            skill_key,
            expression: q.expression,
            prompt_en: &q.prompt.en,
            answer: q.answer,
            input: question_input(q.kind, q.input),
            lowest_terms: q.lowest_terms,
            choices: q.choices,
            figure: q.figure,
            tolerance: q.tolerance,
        },
        given,
    )
}

// ------------------------------------------------------------------ review

/// Owner check is in the query: someone else's session is "not found".
pub(crate) const REVIEW_SESSION_SQL: &str =
    "SELECT ps.skill_id, ps.total, ps.finished_at IS NOT NULL, sk.key, ps.kind
     FROM practice_sessions ps JOIN skills sk ON sk.id = ps.skill_id
     WHERE ps.id = $1 AND ps.user_id = $2";

/// Each question with its skill key (its own skill in mistakes sessions) and topic.
const REVIEW_QUESTIONS_SQL: &str =
    "SELECT q.id, q.idx, q.kind, q.input, q.prompt, q.expression, q.choices, q.answer,
            q.explanation, q.user_answer, q.correct, q.lowest_terms, q.figure, q.tolerance,
            sk.key AS skill_key, q.skill_id AS topic_skill_id, q.topic_code
     FROM session_questions q
     JOIN practice_sessions ps ON ps.id = q.session_id
     JOIN skills sk ON sk.id = COALESCE(q.skill_id, ps.skill_id)
     WHERE q.session_id = $1 ORDER BY q.idx";

#[derive(sqlx::FromRow)]
struct SessionReviewRow {
    #[sqlx(flatten)]
    q: ReviewRow,
    skill_key: String,
    topic_skill_id: Option<i32>,
    topic_code: Option<String>,
}

#[derive(Serialize)]
pub struct SessionReviewQuestionOut {
    #[serde(flatten)]
    q: ReviewQuestionOut,
    /// Mistakes sessions only (since cycle 16).
    #[serde(skip_serializing_if = "Option::is_none")]
    topic: Option<QuestionTopicOut>,
}

fn session_review_question(finished: bool, r: SessionReviewRow) -> SessionReviewQuestionOut {
    let topic = r
        .topic_skill_id
        .map(|skill_id| QuestionTopicOut::new(skill_id, r.topic_code));
    SessionReviewQuestionOut {
        q: review_question(&r.skill_key, finished, r.q),
        topic,
    }
}

#[derive(sqlx::FromRow)]
pub(crate) struct ReviewRow {
    pub(crate) id: Uuid,
    pub(crate) idx: i32,
    pub(crate) kind: String,
    pub(crate) input: Option<String>,
    pub(crate) prompt: SqlJson<L10n>,
    pub(crate) expression: String,
    pub(crate) choices: Option<SqlJson<Vec<String>>>,
    pub(crate) answer: String,
    pub(crate) explanation: Option<SqlJson<L10n>>,
    pub(crate) user_answer: Option<String>,
    pub(crate) correct: Option<bool>,
    pub(crate) lowest_terms: bool,
    pub(crate) figure: Option<SqlJson<Value>>,
    pub(crate) tolerance: Option<String>,
}

#[derive(Serialize)]
pub struct ReviewQuestionOut {
    pub(crate) id: Uuid,
    pub(crate) index: i32,
    pub(crate) kind: String,
    pub(crate) input: &'static str,
    pub(crate) prompt: L10n,
    pub(crate) expression: String,
    pub(crate) choices: Option<Vec<String>>,
    pub(crate) figure: Option<Figure>,
    /// `match` / `order` / `number_line` (cycle 21), only for that kind.
    #[serde(flatten)]
    pub(crate) interactive: InteractiveOut,
    pub(crate) your_answer: Option<String>,
    pub(crate) correct_answer: Option<String>,
    pub(crate) correct: Option<bool>,
    /// Decimals follow the language (cycle 15).
    #[serde(serialize_with = "crate::l10n::ser_locale_decimals_opt")]
    pub(crate) explanation: Option<L10n>,
    pub(crate) diagnosis: Option<Diagnosis>,
}

#[derive(Serialize)]
pub struct ReviewOut {
    session_id: Uuid,
    /// `practice` | `mistakes` (since cycle 16).
    kind: String,
    skill_id: i32,
    finished: bool,
    total: i32,
    answered: i64,
    correct_count: i64,
    questions: Vec<SessionReviewQuestionOut>,
}

/// One reviewed question. While the session is running, unanswered questions keep their
/// answer and explanation hidden.
pub(crate) fn review_question(skill_key: &str, finished: bool, r: ReviewRow) -> ReviewQuestionOut {
    let input = question_input(&r.kind, r.input.as_deref());
    let answered = r.user_answer.is_some();
    let correct = if answered {
        Some(r.correct.unwrap_or(false))
    } else {
        None
    };
    let figure = stored_figure(r.figure);
    let diagnosis = match (&r.user_answer, correct) {
        (Some(given), Some(false)) => diagnose_stored(
            skill_key,
            &StoredQ {
                prompt: &r.prompt.0,
                expression: &r.expression,
                kind: &r.kind,
                input: r.input.as_deref(),
                lowest_terms: r.lowest_terms,
                answer: &r.answer,
                choices: r.choices.as_ref().map(|c| c.0.as_slice()),
                figure: figure.as_ref(),
                tolerance: r.tolerance.as_deref(),
            },
            given,
        ),
        _ => None,
    };
    let show = finished || answered;
    let (choices, interactive) =
        interactive::payload(&r.kind, input.as_str(), r.choices.map(|c| c.0));
    ReviewQuestionOut {
        id: r.id,
        index: r.idx,
        kind: r.kind,
        input: input.as_str(),
        prompt: r.prompt.0,
        expression: r.expression,
        choices,
        figure,
        interactive,
        your_answer: r.user_answer,
        correct_answer: show.then_some(r.answer),
        correct,
        explanation: if show {
            r.explanation.map(|e| e.0)
        } else {
            None
        },
        diagnosis,
    }
}

pub async fn review(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(session_id): Path<String>,
) -> AppResult<Json<ReviewOut>> {
    let session_id = parse_uuid(&session_id, "session")?;
    let (skill_id, total, finished, _skill_key, kind): (i32, i32, bool, String, String) =
        sqlx::query_as(REVIEW_SESSION_SQL)
            .bind(session_id)
            .bind(user.id)
            .fetch_optional(&st.pool)
            .await?
            .ok_or_else(|| AppError::not_found("session not found"))?;
    let rows: Vec<SessionReviewRow> = sqlx::query_as(REVIEW_QUESTIONS_SQL)
        .bind(session_id)
        .fetch_all(&st.pool)
        .await?;
    let answered = rows.iter().filter(|r| r.q.user_answer.is_some()).count() as i64;
    let correct_count = rows.iter().filter(|r| r.q.correct == Some(true)).count() as i64;
    let questions = rows
        .into_iter()
        .map(|r| session_review_question(finished, r))
        .collect();
    Ok(Json(ReviewOut {
        session_id,
        kind,
        skill_id,
        finished,
        total,
        answered,
        correct_count,
        questions,
    }))
}

// ------------------------------------------------------------------ finish

#[derive(Serialize)]
pub struct FinishOut {
    /// `practice` | `mistakes` (since cycle 16).
    kind: &'static str,
    correct_count: i64,
    total: i64,
    stars: i16,
    xp_gained: i64,
    total_xp: i64,
    level: i64,
    level_up: bool,
    streak_days: i32,
    unlocked_skill_ids: Vec<i32>,
    new_badges: Vec<BadgeOut>,
    duration_ms: i64,
    new_record: bool,
    /// Mistakes sessions only: topics fixed by this session's answers (since cycle 16).
    #[serde(skip_serializing_if = "Option::is_none")]
    topics_fixed: Option<Vec<FixedTopicOut>>,
    /// Since cycle 36 (see "Weekly goals & streak shields").
    weekly_progress: weekly::ProgressOut,
    weekly_goal_reached_now: bool,
    shield_earned: bool,
    weekly_bonus_xp: i64,
    streak_shields: i32,
    shields_spent: i32,
    /// Lockable avatar parts unlocked and announced by this finish (cycle 40), usually `[]`.
    new_cosmetics: Vec<String>,
    /// Offline sessions only (cycle 41): the UTC day the session was credited to.
    #[serde(skip_serializing_if = "Option::is_none")]
    credited_on: Option<NaiveDate>,
}

impl FinishOut {
    pub(crate) fn correct_count(&self) -> i64 {
        self.correct_count
    }
}

/// Streak (with shields) and weekly goal bookkeeping of a finish, after the session's own XP.
struct FinishBook {
    streak: game::ShieldedStreak,
    week: weekly::WeekOutcome,
    total_xp: i64,
}

/// Writes the user's XP/streak/shields, the session's XP event, then the weekly goal (which may
/// add the bonus XP and a shield). Runs in the finish transaction with the user row locked.
/// `credit_at` (offline sessions, cycle 41): credit the streak day, the XP event and the week
/// as of that time instead of now.
#[allow(clippy::too_many_arguments)]
async fn book_finish(
    tx: &mut sqlx::PgConnection,
    user_id: i64,
    session_id: Uuid,
    facts: UserFacts,
    counts: bool,
    xp_gained: i64,
    stars_risen: i32,
    credit_at: Option<DateTime<Utc>>,
) -> AppResult<FinishBook> {
    let today = weekly::today();
    let day = credit_at.map_or(today, |t| t.date_naive().min(today));
    let streak = match credit_at {
        None => game::shielded_streak_after_finish(
            counts,
            facts.last_active,
            facts.streak,
            facts.shields,
            today,
        ),
        Some(_) => game::streak_after_credit(
            counts,
            facts.last_active,
            facts.streak,
            facts.shields,
            day,
            today,
        ),
    };
    let total_xp = facts.xp + xp_gained;
    sqlx::query(UPDATE_USER_SQL)
        .bind(total_xp)
        .bind(streak.stored)
        .bind(streak.last_active)
        .bind(streak.shields)
        .bind(streak.saved)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(XP_EVENT_SQL)
        .bind(user_id)
        .bind(xp_gained)
        .bind(session_id)
        .bind(credit_at)
        .execute(&mut *tx)
        .await?;
    let week = weekly::record_finish(tx, user_id, day, counts, stars_risen, streak.shields).await?;
    Ok(FinishBook {
        streak,
        total_xp: total_xp + week.bonus_xp,
        week,
    })
}

/// Marks the session finished and returns its duration (server clock, ms, >= 0).
const FINISH_SESSION_SQL: &str = "UPDATE practice_sessions
     SET finished_at = now(), correct_count = $1, stars = $2, xp_gained = $3
     WHERE id = $4
     RETURNING GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)";

/// Cycle 41: the same for an offline session, finished at its credited time (`$5`).
const CREDIT_SESSION_SQL: &str = "UPDATE practice_sessions
     SET finished_at = $5, correct_count = $1, stars = $2, xp_gained = $3
     WHERE id = $4 AND offline
     RETURNING GREATEST(0, (EXTRACT(EPOCH FROM (finished_at - created_at)) * 1000)::BIGINT)";

/// Skills newly unlocked by a finish (curriculum order), never the session's own skill.
fn newly_unlocked(
    order: impl Iterator<Item = i32>,
    before: &std::collections::HashSet<i32>,
    after: &std::collections::HashSet<i32>,
    own_skill: i32,
) -> Vec<i32> {
    order
        .filter(|id| *id != own_skill && after.contains(id) && !before.contains(id))
        .collect()
}

/// XP history row for a finished session (unique per session: never double counted).
const XP_EVENT_SQL: &str = "INSERT INTO xp_events (user_id, amount, created_at, session_id)
     VALUES ($1, $2, COALESCE($4, now()), $3)
     ON CONFLICT (session_id) DO NOTHING";

pub async fn finish(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(session_id): Path<String>,
) -> AppResult<Json<FinishOut>> {
    let session_id = parse_uuid(&session_id, "session")?;
    let cur = load_curriculum(&st.pool).await?;

    let mut tx = st.pool.begin().await?;
    // Lock the user row: serializes concurrent finishes for XP/streak bookkeeping (a deleted
    // account → 401).
    lock_caller(&mut tx, user.id).await?;
    let facts: UserFacts = caller_row(
        sqlx::query_as(USER_FACTS_SQL)
            .bind(user.id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    let xp_before = facts.xp;

    let session: Option<(i32, i32, Option<chrono::DateTime<Utc>>, String)> =
        sqlx::query_as(FINISH_LOCK_SESSION_SQL)
            .bind(session_id)
            .bind(user.id)
            .fetch_optional(&mut *tx)
            .await?;
    let (skill_id, total, kind) = match session {
        None => return Err(AppError::not_found("session not found")),
        Some((_, _, Some(_), _)) => {
            return Err(AppError::validation("this session is already finished"))
        }
        Some((skill_id, total, None, kind)) => (skill_id, total as i64, kind),
    };

    let (answered, correct_count): (i64, i64) = sqlx::query_as(COUNTS_SQL)
        .bind(session_id)
        .fetch_one(&mut *tx)
        .await?;

    if kind == KIND_MISTAKES {
        // "Fix my mistakes": 2 XP per correct, no stars/best time/progress/unlocks; counts for
        // the practice streak unless empty.
        let (xp_gained, counts) = mk::reward(answered, correct_count);
        let duration_ms: i64 = sqlx::query_scalar(mk::FINISH_SQL)
            .bind(correct_count as i32)
            .bind(xp_gained as i32)
            .bind(session_id)
            .fetch_one(&mut *tx)
            .await?;
        // No stars: a mistakes session counts one session for the weekly goal, never stars.
        let book = book_finish(
            &mut tx, user.id, session_id, facts, counts, xp_gained, 0, None,
        )
        .await?;
        let total_xp = book.total_xp;
        let new_badges = award_badges(&mut tx, user.id).await?;
        let new_cosmetics = crate::avatar::record_unlocks(&mut tx, user.id).await?;
        let topics_fixed = mroutes::session_fixes(&mut tx, &cur, user.id, session_id).await?;
        tx.commit().await?;
        let level = game::level_for_xp(total_xp);
        return Ok(Json(FinishOut {
            kind: KIND_MISTAKES,
            correct_count,
            total,
            stars: 0,
            xp_gained,
            total_xp,
            level,
            level_up: level > game::level_for_xp(xp_before),
            streak_days: book.streak.streak,
            unlocked_skill_ids: Vec::new(),
            new_badges,
            duration_ms,
            new_record: false,
            topics_fixed: Some(topics_fixed),
            weekly_progress: book.week.progress,
            weekly_goal_reached_now: book.week.reached_now,
            shield_earned: book.week.shield_earned,
            weekly_bonus_xp: book.week.bonus_xp,
            streak_shields: book.week.shields,
            shields_spent: book.streak.spent,
            new_cosmetics,
            credited_on: None,
        }));
    }

    let out = finish_practice(
        &mut tx,
        &cur,
        user.id,
        facts,
        PracticeFinish {
            session_id,
            skill_id,
            total,
            answered,
            correct_count,
            credit_at: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Json(out))
}

/// A practice session to finish (in [`finish_practice`]).
pub(crate) struct PracticeFinish {
    pub(crate) session_id: Uuid,
    pub(crate) skill_id: i32,
    pub(crate) total: i64,
    pub(crate) answered: i64,
    pub(crate) correct_count: i64,
    /// Offline sessions (cycle 41): the credited finish time; `None` = now (online).
    pub(crate) credit_at: Option<DateTime<Utc>>,
}

/// The practice finish: stars, best score/time, unlocks, XP, streak, weekly goal, badges and
/// cosmetics. Runs in the caller's transaction, with the user row and the session locked. Online
/// finishes and credited offline sessions (cycle 41) both go through here.
pub(crate) async fn finish_practice(
    tx: &mut sqlx::PgConnection,
    cur: &crate::progress::Curriculum,
    user_id: i64,
    facts: UserFacts,
    f: PracticeFinish,
) -> AppResult<FinishOut> {
    let PracticeFinish {
        session_id,
        skill_id,
        total,
        answered,
        correct_count,
        credit_at,
    } = f;
    let xp_before = facts.xp;
    let progress_before = load_progress(&mut *tx, user_id).await?;
    let prior_stars = progress_before.get(&skill_id).map(|p| p.stars).unwrap_or(0);
    let outcome = game::finish_outcome(answered, correct_count, total, prior_stars);
    let (stars, xp_gained) = (outcome.stars, outcome.xp);

    let q = sqlx::query_scalar(if credit_at.is_some() {
        CREDIT_SESSION_SQL
    } else {
        FINISH_SESSION_SQL
    })
    .bind(correct_count as i32)
    .bind(stars)
    .bind(xp_gained as i32)
    .bind(session_id);
    let q = match credit_at {
        Some(at) => q.bind(at),
        None => q,
    };
    let duration_ms: i64 = q.fetch_one(&mut *tx).await?;
    let prior_best = progress_before.get(&skill_id).and_then(|p| p.best_time_ms);
    // Offline sessions never set a best time (their duration comes from the device clock).
    let (best_time, new_record) = if credit_at.is_some() {
        (prior_best, false)
    } else {
        game::best_time_after(prior_best, duration_ms, stars)
    };

    let mut unlocked_skill_ids: Vec<i32> = Vec::new();
    if outcome.counts {
        let unlocked_before = cur.unlocked(&progress_before);
        sqlx::query(
            "INSERT INTO skill_progress (user_id, skill_id, stars, best_score, best_time_ms)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (user_id, skill_id) DO UPDATE
               SET stars = GREATEST(skill_progress.stars, EXCLUDED.stars),
                   best_score = GREATEST(skill_progress.best_score, EXCLUDED.best_score),
                   best_time_ms = CASE
                     WHEN EXCLUDED.best_time_ms IS NULL THEN skill_progress.best_time_ms
                     WHEN skill_progress.best_time_ms IS NULL THEN EXCLUDED.best_time_ms
                     ELSE LEAST(skill_progress.best_time_ms, EXCLUDED.best_time_ms) END,
                   updated_at = now()",
        )
        .bind(user_id)
        .bind(skill_id)
        .bind(stars)
        .bind(outcome.score)
        .bind(best_time)
        .execute(&mut *tx)
        .await?;

        let progress_after = load_progress(&mut *tx, user_id).await?;
        let unlocked_after = cur.unlocked(&progress_after);
        unlocked_skill_ids = newly_unlocked(
            cur.skills.iter().map(|s| s.id),
            &unlocked_before,
            &unlocked_after,
            skill_id,
        );
    }

    // Weekly stars: only the rise of the skill's best stars (replays add nothing).
    let stars_risen = if outcome.counts {
        weekly::star_rise(prior_stars, stars)
    } else {
        0
    };
    let book = book_finish(
        &mut *tx,
        user_id,
        session_id,
        facts,
        outcome.counts,
        xp_gained,
        stars_risen,
        credit_at,
    )
    .await?;
    let total_xp = book.total_xp;
    // Badges are awarded in the same transaction (the user row is locked above).
    let new_badges = award_badges(&mut *tx, user_id).await?;
    // Cycle 40: parts unlocked by those badges (or earlier ones not announced yet), once each.
    let new_cosmetics = crate::avatar::record_unlocks(&mut *tx, user_id).await?;

    let level_before = game::level_for_xp(xp_before);
    let level = game::level_for_xp(total_xp);
    Ok(FinishOut {
        kind: KIND_PRACTICE,
        correct_count,
        total,
        stars,
        xp_gained,
        total_xp,
        level,
        level_up: level > level_before,
        streak_days: book.streak.streak,
        unlocked_skill_ids,
        new_badges,
        duration_ms,
        new_record,
        topics_fixed: None,
        weekly_progress: book.week.progress,
        weekly_goal_reached_now: book.week.reached_now,
        shield_earned: book.week.shield_earned,
        weekly_bonus_xp: book.week.bonus_xp,
        streak_shields: book.week.shields,
        shields_spent: book.streak.spent,
        new_cosmetics,
        credited_on: credit_at.map(|t| t.date_naive().min(weekly::today())),
    })
}

/// The caller's XP, streak and shields (read after [`lock_caller`]).
pub(crate) const USER_FACTS_SQL: &str =
    "SELECT xp, streak_days AS streak, last_active_date AS last_active,
            streak_shields AS shields
     FROM users WHERE id = $1";

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub(crate) struct UserFacts {
    pub(crate) xp: i64,
    pub(crate) streak: i32,
    pub(crate) last_active: Option<NaiveDate>,
    pub(crate) shields: i32,
}

/// XP, streak and shields after a finish; the shield notice is only (over)written when shields
/// were spent ($5 = the streak they saved).
const UPDATE_USER_SQL: &str = "UPDATE users
     SET xp = $1, streak_days = $2, last_active_date = $3, streak_shields = $4,
         shield_used_notice = COALESCE($5, shield_used_notice)
     WHERE id = $6";

/// The session to finish, locked.
const FINISH_LOCK_SESSION_SQL: &str = "SELECT skill_id, total, finished_at, kind
     FROM practice_sessions WHERE id = $1 AND user_id = $2 FOR UPDATE";

/// Badges earned by this finish (same transaction, user row locked).
async fn award_badges(conn: &mut sqlx::PgConnection, user_id: i64) -> AppResult<Vec<BadgeOut>> {
    Ok(badges::award(conn, user_id)
        .await?
        .into_iter()
        .map(|(def, at)| BadgeOut::new(def, Some(at), &Facts::default()))
        .collect())
}

#[cfg(test)]
mod tests {
    /// Cycle 31: an answer for another question than the one named is a 409 `question_mismatch`
    /// carrying the current index; no index = no check (backward compatible).
    #[test]
    fn question_index_mismatch_rule_and_body() {
        use axum::response::IntoResponse;
        assert!(index_mismatch(None, 3, Some(3)).is_none());
        assert!(index_mismatch(Some(3), 3, Some(3)).is_none());
        let e = index_mismatch(Some(2), 3, Some(3)).unwrap();
        assert_eq!(e.code(), "question_mismatch");
        assert_eq!(e.status(), axum::http::StatusCode::CONFLICT);
        let r = e.into_response();
        assert_eq!(r.status(), axum::http::StatusCode::CONFLICT);
        let none = index_mismatch(Some(0), 3, None).unwrap();
        assert!(matches!(
            none,
            AppError::QuestionMismatch {
                current_index: None
            }
        ));
        // The body field is optional for old clients and parsed as an integer.
        let r: AnswerReq = serde_json::from_str(r#"{"question_id":"x","answer":"1"}"#).unwrap();
        assert_eq!(r.question_index, None);
        let r: AnswerReq =
            serde_json::from_str(r#"{"question_id":"x","answer":"1","question_index":4}"#).unwrap();
        assert_eq!(r.question_index, Some(4));
        let r: AnswerReq =
            serde_json::from_str(r#"{"question_id":"x","answer":"1","question_index":null}"#)
                .unwrap();
        assert_eq!(r.question_index, None);
        assert!(serde_json::from_str::<AnswerReq>(
            r#"{"question_id":"x","answer":"1","question_index":"a"}"#
        )
        .is_err());
        for sql in [
            SESSION_INDEX_SQL,
            EXAM_INDEX_SQL,
            DAILY_INDEX_SQL,
            DUEL_INDEX_SQL,
        ] {
            assert!(sql.contains("MIN(o.idx)") && sql.contains("$2"), "{sql}");
        }
        assert!(DUEL_INDEX_SQL.contains("a.user_id = $3"));
    }

    use super::*;

    #[test]
    fn xp_event_is_written_once_per_session() {
        let sql = XP_EVENT_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.starts_with("INSERT INTO xp_events"));
        assert!(sql.contains("ON CONFLICT (session_id) DO NOTHING"));
    }

    #[test]
    fn new_badges_have_date_and_no_progress() {
        let def = badges::find("first_session").unwrap();
        let at = Utc::now();
        let b = serde_json::to_value(BadgeOut::new(def, Some(at), &Facts::default())).unwrap();
        assert!(b["earned_at"].is_string());
        assert!(b["progress"].is_null());
        assert_eq!(b["key"], "first_session");
    }

    #[test]
    fn finish_measures_duration_on_server_clock() {
        let sql = FINISH_SESSION_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.contains("finished_at = now()"));
        assert!(sql.contains("RETURNING GREATEST(0,"));
        assert!(sql.contains("finished_at - created_at"));
    }

    #[test]
    fn newly_unlocked_excludes_own_skill_and_keeps_order() {
        use std::collections::HashSet;
        let before = HashSet::from([1, 2]);
        let after = HashSet::from([1, 2, 3, 4, 7]);
        assert_eq!(
            newly_unlocked([1, 2, 3, 4, 5, 7].into_iter(), &before, &after, 4),
            vec![3, 7]
        );
        // A 1-star session changes nothing under the 2-star rule.
        assert!(newly_unlocked([1, 2, 3].into_iter(), &before, &before, 2).is_empty());
    }

    #[test]
    fn finish_out_has_duration_and_record() {
        let out = FinishOut {
            kind: KIND_PRACTICE,
            correct_count: 8,
            total: 10,
            stars: 2,
            xp_gained: 80,
            total_xp: 200,
            level: 2,
            level_up: false,
            streak_days: 1,
            unlocked_skill_ids: vec![5],
            new_badges: vec![],
            duration_ms: 83_500,
            new_record: true,
            topics_fixed: None,
            weekly_progress: weekly::ProgressOut {
                week_start: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
                value: 3,
                reached: true,
            },
            weekly_goal_reached_now: true,
            shield_earned: true,
            weekly_bonus_xp: 30,
            streak_shields: 1,
            shields_spent: 0,
            new_cosmetics: vec!["crown".into()],
            credited_on: None,
        };
        let v = serde_json::to_value(out).unwrap();
        // Cycle 36: the weekly goal and shield fields.
        assert_eq!(
            v["weekly_progress"],
            serde_json::json!({"week_start": "2026-12-14", "value": 3, "reached": true})
        );
        assert_eq!(v["weekly_goal_reached_now"], true);
        assert_eq!(v["shield_earned"], true);
        assert_eq!(v["weekly_bonus_xp"], 30);
        assert_eq!(v["streak_shields"], 1);
        assert_eq!(v["shields_spent"], 0);
        assert_eq!(v["new_cosmetics"], serde_json::json!(["crown"]));
        assert_eq!(v["kind"], "practice");
        assert!(v.get("topics_fixed").is_none());
        assert_eq!(v["duration_ms"], 83_500);
        assert_eq!(v["new_record"], true);
        assert_eq!(v["unlocked_skill_ids"], serde_json::json!([5]));
    }

    /// Cycle 16: the finish locks the caller's row (via `lock_caller`, a deleted account is
    /// 401) and the session row; mistakes finishes report the topics fixed.
    #[test]
    fn finish_locks_and_reports_the_kind() {
        let f = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(f(FINISH_LOCK_SESSION_SQL).ends_with("WHERE id = $1 AND user_id = $2 FOR UPDATE"));
        assert!(f(FINISH_LOCK_SESSION_SQL).contains("kind"));
        assert!(!USER_FACTS_SQL.contains("FOR UPDATE"));
        let out = FinishOut {
            kind: KIND_MISTAKES,
            correct_count: 7,
            total: 10,
            stars: 0,
            xp_gained: 14,
            total_xp: 214,
            level: 2,
            level_up: false,
            streak_days: 2,
            unlocked_skill_ids: vec![],
            new_badges: vec![],
            duration_ms: 1000,
            new_record: false,
            topics_fixed: Some(vec![]),
            weekly_progress: weekly::ProgressOut {
                week_start: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
                value: 3,
                reached: true,
            },
            weekly_goal_reached_now: true,
            shield_earned: true,
            weekly_bonus_xp: 30,
            streak_shields: 1,
            shields_spent: 0,
            new_cosmetics: vec!["crown".into()],
            credited_on: None,
        };
        let v = serde_json::to_value(out).unwrap();
        assert_eq!(v["kind"], "mistakes");
        assert_eq!(v["topics_fixed"], serde_json::json!([]));
        assert_eq!(v["stars"], 0);
        assert_eq!(v["new_record"], false);
    }

    #[test]
    fn mistakes_answers_carry_their_topic() {
        let base = || AnswerOut {
            correct: true,
            correct_answer: Some("85".into()),
            explanation: None,
            diagnosis: None,
            answered: 1,
            correct_count: 1,
        };
        let v = serde_json::to_value(AnswerResp::Practice(base())).unwrap();
        assert!(v.get("topic").is_none());
        assert_eq!(v.as_object().unwrap().len(), 6);
        let v = serde_json::to_value(AnswerResp::Mistakes {
            base: base(),
            topic: AnswerTopicOut {
                skill_id: 12,
                code: Some("forgot_carry".into()),
                fixed_progress: 1,
                fixed_target: 2,
                fixed: false,
                just_fixed: false,
            },
        })
        .unwrap();
        assert_eq!(v["correct"], true);
        assert_eq!(v["topic"]["code"], "forgot_carry");
        assert_eq!(v["topic"]["fixed_progress"], 1);
        assert_eq!(v.as_object().unwrap().len(), 7);
        // A finished session refuses answers; another user's is not found.
        assert!(check_open(None).is_err());
        assert_eq!(
            check_open(Some((true, KIND_MISTAKES.into())))
                .unwrap_err()
                .status()
                .as_u16(),
            400
        );
        assert_eq!(
            check_open(Some((false, KIND_MISTAKES.into()))).unwrap(),
            "mistakes"
        );
        // The question's own skill is used in mistakes sessions.
        assert!(ANSWER_QUESTION_SQL.contains("sk.id = COALESCE(q.skill_id, ps.skill_id)"));
        assert!(REVIEW_QUESTIONS_SQL.contains("sk.id = COALESCE(q.skill_id, ps.skill_id)"));
    }

    #[test]
    fn review_questions_of_mistakes_sessions_have_a_topic() {
        let r = SessionReviewRow {
            q: row(Some("75"), Some(false)),
            skill_key: "add_within_100".into(),
            topic_skill_id: Some(12),
            topic_code: Some("forgot_carry".into()),
        };
        let v = serde_json::to_value(session_review_question(true, r)).unwrap();
        assert_eq!(
            v["topic"],
            serde_json::json!({"skill_id": 12, "code": "forgot_carry"})
        );
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
        let r = SessionReviewRow {
            q: row(Some("75"), Some(false)),
            skill_key: "add_within_100".into(),
            topic_skill_id: None,
            topic_code: None,
        };
        let v = serde_json::to_value(session_review_question(true, r)).unwrap();
        assert!(v.get("topic").is_none());
        assert_eq!(v.as_object().unwrap().len(), 13);
    }

    #[test]
    fn stored_input_with_legacy_fallback() {
        assert_eq!(question_input("numeric", Some("ratio")), Input::Ratio);
        assert_eq!(question_input("numeric", Some("fraction")), Input::Fraction);
        assert_eq!(question_input("choice", Some("choice")), Input::Choice);
        assert_eq!(question_input("numeric", None), Input::Integer);
        assert_eq!(question_input("choice", None), Input::Choice);
        assert_eq!(question_input("numeric", Some("bogus")), Input::Integer);
    }

    fn row(user_answer: Option<&str>, correct: Option<bool>) -> ReviewRow {
        ReviewRow {
            id: Uuid::nil(),
            idx: 0,
            kind: "numeric".into(),
            input: Some("integer".into()),
            prompt: SqlJson(L10n::new("Solve", "Resuelve", "Ebatzi", "Resol", "Resolve")),
            expression: "47 + 38 = ?".into(),
            choices: None,
            answer: "85".into(),
            explanation: Some(SqlJson(L10n::same("47 + 38 = 85"))),
            user_answer: user_answer.map(str::to_string),
            correct,
            lowest_terms: false,
            figure: None,
            tolerance: None,
        }
    }

    #[test]
    fn review_is_owner_only_and_ordered() {
        let sql = REVIEW_SESSION_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            sql.ends_with("WHERE ps.id = $1 AND ps.user_id = $2"),
            "{sql}"
        );
        assert!(REVIEW_QUESTIONS_SQL.contains("WHERE q.session_id = $1 ORDER BY q.idx"));
        assert!(parse_uuid("not-a-uuid", "session").is_err());
    }

    /// Cycle 15: decimals in explanations and diagnosis messages follow the language; the
    /// expression and the answers keep the practice notation.
    #[test]
    fn explanation_and_diagnosis_use_the_locale_decimal_comma() {
        let mut r = row(Some("50.3"), Some(false));
        r.expression = "r = 4, π ≈ 3.14".into();
        r.answer = "50.2".into();
        r.input = Some("decimal".into());
        r.explanation = Some(SqlJson(L10n::same("A = 3.14 × 4^2 = 50.24 ≈ 50.2")));
        let v =
            serde_json::to_value(review_question("area_circle_circumference", false, r)).unwrap();
        assert_eq!(v["explanation"]["en"], "A = 3.14 × 4^2 = 50.24 ≈ 50.2");
        for k in ["es", "eu", "ca", "gl"] {
            assert_eq!(v["explanation"][k], "A = 3,14 × 4^2 = 50,24 ≈ 50,2", "{k}");
        }
        assert_eq!(v["expression"], "r = 4, π ≈ 3.14");
        assert_eq!(v["correct_answer"], "50.2");
        assert_eq!(v["your_answer"], "50.3");

        let out = AnswerOut {
            correct: false,
            correct_answer: Some("0.75".into()),
            explanation: Some(L10n::same("3 ÷ 4 = 0.75")),
            diagnosis: Some(Diagnosis {
                code: "decimal_place",
                message: L10n::same("0.75, not 7.5"),
            }),
            answered: 1,
            correct_count: 0,
        };
        let v = serde_json::to_value(&out).unwrap();
        assert_eq!(v["correct_answer"], "0.75");
        assert_eq!(v["explanation"]["en"], "3 ÷ 4 = 0.75");
        assert_eq!(v["explanation"]["ca"], "3 ÷ 4 = 0,75");
        assert_eq!(v["diagnosis"]["message"]["en"], "0.75, not 7.5");
        assert_eq!(v["diagnosis"]["message"]["es"], "0,75, not 7,5");
        assert_eq!(v["diagnosis"]["code"], "decimal_place");
    }

    #[test]
    fn review_wrong_answer_has_diagnosis() {
        let q = review_question("add_within_100", false, row(Some("75"), Some(false)));
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(v["your_answer"], "75");
        assert_eq!(v["correct_answer"], "85");
        assert_eq!(v["correct"], false);
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
        assert!(v["diagnosis"]["message"]["eu"].is_string());
        assert!(v["explanation"].is_object());
        assert_eq!(v["input"], "integer");
        assert_eq!(v.as_object().unwrap().len(), 13);
        assert!(v["figure"].is_null());
    }

    /// A world 8 question: figure stored as JSON comes back in the review, the tolerance is
    /// used for the diagnosis (a wrong answer outside it gets one), and an unreadable stored
    /// figure is dropped instead of failing.
    #[test]
    fn review_returns_the_figure_and_respects_tolerance() {
        let fig =
            serde_json::json!({"type":"circle","r":4,"highlight":"area","labels":{"r":"4 cm"}});
        let mut r = row(Some("100.5"), Some(false));
        r.kind = "numeric".into();
        r.input = Some("decimal".into());
        r.prompt = SqlJson(L10n::same(
            "Find the area of the circle. Use π ≈ 3.14 and round to 1 decimal place. (in cm²)",
        ));
        r.expression = "A = ?".into();
        r.answer = "50.2".into();
        r.figure = Some(SqlJson(fig.clone()));
        r.tolerance = Some("0.1".into());
        let v =
            serde_json::to_value(review_question("area_circle_circumference", true, r)).unwrap();
        assert_eq!(v["figure"], fig);
        // 100.5 is no typical mistake for r = 4: nothing to say.
        assert!(v["diagnosis"].is_null());
        let mut r = row(Some("201"), Some(false));
        r.input = Some("decimal".into());
        r.prompt = SqlJson(L10n::same(
            "Find the area of the circle. Use π ≈ 3.14 and round to 1 decimal place. (in cm²)",
        ));
        r.expression = "A = ?".into();
        r.answer = "50.2".into();
        r.figure = Some(SqlJson(
            serde_json::json!({"type":"circle","r":4,"labels":{"d":"8 cm"}}),
        ));
        r.tolerance = Some("0.1".into());
        let v =
            serde_json::to_value(review_question("area_circle_circumference", true, r)).unwrap();
        assert_eq!(v["diagnosis"]["code"], "diameter_for_radius", "{v}");
        let mut r = row(Some("75"), Some(false));
        r.figure = Some(SqlJson(serde_json::json!({"type":"blob"})));
        let v = serde_json::to_value(review_question("add_within_100", true, r)).unwrap();
        assert!(v["figure"].is_null());
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
    }

    #[test]
    fn review_right_answer_has_no_diagnosis() {
        let v = serde_json::to_value(review_question(
            "add_within_100",
            true,
            row(Some("85"), Some(true)),
        ))
        .unwrap();
        assert_eq!(v["correct"], true);
        assert!(v["diagnosis"].is_null());
        // A wrong answer nobody can explain: no diagnosis.
        let v = serde_json::to_value(review_question(
            "add_within_100",
            true,
            row(Some("3"), Some(false)),
        ))
        .unwrap();
        assert!(v["diagnosis"].is_null());
    }

    #[test]
    fn review_hides_unanswered_until_finished() {
        let v = serde_json::to_value(review_question("add_within_100", false, row(None, None)))
            .unwrap();
        assert!(v["your_answer"].is_null());
        assert!(v["correct"].is_null());
        assert!(v["correct_answer"].is_null());
        assert!(v["explanation"].is_null());
        assert!(v["diagnosis"].is_null());
        let v =
            serde_json::to_value(review_question("add_within_100", true, row(None, None))).unwrap();
        assert_eq!(v["correct_answer"], "85");
        assert!(v["explanation"].is_object());
        assert!(v["correct"].is_null());
    }

    #[test]
    fn answer_diagnosis_uses_stored_question() {
        let p = L10n::same("Solve");
        let q = |given: &'static str| {
            diagnose_stored(
                "add_within_100",
                &StoredQ {
                    prompt: &p,
                    expression: "47 + 38 = ?",
                    kind: "numeric",
                    input: None,
                    lowest_terms: false,
                    answer: "85",
                    choices: None,
                    figure: None,
                    tolerance: None,
                },
                given,
            )
        };
        let d = q("75").unwrap();
        assert_eq!(d.code, "forgot_carry");
        assert!(q("85").is_none());
        let v = serde_json::to_value(AnswerOut {
            correct: false,
            correct_answer: Some("85".into()),
            explanation: None,
            diagnosis: Some(d),
            answered: 1,
            correct_count: 0,
        })
        .unwrap();
        assert_eq!(v["diagnosis"]["code"], "forgot_carry");
        let v = serde_json::to_value(AnswerOut {
            correct: true,
            correct_answer: Some("85".into()),
            explanation: None,
            diagnosis: None,
            answered: 1,
            correct_count: 1,
        })
        .unwrap();
        assert!(v.as_object().unwrap().contains_key("diagnosis") && v["diagnosis"].is_null());
    }
}
