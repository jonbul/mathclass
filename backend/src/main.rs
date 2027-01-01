//! MathClass API server.

mod account;
mod age;
mod answer;
mod auth;
mod avatar;
mod badges;
mod classroom;
mod claude_state;
mod config;
mod content_updates;
mod curriculum;
mod daily;
mod db;
mod diagnosis;
mod duel;
mod error;
mod exam;
mod figure;
mod friends;
mod game;
mod generators;
mod interactive;
mod l10n;
mod leaderboard;
mod lessons;
mod live;
mod metrics;
mod mistakes;
mod models;
mod offline;
mod progress;
mod routes;
mod session_rules;
mod state;
mod suggestions;
#[cfg(test)]
mod testmath;
mod weekly;
mod word_problems;
mod worksheet;

use std::{net::SocketAddr, time::Duration};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();

    let config = config::Config::from_env()?;
    tracing::info!(version = %config.app_version, bind = %config.bind_addr, "starting mathclass-api");

    let pool = db::connect(&config.database_url).await?;
    db::migrate(&pool).await?;
    curriculum::seed(&pool).await?;
    content_updates::seed(&pool).await?;
    if let Some(admin) = &config.admin {
        db::seed_admin(&pool, admin).await?;
    }
    // Idempotent: XP history from finished sessions + badges existing users already deserve.
    match badges::backfill(&pool).await {
        Ok((events, awarded)) => tracing::info!(events, awarded, "badge/xp backfill done"),
        Err(e) => tracing::warn!(error = %e, "badge/xp backfill failed"),
    }

    // Idempotent: best time per skill from finished sessions with >= 1 star.
    match progress::backfill_best_times(&pool).await {
        Ok(n) => tracing::info!(updated = n, "best time backfill done"),
        Err(e) => tracing::warn!(error = %e, "best time backfill failed"),
    }

    // Periodic cleanup of expired login sessions.
    {
        let pool = pool.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(3600));
            loop {
                tick.tick().await;
                match auth::delete_expired_sessions(&pool).await {
                    Ok(n) if n > 0 => tracing::info!(removed = n, "expired sessions removed"),
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = %e, "session cleanup failed"),
                }
                // Offline packs that can no longer sync (cycle 41).
                match offline::purge_expired(&pool).await {
                    Ok(n) if n > 0 => tracing::info!(removed = n, "expired offline packs purged"),
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = %e, "offline pack purge failed"),
                }
                // Accounts nobody has used for two years (cycle 57).
                match account::purge_inactive(&pool).await {
                    Ok(n) if n > 0 => tracing::info!(removed = n, "inactive accounts deleted"),
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = %e, "inactive account purge failed"),
                }
                // Classes archived more than 30 days ago (cycle 33).
                match classroom::purge_archived(&pool).await {
                    Ok(n) if n > 0 => tracing::info!(removed = n, "archived classes purged"),
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = %e, "class purge failed"),
                }
            }
        });
    }

    if config.rate_limits != config::RateLimits::DEFAULT {
        tracing::warn!(limits = ?config.rate_limits, "rate limits differ from the defaults");
    }
    let state = state::AppState::new(pool, config.clone());
    let live = state.live.clone();
    let metrics = metrics::Metrics::new(&config.app_version);
    let metrics_app = metrics::router(metrics.clone(), state.pool.clone());
    let app = routes::router(state)
        .layer(axum::middleware::from_fn_with_state(
            metrics,
            metrics::track,
        ))
        .layer(TraceLayer::new_for_http());

    // Metrics (cycle 44): its own port, off unless METRICS_ADDR is set; a problem here never
    // stops the app.
    if let Some(addr) = std::env::var("METRICS_ADDR").ok().filter(|a| !a.is_empty()) {
        tokio::spawn(async move {
            let res = match tokio::net::TcpListener::bind(&addr).await {
                Ok(l) => axum::serve(l, metrics_app).await,
                Err(e) => Err(e),
            };
            if let Err(e) = res {
                tracing::warn!(error = %e, "metrics server failed");
            }
        });
    }

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    // The live matches end with the server: their sockets are told, so nothing waits for them.
    .with_graceful_shutdown({
        let live = live.clone();
        async move {
            shutdown_signal().await;
            live.shutdown();
        }
    })
    .await?;
    live.drained(Duration::from_secs(3)).await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = term => {},
    }
    tracing::info!("shutting down");
}
