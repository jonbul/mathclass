//! Weekly goals & streak shields (cycle 36). See "Weekly goals & streak shields" in docs/API.md.
//!
//! The week is Monday–Sunday in **UTC**, the same day rule as the practice streak
//! (`users.last_active_date`). Progress is counted for every counting finish (exactly what counts
//! for the streak); a week is reached at most once (conditional update on `reached_at IS NULL`,
//! plus a unique bonus XP event per user and week). Every writer runs with the caller's user row
//! locked.

use crate::error::{AppError, AppResult};
use crate::game::MAX_SHIELDS;
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// XP bonus for reaching the weekly goal (once per week). Recorded as an XP event, so it counts
/// for the level and the leaderboards like practice and daily-challenge XP.
pub const BONUS_XP: i64 = 30;
/// Allowed targets per kind.
pub const SESSIONS_TARGETS: [i32; 3] = [3, 5, 7];
pub const STARS_TARGETS: [i32; 3] = [5, 10, 20];
pub const GOAL_ERROR: &str =
    "weekly_goal must be {kind: sessions, target: 3|5|7}, {kind: stars, target: 5|10|20} or null";
/// Weeks in `GET /api/me/weekly-history`.
pub const HISTORY_WEEKS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GoalKind {
    Sessions,
    Stars,
}

impl GoalKind {
    pub fn as_str(self) -> &'static str {
        match self {
            GoalKind::Sessions => "sessions",
            GoalKind::Stars => "stars",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "sessions" => Some(GoalKind::Sessions),
            "stars" => Some(GoalKind::Stars),
            _ => None,
        }
    }
}

/// A weekly goal: `{"kind": "sessions" | "stars", "target": int}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub kind: GoalKind,
    pub target: i32,
}

impl Goal {
    /// Only the allowed (kind, target) pairs (400 `validation_error` otherwise).
    pub fn validate(self) -> AppResult<Self> {
        let allowed = match self.kind {
            GoalKind::Sessions => &SESSIONS_TARGETS,
            GoalKind::Stars => &STARS_TARGETS,
        };
        if allowed.contains(&self.target) {
            Ok(self)
        } else {
            Err(AppError::validation(GOAL_ERROR))
        }
    }

    /// From the stored columns (both NULL = no goal; anything invalid is treated as none).
    pub fn from_columns(kind: Option<&str>, target: Option<i32>) -> Option<Self> {
        let g = Goal {
            kind: GoalKind::parse(kind?)?,
            target: target?,
        };
        g.validate().ok()
    }
}

/// Monday (UTC day) of the week containing `day`.
pub fn week_start(day: NaiveDate) -> NaiveDate {
    day - Days::new(day.weekday().num_days_from_monday() as u64)
}

/// The current UTC day (same clock as the streak).
pub fn today() -> NaiveDate {
    Utc::now().date_naive()
}

/// Stars counted for the goal by a practice finish: only a rise of the skill's best stars.
pub fn star_rise(prior_best: i16, session_stars: i16) -> i32 {
    (session_stars as i32 - prior_best as i32).max(0)
}

/// Progress of a goal's kind (sessions when there is no goal).
pub fn value_for(goal: Option<GoalKind>, sessions: i32, stars: i32) -> i32 {
    match goal {
        Some(GoalKind::Stars) => stars,
        _ => sessions,
    }
}

/// `weekly_progress` in `User` and finish responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ProgressOut {
    pub week_start: NaiveDate,
    pub value: i32,
    pub reached: bool,
}

impl ProgressOut {
    /// A week without activity.
    pub fn empty(day: NaiveDate) -> Self {
        ProgressOut {
            week_start: week_start(day),
            value: 0,
            reached: false,
        }
    }
}

/// Stored counters of one week.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct WeekRow {
    pub week_start: NaiveDate,
    pub sessions: i32,
    pub stars: i32,
    pub goal_kind: Option<String>,
    pub goal_target: Option<i32>,
    pub reached_at: Option<DateTime<Utc>>,
    pub reached_kind: Option<String>,
    pub reached_target: Option<i32>,
    pub bonus_xp: i32,
}

impl WeekRow {
    /// The goal shown for this week: the reached goal, else the goal in force.
    pub fn goal(&self) -> Option<Goal> {
        if self.reached_at.is_some() {
            if let Some(g) = Goal::from_columns(self.reached_kind.as_deref(), self.reached_target) {
                return Some(g);
            }
        }
        Goal::from_columns(self.goal_kind.as_deref(), self.goal_target)
    }

    /// Progress of `goal`'s kind this week.
    pub fn progress(&self, goal: Option<Goal>) -> ProgressOut {
        ProgressOut {
            week_start: self.week_start,
            value: value_for(goal.map(|g| g.kind), self.sessions, self.stars),
            reached: self.reached_at.is_some(),
        }
    }
}

/// The current week's progress for a player whose current goal is `goal`.
pub fn current_progress(row: Option<&WeekRow>, goal: Option<Goal>, day: NaiveDate) -> ProgressOut {
    match row {
        Some(r) if r.week_start == week_start(day) => r.progress(goal),
        _ => ProgressOut::empty(day),
    }
}

/// One entry of `GET /api/me/weekly-history`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryWeek {
    pub week_start: NaiveDate,
    pub goal: Option<Goal>,
    pub value: i32,
    pub reached: bool,
}

#[derive(Debug, Serialize)]
pub struct HistoryOut {
    pub weeks: Vec<HistoryWeek>,
}

/// The last [`HISTORY_WEEKS`] weeks ending with the week of `day`, oldest first. `rows` are the
/// stored weeks (any order; may include older weeks). A week without a row keeps the goal of the
/// latest earlier row (every goal change writes a row, so that is the goal in force), with
/// progress 0. The current week always shows the player's current goal (unless reached).
pub fn history(rows: &[WeekRow], current_goal: Option<Goal>, day: NaiveDate) -> Vec<HistoryWeek> {
    let current = week_start(day);
    let mut sorted: Vec<&WeekRow> = rows.iter().filter(|r| r.week_start <= current).collect();
    sorted.sort_by_key(|r| r.week_start);
    let first = current - Days::new(7 * (HISTORY_WEEKS as u64 - 1));
    let mut out = Vec::with_capacity(HISTORY_WEEKS);
    for i in 0..HISTORY_WEEKS {
        let w = first + Days::new(7 * i as u64);
        let row = sorted.iter().find(|r| r.week_start == w);
        let entry = match row {
            Some(r) => {
                let goal = if w == current && r.reached_at.is_none() {
                    current_goal
                } else {
                    r.goal()
                };
                let p = r.progress(goal);
                HistoryWeek {
                    week_start: w,
                    goal,
                    value: p.value,
                    reached: p.reached,
                }
            }
            None => {
                let goal = if w == current {
                    current_goal
                } else {
                    sorted
                        .iter()
                        .rev()
                        .find(|r| r.week_start < w)
                        .and_then(|r| Goal::from_columns(r.goal_kind.as_deref(), r.goal_target))
                };
                HistoryWeek {
                    week_start: w,
                    goal,
                    value: 0,
                    reached: false,
                }
            }
        };
        out.push(entry);
    }
    out
}

/// What a finish (or a goal change) did to the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekOutcome {
    pub progress: ProgressOut,
    pub reached_now: bool,
    pub shield_earned: bool,
    pub bonus_xp: i64,
    /// Shields held afterwards.
    pub shields: i32,
}

// ------------------------------------------------------------------ SQL

const WEEK_COLUMNS: &str = "week_start, sessions, stars, goal_kind, goal_target, reached_at, \
     reached_kind, reached_target, bonus_xp";

/// Adds a counting finish to the week ($3) and snapshots the user's current goal.
pub const RECORD_FINISH_SQL: &str = "INSERT INTO weekly_goals
       (user_id, week_start, sessions, stars, goal_kind, goal_target)
     SELECT u.id, $2, $3, $4, u.weekly_goal_kind, u.weekly_goal_target FROM users u WHERE u.id = $1
     ON CONFLICT (user_id, week_start) DO UPDATE
       SET sessions = weekly_goals.sessions + EXCLUDED.sessions,
           stars = weekly_goals.stars + EXCLUDED.stars,
           goal_kind = EXCLUDED.goal_kind, goal_target = EXCLUDED.goal_target,
           updated_at = now()";

/// Cycle 41: a finish credited to an earlier week (offline sync): a new row snapshots the current
/// goal, an existing week keeps the goal it had.
pub const RECORD_PAST_FINISH_SQL: &str = "INSERT INTO weekly_goals
       (user_id, week_start, sessions, stars, goal_kind, goal_target)
     SELECT u.id, $2, $3, $4, u.weekly_goal_kind, u.weekly_goal_target FROM users u WHERE u.id = $1
     ON CONFLICT (user_id, week_start) DO UPDATE
       SET sessions = weekly_goals.sessions + EXCLUDED.sessions,
           stars = weekly_goals.stars + EXCLUDED.stars,
           updated_at = now()";

/// Stores the goal on the user and snapshots it into the current week.
pub const SET_GOAL_SQL: &str =
    "UPDATE users SET weekly_goal_kind = $2, weekly_goal_target = $3 WHERE id = $1";
pub const SNAPSHOT_GOAL_SQL: &str = "INSERT INTO weekly_goals
       (user_id, week_start, goal_kind, goal_target) VALUES ($1, $2, $3, $4)
     ON CONFLICT (user_id, week_start) DO UPDATE
       SET goal_kind = EXCLUDED.goal_kind, goal_target = EXCLUDED.goal_target, updated_at = now()";

/// Marks the week reached — only once (`reached_at IS NULL`) and only when the goal is met.
pub const REACH_SQL: &str = "UPDATE weekly_goals
     SET reached_at = now(), reached_kind = goal_kind, reached_target = goal_target,
         bonus_xp = $3, updated_at = now()
     WHERE user_id = $1 AND week_start = $2 AND reached_at IS NULL AND goal_kind IS NOT NULL
       AND (CASE goal_kind WHEN 'stars' THEN stars ELSE sessions END) >= goal_target
     RETURNING week_start";

/// The bonus XP event: unique per user and week.
pub const BONUS_XP_EVENT_SQL: &str =
    "INSERT INTO xp_events (user_id, amount, created_at, weekly_goal_week)
     VALUES ($1, $2, now(), $3)
     ON CONFLICT (user_id, weekly_goal_week) DO NOTHING";

/// Bonus XP and one shield (capped). Returns the shields before and after.
pub const REWARD_SQL: &str = "UPDATE users u
     SET xp = u.xp + $2, streak_shields = LEAST($3, u.streak_shields + 1)
     FROM (SELECT streak_shields AS before FROM users WHERE id = $1) b
     WHERE u.id = $1
     RETURNING b.before, u.streak_shields";

pub const SHIELD_NOTICE_SEEN_SQL: &str = "UPDATE users SET shield_used_notice = NULL WHERE id = $1";

fn week_sql() -> String {
    format!("SELECT {WEEK_COLUMNS} FROM weekly_goals WHERE user_id = $1 AND week_start = $2")
}

/// The stored weeks from `$2` on, plus the latest one before it (its goal fills the gap).
fn history_sql() -> String {
    format!(
        "SELECT {WEEK_COLUMNS} FROM weekly_goals WHERE user_id = $1 AND week_start >= $2
         UNION ALL
         (SELECT {WEEK_COLUMNS} FROM weekly_goals WHERE user_id = $1 AND week_start < $2
          ORDER BY week_start DESC LIMIT 1)"
    )
}

/// Every stored week of a user, oldest first (export).
pub const EXPORT_WEEKS_SQL: &str = "SELECT week_start, sessions, stars, goal_kind, goal_target,
            reached_at, reached_kind, reached_target, bonus_xp
     FROM weekly_goals WHERE user_id = $1 ORDER BY week_start";

// ------------------------------------------------------------------ database

/// The stored row of the week of `day`.
pub async fn load_week(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
    day: NaiveDate,
) -> Result<Option<WeekRow>, sqlx::Error> {
    sqlx::query_as(&week_sql())
        .bind(user_id)
        .bind(week_start(day))
        .fetch_optional(conn)
        .await
}

/// The current week's progress (for `User`).
pub async fn progress(
    pool: &sqlx::PgPool,
    user_id: i64,
    goal: Option<Goal>,
) -> Result<ProgressOut, sqlx::Error> {
    let day = today();
    let mut conn = pool.acquire().await?;
    let row = load_week(&mut conn, user_id, day).await?;
    Ok(current_progress(row.as_ref(), goal, day))
}

/// Tries to reach the week of `day` and pays the rewards once. Caller holds the user row lock.
async fn try_reach(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
    day: NaiveDate,
) -> AppResult<Option<(bool, i32)>> {
    let week = week_start(day);
    let reached: Option<NaiveDate> = sqlx::query_scalar(REACH_SQL)
        .bind(user_id)
        .bind(week)
        .bind(BONUS_XP as i32)
        .fetch_optional(&mut *conn)
        .await?;
    if reached.is_none() {
        return Ok(None);
    }
    let inserted = sqlx::query(BONUS_XP_EVENT_SQL)
        .bind(user_id)
        .bind(BONUS_XP)
        .bind(week)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    if inserted != 1 {
        // Already paid for this week (can't happen with the reach guard): pay nothing twice.
        return Ok(None);
    }
    let (before, after): (i32, i32) = crate::auth::caller_row(
        sqlx::query_as(REWARD_SQL)
            .bind(user_id)
            .bind(BONUS_XP)
            .bind(MAX_SHIELDS)
            .fetch_one(&mut *conn)
            .await,
    )?;
    Ok(Some((after > before, after)))
}

async fn outcome(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
    goal: Option<Goal>,
    day: NaiveDate,
    shields: i32,
) -> AppResult<WeekOutcome> {
    let reach = try_reach(conn, user_id, day).await?;
    let row = load_week(conn, user_id, day).await?;
    Ok(WeekOutcome {
        progress: current_progress(row.as_ref(), goal, day),
        reached_now: reach.is_some(),
        shield_earned: reach.is_some_and(|r| r.0),
        bonus_xp: if reach.is_some() { BONUS_XP } else { 0 },
        shields: reach.map(|r| r.1).unwrap_or(shields),
    })
}

/// The user's current goal (read under the row lock).
async fn current_goal(conn: &mut sqlx::PgConnection, user_id: i64) -> AppResult<Option<Goal>> {
    let (kind, target): (Option<String>, Option<i32>) = crate::auth::caller_row(
        sqlx::query_as("SELECT weekly_goal_kind, weekly_goal_target FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(&mut *conn)
            .await,
    )?;
    Ok(Goal::from_columns(kind.as_deref(), target))
}

/// Records a finish in the week of `day` (only when it `counts` for the streak; `stars` = the
/// stars risen) and reaches the goal when met. `shields` = shields held after the streak update.
/// Must run in the finish transaction, after the user row is locked.
pub async fn record_finish(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
    day: NaiveDate,
    counts: bool,
    stars: i32,
    shields: i32,
) -> AppResult<WeekOutcome> {
    let goal = current_goal(conn, user_id).await?;
    if !counts {
        let row = load_week(conn, user_id, day).await?;
        return Ok(WeekOutcome {
            progress: current_progress(row.as_ref(), goal, day),
            reached_now: false,
            shield_earned: false,
            bonus_xp: 0,
            shields,
        });
    }
    let sql = if week_start(day) < week_start(today()) {
        RECORD_PAST_FINISH_SQL
    } else {
        RECORD_FINISH_SQL
    };
    sqlx::query(sql)
        .bind(user_id)
        .bind(week_start(day))
        .bind(1i32)
        .bind(stars.max(0))
        .execute(&mut *conn)
        .await?;
    outcome(conn, user_id, goal, day, shields).await
}

/// Sets (or clears) the goal, snapshots it into the current week and reaches it when this
/// week's progress already meets it. Must run with the user row locked.
pub async fn set_goal(
    conn: &mut sqlx::PgConnection,
    user_id: i64,
    goal: Option<Goal>,
    day: NaiveDate,
    shields: i32,
) -> AppResult<WeekOutcome> {
    let kind = goal.map(|g| g.kind.as_str());
    let target = goal.map(|g| g.target);
    sqlx::query(SET_GOAL_SQL)
        .bind(user_id)
        .bind(kind)
        .bind(target)
        .execute(&mut *conn)
        .await?;
    sqlx::query(SNAPSHOT_GOAL_SQL)
        .bind(user_id)
        .bind(week_start(day))
        .bind(kind)
        .bind(target)
        .execute(&mut *conn)
        .await?;
    outcome(conn, user_id, goal, day, shields).await
}

/// `GET /api/me/weekly-history`.
pub async fn load_history(
    pool: &sqlx::PgPool,
    user_id: i64,
    goal: Option<Goal>,
) -> AppResult<HistoryOut> {
    let day = today();
    let first = week_start(day) - Days::new(7 * (HISTORY_WEEKS as u64 - 1));
    let rows: Vec<WeekRow> = sqlx::query_as(&history_sql())
        .bind(user_id)
        .bind(first)
        .fetch_all(pool)
        .await?;
    Ok(HistoryOut {
        weeks: history(&rows, goal, day),
    })
}

/// Export entry of one stored week.
#[derive(Debug, Serialize)]
pub struct ExportWeek {
    pub week_start: NaiveDate,
    pub sessions: i32,
    pub stars: i32,
    pub goal: Option<Goal>,
    pub reached_at: Option<DateTime<Utc>>,
    pub bonus_xp: i32,
}

impl From<WeekRow> for ExportWeek {
    fn from(r: WeekRow) -> Self {
        ExportWeek {
            goal: r.goal(),
            week_start: r.week_start,
            sessions: r.sessions,
            stars: r.stars,
            reached_at: r.reached_at,
            bonus_xp: r.bonus_xp,
        }
    }
}

/// `weekly_goals` in the account export.
#[derive(Debug, Serialize)]
pub struct ExportOut {
    pub goal: Option<Goal>,
    pub streak_shields: i32,
    pub shield_used_notice: Option<i32>,
    pub weeks: Vec<ExportWeek>,
}

#[cfg(test)]
pub(crate) mod db_tests;
#[cfg(test)]
mod tests;
