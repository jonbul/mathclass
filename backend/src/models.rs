//! Database rows and their API representations.

use crate::{avatar::Avatar, game, weekly};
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
    /// Weekly goal (cycle 36): both NULL = no goal.
    pub weekly_goal_kind: Option<String>,
    pub weekly_goal_target: Option<i32>,
    /// Streak shields held, 0..=2 (cycle 36).
    pub streak_shields: i32,
    /// Streak days a shield saved, until acknowledged (cycle 36).
    pub shield_used_notice: Option<i32>,
    /// Chosen avatar (cycle 40); NULL = the default derived from the id.
    pub avatar: Option<serde_json::Value>,
    /// Set while the password is a temporary one (cycle 47): it stops working at this time.
    pub temp_password_expires_at: Option<DateTime<Utc>>,
    /// `14plus` | `under14` | NULL = not asked yet (cycle 57, age.rs).
    pub age_group: Option<String>,
    pub age_confirmed_at: Option<DateTime<Utc>>,
    pub parent_consent_at: Option<DateTime<Utc>>,
    pub last_login_at: DateTime<Utc>,
}

pub const USER_COLUMNS: &str =
    "id, email, username, password_hash, is_admin, must_change_password, \
     locale, xp, streak_days, last_active_date, show_on_leaderboard, theme, created_at, \
     is_teacher, learn_view, weekly_goal_kind, weekly_goal_target, streak_shields, \
     shield_used_notice, avatar, temp_password_expires_at, age_group, age_confirmed_at, \
     parent_consent_at, last_login_at";

#[derive(Debug, Serialize)]
pub struct UserOut {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub is_admin: bool,
    pub must_change_password: bool,
    /// The app has to ask whether they are 14 or older (since cycle 57).
    pub needs_age: bool,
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
    /// Since cycle 36 (see "Weekly goals & streak shields").
    pub weekly_goal: Option<weekly::Goal>,
    pub weekly_progress: weekly::ProgressOut,
    pub streak_shields: i32,
    pub shield_used_notice: Option<i32>,
    /// Since cycle 40 (see "Avatar & cosmetics"): never null.
    pub avatar: Avatar,
}

impl User {
    /// The current streak (shields held keep it alive across bridgeable missed days).
    pub fn current_streak(&self) -> i32 {
        game::shielded_effective_streak(
            self.last_active_date,
            self.streak_days,
            self.streak_shields,
            Utc::now().date_naive(),
        )
    }

    /// The weekly goal (cycle 36), `None` = no goal.
    pub fn weekly_goal(&self) -> Option<weekly::Goal> {
        weekly::Goal::from_columns(self.weekly_goal_kind.as_deref(), self.weekly_goal_target)
    }

    /// The hash to check a password against: none once a temporary password has expired, so it
    /// fails like any wrong one. Every password check goes through here (cycle 47).
    pub fn valid_password_hash(&self) -> Option<String> {
        let expired = self
            .temp_password_expires_at
            .is_some_and(|t| t <= Utc::now());
        (!expired).then(|| self.password_hash.clone())
    }

    /// The effective avatar (cycle 40): the stored one or the id-derived default.
    pub fn avatar(&self) -> Avatar {
        Avatar::resolve(self.id, self.avatar.as_ref())
    }

    pub fn to_out(
        &self,
        incoming_friend_requests: i64,
        duels_waiting: i64,
        daily_challenge_pending: bool,
        weekly_progress: weekly::ProgressOut,
    ) -> UserOut {
        UserOut {
            id: self.id,
            username: self.username.clone(),
            email: self.email.clone(),
            is_admin: self.is_admin,
            must_change_password: self.must_change_password,
            needs_age: self.age_group.is_none(),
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
            weekly_goal: self.weekly_goal(),
            weekly_progress,
            streak_shields: self.streak_shields,
            shield_used_notice: self.shield_used_notice,
            avatar: self.avatar(),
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
        weekly_progress: weekly::ProgressOut,
    ) -> Self {
        Self {
            user: u.to_out(
                incoming_friend_requests,
                duels_waiting,
                daily_challenge_pending,
                weekly_progress,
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
        let w = weekly::progress(pool, u.id, u.weekly_goal()).await?;
        Ok(Self::new(u, n, d, p, w))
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
            weekly_goal_kind: None,
            weekly_goal_target: None,
            streak_shields: 0,
            shield_used_notice: None,
            avatar: None,
            temp_password_expires_at: None,
            age_group: None,
            age_confirmed_at: None,
            parent_consent_at: None,
            last_login_at: Utc::now(),
        };
        let wp = weekly::ProgressOut::empty(chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap());
        let v = serde_json::to_value(UserEnvelope::new(&u, 3, 2, true, wp)).unwrap();
        assert_eq!(v["user"]["daily_challenge_pending"], true);
        assert_eq!(v["user"]["incoming_friend_requests"], 3);
        assert_eq!(v["user"]["duels_waiting"], 2);
        assert_eq!(v["user"]["level"], 2);
        assert_eq!(v["user"]["theme"], "dark");
        assert!(v["user"]["learn_view"].is_null());
        assert!(v["user"].as_object().unwrap().contains_key("learn_view"));
        assert_eq!(v["user"]["is_teacher"], true);
        assert!(v["user"].get("password_hash").is_none());
        let v = serde_json::to_value(UserEnvelope::new(&u, 0, 0, false, wp)).unwrap();
        assert_eq!(v["user"]["daily_challenge_pending"], false);
        assert_eq!(v["user"]["incoming_friend_requests"], 0);
        assert_eq!(v["user"]["duels_waiting"], 0);
        // Cycle 40: always an avatar object (the id-derived default when none is stored).
        assert_eq!(v["user"]["avatar"], Avatar::default_for(1).to_json());
        let chosen = serde_json::json!({"face": "tone_6", "hair": "afro", "hair_color": "pink",
            "eyes": "wink", "mouth": "grin", "accessory": "bow", "background": "night",
            "frame": "none"});
        let u = User {
            avatar: Some(chosen.clone()),
            ..u
        };
        let v = serde_json::to_value(UserEnvelope::new(&u, 0, 0, false, wp)).unwrap();
        assert_eq!(v["user"]["avatar"], chosen);
    }
}
