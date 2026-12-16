# Cycle 34 — World overview with planets (suggestion #15)

Branch `cycle-34-planet-overview`. Player suggestion #15: "The maps scroll has become too long; show one
planet per world and open its map on tap. An option to choose between both views."

## Behaviour
- Learn page gets two views: **Overview** (new, the default for everyone — owner decision; shown as a space map with planets
  along a flight path, not cards) and **Full map** (today's long map).
- `learn_view` null = planets; only an explicit `"map"` shows the long map. The current planet (glow,
  rocket, "Continue") is the furthest reached world that is neither completed nor skipped by exam.
- `/learn/world/<key>` keeps the world header and skip-exam card in view when the next skill shows on
  the first screen; otherwise it scrolls to the skill and a floating "Skip this world with an exam"
  chip keeps the exam reachable. Focus always lands on the next skill (deep links and the post-exam
  redirect too); "All worlds" returns focus to that world's planet. From 900px the world map is
  capped at the long map's column width (512px) so the same scenery rules hold.
- A view switch (segmented control "Planets | Map") at the top of Learn, remembered per user
  (server-side preference so it follows the account; additive column, PATCH /me like other prefs).
- **Overview**: a space map with 16 planets along a winding flight path (one per world, in order). Each planet is a themed SVG
  drawn from the world's map theme/colours (not a photo), with world number + name, stars
  earned / max, a progress ring, and state: locked (dimmed, lock, "Reach world N−1" / exam
  hint), current (glow + "Continue"), completed (medal), skipped by exam (badge as on the map).
  New-content "New" badges and the Assigned strip (classroom) stay above the grid.
- Tapping a planet opens **that world's map** alone (route `/learn/world/<key>`), scrolled to the
  next playable skill, with a back button to the overview; swipe/arrow to previous/next world.
  Locked planets open the world map in its locked state (lessons preview as today) — never a dead tap.
- The full map view stays exactly as today (no regressions: scenery rules, content-update
  "Take me there", next-topic links, deep links).
- Keyboard: planets are a list of links; arrows not required. Screen readers: "World 5, Percentages
  and ratios, 12 of 18 stars, current world".
- Layout: 2 columns at 320–430, 3–4 at tablet, 4–6 at desktop; no clipping/sideways scroll;
  light/dark; 5 languages (Catalan ’); reduced motion respected (no orbit animation then).

## Tests
- Backend: preference field (default null = auto), PATCH validation, tests.
- vitest: default view rules, switch persistence, planet states (locked/current/completed/
  skipped/new), world route with back + prev/next, a11y labels.
- e2e @full: overview → planet → world map → play first skill → back; switch to Map persists after
  reload; 320/390/1280; axe 0 serious/critical. Content-update "Take me there" still works from
  both views.
