//! Read-only view of the Manager agent's JSON state files, plus `control.json` writes.
//! Every reader is lenient: missing or malformed data yields sensible defaults, never an error.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The team, in display order (cycle 31 added `infra`: deploys, CI, server health, Docker cleanup).
pub const AGENT_NAMES: [&str; 5] = ["manager", "backend", "frontend", "tester", "infra"];

/// Deserialize a field leniently: on type mismatch fall back to the default.
fn lenient<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let v = Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

/// A string or a number rendered as string; anything else → None.
fn lenient_string<'de, D>(d: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match Value::deserialize(d)? {
        Value::String(s) => Some(s),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    })
}

fn lenient_i64<'de, D>(d: D) -> Result<Option<i64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match Value::deserialize(d)? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CurrentTask {
    #[serde(default, deserialize_with = "lenient_string")]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub branch: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    #[serde(default = "idle", deserialize_with = "lenient_state")]
    pub state: String,
    #[serde(default, deserialize_with = "lenient_string")]
    pub task: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub updated_at: Option<String>,
}

impl Default for Agent {
    fn default() -> Self {
        Self {
            state: idle(),
            task: None,
            updated_at: None,
        }
    }
}

fn idle() -> String {
    "idle".into()
}

fn lenient_state<'de, D>(d: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(lenient_string(d)?.unwrap_or_else(idle))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    #[serde(default = "idle", deserialize_with = "lenient_state")]
    pub state: String,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub cycle: Option<i64>,
    #[serde(default, deserialize_with = "lenient")]
    pub current_task: Option<CurrentTask>,
    #[serde(default, deserialize_with = "lenient")]
    pub agents: BTreeMap<String, Agent>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub updated_at: Option<String>,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            state: idle(),
            cycle: None,
            current_task: None,
            agents: BTreeMap::new(),
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub cycle: Option<i64>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub summary: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub branch: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub commit: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub merged_at: Option<String>,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub qa_rounds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    #[serde(default, deserialize_with = "lenient_string")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub description: Option<String>,
    #[serde(default = "medium", deserialize_with = "lenient_priority")]
    pub priority: String,
    #[serde(default = "planned", deserialize_with = "lenient_plan_status")]
    pub status: String,
    /// Done items: when the cycle that finished them was deployed (owner request, cycle 29).
    #[serde(
        default,
        deserialize_with = "lenient_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub done_at: Option<String>,
    #[serde(
        default,
        deserialize_with = "lenient_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub cycle: Option<i64>,
    #[serde(
        default,
        deserialize_with = "lenient_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub commit: Option<String>,
}

fn medium() -> String {
    "medium".into()
}
fn planned() -> String {
    "planned".into()
}
fn lenient_priority<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(lenient_string(d)?.unwrap_or_else(medium))
}
fn lenient_plan_status<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(lenient_string(d)?.unwrap_or_else(planned))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Control {
    #[serde(default, deserialize_with = "lenient")]
    pub stop_requested: bool,
    #[serde(default, deserialize_with = "lenient_string")]
    pub updated_at: Option<String>,
    #[serde(default, deserialize_with = "lenient_string")]
    pub updated_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClaudeStatus {
    pub status: Status,
    pub history: Vec<HistoryEntry>,
    pub plans: Vec<Plan>,
    pub control: Control,
}

async fn read_json(dir: &Path, name: &str) -> Option<Value> {
    let bytes = tokio::fs::read(dir.join(name)).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn parse_object<T: serde::de::DeserializeOwned + Default>(v: Option<Value>) -> T {
    match v {
        Some(v @ Value::Object(_)) => serde_json::from_value(v).unwrap_or_default(),
        _ => T::default(),
    }
}

/// Parse a JSON array, skipping entries that aren't objects or don't fit.
fn parse_list<T: serde::de::DeserializeOwned>(v: Option<Value>) -> Vec<T> {
    match v {
        Some(Value::Array(items)) => items
            .into_iter()
            .filter(|i| i.is_object())
            .filter_map(|i| serde_json::from_value(i).ok())
            .collect(),
        _ => Vec::new(),
    }
}

pub fn normalize_status(mut s: Status) -> Status {
    for name in AGENT_NAMES {
        s.agents.entry(name.to_string()).or_default();
    }
    s
}

pub async fn read_control(dir: &Path) -> Control {
    parse_object(read_json(dir, "control.json").await)
}

pub async fn read_all(dir: &Path) -> ClaudeStatus {
    let (status, history, plans, control) = tokio::join!(
        read_json(dir, "status.json"),
        read_json(dir, "history.json"),
        read_json(dir, "plans.json"),
        read_control(dir),
    );
    ClaudeStatus {
        status: normalize_status(parse_object(status)),
        history: parse_list(history),
        plans: parse_list(plans),
        control,
    }
}

/// Atomically write `control.json` (temp file + rename).
pub async fn write_control(dir: &Path, control: &Control) -> anyhow::Result<()> {
    let body = serde_json::to_vec_pretty(control)?;
    let tmp = dir.join(format!(".control.json.{}.tmp", std::process::id()));
    tokio::fs::write(&tmp, &body).await?;
    if let Err(e) = tokio::fs::rename(&tmp, dir.join("control.json")).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn five_agents_in_team_order_and_existing_ones_kept() {
        assert_eq!(
            AGENT_NAMES,
            ["manager", "backend", "frontend", "tester", "infra"]
        );
        let s: Status = parse_object(Some(
            json!({"agents": {"infra": {"state": "working", "task": "deploy"}}}),
        ));
        let s = normalize_status(s);
        assert_eq!(s.agents.len(), 5);
        assert_eq!(s.agents["infra"].state, "working");
        assert_eq!(s.agents["infra"].task.as_deref(), Some("deploy"));
        assert_eq!(s.agents["manager"].state, "idle");
    }

    #[test]
    fn defaults_for_garbage() {
        let s: Status = parse_object(Some(json!([1, 2])));
        assert_eq!(s.state, "idle");
        let s: Status = parse_object(Some(
            json!({"state": 5, "cycle": "3", "agents": "x", "current_task": 7}),
        ));
        assert_eq!(s.state, "5");
        assert_eq!(s.cycle, Some(3));
        assert!(s.current_task.is_none());
        let s = normalize_status(s);
        assert_eq!(s.agents.len(), 5);
        assert!(s.agents.contains_key("infra"));
        let plans: Vec<Plan> = parse_list(Some(
            json!([{"id": "a", "title": "A"}, 3, {"priority": null}]),
        ));
        assert_eq!(plans.len(), 2);
        assert_eq!(plans[0].priority, "medium");
        assert_eq!(plans[1].status, "planned");
        let c: Control = parse_object(Some(json!({"stop_requested": "yes"})));
        assert!(!c.stop_requested);
        let h: Vec<HistoryEntry> = parse_list(None);
        assert!(h.is_empty());
    }

    /// Cycle 29 (owner): done plans carry their deployment date, cycle and commit to the
    /// /claude roadmap; garbage values degrade to None, and plans without them keep working.
    #[test]
    fn done_plans_keep_deployment_date() {
        let plans: Vec<Plan> = parse_list(Some(json!([
            {"id": "w14", "status": "done", "done_at": "2026-12-10T11:24:00+00:00", "cycle": 28, "commit": "3a2aea7"},
            {"id": "bad", "status": "done", "done_at": [1], "cycle": "x"},
            {"id": "next", "status": "planned"}
        ])));
        assert_eq!(
            plans[0].done_at.as_deref(),
            Some("2026-12-10T11:24:00+00:00")
        );
        assert_eq!(plans[0].cycle, Some(28));
        assert_eq!(plans[0].commit.as_deref(), Some("3a2aea7"));
        assert!(plans[1].cycle.is_none());
        assert!(plans[1].done_at.is_none());
        assert!(plans[2].done_at.is_none());
        let out = serde_json::to_value(&plans).unwrap();
        assert_eq!(out[0]["done_at"], "2026-12-10T11:24:00+00:00");
        assert!(out[2].get("done_at").is_none());
    }

    /// Cycle 23: the /claude roadmap shows plans in plans.json order (the Manager orders the file)
    /// and groups them by a free-form status, so the API must keep both as written.
    #[tokio::test]
    async fn plans_keep_file_order_and_idea_status() {
        let dir = std::env::temp_dir().join(format!("mc-claude-plans-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let file = json!([
            {"id": "z-low", "title": "Z", "priority": "low", "status": "planned"},
            {"id": "a-high", "title": "A", "priority": "high", "status": "planned"},
            {"id": "now", "priority": "high", "status": "in_progress"},
            {"id": "idea-1", "priority": "medium", "status": "idea"},
            {"id": "odd", "status": "someday"},
            {"id": "old", "status": "done"}
        ]);
        tokio::fs::write(dir.join("plans.json"), serde_json::to_vec(&file).unwrap())
            .await
            .unwrap();
        let all = read_all(&dir).await;
        let ids: Vec<_> = all.plans.iter().map(|p| p.id.as_deref().unwrap()).collect();
        assert_eq!(ids, ["z-low", "a-high", "now", "idea-1", "odd", "old"]);
        let statuses: Vec<_> = all.plans.iter().map(|p| p.status.as_str()).collect();
        assert_eq!(
            statuses,
            [
                "planned",
                "planned",
                "in_progress",
                "idea",
                "someday",
                "done"
            ]
        );
        // and the JSON the endpoint sends keeps them as written
        let out = serde_json::to_value(&all).unwrap();
        assert_eq!(out["plans"][0]["id"], "z-low");
        assert_eq!(out["plans"][3]["status"], "idea");
        assert_eq!(out["plans"][3]["priority"], "medium");
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn read_missing_dir_and_write_control() {
        let dir = std::env::temp_dir().join(format!("mc-claude-test-{}", std::process::id()));
        let all = read_all(&dir).await;
        assert_eq!(all.status.agents.len(), 5);
        assert!(all.plans.is_empty());
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let c = Control {
            stop_requested: true,
            updated_at: Some("t".into()),
            updated_by: Some("me".into()),
        };
        write_control(&dir, &c).await.unwrap();
        let back = read_control(&dir).await;
        assert!(back.stop_requested);
        assert_eq!(back.updated_by.as_deref(), Some("me"));
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
