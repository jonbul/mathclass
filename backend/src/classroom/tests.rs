use super::*;
use crate::progress::{SkillRow, WorldRow};
use axum::response::IntoResponse;

fn t(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn flat(sql: &str) -> String {
    sql.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn user(id: i64, is_teacher: bool, is_admin: bool) -> User {
    User {
        id,
        email: "t@example.com".into(),
        username: "teach".into(),
        password_hash: "x".into(),
        is_admin,
        must_change_password: false,
        locale: "en".into(),
        xp: 0,
        streak_days: 0,
        last_active_date: None,
        show_on_leaderboard: true,
        theme: "system".into(),
        learn_view: None,
        created_at: Utc::now(),
        is_teacher,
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

/// Two worlds: w1 = skills 1, 2 (+ extra "money_change" id 3), w2 = skills 4, 5.
fn cur() -> Curriculum {
    let l = || Json(L10n::same("x"));
    let world = |id: i32, key: &str| WorldRow {
        id,
        key: key.into(),
        ord: id,
        title: l(),
        description: l(),
    };
    let skill = |id: i32, key: &str, world_id: i32, ord: i32| SkillRow {
        id,
        key: key.into(),
        world_id,
        ord,
        title: l(),
        description: l(),
    };
    Curriculum {
        worlds: vec![world(1, "numbers"), world(2, "fractions")],
        skills: vec![
            skill(1, "count", 1, 1),
            skill(2, "compare", 1, 2),
            skill(3, "money_change", 1, 3),
            skill(4, "halves", 2, 1),
            skill(5, "thirds", 2, 2),
        ],
    }
}

fn stars(list: &[(i32, i16)]) -> HashMap<i32, SkillProgress> {
    list.iter()
        .map(|(id, s)| {
            (
                *id,
                SkillProgress {
                    stars: *s,
                    ..SkillProgress::default()
                },
            )
        })
        .collect()
}

// ------------------------------------------------------------------ limits

#[test]
fn limits_are_the_contract_values() {
    assert_eq!(MAX_TEACHER_CLASSES, 10);
    assert_eq!(MAX_JOINED_CLASSES, 3);
    assert_eq!(MAX_CLASS_PUPILS, 50);
    assert_eq!(MAX_OPEN_ASSIGNMENTS, 20);
    assert_eq!(PURGE_DAYS, 30);
    for (l, name, max) in [
        (Limit::TeacherClasses, "teacher_classes", 10),
        (Limit::JoinedClasses, "joined_classes", 3),
        (Limit::ClassPupils, "class_pupils", 50),
        (Limit::OpenAssignments, "open_assignments", 20),
    ] {
        assert_eq!((l.name(), l.max()), (name, max));
        assert!(l.check(max - 1).is_ok(), "{name}");
        let e = l.check(max).unwrap_err();
        assert_eq!((e.code(), e.status().as_u16()), ("limit_reached", 409));
        assert!(l.check(max + 5).is_err());
    }
}

#[tokio::test]
async fn limit_reached_body_has_limit_and_max() {
    let res = Limit::JoinedClasses.check(3).unwrap_err().into_response();
    assert_eq!(res.status().as_u16(), 409);
    let b = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(v["error"], "limit_reached");
    assert_eq!(v["limit"], "joined_classes");
    assert_eq!(v["max"], 3);
}

/// The brute-force guard: 10 code attempts per user per 10 minutes, the 11th is refused, other
/// users are not affected.
#[test]
fn join_attempts_are_rate_limited() {
    assert_eq!((JOIN_ATTEMPTS, JOIN_WINDOW_SECS), (10, 600));
    assert_eq!(
        (CLASS_WRITES, ASSIGNMENT_WRITES, WRITES_WINDOW_SECS),
        (30, 60, 3600)
    );
    let l = crate::config::RateLimits::DEFAULT.class_join;
    let rl = crate::auth::RateLimiter::new(l.max, l.window);
    for _ in 0..10 {
        assert!(rl.check("class-join|7"));
    }
    assert!(!rl.check("class-join|7"));
    assert!(rl.check("class-join|8"));
    // 31^8 codes: at 10 tries per 10 minutes a guess is hopeless.
    assert_eq!(CODE_ALPHABET.len().pow(CODE_LEN as u32), 852_891_037_441);
}

/// Preview and join count the attempt before anything else (also invalid bodies/codes);
/// every teacher write checks its limiter before the body.
#[test]
fn limiters_are_checked_first() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/routes/classroom.rs"
    ))
    .unwrap();
    let body_of = |name: &str| {
        let at = src.find(&format!("pub async fn {name}(")).expect(name);
        let rest = &src[at..];
        let end = rest[1..]
            .find("\npub async fn ")
            .map_or(rest.len(), |e| e + 1);
        rest[..end].to_string()
    };
    for (f, check) in [
        ("preview", "check_join_limit("),
        ("join", "check_join_limit("),
        ("create_class", "check_class_writes("),
        ("rename_class", "check_class_writes("),
        ("new_code", "check_class_writes("),
        ("archive_class", "check_class_writes("),
        ("remove_pupil", "check_class_writes("),
        ("create_assignment", "check_assignment_writes("),
        ("close_assignment", "check_assignment_writes("),
    ] {
        let b = body_of(f);
        let c = b.find(check).unwrap_or_else(|| panic!("{f}: no {check}"));
        for later in ["body?", "parse_id(", "normalize_code(", ".begin()"] {
            if let Some(i) = b.find(later) {
                assert!(c < i, "{f}: {later} before the limiter");
            }
        }
    }
    // The body is extracted as a Result so a bad body still counts as an attempt.
    assert!(body_of("preview").contains("body: Result<ApiJson<CodeReq>, AppError>"));
    assert!(body_of("join").contains("body: Result<ApiJson<CodeReq>, AppError>"));
}

// ------------------------------------------------------------------ authz

#[test]
fn only_teachers_pass_the_teacher_gate() {
    let e = require_teacher(user(1, false, false)).unwrap_err();
    assert_eq!((e.code(), e.status().as_u16()), ("forbidden", 403));
    // The admin is not a teacher unless granted.
    assert!(require_teacher(user(1, false, true)).is_err());
    assert!(require_teacher(user(1, true, false)).is_ok());
}

#[test]
fn a_class_is_only_visible_to_its_teacher() {
    assert!(check_owner(Some(5), 5).is_ok());
    for (owner, caller) in [(Some(5), 6), (None, 5)] {
        let e = check_owner(owner, caller).unwrap_err();
        // Another teacher's class looks exactly like an unknown one.
        assert_eq!((e.code(), e.status().as_u16()), ("not_found", 404));
        assert_eq!(e.to_string(), "class not found");
    }
    assert!(check_active(None).is_ok());
    let e = check_active(Some(Utc::now())).unwrap_err();
    assert_eq!((e.code(), e.status().as_u16()), ("class_archived", 409));
    for bad in ["", "0", "-3", "abc", "1.5", "99999999999999999999"] {
        assert_eq!(
            parse_id(bad, "class").unwrap_err().code(),
            "not_found",
            "{bad:?}"
        );
    }
    assert_eq!(parse_id("42", "class").unwrap(), 42);
}

/// Every teacher statement carries the ownership condition itself, and every member query is
/// limited to the members of the class.
#[test]
fn queries_enforce_ownership_and_membership() {
    for sql in [
        OWNED_CLASS_SQL,
        LOCK_OWNED_CLASS_SQL,
        RENAME_CLASS_SQL,
        NEW_CODE_SQL,
        ARCHIVE_CLASS_SQL[0],
        ARCHIVE_CLASS_SQL[1],
        ARCHIVE_CLASS_SQL[2],
    ] {
        let f = flat(sql);
        assert!(
            f.contains("id = $1 AND teacher_id = $2")
                || f.contains("c.id = $1 AND c.teacher_id = $2"),
            "{f}"
        );
    }
    for sql in [
        MEMBERS_PROGRESS_SQL,
        MEMBERS_UNLOCKS_SQL,
        MEMBERS_WEEK_SESSIONS_SQL,
        MEMBERS_ANSWERS_SQL,
        MEMBERS_PRACTICE_SQL,
        MEMBERS_EXAMS_SQL,
    ] {
        let f = flat(sql);
        assert!(f.contains("JOIN class_members m ON m.user_id ="), "{f}");
        assert!(f.contains("m.class_id = $1"), "{f}");
    }
    assert!(flat(MEMBERS_SQL)
        .contains("FROM class_members m JOIN users u ON u.id = m.user_id WHERE m.class_id = $1"));
    // Pupil side: own memberships only.
    assert!(flat(PUPIL_ASSIGNMENTS_SQL).contains("m.class_id = a.class_id AND m.user_id = $1"));
    assert!(flat(MY_CLASSES_SQL).contains("WHERE m.user_id = $1"));
    assert!(flat(LEAVE_SQL).contains("class_id = $1 AND user_id = $2"));
    assert!(flat(MY_PRACTICE_SQL).contains("WHERE user_id = $1"));
    assert!(flat(MY_EXAMS_SQL).contains("WHERE user_id = $1"));
    // Archived classes never match a code and aren't listed for pupils.
    assert!(flat(FIND_CLASS_BY_CODE_SQL).contains("c.archived_at IS NULL"));
    assert!(flat(MY_CLASSES_SQL).contains("c.archived_at IS NULL"));
    // Assignments: always scoped to the class.
    assert!(flat(ONE_ASSIGNMENT_SQL).contains("WHERE a.class_id = $1 AND a.id = $2"));
    assert!(flat(CLOSE_ASSIGNMENT_SQL).contains("WHERE class_id = $1 AND id = $2"));
    assert!(flat(REMOVE_PUPIL_SQL).contains("m.class_id = $1"));
}

// ------------------------------------------------------------------ privacy

/// A teacher sees exactly these fields of a pupil — nothing else (no email, id, XP, friends…).
#[test]
fn the_teacher_sees_only_the_documented_pupil_fields() {
    let c = cur();
    let m = MemberRow {
        user_id: 77,
        username: "ana".into(),
        xp: 900,
        last_active_date: Some(d("2026-12-15")),
        joined_at: t("2026-12-01T10:00:00Z"),
        avatar: None,
    };
    let p = UserProgress {
        skills: stars(&[(1, 3), (2, 2), (4, 1)]),
        exam_worlds: HashSet::new(),
    };
    let out = pupil_out(&m, &p, &c, 5, vec![]);
    let v = serde_json::to_value(&out).unwrap();
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "avatar",
            "current_world",
            "joined_at",
            "last_active_date",
            "level",
            "sessions_this_week",
            "stars_total",
            "username",
            "weak_skills"
        ]
    );
    assert_eq!(v["level"], 4);
    assert_eq!(v["stars_total"], 6);
    assert_eq!(v["current_world"], "fractions");
    assert_eq!(v["last_active_date"], "2026-12-15");
    // Cycle 40: the avatar (default derived from the id, which itself is never sent).
    assert_eq!(
        v["avatar"],
        crate::avatar::Avatar::default_for(77).to_json()
    );
    let s = v.to_string();
    assert!(
        !s.contains("900") && !s.contains("77") && !s.contains('@'),
        "{s}"
    );
    // Every field the teacher sees is announced before joining.
    for k in keys {
        if k != "joined_at" {
            assert!(SHARED.contains(&k), "{k} not in SHARED");
        }
    }
}

#[test]
fn class_queries_never_read_private_columns() {
    let all: Vec<&str> = [
        OWNED_CLASS_SQL,
        TEACHER_CLASSES_SQL,
        MEMBERS_SQL,
        MEMBERS_PROGRESS_SQL,
        MEMBERS_UNLOCKS_SQL,
        MEMBERS_WEEK_SESSIONS_SQL,
        MEMBERS_ANSWERS_SQL,
        MEMBERS_PRACTICE_SQL,
        MEMBERS_EXAMS_SQL,
        TEACHER_ASSIGNMENTS_SQL,
        PUPIL_ASSIGNMENTS_SQL,
        FIND_CLASS_BY_CODE_SQL,
        MY_CLASSES_SQL,
        TEACHERS_SQL,
    ]
    .to_vec();
    for sql in all {
        let f = flat(sql);
        for secret in [
            "email",
            "password",
            "token",
            "friend",
            "duel",
            "suggestion",
            "user_answer, ",
            "SELECT *",
            "badge",
        ] {
            assert!(!f.contains(secret), "{secret} in {f}");
        }
    }
    // Members: id/username/xp/last active/joined only.
    assert!(flat(MEMBERS_SQL).starts_with(
        "SELECT u.id, u.username, u.xp, u.last_active_date, m.joined_at, u.avatar FROM"
    ));
}

#[test]
fn privacy_text_in_five_languages() {
    let p = privacy_text();
    for (i, s) in p.all().into_iter().enumerate() {
        assert!(s.len() > 200, "{i}");
        assert!(!s.contains('\''), "ASCII apostrophe in {s}");
        assert!(s.contains("30"), "{s}");
    }
    assert!(p.ca.contains('’'));
    for bad in [
        " de el ", " a el ", " de o ", " de a ", " en o ", " en a ", " de os ", " de as ",
    ] {
        assert!(!p.gl.contains(bad), "Galician contraction missing: {bad}");
    }
    assert!(p.gl.contains("desta") && p.gl.contains("dos últimos"));
    assert!(p.es.contains("correo") && p.en.contains("email"));
    assert_eq!(SHARED.len(), 11);
    // Cycle 40: the avatar is announced in every language.
    assert!(p.en.contains("your avatar") && p.es.contains("tu avatar"));
    assert!(p.eu.contains("avatarra") && p.ca.contains("el teu avatar"));
    assert!(p.gl.contains("o teu avatar"));
}

// ------------------------------------------------------------------ class name

#[test]
fn class_names_are_validated_like_usernames() {
    for ok in [
        "5B Maths",
        "Matemáticas 3º ESO",
        "Mates d’Anna",
        "Klasea (A)",
        "Grupo #2",
        "Cono y cilindro",
        "La disputa",
        "a",
        &"x".repeat(40),
    ] {
        assert!(validate_class_name(ok).is_ok(), "{ok:?}");
    }
    assert!(validate_class_name("  5B  Maths ".trim()).is_err());
    assert_eq!(validate_class_name("  5B Maths  ").unwrap(), "5B Maths");
    for bad in [
        "",
        "   ",
        &"x".repeat(41),
        "a  b",
        "<b>hi</b>",
        "http://x.com",
        "a\nb",
        "tab\there",
        "hello!",
        "a@b",
        "emoji 😀",
    ] {
        let e = validate_class_name(bad).unwrap_err();
        assert_eq!(e.code(), "validation_error", "{bad:?}");
    }
    for bad in [
        "Fuck class",
        "clase de MIERDA",
        "putakume",
        "fuckyou",
        "Los Gilipollas",
        "merda total",
        "carallo",
        "hijoputa",
        "Cabrón",
    ] {
        let e = validate_class_name(bad).unwrap_err();
        assert_eq!(e.to_string(), NAME_BLOCKED, "{bad:?}");
    }
}

#[test]
fn blocked_check_ignores_accents_case_leet_and_separators() {
    for bad in [
        "fúck",
        "FÚCK",
        "Fùck class",
        "kaka",
        "KAKA",
        "ostia",
        "Óstia",
        "hóstia",
        "COÑO",
        "cóño",
        "mi3rd4",
        "M1ERD4",
        "f u c k",
        "f-u-c-k",
        "F.U.C.K",
        "k a k a",
        "o-s-t-i-a",
        "5hit",
        "sh1t",
        "pvt4 y 5h1t",
        "fúckyou",
        "Gilipóllas",
        "put4",
    ] {
        assert!(has_blocked_word(bad), "{bad:?}");
    }
    assert!(has_blocked_word("$hit"));
    assert!(has_blocked_word("put@"));
    for bad in ["fúck", "FÚCK", "kaka", "ostia", "f u c k", "k4k4", "0stia"] {
        let e = validate_class_name(bad).unwrap_err();
        assert_eq!(e.to_string(), NAME_BLOCKED, "{bad:?}");
    }
}

#[test]
fn blocked_check_keeps_normal_names() {
    for ok in [
        "Escunthorpe",
        "Scunthorpe",
        "Clase de 3ºA",
        "Matemáticas",
        "MATEMÁTICAS 4º B",
        "Cono de helado",
        "Computadora",
        "Clase 1 A",
        "5A Maths",
        "Ikasgela 2B",
        "Classe de 4t",
        "Álgebra y cálculo",
        "Año 2025",
        "Pass the class",
        "Grupo A B C",
        "Sexto B",
        "Kakadu",
    ] {
        assert!(!has_blocked_word(ok), "{ok:?}");
        assert!(validate_class_name(ok).is_ok(), "{ok:?}");
    }
}

#[test]
fn blocked_lists_are_in_folded_form() {
    for w in BLOCKED_WORDS.iter().chain(BLOCKED_PARTS) {
        assert_eq!(fold_for_check(w), *w, "{w:?}");
    }
}

// ------------------------------------------------------------------ codes

#[test]
fn join_codes_are_unambiguous_and_case_insensitive() {
    assert_eq!(CODE_ALPHABET.len(), 31);
    for c in ['I', 'L', 'O', '0', '1'] {
        assert!(!CODE_ALPHABET.contains(c), "{c}");
    }
    let mut rng = rand::thread_rng();
    let codes: HashSet<String> = (0..200).map(|_| new_code(&mut rng)).collect();
    assert!(codes.len() > 195);
    for c in &codes {
        assert_eq!(c.len(), 8);
        assert!(c.chars().all(|ch| CODE_ALPHABET.contains(ch)), "{c}");
        assert_eq!(normalize_code(&c.to_lowercase()).unwrap(), *c);
    }
    assert_eq!(normalize_code(" k7qx-2mpa ").unwrap(), "K7QX2MPA");
    assert_eq!(normalize_code("K7QX 2MPA").unwrap(), "K7QX2MPA");
    for bad in [
        "",
        "K7QX2MP",
        "K7QX2MPAA",
        "K7QX2MP0",
        "K7QX2MPI",
        "K7QX2MP!",
        "ÄÄÄÄÄÄÄÄ",
    ] {
        assert_eq!(
            normalize_code(bad).unwrap_err().code(),
            "validation_error",
            "{bad:?}"
        );
    }
}

// ------------------------------------------------------------------ joining

#[test]
fn join_rules_in_contract_order() {
    let ok = JoinState {
        teacher_id: 1,
        already_member: false,
        joined_count: 2,
        pupils: 49,
    };
    assert!(check_join(2, &ok).is_ok());
    let code = |s: JoinState, caller| check_join(caller, &s).unwrap_err().code();
    // Own class wins over everything else.
    assert_eq!(
        code(
            JoinState {
                already_member: true,
                joined_count: 3,
                pupils: 50,
                ..ok
            },
            1
        ),
        "own_class"
    );
    assert_eq!(
        code(
            JoinState {
                already_member: true,
                joined_count: 3,
                ..ok
            },
            2
        ),
        "already_member"
    );
    let e = check_join(
        2,
        &JoinState {
            joined_count: 3,
            pupils: 50,
            ..ok
        },
    )
    .unwrap_err();
    assert!(matches!(
        e,
        AppError::LimitReached {
            limit: "joined_classes",
            max: 3
        }
    ));
    let e = check_join(2, &JoinState { pupils: 50, ..ok }).unwrap_err();
    assert!(matches!(
        e,
        AppError::LimitReached {
            limit: "class_pupils",
            max: 50
        }
    ));
    assert_eq!(
        code(
            JoinState {
                teacher_id: 2,
                ..ok
            },
            2
        ),
        "own_class"
    );
}

#[test]
fn joining_needs_the_privacy_confirmation() {
    assert!(check_privacy_accepted(Some(true)).is_ok());
    for v in [None, Some(false)] {
        assert_eq!(
            check_privacy_accepted(v).unwrap_err().code(),
            "validation_error"
        );
    }
}

/// The join locks the caller and the class row, so the limits hold under parallel joins.
#[test]
fn join_locks_the_class_row() {
    assert!(flat(FIND_CLASS_BY_CODE_SQL).ends_with("FOR UPDATE OF c"));
    assert!(flat(LOCK_OWNED_CLASS_SQL).ends_with("FOR UPDATE"));
    let j = flat(JOIN_STATE_SQL);
    assert!(j.contains("c.archived_at IS NULL"), "{j}");
}

// ------------------------------------------------------------------ assignments

fn practice(skill: i32, start: &str, end: Option<&str>, stars: Option<i16>) -> PracticeAttempt {
    PracticeAttempt {
        skill_id: skill,
        started_at: t(start),
        finished_at: end.map(t),
        stars,
    }
}

#[test]
fn skill_assignment_status() {
    let created = t("2026-12-10T10:00:00Z");
    let st = |p: Vec<PracticeAttempt>| {
        status(
            Target::Skill(7),
            created,
            &PupilFacts {
                practice: p,
                ..PupilFacts::default()
            },
        )
    };
    assert_eq!(st(vec![]), Status::NotStarted);
    // Stars from before the assignment don't count.
    assert_eq!(
        st(vec![practice(
            7,
            "2026-12-09T10:00:00Z",
            Some("2026-12-09T10:05:00Z"),
            Some(3)
        )]),
        Status::NotStarted
    );
    // Another skill doesn't count.
    assert_eq!(
        st(vec![practice(
            8,
            "2026-12-11T10:00:00Z",
            Some("2026-12-11T10:05:00Z"),
            Some(3)
        )]),
        Status::NotStarted
    );
    // Started after creation, still running or finished with < 2 stars.
    assert_eq!(
        st(vec![practice(7, "2026-12-11T10:00:00Z", None, None)]),
        Status::InProgress
    );
    assert_eq!(
        st(vec![practice(
            7,
            "2026-12-11T10:00:00Z",
            Some("2026-12-11T10:05:00Z"),
            Some(1)
        )]),
        Status::InProgress
    );
    // Exactly 2 stars after creation: done; 3 too.
    assert_eq!(
        st(vec![practice(
            7,
            "2026-12-11T10:00:00Z",
            Some("2026-12-11T10:05:00Z"),
            Some(2)
        )]),
        Status::Done
    );
    // A session started before but finished after creation with >= 2 stars: done.
    assert_eq!(
        st(vec![practice(
            7,
            "2026-12-10T09:58:00Z",
            Some("2026-12-10T10:03:00Z"),
            Some(3)
        )]),
        Status::Done
    );
    // Done is never undone by a later worse session.
    assert_eq!(
        st(vec![
            practice(
                7,
                "2026-12-11T10:00:00Z",
                Some("2026-12-11T10:05:00Z"),
                Some(3)
            ),
            practice(
                7,
                "2026-12-12T10:00:00Z",
                Some("2026-12-12T10:05:00Z"),
                Some(0)
            ),
        ]),
        Status::Done
    );
    // Exam data never completes a skill assignment.
    let f = PupilFacts {
        passed_worlds: HashSet::from([7]),
        completed_worlds: HashSet::from([7]),
        exams: vec![ExamAttempt {
            world_id: 7,
            started_at: t("2026-12-11T00:00:00Z"),
        }],
        ..PupilFacts::default()
    };
    assert_eq!(status(Target::Skill(7), created, &f), Status::NotStarted);
}

#[test]
fn exam_assignment_status() {
    let created = t("2026-12-10T10:00:00Z");
    let st = |f: PupilFacts| status(Target::Exam(3), created, &f);
    assert_eq!(st(PupilFacts::default()), Status::NotStarted);
    let attempt = |s: &str| ExamAttempt {
        world_id: 3,
        started_at: t(s),
    };
    // A failed attempt from before the assignment doesn't count.
    assert_eq!(
        st(PupilFacts {
            exams: vec![attempt("2026-12-09T00:00:00Z")],
            ..PupilFacts::default()
        }),
        Status::NotStarted
    );
    assert_eq!(
        st(PupilFacts {
            exams: vec![attempt("2026-12-11T00:00:00Z")],
            ..PupilFacts::default()
        }),
        Status::InProgress
    );
    // Passed (once, ever) or the world completed by stars: done.
    assert_eq!(
        st(PupilFacts {
            passed_worlds: HashSet::from([3]),
            ..PupilFacts::default()
        }),
        Status::Done
    );
    assert_eq!(
        st(PupilFacts {
            completed_worlds: HashSet::from([3]),
            ..PupilFacts::default()
        }),
        Status::Done
    );
    // Other worlds don't count.
    assert_eq!(
        st(PupilFacts {
            passed_worlds: HashSet::from([4]),
            exams: vec![ExamAttempt {
                world_id: 4,
                started_at: t("2026-12-11T00:00:00Z")
            }],
            ..PupilFacts::default()
        }),
        Status::NotStarted
    );
    // Practice sessions never complete an exam assignment.
    assert_eq!(
        st(PupilFacts {
            practice: vec![practice(
                3,
                "2026-12-11T10:00:00Z",
                Some("2026-12-11T10:05:00Z"),
                Some(3)
            )],
            ..PupilFacts::default()
        }),
        Status::NotStarted
    );
}

#[test]
fn completed_worlds_follow_the_exam_rule() {
    let c = cur();
    // Extra skill (id 3) doesn't count.
    assert_eq!(
        completed_worlds(&c, stars(&[(1, 2), (2, 3)])),
        HashSet::from([1])
    );
    assert!(completed_worlds(&c, stars(&[(1, 2), (2, 1), (3, 3)])).is_empty());
    assert_eq!(
        completed_worlds(&c, stars(&[(1, 3), (2, 3), (4, 2), (5, 2)])),
        HashSet::from([1, 2])
    );
}

#[test]
fn status_serializes_and_counts() {
    assert_eq!(
        serde_json::to_value(Status::NotStarted).unwrap(),
        "not_started"
    );
    assert_eq!(
        serde_json::to_value(Status::InProgress).unwrap(),
        "in_progress"
    );
    assert_eq!(serde_json::to_value(Status::Done).unwrap(), "done");
    let c = StatusCounts::of([
        Status::Done,
        Status::Done,
        Status::NotStarted,
        Status::InProgress,
    ]);
    assert_eq!((c.not_started, c.in_progress, c.done), (1, 1, 2));
}

#[test]
fn assignment_body_validation() {
    assert_eq!(
        target_key(Some("a".into()), None).unwrap(),
        TargetKey::Skill("a".into())
    );
    assert_eq!(
        target_key(None, Some("w".into())).unwrap(),
        TargetKey::Exam("w".into())
    );
    for (s, w) in [
        (None, None),
        (Some("a".to_string()), Some("w".to_string())),
        (Some(String::new()), None),
        (None, Some(String::new())),
    ] {
        assert_eq!(target_key(s, w).unwrap_err().code(), "validation_error");
    }
    let today = d("2026-12-16");
    assert_eq!(parse_due_date(None, today).unwrap(), None);
    assert_eq!(
        parse_due_date(Some("2026-12-16"), today).unwrap(),
        Some(today)
    );
    assert_eq!(
        parse_due_date(Some("2027-12-16"), today).unwrap(),
        Some(d("2027-12-16"))
    );
    for bad in [
        "2026-12-15",
        "2027-12-17",
        "2026-13-01",
        "16/12/2026",
        "2026-12-1",
        "",
        "tomorrow",
    ] {
        assert_eq!(
            parse_due_date(Some(bad), today).unwrap_err().code(),
            "validation_error",
            "{bad}"
        );
    }
}

/// The same target can't be open twice in a class; the open-count query looks at open ones only.
#[test]
fn open_assignment_queries() {
    let f = flat(OPEN_ASSIGNMENT_STATE_SQL);
    assert!(
        f.contains("WHERE class_id = $1 AND closed_at IS NULL"),
        "{f}"
    );
    assert!(f.contains("skill_id IS NOT DISTINCT FROM $2 AND world_id IS NOT DISTINCT FROM $3"));
    assert!(flat(CLOSE_ASSIGNMENT_SQL).contains("closed_at IS NULL"));
    // Pupils' strip: open ones of active classes; the badge counts closed ones too.
    assert!(flat(PUPIL_ASSIGNMENTS_SQL).contains("(NOT $2 OR a.closed_at IS NULL)"));
    // Status facts: practice only (not mistakes sessions), started or finished since creation.
    for sql in [MEMBERS_PRACTICE_SQL, MY_PRACTICE_SQL] {
        let f = flat(sql);
        assert!(f.contains("kind = 'practice'"), "{f}");
        assert!(
            f.contains("created_at >= $3 OR") && f.contains("finished_at >= $3)"),
            "{f}"
        );
    }
}

fn arow(id: i64, created: &str, closed: Option<&str>, due: Option<&str>) -> AssignmentRow {
    AssignmentRow {
        id,
        class_id: 1,
        class_name: "5B".into(),
        skill_id: Some(1),
        skill_key: Some("count".into()),
        world_id: 1,
        world_key: "numbers".into(),
        title: Json(L10n::same("Count")),
        due_date: due.map(d),
        created_at: t(created),
        closed_at: closed.map(t),
    }
}

#[test]
fn assignment_ordering_and_shapes() {
    let mut rows = vec![
        arow(
            1,
            "2026-12-01T00:00:00Z",
            Some("2026-12-05T00:00:00Z"),
            None,
        ),
        arow(2, "2026-12-02T00:00:00Z", None, None),
        arow(3, "2026-12-03T00:00:00Z", None, None),
        arow(
            4,
            "2026-12-01T00:00:00Z",
            Some("2026-12-06T00:00:00Z"),
            None,
        ),
    ];
    sort_teacher_assignments(&mut rows);
    assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [3, 2, 4, 1]);

    let mut p: Vec<PupilAssignmentOut> = [
        arow(1, "2026-12-01T00:00:00Z", None, None),
        arow(2, "2026-12-02T00:00:00Z", None, Some("2026-12-20")),
        arow(3, "2026-12-03T00:00:00Z", None, Some("2026-12-18")),
        arow(4, "2026-12-01T00:00:00Z", None, Some("2026-12-20")),
    ]
    .iter()
    .map(|a| a.pupil_out(Status::NotStarted))
    .collect();
    sort_pupil_assignments(&mut p);
    assert_eq!(p.iter().map(|r| r.id).collect::<Vec<_>>(), [3, 4, 2, 1]);
    let v = serde_json::to_value(&p[0]).unwrap();
    assert_eq!(v["due_date"], "2026-12-18");
    assert_eq!(v["kind"], "skill");
    assert_eq!(v["status"], "not_started");
    assert_eq!(v["created_at"], "2026-12-03T00:00:00Z");
    assert_eq!(v.as_object().unwrap().len(), 11);

    let mut exam = arow(9, "2026-12-01T00:00:00Z", None, None);
    exam.skill_id = None;
    exam.skill_key = None;
    assert_eq!(exam.target(), Target::Exam(1));
    let out = exam.teacher_out(vec![
        PupilStatus {
            username: "ana".into(),
            status: Status::Done,
        },
        PupilStatus {
            username: "bea".into(),
            status: Status::NotStarted,
        },
    ]);
    let v = serde_json::to_value(&out).unwrap();
    assert_eq!(v["kind"], "exam");
    assert!(v["skill_id"].is_null());
    assert_eq!(v["counts"]["done"], 1);
    assert_eq!(v["counts"]["not_started"], 1);
    assert_eq!(v["pupils"][0]["status"], "done");
    // Pupils appear by username and status only.
    assert_eq!(v["pupils"][0].as_object().unwrap().len(), 2);
}

// ------------------------------------------------------------------ class view

#[test]
fn weak_skills_rule() {
    let order: HashMap<i32, (usize, String)> = (1..=6)
        .map(|i| (i, (i as usize, format!("s{i}"))))
        .collect();
    let r = |skill_id, answers, correct| SkillAnswers {
        skill_id,
        answers,
        correct,
    };
    let rows = [
        r(1, 9, 0),   // < 10 answers: ignored
        r(2, 10, 8),  // 0.8: not weak
        r(3, 10, 7),  // 0.7
        r(4, 20, 10), // 0.5
        r(5, 10, 5),  // 0.5, fewer answers than skill 4
        r(6, 40, 0),  // 0.0
    ];
    let w = weak_skills(&rows, &order);
    assert_eq!(
        w.iter().map(|w| w.skill_id).collect::<Vec<_>>(),
        [6, 4, 5],
        "{w:?}"
    );
    assert_eq!(w[1].accuracy, 0.5);
    assert_eq!(w[1].skill_key, "s4");
    assert!(weak_skills(&[r(1, 12, 12)], &order).is_empty());
    assert_eq!(weak_skills(&[r(1, 3, 1)], &order), vec![]);
    let w = weak_skills(&[r(2, 30, 20)], &order);
    assert_eq!(w[0].accuracy, 0.67);
    // Unknown skill ids are skipped.
    assert!(weak_skills(&[r(99, 30, 0)], &order).is_empty());
}

#[test]
fn current_world_and_star_histogram() {
    let c = cur();
    assert_eq!(current_world(&c, &HashSet::new()), None);
    assert_eq!(
        current_world(&c, &HashSet::from([1])).as_deref(),
        Some("numbers")
    );
    assert_eq!(
        current_world(&c, &HashSet::from([1, 2, 4])).as_deref(),
        Some("fractions")
    );
    let a = UserProgress {
        skills: stars(&[(1, 3), (2, 1)]),
        ..UserProgress::default()
    };
    let b = UserProgress {
        skills: stars(&[(1, 2)]),
        ..UserProgress::default()
    };
    let none = UserProgress::default();
    assert_eq!(star_histogram(1, [&a, &b, &none]), [1, 0, 1, 1]);
    assert_eq!(star_histogram(2, [&a, &b, &none]), [2, 1, 0, 0]);
    assert_eq!(star_histogram(5, [&a, &b, &none]).iter().sum::<i64>(), 3);
}

#[test]
fn members_sort_case_insensitively() {
    let m = |n: &str| MemberRow {
        user_id: 1,
        username: n.into(),
        xp: 0,
        last_active_date: None,
        joined_at: Utc::now(),
        avatar: None,
    };
    let mut v = vec![m("carl"), m("Bea"), m("ana"), m("bea")];
    sort_members(&mut v);
    assert_eq!(
        v.iter().map(|m| m.username.as_str()).collect::<Vec<_>>(),
        ["ana", "Bea", "bea", "carl"]
    );
}

#[test]
fn archived_class_hides_the_code_and_shows_the_purge_date() {
    let row = ClassRow {
        id: 1,
        teacher_id: 2,
        name: "5B".into(),
        join_code: "K7QX2MPA".into(),
        created_at: t("2026-12-01T00:00:00Z"),
        archived_at: None,
        pupils: 3,
        open_assignments: 1,
    };
    let v = serde_json::to_value(row.to_out()).unwrap();
    assert_eq!(v["join_code"], "K7QX2MPA");
    assert!(v["purge_at"].is_null());
    assert!(v.get("teacher_id").is_none());
    let row = ClassRow {
        archived_at: Some(t("2026-12-10T08:00:00Z")),
        ..row
    };
    let v = serde_json::to_value(row.to_out()).unwrap();
    assert!(v["join_code"].is_null());
    assert_eq!(v["purge_at"], "2027-01-09T08:00:00Z");
    assert_eq!(v["archived_at"], "2026-12-10T08:00:00Z");
}

/// Archiving / revoking: members leave and open assignments close; purge after 30 days.
#[test]
fn archive_revoke_and_purge_statements() {
    let a: Vec<String> = ARCHIVE_CLASS_SQL.iter().map(|s| flat(s)).collect();
    assert!(a[0].starts_with("DELETE FROM class_members"));
    assert!(a[1].contains("SET closed_at = now() WHERE closed_at IS NULL"));
    assert!(a[2].contains("SET archived_at = now()"));
    let r: Vec<String> = ARCHIVE_ALL_SQL.iter().map(|s| flat(s)).collect();
    assert!(r[0].starts_with("DELETE FROM class_members"));
    assert!(r.iter().all(|s| s.contains("teacher_id = $1")));
    assert!(flat(REVOKE_TEACHER_SQL).contains("AND is_teacher"));
    assert!(flat(GRANT_TEACHER_SQL).contains("COALESCE(teacher_since, now())"));
    for s in PURGE_SQL {
        assert!(s.contains("interval '30 days'"), "{s}");
    }
    assert!(PURGE_SQL.last().unwrap().starts_with("DELETE FROM classes"));
}

#[test]
fn closed_assignments_listed_are_capped() {
    assert!(flat(TEACHER_ASSIGNMENTS_SQL).contains(&format!("LIMIT {MAX_CLOSED_LISTED})")));
}
