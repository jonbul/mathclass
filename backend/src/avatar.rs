//! Avatars and unlockable cosmetics (cycle 40).
//!
//! The server owns the part catalogue (ids only: the frontend draws the art), the unlock rules
//! and the default. Every unlock rule follows an earned badge (badges are never revoked, so an
//! unlock is never lost). The stored avatar is a JSONB column on `users` (NULL = the
//! deterministic default derived from the user id); `user_cosmetics` records each lockable part
//! once it has been announced (`new_cosmetics` of a session finish), unique per user and part.

use crate::{badges, curriculum::WORLDS, error::AppError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use std::{collections::HashSet, sync::LazyLock};

/// Message of the 400 `validation_error` for a part id that is not in its category.
pub const PART_UNKNOWN: &str = "AVATAR_PART_UNKNOWN";
/// Message of the 400 `validation_error` for a known part that is locked for the caller.
pub const PART_LOCKED: &str = "AVATAR_PART_LOCKED";

/// World-complete badges needed for the crown ("Finish 3 worlds").
pub const CROWN_WORLDS: i64 = 3;
/// Badges (any kind) needed for the headphones.
pub const HEADPHONES_BADGES: i64 = 10;

/// What unlocks a lockable part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unlock {
    /// `n` `world_complete_*` badges earned (`worlds_completed`).
    WorldsCompleted(i64),
    /// One badge earned; `kind` and `target` describe it for the client (`streak` 7, `level` 10).
    Badge {
        key: &'static str,
        kind: &'static str,
        target: i64,
    },
    /// `n` badges of any kind earned (`badges`).
    Badges(i64),
    /// `world_complete_<i + 1>` earned (`world_completed`, world index `i` in curriculum order).
    WorldCompleted(usize),
}

#[derive(Debug)]
pub struct PartDef {
    pub id: String,
    pub unlock: Option<Unlock>,
}

#[derive(Debug)]
pub struct CategoryDef {
    pub key: &'static str,
    pub parts: Vec<PartDef>,
}

impl CategoryDef {
    pub fn find(&self, id: &str) -> Option<&PartDef> {
        self.parts.iter().find(|p| p.id == id)
    }

    /// Free parts (no unlock rule), catalogue order: what defaults are made of.
    fn free(&self) -> Vec<&str> {
        self.parts
            .iter()
            .filter(|p| p.unlock.is_none())
            .map(|p| p.id.as_str())
            .collect()
    }
}

/// Category keys, in catalogue (and `Avatar` field) order.
pub const CATEGORIES: [&str; 8] = [
    "face",
    "hair",
    "hair_color",
    "eyes",
    "mouth",
    "accessory",
    "background",
    "frame",
];

fn free(ids: &[&str]) -> Vec<PartDef> {
    ids.iter()
        .map(|id| PartDef {
            id: (*id).to_string(),
            unlock: None,
        })
        .collect()
}

fn locked(id: &str, unlock: Unlock) -> PartDef {
    PartDef {
        id: id.to_string(),
        unlock: Some(unlock),
    }
}

fn build_catalogue() -> Vec<CategoryDef> {
    let mut accessory = free(&["none", "glasses", "sunglasses", "bow", "cap", "flower"]);
    accessory.push(locked("headphones", Unlock::Badges(HEADPHONES_BADGES)));
    accessory.push(locked("crown", Unlock::WorldsCompleted(CROWN_WORLDS)));
    accessory.push(locked(
        "star_clip",
        Unlock::Badge {
            key: "streak_7",
            kind: "streak",
            target: 7,
        },
    ));
    let mut background = free(&[
        "sky", "mint", "sun", "peach", "lilac", "rose", "ocean", "night",
    ]);
    for (i, w) in WORLDS.iter().enumerate() {
        background.push(locked(
            &format!("planet_{}", w.key),
            Unlock::WorldCompleted(i),
        ));
    }
    let mut frame = free(&["none"]);
    frame.push(locked(
        "gold",
        Unlock::Badge {
            key: "level_10",
            kind: "level",
            target: 10,
        },
    ));
    let cat = |key, parts| CategoryDef { key, parts };
    vec![
        cat(
            "face",
            free(&["tone_1", "tone_2", "tone_3", "tone_4", "tone_5", "tone_6"]),
        ),
        cat(
            "hair",
            free(&[
                "none", "short", "curly", "long", "ponytail", "bun", "afro", "spiky",
            ]),
        ),
        cat(
            "hair_color",
            free(&[
                "black", "brown", "chestnut", "blonde", "ginger", "grey", "blue", "pink",
            ]),
        ),
        cat(
            "eyes",
            free(&["round", "happy", "wink", "sleepy", "sparkle"]),
        ),
        cat("mouth", free(&["smile", "grin", "open", "tongue", "calm"])),
        cat("accessory", accessory),
        cat("background", background),
        cat("frame", frame),
    ]
}

static CATALOGUE: LazyLock<Vec<CategoryDef>> = LazyLock::new(build_catalogue);

pub fn catalogue() -> &'static [CategoryDef] {
    &CATALOGUE
}

fn category(key: &str) -> &'static CategoryDef {
    catalogue()
        .iter()
        .find(|c| c.key == key)
        .expect("known category")
}

/// Every lockable part, catalogue order.
pub fn lockable() -> impl Iterator<Item = (&'static PartDef, Unlock)> {
    catalogue()
        .iter()
        .flat_map(|c| c.parts.iter())
        .filter_map(|p| p.unlock.map(|u| (p, u)))
}

// ------------------------------------------------------------------ the avatar

/// An avatar: one part id per category. Also the `PATCH /api/me` body shape (exactly these
/// eight string fields).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Avatar {
    pub face: String,
    pub hair: String,
    pub hair_color: String,
    pub eyes: String,
    pub mouth: String,
    pub accessory: String,
    pub background: String,
    pub frame: String,
}

impl Avatar {
    /// `(category, part id)` pairs in catalogue order.
    pub fn parts(&self) -> [(&'static str, &str); 8] {
        [
            ("face", &self.face),
            ("hair", &self.hair),
            ("hair_color", &self.hair_color),
            ("eyes", &self.eyes),
            ("mouth", &self.mouth),
            ("accessory", &self.accessory),
            ("background", &self.background),
            ("frame", &self.frame),
        ]
    }

    fn part_mut(&mut self, cat: &str) -> &mut String {
        match cat {
            "face" => &mut self.face,
            "hair" => &mut self.hair,
            "hair_color" => &mut self.hair_color,
            "eyes" => &mut self.eyes,
            "mouth" => &mut self.mouth,
            "accessory" => &mut self.accessory,
            "background" => &mut self.background,
            _ => &mut self.frame,
        }
    }

    /// A friendly avatar made of free parts only (`frame: none`), picked from `seed`.
    pub fn from_seed(seed: u64) -> Avatar {
        let mut h = splitmix64(seed);
        let mut pick = |cat: &str| {
            let free = category(cat).free();
            let n = free.len() as u64;
            let id = free[(h % n) as usize].to_string();
            h /= n;
            id
        };
        Avatar {
            face: pick("face"),
            hair: pick("hair"),
            hair_color: pick("hair_color"),
            eyes: pick("eyes"),
            mouth: pick("mouth"),
            accessory: pick("accessory"),
            background: pick("background"),
            frame: "none".to_string(),
        }
    }

    /// Default of a player without a stored avatar: deterministic, derived from the user id.
    pub fn default_for(user_id: i64) -> Avatar {
        Avatar::from_seed(user_id as u64)
    }

    /// Random friendly avatar for a new player (stored at registration).
    pub fn random() -> Avatar {
        Avatar::from_seed(rand::random())
    }

    /// The effective avatar of `user_id` from the stored JSON: NULL (or unreadable) → the
    /// id-derived default; a stored part that is no longer in the catalogue → that category's
    /// default part.
    pub fn resolve(user_id: i64, stored: Option<&Value>) -> Avatar {
        let mut out = Avatar::default_for(user_id);
        let Some(Value::Object(map)) = stored else {
            return out;
        };
        for cat in CATEGORIES {
            if let Some(id) = map.get(cat).and_then(Value::as_str) {
                if category(cat).find(id).is_some() {
                    *out.part_mut(cat) = id.to_string();
                }
            }
        }
        out
    }

    /// `PATCH /api/me` check: every part exists in its category (else `AVATAR_PART_UNKNOWN`)
    /// and is unlocked for a player with the `earned` badges (else `AVATAR_PART_LOCKED`).
    pub fn validate(&self, earned: &HashSet<String>) -> Result<(), AppError> {
        let mut defs = Vec::with_capacity(8);
        for (cat, id) in self.parts() {
            match category(cat).find(id) {
                Some(d) => defs.push(d),
                None => return Err(AppError::validation(PART_UNKNOWN)),
            }
        }
        if defs
            .iter()
            .any(|d| d.unlock.is_some_and(|u| !is_unlocked(u, earned)))
        {
            return Err(AppError::validation(PART_LOCKED));
        }
        Ok(())
    }

    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).expect("avatar serializes")
    }
}

/// SplitMix64 finalizer: a fixed, well-mixed hash (stable forever: defaults depend on it).
fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

// ------------------------------------------------------------------ unlock rules

fn world_badges(earned: &HashSet<String>) -> i64 {
    earned
        .iter()
        .filter(|k| k.starts_with("world_complete_"))
        .count() as i64
}

/// Whether `rule` holds for a player with the `earned` badge keys.
pub fn is_unlocked(rule: Unlock, earned: &HashSet<String>) -> bool {
    match rule {
        Unlock::WorldsCompleted(n) => world_badges(earned) >= n,
        Unlock::Badge { key, .. } => earned.contains(key),
        Unlock::Badges(n) => earned.len() as i64 >= n,
        Unlock::WorldCompleted(i) => earned.contains(&format!("world_complete_{}", i + 1)),
    }
}

/// Lockable part ids unlocked for a player with the `earned` badges, catalogue order.
pub fn unlocked_parts(earned: &HashSet<String>) -> Vec<&'static str> {
    lockable()
        .filter(|(_, u)| is_unlocked(*u, earned))
        .map(|(p, _)| p.id.as_str())
        .collect()
}

/// `condition` of a part in `GET /api/me/avatar-parts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConditionOut {
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world_key: Option<&'static str>,
}

impl ConditionOut {
    pub fn of(rule: Unlock) -> Self {
        let (kind, target, world_key) = match rule {
            Unlock::WorldsCompleted(n) => ("worlds_completed", Some(n), None),
            Unlock::Badge { kind, target, .. } => (kind, Some(target), None),
            Unlock::Badges(n) => ("badges", Some(n), None),
            Unlock::WorldCompleted(i) => ("world_completed", None, Some(WORLDS[i].key)),
        };
        ConditionOut {
            kind,
            target,
            world_key,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartOut {
    pub id: &'static str,
    pub unlocked: bool,
    pub condition: Option<ConditionOut>,
    pub progress: Option<badges::Progress>,
}

#[derive(Debug, Serialize)]
pub struct CategoryOut {
    pub key: &'static str,
    pub parts: Vec<PartOut>,
}

#[derive(Debug, Serialize)]
pub struct PartsOut {
    pub avatar: Avatar,
    pub categories: Vec<CategoryOut>,
}

fn clamp_progress(current: i64, target: i64) -> badges::Progress {
    badges::Progress {
        current: current.clamp(0, (target - 1).max(0)),
        target,
    }
}

/// Progress of a locked rule: badge counts from `earned`, the rest from the badge's own progress.
fn progress(rule: Unlock, earned: &HashSet<String>, facts: &badges::Facts) -> badges::Progress {
    let badge = |key: &str| {
        badges::catalogue()
            .iter()
            .find(|d| d.key == key)
            .map(|d| d.progress(facts))
    };
    match rule {
        Unlock::WorldsCompleted(n) => clamp_progress(world_badges(earned), n),
        Unlock::Badges(n) => clamp_progress(earned.len() as i64, n),
        Unlock::Badge { key, target, .. } => {
            badge(key).unwrap_or_else(|| clamp_progress(0, target))
        }
        Unlock::WorldCompleted(i) => badge(&format!("world_complete_{}", i + 1))
            .unwrap_or_else(|| clamp_progress(0, WORLDS[i].skills.len() as i64)),
    }
}

/// The whole catalogue with the caller's locked/unlocked state.
pub fn parts_out(avatar: Avatar, earned: &HashSet<String>, facts: &badges::Facts) -> PartsOut {
    let categories = catalogue()
        .iter()
        .map(|c| CategoryOut {
            key: c.key,
            parts: c
                .parts
                .iter()
                .map(|p| {
                    let unlocked = p.unlock.is_none_or(|u| is_unlocked(u, earned));
                    PartOut {
                        id: p.id.as_str(),
                        unlocked,
                        condition: p.unlock.map(ConditionOut::of),
                        progress: match p.unlock {
                            Some(u) if !unlocked => Some(progress(u, earned, facts)),
                            _ => None,
                        },
                    }
                })
                .collect(),
        })
        .collect();
    PartsOut { avatar, categories }
}

// ------------------------------------------------------------------ DB

/// The caller's earned badge keys.
pub async fn earned_badges(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<HashSet<String>, sqlx::Error> {
    let keys: Vec<String> =
        sqlx::query_scalar("SELECT badge_key FROM user_badges WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&mut *conn)
            .await?;
    Ok(keys.into_iter().collect())
}

/// Records the unlocked parts not announced yet; returns exactly those (catalogue order). The
/// primary key (user, part) makes concurrent calls announce each part once.
pub const RECORD_SQL: &str = "INSERT INTO user_cosmetics (user_id, part_id)
     SELECT $1, p FROM UNNEST($2::TEXT[]) AS p
     ON CONFLICT (user_id, part_id) DO NOTHING
     RETURNING part_id";

/// `new_cosmetics` of a session finish: run in the finish transaction, after the badges.
pub async fn record_unlocks(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<String>, sqlx::Error> {
    let earned = earned_badges(conn, user_id).await?;
    let parts = unlocked_parts(&earned);
    if parts.is_empty() {
        return Ok(Vec::new());
    }
    let inserted: HashSet<String> = sqlx::query_scalar(RECORD_SQL)
        .bind(user_id)
        .bind(&parts)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
    Ok(parts
        .into_iter()
        .filter(|p| inserted.contains(*p))
        .map(str::to_string)
        .collect())
}

#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod tests;
