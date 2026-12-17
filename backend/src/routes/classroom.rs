//! `/api/classes…` (pupils), `/api/teacher/classes…` (teachers) and `/api/admin/teachers…`
//! (admin) handlers (cycle 33). Rules live in `crate::classroom`. Every teacher query carries the
//! ownership condition (`teacher_id = caller`) itself, and every pupil query joins
//! `class_members` of the class, so a teacher only ever sees the class's current members.

use crate::{
    auth::{lock_caller, AdminUser, CurrentUser},
    classroom::{
        self as cl, AssignmentRow, ClassRow, JoinedClassOut, MemberRow, PupilAssignmentOut,
        PupilFacts, PupilOut, PupilStatus, SkillAnswers, TeacherAssignmentOut, TeacherClassOut,
        TeacherUser,
    },
    error::{ApiJson, AppError, AppResult},
    l10n::L10n,
    leaderboard,
    progress::{self, Curriculum, SkillProgress, UserProgress},
    state::AppState,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use std::collections::HashMap;

/// Tries for a fresh join code before giving up (31^8 codes: a collision is very rare).
const CODE_TRIES: usize = 8;

// ------------------------------------------------------------------ pupil side

#[derive(Deserialize)]
pub struct CodeReq {
    code: String,
    #[serde(default)]
    accept_privacy: Option<bool>,
}

#[derive(Serialize)]
pub struct PreviewClass {
    name: String,
    teacher: String,
}

#[derive(Serialize)]
pub struct PreviewOut {
    class: PreviewClass,
    privacy: L10n,
    shared: &'static [&'static str],
}

#[derive(Serialize)]
pub struct JoinOut {
    class: JoinedClassOut,
}

#[derive(Serialize)]
pub struct ClassesOut {
    classes: Vec<JoinedClassOut>,
}

#[derive(Serialize)]
pub struct MyAssignmentsOut {
    assignments: Vec<PupilAssignmentOut>,
    done_total: i64,
}

/// Every preview/join call counts (also invalid bodies and wrong codes): the brute-force guard.
fn check_join_limit(st: &AppState, user_id: i64) -> AppResult<()> {
    if st
        .class_join_limiter
        .check(&format!("class-join|{user_id}"))
    {
        Ok(())
    } else {
        Err(AppError::TooManyRequests(cl::TOO_MANY_JOINS.into()))
    }
}

/// Locks the caller and the class with that code, then applies the join rules.
/// Returns (class id, name, teacher username).
async fn locate_for_join(
    conn: &mut PgConnection,
    user_id: i64,
    code: &str,
) -> AppResult<(i64, String, String)> {
    lock_caller(&mut *conn, user_id).await?;
    let (id, teacher_id, name, teacher): (i64, i64, String, String) =
        sqlx::query_as(cl::FIND_CLASS_BY_CODE_SQL)
            .bind(code)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| AppError::not_found("no class with this code"))?;
    let (already_member, joined_count, pupils): (bool, i64, i64) =
        sqlx::query_as(cl::JOIN_STATE_SQL)
            .bind(id)
            .bind(user_id)
            .fetch_one(&mut *conn)
            .await?;
    cl::check_join(
        user_id,
        &cl::JoinState {
            teacher_id,
            already_member,
            joined_count,
            pupils,
        },
    )?;
    Ok((id, name, teacher))
}

pub async fn preview(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<ApiJson<CodeReq>, AppError>,
) -> AppResult<Json<PreviewOut>> {
    check_join_limit(&st, user.id)?;
    let ApiJson(req) = body?;
    let code = cl::normalize_code(&req.code)?;
    let mut tx = st.pool.begin().await?;
    let (_, name, teacher) = locate_for_join(&mut tx, user.id, &code).await?;
    tx.rollback().await?;
    Ok(Json(PreviewOut {
        class: PreviewClass { name, teacher },
        privacy: cl::privacy_text(),
        shared: cl::SHARED,
    }))
}

pub async fn join(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<ApiJson<CodeReq>, AppError>,
) -> AppResult<Response> {
    check_join_limit(&st, user.id)?;
    let ApiJson(req) = body?;
    let code = cl::normalize_code(&req.code)?;
    cl::check_privacy_accepted(req.accept_privacy)?;
    let mut tx = st.pool.begin().await?;
    let (id, name, teacher) = locate_for_join(&mut tx, user.id, &code).await?;
    let joined_at: DateTime<Utc> = sqlx::query_scalar(cl::INSERT_MEMBER_SQL)
        .bind(id)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    let class = JoinedClassOut {
        id,
        name,
        teacher,
        joined_at,
    };
    Ok((StatusCode::CREATED, Json(JoinOut { class })).into_response())
}

pub async fn my_classes(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<ClassesOut>> {
    let classes = sqlx::query_as(cl::MY_CLASSES_SQL)
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(ClassesOut { classes }))
}

pub async fn leave(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    let id = cl::parse_id(&id, "class")?;
    let n = sqlx::query(cl::LEAVE_SQL)
        .bind(id)
        .bind(user.id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(cl::class_not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn my_assignments(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<MyAssignmentsOut>> {
    let mut conn = st.pool.acquire().await?;
    let all = cl::my_assignments(&mut conn, user.id, false).await?;
    let done_total = all.iter().filter(|(_, s)| *s == cl::Status::Done).count() as i64;
    let mut assignments: Vec<PupilAssignmentOut> = all
        .iter()
        .filter(|(a, _)| a.closed_at.is_none())
        .map(|(a, s)| a.pupil_out(*s))
        .collect();
    cl::sort_pupil_assignments(&mut assignments);
    Ok(Json(MyAssignmentsOut {
        assignments,
        done_total,
    }))
}

// ------------------------------------------------------------------ teacher side

#[derive(Deserialize)]
pub struct NameReq {
    name: String,
}

#[derive(Serialize)]
pub struct ClassEnvelope {
    class: TeacherClassOut,
}

#[derive(Serialize)]
pub struct Limits {
    teacher_classes: i64,
    class_pupils: i64,
    open_assignments: i64,
}

#[derive(Serialize)]
pub struct TeacherClassesOut {
    classes: Vec<TeacherClassOut>,
    limits: Limits,
}

#[derive(Serialize)]
pub struct ClassViewOut {
    class: TeacherClassOut,
    pupils: Vec<PupilOut>,
}

fn check_class_writes(st: &AppState, user_id: i64) -> AppResult<()> {
    if st
        .class_write_limiter
        .check(&format!("class-write|{user_id}"))
    {
        Ok(())
    } else {
        Err(AppError::TooManyRequests(cl::TOO_MANY_CLASS_WRITES.into()))
    }
}

fn check_assignment_writes(st: &AppState, user_id: i64) -> AppResult<()> {
    if st
        .assignment_limiter
        .check(&format!("assignment|{user_id}"))
    {
        Ok(())
    } else {
        Err(AppError::TooManyRequests(
            cl::TOO_MANY_ASSIGNMENT_WRITES.into(),
        ))
    }
}

/// One class of the caller, or 404 (unknown and other teachers' classes alike).
async fn owned_class(conn: &mut PgConnection, class_id: i64, teacher: i64) -> AppResult<ClassRow> {
    let row: Option<ClassRow> = sqlx::query_as(cl::OWNED_CLASS_SQL)
        .bind(class_id)
        .bind(teacher)
        .fetch_optional(&mut *conn)
        .await?;
    cl::check_owner(row.as_ref().map(|r| r.teacher_id), teacher)?;
    row.ok_or_else(cl::class_not_found)
}

/// Locks one class of the caller for a write: 404 if not theirs, 409 if archived.
async fn lock_active_class(conn: &mut PgConnection, class_id: i64, teacher: i64) -> AppResult<()> {
    let archived: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(cl::LOCK_OWNED_CLASS_SQL)
        .bind(class_id)
        .bind(teacher)
        .fetch_optional(&mut *conn)
        .await?;
    let archived = archived.ok_or_else(cl::class_not_found)?;
    cl::check_active(archived)
}

pub async fn list_classes(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
) -> AppResult<Json<TeacherClassesOut>> {
    let rows: Vec<ClassRow> = sqlx::query_as(cl::TEACHER_CLASSES_SQL)
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(TeacherClassesOut {
        classes: rows.iter().map(ClassRow::to_out).collect(),
        limits: Limits {
            teacher_classes: cl::MAX_TEACHER_CLASSES,
            class_pupils: cl::MAX_CLASS_PUPILS,
            open_assignments: cl::MAX_OPEN_ASSIGNMENTS,
        },
    }))
}

pub async fn create_class(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    body: Result<ApiJson<NameReq>, AppError>,
) -> AppResult<Response> {
    check_class_writes(&st, user.id)?;
    let ApiJson(req) = body?;
    let name = cl::validate_class_name(&req.name)?;
    let mut tx = st.pool.begin().await?;
    lock_caller(&mut tx, user.id).await?;
    let active: i64 = sqlx::query_scalar(cl::ACTIVE_CLASS_COUNT_SQL)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await?;
    cl::Limit::TeacherClasses.check(active)?;
    let mut id = None;
    for _ in 0..CODE_TRIES {
        let code = cl::new_code(&mut rand::thread_rng());
        id = sqlx::query_scalar::<_, i64>(cl::INSERT_CLASS_SQL)
            .bind(user.id)
            .bind(&name)
            .bind(&code)
            .fetch_optional(&mut *tx)
            .await?;
        if id.is_some() {
            break;
        }
    }
    let id = id.ok_or_else(|| AppError::Internal(anyhow::anyhow!("no free join code")))?;
    let class = owned_class(&mut tx, id, user.id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ClassEnvelope {
            class: class.to_out(),
        }),
    )
        .into_response())
}

pub async fn class_view(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
) -> AppResult<Json<ClassViewOut>> {
    let id = cl::parse_id(&id, "class")?;
    let cur = progress::load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    let class = owned_class(&mut conn, id, user.id).await?;
    let pupils = if class.archived_at.is_some() {
        Vec::new()
    } else {
        load_pupils(&mut conn, id, &cur).await?
    };
    Ok(Json(ClassViewOut {
        class: class.to_out(),
        pupils,
    }))
}

/// The class's current members (sorted) and each one's progress.
async fn load_members(
    conn: &mut PgConnection,
    class_id: i64,
) -> AppResult<(Vec<MemberRow>, HashMap<i64, UserProgress>)> {
    type Row = (
        i64,
        String,
        i64,
        Option<NaiveDate>,
        DateTime<Utc>,
        Option<serde_json::Value>,
    );
    let rows: Vec<Row> = sqlx::query_as(cl::MEMBERS_SQL)
        .bind(class_id)
        .fetch_all(&mut *conn)
        .await?;
    let mut members: Vec<MemberRow> = rows
        .into_iter()
        .map(
            |(user_id, username, xp, last_active_date, joined_at, avatar)| MemberRow {
                user_id,
                username,
                xp,
                last_active_date,
                joined_at,
                avatar,
            },
        )
        .collect();
    cl::sort_members(&mut members);
    let mut progress: HashMap<i64, UserProgress> = members
        .iter()
        .map(|m| (m.user_id, UserProgress::default()))
        .collect();
    let rows: Vec<(i64, i32, i16)> = sqlx::query_as(cl::MEMBERS_PROGRESS_SQL)
        .bind(class_id)
        .fetch_all(&mut *conn)
        .await?;
    for (uid, skill, stars) in rows {
        if let Some(p) = progress.get_mut(&uid) {
            p.skills.insert(
                skill,
                SkillProgress {
                    stars,
                    ..SkillProgress::default()
                },
            );
        }
    }
    let rows: Vec<(i64, i32)> = sqlx::query_as(cl::MEMBERS_UNLOCKS_SQL)
        .bind(class_id)
        .fetch_all(&mut *conn)
        .await?;
    for (uid, world) in rows {
        if let Some(p) = progress.get_mut(&uid) {
            p.exam_worlds.insert(world);
        }
    }
    Ok((members, progress))
}

/// Members' answers per skill in the weak-skills window.
async fn load_answers(
    conn: &mut PgConnection,
    class_id: i64,
) -> AppResult<HashMap<i64, Vec<SkillAnswers>>> {
    let since = Utc::now() - Duration::days(cl::WEAK_DAYS);
    let rows: Vec<(i64, i32, i64, i64)> = sqlx::query_as(cl::MEMBERS_ANSWERS_SQL)
        .bind(class_id)
        .bind(since)
        .fetch_all(&mut *conn)
        .await?;
    let mut out: HashMap<i64, Vec<SkillAnswers>> = HashMap::new();
    for (uid, skill_id, answers, correct) in rows {
        out.entry(uid).or_default().push(SkillAnswers {
            skill_id,
            answers,
            correct,
        });
    }
    Ok(out)
}

fn skill_order(cur: &Curriculum) -> HashMap<i32, (usize, String)> {
    cur.skills
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id, (i, s.key.clone())))
        .collect()
}

async fn load_pupils(
    conn: &mut PgConnection,
    class_id: i64,
    cur: &Curriculum,
) -> AppResult<Vec<PupilOut>> {
    let (members, progress) = load_members(conn, class_id).await?;
    let (start, end) = leaderboard::week_bounds(Utc::now());
    let week: HashMap<i64, i64> = sqlx::query_as::<_, (i64, i64)>(cl::MEMBERS_WEEK_SESSIONS_SQL)
        .bind(class_id)
        .bind(start)
        .bind(end)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
    let answers = load_answers(conn, class_id).await?;
    let order = skill_order(cur);
    let empty = UserProgress::default();
    Ok(members
        .iter()
        .map(|m| {
            let weak = cl::weak_skills(
                answers.get(&m.user_id).map(Vec::as_slice).unwrap_or(&[]),
                &order,
            );
            cl::pupil_out(
                m,
                progress.get(&m.user_id).unwrap_or(&empty),
                cur,
                week.get(&m.user_id).copied().unwrap_or(0),
                weak,
            )
        })
        .collect())
}

pub async fn rename_class(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
    body: Result<ApiJson<NameReq>, AppError>,
) -> AppResult<Json<ClassEnvelope>> {
    check_class_writes(&st, user.id)?;
    let ApiJson(req) = body?;
    let name = cl::validate_class_name(&req.name)?;
    let id = cl::parse_id(&id, "class")?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    sqlx::query(cl::RENAME_CLASS_SQL)
        .bind(id)
        .bind(user.id)
        .bind(&name)
        .execute(&mut *tx)
        .await?;
    let class = owned_class(&mut tx, id, user.id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope {
        class: class.to_out(),
    }))
}

pub async fn new_code(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
) -> AppResult<Json<ClassEnvelope>> {
    check_class_writes(&st, user.id)?;
    let id = cl::parse_id(&id, "class")?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    let mut done = false;
    for _ in 0..CODE_TRIES {
        let code = cl::new_code(&mut rand::thread_rng());
        // A concurrent insert of the same code fails the unique index: abort, never 500 silently.
        let n = sqlx::query(cl::NEW_CODE_SQL)
            .bind(id)
            .bind(user.id)
            .bind(&code)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if n == 1 {
            done = true;
            break;
        }
    }
    if !done {
        return Err(AppError::Internal(anyhow::anyhow!("no free join code")));
    }
    let class = owned_class(&mut tx, id, user.id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope {
        class: class.to_out(),
    }))
}

pub async fn archive_class(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
) -> AppResult<Json<ClassEnvelope>> {
    check_class_writes(&st, user.id)?;
    let id = cl::parse_id(&id, "class")?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    for sql in cl::ARCHIVE_CLASS_SQL {
        sqlx::query(sql)
            .bind(id)
            .bind(user.id)
            .execute(&mut *tx)
            .await?;
    }
    let class = owned_class(&mut tx, id, user.id).await?;
    tx.commit().await?;
    Ok(Json(ClassEnvelope {
        class: class.to_out(),
    }))
}

pub async fn remove_pupil(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path((id, username)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    check_class_writes(&st, user.id)?;
    let id = cl::parse_id(&id, "class")?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    let n = sqlx::query(cl::REMOVE_PUPIL_SQL)
        .bind(id)
        .bind(&username)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("pupil not found in this class"));
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct SkillOverview {
    skill_id: i32,
    skill_key: String,
    title: L10n,
    stars: [i64; 4],
    accuracy: Option<f64>,
    answers: i64,
}

#[derive(Serialize)]
pub struct WorldOverviewOut {
    world_key: String,
    title: L10n,
    pupils: i64,
    skills: Vec<SkillOverview>,
}

pub async fn world_overview(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path((id, world_key)): Path<(String, String)>,
) -> AppResult<Json<WorldOverviewOut>> {
    let id = cl::parse_id(&id, "class")?;
    let cur = progress::load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    owned_class(&mut conn, id, user.id).await?;
    let world = cur
        .worlds
        .iter()
        .find(|w| w.key == world_key)
        .ok_or_else(|| AppError::not_found("world not found"))?;
    let (members, progress) = load_members(&mut conn, id).await?;
    let answers = load_answers(&mut conn, id).await?;
    let mut per_skill: HashMap<i32, (i64, i64)> = HashMap::new();
    for rows in answers.values() {
        for r in rows {
            let e = per_skill.entry(r.skill_id).or_default();
            e.0 += r.answers;
            e.1 += r.correct;
        }
    }
    let skills = cur
        .skills
        .iter()
        .filter(|s| s.world_id == world.id)
        .map(|s| {
            let (answers, correct) = per_skill.get(&s.id).copied().unwrap_or((0, 0));
            SkillOverview {
                skill_id: s.id,
                skill_key: s.key.clone(),
                title: s.title.0.clone(),
                stars: cl::star_histogram(s.id, progress.values()),
                accuracy: (answers > 0).then(|| cl::round2(correct as f64 / answers as f64)),
                answers,
            }
        })
        .collect();
    Ok(Json(WorldOverviewOut {
        world_key: world.key.clone(),
        title: world.title.0.clone(),
        pupils: members.len() as i64,
        skills,
    }))
}

/// Status of every current member for each assignment.
async fn with_statuses(
    conn: &mut PgConnection,
    class_id: i64,
    cur: &Curriculum,
    rows: &[AssignmentRow],
) -> AppResult<Vec<TeacherAssignmentOut>> {
    let (members, progress) = load_members(conn, class_id).await?;
    let mut facts: HashMap<i64, PupilFacts> = members
        .iter()
        .map(|m| {
            let p = progress.get(&m.user_id).cloned().unwrap_or_default();
            let f = PupilFacts {
                passed_worlds: p.exam_worlds.clone(),
                completed_worlds: cl::completed_worlds(cur, p.skills),
                ..PupilFacts::default()
            };
            (m.user_id, f)
        })
        .collect();
    if let Some(since) = rows.iter().map(|a| a.created_at).min() {
        let skills: Vec<i32> = rows.iter().filter_map(|a| a.skill_id).collect();
        let worlds: Vec<i32> = rows
            .iter()
            .filter(|a| a.skill_id.is_none())
            .map(|a| a.world_id)
            .collect();
        if !skills.is_empty() {
            type Row = (i64, i32, DateTime<Utc>, Option<DateTime<Utc>>, Option<i16>);
            let practice: Vec<Row> = sqlx::query_as(cl::MEMBERS_PRACTICE_SQL)
                .bind(class_id)
                .bind(&skills)
                .bind(since)
                .fetch_all(&mut *conn)
                .await?;
            for (uid, skill_id, started_at, finished_at, stars) in practice {
                if let Some(f) = facts.get_mut(&uid) {
                    f.practice.push(cl::PracticeAttempt {
                        skill_id,
                        started_at,
                        finished_at,
                        stars,
                    });
                }
            }
        }
        if !worlds.is_empty() {
            let exams: Vec<(i64, i32, DateTime<Utc>)> = sqlx::query_as(cl::MEMBERS_EXAMS_SQL)
                .bind(class_id)
                .bind(&worlds)
                .bind(since)
                .fetch_all(&mut *conn)
                .await?;
            for (uid, world_id, started_at) in exams {
                if let Some(f) = facts.get_mut(&uid) {
                    f.exams.push(cl::ExamAttempt {
                        world_id,
                        started_at,
                    });
                }
            }
        }
    }
    let empty = PupilFacts::default();
    Ok(rows
        .iter()
        .map(|a| {
            let pupils = members
                .iter()
                .map(|m| PupilStatus {
                    username: m.username.clone(),
                    status: cl::status(
                        a.target(),
                        a.created_at,
                        facts.get(&m.user_id).unwrap_or(&empty),
                    ),
                })
                .collect();
            a.teacher_out(pupils)
        })
        .collect())
}

#[derive(Serialize)]
pub struct AssignmentsOut {
    assignments: Vec<TeacherAssignmentOut>,
}

#[derive(Serialize)]
pub struct AssignmentEnvelope {
    assignment: TeacherAssignmentOut,
}

pub async fn list_assignments(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
) -> AppResult<Json<AssignmentsOut>> {
    let id = cl::parse_id(&id, "class")?;
    let cur = progress::load_curriculum(&st.pool).await?;
    let mut conn = st.pool.acquire().await?;
    owned_class(&mut conn, id, user.id).await?;
    let mut rows: Vec<AssignmentRow> = sqlx::query_as(cl::TEACHER_ASSIGNMENTS_SQL)
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    cl::sort_teacher_assignments(&mut rows);
    let assignments = with_statuses(&mut conn, id, &cur, &rows).await?;
    Ok(Json(AssignmentsOut { assignments }))
}

#[derive(Deserialize)]
pub struct AssignmentReq {
    #[serde(default)]
    skill_key: Option<String>,
    #[serde(default)]
    exam_world_key: Option<String>,
    #[serde(default)]
    due_date: Option<String>,
}

/// (skill id, world id) columns of a new assignment, from the validated keys.
fn resolve_target(cur: &Curriculum, t: &cl::TargetKey) -> AppResult<(Option<i32>, Option<i32>)> {
    match t {
        cl::TargetKey::Skill(k) => cur
            .skills
            .iter()
            .find(|s| &s.key == k)
            .map(|s| (Some(s.id), None))
            .ok_or_else(|| AppError::validation("unknown skill_key")),
        cl::TargetKey::Exam(k) => cur
            .worlds
            .iter()
            .find(|w| &w.key == k)
            .map(|w| (None, Some(w.id)))
            .ok_or_else(|| AppError::validation("unknown exam_world_key")),
    }
}

async fn one_assignment(
    conn: &mut PgConnection,
    class_id: i64,
    assignment_id: i64,
) -> AppResult<AssignmentRow> {
    sqlx::query_as(cl::ONE_ASSIGNMENT_SQL)
        .bind(class_id)
        .bind(assignment_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| AppError::not_found("assignment not found"))
}

pub async fn create_assignment(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path(id): Path<String>,
    body: Result<ApiJson<AssignmentReq>, AppError>,
) -> AppResult<Response> {
    check_assignment_writes(&st, user.id)?;
    let ApiJson(req) = body?;
    let target = cl::target_key(req.skill_key, req.exam_world_key)?;
    let due = cl::parse_due_date(req.due_date.as_deref(), crate::daily::day_of(Utc::now()))?;
    let cur = progress::load_curriculum(&st.pool).await?;
    let (skill_id, world_id) = resolve_target(&cur, &target)?;
    let id = cl::parse_id(&id, "class")?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    let (open, same): (i64, i64) = sqlx::query_as(cl::OPEN_ASSIGNMENT_STATE_SQL)
        .bind(id)
        .bind(skill_id)
        .bind(world_id)
        .fetch_one(&mut *tx)
        .await?;
    if same > 0 {
        return Err(AppError::AssignmentExists);
    }
    cl::Limit::OpenAssignments.check(open)?;
    let aid: i64 = sqlx::query_scalar(cl::INSERT_ASSIGNMENT_SQL)
        .bind(id)
        .bind(skill_id)
        .bind(world_id)
        .bind(due)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    let mut conn = st.pool.acquire().await?;
    let row = one_assignment(&mut conn, id, aid).await?;
    let assignment = with_statuses(&mut conn, id, &cur, std::slice::from_ref(&row))
        .await?
        .remove(0);
    Ok((StatusCode::CREATED, Json(AssignmentEnvelope { assignment })).into_response())
}

pub async fn close_assignment(
    State(st): State<AppState>,
    TeacherUser(user): TeacherUser,
    Path((id, assignment_id)): Path<(String, String)>,
) -> AppResult<Json<AssignmentEnvelope>> {
    check_assignment_writes(&st, user.id)?;
    let id = cl::parse_id(&id, "class")?;
    let aid = cl::parse_id(&assignment_id, "assignment")?;
    let cur = progress::load_curriculum(&st.pool).await?;
    let mut tx = st.pool.begin().await?;
    lock_active_class(&mut tx, id, user.id).await?;
    let row = one_assignment(&mut tx, id, aid).await?;
    if row.closed_at.is_some() {
        return Err(AppError::AssignmentClosed);
    }
    sqlx::query(cl::CLOSE_ASSIGNMENT_SQL)
        .bind(id)
        .bind(aid)
        .execute(&mut *tx)
        .await?;
    let row = one_assignment(&mut tx, id, aid).await?;
    let assignment = with_statuses(&mut tx, id, &cur, std::slice::from_ref(&row))
        .await?
        .remove(0);
    tx.commit().await?;
    Ok(Json(AssignmentEnvelope { assignment }))
}

// ------------------------------------------------------------------ admin

#[derive(Serialize)]
pub struct TeacherOut {
    username: String,
    teacher_since: Option<String>,
    classes: i64,
}

#[derive(Serialize)]
pub struct TeachersOut {
    teachers: Vec<TeacherOut>,
}

#[derive(Serialize)]
pub struct TeacherEnvelope {
    teacher: TeacherOut,
}

pub async fn admin_teachers(
    State(st): State<AppState>,
    AdminUser(_): AdminUser,
) -> AppResult<Json<TeachersOut>> {
    let rows: Vec<(String, Option<DateTime<Utc>>, i64)> =
        sqlx::query_as(cl::TEACHERS_SQL).fetch_all(&st.pool).await?;
    Ok(Json(TeachersOut {
        teachers: rows
            .into_iter()
            .map(|(username, since, classes)| TeacherOut {
                username,
                teacher_since: since.map(cl::rfc3339),
                classes,
            })
            .collect(),
    }))
}

fn user_not_found() -> AppError {
    AppError::not_found("user not found")
}

pub async fn admin_grant(
    State(st): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(username): Path<String>,
) -> AppResult<Json<TeacherEnvelope>> {
    super::validate_username(&username).map_err(|_| user_not_found())?;
    let mut tx = st.pool.begin().await?;
    let (id, username, since): (i64, String, Option<DateTime<Utc>>) =
        sqlx::query_as(cl::GRANT_TEACHER_SQL)
            .bind(&username)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(user_not_found)?;
    let classes: i64 = sqlx::query_scalar(cl::TEACHER_CLASS_COUNT_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(by = %admin.username, teacher = %username, "teacher granted");
    Ok(Json(TeacherEnvelope {
        teacher: TeacherOut {
            username,
            teacher_since: since.map(cl::rfc3339),
            classes,
        },
    }))
}

pub async fn admin_revoke(
    State(st): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(username): Path<String>,
) -> AppResult<StatusCode> {
    super::validate_username(&username).map_err(|_| user_not_found())?;
    let mut tx = st.pool.begin().await?;
    let id: i64 = sqlx::query_scalar(cl::REVOKE_TEACHER_SQL)
        .bind(&username)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(user_not_found)?;
    for sql in cl::ARCHIVE_ALL_SQL {
        sqlx::query(sql).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    tracing::info!(by = %admin.username, teacher = %username, "teacher revoked");
    Ok(StatusCode::NO_CONTENT)
}
