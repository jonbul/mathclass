//! Runtime configuration from environment variables.

use std::{path::PathBuf, time::Duration};

#[derive(Debug, Clone)]
pub struct AdminSeed {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub app_version: String,
    pub cookie_secure: bool,
    pub admin: Option<AdminSeed>,
    pub claude_state_dir: PathBuf,
    pub rate_limits: RateLimits,
    /// HMAC key signing offline packs (cycle 41, `OFFLINE_PACK_SECRET`).
    pub offline_secret: Vec<u8>,
}

/// One sliding-window limit: at most `max` hits per `window` per key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    pub max: usize,
    pub window: Duration,
}

impl Limit {
    const fn new(max: usize, window_secs: u64) -> Self {
        Self {
            max,
            window: Duration::from_secs(window_secs),
        }
    }
}

/// The in-memory rate limits (cycle 22: configurable so CI/QA e2e runs can raise them). The
/// defaults are the production values; every variable is optional, an invalid value (not a
/// whole number ≥ 1) stops the startup instead of silently changing a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimits {
    /// Login attempts per IP + login name; also change-password attempts per user.
    pub login: Limit,
    /// Failed logins per IP, whatever the login name (cycle 50; a correct login does not count).
    pub login_failures: Limit,
    /// Registrations per IP.
    pub register: Limit,
    /// `POST /api/friends/requests` calls per user (every call counts).
    pub friend_requests: Limit,
    /// `DELETE /api/me` attempts per user (every call counts).
    pub delete_account: Limit,
    /// `GET /api/me/export` downloads per user.
    pub export: Limit,
    /// Class code attempts (`POST /api/classes/preview` + `/join`) per user (cycle 33).
    pub class_join: Limit,
    /// Class writes (create, rename, new code, archive, remove pupil) per teacher (cycle 33).
    pub class_writes: Limit,
    /// Assignment writes (create, close) per teacher (cycle 33).
    pub assignments: Limit,
    /// `GET /api/skills/{id}/worksheet` calls per user (cycle 38, every call counts).
    pub worksheets: Limit,
    /// `POST /api/offline/pack` calls per user (cycle 41, every call counts).
    pub offline_pack: Limit,
    /// `POST /api/admin/users/*` calls per administrator and endpoint (cycle 47).
    pub password_reset: Limit,
    /// Live Match code lookups and WebSocket connections per user (cycle 51).
    pub live_join: Limit,
    /// `POST /api/live` calls per user (cycle 51, every call counts).
    pub live_create: Limit,
    /// `GET /api/live/{code}` without a session, per IP (cycle 52: a class shares one).
    pub live_guest_lookup: Limit,
    /// `POST /api/live/{code}/guest` per IP (cycle 52; one that returns to its place doesn't count).
    pub live_guest_join: Limit,
    /// `GET /api/live/open` per user (cycle 55: the list refreshes itself).
    pub live_open: Limit,
}

/// `(env prefix, getter)` of every limit: `<PREFIX>_MAX` and `<PREFIX>_WINDOW_SECS`.
type LimitField = fn(&mut RateLimits) -> &mut Limit;
const LIMIT_VARS: [(&str, LimitField); 17] = [
    ("RATE_LIMIT_LOGIN", |r| &mut r.login),
    ("RATE_LIMIT_REGISTER", |r| &mut r.register),
    ("RATE_LIMIT_FRIEND_REQUESTS", |r| &mut r.friend_requests),
    ("RATE_LIMIT_DELETE_ACCOUNT", |r| &mut r.delete_account),
    ("RATE_LIMIT_EXPORT", |r| &mut r.export),
    ("RATE_LIMIT_CLASS_JOIN", |r| &mut r.class_join),
    ("RATE_LIMIT_CLASS_WRITES", |r| &mut r.class_writes),
    ("RATE_LIMIT_ASSIGNMENTS", |r| &mut r.assignments),
    ("RATE_LIMIT_WORKSHEETS", |r| &mut r.worksheets),
    ("RATE_LIMIT_OFFLINE_PACK", |r| &mut r.offline_pack),
    ("RATE_LIMIT_PASSWORD_RESET", |r| &mut r.password_reset),
    ("RATE_LIMIT_LOGIN_FAILURES", |r| &mut r.login_failures),
    ("RATE_LIMIT_LIVE_JOIN", |r| &mut r.live_join),
    ("RATE_LIMIT_LIVE_CREATE", |r| &mut r.live_create),
    ("RATE_LIMIT_LIVE_GUEST_LOOKUP", |r| &mut r.live_guest_lookup),
    ("RATE_LIMIT_LIVE_GUEST_JOIN", |r| &mut r.live_guest_join),
    ("RATE_LIMIT_LIVE_OPEN", |r| &mut r.live_open),
];

impl RateLimits {
    /// The production values.
    pub const DEFAULT: Self = Self {
        login: Limit::new(10, 60),
        // A whole class signs up from one Wi-Fi (cycle 51).
        register: Limit::new(40, 600),
        friend_requests: Limit::new(crate::friends::REQUESTS_PER_HOUR, 3600),
        delete_account: Limit::new(
            crate::account::DELETE_ATTEMPTS,
            crate::account::DELETE_WINDOW.as_secs(),
        ),
        export: Limit::new(
            crate::account::EXPORTS,
            crate::account::EXPORT_WINDOW.as_secs(),
        ),
        class_join: Limit::new(
            crate::classroom::JOIN_ATTEMPTS,
            crate::classroom::JOIN_WINDOW_SECS,
        ),
        class_writes: Limit::new(
            crate::classroom::CLASS_WRITES,
            crate::classroom::WRITES_WINDOW_SECS,
        ),
        assignments: Limit::new(
            crate::classroom::ASSIGNMENT_WRITES,
            crate::classroom::WRITES_WINDOW_SECS,
        ),
        worksheets: Limit::new(
            crate::worksheet::WORKSHEETS,
            crate::worksheet::WORKSHEETS_WINDOW_SECS,
        ),
        offline_pack: Limit::new(
            crate::offline::PACKS_PER_WINDOW,
            crate::offline::PACKS_WINDOW_SECS,
        ),
        password_reset: Limit::new(20, 600),
        // High enough for a school whose pupils share one address.
        login_failures: Limit::new(100, 600),
        live_join: Limit::new(60, 60),
        live_create: Limit::new(20, 3600),
        live_guest_lookup: Limit::new(120, 60),
        live_guest_join: Limit::new(90, 600),
        live_open: Limit::new(30, 60),
    };

    /// Every variable name read by [`RateLimits::from_lookup`].
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn var_names() -> Vec<String> {
        LIMIT_VARS
            .iter()
            .flat_map(|(p, _)| [format!("{p}_MAX"), format!("{p}_WINDOW_SECS")])
            .collect()
    }

    /// Defaults overridden by the variables `get` returns (trimmed, empty = unset).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        fn positive(name: &str, raw: &str) -> anyhow::Result<u64> {
            match raw.parse::<u64>() {
                Ok(v) if (1..=1_000_000_000).contains(&v) => Ok(v),
                _ => anyhow::bail!(
                    "{name} must be a whole number between 1 and 1000000000, got {raw:?}"
                ),
            }
        }
        let mut limits = Self::DEFAULT;
        for (prefix, field) in LIMIT_VARS {
            let limit = field(&mut limits);
            let max_var = format!("{prefix}_MAX");
            if let Some(raw) = get(&max_var) {
                limit.max = positive(&max_var, &raw)? as usize;
            }
            let window_var = format!("{prefix}_WINDOW_SECS");
            if let Some(raw) = get(&window_var) {
                limit.window = Duration::from_secs(positive(&window_var, &raw)?);
            }
        }
        Ok(limits)
    }
}

fn env_nonempty(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env_nonempty("DATABASE_URL")
            .ok_or_else(|| anyhow::anyhow!("DATABASE_URL is required"))?;
        let admin = match (
            env_nonempty("ADMIN_USERNAME"),
            env_nonempty("ADMIN_EMAIL"),
            env_nonempty("ADMIN_INITIAL_PASSWORD"),
        ) {
            (Some(username), Some(email), Some(password)) => Some(AdminSeed {
                username,
                email,
                password,
            }),
            _ => None,
        };
        let offline_secret = offline_secret(
            env_nonempty("OFFLINE_PACK_SECRET").as_deref(),
            &database_url,
        )?;
        Ok(Self {
            database_url,
            bind_addr: env_nonempty("BIND_ADDR").unwrap_or_else(|| "0.0.0.0:8080".into()),
            app_version: env_nonempty("APP_VERSION").unwrap_or_else(|| "dev".into()),
            cookie_secure: env_nonempty("COOKIE_SECURE")
                .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(false),
            admin,
            claude_state_dir: env_nonempty("CLAUDE_STATE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/claude-state")),
            rate_limits: RateLimits::from_lookup(env_nonempty)?,
            offline_secret,
        })
    }
}

/// Shortest accepted `OFFLINE_PACK_SECRET`.
pub const MIN_OFFLINE_SECRET_LEN: usize = 32;

/// The offline pack HMAC key (cycle 41): `OFFLINE_PACK_SECRET` as is (≥ 32 characters, else the
/// startup fails), or by default a key derived from `DATABASE_URL` (it holds the database
/// password: stable across restarts and never a public constant).
pub fn offline_secret(set: Option<&str>, database_url: &str) -> anyhow::Result<Vec<u8>> {
    use sha2::{Digest, Sha256};
    match set {
        Some(s) if s.chars().count() < MIN_OFFLINE_SECRET_LEN => anyhow::bail!(
            "OFFLINE_PACK_SECRET must be at least {MIN_OFFLINE_SECRET_LEN} characters"
        ),
        Some(s) => Ok(s.as_bytes().to_vec()),
        None => {
            let mut h = Sha256::new();
            h.update(b"mathclass offline pack key v1\0");
            h.update(database_url.as_bytes());
            Ok(h.finalize().to_vec())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let m: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.trim().to_string()))
            .collect();
        move |k| m.get(k).cloned().filter(|v| !v.is_empty())
    }

    #[test]
    fn defaults_are_the_production_values() {
        let d = RateLimits::DEFAULT;
        let secs = |l: Limit| (l.max, l.window.as_secs());
        assert_eq!(secs(d.login), (10, 60));
        assert_eq!(secs(d.register), (40, 600));
        assert_eq!(secs(d.friend_requests), (30, 3600));
        assert_eq!(secs(d.delete_account), (5, 900));
        assert_eq!(secs(d.export), (10, 600));
        assert_eq!(secs(d.class_join), (10, 600));
        assert_eq!(secs(d.class_writes), (30, 3600));
        assert_eq!(secs(d.assignments), (60, 3600));
        assert_eq!(secs(d.worksheets), (60, 600));
        assert_eq!(secs(d.offline_pack), (30, 3600));
        assert_eq!(secs(d.password_reset), (20, 600));
        assert_eq!(secs(d.login_failures), (100, 600));
        assert_eq!(secs(d.live_join), (60, 60));
        assert_eq!(secs(d.live_create), (20, 3600));
        assert_eq!(secs(d.live_guest_lookup), (120, 60));
        assert_eq!(secs(d.live_guest_join), (90, 600));
        assert_eq!(secs(d.live_open), (30, 60));
        // Nothing set (or only empty values) → exactly the defaults.
        assert_eq!(RateLimits::from_lookup(lookup(&[])).unwrap(), d);
        assert_eq!(
            RateLimits::from_lookup(lookup(&[("RATE_LIMIT_LOGIN_MAX", "  ")])).unwrap(),
            d
        );
        // Unrelated variables are ignored.
        assert_eq!(
            RateLimits::from_lookup(lookup(&[("RATE_LIMIT_LOGIN", "1"), ("LOGIN_MAX", "1")]))
                .unwrap(),
            d
        );
    }

    #[test]
    fn every_variable_overrides_only_its_field() {
        let names = RateLimits::var_names();
        assert_eq!(
            names,
            [
                "RATE_LIMIT_LOGIN_MAX",
                "RATE_LIMIT_LOGIN_WINDOW_SECS",
                "RATE_LIMIT_REGISTER_MAX",
                "RATE_LIMIT_REGISTER_WINDOW_SECS",
                "RATE_LIMIT_FRIEND_REQUESTS_MAX",
                "RATE_LIMIT_FRIEND_REQUESTS_WINDOW_SECS",
                "RATE_LIMIT_DELETE_ACCOUNT_MAX",
                "RATE_LIMIT_DELETE_ACCOUNT_WINDOW_SECS",
                "RATE_LIMIT_EXPORT_MAX",
                "RATE_LIMIT_EXPORT_WINDOW_SECS",
                "RATE_LIMIT_CLASS_JOIN_MAX",
                "RATE_LIMIT_CLASS_JOIN_WINDOW_SECS",
                "RATE_LIMIT_CLASS_WRITES_MAX",
                "RATE_LIMIT_CLASS_WRITES_WINDOW_SECS",
                "RATE_LIMIT_ASSIGNMENTS_MAX",
                "RATE_LIMIT_ASSIGNMENTS_WINDOW_SECS",
                "RATE_LIMIT_WORKSHEETS_MAX",
                "RATE_LIMIT_WORKSHEETS_WINDOW_SECS",
                "RATE_LIMIT_OFFLINE_PACK_MAX",
                "RATE_LIMIT_OFFLINE_PACK_WINDOW_SECS",
                "RATE_LIMIT_PASSWORD_RESET_MAX",
                "RATE_LIMIT_PASSWORD_RESET_WINDOW_SECS",
                "RATE_LIMIT_LOGIN_FAILURES_MAX",
                "RATE_LIMIT_LOGIN_FAILURES_WINDOW_SECS",
                "RATE_LIMIT_LIVE_JOIN_MAX",
                "RATE_LIMIT_LIVE_JOIN_WINDOW_SECS",
                "RATE_LIMIT_LIVE_CREATE_MAX",
                "RATE_LIMIT_LIVE_CREATE_WINDOW_SECS",
                "RATE_LIMIT_LIVE_GUEST_LOOKUP_MAX",
                "RATE_LIMIT_LIVE_GUEST_LOOKUP_WINDOW_SECS",
                "RATE_LIMIT_LIVE_GUEST_JOIN_MAX",
                "RATE_LIMIT_LIVE_GUEST_JOIN_WINDOW_SECS",
                "RATE_LIMIT_LIVE_OPEN_MAX",
                "RATE_LIMIT_LIVE_OPEN_WINDOW_SECS",
            ]
        );
        for (i, name) in names.iter().enumerate() {
            let got = RateLimits::from_lookup(lookup(&[(name, " 7777 ")])).unwrap();
            let fields = [
                got.login,
                got.register,
                got.friend_requests,
                got.delete_account,
                got.export,
                got.class_join,
                got.class_writes,
                got.assignments,
                got.worksheets,
                got.offline_pack,
                got.password_reset,
                got.login_failures,
                got.live_join,
                got.live_create,
                got.live_guest_lookup,
                got.live_guest_join,
                got.live_open,
            ];
            let defaults = [
                RateLimits::DEFAULT.login,
                RateLimits::DEFAULT.register,
                RateLimits::DEFAULT.friend_requests,
                RateLimits::DEFAULT.delete_account,
                RateLimits::DEFAULT.export,
                RateLimits::DEFAULT.class_join,
                RateLimits::DEFAULT.class_writes,
                RateLimits::DEFAULT.assignments,
                RateLimits::DEFAULT.worksheets,
                RateLimits::DEFAULT.offline_pack,
                RateLimits::DEFAULT.password_reset,
                RateLimits::DEFAULT.login_failures,
                RateLimits::DEFAULT.live_join,
                RateLimits::DEFAULT.live_create,
                RateLimits::DEFAULT.live_guest_lookup,
                RateLimits::DEFAULT.live_guest_join,
                RateLimits::DEFAULT.live_open,
            ];
            for (j, (g, d)) in fields.iter().zip(defaults).enumerate() {
                if j != i / 2 {
                    assert_eq!(*g, d, "{name} changed field {j}");
                } else if i % 2 == 0 {
                    assert_eq!((g.max, g.window), (7777, d.window), "{name}");
                } else {
                    assert_eq!(
                        (g.max, g.window),
                        (d.max, Duration::from_secs(7777)),
                        "{name}"
                    );
                }
            }
        }
    }

    #[test]
    fn invalid_values_are_rejected() {
        for bad in [
            "0",
            "-1",
            "abc",
            "1.5",
            "10 0",
            "1000000001",
            "99999999999999999999",
        ] {
            let err = RateLimits::from_lookup(lookup(&[("RATE_LIMIT_REGISTER_MAX", bad)]))
                .unwrap_err()
                .to_string();
            assert!(err.contains("RATE_LIMIT_REGISTER_MAX"), "{bad}: {err}");
            assert!(
                RateLimits::from_lookup(lookup(&[("RATE_LIMIT_EXPORT_WINDOW_SECS", bad)])).is_err(),
                "{bad}"
            );
        }
        let ok = RateLimits::from_lookup(lookup(&[
            ("RATE_LIMIT_LOGIN_MAX", "1000000000"),
            ("RATE_LIMIT_LOGIN_WINDOW_SECS", "1"),
        ]))
        .unwrap();
        assert_eq!(ok.login, Limit::new(1_000_000_000, 1));
    }

    /// Cycle 41: the offline pack key — a short secret stops the startup; unset = derived from
    /// the database URL (stable, different per database, never empty).
    #[test]
    fn offline_secret_rules() {
        let short = "x".repeat(MIN_OFFLINE_SECRET_LEN - 1);
        assert!(offline_secret(Some(&short), "postgres://a")
            .unwrap_err()
            .to_string()
            .contains("OFFLINE_PACK_SECRET"));
        let ok = "k".repeat(MIN_OFFLINE_SECRET_LEN);
        assert_eq!(
            offline_secret(Some(&ok), "postgres://a").unwrap(),
            ok.as_bytes()
        );
        let a = offline_secret(None, "postgres://u:p1@db/x").unwrap();
        assert_eq!(a.len(), 32);
        assert_eq!(a, offline_secret(None, "postgres://u:p1@db/x").unwrap());
        assert_ne!(a, offline_secret(None, "postgres://u:p2@db/x").unwrap());
        assert_ne!(a, b"postgres://u:p1@db/x".to_vec());
    }
}
