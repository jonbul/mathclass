//! `POST /api/offline/pack` and `POST /api/offline/sync` (cycle 41). Rules and SQL:
//! `crate::offline`; grading and rewards: the normal practice finish
//! ([`sessions::finish_practice`]).

use super::sessions::{
    self, check_stored, FinishOut, PracticeFinish, QuestionOut, QuestionRow, UserFacts,
    USER_FACTS_SQL,
};
use crate::{
    auth::{caller_row, lock_caller, CurrentUser},
    error::{ApiJson, AppError, AppResult},
    generators::{self, QUESTIONS_PER_SESSION},
    offline::{self as ol, Credit, Reject, Signed, Timing},
    progress::{load_curriculum, load_progress, Curriculum},
    state::AppState,
};
use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{DateTime, Duration, SubsecRound, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json as SqlJson;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

// ------------------------------------------------------------------ pack

#[derive(Deserialize)]
pub struct PackQuery {
    skill_id: Option<String>,
}

#[derive(Serialize)]
pub struct PackSessionOut {
    offline_session_id: Uuid,
    skill_id: i32,
    total: i32,
    signature: String,
    questions: Vec<QuestionOut>,
}

#[derive(Serialize)]
pub struct PackOut {
    pack_id: Uuid,
    issued_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    sync_until: DateTime<Utc>,
    min_ms_per_answer: i64,
    sessions: Vec<PackSessionOut>,
}

/// One generated session before it is stored.
struct Planned {
    id: Uuid,
    skill_id: i32,
    questions: Vec<(Uuid, generators::Question)>,
}

pub async fn pack(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<PackQuery>,
) -> AppResult<Json<PackOut>> {
    // Every call counts, before anything else is looked at.
    if !st
        .offline_pack_limiter
        .check(&format!("offline|{}", user.id))
    {
        return Err(AppError::RateLimited);
    }
    let cur = load_curriculum(&st.pool).await?;
    let progress = load_progress(&mut *st.pool.acquire().await?, user.id).await?;
    let unlocked = cur.unlocked(&progress);
    let current = match q
        .skill_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(raw) => {
            let id: i32 = raw
                .parse()
                .map_err(|_| AppError::not_found("skill not found"))?;
            if !cur.skills.iter().any(|s| s.id == id) {
                return Err(AppError::not_found("skill not found"));
            }
            if !unlocked.contains(&id) {
                return Err(AppError::forbidden("this skill is still locked"));
            }
            Some(id)
        }
    };
    let order: Vec<i32> = cur.skills.iter().map(|s| s.id).collect();
    let stars: HashMap<i32, i16> = progress
        .skills
        .iter()
        .map(|(id, p)| (*id, p.stars))
        .collect();
    let skills = ol::pick_skills(&order, &unlocked, &stars, current);

    let issued_at = Utc::now().trunc_subsecs(6);
    let expires_at = ol::expires_at(issued_at);
    let pack_id = Uuid::new_v4();
    let key = &st.config.offline_secret;

    // Round by round (1st session of every skill, then the 2nd, …) under the size cap.
    let mut planned: Vec<Planned> = Vec::new();
    let mut sessions_out: Vec<PackSessionOut> = Vec::new();
    let mut bytes = 0usize;
    for _round in 0..ol::SESSIONS_PER_SKILL {
        for &skill_id in &skills {
            let Some(skill) = cur.skills.iter().find(|s| s.id == skill_id) else {
                continue;
            };
            let generated = {
                let mut rng = rand::thread_rng();
                generators::generate(&skill.key, &mut rng, QUESTIONS_PER_SESSION)
            };
            let Some(qs) = generated else { continue };
            let p = Planned {
                id: Uuid::new_v4(),
                skill_id,
                questions: qs.into_iter().map(|q| (Uuid::new_v4(), q)).collect(),
            };
            let ids: Vec<Uuid> = p.questions.iter().map(|(id, _)| *id).collect();
            let out = PackSessionOut {
                offline_session_id: p.id,
                skill_id,
                total: ids.len() as i32,
                signature: Signed {
                    offline_session_id: p.id,
                    pack_id,
                    user_id: user.id,
                    skill_id,
                    expires_at,
                    question_ids: &ids,
                }
                .sign(key),
                questions: p
                    .questions
                    .iter()
                    .enumerate()
                    .map(|(i, (id, q))| QuestionOut::new(*id, i as i32, q.clone()))
                    .collect(),
            };
            let size = serde_json::to_vec(&out)
                .map(|v| v.len())
                .unwrap_or(usize::MAX);
            if bytes + size > ol::PACK_MAX_BYTES {
                continue;
            }
            bytes += size;
            planned.push(p);
            sessions_out.push(out);
        }
    }

    let mut tx = st.pool.begin().await?;
    lock_caller(&mut tx, user.id).await?;
    sqlx::query(ol::INSERT_PACK_SQL)
        .bind(pack_id)
        .bind(user.id)
        .bind(issued_at)
        .bind(expires_at)
        .execute(&mut *tx)
        .await?;
    for (idx, p) in planned.iter().enumerate() {
        sqlx::query(ol::INSERT_SESSION_SQL)
            .bind(p.id)
            .bind(pack_id)
            .bind(user.id)
            .bind(p.skill_id)
            .bind(idx as i32)
            .bind(p.questions.len() as i32)
            .execute(&mut *tx)
            .await?;
        for (i, (qid, q)) in p.questions.iter().enumerate() {
            sqlx::query(ol::INSERT_QUESTION_SQL)
                .bind(qid)
                .bind(p.id)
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
        }
    }
    sqlx::query(ol::TRIM_PACKS_SQL)
        .bind(user.id)
        .bind(ol::PACKS_KEPT)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(Json(PackOut {
        pack_id,
        issued_at,
        expires_at,
        sync_until: ol::sync_until(expires_at),
        min_ms_per_answer: ol::MIN_MS_PER_ANSWER,
        sessions: sessions_out,
    }))
}

// ------------------------------------------------------------------ sync

#[derive(Deserialize)]
pub struct SyncAnswer {
    question_id: String,
    answer: Value,
}

#[derive(Deserialize)]
pub struct SyncResult {
    offline_session_id: String,
    signature: String,
    started_at: DateTime<Utc>,
    finished_at: DateTime<Utc>,
    #[serde(default)]
    answers: Vec<SyncAnswer>,
}

#[derive(Deserialize)]
pub struct SyncReq {
    pack_id: String,
    results: Vec<SyncResult>,
}

#[derive(Serialize)]
pub struct SyncItemOut {
    offline_session_id: String,
    /// `credited` | `rejected`.
    status: &'static str,
    error: Option<&'static str>,
    session_id: Option<Uuid>,
    skill_id: Option<i32>,
    credited_at: Option<DateTime<Utc>>,
    backdated: bool,
    result: Option<FinishOut>,
}

#[derive(Serialize)]
pub struct SyncOut {
    results: Vec<SyncItemOut>,
}

/// Request-level checks: 1..=9 results, no session twice.
fn check_results(results: &[SyncResult]) -> AppResult<()> {
    if results.is_empty() || results.len() > ol::MAX_RESULTS {
        return Err(AppError::validation(format!(
            "results must have 1 to {} entries",
            ol::MAX_RESULTS
        )));
    }
    let mut seen = HashSet::new();
    for r in results {
        if !seen.insert(r.offline_session_id.trim().to_ascii_lowercase()) {
            return Err(AppError::validation(
                "each offline_session_id may appear only once",
            ));
        }
    }
    Ok(())
}

pub async fn sync(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<SyncReq>,
) -> AppResult<Json<SyncOut>> {
    check_results(&req.results)?;
    let pack_id = sessions::parse_uuid(&req.pack_id, "pack")?;
    let pack: (DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(ol::PACK_SQL)
        .bind(pack_id)
        .bind(user.id)
        .fetch_optional(&st.pool)
        .await?
        .ok_or_else(|| AppError::not_found("pack not found"))?;
    let cur = load_curriculum(&st.pool).await?;
    let mut out = Vec::with_capacity(req.results.len());
    for r in &req.results {
        out.push(sync_one(&st, &cur, user.id, pack_id, pack, r).await?);
    }
    Ok(Json(SyncOut { results: out }))
}

fn rejected(
    r: &SyncResult,
    e: Reject,
    session_id: Option<Uuid>,
    skill_id: Option<i32>,
) -> SyncItemOut {
    SyncItemOut {
        offline_session_id: r.offline_session_id.clone(),
        status: "rejected",
        error: Some(e.code()),
        session_id,
        skill_id,
        credited_at: None,
        backdated: false,
        result: None,
    }
}

/// `(skill_id, total, synced_at, practice_session_id)` of a locked offline session.
type LockedSession = (i32, i32, Option<DateTime<Utc>>, Option<Uuid>);

#[derive(sqlx::FromRow)]
struct StoredQuestion {
    id: Uuid,
    #[sqlx(flatten)]
    q: QuestionRow,
}

/// Checks and credits one result in its own transaction (user row locked, session row locked).
async fn sync_one(
    st: &AppState,
    cur: &Curriculum,
    user_id: i64,
    pack_id: Uuid,
    (issued_at, expires_at): (DateTime<Utc>, DateTime<Utc>),
    r: &SyncResult,
) -> AppResult<SyncItemOut> {
    let Ok(osid) = Uuid::parse_str(r.offline_session_id.trim()) else {
        return Ok(rejected(r, Reject::UnknownSession, None, None));
    };
    let mut tx = st.pool.begin().await?;
    lock_caller(&mut tx, user_id).await?;
    let row: Option<LockedSession> = sqlx::query_as(ol::LOCK_SESSION_SQL)
        .bind(osid)
        .bind(pack_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((skill_id, total, synced_at, practice_id)) = row else {
        return Ok(rejected(r, Reject::UnknownSession, None, None));
    };
    let questions: Vec<StoredQuestion> = sqlx::query_as(ol::QUESTIONS_SQL)
        .bind(osid)
        .fetch_all(&mut *tx)
        .await?;
    let ids: Vec<Uuid> = questions.iter().map(|q| q.id).collect();
    let signed = Signed {
        offline_session_id: osid,
        pack_id,
        user_id,
        skill_id,
        expires_at,
        question_ids: &ids,
    };
    if !signed.verify(&st.config.offline_secret, &r.signature) {
        return Ok(rejected(r, Reject::BadSignature, None, Some(skill_id)));
    }
    if synced_at.is_some() {
        return Ok(rejected(
            r,
            Reject::AlreadySynced,
            practice_id,
            Some(skill_id),
        ));
    }
    let raw: Vec<(String, Value)> = r
        .answers
        .iter()
        .map(|a| (a.question_id.clone(), a.answer.clone()))
        .collect();
    // Timing needs the number of answered questions; malformed lists are reported after it.
    let answers = ol::answer_map(&ids, &raw);
    let answered = answers.as_ref().map_or(0, |m| m.len());
    let Credit {
        at,
        backdated,
        duration_ms,
    } = match ol::check_timing(Timing {
        issued_at,
        expires_at,
        // Postgres keeps microseconds: credit exactly what is stored.
        started_at: r.started_at.trunc_subsecs(6),
        finished_at: r.finished_at.trunc_subsecs(6),
        now: Utc::now().trunc_subsecs(6),
        answered,
    }) {
        Ok(c) => c,
        Err(e) => return Ok(rejected(r, e, None, Some(skill_id))),
    };
    let answers = match answers {
        Ok(a) => a,
        Err(e) => return Ok(rejected(r, e, None, Some(skill_id))),
    };

    // Grade by the stored questions only.
    let session_id = Uuid::new_v4();
    sqlx::query(ol::INSERT_PRACTICE_SQL)
        .bind(session_id)
        .bind(user_id)
        .bind(skill_id)
        .bind(total)
        .bind(at - Duration::milliseconds(duration_ms))
        .execute(&mut *tx)
        .await?;
    let mut correct_count = 0i64;
    for sq in &questions {
        let given = answers.get(&sq.id);
        // A malformed answer is graded as wrong (never rejects the result).
        let correct = given.map(|g| check_stored(&sq.q, g).map(|(c, _)| c).unwrap_or(false));
        if correct == Some(true) {
            correct_count += 1;
        }
        sqlx::query(ol::INSERT_ANSWERED_SQL)
            .bind(sq.id)
            .bind(session_id)
            .bind(given)
            .bind(correct)
            .bind(given.map(|_| at))
            .execute(&mut *tx)
            .await?;
    }
    let marked = sqlx::query(ol::MARK_SYNCED_SQL)
        .bind(osid)
        .bind(session_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if marked != 1 {
        // Can't happen under the locks; never credit twice.
        return Ok(rejected(r, Reject::AlreadySynced, None, Some(skill_id)));
    }
    let facts: UserFacts = caller_row(
        sqlx::query_as(USER_FACTS_SQL)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    let result = sessions::finish_practice(
        &mut tx,
        cur,
        user_id,
        facts,
        PracticeFinish {
            session_id,
            skill_id,
            total: total as i64,
            answered: answers.len() as i64,
            correct_count,
            credit_at: Some(at),
        },
    )
    .await?;
    debug_assert_eq!(result.correct_count(), correct_count);
    tx.commit().await?;
    if let Some(skill) = cur.skills.iter().find(|s| s.id == skill_id) {
        crate::content_updates::mark_skill_opened(&st.pool, user_id, &skill.key).await?;
    }
    Ok(SyncItemOut {
        offline_session_id: r.offline_session_id.clone(),
        status: "credited",
        error: None,
        session_id: Some(session_id),
        skill_id: Some(skill_id),
        credited_at: Some(at),
        backdated,
        result: Some(result),
    })
}
