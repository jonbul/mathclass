//! "Fix my mistakes" endpoints (cycle 16): `GET /api/mistakes`, `POST /api/mistakes/start`,
//! and the helpers the normal session answer/finish endpoints use for `kind: "mistakes"`.

use super::sessions::{question_input, stored_figure, QuestionOut};
use crate::{
    auth::CurrentUser,
    diagnosis::{self, QuestionView},
    error::{AppError, AppResult},
    l10n::L10n,
    mistakes::{self as mk, Attempt, Fix, Mistake, Topic, TopicKey},
    progress::{load_curriculum, load_progress, Curriculum, UserProgress},
    state::AppState,
};
use axum::{extract::State, Json};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use sqlx::{types::Json as SqlJson, PgConnection};
use std::collections::HashMap;
use uuid::Uuid;

// ------------------------------------------------------------------ loading

#[derive(sqlx::FromRow)]
struct SourceRow {
    source: String,
    skill_id: i32,
    idx: i32,
    total: i32,
    difficulty: Option<i16>,
    prompt: SqlJson<L10n>,
    expression: String,
    kind: String,
    input: Option<String>,
    lowest_terms: bool,
    answer: String,
    choices: Option<SqlJson<Vec<String>>>,
    figure: Option<SqlJson<Value>>,
    tolerance: Option<String>,
    user_answer: String,
    answered_at: DateTime<Utc>,
}

/// Diagnoses a stored wrong answer into a [`Mistake`] (`None`: unknown skill).
fn to_mistake(r: SourceRow, skill_key: &str, stars: i16) -> Mistake {
    let fig_json = r.figure.as_ref().map(|f| f.0.to_string());
    let figure = stored_figure(r.figure);
    let code = diagnosis::diagnose(
        &QuestionView {
            skill_key,
            expression: &r.expression,
            prompt_en: &r.prompt.0.en,
            answer: &r.answer,
            input: question_input(&r.kind, r.input.as_deref()),
            lowest_terms: r.lowest_terms,
            choices: r.choices.as_ref().map(|c| c.0.as_slice()),
            figure: figure.as_ref(),
            tolerance: r.tolerance.as_deref(),
        },
        &r.user_answer,
    )
    .map(|d| d.code);
    Mistake {
        key: TopicKey::new(r.skill_id, code),
        at: r.answered_at,
        position: mk::failed_position(&r.source, r.idx, r.total, r.difficulty, stars),
        fingerprint: mk::fingerprint(
            &r.kind,
            &r.expression,
            &r.prompt.0.en,
            fig_json.as_deref(),
            r.choices.as_ref().map(|c| c.0.as_slice()),
        ),
    }
}

/// The caller's diagnosed wrong answers in the window (`skill`: only that skill).
async fn load_mistakes(
    conn: &mut PgConnection,
    cur: &Curriculum,
    progress: &UserProgress,
    user_id: i64,
    since: DateTime<Utc>,
    skill: Option<i32>,
) -> AppResult<Vec<Mistake>> {
    let rows: Vec<SourceRow> = sqlx::query_as(mk::SOURCES_SQL)
        .bind(user_id)
        .bind(since)
        .bind(skill)
        .fetch_all(&mut *conn)
        .await?;
    let keys: HashMap<i32, &str> = cur.skills.iter().map(|s| (s.id, s.key.as_str())).collect();
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let key = *keys.get(&r.skill_id)?;
            let stars = progress.get(&r.skill_id).map_or(0, |p| p.stars);
            Some(to_mistake(r, key, stars))
        })
        .collect())
}

async fn load_attempts(
    conn: &mut PgConnection,
    user_id: i64,
    since: DateTime<Utc>,
) -> AppResult<Vec<Attempt>> {
    type Row = (i32, Option<String>, Option<bool>, DateTime<Utc>);
    let rows: Vec<Row> = sqlx::query_as(mk::ATTEMPTS_SQL)
        .bind(user_id)
        .bind(since)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(skill_id, code, correct, at)| Attempt {
            key: TopicKey { skill_id, code },
            correct: correct == Some(true),
            at,
        })
        .collect())
}

async fn load_fixes(conn: &mut PgConnection, user_id: i64) -> AppResult<Vec<Fix>> {
    let rows: Vec<(i32, String, DateTime<Utc>)> = sqlx::query_as(mk::FIXES_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(skill_id, code, last_seen)| Fix {
            key: TopicKey::from_stored(skill_id, &code),
            last_seen,
        })
        .collect())
}

fn skill_order(cur: &Curriculum) -> HashMap<i32, usize> {
    cur.skills
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id, i))
        .collect()
}

/// Every open topic of the caller, in display order (only unlocked skills).
pub(crate) async fn open_topics(
    conn: &mut PgConnection,
    cur: &Curriculum,
    progress: &UserProgress,
    user_id: i64,
    now: DateTime<Utc>,
) -> AppResult<Vec<Topic>> {
    let since = mk::window_start(now);
    let mistakes = load_mistakes(conn, cur, progress, user_id, since, None).await?;
    let unlocked = cur.unlocked(progress);
    let topics = mk::group(&mistakes, since, &skill_order(cur), |id| {
        unlocked.contains(&id)
    });
    let attempts = load_attempts(conn, user_id, since).await?;
    let fixes = load_fixes(conn, user_id).await?;
    Ok(mk::open_topics(topics, &attempts, &fixes, now))
}

async fn fixed_total(conn: &mut PgConnection, user_id: i64) -> AppResult<i64> {
    Ok(sqlx::query_scalar(mk::FIXED_TOTAL_SQL)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?)
}

// ------------------------------------------------------------------ shapes

#[derive(Debug, Serialize)]
pub struct MistakeTopicOut {
    skill_id: i32,
    skill_key: String,
    world_key: String,
    skill_title: L10n,
    code: Option<String>,
    label: L10n,
    count: i64,
    last_seen: String,
    fixed_progress: i64,
    fixed_target: i64,
}

fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// (skill key, world key, title) of a skill.
fn skill_info(cur: &Curriculum, skill_id: i32) -> (String, String, L10n) {
    cur.skills
        .iter()
        .find(|s| s.id == skill_id)
        .map(|s| {
            let world = cur
                .worlds
                .iter()
                .find(|w| w.id == s.world_id)
                .map(|w| w.key.clone())
                .unwrap_or_default();
            (s.key.clone(), world, s.title.0.clone())
        })
        .unwrap_or_else(|| (String::new(), String::new(), L10n::same("")))
}

fn topic_out(cur: &Curriculum, t: &Topic) -> MistakeTopicOut {
    let (skill_key, world_key, skill_title) = skill_info(cur, t.key.skill_id);
    MistakeTopicOut {
        skill_id: t.key.skill_id,
        skill_key,
        world_key,
        skill_title,
        code: t.key.code.clone(),
        label: mk::labels::label(t.key.code.as_deref()),
        count: t.count,
        last_seen: rfc3339(t.last_seen),
        fixed_progress: t.fixed_progress,
        fixed_target: mk::FIX_TARGET,
    }
}

/// A topic fixed in a session (`topics_fixed` of the finish response).
#[derive(Debug, Serialize)]
pub struct FixedTopicOut {
    skill_id: i32,
    skill_key: String,
    skill_title: L10n,
    code: Option<String>,
    label: L10n,
}

/// Topics fixed by answers of `session_id`, in fix order.
pub(crate) async fn session_fixes(
    conn: &mut PgConnection,
    cur: &Curriculum,
    user_id: i64,
    session_id: Uuid,
) -> AppResult<Vec<FixedTopicOut>> {
    let rows: Vec<(i32, String)> = sqlx::query_as(mk::SESSION_FIXES_SQL)
        .bind(session_id)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(skill_id, code)| {
            let key = TopicKey::from_stored(skill_id, &code);
            let (skill_key, _, skill_title) = skill_info(cur, skill_id);
            FixedTopicOut {
                skill_id,
                skill_key,
                skill_title,
                label: mk::labels::label(key.code.as_deref()),
                code: key.code,
            }
        })
        .collect())
}

/// `topic` of an answer response in a mistakes session.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AnswerTopicOut {
    pub(crate) skill_id: i32,
    pub(crate) code: Option<String>,
    pub(crate) fixed_progress: i64,
    pub(crate) fixed_target: i64,
    pub(crate) fixed: bool,
    pub(crate) just_fixed: bool,
}

/// After an answer to a question of topic `key` (inside the answer transaction, user row
/// locked): the topic's status, recording the fix when the target is reached.
pub(crate) async fn after_answer(
    conn: &mut PgConnection,
    cur: &Curriculum,
    user_id: i64,
    session_id: Uuid,
    key: TopicKey,
    now: DateTime<Utc>,
) -> AppResult<AnswerTopicOut> {
    let since = mk::window_start(now);
    let progress = load_progress(&mut *conn, user_id).await?;
    let mistakes = load_mistakes(conn, cur, &progress, user_id, since, Some(key.skill_id)).await?;
    let last_seen = mistakes
        .iter()
        .filter(|m| m.key == key && m.at >= since)
        .map(|m| m.at)
        .max();
    let attempts = load_attempts(conn, user_id, since).await?;
    let fixes = load_fixes(conn, user_id).await?;
    let status = mk::topic_status(&key, last_seen, since, &attempts, &fixes);
    let mut just_fixed = false;
    if let Some(seen) = status.record_fix {
        let inserted: Option<i64> = sqlx::query_scalar(mk::INSERT_FIX_SQL)
            .bind(user_id)
            .bind(key.skill_id)
            .bind(key.stored_code())
            .bind(seen)
            .bind(session_id)
            .fetch_optional(&mut *conn)
            .await?;
        just_fixed = inserted.is_some();
    }
    Ok(AnswerTopicOut {
        skill_id: key.skill_id,
        code: key.code,
        fixed_progress: status.fixed_progress,
        fixed_target: mk::FIX_TARGET,
        fixed: status.fixed,
        just_fixed,
    })
}

// ------------------------------------------------------------------ GET

#[derive(Debug, Serialize)]
pub struct MistakesOut {
    topics: Vec<MistakeTopicOut>,
    open_count: usize,
    fixed_total: i64,
    window_days: i64,
    max_topics: usize,
    session_size: usize,
    fixed_target: i64,
}

pub async fn list(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<MistakesOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    let progress = load_progress(&mut conn, user.id).await?;
    let open = open_topics(&mut conn, &cur, &progress, user.id, Utc::now()).await?;
    let fixed_total = fixed_total(&mut conn, user.id).await?;
    Ok(Json(MistakesOut {
        open_count: open.len(),
        topics: open
            .iter()
            .take(mk::MAX_TOPICS)
            .map(|t| topic_out(&cur, t))
            .collect(),
        fixed_total,
        window_days: mk::WINDOW_DAYS,
        max_topics: mk::MAX_TOPICS,
        session_size: mk::SESSION_QUESTIONS,
        fixed_target: mk::FIX_TARGET,
    }))
}

// ------------------------------------------------------------------ start

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct QuestionTopicOut {
    skill_id: i32,
    code: Option<String>,
}

impl QuestionTopicOut {
    pub(crate) fn new(skill_id: i32, code: Option<String>) -> Self {
        Self { skill_id, code }
    }
}

#[derive(Serialize)]
pub struct MistakeQuestionOut {
    #[serde(flatten)]
    q: QuestionOut,
    skill_id: i32,
    topic: QuestionTopicOut,
}

#[derive(Serialize)]
pub struct StartOut {
    session_id: Uuid,
    kind: &'static str,
    skill_id: i32,
    total: i32,
    topics: Vec<MistakeTopicOut>,
    questions: Vec<MistakeQuestionOut>,
}

pub async fn start(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<StartOut>> {
    let cur = load_curriculum(&st.pool).await?;
    let now = Utc::now();
    let topics: Vec<Topic> = {
        let mut conn = st.pool.acquire().await?;
        let progress = load_progress(&mut conn, user.id).await?;
        open_topics(&mut conn, &cur, &progress, user.id, now)
            .await?
            .into_iter()
            .take(mk::MAX_TOPICS)
            .collect()
    };
    if topics.is_empty() {
        return Err(AppError::NoMistakes);
    }
    let keyed: Vec<(String, Topic)> = topics
        .iter()
        .map(|t| (skill_info(&cur, t.key.skill_id).0, t.clone()))
        .collect();
    let planned = {
        let mut rng = rand::thread_rng();
        mk::generate_session(&keyed, &mut rng)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("no generator for a topic skill")))?
    };

    let session_id = Uuid::new_v4();
    let first_skill = topics[0].key.skill_id;
    let total = planned.len() as i32;
    let mut tx = st.pool.begin().await?;
    // Blocks a concurrent account deletion until the session is stored (401 if already gone).
    crate::auth::lock_caller(&mut tx, user.id).await?;
    sqlx::query(mk::INSERT_SESSION_SQL)
        .bind(session_id)
        .bind(user.id)
        .bind(first_skill)
        .bind(total)
        .execute(&mut *tx)
        .await?;
    let mut out = Vec::with_capacity(planned.len());
    for (i, p) in planned.into_iter().enumerate() {
        let t = &topics[p.topic];
        let q = p.question;
        let qid = Uuid::new_v4();
        sqlx::query(mk::INSERT_QUESTION_SQL)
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
            .bind(t.key.skill_id)
            .bind(t.key.code.as_deref())
            .bind(p.position as i16)
            .execute(&mut *tx)
            .await?;
        out.push(MistakeQuestionOut {
            q: QuestionOut::new(qid, i as i32, q),
            skill_id: t.key.skill_id,
            topic: QuestionTopicOut {
                skill_id: t.key.skill_id,
                code: t.key.code.clone(),
            },
        });
    }
    tx.commit().await?;

    Ok(Json(StartOut {
        session_id,
        kind: "mistakes",
        skill_id: first_skill,
        total,
        topics: topics.iter().map(|t| topic_out(&cur, t)).collect(),
        questions: out,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::{SkillRow, WorldRow};

    fn cur() -> Curriculum {
        Curriculum {
            worlds: vec![WorldRow {
                id: 2,
                key: "addition_subtraction".into(),
                ord: 2,
                title: SqlJson(L10n::same("Addition")),
                description: SqlJson(L10n::same("")),
            }],
            skills: vec![SkillRow {
                id: 12,
                key: "add_within_100".into(),
                world_id: 2,
                ord: 1,
                title: SqlJson(L10n::new(
                    "Add within 100",
                    "Sumar hasta 100",
                    "Batu 100 arte",
                    "Sumar fins a 100",
                    "Sumar ata 100",
                )),
                description: SqlJson(L10n::same("")),
            }],
        }
    }

    fn row(answer: &str, source: &str) -> SourceRow {
        SourceRow {
            source: source.into(),
            skill_id: 12,
            idx: 7,
            total: 10,
            difficulty: None,
            prompt: SqlJson(L10n::same("Solve")),
            expression: "47 + 38 = ?".into(),
            kind: "numeric".into(),
            input: Some("integer".into()),
            lowest_terms: false,
            answer: "85".into(),
            choices: None,
            figure: None,
            tolerance: None,
            user_answer: answer.into(),
            answered_at: Utc::now(),
        }
    }

    /// The stored wrong answer is diagnosed with the normal heuristics: the topic's code.
    #[test]
    fn stored_wrong_answers_become_diagnosed_mistakes() {
        let m = to_mistake(row("75", "practice"), "add_within_100", 0);
        assert_eq!(m.key, TopicKey::new(12, Some("forgot_carry")));
        assert_eq!(m.position, 7);
        // No heuristic fits → the skill's "other mistakes" topic.
        let m = to_mistake(row("3", "exam"), "add_within_100", 0);
        assert_eq!(m.key, TopicKey::new(12, None));
        assert_eq!(m.position, mk::EXAM_POSITION);
        let m = to_mistake(row("75", "daily"), "add_within_100", 2);
        assert_eq!(m.position, 5);
        assert!(m.fingerprint.starts_with("47 + 38 = ?"));
    }

    #[test]
    fn topic_shape() {
        let c = cur();
        let t = Topic {
            key: TopicKey::new(12, Some("forgot_carry")),
            count: 3,
            last_seen: DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            position: 5,
            seen: vec![],
            order: 0,
            fixed_progress: 1,
        };
        let v = serde_json::to_value(topic_out(&c, &t)).unwrap();
        assert_eq!(v["skill_id"], 12);
        assert_eq!(v["skill_key"], "add_within_100");
        assert_eq!(v["world_key"], "addition_subtraction");
        assert_eq!(v["skill_title"]["es"], "Sumar hasta 100");
        assert_eq!(v["code"], "forgot_carry");
        assert_eq!(v["label"]["en"], "Forgot to carry");
        assert_eq!(v["count"], 3);
        assert_eq!(v["last_seen"], "2026-12-01T10:00:00Z");
        assert_eq!(v["fixed_progress"], 1);
        assert_eq!(v["fixed_target"], 2);
        assert_eq!(v.as_object().unwrap().len(), 10);
        let t = Topic {
            key: TopicKey::new(12, None),
            ..t
        };
        let v = serde_json::to_value(topic_out(&c, &t)).unwrap();
        assert!(v["code"].is_null());
        assert_eq!(v["label"]["en"], "Other mistakes");
        assert_eq!(v["label"]["eu"], "Beste akats batzuk");
    }

    #[test]
    fn answer_topic_shape() {
        let v = serde_json::to_value(AnswerTopicOut {
            skill_id: 12,
            code: None,
            fixed_progress: 2,
            fixed_target: 2,
            fixed: true,
            just_fixed: true,
        })
        .unwrap();
        assert_eq!(
            v,
            serde_json::json!({"skill_id": 12, "code": null, "fixed_progress": 2,
                "fixed_target": 2, "fixed": true, "just_fixed": true})
        );
    }
}
