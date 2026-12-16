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
    /// UI theme: `system` | `light` | `dark` (since cycle 9).
    pub theme: String,
    /// Learn page view: `planets` | `map` | NULL = automatic (since cycle 34).
    pub learn_view: Option<String>,
    pub created_at: DateTime<Utc>,
    /// Granted by the admin (cycle 33, classroom mode).
    pub is_teacher: bool,
}

pub const USER_COLUMNS: &str =
    "id, email, username, password_hash, is_admin, must_change_password, \
     locale, xp, streak_days, last_active_date, show_on_leaderboard, theme, created_at, \
     is_teacher, learn_view";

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
    pub theme: String,
    /// `planets` | `map` | null = automatic (since cycle 34).
    pub learn_view: Option<String>,
    pub created_at: String,
    /// Pending friend requests received (since cycle 8).
    pub incoming_friend_requests: i64,
    /// Open duels waiting for the user to act (since cycle 12).
    pub duels_waiting: i64,
    /// Today's (Madrid day) daily challenge is not done yet (since cycle 14).
    pub daily_challenge_pending: bool,
    /// The admin made this user a teacher (since cycle 33).
    pub is_teacher: bool,
}

impl User {
    pub fn current_streak(&self) -> i32 {
        game::effective_streak(
            self.last_active_date,
            self.streak_days,
            Utc::now().date_naive(),
        )
    }

    pub fn to_out(
        &self,
        incoming_friend_requests: i64,
        duels_waiting: i64,
        daily_challenge_pending: bool,
    ) -> UserOut {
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
            theme: self.theme.clone(),
            learn_view: self.learn_view.clone(),
            created_at: self
                .created_at
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            incoming_friend_requests,
            duels_waiting,
            daily_challenge_pending,
            is_teacher: self.is_teacher,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserEnvelope {
    pub user: UserOut,
}

impl UserEnvelope {
    pub fn new(
        u: &User,
        incoming_friend_requests: i64,
        duels_waiting: i64,
        daily_challenge_pending: bool,
    ) -> Self {
        Self {
            user: u.to_out(
                incoming_friend_requests,
                duels_waiting,
                daily_challenge_pending,
            ),
        }
    }

    /// Envelope with the user's current incoming friend request and waiting duel counts and
    /// whether today's daily challenge is still to do.
    pub async fn load(pool: &sqlx::PgPool, u: &User) -> Result<Self, sqlx::Error> {
        let n: i64 = sqlx::query_scalar(crate::friends::INCOMING_COUNT_SQL)
            .bind(u.id)
            .fetch_one(pool)
            .await?;
        let d: i64 = sqlx::query_scalar(crate::duel::WAITING_SQL)
            .bind(u.id)
            .fetch_one(pool)
            .await?;
        let now = Utc::now();
        let p: bool = sqlx::query_scalar(crate::daily::PENDING_SQL)
            .bind(u.id)
            .bind(crate::daily::day_of(now))
            .bind(now)
            .fetch_one(pool)
            .await?;
        Ok(Self::new(u, n, d, p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_json_has_incoming_friend_requests() {
        let u = User {
            id: 1,
            email: "a@b.c".into(),
            username: "ana".into(),
            password_hash: "x".into(),
            is_admin: false,
            must_change_password: false,
            locale: "eu".into(),
            xp: 120,
            streak_days: 0,
            last_active_date: None,
            show_on_leaderboard: true,
            theme: "dark".into(),
            learn_view: None,
            created_at: Utc::now(),
            is_teacher: true,
        };
        let v = serde_json::to_value(UserEnvelope::new(&u, 3, 2, true)).unwrap();
        assert_eq!(v["user"]["daily_challenge_pending"], true);
        assert_eq!(v["user"]["incoming_friend_requests"], 3);
        assert_eq!(v["user"]["duels_waiting"], 2);
        assert_eq!(v["user"]["level"], 2);
        assert_eq!(v["user"]["theme"], "dark");
        assert!(v["user"]["learn_view"].is_null());
        assert!(v["user"].as_object().unwrap().contains_key("learn_view"));
        assert_eq!(v["user"]["is_teacher"], true);
        assert!(v["user"].get("password_hash").is_none());
        let v = serde_json::to_value(UserEnvelope::new(&u, 0, 0, false)).unwrap();
        assert_eq!(v["user"]["daily_challenge_pending"], false);
        assert_eq!(v["user"]["incoming_friend_requests"], 0);
        assert_eq!(v["user"]["duels_waiting"], 0);
    }
}
