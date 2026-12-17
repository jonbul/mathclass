//! Pure game rules: stars, XP, levels, streaks and unlock rules.

use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};

/// XP awarded per correct answer.
pub const XP_PER_CORRECT: i64 = 10;
/// Bonus XP for a perfect (3-star) session.
pub const XP_PERFECT_BONUS: i64 = 20;
/// XP per correct answer when replaying a skill that already had 3 stars (no bonus).
pub const XP_PER_CORRECT_MASTERED: i64 = 2;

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

/// XP: 10 per correct + 20 bonus for 3 stars. Replaying a skill that already had 3 stars
/// before the session (`already_mastered`) gives only 2 per correct and no bonus.
pub fn xp_for(correct: i64, stars: i16, already_mastered: bool) -> i64 {
    let correct = correct.max(0);
    if already_mastered {
        correct * XP_PER_CORRECT_MASTERED
    } else {
        correct * XP_PER_CORRECT + if stars >= 3 { XP_PERFECT_BONUS } else { 0 }
    }
}

/// Result of finishing a practice session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinishOutcome {
    pub stars: i16,
    pub score: i32,
    pub xp: i64,
    /// False for empty sessions (0 answered): they don't count for stats, streak or progress.
    pub counts: bool,
}

/// Stars / score / XP for a session with `answered` answered and `correct` correct questions out
/// of `total`, on a skill that had `prior_stars` stars before this session.
pub fn finish_outcome(answered: i64, correct: i64, total: i64, prior_stars: i16) -> FinishOutcome {
    if answered <= 0 {
        return FinishOutcome {
            stars: 0,
            score: 0,
            xp: 0,
            counts: false,
        };
    }
    let stars = stars_for(correct, total);
    FinishOutcome {
        stars,
        score: score_percent(correct, total),
        xp: xp_for(correct, stars, prior_stars >= 3),
        counts: true,
    }
}

/// New stored streak after finishing a session on `today`.
pub fn next_streak(last_active: Option<NaiveDate>, stored: i32, today: NaiveDate) -> i32 {
    match last_active {
        Some(d) if d == today => stored.max(1),
        Some(d) if today.pred_opt() == Some(d) => stored.max(0) + 1,
        _ => 1,
    }
}

/// Streak and `last_active_date` to store after finishing a session on `today`.
/// Sessions that don't count (empty) leave both unchanged; the returned streak is then the
/// effective (current) one.
pub fn streak_after_finish(
    counts: bool,
    last_active: Option<NaiveDate>,
    stored: i32,
    today: NaiveDate,
) -> (i32, i32, Option<NaiveDate>) {
    if counts {
        let s = next_streak(last_active, stored, today);
        (s, s, Some(today))
    } else {
        (
            effective_streak(last_active, stored, today),
            stored,
            last_active,
        )
    }
}

/// Streak as seen *now*: a streak is broken if the last finished session was before yesterday.
pub fn effective_streak(last_active: Option<NaiveDate>, stored: i32, today: NaiveDate) -> i32 {
    match last_active {
        Some(d) if d == today || today.pred_opt() == Some(d) => stored,
        _ => 0,
    }
}

/// Most streak shields a player can hold (cycle 36).
pub const MAX_SHIELDS: i32 = 2;

/// Days missed between the last active day and `today` (0 when active today or yesterday, or
/// when the last day is in the future / unknown).
fn missed_days(last_active: NaiveDate, today: NaiveDate) -> i64 {
    ((today - last_active).num_days() - 1).max(0)
}

/// Streak after a counting finish with `shields` held (cycle 36).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldedStreak {
    /// The streak shown after the finish.
    pub streak: i32,
    /// Stored streak and last active day to write.
    pub stored: i32,
    pub last_active: Option<NaiveDate>,
    /// Shields held after the finish and spent by it.
    pub shields: i32,
    pub spent: i32,
    /// The streak (days) the shields saved, when some were spent.
    pub saved: Option<i32>,
}

/// Like [`streak_after_finish`], but missed days are bridged by shields: `k` missed days and at
/// least `k` shields (and a live stored streak) spend `k` shields and the streak goes on; with
/// fewer shields the streak breaks as before and nothing is spent. Players with 0 shields get
/// exactly [`streak_after_finish`].
pub fn shielded_streak_after_finish(
    counts: bool,
    last_active: Option<NaiveDate>,
    stored: i32,
    shields: i32,
    today: NaiveDate,
) -> ShieldedStreak {
    let shields = shields.clamp(0, MAX_SHIELDS);
    let (streak, stored_out, last_out) = streak_after_finish(counts, last_active, stored, today);
    let plain = ShieldedStreak {
        streak,
        stored: stored_out,
        last_active: last_out,
        shields,
        spent: 0,
        saved: None,
    };
    let Some(d) = last_active else { return plain };
    if d >= today {
        return plain;
    }
    let missed = missed_days(d, today);
    if missed == 0 || stored < 1 || missed > shields as i64 {
        return plain;
    }
    if !counts {
        // Not played (empty session): nothing is spent, the streak is still alive.
        return ShieldedStreak {
            streak: stored,
            ..plain
        };
    }
    let spent = missed as i32;
    ShieldedStreak {
        streak: stored + 1,
        stored: stored + 1,
        last_active: Some(today),
        shields: shields - spent,
        spent,
        saved: Some(stored),
    }
}

/// The streak as seen *now* with `shields` held: alive while the missed days since the last
/// active day can still be bridged by the shields (cycle 36). 0 shields = [`effective_streak`].
pub fn shielded_effective_streak(
    last_active: Option<NaiveDate>,
    stored: i32,
    shields: i32,
    today: NaiveDate,
) -> i32 {
    match last_active {
        Some(d) if d < today && stored >= 1 && missed_days(d, today) <= shields.max(0) as i64 => {
            stored
        }
        _ => effective_streak(last_active, stored, today),
    }
}

/// Cycle 41: the streak after a session credited on `day` (an offline session synced later;
/// `day` ≤ `today`). `day` after the last active day → exactly [`shielded_streak_after_finish`]
/// on `day` (shields bridge missed days before it); `day` equal to it → no change; `day` before
/// it (played online since) → the stored streak is left unchanged. The shown `streak` is the one
/// seen on `today` ([`shielded_effective_streak`]). `day == today` is the online finish.
pub fn streak_after_credit(
    counts: bool,
    last_active: Option<NaiveDate>,
    stored: i32,
    shields: i32,
    day: NaiveDate,
    today: NaiveDate,
) -> ShieldedStreak {
    let mut s = if last_active.is_some_and(|l| day < l) {
        shielded_streak_after_finish(false, last_active, stored, shields, today)
    } else {
        shielded_streak_after_finish(counts, last_active, stored, shields, day)
    };
    s.streak = shielded_effective_streak(s.last_active, s.stored, s.shields, today);
    s
}

/// Minimal view of curriculum structure needed for unlock rules.
#[derive(Debug, Clone, Default)]
pub struct WorldSkills {
    /// Skill ids ordered by skill order.
    pub skill_ids: Vec<i32>,
    /// The user passed this world's skip exam (cycle 31: the world is *skipped*): every skill of
    /// it is unlocked and the next world opens as if all of its skills had >= 2 stars.
    pub exam_unlocked: bool,
    /// Extra skills (cycle 26 `curriculum::EXTRA_SKILLS`, cycle 37 `INSERTED_SKILLS`) of this
    /// world: they unlock in the chain like the others but gate neither the next skill nor the
    /// next world.
    pub extra_ids: HashSet<i32>,
}

/// Stars a skill needs before the next one unlocks (2 stars = >= 80%).
pub const UNLOCK_STARS: i16 = 2;

/// Compute the set of unlocked skill ids.
///
/// * first skill of world 1 is always unlocked;
/// * next skill in a world unlocks when the previous one is unlocked and has >= 2 stars; extra
///   skills (`extra_ids`) are skipped for that: they unlock after the skill before them, and the
///   skill after an extra skill unlocks from that same skill (cycle 37, an inserted skill);
/// * first skill of the next world unlocks when every skill of the previous world has >= 2 stars
///   (a world without skills passes the previous world's state on); extra skills
///   (`extra_ids`, appended to a released world in cycle 26) don't count for that, so adding
///   one never re-locks a world a player had opened;
/// * grandfathering: every skill in `practised` (progress row or finished session) stays
///   unlocked. It doesn't unlock anything after it unless it has >= 2 stars itself.
/// * a world skipped by its own exam (`exam_unlocked`) has every skill unlocked and counts as
///   completed: the next world opens as if every skill of it had >= 2 stars (cycle 31; the old
///   rule only unlocked the world itself, so old exam rows now open one world more). It gives no
///   stars: the world after that follows the normal rule.
///
/// `worlds` must be ordered by world order.
pub fn unlocked_skills(
    worlds: &[WorldSkills],
    stars: &HashMap<i32, i16>,
    practised: &HashSet<i32>,
) -> HashSet<i32> {
    let enough = |id: &i32| stars.get(id).copied().unwrap_or(0) >= UNLOCK_STARS;
    let mut unlocked = HashSet::new();
    let mut world_open = true;
    for world in worlds {
        let mut prev_open = world_open;
        for id in &world.skill_ids {
            let open = prev_open || world.exam_unlocked || practised.contains(id);
            if open {
                unlocked.insert(*id);
            }
            // Extra skills gate nothing (cycle 37: one may sit in the middle of a world): the
            // skill after one unlocks from the skill before it.
            if !world.extra_ids.contains(id) {
                prev_open = open && enough(id);
            }
        }
        if !world.skill_ids.is_empty() {
            world_open = world.exam_unlocked
                || world
                    .skill_ids
                    .iter()
                    .filter(|id| !world.extra_ids.contains(id))
                    .all(enough);
        }
    }
    unlocked
}

/// Best-time bookkeeping after a finished session: returns `(best_time_ms to store, new_record)`.
/// Only sessions with >= 1 star qualify; a record must be strictly faster than the previous best
/// (the first qualifying time is a record too).
pub fn best_time_after(prior: Option<i64>, duration_ms: i64, stars: i16) -> (Option<i64>, bool) {
    let duration_ms = duration_ms.max(0);
    if stars < 1 {
        return (prior, false);
    }
    match prior {
        Some(p) if p <= duration_ms => (Some(p), false),
        _ => (Some(duration_ms), true),
    }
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
        assert_eq!(xp_for(8, 2, false), 80);
        assert_eq!(xp_for(10, 3, false), 120);
        assert_eq!(xp_for(0, 0, false), 0);
        assert_eq!(score_percent(8, 10), 80);
    }

    #[test]
    fn xp_replay_of_mastered_skill_is_reduced() {
        assert_eq!(xp_for(10, 3, true), 20);
        assert_eq!(xp_for(7, 1, true), 14);
        // Through finish_outcome: prior 3 stars -> 2 per correct, no bonus.
        let o = finish_outcome(10, 10, 10, 3);
        assert_eq!((o.stars, o.xp, o.counts), (3, 20, true));
        // Not yet mastered (even 2 stars) -> full XP + bonus.
        assert_eq!(finish_outcome(10, 10, 10, 2).xp, 120);
        assert_eq!(finish_outcome(10, 10, 10, 0).xp, 120);
    }

    #[test]
    fn empty_session_counts_for_nothing() {
        let o = finish_outcome(0, 0, 10, 0);
        assert_eq!(
            o,
            FinishOutcome {
                stars: 0,
                score: 0,
                xp: 0,
                counts: false
            }
        );
        let o = finish_outcome(1, 0, 10, 0);
        assert!(o.counts);
        assert_eq!((o.stars, o.xp), (0, 0));
        let o = finish_outcome(6, 6, 10, 0);
        assert_eq!((o.stars, o.score, o.xp, o.counts), (1, 60, 60, true));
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
    fn empty_session_does_not_touch_streak() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let today = d("2026-12-05");
        // Counting session: streak advances, last active becomes today.
        assert_eq!(
            streak_after_finish(true, Some(d("2026-12-04")), 3, today),
            (4, 4, Some(today))
        );
        // Empty session: stored values unchanged; reported streak is the effective one.
        assert_eq!(
            streak_after_finish(false, Some(d("2026-12-04")), 3, today),
            (3, 3, Some(d("2026-12-04")))
        );
        assert_eq!(streak_after_finish(false, None, 0, today), (0, 0, None));
        assert_eq!(
            streak_after_finish(false, Some(d("2026-12-01")), 5, today),
            (0, 5, Some(d("2026-12-01")))
        );
    }

    fn worlds3() -> Vec<WorldSkills> {
        vec![
            WorldSkills {
                skill_ids: vec![1, 2, 3],
                ..Default::default()
            },
            WorldSkills {
                skill_ids: vec![4, 5],
                ..Default::default()
            },
            WorldSkills {
                skill_ids: vec![6],
                ..Default::default()
            },
        ]
    }

    #[test]
    fn unlock_needs_two_stars() {
        let worlds = worlds3();
        let none = HashSet::new();
        let mut stars = HashMap::new();
        assert_eq!(unlocked_skills(&worlds, &stars, &none), HashSet::from([1]));

        // 1 star is no longer enough.
        stars.insert(1, 1);
        assert_eq!(unlocked_skills(&worlds, &stars, &none), HashSet::from([1]));
        stars.insert(1, 2);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2])
        );
        stars.insert(2, 3);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2, 3])
        );
        // A later skill with stars doesn't help when the chain is broken.
        let mut s2 = HashMap::new();
        s2.insert(2, 3);
        assert_eq!(unlocked_skills(&worlds, &s2, &none), HashSet::from([1]));
    }

    #[test]
    fn unlock_world_boundary_needs_two_stars_everywhere() {
        let worlds = worlds3();
        let none = HashSet::new();
        let mut stars = HashMap::from([(1, 2), (2, 3), (3, 1)]);
        // Last skill of world 1 has only 1 star: world 2 stays locked.
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2, 3])
        );
        stars.insert(3, 2);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2, 3, 4])
        );
        stars.insert(4, 2);
        stars.insert(5, 1);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2, 3, 4, 5])
        );
        stars.insert(5, 3);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &none),
            HashSet::from([1, 2, 3, 4, 5, 6])
        );
        // Every skill of the previous world must have 2 stars, not only the last one.
        let s = HashMap::from([(1, 1), (2, 2), (3, 2)]);
        let practised = HashSet::from([1, 2, 3]);
        assert!(!unlocked_skills(&worlds, &s, &practised).contains(&4));
        // Empty worlds don't block.
        let w = vec![
            WorldSkills {
                skill_ids: vec![1],
                ..Default::default()
            },
            WorldSkills {
                skill_ids: vec![],
                ..Default::default()
            },
            WorldSkills {
                skill_ids: vec![2],
                ..Default::default()
            },
        ];
        assert_eq!(
            unlocked_skills(&w, &HashMap::from([(1, 2)]), &none),
            HashSet::from([1, 2])
        );
        assert_eq!(
            unlocked_skills(&w, &HashMap::from([(1, 1)]), &none),
            HashSet::from([1])
        );
    }

    /// Cycle 26: a skill appended at the end of a released world (an extra skill) unlocks in the
    /// chain but never re-locks the next world.
    #[test]
    fn extra_skills_do_not_gate_the_next_world() {
        let before = worlds3();
        let mut after = worlds3();
        // Skill 7 appended to world 1, skill 8 to world 2 (new ids, after every old one).
        after[0].skill_ids.push(7);
        after[0].extra_ids.insert(7);
        after[1].skill_ids.push(8);
        after[1].extra_ids.insert(8);
        let none = HashSet::new();
        // A player who had opened world 2 (and 3) keeps everything, and the extras of the
        // worlds they finished unlock right away.
        let stars = HashMap::from([(1, 2), (2, 2), (3, 2), (4, 2), (5, 2)]);
        let old = unlocked_skills(&before, &stars, &none);
        let new = unlocked_skills(&after, &stars, &none);
        assert!(old.is_subset(&new), "{old:?} ⊄ {new:?}");
        assert_eq!(new, HashSet::from([1, 2, 3, 4, 5, 6, 7, 8]));
        // Opened world 2 without playing it: still open.
        let stars = HashMap::from([(1, 2), (2, 2), (3, 2)]);
        let new = unlocked_skills(&after, &stars, &none);
        assert!(new.contains(&4) && new.contains(&7) && !new.contains(&5));
        // Extras unlock only after the previous skill of their world has 2 stars.
        let stars = HashMap::from([(1, 2), (2, 2), (3, 1)]);
        assert!(!unlocked_skills(&after, &stars, &none).contains(&7));
        // Stars on an extra skill don't matter for the next world either way.
        let stars = HashMap::from([(1, 2), (2, 2), (3, 2), (7, 0)]);
        assert!(unlocked_skills(&after, &stars, &HashSet::from([7])).contains(&4));
        // An exam-unlocked world opens its extra skill too.
        after[1].exam_unlocked = true;
        let u = unlocked_skills(&after, &HashMap::new(), &none);
        assert!(u.contains(&4) && u.contains(&5) && u.contains(&8));
        // The same holds for every combination of stars on the old skills.
        after[1].exam_unlocked = false;
        for mask in 0..(1u32 << 6) {
            let stars: HashMap<i32, i16> = (1..=6)
                .map(|id| (id, if mask & (1 << (id - 1)) != 0 { 2 } else { 1 }))
                .collect();
            let old = unlocked_skills(&before, &stars, &none);
            let new = unlocked_skills(&after, &stars, &none);
            assert!(old.is_subset(&new), "mask {mask}: {old:?} ⊄ {new:?}");
            let new_old_only: HashSet<i32> = new.into_iter().filter(|id| *id <= 6).collect();
            assert_eq!(old, new_old_only, "mask {mask}");
        }
    }

    /// Cycle 37: an extra skill inserted in the middle of a world unlocks after the skill
    /// before it and gates nothing: the skill after it unlocks from that same skill, so no
    /// player loses a skill or a world, and new players are not forced through it.
    #[test]
    fn inserted_extra_skill_gates_nothing() {
        let before = worlds3();
        let mut after = worlds3();
        // Skill 9 inserted between skills 2 and 3 of world 1 (a new id, seeded last).
        after[0].skill_ids.insert(2, 9);
        after[0].extra_ids.insert(9);
        let none = HashSet::new();
        // 2 stars on skill 2: both the inserted skill and skill 3 open.
        let stars = HashMap::from([(1, 2), (2, 2)]);
        let u = unlocked_skills(&after, &stars, &none);
        assert_eq!(u, HashSet::from([1, 2, 3, 9]));
        // 1 star on skill 2: neither opens.
        let stars = HashMap::from([(1, 2), (2, 1)]);
        assert_eq!(
            unlocked_skills(&after, &stars, &none),
            HashSet::from([1, 2])
        );
        // Stars on the inserted skill change nothing for skill 3.
        for s9 in [0, 1, 3] {
            let stars = HashMap::from([(1, 2), (2, 2), (9, s9)]);
            assert!(unlocked_skills(&after, &stars, &HashSet::from([9])).contains(&3));
        }
        // ... and a practised (grandfathered) inserted skill does not open skill 3 by itself.
        let stars = HashMap::from([(1, 2), (2, 1), (9, 3)]);
        let u = unlocked_skills(&after, &stars, &HashSet::from([9]));
        assert!(u.contains(&9) && !u.contains(&3));
        // World 2 opens without the inserted skill.
        let stars = HashMap::from([(1, 2), (2, 2), (3, 2)]);
        assert!(unlocked_skills(&after, &stars, &none).contains(&4));
        // Exhaustive: for every combination of stars and practised old skills, the old skills
        // unlock exactly as before, and the inserted one exactly when skill 2 is open with 2 ★.
        for mask in 0..(1u32 << 6) {
            for pmask in [0u32, 0b100, 0b1000, 0b111111] {
                let stars: HashMap<i32, i16> = (1..=6)
                    .map(|id| (id, if mask & (1 << (id - 1)) != 0 { 2 } else { 1 }))
                    .collect();
                let practised: HashSet<i32> =
                    (1..=6).filter(|id| pmask & (1 << (id - 1)) != 0).collect();
                let old = unlocked_skills(&before, &stars, &practised);
                let new = unlocked_skills(&after, &stars, &practised);
                let new_old_only: HashSet<i32> = new.iter().copied().filter(|i| *i <= 6).collect();
                assert_eq!(old, new_old_only, "mask {mask} p {pmask}");
                let opens = old.contains(&2) && stars[&2] >= UNLOCK_STARS;
                assert_eq!(new.contains(&9), opens, "mask {mask} p {pmask}");
            }
        }
    }

    #[test]
    fn unlock_grandfathers_practised_skills() {
        let worlds = worlds3();
        // Old 1-star rule had unlocked 1..=4; the user played 1, 2, 3 (1 star each) and 4.
        let stars = HashMap::from([(1, 1), (2, 1), (3, 1), (4, 0)]);
        let practised = HashSet::from([1, 2, 3, 4]);
        assert_eq!(
            unlocked_skills(&worlds, &stars, &practised),
            HashSet::from([1, 2, 3, 4])
        );
        // Grandfathered skills don't unlock what comes after them (5 needs 2 stars on 4).
        assert!(!unlocked_skills(&worlds, &stars, &practised).contains(&5));
        // ...but 2 stars on a grandfathered skill does continue the chain.
        let mut s = stars.clone();
        s.insert(4, 2);
        assert!(unlocked_skills(&worlds, &s, &practised).contains(&5));
        // A finished session without stars (no progress) also counts as practised.
        let p = HashSet::from([2]);
        assert_eq!(
            unlocked_skills(&worlds, &HashMap::new(), &p),
            HashSet::from([1, 2])
        );
        // Practised skill in a later world stays open even though world 1 isn't complete.
        let p = HashSet::from([6]);
        assert_eq!(
            unlocked_skills(&worlds, &HashMap::new(), &p),
            HashSet::from([1, 6])
        );
    }

    fn with_exam(mut w: Vec<WorldSkills>, passed: &[usize]) -> Vec<WorldSkills> {
        for i in passed {
            w[*i].exam_unlocked = true;
        }
        w
    }

    /// Cycle 31: a world's exam skips its own world: all its skills open (0 stars) and the next
    /// world opens as if it had been completed.
    #[test]
    fn exam_skips_its_own_world() {
        let none = HashSet::new();
        // Passed world 2's exam with nothing played: world 2 opens and world 3 opens too.
        let w = with_exam(worlds3(), &[1]);
        assert_eq!(
            unlocked_skills(&w, &HashMap::new(), &none),
            HashSet::from([1, 4, 5, 6])
        );
        // Passed world 1's exam as a new user: world 2's first skill opens (not the rest).
        let w = with_exam(worlds3(), &[0]);
        assert_eq!(
            unlocked_skills(&w, &HashMap::new(), &none),
            HashSet::from([1, 2, 3, 4])
        );
        // World 3's exam alone opens only world 3 (world 2 stays shut).
        let w = with_exam(worlds3(), &[2]);
        assert_eq!(
            unlocked_skills(&w, &HashMap::new(), &none),
            HashSet::from([1, 6])
        );
        // Skipping never chains by itself: world 1 skipped, world 2 not -> world 3 stays shut
        // until world 2 has 2 stars on every skill (or its own exam).
        let w = with_exam(worlds3(), &[0]);
        let stars = HashMap::from([(4, 2)]);
        assert!(!unlocked_skills(&w, &stars, &none).contains(&6));
        let stars = HashMap::from([(4, 2), (5, 2)]);
        assert!(unlocked_skills(&w, &stars, &none).contains(&6));
        // Every world skipped: everything open, stars irrelevant.
        let w = with_exam(worlds3(), &[0, 1, 2]);
        assert_eq!(
            unlocked_skills(&w, &HashMap::new(), &none),
            HashSet::from([1, 2, 3, 4, 5, 6])
        );
        // A skipped world without skills passes the state on; an extra skill of a skipped world
        // opens too.
        let mut w = with_exam(worlds3(), &[1]);
        w[1].skill_ids.push(9);
        w[1].extra_ids.insert(9);
        let u = unlocked_skills(&w, &HashMap::new(), &none);
        assert!(u.contains(&9) && u.contains(&6));
        // Without any exam nothing changes (regression guard for the stars rule).
        assert_eq!(
            unlocked_skills(&worlds3(), &HashMap::new(), &none),
            HashSet::from([1])
        );
    }

    /// Cycle 41: an offline day counts for the streak like an online one.
    #[test]
    fn credited_days_count_for_the_streak() {
        let d = |n: u32| NaiveDate::from_ymd_opt(2026, 12, n).unwrap();
        let today = d(17);
        // Same day as online: identical to the online rule.
        for (last, stored, shields) in [(None, 0, 0), (Some(d(16)), 3, 0), (Some(d(14)), 3, 2)] {
            assert_eq!(
                streak_after_credit(true, last, stored, shields, today, today),
                shielded_streak_after_finish(true, last, stored, shields, today)
            );
        }
        // Last active 2 days ago (streak 3), offline yesterday, synced today: 4, alive today.
        let s = streak_after_credit(true, Some(d(15)), 3, 0, d(16), today);
        assert_eq!((s.streak, s.stored, s.last_active), (4, 4, Some(d(16))));
        // Without the offline day the streak would be broken today.
        assert_eq!(effective_streak(Some(d(15)), 3, today), 0);
        // A gap before the offline day is bridged by a shield.
        let s = streak_after_credit(true, Some(d(13)), 5, 1, d(15), today);
        assert_eq!(
            (s.stored, s.shields, s.spent, s.last_active),
            (6, 0, 1, Some(d(15)))
        );
        // Credited 3 days ago and nothing since: stored, but broken as seen today.
        let s = streak_after_credit(true, Some(d(13)), 2, 0, d(14), today);
        assert_eq!((s.stored, s.streak, s.last_active), (3, 0, Some(d(14))));
        // Same day as the last active day: unchanged.
        let s = streak_after_credit(true, Some(d(16)), 4, 0, d(16), today);
        assert_eq!((s.stored, s.streak, s.last_active), (4, 4, Some(d(16))));
        // Before the last active day (played online since): unchanged, nothing spent.
        let s = streak_after_credit(true, Some(d(17)), 1, 2, d(15), today);
        assert_eq!(
            (s.stored, s.streak, s.last_active, s.shields, s.spent),
            (1, 1, Some(d(17)), 2, 0)
        );
        // Empty sessions never count.
        let s = streak_after_credit(false, Some(d(15)), 3, 0, d(16), today);
        assert_eq!((s.stored, s.last_active, s.streak), (3, Some(d(15)), 0));
    }

    #[test]
    fn best_times() {
        // First qualifying time is a record.
        assert_eq!(best_time_after(None, 90_000, 1), (Some(90_000), true));
        // 0 stars never count.
        assert_eq!(best_time_after(None, 10_000, 0), (None, false));
        assert_eq!(
            best_time_after(Some(50_000), 10_000, 0),
            (Some(50_000), false)
        );
        // Faster with >= 1 star: record.
        assert_eq!(
            best_time_after(Some(50_000), 40_000, 2),
            (Some(40_000), true)
        );
        // Tie and slower: no record, best kept.
        assert_eq!(
            best_time_after(Some(50_000), 50_000, 3),
            (Some(50_000), false)
        );
        assert_eq!(
            best_time_after(Some(50_000), 60_000, 3),
            (Some(50_000), false)
        );
        // Negative durations (clock skew) clamp to 0.
        assert_eq!(best_time_after(None, -5, 1), (Some(0), true));
    }
}
