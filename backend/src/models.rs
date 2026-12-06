//! Database rows and their API representations.

use crate::game;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub username: String,
    pub password_hash: String,
    pub is_admin: bool,
    pub must_change_password: bool,
    pub locale: String,
    pub xp: i64,
    pub streak_days: i32,
    pub last_active_date: Option<NaiveDate>,
    pub show_on_leaderboard: bool,
    pub created_at: DateTime<Utc>,
}

pub const USER_COLUMNS: &str =
    "id, email, username, password_hash, is_admin, must_change_password, \
     locale, xp, streak_days, last_active_date, show_on_leaderboard, created_at";

#[derive(Debug, Serialize)]
pub struct UserOut {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub is_admin: bool,
    pub must_change_password: bool,
    pub locale: String,
    pub xp: i64,
    pub level: i64,
    pub streak_days: i32,
    pub show_on_leaderboard: bool,
    pub created_at: String,
}

impl User {
    pub fn current_streak(&self) -> i32 {
        game::effective_streak(
            self.last_active_date,
            self.streak_days,
            Utc::now().date_naive(),
        )
    }

    pub fn to_out(&self) -> UserOut {
        UserOut {
            id: self.id,
            username: self.username.clone(),
            email: self.email.clone(),
            is_admin: self.is_admin,
            must_change_password: self.must_change_password,
            locale: self.locale.clone(),
            xp: self.xp,
            level: game::level_for_xp(self.xp),
            streak_days: self.current_streak(),
            show_on_leaderboard: self.show_on_leaderboard,
            created_at: self
                .created_at
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserEnvelope {
    pub user: UserOut,
}

impl From<&User> for UserEnvelope {
    fn from(u: &User) -> Self {
        Self { user: u.to_out() }
    }
}
