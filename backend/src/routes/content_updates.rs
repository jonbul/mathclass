//! Content updates (cycle 24): `GET /content-updates/unseen`, `POST /content-updates/seen` and
//! `POST /content-updates/opened` (docs/API.md "Content updates").

use crate::{
    auth::CurrentUser,
    content_updates::{self as cu, UpdateOut},
    error::{ApiJson, AppError, AppResult},
    state::AppState,
};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

/// `GET /api/content-updates/unseen`: released after the caller registered, not seen yet.
pub async fn unseen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> AppResult<Json<Vec<UpdateOut>>> {
    let ids: Vec<String> = sqlx::query_scalar(cu::UNSEEN_SQL)
        .bind(user.id)
        .fetch_all(&st.pool)
        .await?;
    Ok(Json(
        ids.iter()
            .filter_map(|i| cu::find(i))
            .map(|u| u.to_out())
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct SeenReq {
    ids: Vec<String>,
}

#[derive(Serialize)]
pub struct MarkedOut {
    marked: u64,
}

/// `POST /api/content-updates/seen`: marks notices seen (unknown ids ignored).
pub async fn seen(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<SeenReq>,
) -> AppResult<Json<MarkedOut>> {
    cu::validate_ids(&req.ids).map_err(AppError::validation)?;
    let ids = cu::known_ids(&req.ids);
    if ids.is_empty() {
        return Ok(Json(MarkedOut { marked: 0 }));
    }
    let marked = sqlx::query(cu::SEEN_SQL)
        .bind(user.id)
        .bind(&ids)
        .execute(&st.pool)
        .await?
        .rows_affected();
    Ok(Json(MarkedOut { marked }))
}

#[derive(Deserialize)]
pub struct OpenedReq {
    #[serde(default)]
    world_keys: Vec<String>,
    #[serde(default)]
    skill_keys: Vec<String>,
}

/// `POST /api/content-updates/opened`: the caller opened new worlds/skills.
pub async fn opened(
    State(st): State<AppState>,
    CurrentUser(user): CurrentUser,
    ApiJson(req): ApiJson<OpenedReq>,
) -> AppResult<Json<MarkedOut>> {
    if req.world_keys.len() + req.skill_keys.len() > cu::MAX_IDS {
        return Err(AppError::validation(format!(
            "at most {} keys in total",
            cu::MAX_IDS
        )));
    }
    let rows = cu::opened_rows(&req.world_keys, &req.skill_keys);
    let marked = cu::store_opened(&st.pool, user.id, &rows).await?;
    Ok(Json(MarkedOut { marked }))
}

#[cfg(test)]
mod tests {
    /// Every handler takes `CurrentUser` (own rows only, 401 anonymous).
    #[test]
    fn handlers_are_per_user() {
        let src = include_str!("content_updates.rs");
        let src = &src[..src.find("#[cfg(test)]").unwrap()];
        for name in ["unseen", "seen", "opened"] {
            let start = src.find(&format!("pub async fn {name}(")).unwrap();
            let rest = &src[start..];
            assert!(rest[..rest.find(") ->").unwrap()].contains("CurrentUser(user)"));
        }
    }

    #[test]
    fn opened_request_fields_are_optional() {
        let r: super::OpenedReq = serde_json::from_str("{}").unwrap();
        assert!(r.world_keys.is_empty() && r.skill_keys.is_empty());
        let r: super::OpenedReq =
            serde_json::from_str(r#"{"skill_keys":["read_charts"]}"#).unwrap();
        assert_eq!(r.skill_keys, vec!["read_charts".to_string()]);
    }
}
