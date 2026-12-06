use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    leaderboard::{self, Candidate, Entry, Me, Period, ALL_SQL, TOP_N, WEEK_SQL},
    state::AppState,
};
use axum::{
    extract::{Query, State},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LeaderboardQuery {
    period: Option<String>,
}

#[derive(Serialize)]
pub struct LeaderboardOut {
    period: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    week_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    week_end: Option<String>,
    entries: Vec<Entry>,
    me: Option<Me>,
}

pub async fn get_leaderboard(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<LeaderboardQuery>,
) -> AppResult<Json<LeaderboardOut>> {
    let period = Period::parse(q.period.as_deref()).map_err(AppError::validation)?;
    let (cands, bounds): (Vec<Candidate>, _) = match period {
        Period::Week => {
            let (start, end) = leaderboard::week_bounds(Utc::now());
            let c = sqlx::query_as(WEEK_SQL)
                .bind(start)
                .bind(end)
                .bind(user.id)
                .fetch_all(&st.pool)
                .await?;
            (c, Some((start, end)))
        }
        Period::All => {
            let c = sqlx::query_as(ALL_SQL)
                .bind(user.id)
                .fetch_all(&st.pool)
                .await?;
            (c, None)
        }
    };
    let (entries, me) = leaderboard::build(&cands, user.id, TOP_N);
    Ok(Json(LeaderboardOut {
        period: period.as_str(),
        week_start: bounds.map(|b| leaderboard::madrid_rfc3339(b.0)),
        week_end: bounds.map(|b| leaderboard::madrid_rfc3339(b.1)),
        entries,
        me,
    }))
}
