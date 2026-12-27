//! The rules of a Live Match room, with injected time (nothing here waits).

use super::room::{
    close, Account, Action, Effect, Finished, Identity, Key, MemberId, Room, LISTED_WITHOUT_HOST,
};
use super::*;
use crate::{avatar::Avatar, duel::Reaction};
use serde_json::json;
use std::time::Instant;

const T: Timing = Timing::DEFAULT;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Answers that can't be confused with any other number in a message.
pub(super) fn answer_of(round: usize) -> String {
    (7_310_000 + round).to_string()
}

pub(super) fn typed(round: usize) -> LiveQuestion {
    LiveQuestion {
        public: json!({ "id": format!("q{round}"), "kind": "numeric", "input": "integer" }),
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        tolerance: None,
        answer: answer_of(round),
        explanation: json!({ "en": format!("EXPLAIN-{round}") }),
    }
}

/// Choice question whose options say nothing about which one is right.
pub(super) fn choice(round: usize) -> LiveQuestion {
    LiveQuestion {
        public: json!({ "id": format!("q{round}"), "kind": "choice", "input": "choice" }),
        input: Input::Choice,
        choices: Some(vec![answer_of(round), "1".into(), "2".into()]),
        ..typed(round)
    }
}

fn settings(questions: usize, host_plays: bool) -> Settings {
    Settings {
        skill_ids: vec![4, 9],
        questions,
        pace: Pace::Normal,
        host_plays,
        guests: false,
        open: false,
        hidden: false,
        skills: json!([{ "id": 4, "title": { "en": "Add" } }]),
    }
}

fn who(user: i64) -> Identity {
    Identity {
        key: Key::User(user),
        account: Some(Account {
            name: format!("user{user}"),
            avatar: Avatar::default_for(user),
        }),
        unlocked: if user % 2 == 0 {
            [4, 9].into()
        } else {
            [4].into()
        },
    }
}

/// A room with a clock and the messages it sent. User ids are `100 + member id` at first.
struct Game {
    room: Room,
    now: Instant,
    /// Everything sent so far, for the checks on what players may know.
    log: Vec<(MemberId, Value)>,
    fresh: Vec<(MemberId, Value)>,
    closed: Vec<(MemberId, u16)>,
    saved: Vec<Finished>,
}

impl Game {
    /// `n` connected members in the lobby; member 1 is the host.
    fn lobby(n: u32, questions: usize, host_plays: bool, q: fn(usize) -> LiveQuestion) -> Game {
        let mut g = Self::room(questions, host_plays, q, false);
        for i in 1..=n {
            assert_eq!(g.join(100 + i64::from(i)), Ok(i));
        }
        g
    }

    /// An open room with guests: the host (member 1, user 101) and `n` guests (keys 2, 3…).
    fn with_guests(n: u32, questions: usize) -> Game {
        let mut g = Self::room(questions, true, typed, true);
        assert_eq!(g.join(101), Ok(1));
        for i in 2..=n + 1 {
            assert_eq!(g.guest(u64::from(i)), Ok(i));
        }
        g
    }

    fn room(
        questions: usize,
        host_plays: bool,
        q: fn(usize) -> LiveQuestion,
        guests: bool,
    ) -> Game {
        let now = Instant::now() + secs(1000);
        let room = Room::new(
            "ABC234".into(),
            T,
            Settings {
                guests,
                hidden: guests,
                ..settings(questions, host_plays)
            },
            who(101),
            Box::new(move |s| Some((1..=s.questions + SUDDEN_QUESTIONS).map(q).collect())),
            now,
        );
        Game {
            room,
            now,
            log: vec![],
            fresh: vec![],
            closed: vec![],
            saved: vec![],
        }
    }

    /// Same, at the first question.
    fn playing(n: u32, questions: usize) -> Game {
        let mut g = Self::lobby(n, questions, true, typed);
        g.act(1, Action::Start);
        g.pass(T.countdown);
        assert_eq!(g.phase(), "question");
        g
    }

    fn collect(&mut self) {
        for e in self.room.take_effects() {
            match e {
                Effect::Send(id, v) => {
                    self.log.push((id, v.clone()));
                    self.fresh.push((id, v));
                }
                Effect::Close(id, code) => self.closed.push((id, code)),
                Effect::Save(m) => self.saved.push(m),
                Effect::Ping(_) => {}
                Effect::CloseRoom => self.closed.push((0, close::ROOM_CLOSED)),
            }
        }
    }

    fn join(&mut self, user: i64) -> Result<MemberId, u16> {
        self.join_as(who(user))
    }

    fn join_as(&mut self, who: Identity) -> Result<MemberId, u16> {
        let r = self.room.connect(who, self.now);
        self.collect();
        r
    }

    fn guest(&mut self, id: u64) -> Result<MemberId, u16> {
        self.join_as(Identity::guest(id))
    }

    fn room_settings(&self) -> Settings {
        self.room.summary().settings.unwrap()
    }

    /// Why this account can't join.
    fn reason(&self, user: i64) -> Option<&'static str> {
        self.room.summary().reason(Some(Key::User(user)))
    }

    fn drop_conn(&mut self, id: MemberId) {
        self.room.disconnect(id, self.now);
        self.collect();
    }

    fn act(&mut self, id: MemberId, a: Action) {
        self.room.act(id, a, self.now);
        self.collect();
    }

    /// Lets the time pass, waking the room only when it asked for it.
    fn pass(&mut self, d: Duration) {
        let end = self.now + d;
        while let Some(at) = self.room.deadline().filter(|at| *at <= end) {
            assert!(at > self.now);
            self.now = at;
            self.room.tick(at);
            self.collect();
        }
        self.now = end;
    }

    fn say(&mut self, id: MemberId, answer: &str, elapsed: Option<u64>) {
        let round = self.state(id)["round"].as_u64().unwrap() as usize;
        let a = Action::Answer {
            round,
            answer: json!(answer),
            elapsed_ms: elapsed,
            arrived: self.now,
        };
        self.act(id, a);
    }

    /// The right answer to this round.
    fn right(&mut self, id: MemberId, elapsed: Option<u64>) {
        let round = self.state(id)["round"].as_u64().unwrap() as usize;
        self.say(id, &answer_of(round), elapsed);
    }

    fn state(&self, id: MemberId) -> Value {
        self.room.state_for(id, self.now).unwrap()
    }

    fn phase(&self) -> &'static str {
        self.room.summary().phase
    }

    fn me(&self, id: MemberId, field: &str) -> Value {
        self.state(id)["me"][field].clone()
    }

    fn scores(&self, ids: impl IntoIterator<Item = u32>) -> Vec<i64> {
        ids.into_iter()
            .map(|i| self.me(i, "score").as_i64().unwrap())
            .collect()
    }

    /// Messages since the last call.
    fn news(&mut self) -> Vec<(MemberId, Value)> {
        std::mem::take(&mut self.fresh)
    }

    fn errors(&mut self) -> Vec<String> {
        self.news()
            .into_iter()
            .filter(|(_, v)| v["type"] == "error")
            .map(|(_, v)| v["code"].as_str().unwrap().to_string())
            .collect()
    }

    /// From the reveal to the next question.
    fn next_question(&mut self) {
        assert_eq!(self.phase(), "reveal");
        self.pass(T.reveal);
        self.pass(T.countdown);
        assert_eq!(self.phase(), "question");
    }

    /// Plays the rest of the normal rounds: everybody in `right` answers well, the others give up.
    fn play_rounds(&mut self, rounds: usize, players: u32, right: &[MemberId]) {
        for r in 0..rounds {
            for id in 1..=players {
                if right.contains(&id) {
                    self.right(id, None);
                } else {
                    for _ in 0..3 {
                        self.say(id, "0", None);
                    }
                }
            }
            assert_eq!(self.phase(), "reveal");
            if r + 1 < rounds {
                self.next_question();
            }
        }
    }
}

// ------------------------------------------------------------------ scoring

#[test]
fn points_follow_the_answer_time_not_the_arrival() {
    let mut g = Game::playing(6, 5);
    for id in 1..=6 {
        g.room.round_trip(id, ms(1000));
    }
    // 5 is the fastest but the last to arrive; 6 never answers right.
    for (id, elapsed) in [(1, 9_900), (2, 9_700), (3, 9_800), (4, 9_950), (5, 9_600)] {
        g.now += if id == 1 { ms(10_000) } else { ms(100) };
        g.right(id, Some(elapsed));
        assert_eq!(g.me(id, "correct"), true);
        assert_eq!(g.me(id, "points"), Value::Null, "only at the reveal");
        assert_eq!(g.me(id, "score"), 0);
    }
    for _ in 0..3 {
        g.say(6, "1", Some(1));
    }
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.scores(1..=6), [1, 3, 2, 1, 5, 0]);
    let s = g.state(6);
    assert_eq!(s["round_first"], json!({ "id": 5, "name": "user105" }));
    assert_eq!(s["answer"], answer_of(1));
    assert_eq!(s["explanation"]["en"], "EXPLAIN-1");
    assert_eq!(s["me"]["points"], 0);
    assert_eq!(s["me"]["position"], 6);
    assert_eq!(g.me(1, "position"), 4);
    assert_eq!(g.me(4, "position"), 4, "shared");
}

#[test]
fn a_false_time_gains_only_what_the_delay_explains() {
    // Honest 3 s at a 40 ms round trip against somebody who always claims 0.
    let mut g = Game::playing(3, 5);
    g.room.round_trip(1, ms(40));
    g.room.round_trip(2, ms(40));
    g.now += ms(3000);
    g.right(1, Some(2980));
    g.now += ms(171);
    g.right(2, Some(0));
    // Clamped to 3171 − (40 + 150) = 2981.
    assert_eq!(g.state(1)["round"], 1);
    for _ in 0..3 {
        g.say(3, "0", None);
    }
    assert_eq!(g.scores(1..=2), [5, 3]);

    // Even with very late pongs the allowance stops at 1.5 s.
    g.next_question();
    for _ in 0..5 {
        g.room.round_trip(2, secs(20));
    }
    g.now += ms(3000);
    g.right(1, Some(2980));
    g.now += ms(1481);
    g.right(2, Some(0));
    for _ in 0..3 {
        g.say(3, "0", None);
    }
    assert_eq!(g.scores(1..=2), [10, 6]);

    // A time longer than possible, or none, is the server's; equal times go by arrival.
    g.next_question();
    g.now += ms(2000);
    g.right(2, Some(u64::MAX));
    g.right(1, None);
    for _ in 0..3 {
        g.say(3, "0", None);
    }
    assert_eq!(g.scores(1..=2), [13, 11]);
}

#[test]
fn round_trip_is_the_median_of_the_last_five() {
    let mut g = Game::playing(2, 5);
    for r in [900, 900, 900, 10, 20, 30, 5000, 15] {
        g.room.round_trip(2, ms(r));
    }
    // Median 20 → allowance 170: 1000 − 170 = 830.
    g.now += ms(1000);
    g.right(1, Some(831));
    g.right(2, Some(0));
    assert_eq!(g.scores(1..=2), [3, 5]);
    // A new connection starts measuring again (allowance 150).
    g.next_question();
    g.drop_conn(2);
    g.join(102).unwrap();
    g.now += ms(1000);
    g.right(1, Some(850));
    g.right(2, Some(0));
    assert_eq!(g.scores(1..=2), [8, 8], "850 each: the first to arrive");
}

#[test]
fn tries() {
    let mut g = Game::playing(2, 5);
    g.news();
    for bad in ["", "abc", "1/0"] {
        g.say(1, bad, None);
    }
    let a = Action::Answer {
        round: 1,
        answer: json!([1]),
        elapsed_ms: None,
        arrived: g.now,
    };
    g.act(1, a);
    let news = g.news();
    assert_eq!(news.len(), 4);
    assert!(news
        .iter()
        .all(|(to, v)| *to == 1 && *v == json!({ "type": "invalid_answer", "round": 1 })));
    assert_eq!(g.me(1, "tries_left"), 3);
    g.say(1, "5", None);
    assert_eq!(
        g.news(),
        [(
            1,
            json!({ "type": "answer_result", "round": 1, "correct": false, "tries_left": 2 })
        )]
    );
    assert_eq!(g.me(1, "correct"), Value::Null);
    g.say(1, "5", None);
    g.say(1, "5", None);
    assert_eq!(g.me(1, "tries_left"), 0);
    assert_eq!(g.me(1, "done"), true);
    assert_eq!(g.me(1, "correct"), false);
    // Out of tries, or another round: ignored without a word.
    g.news();
    g.right(1, None);
    for round in [0, 2, 99] {
        let a = Action::Answer {
            round,
            answer: json!(answer_of(1)),
            elapsed_ms: None,
            arrived: g.now,
        };
        g.act(2, a);
    }
    assert_eq!(g.news(), []);
    g.right(2, None);
    assert_eq!(g.scores(1..=2), [0, 5]);

    // Choice: one try; something that isn't an option costs none.
    let mut g = Game::lobby(2, 5, true, choice);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    assert_eq!(g.me(1, "tries_left"), 1);
    g.say(1, "77", None);
    assert_eq!(g.me(1, "tries_left"), 1);
    g.say(1, "2", None);
    assert_eq!(g.me(1, "done"), true);
}

// ------------------------------------------------------------------ time

#[test]
fn the_first_correct_answer_shortens_the_round() {
    let mut g = Game::playing(3, 5);
    assert_eq!(g.state(1)["ends_in_ms"], 60_000);
    g.pass(secs(10));
    g.news();
    g.right(1, None);
    let progress = json!({
        "type": "progress", "answered": 1, "answering": 3, "ends_in_ms": 20_000,
    });
    assert_eq!(
        g.news()
            .into_iter()
            .filter(|(_, v)| *v == progress)
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    // The second one doesn't add time, and near the end it never grows.
    g.pass(secs(5));
    g.right(2, None);
    assert_eq!(g.state(3)["ends_in_ms"], 15_000);
    g.pass(secs(15) + T.late);
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.scores(1..=3), [5, 3, 0]);

    g.next_question();
    g.pass(secs(55));
    g.right(1, None);
    assert_eq!(g.state(3)["ends_in_ms"], 5_000);
}

#[test]
fn an_answer_on_its_way_when_time_ran_out_counts() {
    let mut g = Game::playing(3, 5);
    g.room.round_trip(1, ms(800));
    g.room.round_trip(2, ms(800));
    g.right(3, None);
    g.pass(secs(20) + ms(900));
    assert_eq!(g.phase(), "question", "somebody hasn't finished");
    assert_eq!(g.state(1)["ends_in_ms"], 0);
    // Sent in time, slow to arrive.
    g.right(1, Some(19_990));
    // Sent after the end: ignored.
    g.right(2, Some(20_400));
    assert_eq!(g.me(1, "correct"), true);
    assert_eq!(g.me(2, "correct"), Value::Null);
    g.pass(ms(600));
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.scores(1..=3), [3, 0, 5]);

    // Everybody has finished or is gone: no extra wait.
    g.next_question();
    g.right(1, None);
    g.right(3, None);
    g.drop_conn(2);
    g.pass(T.drop_grace);
    assert_eq!(g.phase(), "reveal");
}

#[test]
fn an_answer_in_the_queue_when_the_time_ends_is_judged() {
    let mut g = Game::playing(2, 5);
    let arrived = g.now + secs(60);
    g.now += secs(61) + ms(600);
    // The room handles it late, but it arrived in time.
    let a = Action::Answer {
        round: 1,
        answer: json!(answer_of(1)),
        elapsed_ms: None,
        arrived,
    };
    g.act(1, a);
    assert_eq!(g.me(1, "score"), 5);
}

#[test]
fn absent_players_never_block_a_round() {
    let mut g = Game::playing(3, 5);
    g.drop_conn(3);
    g.right(1, None);
    g.right(2, None);
    assert_eq!(g.phase(), "question", "a dropped player counts for 5 s");
    assert_eq!(g.state(1)["answering"], 3);
    g.pass(ms(4999));
    assert_eq!(g.phase(), "question");
    g.pass(ms(1));
    assert_eq!(g.phase(), "reveal");
    // The next round doesn't count them at all.
    g.next_question();
    assert_eq!(g.state(1)["answering"], 2);
    g.news();
    g.drop_conn(2);
    g.pass(T.drop_grace);
    assert!(g
        .news()
        .iter()
        .any(|(id, v)| *id == 1 && v["type"] == "progress" && v["answering"] == 1));
    g.right(1, None);
    assert_eq!(g.phase(), "reveal");
}

#[test]
fn with_nobody_here_the_time_runs_and_after_two_minutes_the_match_closes() {
    let mut g = Game::playing(2, 5);
    g.drop_conn(1);
    g.drop_conn(2);
    g.pass(secs(59));
    assert_eq!(g.state(1)["round"], 1);
    assert_eq!(g.phase(), "question");
    g.pass(secs(60));
    assert!(!g.room.is_closed());
    g.pass(secs(1));
    assert!(g.room.is_closed());
    assert_eq!(g.closed, [(0, close::ROOM_CLOSED)]);
    assert_eq!(g.saved, [], "not finished");
    assert_eq!(g.join(101), Err(close::NOT_FOUND));
}

// ------------------------------------------------------------------ joining, leaving, host

#[test]
fn returning_keeps_points_and_tries() {
    let mut g = Game::playing(3, 5);
    g.play_rounds(1, 3, &[2]);
    g.next_question();
    g.say(2, "0", None);
    g.drop_conn(2);
    g.pass(secs(20));
    assert_eq!(g.join(102), Ok(2));
    let s = g.state(2);
    assert_eq!(s["phase"], "question");
    assert_eq!(s["ends_in_ms"], 40_000);
    assert_eq!(
        (&s["me"]["score"], &s["me"]["tries_left"]),
        (&json!(5), &json!(2))
    );
    assert_eq!(s["question"]["id"], "q2");
    // The time of the round continues: a device that restarts its count gains nothing.
    g.right(2, Some(1));
    g.right(1, Some(19_900));
    for _ in 0..3 {
        g.say(3, "0", None);
    }
    assert_eq!(g.scores(1..=2), [3, 10]);
    // Nobody new once started; who left on purpose can still come back.
    assert_eq!(g.join(900), Err(close::STARTED));
    g.act(2, Action::Leave);
    assert_eq!(g.closed, [(2, close::ROOM_CLOSED)]);
    assert!(!g.room.summary().users.contains(&Key::User(102)));
    assert_eq!(g.reason(102), None);
    assert_eq!(g.reason(900), Some("started"));
    assert_eq!(g.me(1, "position"), 1, "out of the ranking");
    assert_eq!(g.join(102), Ok(2));
    assert_eq!(g.me(2, "position"), 1);
    assert_eq!(g.me(1, "position"), 2);
}

#[test]
fn lock_remove_full() {
    let mut g = Game::lobby(3, 5, true, typed);
    g.act(1, Action::Lock(true));
    assert_eq!(g.reason(200), Some("locked"));
    assert_eq!(g.join(200), Err(close::LOCKED));
    assert_eq!(g.join(102), Ok(2), "members return");
    g.act(1, Action::Lock(false));
    g.act(1, Action::Remove(3));
    assert_eq!(g.closed, [(3, close::REMOVED)]);
    assert_eq!(g.reason(103), Some("removed"));
    assert_eq!(g.join(103), Err(close::REMOVED));
    for user in 200..228 {
        g.join(user).unwrap();
    }
    assert_eq!(g.state(1)["player_count"], 30);
    assert_eq!(g.reason(300), Some("full"));
    assert_eq!(g.join(300), Err(close::FULL));
    // Somebody who has been away makes room.
    g.drop_conn(2);
    assert_eq!(g.join(300), Err(close::FULL));
    assert_eq!(g.reason(300), Some("full"));
    g.pass(T.drop_grace);
    assert_eq!(g.reason(300), None, "the preview says so too");
    assert!(g.join(300).is_ok());
    assert_eq!(g.state(1)["player_count"], 30);
}

#[test]
fn removing_a_player_during_a_question() {
    let mut g = Game::playing(3, 5);
    g.right(1, None);
    g.right(2, None);
    g.act(1, Action::Remove(3));
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.state(1)["player_count"], 2);
    assert_eq!(g.join(103), Err(close::REMOVED));
}

#[test]
fn never_more_than_thirty_players_when_the_host_changes() {
    // In the lobby: the teacher has been away for long, so their return waits for a place.
    let mut g = Game::lobby(31, 5, false, typed);
    g.drop_conn(1);
    g.pass(T.host_gone_lobby);
    assert_eq!(g.me(2, "host"), true);
    assert_eq!(g.state(2)["player_count"], 30);
    assert_eq!(g.me(2, "plays"), true);
    assert_eq!(g.join(101), Err(close::FULL));
    // In a match, and the teacher returns: all 31 are here, so the new host only hosts.
    let mut g = Game::lobby(31, 5, false, typed);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    g.drop_conn(1);
    g.pass(T.host_gone);
    assert_eq!(g.me(2, "host"), true);
    g.join(101).unwrap();
    g.act(2, Action::End);
    g.act(2, Action::Again);
    assert_eq!(g.phase(), "lobby");
    assert_eq!(g.state(2)["player_count"], 30);
    assert_eq!(g.me(2, "plays"), false);
    assert_eq!(g.state(2)["settings"]["host_plays"], false);
    assert_eq!(g.me(1, "plays"), true);
}

#[test]
fn thirty_pupils_and_a_teacher_who_only_hosts() {
    let mut g = Game::lobby(31, 5, false, typed);
    assert_eq!(g.state(1)["player_count"], 30);
    assert_eq!(g.join(500), Err(close::FULL));
    g.act(1, Action::Settings(settings(5, true)));
    assert_eq!(g.errors(), ["room_full"]);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    let s = g.state(1);
    assert_eq!(s["answering"], 30);
    assert_eq!(s["question"]["id"], "q1");
    assert_eq!(s["players"].as_array().unwrap().len(), 31);
    assert_eq!(g.state(2)["players"], Value::Null);
    assert_eq!(s["me"]["tries_left"], Value::Null);
    g.news();
    g.right(1, None);
    assert_eq!(g.news(), [], "the host doesn't play");
    for id in 2..=31 {
        g.right(id, None);
    }
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.me(1, "position"), Value::Null);
    assert_eq!(g.me(1, "points"), Value::Null);
    let mut expected = vec![5, 3, 2];
    expected.resize(30, 1);
    assert_eq!(g.scores(2..=31), expected);
}

#[test]
fn the_host_changes_when_they_leave_or_are_gone() {
    let mut g = Game::lobby(3, 5, false, typed);
    assert_eq!(g.me(1, "plays"), false);
    g.drop_conn(1);
    g.pass(ms(299_999));
    assert_eq!(g.me(1, "host"), true);
    g.pass(ms(1));
    assert_eq!(g.me(2, "host"), true);
    assert_eq!(g.me(2, "plays"), true);
    assert_eq!(g.state(2)["settings"]["host_plays"], true);
    g.join(101).unwrap();
    assert_eq!(g.me(1, "host"), false);
    g.act(1, Action::Start);
    assert_eq!(g.errors(), ["not_host"]);
    // During the match, at once when the host leaves.
    g.act(2, Action::Start);
    g.drop_conn(2);
    g.pass(ms(29_999));
    assert_eq!(g.me(2, "host"), true);
    g.pass(ms(1));
    assert_eq!(g.me(1, "host"), true, "30 s during the match");
    g.join(102).unwrap();
    g.act(1, Action::Leave);
    assert_eq!(g.me(2, "host"), true);
    g.join(101).unwrap();
    g.act(2, Action::Leave);
    assert_eq!(g.me(1, "host"), true);
    // Everybody away: the first to return takes over.
    g.drop_conn(1);
    g.drop_conn(3);
    g.pass(secs(40));
    assert_eq!(g.me(1, "host"), true, "nobody to take over");
    g.join(103).unwrap();
    assert_eq!(g.me(3, "host"), true);
    // The last one leaves: nothing to wait for.
    g.act(1, Action::Leave);
    g.act(3, Action::Leave);
    assert!(g.room.is_closed());
}

#[test]
fn an_unstarted_room_closes_after_half_an_hour() {
    let mut g = Game::lobby(2, 5, true, typed);
    assert_eq!(g.state(1)["expires_in_ms"], 1_800_000);
    g.drop_conn(1);
    g.drop_conn(2);
    g.pass(secs(30 * 60) - ms(1));
    assert!(!g.room.is_closed(), "an empty lobby waits");
    g.pass(ms(1));
    assert!(g.room.is_closed());

    let mut g = Game::lobby(1, 5, true, typed);
    g.act(1, Action::Leave);
    assert!(g.room.is_closed(), "the last one left");
}

// ------------------------------------------------------------------ end of the match

#[test]
fn one_winner() {
    let mut g = Game::playing(3, 5);
    g.play_rounds(5, 3, &[2, 3]);
    g.pass(T.reveal);
    assert_eq!(g.phase(), "results");
    let s = g.state(1);
    assert_eq!(s["winners"], json!([2]));
    assert_eq!(s["sudden_death"], false);
    let top = s["top"].as_array().unwrap();
    assert_eq!(top.len(), 2, "nobody with 0 points is listed");
    assert_eq!((&top[0]["id"], &top[0]["score"]), (&json!(2), &json!(25)));
    assert_eq!(s["me"]["position"], 3, "told to the player alone");
    let saved = &g.saved[0];
    assert_eq!((saved.rounds_played, saved.sudden_death), (5, false));
    assert_eq!(
        saved
            .players
            .iter()
            .map(|p| (p.user_id, p.score, p.position, p.winner))
            .collect::<Vec<_>>(),
        [
            (101, 0, Some(3), false),
            (102, 25, Some(1), true),
            (103, 15, Some(2), false)
        ]
    );
    // Leaving the results doesn't change them.
    g.act(2, Action::Leave);
    assert_eq!(g.state(1)["winners"], json!([2]));
    assert_eq!(g.state(1)["top"], s["top"]);
    g.act(1, Action::Remove(3));
    assert_eq!(g.state(1)["top"], s["top"]);
    assert_eq!(g.join(103), Err(close::REMOVED));
}

#[test]
fn nobody_scored() {
    let mut g = Game::playing(3, 5);
    g.play_rounds(5, 3, &[]);
    g.pass(T.reveal);
    assert_eq!(g.phase(), "results");
    let s = g.state(1);
    assert_eq!(s["winners"], json!([]));
    assert_eq!(s["top"], json!([]));
    assert_eq!(s["me"]["position"], Value::Null);
    assert!(g.saved[0]
        .players
        .iter()
        .all(|p| p.position.is_none() && !p.winner));
}

/// Members 1 and 2 tie (8 points each after 2 rounds of 5/3 and nothing more), 3 has less.
fn tied() -> Game {
    let mut g = Game::playing(3, 5);
    for first in [1, 2] {
        g.right(first, None);
        g.right(3 - first, None);
        g.right(3, None);
        g.next_question();
    }
    g.play_rounds(3, 3, &[]);
    assert_eq!(g.scores(1..=3), [8, 8, 4]);
    g.pass(T.reveal);
    assert_eq!(g.phase(), "sudden_intro");
    g
}

#[test]
fn sudden_death() {
    let mut g = tied();
    let s = g.state(1);
    assert_eq!(s["sudden_death"], true);
    assert_eq!(s["ends_in_ms"], 4000);
    assert_eq!(g.me(1, "in_sudden_death"), true);
    assert_eq!(g.me(3, "in_sudden_death"), false);
    g.pass(T.sudden_intro + T.countdown);
    let s = g.state(3);
    assert_eq!((&s["round"], &s["sudden_round"]), (&json!(6), &json!(1)));
    assert_eq!(s["question"]["id"], "q6", "the others watch");
    assert_eq!(s["answering"], 2);
    // One try, and watchers can't answer.
    assert_eq!(g.me(1, "tries_left"), 1);
    g.news();
    g.right(3, None);
    assert_eq!(g.news(), []);
    g.say(1, "0", None);
    g.say(2, "0", None);
    assert_eq!(g.phase(), "reveal");
    g.next_question();
    assert_eq!(g.state(1)["sudden_round"], 2);
    // 1 arrives first, but 2 was faster and arrives within 1.5 s.
    g.room.round_trip(2, ms(1400));
    g.now += ms(5000);
    g.right(1, Some(4900));
    assert_eq!(g.phase(), "question");
    assert_eq!(g.state(1)["ends_in_ms"], 1500);
    g.now += ms(1200);
    g.right(2, Some(4800));
    assert_eq!(g.phase(), "reveal");
    assert_eq!(g.state(1)["round_first"]["id"], 2);
    assert_eq!(g.me(2, "points"), Value::Null);
    g.pass(T.reveal);
    let s = g.state(1);
    assert_eq!(s["phase"], "results");
    assert_eq!(s["winners"], json!([2]));
    assert_eq!(s["me"]["position"], 2);
    assert_eq!(s["top"][0]["id"], 2);
    assert_eq!(g.me(3, "position"), 3);
    assert_eq!(g.scores(1..=3), [8, 8, 4], "no points in sudden death");
    assert!(g.saved[0].sudden_death);
}

#[test]
fn sudden_death_waits_1500_ms_for_a_faster_answer() {
    let mut g = tied();
    g.pass(T.sudden_intro + T.countdown);
    g.pass(ms(3000));
    g.right(1, None);
    g.pass(ms(1499));
    assert_eq!(g.phase(), "question");
    g.pass(ms(1));
    assert_eq!(g.phase(), "reveal");
    g.pass(T.reveal);
    assert_eq!(g.state(1)["winners"], json!([1]));
}

#[test]
fn five_sudden_questions_without_a_winner_share_the_win() {
    let mut g = tied();
    g.pass(T.sudden_intro + T.countdown);
    for i in 1..=5 {
        assert_eq!(g.state(1)["sudden_round"], i);
        g.say(1, "0", None);
        g.say(2, "0", None);
        g.pass(T.reveal);
        if i < 5 {
            g.pass(T.countdown);
        }
    }
    let s = g.state(1);
    assert_eq!(s["phase"], "results");
    assert_eq!(s["winners"], json!([1, 2]));
    assert_eq!(g.me(2, "position"), 1);
}

#[test]
fn sudden_death_with_somebody_missing() {
    // Only one of the tied players is here: 15 s for the other, then a win.
    let mut g = tied();
    g.drop_conn(2);
    g.pass(T.sudden_intro);
    assert_eq!(g.state(1)["ends_in_ms"], 15_000);
    g.pass(ms(14_999));
    assert_eq!(g.phase(), "sudden_intro");
    g.pass(ms(1));
    assert_eq!(g.state(1)["winners"], json!([1]));

    // Back in time: the question comes.
    let mut g = tied();
    g.drop_conn(2);
    g.pass(secs(10));
    g.join(102).unwrap();
    assert_eq!(g.phase(), "countdown");

    // Nobody of them comes back: shared.
    let mut g = tied();
    g.drop_conn(1);
    g.drop_conn(2);
    g.pass(secs(20));
    assert_eq!(g.state(3)["winners"], json!([1, 2]));

    // The other leaves for good.
    let mut g = tied();
    g.act(1, Action::Leave);
    assert_eq!(g.state(2)["winners"], json!([2]));
}

#[test]
fn the_host_ends_the_match() {
    let mut g = Game::playing(3, 10);
    g.play_rounds(1, 3, &[1]);
    g.next_question();
    g.right(2, None);
    g.act(1, Action::End);
    let s = g.state(2);
    assert_eq!(s["phase"], "results");
    assert_eq!(s["winners"], json!([1]));
    assert_eq!(s["me"]["score"], 0, "an unfinished round gives no points");
    assert_eq!(g.saved[0].rounds_played, 1);
    g.act(1, Action::End);
    assert_eq!(g.errors(), ["wrong_phase"]);

    // Before any round is over there is nothing to save; a tie is shared, no sudden death.
    let mut g = Game::playing(2, 10);
    g.act(1, Action::End);
    assert_eq!((g.phase(), g.saved.len()), ("results", 0));
    let mut g = tied();
    g.act(1, Action::End);
    assert_eq!(g.state(3)["winners"], json!([1, 2]));
}

#[test]
fn play_again_returns_the_group_to_the_lobby() {
    let mut g = Game::playing(4, 5);
    g.play_rounds(5, 4, &[1]);
    g.pass(T.reveal);
    g.act(4, Action::Leave);
    g.drop_conn(3);
    g.act(2, Action::Again);
    assert_eq!(g.errors(), ["not_host"]);
    g.pass(secs(60));
    g.act(1, Action::Again);
    let s = g.state(1);
    assert_eq!(s["phase"], "lobby");
    assert_eq!(s["player_count"], 3);
    assert_eq!(s["expires_in_ms"], 1_800_000);
    assert_eq!(s["me"]["score"], 0);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    let s = g.state(1);
    assert_eq!(
        (&s["round"], &s["me"]["position"]),
        (&json!(1), &Value::Null)
    );
    assert!(g.join(103).is_ok());
}

// ------------------------------------------------------------------ messages

#[test]
fn refused_actions_and_settings() {
    let mut g = Game::lobby(1, 5, true, typed);
    g.act(1, Action::Start);
    assert_eq!(g.errors(), ["not_enough_players"]);
    g.join(102).unwrap();
    g.act(1, Action::Settings(settings(5, false)));
    g.act(1, Action::Start);
    assert_eq!(g.errors(), ["not_enough_players"], "a host who only hosts");
    for a in [
        Action::Start,
        Action::Lock(true),
        Action::Remove(1),
        Action::End,
        Action::Again,
        Action::Settings(settings(5, true)),
    ] {
        g.act(2, a);
        assert_eq!(g.errors(), ["not_host"]);
    }
    g.act(1, Action::Remove(1));
    g.act(1, Action::Remove(77));
    g.act(1, Action::Again);
    assert_eq!(g.errors(), ["bad_message", "unknown_player", "wrong_phase"]);
    g.act(1, Action::Settings(settings(20, true)));
    assert_eq!(g.state(2)["settings"]["questions"], 20);
    g.act(1, Action::Start);
    g.act(1, Action::Start);
    g.act(1, Action::Settings(settings(5, true)));
    assert_eq!(g.errors(), ["wrong_phase", "wrong_phase"]);
}

#[test]
fn the_lobby_tells_which_topics_are_new() {
    let g = Game::lobby(5, 5, true, typed);
    // Odd users haven't unlocked topic 9.
    assert_eq!(
        g.state(1)["topics"],
        json!([
            { "skill_id": 4, "new_to_me": false, "new_to": 0 },
            { "skill_id": 9, "new_to_me": true, "new_to": 3 },
        ])
    );
    assert_eq!(g.state(2)["topics"][1]["new_to_me"], false);
    assert_eq!(g.state(2)["topics"][1]["new_to"], Value::Null);
}

/// An event that takes longer than the next phase must not lose that deadline.
#[test]
fn a_deadline_that_passed_meanwhile_is_still_due() {
    let mut g = Game::lobby(2, 5, true, typed);
    let start = g.now;
    g.act(1, Action::Start);
    g.now += secs(10);
    assert_eq!(g.room.deadline(), Some(start + T.countdown));
    g.room.tick(g.now);
    assert_eq!(g.phase(), "question");
    assert_eq!(g.state(1)["ends_in_ms"], 60_000);
}

#[test]
fn reactions() {
    let mut g = Game::lobby(3, 5, true, typed);
    g.news();
    g.act(2, Action::Reaction(Reaction::GoodGame));
    g.act(2, Action::Reaction(Reaction::GoodGame));
    let news = g.news();
    assert_eq!(news.len(), 3, "one per second, to everybody");
    assert_eq!(
        news[0].1,
        json!({ "type": "reaction", "id": 2, "name": "user102", "reaction": "good_game" })
    );
    g.pass(secs(1));
    g.act(2, Action::Reaction(Reaction::WellPlayed));
    assert_eq!(g.news().len(), 3);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    g.news();
    g.act(3, Action::Reaction(Reaction::WellPlayed));
    assert_eq!(g.news(), [], "never during a question");
}

#[test]
fn the_top_has_at_most_five_entries() {
    let mut g = Game::playing(12, 5);
    // 1, 2, 3 score 5, 3, 2; everybody else 1.
    g.play_rounds(1, 12, &(1..=12).collect::<Vec<_>>());
    assert_eq!(g.state(12)["top"].as_array().unwrap().len(), 3);
    assert_eq!(g.state(12)["top_more"], 0);
    // A new match where 12 people share the third place.
    let mut g = Game::lobby(14, 5, true, typed);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    for round in 0..5 {
        for id in 1..=14 {
            // 1 and 2 always first; the others take turns.
            let id = if id <= 2 {
                id
            } else {
                3 + (id - 3 + round) % 12
            };
            g.right(id, None);
        }
        if round < 4 {
            g.next_question();
        }
    }
    let s = g.state(14);
    let positions: Vec<_> = s["top"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["position"].as_u64().unwrap())
        .collect();
    assert_eq!(positions, [1, 2, 3, 3, 3]);
    assert_eq!(s["top_more"], 2);
}

/// Every object inside `v`, with the path to it.
fn walk<'a>(v: &'a Value, path: String, out: &mut Vec<(String, &'a Value)>) {
    out.push((path.clone(), v));
    match v {
        Value::Object(m) => m
            .iter()
            .for_each(|(k, v)| walk(v, format!("{path}/{k}"), out)),
        Value::Array(a) => a.iter().for_each(|v| walk(v, format!("{path}[]"), out)),
        _ => {}
    }
}

/// Checks one message as a client reads it.
pub(super) fn check_private(to: MemberId, msg: &Value) {
    let text = msg.to_string();
    let phase = msg["phase"].as_str().unwrap_or("");
    if phase != "reveal" {
        assert!(!text.contains("731000"), "an answer: {text}");
        assert!(!text.contains("EXPLAIN"), "an explanation: {text}");
        for field in ["answer", "explanation", "round_first"] {
            assert!(msg[field].is_null(), "{field}: {text}");
        }
    }
    assert!(!text.contains("user_id"), "{text}");
    let mut all = Vec::new();
    walk(msg, String::new(), &mut all);
    for (path, v) in all {
        // Scores and positions: one's own, and the first three places.
        for field in ["score", "position"] {
            if v.get(field).is_some() {
                assert!(path == "/me" || path == "/top[]", "{path}: {text}");
            }
        }
        if path == "/top[]" {
            assert!(v["position"].as_u64().unwrap() <= 3 && v["score"].as_i64().unwrap() > 0);
        }
        if path == "/me" {
            assert_eq!(v["id"], to, "somebody else's state");
            if phase == "question" {
                assert!(v["points"].is_null());
            }
        }
    }
    if let Some(players) = msg["players"].as_array() {
        assert!(["lobby", "results"].contains(&phase) || msg["me"]["host"] == true);
        for p in players {
            let keys: Vec<_> = p.as_object().unwrap().keys().collect();
            let mut expected = vec!["avatar", "connected", "host", "id", "name", "plays"];
            if msg["settings"]["guests"] == true && msg["me"]["host"] == true {
                expected.insert(2, "guest");
            }
            assert_eq!(keys, expected);
        }
    }
}

#[test]
fn a_full_match_of_thirty_never_tells_too_much() {
    let mut g = Game::lobby(30, 20, true, typed);
    g.act(1, Action::Start);
    let mut rounds = 0;
    while g.phase() != "results" {
        g.pass(ms(500));
        if g.phase() != "question" {
            continue;
        }
        rounds += 1;
        g.drop_conn(2 + rounds % 28);
        for id in 1..=30 {
            g.now += ms(37);
            if (id + rounds) % 4 == 0 {
                g.say(id, "13", Some(400));
            }
            if (id * rounds) % 7 != 0 {
                g.right(id, Some(u64::from(id) * 30));
            }
        }
        g.join(i64::from(102 + rounds % 28)).unwrap();
        g.act(1, Action::Lock(rounds % 2 == 0));
        g.pass(secs(22));
    }
    assert!(rounds >= 20);
    assert!(g.log.len() > 3000, "{}", g.log.len());
    let reveals = g.log.iter().filter(|(_, m)| m["phase"] == "reveal");
    assert!(reveals.clone().count() >= 20 * 29);
    assert!(reveals.clone().all(|(_, m)| m["answer"].is_string()));
    for (to, msg) in &g.log {
        check_private(*to, msg);
    }
    assert_eq!(g.saved.len(), 1);
}

// ------------------------------------------------------------------ settings and questions

fn topic(key: &str) -> Topic {
    Topic {
        key: key.into(),
        world_key: "w".into(),
        title: L10n::same(format!("Title of {key}")),
    }
}

#[test]
fn settings_are_checked() {
    let catalog: Catalog = (1..=6).map(|i| (i, topic(&format!("k{i}")))).collect();
    let check = |ids: &[i32], n, pace: &str| {
        Settings::check(&catalog, ids.to_vec(), n, pace, true, true, false).is_ok()
    };
    assert!(check(&[1], 5, "quick") && check(&[1, 2, 3, 4, 5], 20, "notebook"));
    let s = Settings::check(&catalog, vec![6, 2], 5, "quick", true, true, false).unwrap();
    assert!(s.guests && s.hidden && !s.open);
    for (guests, open, hidden) in [
        (false, false, false),
        (false, true, true),
        (true, true, true),
    ] {
        let s = Settings::check(&catalog, vec![1], 5, "quick", true, guests, open).unwrap();
        assert_eq!((s.guests, s.open, s.hidden), (guests, open, hidden));
    }
    assert_eq!(s.skills[0]["id"], 6);
    assert_eq!(s.skills[1]["key"], "k2");
    assert_eq!(s.skills[1]["title"]["gl"], "Title of k2");
    assert!(!check(&[], 5, "quick"));
    assert!(!check(&[1, 2, 3, 4, 5, 6], 5, "quick"));
    assert!(!check(&[1, 1], 5, "quick"));
    assert!(!check(&[7], 5, "quick"), "not a playable topic");
    assert!(!check(&[1], 7, "quick"));
    assert!(!check(&[1], 5, "Quick"));
    let code = new_code(&mut rand::thread_rng());
    assert_eq!(code.len(), 6);
    assert!(code
        .chars()
        .all(|c| "ABCDEFGHJKMNPQRSTUVWXYZ23456789".contains(c)));
    assert_eq!(T.pace(Pace::Quick), (secs(30), secs(10)));
    assert_eq!(T.pace(Pace::Normal), (secs(60), secs(20)));
    assert_eq!(T.pace(Pace::Notebook), (secs(120), secs(40)));
}

#[test]
fn playable_topics_give_only_allowed_questions() {
    let all: Vec<&str> = WORLDS
        .iter()
        .flat_map(|w| w.skills)
        .map(|s| s.key)
        .collect();
    let keys = eligible_keys();
    let out: Vec<_> = all.iter().filter(|k| !keys.contains(*k)).collect();
    println!("{} of {} playable; not: {out:?}", keys.len(), all.len());
    assert!(keys.len() * 10 >= all.len() * 8, "too few topics: {out:?}");
    assert!(keys.contains("add_within_20"));
    assert!(keys.contains("count_to_20") && keys.contains("special_angles"));
    let catalog: Catalog = (1..).zip(keys.iter().map(|k| topic(k))).collect();
    for ids in (1..=keys.len() as i32).collect::<Vec<_>>().chunks(5) {
        let s = Settings::check(&catalog, ids.to_vec(), 10, "normal", true, false, false).unwrap();
        let qs = make_questions(&catalog, &s).unwrap();
        assert_eq!(qs.len(), 10 + SUDDEN_QUESTIONS);
        for q in &qs {
            assert!(allowed(q.input), "{q:?}");
            assert_eq!(q.tries(), if q.input == Input::Choice { 1 } else { 3 });
            let o = q.public.as_object().unwrap();
            assert!(!o.contains_key("answer") && !o.contains_key("explanation"));
            // The stored answer is right for the check that players' answers go through.
            assert!(crate::routes::sessions::check_plain(
                q.input,
                q.lowest_terms,
                &q.answer,
                &q.answer,
                q.choices.as_deref(),
                q.tolerance.as_deref()
            )
            .unwrap());
        }
    }
}

/// The topics with few questions (cycle 52), alone in the longest match.
#[test]
fn topics_with_few_questions_repeat_late() {
    let catalog: Catalog = [(1, topic("count_to_20")), (2, topic("special_angles"))].into();
    for ids in [vec![1], vec![2], vec![1, 2]] {
        for n in QUESTION_COUNTS {
            let s =
                Settings::check(&catalog, ids.clone(), n, "normal", true, false, false).unwrap();
            for _ in 0..15 {
                let qs = make_questions(&catalog, &s).unwrap();
                let mut seen: HashMap<String, usize> = HashMap::new();
                for (i, q) in qs.iter().enumerate() {
                    let what = format!("{}{}", q.public["prompt"]["en"], q.public["expression"]);
                    if let Some(before) = seen.insert(what, i) {
                        assert!(i - before > 10, "{ids:?}: {before} and {i} of {n}");
                        assert!(n == 20 && ids.len() == 1, "enough for {n}");
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ guests (cycle 52)

/// Nothing in a message of a room with guests says who anybody is.
pub(super) fn check_anonymous(msg: &Value) {
    let mut all = Vec::new();
    walk(msg, String::new(), &mut all);
    for (path, v) in all {
        assert!(!path.contains("user"), "{path}: {msg}");
        if path.ends_with("/avatar") {
            assert!(v.is_null(), "{path}: {msg}");
        }
        // Titles and questions are not about people.
        if path.ends_with("/name") {
            let name = v.as_str().unwrap();
            assert!(
                name[1..].parse::<u32>().is_ok() && name.starts_with('P'),
                "{path}: {msg}"
            );
        }
    }
    let host = msg["me"]["host"] == true;
    for p in msg["players"].as_array().into_iter().flatten() {
        assert_eq!(p["name"], json!(format!("P{}", p["id"])));
        assert_eq!(p["guest"].is_boolean(), host, "only the host is told");
    }
}

#[test]
fn everybody_is_a_number_in_a_room_with_guests() {
    let mut g = Game::with_guests(4, 5);
    for user in [102, 103] {
        g.join(user).unwrap();
    }
    assert_eq!(g.me(1, "name"), "P1");
    assert_eq!(g.me(3, "name"), "P3");
    assert_eq!(
        (g.me(3, "guest"), g.me(6, "guest")),
        (json!(true), json!(false))
    );
    let guests: Vec<_> = g.state(1)["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["guest"].as_bool().unwrap())
        .collect();
    assert_eq!(guests, [false, true, true, true, true, false, false]);
    assert_eq!(
        serde_json::to_value(g.room.summary().host).unwrap(),
        json!({ "name": "P1", "avatar": null })
    );
    // Topics: guests haven't unlocked anything, and that is not news to anybody.
    let topics = g.state(1)["topics"].clone();
    assert_eq!(
        (&topics[0]["new_to"], &topics[1]["new_to"]),
        (&json!(0), &json!(2))
    );
    assert_eq!(g.state(2)["topics"][1]["new_to_me"], false);
    assert_eq!(g.state(7)["topics"][1]["new_to_me"], true);
    // Only guests need the names of the topics.
    assert_eq!(g.state(2)["skills"][0]["title"]["en"], "Add");
    assert_eq!(g.state(1)["skills"], Value::Null);

    g.act(2, Action::Reaction(Reaction::GoodGame));
    g.act(6, Action::Reaction(Reaction::GoodGame));
    g.act(1, Action::Start);
    g.pass(T.countdown);
    // Members 2 (guest) and 6 (account) tie, and 6 wins the sudden death.
    for first in [2, 6] {
        g.right(first, None);
        g.right(8 - first, None);
        g.right(3, None);
        g.drop_conn(4);
        // Longer than the time after the first correct answer.
        g.pass(secs(22));
        assert_eq!(g.guest(4), Ok(4));
        g.next_question();
    }
    g.play_rounds(3, 7, &[]);
    g.pass(T.reveal + T.sudden_intro + T.countdown);
    g.right(6, None);
    g.pass(secs(2) + T.reveal);
    assert_eq!(g.state(2)["winners"], json!([6]));
    assert_eq!(g.state(2)["top"][1]["name"], "P2");
    assert!(g.log.iter().any(|(_, m)| m["round_first"]["name"] == "P2"));
    assert!(g.log.iter().any(|(_, m)| m["type"] == "reaction"));
    for (to, msg) in &g.log {
        check_private(*to, msg);
        check_anonymous(msg);
    }
    // Only the accounts are stored, with their real position.
    let saved: Vec<_> = g.saved[0]
        .players
        .iter()
        .map(|p| (p.user_id, p.position, p.winner))
        .collect();
    assert_eq!(
        saved,
        [
            (101, Some(4), false),
            (102, Some(1), true),
            (103, Some(4), false)
        ]
    );
}

#[test]
fn a_match_of_guests_alone_is_not_stored() {
    let mut g = Game::with_guests(2, 5);
    let mut s = g.room_settings();
    s.host_plays = false;
    g.act(1, Action::Settings(s));
    g.act(1, Action::Start);
    g.pass(T.countdown);
    g.right(2, None);
    g.right(3, None);
    g.act(1, Action::End);
    assert_eq!(g.state(2)["winners"], json!([2]));
    assert!(g.saved.is_empty());
}

#[test]
fn a_guest_is_never_the_host() {
    let mut g = Game::with_guests(3, 5);
    assert_eq!(g.state(2)["host_away"], false);
    g.act(1, Action::Start);
    g.pass(T.countdown);
    // The host goes: the match goes on without anybody in charge.
    g.act(1, Action::Leave);
    g.play_rounds(5, 4, &[2, 3]);
    g.pass(T.reveal);
    assert_eq!(g.phase(), "results");
    for id in 2..=4 {
        assert_eq!(g.me(id, "host"), false);
        assert_eq!(g.state(id)["host_away"], true);
        g.act(id, Action::Again);
    }
    assert_eq!(g.errors(), ["not_host"; 3]);
    assert_eq!(
        g.room.summary().host_user,
        None,
        "free to open another room"
    );
    assert_eq!(g.room.summary().host.unwrap().name, "P1");

    // Another account takes over at once, although a guest has been here for longer.
    let mut g = Game::with_guests(3, 5);
    assert_eq!(g.join(102), Ok(5));
    g.act(1, Action::Leave);
    assert_eq!(g.me(5, "host"), true);
    assert_eq!(g.me(2, "host"), false);
}

#[test]
fn the_role_waits_in_the_lobby() {
    let mut g = Game::with_guests(3, 5);
    g.act(1, Action::Lock(true));
    g.drop_conn(1);
    g.news();
    g.pass(T.drop_grace);
    let news = g.news();
    assert_eq!(news.len(), 3);
    assert!(news.iter().all(|(_, m)| m["host_away"] == true));
    g.pass(T.host_gone_lobby * 2);
    assert_eq!(g.join(101), Ok(1), "back after long");
    assert_eq!(g.me(1, "host"), true);
    assert_eq!(g.state(2)["host_away"], false);

    // The host goes and nobody here can lead: the room closes for everybody.
    g.act(1, Action::Leave);
    assert!(g.room.is_closed());

    // With another account here, they take over.
    let mut g = Game::with_guests(2, 5);
    assert_eq!(g.join(102), Ok(4));
    g.act(1, Action::Leave);
    assert!(!g.room.is_closed());
    assert_eq!(g.me(4, "host"), true);
    assert_eq!(g.state(2)["host_away"], false);
}

#[test]
fn removed_guests_and_numbers() {
    let mut g = Game::with_guests(3, 5);
    g.act(1, Action::Remove(3));
    assert_eq!(g.closed, [(3, close::REMOVED)]);
    assert_eq!(g.guest(3), Err(close::REMOVED));
    let reason = |g: &Game, id| g.room.summary().reason(Some(Key::Guest(id)));
    assert_eq!(reason(&g, 3), Some("removed"));
    assert_eq!(g.room.summary().reason(None), None);
    assert!(
        g.room.summary().guests.contains(&3),
        "the token stays known"
    );
    // A guest and an account with the same number are not the same.
    assert_eq!(g.join(3), Ok(5));
    // Numbers are never used again.
    g.act(4, Action::Leave);
    assert!(!g.room.summary().guests.contains(&4));
    assert_eq!(g.guest(4), Ok(6));
    assert_eq!(g.me(6, "name"), "P6");
    g.act(1, Action::Start);
    assert_eq!(g.room.summary().reason(None), Some("started"));
    assert_eq!(reason(&g, 2), None);
    g.act(2, Action::Leave);
    assert_eq!(g.guest(2), Ok(2), "back in the match");

    // Never into a room without guests.
    let mut g = Game::lobby(2, 5, true, typed);
    assert_eq!(g.guest(1), Err(close::NOT_FOUND));
    assert_eq!(g.state(1)["host_away"], false);
    assert_eq!(g.state(1)["settings"]["guests"], false);
    assert_eq!(
        (g.me(1, "name"), g.me(1, "guest")),
        (json!("user101"), json!(false))
    );
}

#[test]
fn guests_are_fixed_for_the_life_of_the_room() {
    for guests in [false, true] {
        let mut g = Game::room(5, true, typed, guests);
        g.join(101).unwrap();
        let mut s = g.room_settings();
        s.questions = 20;
        g.act(1, Action::Settings(s.clone()));
        assert_eq!(g.state(1)["settings"]["questions"], 20);
        s.questions = 10;
        s.guests = !guests;
        g.act(1, Action::Settings(s));
        assert_eq!(g.errors(), ["invalid_settings"]);
        let s = &g.state(1)["settings"];
        assert_eq!(
            (&s["questions"], &s["guests"]),
            (&json!(20), &json!(guests))
        );
    }
}

// ------------------------------------------------------------------ open rooms (cycle 55)

/// A lobby made open, with or without guests: the host (user 101) and users 102…
fn open_lobby(n: u32, guests: bool) -> Game {
    let mut g = Game::room(5, true, typed, guests);
    g.room = Room::new(
        "ABC234".into(),
        T,
        Settings {
            guests,
            open: true,
            hidden: true,
            ..settings(5, true)
        },
        who(101),
        Box::new(|s| Some((1..=s.questions + SUDDEN_QUESTIONS).map(typed).collect())),
        g.now,
    );
    for i in 1..=n {
        assert_eq!(g.join(100 + i64::from(i)), Ok(i));
    }
    g
}

fn listed(g: &Game, user: i64) -> bool {
    g.room.summary().listed_for(Key::User(user), g.now)
}

#[test]
fn a_room_is_listed_while_somebody_new_can_join_it() {
    assert!(!listed(&Game::lobby(2, 5, true, typed), 200), "not open");
    assert!(!listed(&Game::with_guests(1, 5), 200), "only by its link");

    let mut g = open_lobby(0, false);
    g.join(101).unwrap();
    g.join(102).unwrap();
    assert!(listed(&g, 200));
    // The host looks at another app for a while.
    g.drop_conn(1);
    g.pass(LISTED_WITHOUT_HOST - ms(1));
    assert!(listed(&g, 200));
    g.pass(ms(1));
    assert!(!listed(&g, 200), "gone for too long");
    g.join(101).unwrap();
    assert!(listed(&g, 200));
    assert!(!listed(&g, 101) && !listed(&g, 102), "already in it");

    g.act(1, Action::Lock(true));
    assert!(!listed(&g, 200), "locked");
    g.act(1, Action::Lock(false));
    // The host takes it off the list and puts it back; nobody else can.
    g.act(2, Action::Open(false));
    assert_eq!(g.errors(), ["not_host"]);
    assert!(listed(&g, 200));
    g.act(1, Action::Open(false));
    assert_eq!(g.state(2)["settings"]["open"], false);
    assert!(!listed(&g, 200));
    g.act(1, Action::Open(true));
    assert!(listed(&g, 200));
    // Another match is still the same room.
    let mut s = g.room_settings();
    s.questions = 20;
    (s.open, s.hidden) = (false, false);
    g.act(1, Action::Settings(s));
    assert_eq!(g.state(1)["settings"]["questions"], 20);
    assert_eq!(g.state(1)["settings"]["names_hidden"], true);
    assert!(listed(&g, 200));

    g.join(103).unwrap();
    g.act(1, Action::Remove(3));
    assert!(!listed(&g, 103), "removed");
    g.act(1, Action::Start);
    assert!(!listed(&g, 200), "started");
    g.act(1, Action::Open(true));
    assert_eq!(g.errors(), ["wrong_phase"]);

    let g = open_lobby(MAX_PLAYERS as u32, true);
    assert!(!listed(&g, 200), "full");
}

#[test]
fn a_room_with_names_never_becomes_open() {
    let mut g = Game::lobby(2, 5, true, typed);
    g.act(1, Action::Open(true));
    assert_eq!(g.errors(), ["invalid_settings"]);
    assert!(!listed(&g, 200));
    g.act(2, Action::ShowName(true));
    assert_eq!(g.errors(), ["invalid_settings"], "already shown");
    // One with guests has no names to protect: it may be opened later.
    let mut g = Game::with_guests(1, 5);
    g.act(1, Action::Open(true));
    assert!(listed(&g, 200));
}

#[test]
fn everybody_shows_only_their_own_name() {
    let mut g = open_lobby(3, true);
    assert_eq!(g.guest(9), Ok(4));
    for (_, msg) in &g.log {
        if msg["type"] == "state" {
            assert!(!msg.to_string().contains("user10"), "{msg}");
        }
    }
    g.act(2, Action::ShowName(true));
    let names = |g: &Game, to| -> Vec<String> {
        let s = g.state(to);
        let players = s["players"].as_array().unwrap();
        players
            .iter()
            .map(|p| p["name"].as_str().unwrap().to_string())
            .collect()
    };
    for to in 1..=4 {
        assert_eq!(names(&g, to), ["P1", "user102", "P3", "P4"]);
        let avatar = &g.state(to)["players"][1]["avatar"];
        assert!(avatar.is_object(), "{avatar}");
    }
    assert_eq!(
        (g.me(2, "shows_name"), g.me(1, "shows_name")),
        (json!(true), json!(false))
    );
    // A lost connection doesn't change it; a guest has no name.
    g.drop_conn(2);
    g.join(102).unwrap();
    assert_eq!(names(&g, 1)[1], "user102");
    g.act(4, Action::ShowName(true));
    assert_eq!(g.errors(), ["invalid_settings"]);
    // Outside the room the host is a number, whatever they show inside.
    g.act(1, Action::ShowName(true));
    assert_eq!(names(&g, 4)[0], "user101");
    let host = g.room.summary().host.unwrap();
    assert_eq!((host.name.as_str(), host.avatar), ("P1", None));
    // And back.
    g.act(2, Action::ShowName(false));
    assert_eq!(names(&g, 1), ["user101", "P2", "P3", "P4"]);
    assert!(!g.state(1).to_string().contains("user102"));
    // Not during the match.
    g.act(1, Action::Start);
    g.act(3, Action::ShowName(true));
    assert_eq!(g.errors(), ["wrong_phase"]);
    // Leaving the lobby and coming back starts hidden again.
    let mut g = open_lobby(2, false);
    g.act(2, Action::ShowName(true));
    g.act(2, Action::Leave);
    let id = g.join(102).unwrap();
    assert_eq!(g.me(id, "name"), json!(format!("P{id}")));
}
