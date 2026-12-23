use super::*;
use crate::{
    curriculum::WORLDS,
    daily::{self, SkillInfo},
    duel::DUEL_QUESTIONS,
    exam,
    generators::{self, GENERATOR_KEYS, QUESTIONS_PER_SESSION},
    mistakes::{self, Topic, TopicKey},
};
use chrono::Utc;
use rand::{rngs::StdRng, Rng, SeedableRng};

/// Sessions generated per skill and per case.
const SESSIONS: u64 = 200;

fn possible(key: &str) -> bool {
    !IMPOSSIBLE_SKILLS.contains(&key)
}

fn assert_rules(what: &str, qs: &[&Question]) {
    let v = violations(qs);
    assert!(v.is_empty(), "{what}: {v:#?}");
}

// ------------------------------------------------------------------ the picker

#[test]
fn pick_best_returns_first_perfect_else_first_best() {
    // Perfect candidate at attempt 2: returned, nothing more drawn.
    let mut drawn = 0;
    let got = pick_best(
        10,
        3,
        |i| {
            drawn += 1;
            Some(i)
        },
        |i| [1, 2, 3, 3][*i.min(&3)],
        |_| true,
    );
    assert_eq!((got, drawn), (Some(2), 3));
    // Never perfect: the first with the highest score, after exactly `tries` draws.
    let mut drawn = 0;
    let got = pick_best(
        5,
        3,
        |i| {
            drawn += 1;
            Some(i)
        },
        |i| [0, 2, 1, 2, 0][*i],
        |_| true,
    );
    assert_eq!((got, drawn), (Some(1), 5));
    // No generator → None; zero tries still draws once.
    assert_eq!(pick_best(5, 3, |_| None::<u32>, |_| 0, |_| true), None);
    assert_eq!(pick_best(0, 3, Some, |_| 0, |_| true), Some(0));
}

fn q(prompt: &str, expression: &str, answer: &str) -> Question {
    let mut q = generators::generate_at("count_to_20", &mut StdRng::seed_from_u64(0), 0, 10)
        .expect("generator");
    q.prompt = crate::l10n::L10n::same(prompt);
    q.expression = expression.into();
    q.answer = answer.into();
    q
}

#[test]
fn rules_score_repeats_and_equal_answers() {
    let mut r = SessionRules::new();
    let a = q("p", "1 + 1", "2");
    assert_eq!(r.score(&a), BOTH_RULES);
    r.accept(&a);
    // Same question: repeat and same answer.
    assert_eq!(r.score(&a), 0);
    // New question, same answer (also written differently: 2 = 4/2 = 2.0).
    for ans in ["2", "4/2", "2.0", " 2 "] {
        assert_eq!(r.score(&q("p", "3 − 1", ans)), 2, "{ans}");
    }
    // Same expression, other prompt: a different question.
    assert_eq!(r.score(&q("other", "1 + 1", "5")), BOTH_RULES);
    // Choice answers compare as text (case-insensitive).
    r.accept(&q("p", "3 ? 5", "<"));
    assert_eq!(r.score(&q("p", "2 ? 9", "<")), 2);
    assert_eq!(r.score(&q("p", "9 ? 2", ">")), BOTH_RULES);
    // Only the previous answer counts: "2" again after "<" is fine.
    assert_eq!(r.score(&q("p", "5 − 3", "2")), BOTH_RULES);
    // A figure makes a different question.
    let mut fig = q("p", "1 + 1", "7");
    fig.figure = generators::generate_at("perimeter", &mut StdRng::seed_from_u64(1), 0, 10)
        .and_then(|q| q.figure);
    assert!(fig.figure.is_some());
    assert!(!r.is_repeat(&fig));
}

#[test]
fn next_regenerates_until_both_rules_hold() {
    let mut r = SessionRules::new();
    let mut pool = vec![
        q("p", "b", "2"), // fresh, new answer → taken third
        q("p", "c", "1"), // same answer as "a"
        q("p", "a", "1"), // repeat
    ];
    r.accept(&q("p", "a", "1"));
    let got = r.next_at(0, 10, |_| pool.pop()).unwrap();
    assert_eq!(got.expression, "b");
    assert!(pool.is_empty());
    // Impossible: keeps the best (a fresh question beats a new answer).
    let mut calls = 0;
    let mut positions = vec![];
    let got = r
        .next_at(4, 10, |p| {
            positions.push(p);
            calls += 1;
            Some(if calls % 2 == 0 {
                q("p", "b", "9") // repeat, new answer
            } else {
                q("p", "d", "2") // fresh, same answer
            })
        })
        .unwrap();
    assert_eq!(got.expression, "d");
    assert_eq!(calls, MAX_TRIES + 9 * WIDEN_TRIES);
    assert_eq!(positions, attempt_positions(&[4], 10));
}

#[test]
fn attempts_stay_at_the_level_then_widen_nearest_first() {
    let seq = attempt_positions(&[4], 10);
    assert_eq!(seq.len(), MAX_TRIES + 9 * WIDEN_TRIES);
    assert!(seq[..MAX_TRIES].iter().all(|p| *p == 4));
    let blocks: Vec<usize> = seq[MAX_TRIES..]
        .chunks(WIDEN_TRIES)
        .map(|c| {
            assert!(c.iter().all(|p| *p == c[0]));
            c[0]
        })
        .collect();
    assert_eq!(blocks, vec![3, 5, 2, 6, 1, 7, 0, 8, 9]);
    // Several base positions (mistakes: failed ±1, shuffled): cycled in the given order.
    let seq = attempt_positions(&[9, 8], 10);
    assert_eq!(&seq[..4], &[9, 8, 9, 8]);
    assert_eq!(seq[MAX_TRIES], 7);
    assert_eq!(*seq.last().unwrap(), 0);
    assert_eq!(seq.len(), MAX_TRIES + 8 * WIDEN_TRIES);
}

// ------------------------------------------------------------------ every skill

/// Raw generation (before cycle 17) breaks the rules for many skills: this is what the tests
/// below catch. Proves they fail without the fix.
#[test]
fn raw_generation_breaks_the_rules() {
    let mut broken = 0;
    for key in GENERATOR_KEYS {
        let mut rng = StdRng::seed_from_u64(17);
        let bad = (0..SESSIONS).any(|_| {
            let qs: Vec<Question> = (0..QUESTIONS_PER_SESSION)
                .map(|i| generators::generate_at(key, &mut rng, i, QUESTIONS_PER_SESSION).unwrap())
                .collect();
            !violations(&qs.iter().collect::<Vec<_>>()).is_empty()
        });
        broken += usize::from(bad);
    }
    assert!(broken >= 10, "only {broken} skills broke the rules");
}

/// Practice and duel sessions of every skill (positions 0..=9, easy to hard).
#[test]
fn practice_and_duel_sessions_keep_the_rules_for_every_skill() {
    assert_eq!(GENERATOR_KEYS.len(), 110);
    for key in GENERATOR_KEYS.iter().filter(|k| possible(k)) {
        for (count, kind) in [
            (QUESTIONS_PER_SESSION, "practice"),
            (DUEL_QUESTIONS, "duel"),
        ] {
            for seed in 0..SESSIONS {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = generators::generate(key, &mut rng, count).unwrap();
                assert_eq!(qs.len(), count);
                assert_rules(
                    &format!("{kind} {key} seed {seed}"),
                    &qs.iter().collect::<Vec<_>>(),
                );
            }
        }
    }
}

/// Sessions that stay at one difficulty position (a daily challenge or a mistakes session can
/// ask one skill several times at the same level): every skill, every position 0..=9.
#[test]
fn same_position_sessions_keep_the_rules_for_every_skill() {
    for key in GENERATOR_KEYS.iter().filter(|k| possible(k)) {
        for pos in 0..QUESTIONS_PER_SESSION {
            for seed in 0..SESSIONS {
                let mut rng = StdRng::seed_from_u64(seed);
                let mut rules = SessionRules::new();
                let qs: Vec<Question> = (0..daily::DAILY_QUESTIONS)
                    .map(|_| {
                        rules
                            .next_at(pos, QUESTIONS_PER_SESSION, |p| {
                                generators::generate_at(key, &mut rng, p, QUESTIONS_PER_SESSION)
                            })
                            .unwrap()
                    })
                    .collect();
                assert_rules(
                    &format!("{key} position {pos} seed {seed}"),
                    &qs.iter().collect::<Vec<_>>(),
                );
            }
        }
    }
}

/// QA cycle 21: in an eligible skill positions 2 and 6 are always interactive (also after the
/// session rules regenerated them: a tiny pool must not fall back to a plain question) and
/// two interactive questions are never adjacent.
#[test]
fn interactive_positions_survive_the_rules_for_every_skill() {
    let mut eligible = 0;
    for key in GENERATOR_KEYS
        .iter()
        .filter(|k| generators::has_interactive(k))
    {
        eligible += 1;
        for count in [QUESTIONS_PER_SESSION, DUEL_QUESTIONS] {
            for seed in 0..300 {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = generators::generate(key, &mut rng, count).unwrap();
                let inter: Vec<bool> = qs.iter().map(|q| q.input.is_interactive()).collect();
                for p in [2, 6] {
                    assert!(
                        inter[p],
                        "{key} seed {seed} n {count}: position {p} {inter:?}"
                    );
                }
                assert!(
                    !inter.windows(2).any(|w| w[0] && w[1]),
                    "{key} seed {seed}: adjacent {inter:?}"
                );
            }
        }
    }
    assert!(eligible > 20);
    // Same-position sessions (daily, mistakes): every question asked at position 2 or 6 of an
    // eligible skill stays interactive, however often it is regenerated.
    for key in GENERATOR_KEYS
        .iter()
        .filter(|k| generators::has_interactive(k))
    {
        for pos in [2, 6] {
            for seed in 0..100 {
                let mut rng = StdRng::seed_from_u64(seed);
                let mut rules = SessionRules::new();
                for _ in 0..daily::DAILY_QUESTIONS {
                    let q = rules
                        .next_at(pos, QUESTIONS_PER_SESSION, |p| {
                            generators::generate_at(key, &mut rng, p, QUESTIONS_PER_SESSION)
                        })
                        .unwrap();
                    assert!(q.input.is_interactive(), "{key} pos {pos} seed {seed}");
                }
            }
        }
    }
}

// ------------------------------------------------------------------ session kinds

#[test]
fn exam_sessions_keep_the_rules() {
    let mut id = 0;
    for w in WORLDS {
        let skills: Vec<(i32, String)> = w
            .skills
            .iter()
            .map(|s| {
                id += 1;
                (id, s.key.to_string())
            })
            .collect();
        for seed in 0..SESSIONS {
            let mut rng = StdRng::seed_from_u64(seed);
            let qs = exam::generate_exam(&skills, &mut rng).unwrap();
            assert_eq!(qs.len(), exam::EXAM_QUESTIONS);
            // Every skill still asked at least once.
            for (sid, _) in &skills {
                assert!(qs.iter().any(|(i, _)| i == sid));
            }
            assert_rules(
                &format!("exam {} seed {seed}", w.key),
                &qs.iter().map(|(_, q)| q).collect::<Vec<_>>(),
            );
        }
    }
}

#[test]
fn daily_sessions_keep_the_rules() {
    let all: Vec<(usize, &str)> = WORLDS
        .iter()
        .enumerate()
        .flat_map(|(wi, w)| w.skills.iter().map(move |s| (wi, s.key)))
        .collect();
    let now = Utc::now();
    // Single-skill pools (8 questions of one skill, at every star level) ...
    for (i, (wi, key)) in all.iter().enumerate() {
        for stars in 0..=3 {
            let pool = vec![SkillInfo {
                id: i as i32 + 1,
                key: key.to_string(),
                world_index: *wi,
                stars,
                last_practised: None,
                exam_world: false,
            }];
            for seed in 0..SESSIONS / 4 {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = daily::generate(&pool, now, &mut rng).unwrap();
                assert_rules(
                    &format!("daily {key} stars {stars} seed {seed}"),
                    &qs.iter().map(|(_, q)| q).collect::<Vec<_>>(),
                );
            }
        }
    }
    // ... and random mixed pools.
    let mut pick = StdRng::seed_from_u64(99);
    for seed in 0..SESSIONS * 5 {
        let n = pick.gen_range(1..=6);
        let pool: Vec<SkillInfo> = (0..n)
            .map(|_| {
                let i = pick.gen_range(0..all.len());
                SkillInfo {
                    id: i as i32 + 1,
                    key: all[i].1.to_string(),
                    world_index: all[i].0,
                    stars: pick.gen_range(0..=3),
                    last_practised: None,
                    exam_world: false,
                }
            })
            .collect();
        let mut rng = StdRng::seed_from_u64(seed);
        let qs = daily::generate(&pool, now, &mut rng).unwrap();
        assert_rules(
            &format!("daily mixed seed {seed}"),
            &qs.iter().map(|(_, q)| q).collect::<Vec<_>>(),
        );
    }
}

fn topic(skill_id: i32, position: usize, seen: Vec<String>) -> Topic {
    Topic {
        key: TopicKey::new(skill_id, None),
        count: 1,
        last_seen: Utc::now(),
        position,
        seen,
        order: 0,
        fixed_progress: 0,
    }
}

#[test]
fn mistakes_sessions_keep_the_rules() {
    // One topic per skill (10 questions of one skill near one level), every position.
    for (i, key) in GENERATOR_KEYS.iter().enumerate() {
        for pos in 0..QUESTIONS_PER_SESSION {
            let topics = vec![(key.to_string(), topic(i as i32, pos, vec![]))];
            for seed in 0..SESSIONS / 10 {
                let mut rng = StdRng::seed_from_u64(seed);
                let qs = mistakes::generate_session(&topics, &mut rng).unwrap();
                assert_rules(
                    &format!("mistakes {key} position {pos} seed {seed}"),
                    &qs.iter().map(|p| &p.question).collect::<Vec<_>>(),
                );
            }
        }
    }
    // Mixed topics with a failed question each (never asked again).
    let mut pick = StdRng::seed_from_u64(5);
    for seed in 0..SESSIONS * 2 {
        let topics: Vec<(String, Topic)> = (0..pick.gen_range(1..=mistakes::MAX_TOPICS))
            .map(|t| {
                let key = GENERATOR_KEYS[pick.gen_range(0..GENERATOR_KEYS.len())];
                let pos = pick.gen_range(0..QUESTIONS_PER_SESSION);
                let failed = generators::generate_at(key, &mut pick, pos, 10).unwrap();
                (
                    key.to_string(),
                    topic(t as i32, pos, vec![question_fingerprint(&failed)]),
                )
            })
            .collect();
        let mut rng = StdRng::seed_from_u64(seed);
        let qs = mistakes::generate_session(&topics, &mut rng).unwrap();
        assert_rules(
            &format!("mistakes mixed seed {seed}"),
            &qs.iter().map(|p| &p.question).collect::<Vec<_>>(),
        );
        for p in &qs {
            assert!(!topics[p.topic]
                .1
                .seen
                .contains(&question_fingerprint(&p.question)));
        }
    }
}
