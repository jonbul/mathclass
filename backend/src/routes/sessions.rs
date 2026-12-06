use crate::{
    answer::{check_answer, Input},
    auth::CurrentUser,
    badges::{self, BadgeOut, Facts},
    error::{ApiJson, AppError, AppResult},
    game,
    generators::{self, Kind, QUESTIONS_PER_SESSION},
    l10n::L10n,
    progress::{load_curriculum, load_progress},
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json as SqlJson;
use uuid::Uuid;

fn parse_uuid(s: &str, what: &str) -> AppResult<Uuid> {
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
}

#[derive(Serialize)]
pub struct StartOut {
    session_id: Uuid,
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
    let progress = load_progress(&st.pool, user.id).await?;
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
                input, lowest_terms)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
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
        .execute(&mut *tx)
        .await?;
        out.push(QuestionOut {
            id: qid,
            index: i as i32,
            kind: q.kind.as_str(),
            input: q.input.as_str(),
            prompt: q.prompt,
            expression: q.expression,
            choices: q.choices,
        });
    }
    tx.commit().await?;

    Ok(Json(StartOut {
        session_id,
        skill_id,
        total,
        questions: out,
    }))
}

// ------------------------------------------------------------------ answer

#[derive(Deserialize)]
pub struct AnswerReq {
    question_id: String,
    /// Normally a string; numbers are accepted too.
    answer: Value,
}

#[derive(Serialize)]
pub struct AnswerOut {
    correct: bool,
    correct_answer: String,
    explanation: Option<L10n>,
    answered: i64,
    correct_count: i64,
}

#[derive(sqlx::FromRow)]
struct QuestionRow {
    kind: String,
    choices: Option<SqlJson<Vec<String>>>,
    answer: String,
    explanation: Option<SqlJson<L10n>>,
    user_answer: Option<String>,
    input: Option<String>,
    lowest_terms: bool,
}

/// Answer format of a stored question; rows from before the `input` column fall back to the
/// old behaviour (choice, or any number).
fn question_input(kind: &str, input: Option<&str>) -> Input {
    input
        .and_then(Input::parse)
        .unwrap_or(if kind == Kind::Choice.as_str() {
            Input::Choice
        } else {
            Input::Integer
        })
}

pub async fn answer(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(session_id): Path<String>,
    ApiJson(req): ApiJson<AnswerReq>,
) -> AppResult<Json<AnswerOut>> {
    let session_id = parse_uuid(&session_id, "session")?;
    let given = match &req.answer {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => return Err(AppError::validation("answer must be a string")),
    };
    if given.is_empty() {
        return Err(AppError::validation("answer must not be empty"));
    }
    if given.chars().count() > 64 {
        return Err(AppError::validation("answer is too long"));
    }

    let finished: Option<Option<chrono::DateTime<Utc>>> = sqlx::query_scalar(
        "SELECT finished_at FROM practice_sessions WHERE id = $1 AND user_id = $2",
    )
    .bind(session_id)
    .bind(user.id)
    .fetch_optional(&st.pool)
    .await?;
    match finished {
        None => return Err(AppError::not_found("session not found")),
        Some(Some(_)) => return Err(AppError::validation("this session is already finished")),
        Some(None) => {}
    }

    let question_id = Uuid::parse_str(req.question_id.trim())
        .map_err(|_| AppError::not_found("question not found"))?;
    let q: QuestionRow = sqlx::query_as(
        "SELECT kind, choices, answer, explanation, user_answer, input, lowest_terms
         FROM session_questions WHERE id = $1 AND session_id = $2",
    )
    .bind(question_id)
    .bind(session_id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::not_found("question not found"))?;

    if q.user_answer.is_some() {
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }
    let correct = check_answer(
        question_input(&q.kind, q.input.as_deref()),
        q.lowest_terms,
        &q.answer,
        &given,
        q.choices.as_ref().map(|c| c.0.as_slice()),
    )
    .map_err(AppError::validation)?;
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
        return Err(AppError::validation(
            "this question has already been answered",
        ));
    }

    let (answered, correct_count): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE user_answer IS NOT NULL), COUNT(*) FILTER (WHERE correct)
         FROM session_questions WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_one(&st.pool)
    .await?;

    Ok(Json(AnswerOut {
        correct,
        correct_answer: q.answer,
        explanation: q.explanation.map(|e| e.0),
        answered,
        correct_count,
    }))
}

// ------------------------------------------------------------------ finish

#[derive(Serialize)]
pub struct FinishOut {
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
}

/// XP history row for a finished session (unique per session: never double counted).
const XP_EVENT_SQL: &str = "INSERT INTO xp_events (user_id, amount, created_at, session_id)
     VALUES ($1, $2, now(), $3)
     ON CONFLICT (session_id) DO NOTHING";

pub async fn finish(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(session_id): Path<String>,
) -> AppResult<Json<FinishOut>> {
    let session_id = parse_uuid(&session_id, "session")?;
    let cur = load_curriculum(&st.pool).await?;

    let mut tx = st.pool.begin().await?;
    // Lock the user row: serializes concurrent finishes for XP/streak bookkeeping.
    let (xp_before, streak_stored, last_active): (i64, i32, Option<NaiveDate>) = sqlx::query_as(
        "SELECT xp, streak_days, last_active_date FROM users WHERE id = $1 FOR UPDATE",
    )
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;

    let session: Option<(i32, i32, Option<chrono::DateTime<Utc>>)> = sqlx::query_as(
        "SELECT skill_id, total, finished_at FROM practice_sessions WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(session_id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?;
    let (skill_id, total) = match session {
        None => return Err(AppError::not_found("session not found")),
        Some((_, _, Some(_))) => {
            return Err(AppError::validation("this session is already finished"))
        }
        Some((skill_id, total, None)) => (skill_id, total as i64),
    };

    let (answered, correct_count): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*) FILTER (WHERE user_answer IS NOT NULL), COUNT(*) FILTER (WHERE correct)
         FROM session_questions WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;

    let progress_before = load_progress(&mut *tx, user.id).await?;
    let prior_stars = progress_before.get(&skill_id).map(|p| p.stars).unwrap_or(0);
    let outcome = game::finish_outcome(answered, correct_count, total, prior_stars);
    let (stars, xp_gained) = (outcome.stars, outcome.xp);

    let mut newly_unlocked: Vec<i32> = Vec::new();
    if outcome.counts {
        let unlocked_before = cur.unlocked(&progress_before);
        sqlx::query(
            "INSERT INTO skill_progress (user_id, skill_id, stars, best_score) VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id, skill_id) DO UPDATE
               SET stars = GREATEST(skill_progress.stars, EXCLUDED.stars),
                   best_score = GREATEST(skill_progress.best_score, EXCLUDED.best_score),
                   updated_at = now()",
        )
        .bind(user.id)
        .bind(skill_id)
        .bind(stars)
        .bind(outcome.score)
        .execute(&mut *tx)
        .await?;

        let progress_after = load_progress(&mut *tx, user.id).await?;
        let unlocked_after = cur.unlocked(&progress_after);
        newly_unlocked = cur
            .skills
            .iter()
            .map(|s| s.id)
            .filter(|id| unlocked_after.contains(id) && !unlocked_before.contains(id))
            .collect();
    }

    let today = Utc::now().date_naive();
    let (streak, streak_store, last_active_store) =
        game::streak_after_finish(outcome.counts, last_active, streak_stored, today);
    let total_xp = xp_before + xp_gained;
    sqlx::query("UPDATE users SET xp = $1, streak_days = $2, last_active_date = $3 WHERE id = $4")
        .bind(total_xp)
        .bind(streak_store)
        .bind(last_active_store)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "UPDATE practice_sessions SET finished_at = now(), correct_count = $1, stars = $2, xp_gained = $3
         WHERE id = $4",
    )
    .bind(correct_count as i32)
    .bind(stars)
    .bind(xp_gained as i32)
    .bind(session_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(XP_EVENT_SQL)
        .bind(user.id)
        .bind(xp_gained)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    // Badges are awarded in the same transaction (the user row is locked above).
    let new_badges: Vec<BadgeOut> = badges::award(&mut tx, user.id)
        .await?
        .into_iter()
        .map(|(def, at)| BadgeOut::new(def, Some(at), &Facts::default()))
        .collect();
    tx.commit().await?;

    let level_before = game::level_for_xp(xp_before);
    let level = game::level_for_xp(total_xp);
    Ok(Json(FinishOut {
        correct_count,
        total,
        stars,
        xp_gained,
        total_xp,
        level,
        level_up: level > level_before,
        streak_days: streak,
        unlocked_skill_ids: newly_unlocked,
        new_badges,
    }))
}

#[cfg(test)]
mod tests {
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
    fn stored_input_with_legacy_fallback() {
        assert_eq!(question_input("numeric", Some("ratio")), Input::Ratio);
        assert_eq!(question_input("numeric", Some("fraction")), Input::Fraction);
        assert_eq!(question_input("choice", Some("choice")), Input::Choice);
        assert_eq!(question_input("numeric", None), Input::Integer);
        assert_eq!(question_input("choice", None), Input::Choice);
        assert_eq!(question_input("numeric", Some("bogus")), Input::Integer);
    }
}
