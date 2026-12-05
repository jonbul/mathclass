//! Runtime configuration from environment variables.

use std::path::PathBuf;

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
        })
    }
}
