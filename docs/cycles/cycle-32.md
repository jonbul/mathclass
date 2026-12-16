# Cycle 32 — "Next topic" button after a session (suggestion #14)

Branch `cycle-32-next-topic`. Player suggestion #14 (sahiva, eu): "When finishing a topic, besides
going back to the map and reviewing, I'd add an option to go to the next topic."

## Behaviour
- On the practice **results** screen (PracticeView, phase `results`), add a primary button
  **"Next: <skill name>"** that starts the next skill directly, when that skill is unlocked
  *after* this session (use the curriculum refreshed after the finish, so a session that just
  earned the 2nd star unlocks and shows it right away).
- "Next" = the next skill in curriculum order (`nextSkillAfter`): the next skill of the same
  world, or the first skill of the next world when this was the world's last skill (also when
  the next world was opened by a skip exam). Extra skills follow their world's order as today.
- If the next skill is still locked: no button; keep the existing "needs 2 stars" hint.
- If this is the very last skill of the last world: no button.
- The next skill's lesson rule stays: if its lesson was never seen, the lesson opens first (the
  same flow as tapping the skill on the map).
- Button order: **Next topic** (primary, green) · Practise again · Back to map. On narrow screens
  (≤380px) they stack, Next first; all reachable, no clipping, 5 languages (Catalan ’).
- Show it only for normal practice sessions (not mistakes / daily / exam / duel).
- Keyboard: focus order follows the visual order; the results heading keeps initial focus.

## Tests
- vitest: next same-world skill, next-world first skill, locked → hidden, last skill → hidden,
  just-unlocked by this session → shown, lesson-first navigation, 5 locales.
- e2e @full: finish a session with ≥2 stars, tap "Next", land on the next skill (lesson or
  practice), at 360px and 1280px.
