//! Avatar catalogue, default, validation and unlock rules (cycle 40).

use super::*;
use serde_json::json;

fn earned(keys: &[&str]) -> HashSet<String> {
    keys.iter().map(|k| k.to_string()).collect()
}

fn ids(cat: &str) -> Vec<&'static str> {
    category(cat).parts.iter().map(|p| p.id.as_str()).collect()
}

fn av(v: Value) -> Avatar {
    serde_json::from_value(v).unwrap()
}

fn base() -> Avatar {
    av(
        json!({"face": "tone_1", "hair": "short", "hair_color": "black", "eyes": "round",
              "mouth": "smile", "accessory": "none", "background": "sky", "frame": "none"}),
    )
}

fn code(r: Result<(), AppError>) -> String {
    match r {
        Err(e @ AppError::Validation(_)) => {
            assert_eq!(e.status().as_u16(), 400);
            assert_eq!(e.code(), "validation_error");
            e.to_string()
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn catalogue_matches_the_contract() {
    let keys: Vec<&str> = catalogue().iter().map(|c| c.key).collect();
    assert_eq!(keys, CATEGORIES);
    assert_eq!(
        ids("face"),
        ["tone_1", "tone_2", "tone_3", "tone_4", "tone_5", "tone_6"]
    );
    assert_eq!(
        ids("hair"),
        ["none", "short", "curly", "long", "ponytail", "bun", "afro", "spiky"]
    );
    assert_eq!(
        ids("hair_color"),
        ["black", "brown", "chestnut", "blonde", "ginger", "grey", "blue", "pink"]
    );
    assert_eq!(ids("eyes"), ["round", "happy", "wink", "sleepy", "sparkle"]);
    assert_eq!(ids("mouth"), ["smile", "grin", "open", "tongue", "calm"]);
    assert_eq!(
        ids("accessory"),
        [
            "none",
            "glasses",
            "sunglasses",
            "bow",
            "cap",
            "flower",
            "headphones",
            "crown",
            "star_clip"
        ]
    );
    let bg = ids("background");
    assert_eq!(
        &bg[..8],
        ["sky", "mint", "sun", "peach", "lilac", "rose", "ocean", "night"]
    );
    assert_eq!(bg.len(), 8 + WORLDS.len());
    for (i, w) in WORLDS.iter().enumerate() {
        assert_eq!(bg[8 + i], format!("planet_{}", w.key));
    }
    assert_eq!(ids("frame"), ["none", "gold"]);
    // Free parts per category (spec: 6 / 8 / 8 / 5 / 5 / >=8 accessories / 8 backgrounds).
    let free = |c: &str| category(c).free().len();
    assert_eq!(
        [
            free("face"),
            free("hair"),
            free("hair_color"),
            free("eyes"),
            free("mouth")
        ],
        [6, 8, 8, 5, 5]
    );
    assert!(ids("accessory").len() >= 8);
    assert_eq!(free("background"), 8);
    // Lockable ids are unique across every category (`new_cosmetics` carries bare ids).
    let lock: Vec<&str> = lockable().map(|(p, _)| p.id.as_str()).collect();
    for id in &lock {
        let n = catalogue()
            .iter()
            .flat_map(|c| c.parts.iter())
            .filter(|p| p.id == *id)
            .count();
        assert_eq!(n, 1, "{id}");
    }
    assert_eq!(lock.len(), 3 + WORLDS.len() + 1);
}

#[test]
fn contract_doc_lists_every_part() {
    let doc = include_str!("../../../docs/API.md");
    let start = doc.find("## Avatar & cosmetics").expect("avatar section");
    let section = &doc[start..start + doc[start..].find("\n## Badges").unwrap()];
    for c in catalogue() {
        for p in &c.parts {
            assert!(section.contains(&format!("`{}`", p.id)), "{} missing", p.id);
        }
    }
}

#[test]
fn default_is_deterministic_and_friendly() {
    // Pinned: existing players' look must never change between releases.
    assert_eq!(
        Avatar::default_for(1),
        av(
            json!({"face": "tone_6", "hair": "curly", "hair_color": "brown", "eyes": "round",
                  "mouth": "smile", "accessory": "flower", "background": "mint",
                  "frame": "none"})
        )
    );
    assert_eq!(
        Avatar::default_for(42),
        av(
            json!({"face": "tone_2", "hair": "afro", "hair_color": "grey", "eyes": "sparkle",
                  "mouth": "smile", "accessory": "glasses", "background": "sun",
                  "frame": "none"})
        )
    );
    let mut seen = HashSet::new();
    for id in 1..500 {
        let a = Avatar::default_for(id);
        assert_eq!(a, Avatar::default_for(id));
        // Only free parts: a default never needs an unlock.
        assert!(a.validate(&HashSet::new()).is_ok(), "{a:?}");
        assert_eq!(a.frame, "none");
        seen.insert(a);
    }
    assert!(seen.len() > 450, "defaults should vary: {}", seen.len());
    // Every skin tone is used.
    let tones: HashSet<String> = (1..200).map(|i| Avatar::default_for(i).face).collect();
    assert_eq!(tones.len(), 6);
    for _ in 0..50 {
        assert!(Avatar::random().validate(&HashSet::new()).is_ok());
    }
}

#[test]
fn resolve_uses_the_default_for_missing_or_unknown_parts() {
    assert_eq!(Avatar::resolve(7, None), Avatar::default_for(7));
    assert_eq!(
        Avatar::resolve(7, Some(&json!("crown"))),
        Avatar::default_for(7)
    );
    let stored = base().to_json();
    assert_eq!(Avatar::resolve(7, Some(&stored)), base());
    let mut partial = stored.clone();
    partial["hair"] = json!("mohawk");
    partial.as_object_mut().unwrap().remove("eyes");
    let r = Avatar::resolve(7, Some(&partial));
    assert_eq!(r.hair, Avatar::default_for(7).hair);
    assert_eq!(r.eyes, Avatar::default_for(7).eyes);
    assert_eq!(r.face, "tone_1");
}

#[test]
fn validation_rejects_unknown_and_locked_parts() {
    let none = HashSet::new();
    assert!(base().validate(&none).is_ok());
    for (field, bad) in [
        ("face", "crown"),
        ("face", "Tone_1"),
        ("face", ""),
        ("hair", "mohawk"),
        ("hair_color", "gold"),
        ("eyes", "smile"),
        ("mouth", " smile"),
        ("accessory", "Crown"),
        ("background", "planet_mars"),
        ("frame", "silver"),
    ] {
        let mut v = base().to_json();
        v[field] = json!(bad);
        assert_eq!(code(av(v).validate(&none)), PART_UNKNOWN, "{field}={bad}");
    }
    // Unknown is reported before locked.
    let mut v = base().to_json();
    v["accessory"] = json!("crown");
    v["face"] = json!("nope");
    assert_eq!(code(av(v).validate(&none)), PART_UNKNOWN);
    for (field, part) in [
        ("accessory", "crown"),
        ("accessory", "star_clip"),
        ("accessory", "headphones"),
        ("background", "planet_numbers"),
        ("frame", "gold"),
    ] {
        let mut v = base().to_json();
        v[field] = json!(part);
        assert_eq!(code(av(v).validate(&none)), PART_LOCKED, "{part}");
    }
}

#[test]
fn unlock_rules_follow_the_badges() {
    let worlds2 = earned(&["world_complete_1", "world_complete_2"]);
    assert!(!is_unlocked(Unlock::WorldsCompleted(3), &worlds2));
    let mut worlds3 = worlds2.clone();
    worlds3.insert("world_complete_5".into());
    // Mastery badges don't count as completed worlds.
    let mut mastery = worlds2.clone();
    mastery.insert("mastery_world_1".into());
    assert!(!unlocked_parts(&mastery).contains(&"crown"));
    assert_eq!(
        unlocked_parts(&worlds3),
        [
            "crown",
            "planet_numbers",
            "planet_addition_subtraction",
            "planet_percent_ratio"
        ]
    );
    // 7-day streak, level 10.
    assert_eq!(unlocked_parts(&earned(&["streak_3"])), Vec::<&str>::new());
    assert_eq!(
        unlocked_parts(&earned(&["streak_3", "streak_7"])),
        ["star_clip"]
    );
    assert_eq!(unlocked_parts(&earned(&["level_5", "level_10"])), ["gold"]);
    // 10 badges of any kind.
    let nine: Vec<String> = (0..9).map(|i| format!("x{i}")).collect();
    let mut set: HashSet<String> = nine.into_iter().collect();
    assert!(!unlocked_parts(&set).contains(&"headphones"));
    set.insert("first_session".into());
    assert_eq!(unlocked_parts(&set), ["headphones"]);
    // With everything the parts validate.
    let mut a = base();
    a.accessory = "crown".into();
    a.background = "planet_percent_ratio".into();
    assert!(a.validate(&worlds3).is_ok());
    a.frame = "gold".into();
    assert_eq!(code(a.validate(&worlds3)), PART_LOCKED);
}

#[test]
fn parts_out_shape() {
    let mut facts = badges::Facts {
        current_streak: 4,
        level: 12,
        ..Default::default()
    };
    facts.world_complete = vec![0; WORLDS.len()];
    facts.world_complete[1] = 2;
    let e = earned(&["world_complete_1", "level_10"]);
    let out = parts_out(base(), &e, &facts);
    let v = serde_json::to_value(&out).unwrap();
    assert_eq!(v["avatar"], base().to_json());
    let cats: Vec<&str> = v["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["key"].as_str().unwrap())
        .collect();
    assert_eq!(cats, CATEGORIES);
    let part = |cat: &str, id: &str| {
        v["categories"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == cat)
            .unwrap()["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(
        part("face", "tone_3"),
        json!({"id": "tone_3", "unlocked": true, "condition": null, "progress": null})
    );
    assert_eq!(
        part("accessory", "crown"),
        json!({"id": "crown", "unlocked": false,
               "condition": {"kind": "worlds_completed", "target": 3},
               "progress": {"current": 1, "target": 3}})
    );
    assert_eq!(
        part("accessory", "star_clip"),
        json!({"id": "star_clip", "unlocked": false,
               "condition": {"kind": "streak", "target": 7},
               "progress": {"current": 4, "target": 7}})
    );
    assert_eq!(
        part("accessory", "headphones"),
        json!({"id": "headphones", "unlocked": false,
               "condition": {"kind": "badges", "target": 10},
               "progress": {"current": 2, "target": 10}})
    );
    assert_eq!(
        part("background", "planet_numbers"),
        json!({"id": "planet_numbers", "unlocked": true,
               "condition": {"kind": "world_completed", "world_key": "numbers"},
               "progress": null})
    );
    let n2 = WORLDS[1].skills.len() as i64;
    assert_eq!(
        part("background", "planet_addition_subtraction"),
        json!({"id": "planet_addition_subtraction", "unlocked": false,
               "condition": {"kind": "world_completed", "world_key": "addition_subtraction"},
               "progress": {"current": 2, "target": n2}})
    );
    assert_eq!(
        part("frame", "gold"),
        json!({"id": "gold", "unlocked": true, "condition": {"kind": "level", "target": 10},
               "progress": null})
    );
}

#[test]
fn patch_body_shape() {
    assert!(serde_json::from_value::<Avatar>(base().to_json()).is_ok());
    let mut extra = base().to_json();
    extra["hat"] = json!("x");
    assert!(serde_json::from_value::<Avatar>(extra).is_err());
    let mut missing = base().to_json();
    missing.as_object_mut().unwrap().remove("frame");
    assert!(serde_json::from_value::<Avatar>(missing).is_err());
    let mut wrong = base().to_json();
    wrong["eyes"] = json!(1);
    assert!(serde_json::from_value::<Avatar>(wrong).is_err());
}

/// The migration's silent backfill knows every world in curriculum order (`world_complete_<n>`).
#[test]
fn migration_backfill_lists_every_world() {
    let m = include_str!("../../migrations/0018_avatars.sql");
    // Worlds added later (17, cycle 46) need no backfill: nobody had finished them.
    for (i, w) in WORLDS.iter().enumerate().take(16) {
        assert!(
            m.contains(&format!("({}, '{}')", i + 1, w.key)),
            "{}",
            w.key
        );
    }
    assert!(m.contains("PRIMARY KEY (user_id, part_id)"));
    assert!(m.contains("ON DELETE CASCADE"));
    assert!(RECORD_SQL.contains("ON CONFLICT (user_id, part_id) DO NOTHING"));
}
