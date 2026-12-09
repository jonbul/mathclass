//! Content updates (cycle 24): the fixed list of "New in MathClass" notices, their release
//! times (first server run with the entry), per-user seen notices and opened worlds/skills, and
//! the `is_new` rule of the curriculum (docs/API.md "Content updates").

use crate::curriculum::WORLDS;
use crate::l10n::L10n;
use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashSet;

/// One notice. Later cycles only append entries; ids never change.
pub struct UpdateDef {
    pub id: &'static str,
    pub date: &'static str,
    /// `world` (a whole new world) or `skills` (skills added to `world_key`).
    pub kind: &'static str,
    pub world_key: &'static str,
    pub skill_keys: &'static [&'static str],
    pub title: [&'static str; 5],
    pub body: [&'static str; 5],
}

pub const UPDATES: &[UpdateDef] = &[UpdateDef {
    id: "2026-12-world-12",
    date: "2026-12-10",
    kind: "world",
    world_key: "statistics",
    skill_keys: &[
        "mean_median_mode",
        "range_spread",
        "read_charts",
        "pie_charts",
        "probability_basic",
        "combined_events",
    ],
    title: [
        "New in MathClass: World 12 — Statistics & probability",
        "Novedad en MathClass: Mundo 12 — Estadística y probabilidad",
        "Berria MathClassen: 12. mundua — Estatistika eta probabilitatea",
        "Novetat a MathClass: Món 12 — Estadística i probabilitat",
        "Novidade en MathClass: Mundo 12 — Estatística e probabilidade",
    ],
    body: [
        "Mean, median and mode, charts, pie charts and probability with dice, coins and bags of counters: six new skills are waiting for you.",
        "Media, mediana y moda, gráficos, gráficos de sectores y probabilidad con dados, monedas y bolsas de fichas: te esperan seis habilidades nuevas.",
        "Batez bestekoa, mediana eta moda, grafikoak, sektore-grafikoak eta probabilitatea dadoekin, txanponekin eta fitxa-poltsekin: sei trebetasun berri zure zain.",
        "Mitjana, mediana i moda, gràfics, gràfics de sectors i probabilitat amb daus, monedes i bosses de fitxes: t’esperen sis habilitats noves.",
        "Media, mediana e moda, gráficos, gráficos de sectores e probabilidade con dados, moedas e bolsas de fichas: agárdante seis habilidades novas.",
    ],
}];

/// How long a released update keeps its worlds/skills `is_new`.
pub const NEW_DAYS: i64 = 30;
/// Request limits (docs/API.md).
pub const MAX_IDS: usize = 100;
pub const MAX_ID_LEN: usize = 64;

/// Records the release time of every update the first time a server runs with it.
pub const RELEASE_SQL: &str =
    "INSERT INTO content_update_releases (id) VALUES ($1) ON CONFLICT (id) DO NOTHING";

/// Released updates the caller registered before, not marked seen, oldest first.
pub const UNSEEN_SQL: &str = "SELECT r.id FROM content_update_releases r
     JOIN users u ON u.id = $1
     WHERE r.released_at > u.created_at
       AND NOT EXISTS (SELECT 1 FROM content_update_seen s
                       WHERE s.user_id = $1 AND s.update_id = r.id)
     ORDER BY r.released_at, r.id";

/// Marks notices seen; `$2` is already filtered to known ids.
pub const SEEN_SQL: &str = "INSERT INTO content_update_seen (user_id, update_id)
     SELECT $1, x FROM UNNEST($2::text[]) AS x
     WHERE x IN (SELECT id FROM content_update_releases)
     ON CONFLICT (user_id, update_id) DO NOTHING";

/// Marks worlds/skills opened; `$2`/`$3` (kinds/keys) are already filtered to update keys.
pub const OPENED_SQL: &str = "INSERT INTO content_opened (user_id, kind, key)
     SELECT $1, t.kind, t.key FROM UNNEST($2::text[], $3::text[]) AS t(kind, key)
     ON CONFLICT (user_id, kind, key) DO NOTHING";

/// Updates still "new" for the caller: released after registration, less than 30 days ago.
pub const ACTIVE_SQL: &str = "SELECT r.id FROM content_update_releases r
     JOIN users u ON u.id = $1
     WHERE r.released_at > u.created_at
       AND r.released_at > now() - make_interval(days => $2::int)";

/// The caller's opened worlds/skills.
pub const OPENED_LIST_SQL: &str = "SELECT kind, key FROM content_opened WHERE user_id = $1";

pub fn find(id: &str) -> Option<&'static UpdateDef> {
    UPDATES.iter().find(|u| u.id == id)
}

fn l(t: &[&str; 5]) -> L10n {
    L10n::new(t[0], t[1], t[2], t[3], t[4])
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UpdateOut {
    id: &'static str,
    date: &'static str,
    kind: &'static str,
    world_key: &'static str,
    skill_keys: &'static [&'static str],
    title: L10n,
    body: L10n,
}

impl UpdateDef {
    pub fn to_out(&self) -> UpdateOut {
        UpdateOut {
            id: self.id,
            date: self.date,
            kind: self.kind,
            world_key: self.world_key,
            skill_keys: self.skill_keys,
            title: l(&self.title),
            body: l(&self.body),
        }
    }
}

/// 400 unless `ids` has at most 100 entries of at most 64 characters.
pub fn validate_ids(ids: &[String]) -> Result<(), String> {
    if ids.len() > MAX_IDS {
        return Err(format!("at most {MAX_IDS} ids"));
    }
    if ids.iter().any(|i| i.chars().count() > MAX_ID_LEN) {
        return Err(format!("ids are at most {MAX_ID_LEN} characters"));
    }
    Ok(())
}

/// The known ids of a request, deduplicated, in request order.
pub fn known_ids(ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in ids {
        if find(i).is_some() && !out.contains(i) {
            out.push(i.clone());
        }
    }
    out
}

/// `(kind, key)` rows to store for an `opened` report: only worlds/skills that belong to an
/// update (a `skills` update does not make its world new), deduplicated.
pub fn opened_rows(world_keys: &[String], skill_keys: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut push = |kind: &str, key: &str| {
        let row = (kind.to_string(), key.to_string());
        if !out.contains(&row) {
            out.push(row);
        }
    };
    for w in world_keys {
        if UPDATES
            .iter()
            .any(|u| u.kind == "world" && u.world_key == w)
        {
            push("world", w);
        }
    }
    for s in skill_keys {
        if UPDATES.iter().any(|u| u.skill_keys.contains(&s.as_str())) {
            push("skill", s);
        }
    }
    out
}

/// Worlds and skills that are `is_new` for a caller, given the active update ids and the
/// caller's opened `(kind, key)` rows.
pub fn new_keys(
    active: &[String],
    opened: &[(String, String)],
) -> (HashSet<&'static str>, HashSet<&'static str>) {
    let has = |kind: &str, key: &str| opened.iter().any(|(k, v)| k == kind && v == key);
    let (mut worlds, mut skills) = (HashSet::new(), HashSet::new());
    for u in UPDATES.iter().filter(|u| active.iter().any(|a| a == u.id)) {
        for s in u.skill_keys {
            if !has("skill", s) {
                skills.insert(*s);
            }
        }
        if u.kind == "world" {
            let world_skills = WORLDS
                .iter()
                .find(|w| w.key == u.world_key)
                .map(|w| w.skills.iter().map(|s| s.key).collect::<Vec<_>>())
                .unwrap_or_default();
            let any_opened = world_skills.iter().any(|s| has("skill", s));
            if !has("world", u.world_key) && !any_opened {
                worlds.insert(u.world_key);
            }
        }
    }
    (worlds, skills)
}

/// Startup: record the release time of new entries (idempotent).
pub async fn seed(pool: &PgPool) -> anyhow::Result<()> {
    for u in UPDATES {
        sqlx::query(RELEASE_SQL).bind(u.id).execute(pool).await?;
    }
    Ok(())
}

/// The caller opened a skill (lesson or session): stored only for update skills.
pub async fn mark_skill_opened(pool: &PgPool, user_id: i64, skill_key: &str) -> sqlx::Result<()> {
    let rows = opened_rows(&[], &[skill_key.to_string()]);
    if rows.is_empty() {
        return Ok(());
    }
    store_opened(pool, user_id, &rows).await.map(|_| ())
}

pub async fn store_opened(
    pool: &PgPool,
    user_id: i64,
    rows: &[(String, String)],
) -> sqlx::Result<u64> {
    if rows.is_empty() {
        return Ok(0);
    }
    let kinds: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    let keys: Vec<&str> = rows.iter().map(|r| r.1.as_str()).collect();
    Ok(sqlx::query(OPENED_SQL)
        .bind(user_id)
        .bind(&kinds)
        .bind(&keys)
        .execute(pool)
        .await?
        .rows_affected())
}

/// `(new worlds, new skills)` for the curriculum.
pub async fn load_new(
    pool: &PgPool,
    user_id: i64,
) -> sqlx::Result<(HashSet<&'static str>, HashSet<&'static str>)> {
    let active: Vec<String> = sqlx::query_scalar(ACTIVE_SQL)
        .bind(user_id)
        .bind(NEW_DAYS as i32)
        .fetch_all(pool)
        .await?;
    if active.is_empty() {
        return Ok(Default::default());
    }
    let opened: Vec<(String, String)> = sqlx::query_as(OPENED_LIST_SQL)
        .bind(user_id)
        .fetch_all(pool)
        .await?;
    Ok(new_keys(&active, &opened))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATION: &str = include_str!("../migrations/0014_content_updates.sql");

    #[test]
    fn updates_are_well_formed() {
        let mut ids = HashSet::new();
        for u in UPDATES {
            assert!(ids.insert(u.id), "duplicate {}", u.id);
            assert!(u.id.len() <= MAX_ID_LEN);
            assert!(chrono::NaiveDate::parse_from_str(u.date, "%Y-%m-%d").is_ok());
            let w = WORLDS
                .iter()
                .find(|w| w.key == u.world_key)
                .unwrap_or_else(|| panic!("{}", u.world_key));
            let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
            match u.kind {
                "world" => assert_eq!(keys, u.skill_keys, "{}", u.id),
                "skills" => assert!(u.skill_keys.iter().all(|s| keys.contains(s))),
                k => panic!("kind {k}"),
            }
            for t in [&u.title, &u.body] {
                assert!(
                    t.iter().all(|s| !s.is_empty() && !s.contains('\'')),
                    "{t:?}"
                );
                assert!(t[3] != t[1] && t[4] != t[1] && t[3] != t[4], "{t:?}");
            }
        }
        let w12 = find("2026-12-world-12").unwrap();
        assert_eq!(w12.world_key, "statistics");
        assert!(w12.title[0].contains("World 12"));
        let v = serde_json::to_value(w12.to_out()).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 7);
        assert_eq!(v["kind"], "world");
        assert_eq!(v["skill_keys"][2], "read_charts");
        assert!(v["title"]["eu"].is_string() && v["body"]["gl"].is_string());
    }

    #[test]
    fn request_validation() {
        assert!(validate_ids(&[]).is_ok());
        assert!(validate_ids(&vec!["x".to_string(); 100]).is_ok());
        assert!(validate_ids(&vec!["x".to_string(); 101]).is_err());
        assert!(validate_ids(&["é".repeat(64)]).is_ok());
        assert!(validate_ids(&["a".repeat(65)]).is_err());
        let ids: Vec<String> = ["nope", "2026-12-world-12", "2026-12-world-12"]
            .map(String::from)
            .to_vec();
        assert_eq!(known_ids(&ids), vec!["2026-12-world-12".to_string()]);
    }

    #[test]
    fn opened_rows_keep_only_update_keys() {
        let w = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rows = opened_rows(
            &w(&["statistics", "numbers", "statistics"]),
            &w(&["read_charts", "count_to_20", "nope", "read_charts"]),
        );
        assert_eq!(
            rows,
            vec![
                ("world".to_string(), "statistics".to_string()),
                ("skill".to_string(), "read_charts".to_string()),
            ]
        );
        assert!(opened_rows(&[], &[]).is_empty());
    }

    #[test]
    fn is_new_rules() {
        let active = vec!["2026-12-world-12".to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert!(w.contains("statistics"));
        assert_eq!(s.len(), 6);
        // Opening one skill clears that skill and the world, not the other skills.
        let opened = vec![("skill".to_string(), "pie_charts".to_string())];
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty());
        assert_eq!(s.len(), 5);
        assert!(!s.contains("pie_charts") && s.contains("read_charts"));
        // Opening the world clears only the world.
        let opened = vec![("world".to_string(), "statistics".to_string())];
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty());
        assert_eq!(s.len(), 6);
        // Not active (registered later, 30 days passed, unknown): nothing is new.
        let (w, s) = new_keys(&[], &[]);
        assert!(w.is_empty() && s.is_empty());
        let (w, s) = new_keys(&["old".to_string()], &[]);
        assert!(w.is_empty() && s.is_empty());
    }

    #[test]
    fn sql_is_per_user_and_matches_the_migration() {
        for sql in [
            UNSEEN_SQL,
            SEEN_SQL,
            OPENED_SQL,
            ACTIVE_SQL,
            OPENED_LIST_SQL,
        ] {
            assert!(sql.contains("$1"), "{sql}");
        }
        assert!(UNSEEN_SQL.contains("r.released_at > u.created_at"));
        assert!(UNSEEN_SQL.contains("ORDER BY r.released_at"));
        assert!(ACTIVE_SQL.contains("r.released_at > u.created_at"));
        assert!(ACTIVE_SQL.contains("days => $2"));
        assert!(SEEN_SQL.contains("ON CONFLICT (user_id, update_id) DO NOTHING"));
        assert!(OPENED_SQL.contains("ON CONFLICT (user_id, kind, key) DO NOTHING"));
        assert!(RELEASE_SQL.contains("ON CONFLICT (id) DO NOTHING"));
        for t in [
            "CREATE TABLE IF NOT EXISTS content_update_releases",
            "CREATE TABLE IF NOT EXISTS content_update_seen",
            "CREATE TABLE IF NOT EXISTS content_opened",
            "PRIMARY KEY (user_id, update_id)",
            "PRIMARY KEY (user_id, kind, key)",
            "released_at TIMESTAMPTZ NOT NULL DEFAULT now()",
        ] {
            assert!(MIGRATION.contains(t), "{t}");
        }
        // Additive only: no data is dropped or rewritten.
        let up = MIGRATION.to_uppercase();
        for bad in [
            "DROP ",
            "DELETE FROM",
            "TRUNCATE",
            "UPDATE ",
            "ALTER COLUMN",
            "RENAME",
        ] {
            assert!(!up.contains(bad), "{bad}");
        }
    }
}
