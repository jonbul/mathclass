use super::*;
use crate::curriculum::WORLDS;
use crate::generators;
use axum::http::StatusCode;
use rand::{rngs::StdRng, SeedableRng};

const ME: i64 = 1;
const BOB: i64 = 2;

fn t0() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-06T10:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn mins(m: i64) -> DateTime<Utc> {
    t0() + Duration::minutes(m)
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn code(r: Result<(), AppError>) -> Option<(StatusCode, &'static str)> {
    r.err().map(|e| (e.status(), e.code()))
}

/// A finished play: `correct` right, took `ms`.
fn played(user_id: i64, correct: i32, ms: i64) -> Play {
    Play {
        user_id,
        started_at: t0(),
        deadline: mins(30),
        finished_at: Some(t0() + Duration::milliseconds(ms)),
        correct_count: Some(correct),
        duration_ms: Some(ms),
    }
}

fn running(user_id: i64, started_min: i64) -> Play {
    Play {
        user_id,
        started_at: mins(started_min),
        deadline: mins(started_min + PLAY_MINUTES),
        finished_at: None,
        correct_count: None,
        duration_ms: None,
    }
}

fn record(status: Status) -> DuelRecord {
    DuelRecord {
        id: Uuid::nil(),
        challenger_id: ME,
        challenged_id: BOB,
        skill_id: 8,
        total: 10,
        status: status.as_str().into(),
        created_at: t0(),
        accepted_at: None,
        expires_at: pending_expiry(t0()),
        ended_at: None,
        result: None,
        forfeit: false,
        end_reason: None,
        rematch_of: None,
    }
}

fn brief() -> (FriendBrief, SkillBrief) {
    (
        FriendBrief::new("Bob".into(), 450, crate::avatar::Avatar::default_for(BOB)),
        SkillBrief {
            id: 8,
            key: "add_within_100".into(),
            world_key: "addition_subtraction".into(),
            title: L10n::same("Add"),
        },
    )
}

fn view_as(d: &DuelRecord, viewer: i64, plays: &[Play], reactions: &[(i64, String)]) -> DuelOut {
    let (f, s) = brief();
    view(d, viewer, plays, reactions, f, s, mins(60)).unwrap()
}

// ------------------------------------------------------------------ scoring

#[test]
fn score_then_time_then_draw() {
    assert_eq!(winner((8, 90_000), (7, 10_000)), Winner::Challenger);
    assert_eq!(winner((6, 10_000), (7, 90_000)), Winner::Challenged);
    // Same score: shorter time wins.
    assert_eq!(winner((7, 60_000), (7, 61_000)), Winner::Challenger);
    assert_eq!(winner((7, 61_000), (7, 60_000)), Winner::Challenged);
    // Same score and time: draw.
    assert_eq!(winner((7, 60_000), (7, 60_000)), Winner::Draw);
    assert_eq!(winner((0, 0), (0, 0)), Winner::Draw);
}

#[test]
fn outcome_from_each_side() {
    assert_eq!(
        Winner::Challenger.outcome_for(Role::Challenger),
        Outcome::Win
    );
    assert_eq!(
        Winner::Challenger.outcome_for(Role::Challenged),
        Outcome::Loss
    );
    assert_eq!(
        Winner::Challenged.outcome_for(Role::Challenged),
        Outcome::Win
    );
    assert_eq!(
        Winner::Challenged.outcome_for(Role::Challenger),
        Outcome::Loss
    );
    assert_eq!(Winner::Draw.outcome_for(Role::Challenger), Outcome::Draw);
    for w in [Winner::Challenger, Winner::Challenged, Winner::Draw] {
        assert_eq!(Winner::parse(w.as_str()), Some(w));
    }
    assert_eq!(Winner::parse("me"), None);
}

#[test]
fn play_score_needs_a_finished_play() {
    assert_eq!(played(ME, 7, 1000).score(), Some((7, 1000)));
    assert_eq!(running(ME, 0).score(), None);
}

// ------------------------------------------------------------------ lifecycle

#[test]
fn deadlines() {
    assert_eq!(pending_expiry(t0()), t0() + Duration::hours(48));
    assert_eq!(active_expiry(t0()), t0() + Duration::hours(72));
    // A play lasts 30 minutes ...
    assert_eq!(play_deadline(t0(), t0() + Duration::hours(5)), mins(30));
    // ... but never past the duel's own deadline.
    assert_eq!(play_deadline(t0(), mins(10)), mins(10));
    let p = running(ME, 0);
    assert!(!p.is_overdue(mins(29)));
    assert!(p.is_overdue(mins(30)));
    assert!(!played(ME, 1, 1).is_overdue(mins(90)));
}

#[test]
fn pending_expires_after_48_hours_without_result() {
    let exp = pending_expiry(t0());
    let c = played(ME, 9, 1000);
    assert_eq!(
        resolve(
            Status::Pending,
            exp,
            Some(&c),
            None,
            exp - Duration::seconds(1)
        ),
        Transition::Stay
    );
    // Even if the challenger already played: expired, no result.
    assert_eq!(
        resolve(Status::Pending, exp, Some(&c), None, exp),
        Transition::Expire { ended_at: exp }
    );
}

#[test]
fn active_finishes_as_soon_as_both_played() {
    let exp = active_expiry(t0());
    let c = played(ME, 7, 50_000);
    let d = played(BOB, 7, 40_000);
    assert_eq!(
        resolve(Status::Active, exp, Some(&c), Some(&d), mins(90)),
        Transition::Finish {
            winner: Winner::Challenged,
            forfeit: false,
            ended_at: mins(90)
        }
    );
    // One played, other still has time (or is playing): stays active.
    assert_eq!(
        resolve(Status::Active, exp, Some(&c), None, mins(90)),
        Transition::Stay
    );
    let r = running(BOB, 80);
    assert_eq!(
        resolve(Status::Active, exp, Some(&c), Some(&r), mins(90)),
        Transition::Stay
    );
}

#[test]
fn active_expiry_forfeits_whoever_did_not_play() {
    let exp = active_expiry(t0());
    let c = played(ME, 2, 50_000);
    let d = played(BOB, 1, 40_000);
    assert_eq!(
        resolve(Status::Active, exp, Some(&c), None, exp),
        Transition::Finish {
            winner: Winner::Challenger,
            forfeit: true,
            ended_at: exp
        }
    );
    assert_eq!(
        resolve(
            Status::Active,
            exp,
            None,
            Some(&d),
            exp + Duration::hours(5)
        ),
        Transition::Finish {
            winner: Winner::Challenged,
            forfeit: true,
            ended_at: exp
        }
    );
    // Neither played: expired, no result.
    assert_eq!(
        resolve(Status::Active, exp, None, None, exp),
        Transition::Expire { ended_at: exp }
    );
    // Closed duels never change.
    for s in [
        Status::Finished,
        Status::Declined,
        Status::Cancelled,
        Status::Expired,
    ] {
        assert_eq!(resolve(s, exp, Some(&c), None, exp), Transition::Stay);
    }
}

#[test]
fn statuses() {
    for s in [
        Status::Pending,
        Status::Active,
        Status::Finished,
        Status::Declined,
        Status::Cancelled,
        Status::Expired,
    ] {
        assert_eq!(Status::parse(s.as_str()), Some(s));
        assert_eq!(serde_json::to_value(s).unwrap(), s.as_str());
        assert_eq!(s.is_open(), matches!(s, Status::Pending | Status::Active));
    }
    assert_eq!(Status::parse("open"), None);
}

// ------------------------------------------------------------------ creation

fn ok_ctx() -> CreateCtx {
    CreateCtx {
        is_self: false,
        friends: true,
        skill_known: true,
        unlocked_for_me: true,
        unlocked_for_friend: true,
        open_pair_duel: None,
        my_open: 0,
        friend_open: 0,
    }
}

#[test]
fn only_friends_can_duel() {
    assert_eq!(check_create(&ok_ctx()).ok(), Some(()));
    let c = CreateCtx {
        friends: false,
        ..ok_ctx()
    };
    assert_eq!(
        code(check_create(&c)),
        Some((StatusCode::FORBIDDEN, "not_friends"))
    );
    let c = CreateCtx {
        is_self: true,
        ..ok_ctx()
    };
    assert_eq!(
        code(check_create(&c)),
        Some((StatusCode::BAD_REQUEST, "validation_error"))
    );
    let c = CreateCtx {
        skill_known: false,
        ..ok_ctx()
    };
    assert_eq!(
        code(check_create(&c)),
        Some((StatusCode::NOT_FOUND, "not_found"))
    );
}

#[test]
fn skill_must_be_unlocked_for_both_and_says_only_who() {
    let who = |me: bool, friend: bool| match check_create(&CreateCtx {
        unlocked_for_me: me,
        unlocked_for_friend: friend,
        ..ok_ctx()
    }) {
        Err(AppError::DuelSkillLocked { locked_for }) => Some(locked_for),
        Ok(()) => None,
        Err(e) => panic!("{e:?}"),
    };
    assert_eq!(who(true, true), None);
    assert_eq!(who(false, true).as_deref(), Some("you"));
    assert_eq!(who(true, false).as_deref(), Some("friend"));
    assert_eq!(who(false, false).as_deref(), Some("both"));
    // The response carries nothing but the code, message and `locked_for`.
    let e = AppError::DuelSkillLocked {
        locked_for: "friend".into(),
    };
    assert_eq!(e.status(), StatusCode::CONFLICT);
    assert!(!e.to_string().to_lowercase().contains("star"));
}

#[test]
fn one_open_duel_per_pair_and_five_per_user() {
    let id = Uuid::new_v4();
    match check_create(&CreateCtx {
        open_pair_duel: Some(id),
        ..ok_ctx()
    }) {
        Err(AppError::DuelExists { duel_id }) => assert_eq!(duel_id, id.to_string()),
        other => panic!("{other:?}"),
    }
    assert_eq!(MAX_OPEN, 5);
    assert!(check_create(&CreateCtx {
        my_open: 4,
        friend_open: 4,
        ..ok_ctx()
    })
    .is_ok());
    for (mine, theirs, want) in [(5, 0, "you"), (0, 5, "friend"), (7, 5, "you")] {
        match check_create(&CreateCtx {
            my_open: mine,
            friend_open: theirs,
            ..ok_ctx()
        }) {
            Err(e @ AppError::TooManyDuels { .. }) => {
                assert_eq!(e.status(), StatusCode::TOO_MANY_REQUESTS);
                assert_eq!(e.code(), "too_many_duels");
                match e {
                    AppError::TooManyDuels { limit_for } => assert_eq!(limit_for, want),
                    _ => unreachable!(),
                }
            }
            other => panic!("{other:?}"),
        }
    }
    // Order: not friends beats everything else.
    let c = CreateCtx {
        friends: false,
        unlocked_for_me: false,
        open_pair_duel: Some(id),
        my_open: 9,
        ..ok_ctx()
    };
    assert_eq!(check_create(&c).unwrap_err().code(), "not_friends");
    // Locked beats an existing duel, which beats the limits.
    let c = CreateCtx {
        unlocked_for_friend: false,
        open_pair_duel: Some(id),
        my_open: 9,
        ..ok_ctx()
    };
    assert_eq!(check_create(&c).unwrap_err().code(), "duel_skill_locked");
    let c = CreateCtx {
        open_pair_duel: Some(id),
        my_open: 9,
        ..ok_ctx()
    };
    assert_eq!(check_create(&c).unwrap_err().code(), "duel_exists");
}

#[test]
fn every_skill_makes_ten_shared_questions() {
    for w in WORLDS {
        for s in w.skills {
            let mut rng = StdRng::seed_from_u64(7);
            let qs = generators::generate(s.key, &mut rng, DUEL_QUESTIONS).expect(s.key);
            assert_eq!(qs.len(), 10, "{}", s.key);
        }
    }
    // Generated once and stored; both players read the same rows in the same order (the query
    // has no user in it).
    let q = norm(QUESTIONS_SQL);
    assert!(
        q.ends_with("FROM duel_questions WHERE duel_id = $1 ORDER BY idx"),
        "{q}"
    );
    assert!(!q.contains("user"), "{q}");
    assert!(!q.contains("answer"), "answers are never sent: {q}");
    let m = include_str!("../../migrations/0010_duels.sql");
    assert!(m.contains("UNIQUE (duel_id, idx)"));
}

// ------------------------------------------------------------------ permissions

#[test]
fn respond_sides_and_states() {
    use Respond::*;
    assert!(check_respond(Accept, Role::Challenged, Status::Pending).is_ok());
    assert!(check_respond(Decline, Role::Challenged, Status::Pending).is_ok());
    assert!(check_respond(Cancel, Role::Challenger, Status::Pending).is_ok());
    for (a, r) in [
        (Accept, Role::Challenger),
        (Decline, Role::Challenger),
        (Cancel, Role::Challenged),
    ] {
        assert_eq!(
            code(check_respond(a, r, Status::Pending)),
            Some((StatusCode::FORBIDDEN, "forbidden"))
        );
    }
    for s in [
        Status::Active,
        Status::Finished,
        Status::Declined,
        Status::Cancelled,
        Status::Expired,
    ] {
        assert_eq!(
            code(check_respond(Accept, Role::Challenged, s)),
            Some((StatusCode::CONFLICT, "duel_wrong_state"))
        );
        assert_eq!(
            check_respond(Cancel, Role::Challenger, s)
                .unwrap_err()
                .code(),
            "duel_wrong_state"
        );
    }
    assert_eq!(role_of(ME, BOB, ME), Some(Role::Challenger));
    assert_eq!(role_of(ME, BOB, BOB), Some(Role::Challenged));
    assert_eq!(role_of(ME, BOB, 3), None, "outsiders get 404");
}

#[test]
fn who_may_play_when() {
    // The challenger can play while pending; the challenged player only after accepting.
    assert_eq!(
        check_start(Role::Challenger, Status::Pending, None).unwrap(),
        StartKind::New
    );
    assert_eq!(
        check_start(Role::Challenged, Status::Pending, None)
            .unwrap_err()
            .code(),
        "duel_wrong_state"
    );
    assert_eq!(
        check_start(Role::Challenged, Status::Active, None).unwrap(),
        StartKind::New
    );
    // Start again while running: resume (idempotent).
    let r = running(BOB, 0);
    assert_eq!(
        check_start(Role::Challenged, Status::Active, Some(&r)).unwrap(),
        StartKind::Resume
    );
    // Only one play per player.
    let p = played(BOB, 5, 10);
    assert_eq!(
        check_start(Role::Challenged, Status::Active, Some(&p))
            .unwrap_err()
            .code(),
        "duel_wrong_state"
    );
    for s in [
        Status::Finished,
        Status::Declined,
        Status::Cancelled,
        Status::Expired,
    ] {
        assert!(check_start(Role::Challenger, s, None).is_err());
    }
}

#[test]
fn answers_need_a_running_play_before_its_deadline() {
    assert_eq!(
        code(check_running(None, mins(1))),
        Some((StatusCode::CONFLICT, "duel_wrong_state"))
    );
    let r = running(ME, 0);
    assert!(check_running(Some(&r), mins(29)).is_ok());
    assert_eq!(
        code(check_running(Some(&r), mins(30))),
        Some((StatusCode::CONFLICT, "duel_expired"))
    );
    assert_eq!(
        check_running(Some(&played(ME, 1, 1)), mins(1))
            .unwrap_err()
            .code(),
        "duel_wrong_state"
    );
}

#[test]
fn questions_are_not_revealed_before_the_clock_starts() {
    assert!(check_review(Status::Active, None).is_err());
    assert!(check_review(Status::Pending, None).is_err());
    assert!(check_review(Status::Active, Some(&running(ME, 0))).is_ok());
    // A closed duel can be reviewed (nothing left to gain).
    assert!(check_review(Status::Finished, None).is_ok());
    assert!(check_review(Status::Expired, None).is_ok());
}

#[test]
fn reactions_are_a_closed_enum_one_per_player_on_finished_duels() {
    assert_eq!(
        Reaction::ALL.map(Reaction::as_str),
        ["well_played", "rematch", "good_game"]
    );
    for r in Reaction::ALL {
        assert_eq!(Reaction::parse(r.as_str()), Some(r));
        assert_eq!(serde_json::to_value(r).unwrap(), r.as_str());
    }
    assert_eq!(Reaction::parse("gg"), None);
    assert!(serde_json::from_str::<Reaction>(r#""you are bad""#).is_err());
    assert!(check_reaction(Status::Finished, false).is_ok());
    assert_eq!(
        code(check_reaction(Status::Finished, true)),
        Some((StatusCode::CONFLICT, "already_reacted"))
    );
    for s in [
        Status::Active,
        Status::Pending,
        Status::Expired,
        Status::Cancelled,
    ] {
        assert_eq!(
            check_reaction(s, false).unwrap_err().code(),
            "duel_wrong_state"
        );
    }
    let m = norm(include_str!("../../migrations/0010_duels.sql"));
    assert!(m.contains("CHECK (reaction IN ('well_played', 'rematch', 'good_game'))"));
    assert!(
        m.contains("PRIMARY KEY (duel_id, user_id) );"),
        "one reaction per player"
    );
    assert!(norm(REACT_SQL).ends_with("ON CONFLICT (duel_id, user_id) DO NOTHING"));
}

#[test]
fn rematch_only_after_a_finished_duel() {
    assert!(check_rematch(Status::Finished).is_ok());
    for s in [
        Status::Pending,
        Status::Active,
        Status::Declined,
        Status::Cancelled,
        Status::Expired,
    ] {
        assert_eq!(check_rematch(s).unwrap_err().code(), "duel_wrong_state");
    }
    // The new duel records where it came from.
    assert!(norm(INSERT_DUEL_SQL).contains("rematch_of"));
}

#[test]
fn next_action_per_viewer() {
    let now = mins(10);
    assert_eq!(
        action(Role::Challenged, Status::Pending, None, now),
        Action::Respond
    );
    assert_eq!(
        action(Role::Challenger, Status::Pending, None, now),
        Action::Play
    );
    let r = running(ME, 0);
    assert_eq!(
        action(Role::Challenger, Status::Pending, Some(&r), now),
        Action::Resume
    );
    // An overdue play is not resumable (it is being closed).
    assert_eq!(
        action(Role::Challenger, Status::Active, Some(&r), mins(31)),
        Action::Wait
    );
    let p = played(ME, 3, 3);
    assert_eq!(
        action(Role::Challenger, Status::Pending, Some(&p), now),
        Action::Wait
    );
    assert_eq!(
        action(Role::Challenged, Status::Active, None, now),
        Action::Play
    );
    assert_eq!(
        action(Role::Challenger, Status::Finished, None, now),
        Action::None
    );
    assert!(Action::Respond.is_waiting() && Action::Play.is_waiting());
    assert!(Action::Resume.is_waiting());
    assert!(!Action::Wait.is_waiting() && !Action::None.is_waiting());
}

// ------------------------------------------------------------------ privacy

#[test]
fn friend_result_hidden_until_the_duel_is_finished() {
    // Bob played 9/10; I have not played yet.
    let mut d = record(Status::Active);
    d.accepted_at = Some(mins(5));
    d.expires_at = active_expiry(mins(5));
    let bob = played(BOB, 9, 30_000);
    let reactions = vec![(BOB, "rematch".to_string())];
    let v = view_as(&d, ME, std::slice::from_ref(&bob), &reactions);
    assert_eq!(v.friend_side.state, PlayState::Finished);
    assert_eq!(v.friend_side.correct_count, None);
    assert_eq!(v.friend_side.duration_ms, None);
    assert_eq!(v.outcome, None);
    assert_eq!(v.reactions.friend, None);
    assert_eq!(v.action, Action::Play);
    // I played too but the duel is not closed yet in this record: still hidden.
    let me = played(ME, 7, 40_000);
    let v = view_as(&d, ME, &[bob.clone(), me.clone()], &reactions);
    assert_eq!(v.friend_side.correct_count, None);
    assert_eq!(v.me.correct_count, Some(7));
    assert_eq!(v.me.duration_ms, Some(40_000));
    // Bob's view while I have not played: he sees his own numbers, never mine.
    let v = view_as(&d, BOB, &[bob.clone(), running(ME, 50)], &[]);
    assert_eq!(v.role, Role::Challenged);
    assert_eq!(v.me.correct_count, Some(9));
    assert_eq!(v.friend_side.state, PlayState::Playing);
    assert_eq!(v.friend_side.correct_count, None);
    assert_eq!(v.friend_side.deadline, None, "never the friend's deadline");
    assert_eq!(v.action, Action::Wait);
    // Finished: everything revealed, from each side.
    d.status = "finished".into();
    d.result = Some("challenged".into());
    d.end_reason = Some("played".into());
    d.ended_at = Some(mins(60));
    let v = view_as(&d, ME, &[bob.clone(), me.clone()], &reactions);
    assert_eq!(v.friend_side.correct_count, Some(9));
    assert_eq!(v.friend_side.duration_ms, Some(30_000));
    assert_eq!(v.outcome, Some(Outcome::Loss));
    assert_eq!(v.reactions.friend, Some(Reaction::Rematch));
    assert_eq!(v.expires_at, None);
    assert_eq!(v.action, Action::None);
    let v = view_as(&d, BOB, &[bob, me], &reactions);
    assert_eq!(v.outcome, Some(Outcome::Win));
    assert_eq!(v.reactions.me, Some(Reaction::Rematch));
    assert_eq!(v.friend_side.correct_count, Some(7));
}

#[test]
fn cancelled_duel_never_reveals_the_friend() {
    let mut d = record(Status::Cancelled);
    d.end_reason = Some("unfriended".into());
    let v = view_as(&d, ME, &[played(BOB, 10, 1)], &[]);
    assert_eq!(v.friend_side.correct_count, None);
    assert_eq!(v.outcome, None);
    assert_eq!(v.end_reason.as_deref(), Some("unfriended"));
}

#[test]
fn outsiders_get_no_view() {
    let d = record(Status::Active);
    let (f, s) = brief();
    assert!(view(&d, 3, &[], &[], f, s, t0()).is_none());
}

#[test]
fn duel_serializes_as_documented() {
    let mut d = record(Status::Pending);
    d.rematch_of = Some(Uuid::nil());
    let v = serde_json::to_value(view_as(&d, BOB, &[], &[])).unwrap();
    for k in [
        "id",
        "status",
        "role",
        "friend",
        "skill",
        "total",
        "created_at",
        "accepted_at",
        "expires_at",
        "ended_at",
        "action",
        "me",
        "friend_side",
        "outcome",
        "forfeit",
        "end_reason",
        "reactions",
        "rematch_of",
    ] {
        assert!(v.get(k).is_some(), "{k}");
    }
    assert_eq!(v.as_object().unwrap().len(), 18);
    assert_eq!(v["status"], "pending");
    assert_eq!(v["role"], "challenged");
    assert_eq!(v["action"], "respond");
    assert_eq!(
        v["friend"],
        serde_json::json!({"username": "Bob", "level": 3,
                           "avatar": crate::avatar::Avatar::default_for(BOB).to_json()})
    );
    assert_eq!(v["skill"]["world_key"], "addition_subtraction");
    assert_eq!(v["expires_at"], "2026-12-08T10:00:00Z");
    assert_eq!(v["me"]["state"], "not_started");
    assert_eq!(v["me"].as_object().unwrap().len(), 4);
    assert_eq!(
        v["reactions"],
        serde_json::json!({"me": null, "friend": null})
    );
    // No ids or emails of the other user, no text fields.
    let s = v.to_string();
    assert!(!s.contains("email") && !s.contains("challenger_id") && !s.contains("message"));
}

#[test]
fn own_running_play_shows_its_deadline() {
    let d = record(Status::Pending);
    let v = view_as(&d, ME, &[running(ME, 50)], &[]);
    assert_eq!(v.me.state, PlayState::Playing);
    assert_eq!(v.me.deadline.as_deref(), Some("2026-12-06T11:20:00Z"));
    assert_eq!(v.action, Action::Resume);
}

#[test]
fn forfeit_win_is_shown() {
    let mut d = record(Status::Finished);
    d.result = Some("challenger".into());
    d.forfeit = true;
    d.end_reason = Some("forfeit".into());
    let v = view_as(&d, BOB, &[played(ME, 3, 5)], &[]);
    assert_eq!(v.outcome, Some(Outcome::Loss));
    assert!(v.forfeit);
    assert_eq!(v.friend_side.correct_count, Some(3));
    assert_eq!(v.me.state, PlayState::NotStarted);
}

// ------------------------------------------------------------------ stats

#[test]
fn stats_and_head_to_head() {
    let cid = 3;
    let rows: Vec<FinishedRow> = vec![
        (ME, BOB, "challenger".into()), // win vs bob
        (BOB, ME, "challenger".into()), // loss vs bob
        (BOB, ME, "challenged".into()), // win vs bob
        (ME, cid, "draw".into()),       // draw vs cid
        (cid, ME, "challenger".into()), // loss vs cid (no longer a friend)
        (ME, BOB, "nonsense".into()),   // ignored
        (8, 9, "challenger".into()),    // not mine: ignored
    ];
    let av = crate::avatar::Avatar::default_for;
    let friends = HashMap::from([
        (BOB, ("bob".to_string(), av(BOB))),
        (4, ("Ann".to_string(), av(4))),
    ]);
    let s = stats(ME, &rows, &friends);
    assert_eq!((s.wins, s.losses, s.draws, s.played), (2, 2, 1, 5));
    // Only current friends with a finished duel.
    assert_eq!(s.head_to_head.len(), 1);
    assert_eq!(s.head_to_head[0].username, "bob");
    assert_eq!(
        s.head_to_head[0].record,
        Record {
            wins: 2,
            losses: 1,
            draws: 0
        }
    );
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(
        v["head_to_head"][0],
        serde_json::json!({"username": "bob", "wins": 2, "losses": 1, "draws": 0,
                           "avatar": av(BOB).to_json()})
    );
    assert_eq!(v.as_object().unwrap().len(), 5);
    // Sorted by username, case-insensitive.
    let friends = HashMap::from([
        (BOB, ("bob".to_string(), av(BOB))),
        (cid, ("Ann".to_string(), av(cid))),
    ]);
    let s = stats(ME, &rows, &friends);
    let names: Vec<&str> = s.head_to_head.iter().map(|h| h.username.as_str()).collect();
    assert_eq!(names, ["Ann", "bob"]);
    assert_eq!(stats(ME, &[], &friends), DuelStats::default());
    assert!(norm(FINISHED_SQL).contains("status = 'finished'"));
}

// ------------------------------------------------------------------ SQL / migration

/// Duels never give XP, stars or best times and never touch streaks or leaderboards.
#[test]
fn duel_sql_never_touches_xp_stars_streak_or_sessions() {
    for sql in ALL_SQL {
        let s = sql.to_lowercase();
        let tokens: Vec<&str> = s
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .collect();
        for bad in [
            "xp",
            "xp_events",
            "stars",
            "best_score",
            "best_time_ms",
            "streak_days",
            "last_active_date",
            "skill_progress",
            "practice_sessions",
            "session_questions",
            "users",
        ] {
            assert!(!tokens.contains(&bad), "{bad} in {s}");
        }
    }
    // The two reads of `users` only select names (and XP for the level), never write.
    for sql in [BRIEFS_SQL, FRIEND_NAMES_SQL] {
        let s = norm(sql);
        assert!(s.starts_with("SELECT"), "{s}");
        assert!(!s.contains("UPDATE") && !s.contains("INSERT"), "{s}");
    }
}

#[test]
fn concurrency_guards() {
    assert!(norm(LOCK_DUEL_SQL).ends_with("FOR UPDATE"));
    let m = norm(include_str!("../../migrations/0010_duels.sql"));
    assert!(m.contains(
        "CREATE UNIQUE INDEX IF NOT EXISTS duels_one_open_per_pair_idx ON duels \
         (LEAST(challenger_id, challenged_id), GREATEST(challenger_id, challenged_id)) \
         WHERE status IN ('pending', 'active');"
    ));
    assert!(
        m.contains("PRIMARY KEY (question_id, user_id)"),
        "one answer each"
    );
    assert!(
        m.contains("PRIMARY KEY (duel_id, user_id)"),
        "one play each"
    );
    let a = norm(ANSWER_SQL);
    assert!(
        a.contains("p.finished_at IS NULL AND p.deadline > $6"),
        "{a}"
    );
    assert!(
        a.ends_with("ON CONFLICT (question_id, user_id) DO NOTHING"),
        "{a}"
    );
    let c = norm(CLOSE_PLAY_SQL);
    assert!(c.contains("LEAST($3::TIMESTAMPTZ, p.deadline)"), "{c}");
    assert!(c.contains("p.finished_at IS NULL"), "{c}");
    for s in [FINISH_DUEL_SQL, EXPIRE_DUEL_SQL, UNFRIEND_CANCEL_SQL] {
        assert!(norm(s).contains("status IN ('pending', 'active')"), "{s}");
    }
    for s in [ACCEPT_SQL, CLOSE_PENDING_SQL] {
        assert!(norm(s).ends_with("AND status = 'pending'"), "{s}");
    }
    assert!(norm(INSERT_PLAY_SQL).ends_with("ON CONFLICT (duel_id, user_id) DO NOTHING"));
    let o = norm(OPEN_PAIR_SQL);
    assert!(o.contains("LEAST(challenger_id, challenged_id) = LEAST($1::BIGINT, $2::BIGINT)"));
    assert!(norm(OPEN_COUNT_SQL).contains("(challenger_id = $1 OR challenged_id = $1)"));
}

#[test]
fn unfriending_cancels_open_duels_of_the_pair() {
    let s = norm(UNFRIEND_CANCEL_SQL);
    assert!(s.starts_with("UPDATE duels SET status = 'cancelled', end_reason = 'unfriended'"));
    assert!(s.contains("LEAST(challenger_id, challenged_id) = LEAST($1::BIGINT, $2::BIGINT)"));
    assert!(s.contains("GREATEST(challenger_id, challenged_id) = GREATEST($1::BIGINT, $2::BIGINT)"));
    // The route runs it in the unfriend transaction.
    let r = include_str!("../routes/friends.rs");
    assert!(r.contains("crate::duel::UNFRIEND_CANCEL_SQL"));
}

#[test]
fn participants_only_and_due_sweep() {
    for s in [DUEL_SQL, LOCK_DUEL_SQL] {
        assert!(
            norm(s).contains("WHERE id = $1 AND (challenger_id = $2 OR challenged_id = $2)"),
            "{s}"
        );
    }
    let d = norm(DUE_SQL);
    assert!(d.contains("d.expires_at <= $2"), "{d}");
    assert!(
        d.contains("p.finished_at IS NULL AND p.deadline <= $2"),
        "{d}"
    );
    let w = norm(WAITING_SQL);
    assert!(w.contains("d.expires_at > now()"), "{w}");
    assert!(
        w.contains("d.status = 'pending' AND d.challenged_id = $1"),
        "{w}"
    );
    let l = norm(LIST_SQL);
    assert!(l.contains("LIMIT $2"), "{l}");
    assert!(l.ends_with("ORDER BY created_at DESC, id DESC"), "{l}");
}

#[test]
fn migration_is_additive() {
    let m = include_str!("../../migrations/0010_duels.sql");
    let up = m
        .to_uppercase()
        .replace("ON DELETE CASCADE", "")
        .replace("ON DELETE SET NULL", "");
    for bad in ["DROP ", "ALTER TABLE", "DELETE ", "UPDATE ", "TRUNCATE"] {
        assert!(!up.contains(bad), "{bad}");
    }
    for t in [
        "duels",
        "duel_questions",
        "duel_plays",
        "duel_answers",
        "duel_reactions",
    ] {
        assert!(
            m.contains(&format!("CREATE TABLE IF NOT EXISTS {t} (")),
            "{t}"
        );
    }
    // No free-text column between users anywhere: the only TEXT columns are fixed values or
    // the player's own maths answer.
    for line in m.lines().map(str::trim) {
        if line.contains(" TEXT ") {
            let col = line.split_whitespace().next().unwrap();
            assert!(
                [
                    "status",
                    "result",
                    "end_reason",
                    "kind",
                    "input",
                    "expression",
                    "answer",
                    "tolerance",
                    "user_answer",
                    "reaction"
                ]
                .contains(&col),
                "{col}"
            );
        }
    }
}

#[test]
fn constants() {
    assert_eq!(DUEL_QUESTIONS, 10);
    assert_eq!((PENDING_HOURS, ACTIVE_HOURS, PLAY_MINUTES), (48, 72, 30));
    assert_eq!(MAX_CLOSED_LISTED, 50);
}
