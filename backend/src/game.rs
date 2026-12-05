//! Pure game rules: stars, XP, levels, streaks and unlock rules.

use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};

/// XP awarded per correct answer.
pub const XP_PER_CORRECT: i64 = 10;
/// Bonus XP for a perfect (3-star) session.
pub const XP_PERFECT_BONUS: i64 = 20;

/// `level = floor(sqrt(xp / 100)) + 1` (exact integer arithmetic).
pub fn level_for_xp(xp: i64) -> i64 {
    let n = (xp.max(0) / 100) as u64;
    // floor(sqrt(floor(xp/100))) == floor(sqrt(xp/100)) for integers.
    let mut r = (n as f64).sqrt() as u64;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r as i64 + 1
}

/// Stars: >=60% -> 1, >=80% -> 2, 100% -> 3.
pub fn stars_for(correct: i64, total: i64) -> i16 {
    if total <= 0 {
        return 0;
    }
    let correct = correct.clamp(0, total);
    if correct == total {
        3
    } else if correct * 100 >= total * 80 {
        2
    } else if correct * 100 >= total * 60 {
        1
    } else {
        0
    }
}

/// Score as an integer percentage 0..=100.
pub fn score_percent(correct: i64, total: i64) -> i32 {
    if total <= 0 {
        return 0;
    }
    ((correct.clamp(0, total) * 100) / total) as i32
}

/// XP: 10 per correct + 20 bonus for 3 stars.
pub fn xp_for(correct: i64, stars: i16) -> i64 {
    correct.max(0) * XP_PER_CORRECT + if stars >= 3 { XP_PERFECT_BONUS } else { 0 }
}

/// New stored streak after finishing a session on `today`.
pub fn next_streak(last_active: Option<NaiveDate>, stored: i32, today: NaiveDate) -> i32 {
    match last_active {
        Some(d) if d == today => stored.max(1),
        Some(d) if today.pred_opt() == Some(d) => stored.max(0) + 1,
        _ => 1,
    }
}

/// Streak as seen *now*: a streak is broken if the last finished session was before yesterday.
pub fn effective_streak(last_active: Option<NaiveDate>, stored: i32, today: NaiveDate) -> i32 {
    match last_active {
        Some(d) if d == today || today.pred_opt() == Some(d) => stored,
        _ => 0,
    }
}

/// Minimal view of curriculum structure needed for unlock rules.
#[derive(Debug, Clone)]
pub struct WorldSkills {
    /// Skill ids ordered by skill order.
    pub skill_ids: Vec<i32>,
}

/// Compute the set of unlocked skill ids.
///
/// * first skill of world 1 is always unlocked;
/// * next skill in a world unlocks when the previous one has >= 1 star;
/// * first skill of the next world unlocks when every skill of the previous world has >= 1 star.
///
/// `worlds` must be ordered by world order.
pub fn unlocked_skills(worlds: &[WorldSkills], stars: &HashMap<i32, i16>) -> HashSet<i32> {
    let has_star = |id: &i32| stars.get(id).copied().unwrap_or(0) >= 1;
    let mut unlocked = HashSet::new();
    let mut world_open = true;
    for world in worlds {
        if !world_open {
            break;
        }
        let mut prev_starred = true;
        for id in &world.skill_ids {
            if !prev_starred {
                break;
            }
            unlocked.insert(*id);
            prev_starred = has_star(id);
        }
        // Next world opens only if every skill here has a star (empty worlds don't block).
        world_open = world.skill_ids.iter().all(has_star);
    }
    unlocked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(99), 1);
        assert_eq!(level_for_xp(100), 2);
        assert_eq!(level_for_xp(399), 2);
        assert_eq!(level_for_xp(400), 3);
        assert_eq!(level_for_xp(899), 3);
        assert_eq!(level_for_xp(900), 4);
        assert_eq!(level_for_xp(10_000), 11);
        assert_eq!(level_for_xp(-5), 1);
    }

    #[test]
    fn stars() {
        assert_eq!(stars_for(0, 10), 0);
        assert_eq!(stars_for(5, 10), 0);
        assert_eq!(stars_for(6, 10), 1);
        assert_eq!(stars_for(7, 10), 1);
        assert_eq!(stars_for(8, 10), 2);
        assert_eq!(stars_for(9, 10), 2);
        assert_eq!(stars_for(10, 10), 3);
        assert_eq!(stars_for(3, 5), 1);
        assert_eq!(stars_for(0, 0), 0);
    }

    #[test]
    fn xp() {
        assert_eq!(xp_for(8, 2), 80);
        assert_eq!(xp_for(10, 3), 120);
        assert_eq!(xp_for(0, 0), 0);
        assert_eq!(score_percent(8, 10), 80);
    }

    #[test]
    fn streaks() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let today = d("2026-12-05");
        assert_eq!(next_streak(None, 0, today), 1);
        assert_eq!(next_streak(Some(d("2026-12-05")), 3, today), 3);
        assert_eq!(next_streak(Some(d("2026-12-04")), 3, today), 4);
        assert_eq!(next_streak(Some(d("2026-12-03")), 3, today), 1);
        assert_eq!(effective_streak(Some(d("2026-12-04")), 3, today), 3);
        assert_eq!(effective_streak(Some(d("2026-12-03")), 3, today), 0);
        assert_eq!(effective_streak(None, 0, today), 0);
    }

    #[test]
    fn unlock_rules() {
        let worlds = vec![
            WorldSkills {
                skill_ids: vec![1, 2, 3],
            },
            WorldSkills {
                skill_ids: vec![4, 5],
            },
            WorldSkills { skill_ids: vec![6] },
        ];
        let mut stars = HashMap::new();
        let u = unlocked_skills(&worlds, &stars);
        assert_eq!(u, HashSet::from([1]));

        stars.insert(1, 1);
        assert_eq!(unlocked_skills(&worlds, &stars), HashSet::from([1, 2]));

        stars.insert(2, 3);
        stars.insert(3, 0);
        assert_eq!(unlocked_skills(&worlds, &stars), HashSet::from([1, 2, 3]));

        stars.insert(3, 2);
        assert_eq!(
            unlocked_skills(&worlds, &stars),
            HashSet::from([1, 2, 3, 4])
        );

        stars.insert(4, 1);
        stars.insert(5, 1);
        assert_eq!(
            unlocked_skills(&worlds, &stars),
            HashSet::from([1, 2, 3, 4, 5, 6])
        );

        // A star on a later skill without the earlier one doesn't unlock more of world 1.
        let mut s2 = HashMap::new();
        s2.insert(2, 3);
        assert_eq!(unlocked_skills(&worlds, &s2), HashSet::from([1]));
    }
}
