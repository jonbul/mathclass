//! "Your data" (cycle 15): delete my account and download my data.
//!
//! Deletion runs every statement of `DELETE_ACCOUNT_SQL` in one transaction (after locking the
//! user row). A test parses every migration and fails if a table referencing `users` (or a
//! table whose rows are deleted here) is not covered, so a new table can't be forgotten.
//! The export only reads the caller's own rows; other users appear by username only.

use crate::{
    error::{AppError, AppResult},
    game,
    models::User,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{PgPool, Postgres, Transaction};
use std::time::Duration;

/// `DELETE /api/me`: attempts per user and window (every call counts).
pub const DELETE_ATTEMPTS: usize = 5;
pub const DELETE_WINDOW: Duration = Duration::from_secs(15 * 60);
/// `GET /api/me/export`: downloads per user and window.
pub const EXPORTS: usize = 10;
pub const EXPORT_WINDOW: Duration = Duration::from_secs(10 * 60);

/// Subquery: every duel the user took part in (either side).
macro_rules! my_duels {
    () => {
        "(SELECT id FROM duels WHERE challenger_id = $1 OR challenged_id = $1)"
    };
}

/// Every statement of an account deletion, in order (each binds only `$1` = the user id).
/// Children before parents, so nothing relies on `ON DELETE CASCADE`. Duels of the user are
/// removed whole (both players' plays, answers and reactions): the opponent keeps no entry.
pub const DELETE_ACCOUNT_SQL: &[&str] = &[
    // Cycle 33: the user's memberships, and every class they teach (with its assignments and
    // the other pupils' memberships).
    "DELETE FROM class_members WHERE user_id = $1 OR class_id IN \
     (SELECT id FROM classes WHERE teacher_id = $1)",
    "DELETE FROM class_assignments WHERE class_id IN \
     (SELECT id FROM classes WHERE teacher_id = $1)",
    "DELETE FROM classes WHERE teacher_id = $1",
    concat!(
        "DELETE FROM duel_reactions WHERE duel_id IN ",
        my_duels!(),
        " OR user_id = $1"
    ),
    concat!(
        "DELETE FROM duel_answers WHERE duel_id IN ",
        my_duels!(),
        " OR user_id = $1 OR question_id IN (SELECT id FROM duel_questions WHERE duel_id IN ",
        my_duels!(),
        ")"
    ),
    concat!(
        "DELETE FROM duel_plays WHERE duel_id IN ",
        my_duels!(),
        " OR user_id = $1"
    ),
    concat!("DELETE FROM duel_questions WHERE duel_id IN ", my_duels!()),
    "DELETE FROM duels WHERE challenger_id = $1 OR challenged_id = $1",
    // Cycle 51: the user's places in live matches (the matches themselves name nobody).
    "DELETE FROM live_match_players WHERE user_id = $1",
    "DELETE FROM friend_requests WHERE from_user_id = $1 OR to_user_id = $1",
    "DELETE FROM friendships WHERE user_a = $1 OR user_b = $1",
    "DELETE FROM xp_events WHERE user_id = $1",
    // Cycle 36: weekly goal history (the goal and shields live on the user row).
    "DELETE FROM weekly_goals WHERE user_id = $1",
    "DELETE FROM daily_questions WHERE challenge_id IN \
     (SELECT id FROM daily_challenges WHERE user_id = $1)",
    "DELETE FROM daily_challenges WHERE user_id = $1",
    "DELETE FROM world_unlocks WHERE user_id = $1",
    "DELETE FROM exam_questions WHERE exam_id IN (SELECT id FROM world_exams WHERE user_id = $1)",
    "DELETE FROM world_exams WHERE user_id = $1",
    "DELETE FROM mistake_fixes WHERE user_id = $1",
    // Cycle 41: offline packs, their sessions and stored questions (before the practice
    // sessions they were credited to).
    "DELETE FROM offline_questions WHERE offline_session_id IN \
     (SELECT id FROM offline_sessions WHERE user_id = $1)",
    "DELETE FROM offline_sessions WHERE user_id = $1 OR pack_id IN \
     (SELECT id FROM offline_packs WHERE user_id = $1)",
    "DELETE FROM offline_packs WHERE user_id = $1",
    "DELETE FROM session_questions WHERE session_id IN \
     (SELECT id FROM practice_sessions WHERE user_id = $1)",
    "DELETE FROM practice_sessions WHERE user_id = $1",
    "DELETE FROM skill_progress WHERE user_id = $1",
    "DELETE FROM lesson_views WHERE user_id = $1",
    "DELETE FROM content_update_seen WHERE user_id = $1",
    "DELETE FROM content_opened WHERE user_id = $1",
    "DELETE FROM user_badges WHERE user_id = $1",
    // Cycle 40: announced cosmetic unlocks (the avatar itself lives on the user row).
    "DELETE FROM user_cosmetics WHERE user_id = $1",
    "UPDATE suggestions SET reviewed_by = NULL WHERE reviewed_by = $1",
    "DELETE FROM suggestions WHERE user_id = $1",
    "DELETE FROM auth_sessions WHERE user_id = $1",
    "DELETE FROM users WHERE id = $1",
];

/// Locks the user row first: concurrent writes of this user (which take a key-share lock on
/// the row through their foreign keys) wait, then fail, so nothing is left behind.
pub const LOCK_USER_SQL: &str = crate::auth::LOCK_CALLER_SQL;

/// The admin account can never be deleted (403 `admin_cannot_delete`).
pub fn check_deletable(user: &User) -> AppResult<()> {
    if user.is_admin {
        return Err(AppError::AdminCannotDelete);
    }
    Ok(())
}

/// `confirm` must be the username, compared case-insensitively (usernames are unique that way),
/// without trimming.
pub fn confirm_matches(confirm: &str, username: &str) -> bool {
    confirm.to_lowercase() == username.to_lowercase()
}

/// Delete the user and all their data inside `tx` (the caller commits).
pub async fn delete_account(tx: &mut Transaction<'_, Postgres>, user_id: i64) -> AppResult<()> {
    let locked: Option<i64> = sqlx::query_scalar(LOCK_USER_SQL)
        .bind(user_id)
        .fetch_optional(&mut **tx)
        .await?;
    if locked.is_none() {
        // Deleted concurrently (e.g. a second click): the session is gone too.
        return Err(AppError::Unauthorized);
    }
    for sql in DELETE_ACCOUNT_SQL {
        sqlx::query(sql).bind(user_id).execute(&mut **tx).await?;
    }
    Ok(())
}

// ------------------------------------------------------------------ inactive accounts

/// Accounts nobody has used for this long are deleted (cycle 57; the privacy note says so).
pub const INACTIVE_MONTHS: i32 = 24;

/// One inactive account, locked: last logged in and last played before the limit, not logged in
/// now (`$1` months). Never an administrator.
pub const INACTIVE_SQL: &str = "SELECT u.id FROM users u
     WHERE NOT u.is_admin
       AND u.last_login_at < now() - make_interval(months => $1)
       AND (u.last_active_date IS NULL
            OR u.last_active_date < (now() - make_interval(months => $1))::DATE)
       AND NOT EXISTS (SELECT 1 FROM auth_sessions s WHERE s.user_id = u.id
                       AND s.expires_at > now())
     ORDER BY u.id LIMIT 1 FOR UPDATE SKIP LOCKED";

/// Hourly: deletes inactive accounts like their owner would, each in its own transaction.
pub async fn purge_inactive(pool: &PgPool) -> AppResult<u64> {
    let mut n = 0;
    // A limit per run, so a mistake in a clock can't empty the database at once.
    while n < 20 {
        let mut tx = pool.begin().await?;
        let Some(id) = sqlx::query_scalar::<_, i64>(INACTIVE_SQL)
            .bind(INACTIVE_MONTHS)
            .fetch_optional(&mut *tx)
            .await?
        else {
            break;
        };
        delete_account(&mut tx, id).await?;
        tx.commit().await?;
        n += 1;
    }
    Ok(n)
}

// ------------------------------------------------------------------ export

/// `Content-Disposition` file name: `mathclass-<username>-<YYYY-MM-DD>.json` (usernames are
/// `[A-Za-z0-9_]`, anything else is replaced so the header stays valid).
pub fn export_filename(username: &str, day: NaiveDate) -> String {
    let safe: String = username
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("mathclass-{safe}-{}.json", day.format("%Y-%m-%d"))
}

#[derive(Serialize)]
pub struct Export {
    format: &'static str,
    version: u32,
    exported_at: DateTime<Utc>,
    profile: Profile,
    login_sessions: Vec<LoginSession>,
    progress: Vec<Progress>,
    lessons_seen: Vec<LessonSeen>,
    world_unlocks: Vec<WorldUnlock>,
    badges: Vec<Badge>,
    sessions: Sessions,
    xp_history: Vec<XpEvent>,
    friends: Vec<Friend>,
    friend_requests: FriendRequests,
    duels: Vec<DuelOut>,
    exams: Vec<Exam>,
    daily_challenges: Vec<Daily>,
    suggestions: Vec<Suggestion>,
    /// Since cycle 16: every topic fix ("Fix my mistakes"), oldest first.
    mistakes_fixed: Vec<MistakeFix>,
    /// Since cycle 24: notices seen and new worlds/skills opened, oldest first.
    content_updates: ContentUpdates,
    /// Since cycle 33: classes joined, their assignments (own status), classes taught (counts).
    classes: Classes,
    /// Since cycle 36: weekly goal, shields, notice and every stored week, oldest first.
    weekly_goals: crate::weekly::ExportOut,
    /// Since cycle 40: the effective avatar and the recorded unlocks, oldest first.
    avatar: AvatarExport,
    /// Since cycle 41: every stored offline session, oldest first.
    offline_sessions: Vec<OfflineSessionExport>,
    /// Since cycle 51: every finished live match (own result only), oldest first.
    live_matches: Vec<LiveMatchExport>,
}

/// Cycle 51: one finished live match of the caller; the other players never appear.
#[derive(Serialize, sqlx::FromRow)]
struct LiveMatchExport {
    started_at: DateTime<Utc>,
    finished_at: DateTime<Utc>,
    skill_keys: Vec<String>,
    questions: i32,
    rounds_played: i32,
    pace: String,
    sudden_death: bool,
    players: i64,
    score: i32,
    position: Option<i32>,
    winner: bool,
}

#[derive(Serialize)]
struct AvatarExport {
    avatar: crate::avatar::Avatar,
    /// Nothing stored: the id-derived default.
    is_default: bool,
    unlocked: Vec<CosmeticUnlock>,
}

#[derive(Serialize, sqlx::FromRow)]
struct CosmeticUnlock {
    id: String,
    announced_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct Classes {
    joined: Vec<JoinedClass>,
    assignments: Vec<ClassAssignment>,
    teaching: Vec<TaughtClass>,
}

#[derive(Serialize, sqlx::FromRow)]
struct JoinedClass {
    name: String,
    teacher: String,
    joined_at: DateTime<Utc>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct ClassAssignment {
    class_name: String,
    kind: &'static str,
    skill_key: Option<String>,
    world_key: String,
    due_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    closed_at: Option<DateTime<Utc>>,
    status: crate::classroom::Status,
}

#[derive(Serialize, sqlx::FromRow)]
struct TaughtClass {
    name: String,
    created_at: DateTime<Utc>,
    archived_at: Option<DateTime<Utc>>,
    pupils: i64,
    assignments: i64,
}

#[derive(Serialize)]
struct ContentUpdates {
    seen: Vec<UpdateSeen>,
    opened: Vec<ContentOpened>,
}

#[derive(Serialize, sqlx::FromRow)]
struct UpdateSeen {
    id: String,
    seen_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct ContentOpened {
    kind: String,
    key: String,
    opened_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct MistakeFix {
    skill_key: String,
    /// `None` = the skill's "other mistakes" topic (stored as '').
    code: Option<String>,
    fixed_at: DateTime<Utc>,
}

/// The caller's profile, built from the `User` row: never the password hash.
#[derive(Serialize, Debug, PartialEq)]
pub struct Profile {
    id: i64,
    username: String,
    email: String,
    is_admin: bool,
    locale: String,
    theme: String,
    learn_view: Option<String>,
    show_on_leaderboard: bool,
    xp: i64,
    level: i64,
    streak_days: i32,
    last_active_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    is_teacher: bool,
    /// Cycle 57: what they said about their age, and when a parent gave permission.
    age_group: Option<String>,
    age_confirmed_at: Option<DateTime<Utc>>,
    parent_consent_at: Option<DateTime<Utc>>,
    last_login_at: DateTime<Utc>,
}

impl Profile {
    pub fn from_user(u: &User) -> Self {
        Profile {
            id: u.id,
            username: u.username.clone(),
            email: u.email.clone(),
            is_admin: u.is_admin,
            locale: u.locale.clone(),
            theme: u.theme.clone(),
            learn_view: u.learn_view.clone(),
            show_on_leaderboard: u.show_on_leaderboard,
            xp: u.xp,
            level: game::level_for_xp(u.xp),
            streak_days: u.current_streak(),
            last_active_date: u.last_active_date,
            created_at: u.created_at,
            is_teacher: u.is_teacher,
            age_group: u.age_group.clone(),
            age_confirmed_at: u.age_confirmed_at,
            parent_consent_at: u.parent_consent_at,
            last_login_at: u.last_login_at,
        }
    }
}

#[derive(Serialize, sqlx::FromRow)]
struct LoginSession {
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Progress {
    skill_key: String,
    world_key: String,
    stars: i16,
    best_score: i32,
    best_time_ms: Option<i64>,
    updated_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct LessonSeen {
    skill_key: String,
    seen_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct WorldUnlock {
    world_key: String,
    unlocked_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Badge {
    key: String,
    earned_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct Sessions {
    total: i64,
    finished: i64,
    answered: i64,
    correct: i64,
    list: Vec<SessionSummary>,
}

#[derive(Serialize, sqlx::FromRow)]
struct SessionSummary {
    skill_key: String,
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    total: i32,
    correct_count: Option<i32>,
    stars: Option<i16>,
    xp_gained: Option<i32>,
    /// `practice` | `mistakes` (since cycle 16).
    kind: String,
    /// Credited from an offline pack (since cycle 41).
    offline: bool,
}

/// Cycle 41: one offline session issued to the caller (still stored).
#[derive(Serialize, sqlx::FromRow)]
struct OfflineSessionExport {
    skill_key: String,
    issued_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    synced_at: Option<DateTime<Utc>>,
    credited_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, sqlx::FromRow)]
struct XpEvent {
    amount: i64,
    source: String,
    created_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Friend {
    username: String,
    since: DateTime<Utc>,
}

#[derive(Serialize)]
struct FriendRequests {
    sent: Vec<FriendRequest>,
    received: Vec<FriendRequest>,
}

#[derive(Serialize, sqlx::FromRow)]
struct FriendRequest {
    username: String,
    created_at: DateTime<Utc>,
}

/// One duel row as read from the DB (the opponent's play is already blanked by the SQL unless
/// the duel is finished; `duel_out` checks again).
#[derive(sqlx::FromRow, Clone)]
pub struct DuelRow {
    skill_key: String,
    i_challenged: bool,
    opponent: String,
    status: String,
    end_reason: Option<String>,
    result: Option<String>,
    created_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    total: i32,
    my_started_at: Option<DateTime<Utc>>,
    my_finished_at: Option<DateTime<Utc>>,
    my_correct: Option<i32>,
    my_duration_ms: Option<i64>,
    opp_played: bool,
    opp_correct: Option<i32>,
    opp_duration_ms: Option<i64>,
    my_reaction: Option<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct DuelOut {
    skill_key: String,
    role: &'static str,
    opponent: String,
    status: String,
    end_reason: Option<String>,
    outcome: Option<&'static str>,
    created_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    total: i32,
    my_play: Option<MyPlay>,
    opponent_play: Option<OpponentPlay>,
    my_reaction: Option<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct MyPlay {
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    correct_count: Option<i32>,
    duration_ms: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct OpponentPlay {
    correct_count: Option<i32>,
    duration_ms: Option<i64>,
}

/// Result privacy: the opponent's play and the outcome only once the duel is `finished`.
pub fn duel_out(r: DuelRow) -> DuelOut {
    let finished = r.status == "finished";
    let role = if r.i_challenged {
        "challenger"
    } else {
        "challenged"
    };
    let outcome = match (finished, r.result.as_deref()) {
        (true, Some("draw")) => Some("draw"),
        (true, Some(winner)) if winner == role => Some("won"),
        (true, Some(_)) => Some("lost"),
        _ => None,
    };
    DuelOut {
        skill_key: r.skill_key,
        role,
        opponent: r.opponent,
        status: r.status,
        end_reason: r.end_reason,
        outcome,
        created_at: r.created_at,
        ended_at: r.ended_at,
        total: r.total,
        my_play: r.my_started_at.map(|started_at| MyPlay {
            started_at,
            finished_at: r.my_finished_at,
            correct_count: r.my_correct,
            duration_ms: r.my_duration_ms,
        }),
        opponent_play: (finished && r.opp_played).then_some(OpponentPlay {
            correct_count: r.opp_correct,
            duration_ms: r.opp_duration_ms,
        }),
        my_reaction: r.my_reaction,
    }
}

#[derive(Serialize, sqlx::FromRow)]
struct Exam {
    world_key: String,
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    total: i32,
    correct_count: Option<i32>,
    passed: Option<bool>,
    expired: bool,
    review: bool,
}

#[derive(Serialize, sqlx::FromRow)]
struct Daily {
    day: NaiveDate,
    started_at: DateTime<Utc>,
    finished_at: Option<DateTime<Utc>>,
    total: i32,
    correct_count: Option<i32>,
    completed: bool,
    expired: bool,
    xp_gained: Option<i32>,
}

#[derive(Serialize, sqlx::FromRow)]
struct Suggestion {
    text: String,
    locale: String,
    status: String,
    reason: Option<String>,
    created_at: DateTime<Utc>,
    reviewed_at: Option<DateTime<Utc>>,
    applied_at: Option<DateTime<Utc>>,
    applied_version: Option<String>,
}

// Every export query binds only `$1` = the caller's id. Other users are joined as `o` and only
// `o.username` is read (a test checks it).
const EXPORT_LOGIN_SESSIONS_SQL: &str = "SELECT created_at, expires_at FROM auth_sessions
     WHERE user_id = $1 AND expires_at > now() ORDER BY created_at";
const EXPORT_PROGRESS_SQL: &str = "SELECT s.key AS skill_key, w.key AS world_key, p.stars,
            p.best_score, p.best_time_ms, p.updated_at
     FROM skill_progress p JOIN skills s ON s.id = p.skill_id JOIN worlds w ON w.id = s.world_id
     WHERE p.user_id = $1 ORDER BY w.ord, s.ord";
const EXPORT_LESSONS_SQL: &str = "SELECT s.key AS skill_key, v.seen_at
     FROM lesson_views v JOIN skills s ON s.id = v.skill_id
     WHERE v.user_id = $1 ORDER BY v.seen_at, s.key";
const EXPORT_UNLOCKS_SQL: &str = "SELECT w.key AS world_key, u.unlocked_at
     FROM world_unlocks u JOIN worlds w ON w.id = u.world_id
     WHERE u.user_id = $1 ORDER BY u.unlocked_at, w.key";
const EXPORT_BADGES_SQL: &str = "SELECT badge_key AS key, earned_at FROM user_badges
     WHERE user_id = $1 ORDER BY earned_at, badge_key";
const EXPORT_SESSION_COUNTS_SQL: &str = "SELECT COUNT(*),
            COUNT(*) FILTER (WHERE finished_at IS NOT NULL)
     FROM practice_sessions WHERE user_id = $1";
const EXPORT_ANSWER_COUNTS_SQL: &str = "SELECT COUNT(*), COUNT(*) FILTER (WHERE q.correct)
     FROM session_questions q JOIN practice_sessions ps ON ps.id = q.session_id
     WHERE ps.user_id = $1 AND q.user_answer IS NOT NULL";
const EXPORT_SESSIONS_SQL: &str = "SELECT s.key AS skill_key, ps.created_at AS started_at,
            ps.finished_at, ps.total, ps.correct_count, ps.stars, ps.xp_gained, ps.kind,
            ps.offline
     FROM practice_sessions ps JOIN skills s ON s.id = ps.skill_id
     WHERE ps.user_id = $1 ORDER BY ps.created_at, ps.id";
const EXPORT_XP_SQL: &str = "SELECT amount,
            CASE WHEN session_id IS NOT NULL THEN 'practice'
                 WHEN daily_challenge_id IS NOT NULL THEN 'daily'
                 WHEN weekly_goal_week IS NOT NULL THEN 'weekly_goal'
                 ELSE 'other' END AS source,
            created_at
     FROM xp_events WHERE user_id = $1 ORDER BY created_at, id";
const EXPORT_FRIENDS_SQL: &str = "SELECT o.username, f.created_at AS since
     FROM friendships f
     JOIN users o ON o.id = CASE WHEN f.user_a = $1 THEN f.user_b ELSE f.user_a END
     WHERE f.user_a = $1 OR f.user_b = $1 ORDER BY f.created_at, o.username";
const EXPORT_SENT_REQUESTS_SQL: &str = "SELECT o.username, r.created_at
     FROM friend_requests r JOIN users o ON o.id = r.to_user_id
     WHERE r.from_user_id = $1 ORDER BY r.created_at, r.id";
const EXPORT_RECEIVED_REQUESTS_SQL: &str = "SELECT o.username, r.created_at
     FROM friend_requests r JOIN users o ON o.id = r.from_user_id
     WHERE r.to_user_id = $1 ORDER BY r.created_at, r.id";
const EXPORT_DUELS_SQL: &str = "SELECT s.key AS skill_key, (d.challenger_id = $1) AS i_challenged,
            o.username AS opponent, d.status, d.end_reason,
            CASE WHEN d.status = 'finished' THEN d.result END AS result,
            d.created_at, d.ended_at, d.total,
            mp.started_at AS my_started_at, mp.finished_at AS my_finished_at,
            mp.correct_count AS my_correct, mp.duration_ms AS my_duration_ms,
            (d.status = 'finished' AND op.duel_id IS NOT NULL) AS opp_played,
            CASE WHEN d.status = 'finished' THEN op.correct_count END AS opp_correct,
            CASE WHEN d.status = 'finished' THEN op.duration_ms END AS opp_duration_ms,
            r.reaction AS my_reaction
     FROM duels d
     JOIN skills s ON s.id = d.skill_id
     JOIN users o ON o.id = CASE WHEN d.challenger_id = $1 THEN d.challenged_id
                                 ELSE d.challenger_id END
     LEFT JOIN duel_plays mp ON mp.duel_id = d.id AND mp.user_id = $1
     LEFT JOIN duel_plays op ON op.duel_id = d.id AND op.user_id <> $1
     LEFT JOIN duel_reactions r ON r.duel_id = d.id AND r.user_id = $1
     WHERE d.challenger_id = $1 OR d.challenged_id = $1
     ORDER BY d.created_at, d.id";
const EXPORT_EXAMS_SQL: &str = "SELECT w.key AS world_key, e.created_at AS started_at,
            e.finished_at, e.total, e.correct_count, e.passed, e.expired, e.review
     FROM world_exams e JOIN worlds w ON w.id = e.world_id
     WHERE e.user_id = $1 ORDER BY e.created_at, e.id";
const EXPORT_DAILY_SQL: &str = "SELECT day, created_at AS started_at, finished_at, total,
            correct_count, completed, expired, xp_gained
     FROM daily_challenges WHERE user_id = $1 ORDER BY day, id";
const EXPORT_SUGGESTIONS_SQL: &str = "SELECT text, locale, status, reason, created_at, reviewed_at,
            applied_at, applied_version
     FROM suggestions WHERE user_id = $1 ORDER BY created_at, id";
const EXPORT_MISTAKE_FIXES_SQL: &str = "SELECT s.key AS skill_key, NULLIF(f.code, '') AS code,
            f.fixed_at
     FROM mistake_fixes f JOIN skills s ON s.id = f.skill_id
     WHERE f.user_id = $1 ORDER BY f.fixed_at, f.id";
const EXPORT_UPDATES_SEEN_SQL: &str = "SELECT update_id AS id, seen_at
     FROM content_update_seen WHERE user_id = $1 ORDER BY seen_at, update_id";
const EXPORT_OPENED_SQL: &str = "SELECT kind, key, opened_at
     FROM content_opened WHERE user_id = $1 ORDER BY opened_at, kind, key";
/// Classes the caller is a pupil of: name and the teacher's username only.
const EXPORT_JOINED_SQL: &str = "SELECT c.name, o.username AS teacher, m.joined_at
     FROM class_members m JOIN classes c ON c.id = m.class_id JOIN users o ON o.id = c.teacher_id
     WHERE m.user_id = $1 AND c.archived_at IS NULL ORDER BY m.joined_at, c.id";
/// Classes the caller teaches: counts only, never pupils' names or data.
const EXPORT_TEACHING_SQL: &str = "SELECT c.name, c.created_at, c.archived_at,
            (SELECT COUNT(*) FROM class_members m WHERE m.class_id = c.id) AS pupils,
            (SELECT COUNT(*) FROM class_assignments a WHERE a.class_id = c.id) AS assignments
     FROM classes c WHERE c.teacher_id = $1 ORDER BY c.created_at, c.id";

/// Cycle 36: the caller's weekly goal, shields and notice.
const EXPORT_WEEKLY_USER_SQL: &str = "SELECT weekly_goal_kind, weekly_goal_target, streak_shields,
            shield_used_notice
     FROM users WHERE id = $1";

/// Cycle 41: the caller's offline sessions (credited ones carry the credited finish time).
const EXPORT_OFFLINE_SQL: &str = "SELECT s.key AS skill_key, p.created_at AS issued_at,
            p.expires_at, os.synced_at, ps.finished_at AS credited_at
     FROM offline_sessions os
     JOIN offline_packs p ON p.id = os.pack_id
     JOIN skills s ON s.id = os.skill_id
     LEFT JOIN practice_sessions ps ON ps.id = os.practice_session_id AND ps.user_id = $1
     WHERE os.user_id = $1 ORDER BY p.created_at, os.idx, os.id";

/// Cycle 51: the caller's live matches; of the others only how many they were.
const EXPORT_LIVE_SQL: &str = "SELECT m.started_at, m.finished_at,
            ARRAY(SELECT s.key FROM skills s WHERE s.id = ANY(m.skill_ids) ORDER BY s.id) AS skill_keys,
            m.questions, m.rounds_played, m.pace, m.sudden_death,
            (SELECT COUNT(*) FROM live_match_players a WHERE a.match_id = m.id) AS players,
            p.score, p.position, p.winner
     FROM live_match_players p JOIN live_matches m ON m.id = p.match_id
     WHERE p.user_id = $1 ORDER BY m.finished_at, m.id";

/// Cycle 40: the stored avatar (NULL = default).
const EXPORT_AVATAR_SQL: &str = "SELECT avatar FROM users WHERE id = $1";
/// Cycle 40: the announced cosmetic unlocks, oldest first.
const EXPORT_COSMETICS_SQL: &str = "SELECT part_id AS id, unlocked_at AS announced_at
     FROM user_cosmetics WHERE user_id = $1 ORDER BY unlocked_at, part_id";

#[cfg(test)]
const EXPORT_SQL: &[&str] = &[
    EXPORT_LIVE_SQL,
    EXPORT_OFFLINE_SQL,
    EXPORT_AVATAR_SQL,
    EXPORT_COSMETICS_SQL,
    EXPORT_WEEKLY_USER_SQL,
    crate::weekly::EXPORT_WEEKS_SQL,
    EXPORT_LOGIN_SESSIONS_SQL,
    EXPORT_PROGRESS_SQL,
    EXPORT_LESSONS_SQL,
    EXPORT_UNLOCKS_SQL,
    EXPORT_BADGES_SQL,
    EXPORT_SESSION_COUNTS_SQL,
    EXPORT_ANSWER_COUNTS_SQL,
    EXPORT_SESSIONS_SQL,
    EXPORT_XP_SQL,
    EXPORT_FRIENDS_SQL,
    EXPORT_SENT_REQUESTS_SQL,
    EXPORT_RECEIVED_REQUESTS_SQL,
    EXPORT_DUELS_SQL,
    EXPORT_EXAMS_SQL,
    EXPORT_DAILY_SQL,
    EXPORT_SUGGESTIONS_SQL,
    EXPORT_MISTAKE_FIXES_SQL,
    EXPORT_UPDATES_SEEN_SQL,
    EXPORT_OPENED_SQL,
    EXPORT_JOINED_SQL,
    EXPORT_TEACHING_SQL,
];

/// One exported assignment (the caller's own status; no other pupil appears).
pub fn class_assignment(
    a: crate::classroom::AssignmentRow,
    status: crate::classroom::Status,
) -> ClassAssignment {
    ClassAssignment {
        kind: a.kind(),
        class_name: a.class_name,
        skill_key: a.skill_key,
        world_key: a.world_key,
        due_date: a.due_date,
        created_at: a.created_at,
        closed_at: a.closed_at,
        status,
    }
}

async fn rows<T>(tx: &mut Transaction<'_, Postgres>, sql: &str, id: i64) -> AppResult<Vec<T>>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    Ok(sqlx::query_as(sql).bind(id).fetch_all(&mut **tx).await?)
}

/// Everything about `user`, read in one repeatable-read snapshot.
pub async fn export(pool: &PgPool, user: &User) -> AppResult<Export> {
    let id = user.id;
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    let (total, finished): (i64, i64) = sqlx::query_as(EXPORT_SESSION_COUNTS_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let (answered, correct): (i64, i64) = sqlx::query_as(EXPORT_ANSWER_COUNTS_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let duels: Vec<DuelRow> = rows(&mut tx, EXPORT_DUELS_SQL, id).await?;
    let mut assignments: Vec<ClassAssignment> =
        crate::classroom::my_assignments(&mut tx, id, false)
            .await?
            .into_iter()
            .map(|(a, status)| class_assignment(a, status))
            .collect();
    assignments.sort_by_key(|a| a.created_at);
    let weeks: Vec<crate::weekly::WeekRow> =
        rows(&mut tx, crate::weekly::EXPORT_WEEKS_SQL, id).await?;
    // Goal, shields and notice from the snapshot (the `user` passed in may be older).
    let (goal_kind, goal_target, streak_shields, shield_used_notice): (
        Option<String>,
        Option<i32>,
        i32,
        Option<i32>,
    ) = crate::auth::caller_row(
        sqlx::query_as(EXPORT_WEEKLY_USER_SQL)
            .bind(id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    // The avatar from the snapshot too.
    let stored_avatar: Option<serde_json::Value> = crate::auth::caller_row(
        sqlx::query_scalar(EXPORT_AVATAR_SQL)
            .bind(id)
            .fetch_one(&mut *tx)
            .await,
    )?;
    let out = Export {
        format: "mathclass-export",
        version: 1,
        exported_at: Utc::now(),
        profile: Profile::from_user(user),
        login_sessions: rows(&mut tx, EXPORT_LOGIN_SESSIONS_SQL, id).await?,
        progress: rows(&mut tx, EXPORT_PROGRESS_SQL, id).await?,
        lessons_seen: rows(&mut tx, EXPORT_LESSONS_SQL, id).await?,
        world_unlocks: rows(&mut tx, EXPORT_UNLOCKS_SQL, id).await?,
        badges: rows(&mut tx, EXPORT_BADGES_SQL, id).await?,
        sessions: Sessions {
            total,
            finished,
            answered,
            correct,
            list: rows(&mut tx, EXPORT_SESSIONS_SQL, id).await?,
        },
        xp_history: rows(&mut tx, EXPORT_XP_SQL, id).await?,
        friends: rows(&mut tx, EXPORT_FRIENDS_SQL, id).await?,
        friend_requests: FriendRequests {
            sent: rows(&mut tx, EXPORT_SENT_REQUESTS_SQL, id).await?,
            received: rows(&mut tx, EXPORT_RECEIVED_REQUESTS_SQL, id).await?,
        },
        duels: duels.into_iter().map(duel_out).collect(),
        exams: rows(&mut tx, EXPORT_EXAMS_SQL, id).await?,
        daily_challenges: rows(&mut tx, EXPORT_DAILY_SQL, id).await?,
        suggestions: rows(&mut tx, EXPORT_SUGGESTIONS_SQL, id).await?,
        mistakes_fixed: rows(&mut tx, EXPORT_MISTAKE_FIXES_SQL, id).await?,
        content_updates: ContentUpdates {
            seen: rows(&mut tx, EXPORT_UPDATES_SEEN_SQL, id).await?,
            opened: rows(&mut tx, EXPORT_OPENED_SQL, id).await?,
        },
        classes: Classes {
            joined: rows(&mut tx, EXPORT_JOINED_SQL, id).await?,
            assignments,
            teaching: rows(&mut tx, EXPORT_TEACHING_SQL, id).await?,
        },
        weekly_goals: crate::weekly::ExportOut {
            goal: crate::weekly::Goal::from_columns(goal_kind.as_deref(), goal_target),
            streak_shields,
            shield_used_notice,
            weeks: weeks.into_iter().map(Into::into).collect(),
        },
        avatar: AvatarExport {
            avatar: crate::avatar::Avatar::resolve(id, stored_avatar.as_ref()),
            is_default: stored_avatar.is_none(),
            unlocked: rows(&mut tx, EXPORT_COSMETICS_SQL, id).await?,
        },
        offline_sessions: rows(&mut tx, EXPORT_OFFLINE_SQL, id).await?,
        live_matches: rows(&mut tx, EXPORT_LIVE_SQL, id).await?,
    };
    tx.commit().await?;
    Ok(out)
}

#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod tests;
