//! Database bootstrap: connection pool, migrations, admin seeding.

use crate::{auth::hash_password_blocking, config::AdminSeed};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

pub async fn connect(url: &str) -> anyhow::Result<PgPool> {
    // Retry for a while: the DB container may still be starting.
    let mut attempt = 0;
    loop {
        attempt += 1;
        match PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(5))
            .connect(url)
            .await
        {
            Ok(pool) => return Ok(pool),
            Err(e) if attempt < 30 => {
                tracing::warn!(attempt, error = %e, "database not ready, retrying");
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

pub async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

/// Create the admin account if no user with that username exists yet.
pub async fn seed_admin(pool: &PgPool, admin: &AdminSeed) -> anyhow::Result<()> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE lower(username) = lower($1))")
            .bind(&admin.username)
            .fetch_one(pool)
            .await?;
    if exists {
        return Ok(());
    }
    let password = admin.password.clone();
    let hash = tokio::task::spawn_blocking(move || hash_password_blocking(&password)).await??;
    let inserted = sqlx::query(
        "INSERT INTO users (email, username, password_hash, is_admin, must_change_password)
         VALUES ($1, $2, $3, TRUE, TRUE)
         ON CONFLICT DO NOTHING",
    )
    .bind(admin.email.trim().to_lowercase())
    .bind(&admin.username)
    .bind(&hash)
    .execute(pool)
    .await?
    .rows_affected();
    if inserted == 1 {
        tracing::info!(username = %admin.username, "admin user created (must change password)");
    } else {
        tracing::warn!(username = %admin.username, "admin not created: email already in use");
    }
    Ok(())
}
