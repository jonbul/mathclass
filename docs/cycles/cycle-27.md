# Cycle 27 — World 13: Coordinate geometry & vectors

Branch `cycle-27-world-13`. All text in en, es, eu, ca, gl (Catalan ’). Same quality bar and
process as World 12 (docs/cycles/cycle-24.md): generators with 3 tiers, interactive variants where
natural, independent re-solve in testmath.rs, hand-written lessons, diagnoses with truth checks,
exams automatic, unlocked after world 12 with the usual rule (append; never renumber). Backend
writes contract changes into docs/API.md FIRST. Prompts localized (decimals per locale, cycle 26).

## Skills (key `coordinates`), 5
- `distance_midpoint`: distance between two points (exact integer via Pythagorean triples on low
  tiers; √ form or 1-decimal with tolerance on top tier), midpoint as `(x, y)` (input `point`).
- `line_equations`: slope from two points, equation y = mx + b through two points / point + slope,
  parallel and perpendicular slopes; answers as numbers/fractions or choices of equations.
- `circles_plane`: centre and radius from (x − a)² + (y − b)² = r², whether a point is inside/on/
  outside, equation from centre and radius (choices).
- `vectors_basic`: add/subtract vectors, scalar multiples, as `(x, y)`; vector from A to B.
- `vector_length_dot`: magnitude (exact / tolerance), dot product, perpendicular test (dot = 0).
- Figures: reuse the graph figure (points, lines, a circle shape if needed — add `circles` to graph
  if missing; arrows for vectors — add `vectors` if missing). Screen-reader descriptions follow the
  parity rule (describe what is drawn, never a computed answer).

## Content-update notice
Append a `kind: "world"` entry for World 13 (5 languages). Players get the one-time notice + New
badges.

## Frontend
- Any new graph features (circles, vector arrows) rendered accurately at 390px, light/dark.
- World 13 themed map (e.g. "harbour of navigation": compass rose, grid sea, ships moving along
  vectors, lighthouse beams as lines), light and dark; reward icon (e.g. a compass) + celebration.

## e2e
- Extend the independent solver to World 13 (+ fixtures), @deep covers it; @i18n/@a11y pages for a
  World 13 question with a figure; content-update tests expect the new entry (newest first).

## Tests
- Usual backend/frontend/e2e tests as in cycle 24/26.
