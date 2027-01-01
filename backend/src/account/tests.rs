use super::*;

// ------------------------------------------------------------------ migration parser

/// A foreign key found in the migrations: `table.column → target`.
#[derive(Debug, Clone, PartialEq)]
struct Fk {
    table: String,
    column: String,
    target: String,
    set_null: bool,
}

fn strip_comments(sql: &str) -> String {
    sql.lines()
        .map(|l| match l.find("--") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ident(s: &str) -> String {
    s.trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect::<String>()
        .to_lowercase()
}

/// Skip an optional `IF NOT EXISTS` and return the identifier after it plus the rest.
fn name_after(s: &str) -> (String, &str) {
    let mut rest = s.trim_start();
    if rest.to_uppercase().starts_with("IF NOT EXISTS") {
        rest = rest["IF NOT EXISTS".len()..].trim_start();
    }
    let name = ident(rest);
    (name.clone(), &rest[name.len()..])
}

/// `... REFERENCES target(id) ...` in one column/constraint definition.
fn fk_in(table: &str, def: &str, column: Option<String>) -> Option<Fk> {
    let up = def.to_uppercase();
    let at = up.find("REFERENCES")?;
    let column = match column {
        Some(c) => c,
        None if up.trim_start().starts_with("FOREIGN KEY") || up.contains("FOREIGN KEY") => {
            let fk = up.find("FOREIGN KEY")?;
            let open = def[fk..].find('(')? + fk;
            ident(&def[open + 1..])
        }
        None => ident(def),
    };
    Some(Fk {
        table: table.to_string(),
        column,
        target: ident(&def[at + "REFERENCES".len()..]),
        set_null: up.contains("ON DELETE SET NULL"),
    })
}

/// Every foreign key declared in `sql` (CREATE TABLE columns / constraints and
/// ALTER TABLE … ADD COLUMN / ADD CONSTRAINT).
fn foreign_keys(sql: &str) -> Vec<Fk> {
    let sql = strip_comments(sql);
    let up = sql.to_uppercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = up[from..].find("CREATE TABLE") {
        let start = from + i + "CREATE TABLE".len();
        let (table, _) = name_after(&sql[start..]);
        let open = start + sql[start..].find('(').expect("CREATE TABLE without (");
        let (mut depth, mut item_start, mut end) = (0i32, open + 1, open);
        for (j, ch) in sql[open..].char_indices() {
            let j = open + j;
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = j;
                        if let Some(fk) = fk_in(&table, &sql[item_start..j], None) {
                            out.push(fk);
                        }
                        break;
                    }
                }
                ',' if depth == 1 => {
                    if let Some(fk) = fk_in(&table, &sql[item_start..j], None) {
                        out.push(fk);
                    }
                    item_start = j + 1;
                }
                _ => {}
            }
        }
        from = end.max(start);
    }
    let mut from = 0;
    while let Some(i) = up[from..].find("ALTER TABLE") {
        let start = from + i + "ALTER TABLE".len();
        let stmt_end = start + sql[start..].find(';').unwrap_or(sql.len() - start);
        let stmt = &sql[start..stmt_end];
        let (table, rest) = name_after(stmt);
        let rest_up = rest.to_uppercase();
        if rest_up.contains("REFERENCES") {
            let column = rest_up
                .find("ADD COLUMN")
                .map(|a| name_after(&rest[a + "ADD COLUMN".len()..]).0);
            if let Some(fk) = fk_in(&table, rest, column) {
                out.push(fk);
            }
        }
        from = stmt_end;
    }
    out
}

fn migration_fks() -> Vec<Fk> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/migrations");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "sql"))
        .collect();
    files.sort();
    assert!(files.len() >= 11, "{files:?}");
    files
        .iter()
        .flat_map(|f| foreign_keys(&std::fs::read_to_string(f).unwrap()))
        .collect()
}

// ------------------------------------------------------------------ coverage rules

/// Table a statement writes to (`DELETE FROM t …` / `UPDATE t SET …`).
fn target(stmt: &str) -> String {
    let s = stmt.trim();
    if let Some(r) = s.strip_prefix("DELETE FROM ") {
        ident(r)
    } else if let Some(r) = s.strip_prefix("UPDATE ") {
        ident(r)
    } else {
        panic!("not a DELETE/UPDATE: {stmt}")
    }
}

/// `col = $1` with `col` a whole identifier (so `user_id` doesn't match `from_user_id`).
fn filters_on(stmt: &str, col: &str) -> bool {
    let pat = format!("{col} = $1");
    stmt.match_indices(&pat).any(|(i, _)| {
        !stmt[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Why `stmts` would not delete every row of a user (empty = complete).
fn coverage_errors(stmts: &[&str], fks: &[Fk]) -> Vec<String> {
    let mut errs = Vec::new();
    if stmts.last() != Some(&"DELETE FROM users WHERE id = $1") {
        errs.push("the last statement must delete the users row".into());
    }
    let deleted: Vec<String> = stmts
        .iter()
        .filter(|s| s.starts_with("DELETE FROM "))
        .map(|s| target(s))
        .collect();
    let first_on = |t: &str| stmts.iter().position(|s| target(s) == t);
    let delete_of = |t: &str| {
        stmts
            .iter()
            .position(|s| s.starts_with("DELETE FROM ") && target(s) == t)
    };
    for fk in fks {
        let on_table: Vec<&&str> = stmts.iter().filter(|s| target(s) == fk.table).collect();
        if fk.target == "users" {
            // R1: a statement on the table filters on the user column.
            if !on_table.iter().any(|s| filters_on(s, &fk.column)) {
                errs.push(format!("{}.{} (→ users) not covered", fk.table, fk.column));
            }
        } else if deleted.contains(&fk.target) && fk.table != fk.target && !fk.set_null {
            // R2: rows hanging from a parent we delete are deleted through it.
            let sub = format!("{} IN (SELECT id FROM {} WHERE", fk.column, fk.target);
            if !on_table
                .iter()
                .any(|s| s.starts_with("DELETE FROM ") && s.contains(&sub))
            {
                errs.push(format!(
                    "{}.{} (→ {}) rows are not deleted with their parent",
                    fk.table, fk.column, fk.target
                ));
            }
        }
        // R3: children are handled before their parent is deleted.
        if fk.table != fk.target {
            if let (Some(child), Some(parent)) = (first_on(&fk.table), delete_of(&fk.target)) {
                if child > parent {
                    errs.push(format!(
                        "{} is handled after {} is deleted",
                        fk.table, fk.target
                    ));
                }
            }
        }
    }
    errs
}

#[test]
fn migrations_parse_every_foreign_key() {
    let fks = migration_fks();
    let has = |t: &str, c: &str, to: &str, set_null: bool| {
        fks.iter()
            .any(|f| f.table == t && f.column == c && f.target == to && f.set_null == set_null)
    };
    assert!(has("auth_sessions", "user_id", "users", false));
    assert!(has("suggestions", "reviewed_by", "users", true));
    assert!(has("friendships", "user_b", "users", false));
    assert!(has("duel_answers", "question_id", "duel_questions", false));
    assert!(has("duels", "rematch_of", "duels", true));
    // Added by ALTER TABLE … ADD COLUMN in 0011.
    assert!(has(
        "xp_events",
        "daily_challenge_id",
        "daily_challenges",
        true
    ));
    let to_users: std::collections::BTreeSet<&str> = fks
        .iter()
        .filter(|f| f.target == "users")
        .map(|f| f.table.as_str())
        .collect();
    let expected = [
        "auth_sessions",
        "class_members",
        "classes",
        "content_opened",
        "content_update_seen",
        "daily_challenges",
        "duel_answers",
        "duel_plays",
        "duel_reactions",
        "duels",
        "friend_requests",
        "friendships",
        "lesson_views",
        "mistake_fixes",
        "practice_sessions",
        "skill_progress",
        "suggestions",
        "user_badges",
        "world_exams",
        "weekly_goals",
        "world_unlocks",
        "xp_events",
    ];
    for t in expected {
        assert!(to_users.contains(t), "{t} missing from {to_users:?}");
    }
}

#[test]
fn parser_handles_other_fk_forms() {
    let sql = "-- a comment REFERENCES users(id)
        CREATE TABLE IF NOT EXISTS notes (
            id BIGSERIAL PRIMARY KEY,
            owner BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            CONSTRAINT x FOREIGN KEY (editor) REFERENCES users (id) ON DELETE SET NULL,
            CHECK (owner > 0)
        );
        ALTER TABLE notes ADD COLUMN IF NOT EXISTS parent UUID REFERENCES notes(id);
        ALTER TABLE things ADD CONSTRAINT y FOREIGN KEY (who) REFERENCES users(id);";
    let fks = foreign_keys(sql);
    let got: Vec<(&str, &str, &str, bool)> = fks
        .iter()
        .map(|f| {
            (
                f.table.as_str(),
                f.column.as_str(),
                f.target.as_str(),
                f.set_null,
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("notes", "owner", "users", false),
            ("notes", "editor", "users", true),
            ("notes", "parent", "notes", false),
            ("things", "who", "users", false),
        ]
    );
}

/// The core guarantee: every table referencing users (directly or through a deleted parent) is
/// handled by the deletion, children first. Adding a migration with a new user reference makes
/// this fail until `DELETE_ACCOUNT_SQL` handles it.
#[test]
fn deletion_covers_every_table_referencing_users() {
    let errs = coverage_errors(DELETE_ACCOUNT_SQL, &migration_fks());
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn a_new_table_referencing_users_is_detected() {
    let mut fks = migration_fks();
    fks.extend(foreign_keys(
        "CREATE TABLE IF NOT EXISTS user_notes (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE);
         CREATE TABLE IF NOT EXISTS note_items (
            note_id BIGINT NOT NULL REFERENCES user_notes(id) ON DELETE CASCADE);",
    ));
    let errs = coverage_errors(DELETE_ACCOUNT_SQL, &fks);
    assert!(
        errs.iter().any(|e| e.starts_with("user_notes.user_id")),
        "{errs:?}"
    );
    // Once the parent is deleted, its child table must be deleted through it, first.
    let mut stmts: Vec<&str> = DELETE_ACCOUNT_SQL.to_vec();
    stmts.insert(0, "DELETE FROM user_notes WHERE user_id = $1");
    let errs = coverage_errors(&stmts, &fks);
    assert_eq!(
        errs,
        vec!["note_items.note_id (→ user_notes) rows are not deleted with their parent"]
    );
    stmts.insert(
        1,
        "DELETE FROM note_items WHERE note_id IN (SELECT id FROM user_notes WHERE user_id = $1)",
    );
    let errs = coverage_errors(&stmts, &fks);
    assert_eq!(
        errs,
        vec!["note_items is handled after user_notes is deleted"]
    );
    stmts.swap(0, 1);
    assert!(coverage_errors(&stmts, &fks).is_empty());
}

/// Every statement is needed: dropping any one of them is caught.
#[test]
fn every_statement_is_required() {
    let fks = migration_fks();
    for i in 0..DELETE_ACCOUNT_SQL.len() {
        let mut stmts = DELETE_ACCOUNT_SQL.to_vec();
        let dropped = stmts.remove(i);
        assert!(
            !coverage_errors(&stmts, &fks).is_empty(),
            "dropping {dropped:?} went unnoticed"
        );
    }
}

#[test]
fn parents_before_children_is_detected() {
    let fks = migration_fks();
    let mut stmts = DELETE_ACCOUNT_SQL.to_vec();
    let s = stmts
        .iter()
        .position(|s| target(s) == "session_questions")
        .unwrap();
    let p = stmts
        .iter()
        .position(|s| target(s) == "practice_sessions")
        .unwrap();
    stmts.swap(s, p);
    assert_eq!(
        coverage_errors(&stmts, &fks),
        vec!["session_questions is handled after practice_sessions is deleted"]
    );
}

#[test]
fn deletion_statements_shape() {
    for s in DELETE_ACCOUNT_SQL {
        assert!(
            s.starts_with("DELETE FROM ") || s.starts_with("UPDATE "),
            "{s}"
        );
        assert!(s.contains("$1"), "{s}");
        assert!(!s.contains("$2"), "binds only the user id: {s}");
        // Never an unbounded delete.
        assert!(s.contains(" WHERE "), "{s}");
    }
    // The suggestions reviewed by this user stay (only the reviewer link is cleared).
    assert!(DELETE_ACCOUNT_SQL
        .contains(&"UPDATE suggestions SET reviewed_by = NULL WHERE reviewed_by = $1"));
    // Both players' rows of the user's duels go (no orphan plays/answers for the opponent).
    for t in [
        "duel_reactions",
        "duel_answers",
        "duel_plays",
        "duel_questions",
    ] {
        let s = DELETE_ACCOUNT_SQL.iter().find(|s| target(s) == t).unwrap();
        assert!(
            s.contains(
                "duel_id IN (SELECT id FROM duels WHERE challenger_id = $1 OR challenged_id = $1)"
            ),
            "{s}"
        );
    }
    assert_eq!(LOCK_USER_SQL, crate::auth::LOCK_CALLER_SQL);
    assert!(LOCK_USER_SQL.ends_with("WHERE id = $1 FOR UPDATE"));
}

// ------------------------------------------------------------------ checks

fn user(is_admin: bool) -> User {
    User {
        id: 7,
        email: "ana@example.com".into(),
        username: "Ana_9".into(),
        password_hash: "$argon2id$v=19$SECRET-HASH".into(),
        is_admin,
        must_change_password: false,
        locale: "eu".into(),
        xp: 450,
        streak_days: 0,
        last_active_date: None,
        show_on_leaderboard: false,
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
    }
}

#[test]
fn admin_cannot_delete_itself() {
    let e = check_deletable(&user(true)).unwrap_err();
    assert_eq!(e.code(), "admin_cannot_delete");
    assert_eq!(e.status().as_u16(), 403);
    assert!(check_deletable(&user(false)).is_ok());
}

#[test]
fn confirmation_is_the_username() {
    assert!(confirm_matches("Ana_9", "Ana_9"));
    assert!(confirm_matches("ana_9", "Ana_9"));
    assert!(confirm_matches("ANA_9", "Ana_9"));
    for bad in [
        "",
        "Ana",
        "Ana_9 ",
        " Ana_9",
        "Ana_99",
        "ana@example.com",
        "Ana-9",
    ] {
        assert!(!confirm_matches(bad, "Ana_9"), "{bad:?}");
    }
}

#[test]
fn rate_limits() {
    assert_eq!(DELETE_ATTEMPTS, 5);
    assert_eq!(DELETE_WINDOW.as_secs(), 900);
    assert_eq!(EXPORTS, 10);
    assert_eq!(EXPORT_WINDOW.as_secs(), 600);
}

// ------------------------------------------------------------------ export

#[test]
fn export_filename_shape() {
    let d = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
    assert_eq!(
        export_filename("Ana_9", d),
        "mathclass-Ana_9-2026-12-07.json"
    );
    assert_eq!(
        export_filename("a\"b;c\r\n", d),
        "mathclass-a_b_c__-2026-12-07.json"
    );
}

#[test]
fn profile_never_has_the_password_hash() {
    let u = user(false);
    let v = serde_json::to_value(Profile::from_user(&u)).unwrap();
    let s = v.to_string();
    assert!(!s.contains("SECRET-HASH") && !s.contains("argon2"), "{s}");
    assert!(v.get("password_hash").is_none());
    assert!(v.get("must_change_password").is_none());
    assert_eq!(v["username"], "Ana_9");
    assert_eq!(v["email"], "ana@example.com");
    assert_eq!(v["level"], 3);
    assert_eq!(v["theme"], "dark");
    assert_eq!(v["show_on_leaderboard"], false);
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert_eq!(v["learn_view"], serde_json::Value::Null);
    assert_eq!(keys.len(), 18, "{keys:?}");
    assert_eq!(v["is_teacher"], true);
}

#[test]
fn export_queries_read_only_the_callers_rows() {
    for sql in EXPORT_SQL {
        let flat = sql.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.starts_with("SELECT "), "{flat}");
        assert!(flat.contains("$1"), "{flat}");
        assert!(!flat.contains("$2"), "{flat}");
        for secret in ["password_hash", "token_hash", "email", "SELECT *", ".*"] {
            assert!(!flat.contains(secret), "{secret} in {flat}");
        }
        // Other users are only ever joined as `o`, and only their username is read.
        for (i, _) in flat.match_indices("o.") {
            let before = flat[..i].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let col = ident(&flat[i + 2..]);
            assert!(col == "username" || col == "id", "o.{col} in {flat}");
        }
        assert!(!flat.contains("JOIN users u"), "{flat}");
    }
    // Cycle 24: the content-update state is exported, own rows only.
    assert!(EXPORT_UPDATES_SEEN_SQL.contains("FROM content_update_seen WHERE user_id = $1"));
    assert!(EXPORT_OPENED_SQL.contains("FROM content_opened WHERE user_id = $1"));
    assert!(DELETE_ACCOUNT_SQL.contains(&"DELETE FROM content_update_seen WHERE user_id = $1"));
    assert!(DELETE_ACCOUNT_SQL.contains(&"DELETE FROM content_opened WHERE user_id = $1"));
    // The suggestions export never names the reviewer.
    assert!(!EXPORT_SUGGESTIONS_SQL.contains("reviewed_by"));
    // Cycle 19: the applied fields are exported; the internal seen marker is not.
    assert!(EXPORT_SUGGESTIONS_SQL.contains("applied_at, applied_version"));
    assert!(!EXPORT_SUGGESTIONS_SQL.contains("author_seen_status"));
    // Only the caller's own reaction.
    assert!(EXPORT_DUELS_SQL.contains("r.duel_id = d.id AND r.user_id = $1"));
    // The opponent's play is blanked in SQL too until the duel is finished.
    for col in ["op.correct_count", "op.duration_ms"] {
        assert!(
            EXPORT_DUELS_SQL.contains(&format!("CASE WHEN d.status = 'finished' THEN {col} END")),
            "{col}"
        );
    }
}

fn duel_row(status: &str, i_challenged: bool, result: Option<&str>) -> DuelRow {
    let t = Utc::now();
    DuelRow {
        skill_key: "add_within_100".into(),
        i_challenged,
        opponent: "bea".into(),
        status: status.into(),
        end_reason: None,
        result: result.map(Into::into),
        created_at: t,
        ended_at: None,
        total: 8,
        my_started_at: Some(t),
        my_finished_at: Some(t),
        my_correct: Some(7),
        my_duration_ms: Some(61_000),
        opp_played: true,
        opp_correct: Some(6),
        opp_duration_ms: Some(65_000),
        my_reaction: None,
    }
}

#[test]
fn duel_export_hides_the_opponent_until_finished() {
    for status in ["pending", "active", "declined", "cancelled", "expired"] {
        let d = duel_out(duel_row(status, true, Some("challenger")));
        assert_eq!(d.opponent_play, None, "{status}");
        assert_eq!(d.outcome, None, "{status}");
        assert_eq!(d.opponent, "bea");
        assert_eq!(d.my_play.as_ref().unwrap().correct_count, Some(7));
        let v = serde_json::to_value(&d).unwrap();
        assert!(v["opponent_play"].is_null());
        assert!(!v.to_string().contains("65000"), "{v}");
    }
    let d = duel_out(duel_row("finished", true, Some("challenger")));
    assert_eq!((d.role, d.outcome), ("challenger", Some("won")));
    assert_eq!(
        d.opponent_play,
        Some(OpponentPlay {
            correct_count: Some(6),
            duration_ms: Some(65_000)
        })
    );
    let d = duel_out(duel_row("finished", false, Some("challenger")));
    assert_eq!((d.role, d.outcome), ("challenged", Some("lost")));
    let d = duel_out(duel_row("finished", false, Some("challenged")));
    assert_eq!(d.outcome, Some("won"));
    let d = duel_out(duel_row("finished", true, Some("draw")));
    assert_eq!(d.outcome, Some("draw"));
    // The opponent never played (forfeit): no opponent play, outcome still shown.
    let mut r = duel_row("finished", true, Some("challenger"));
    r.opp_played = false;
    let d = duel_out(r);
    assert_eq!((d.opponent_play, d.outcome), (None, Some("won")));
    // Not started by me: no play.
    let mut r = duel_row("pending", false, None);
    r.my_started_at = None;
    assert!(duel_out(r).my_play.is_none());
    let v = serde_json::to_value(duel_out(duel_row("finished", true, Some("draw")))).unwrap();
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 12, "{keys:?}");
}

/// Cycle 16: `error::USER_FK_CONSTRAINTS` lists exactly the foreign keys to `users` in the
/// migrations (Postgres default names), so a write racing a deletion maps to 401 everywhere.
#[test]
fn user_fk_constraint_list_matches_the_migrations() {
    let mut from_migrations: Vec<String> = migration_fks()
        .iter()
        .filter(|f| f.target == "users")
        .map(|f| format!("{}_{}_fkey", f.table, f.column))
        .collect();
    from_migrations.sort();
    from_migrations.dedup();
    let mut listed: Vec<String> = crate::error::USER_FK_CONSTRAINTS
        .iter()
        .map(|s| s.to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, from_migrations);
}

/// Cycle 19: each exported suggestion carries `applied_at` / `applied_version`.
#[test]
fn export_suggestion_has_the_applied_fields() {
    let t = DateTime::parse_from_rfc3339("2026-12-07T09:30:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let s = Suggestion {
        text: "More fraction games".into(),
        locale: "es".into(),
        status: "applied".into(),
        reason: None,
        created_at: t,
        reviewed_at: Some(t),
        applied_at: Some(t),
        applied_version: Some("a1b2c3d".into()),
    };
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v["status"], "applied");
    assert_eq!(v["applied_version"], "a1b2c3d");
    assert!(v["applied_at"]
        .as_str()
        .unwrap()
        .starts_with("2026-12-07T09:30:00"));
    assert_eq!(v.as_object().unwrap().len(), 8);
    assert!(v.get("author_seen_status").is_none());
}

/// Cycle 33: deleting an account removes the user's memberships and every class they teach
/// (assignments and the other pupils' memberships first); the export carries the class data
/// with the teacher's username only and, for a teacher, counts but no pupils.
#[test]
fn classroom_data_is_deleted_and_exported() {
    let fks = migration_fks();
    let has = |t: &str, c: &str, to: &str| {
        fks.iter()
            .any(|f| f.table == t && f.column == c && f.target == to)
    };
    assert!(has("classes", "teacher_id", "users"));
    assert!(has("class_members", "user_id", "users"));
    assert!(has("class_members", "class_id", "classes"));
    assert!(has("class_assignments", "class_id", "classes"));
    // Dropping any classroom statement is caught by the coverage rules.
    for t in ["class_members", "class_assignments", "classes"] {
        let stmts: Vec<&str> = DELETE_ACCOUNT_SQL
            .iter()
            .copied()
            .filter(|s| target(s) != t)
            .collect();
        assert!(!coverage_errors(&stmts, &fks).is_empty(), "{t}");
    }
    let members = DELETE_ACCOUNT_SQL
        .iter()
        .find(|s| target(s) == "class_members")
        .unwrap();
    assert!(filters_on(members, "user_id"), "{members}");
    assert!(members.contains("class_id IN (SELECT id FROM classes WHERE teacher_id = $1)"));
    // Export: own memberships only; other users (the teacher) by username only; taught classes
    // as counts.
    assert!(EXPORT_JOINED_SQL.contains("WHERE m.user_id = $1"));
    assert!(EXPORT_TEACHING_SQL.contains("WHERE c.teacher_id = $1"));
    assert!(!EXPORT_TEACHING_SQL.contains("username"));
    let t = Utc::now();
    let row = crate::classroom::AssignmentRow {
        id: 1,
        class_id: 2,
        class_name: "5B".into(),
        skill_id: None,
        skill_key: None,
        world_id: 3,
        world_key: "fractions_decimals".into(),
        title: sqlx::types::Json(crate::l10n::L10n::same("x")),
        due_date: None,
        created_at: t,
        closed_at: None,
    };
    let v = serde_json::to_value(class_assignment(row, crate::classroom::Status::Done)).unwrap();
    assert_eq!(v["kind"], "exam");
    assert_eq!(v["status"], "done");
    assert!(v["skill_key"].is_null());
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 8, "{keys:?}");
}

/// Cycle 36: deleting an account removes the weekly goal history (goal, shields and notice are
/// columns of the user row; the bonus XP events go with all XP events); the export carries the
/// goal, shields, notice and every week, and names the bonus XP source.
#[test]
fn weekly_goal_data_is_deleted_and_exported() {
    let fks = migration_fks();
    assert!(fks
        .iter()
        .any(|f| f.table == "weekly_goals" && f.column == "user_id" && f.target == "users"));
    assert!(DELETE_ACCOUNT_SQL.contains(&"DELETE FROM weekly_goals WHERE user_id = $1"));
    let stmts: Vec<&str> = DELETE_ACCOUNT_SQL
        .iter()
        .copied()
        .filter(|s| target(s) != "weekly_goals")
        .collect();
    assert!(!coverage_errors(&stmts, &fks).is_empty());
    assert!(EXPORT_SQL.contains(&crate::weekly::EXPORT_WEEKS_SQL));
    assert!(EXPORT_SQL.contains(&EXPORT_WEEKLY_USER_SQL));
    for col in [
        "weekly_goal_kind",
        "weekly_goal_target",
        "streak_shields",
        "shield_used_notice",
    ] {
        assert!(EXPORT_WEEKLY_USER_SQL.contains(col), "{col}");
    }
    assert!(EXPORT_XP_SQL.contains("WHEN weekly_goal_week IS NOT NULL THEN 'weekly_goal'"));
    let t = Utc::now();
    let week = crate::weekly::WeekRow {
        week_start: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
        sessions: 5,
        stars: 3,
        goal_kind: Some("stars".into()),
        goal_target: Some(10),
        reached_at: Some(t),
        reached_kind: Some("sessions".into()),
        reached_target: Some(3),
        bonus_xp: 30,
    };
    let out = crate::weekly::ExportOut {
        goal: crate::weekly::Goal::from_columns(Some("sessions"), Some(5)),
        streak_shields: 2,
        shield_used_notice: Some(4),
        weeks: vec![week.into()],
    };
    let v = serde_json::to_value(out).unwrap();
    assert_eq!(
        v["goal"],
        serde_json::json!({"kind": "sessions", "target": 5})
    );
    assert_eq!(v["streak_shields"], 2);
    assert_eq!(v["shield_used_notice"], 4);
    let w = &v["weeks"][0];
    assert_eq!(w["week_start"], "2026-12-07");
    assert_eq!(
        (w["sessions"].as_i64(), w["stars"].as_i64()),
        (Some(5), Some(3))
    );
    // A reached week shows the goal it reached.
    assert_eq!(
        w["goal"],
        serde_json::json!({"kind": "sessions", "target": 3})
    );
    assert!(w["reached_at"].is_string());
    assert_eq!(w["bonus_xp"], 30);
    assert_eq!(w.as_object().unwrap().len(), 6);
}
