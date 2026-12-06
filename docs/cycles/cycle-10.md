# Cycle 10 — Worlds 7–8 (Algebra I, Geometry)

Branch `cycle-10-worlds-7-8`. All text in en, es, eu, ca, gl. Unit tests for everything. Same
quality bar as worlds 1–6: generators with rising difficulty, hand-written lessons, mistake
diagnoses with truth checks, maths verified independently in tests. Additive only. Backend writes
contract changes into docs/API.md FIRST.

## Backend content
**World 7 — Algebra I** (key `algebra_1`), 5 skills: evaluate_expressions (substitute x=3 in
2x+5), simplify_like_terms (3x + 2x − 4 → answer as expression? → keep numeric: "coefficient of
x" or evaluate; choose a format the answer checker supports — document), one_step_equations
(x + 7 = 12, 3x = 21, x/4 = 5), two_step_equations (2x + 3 = 11), equations_negatives_fractions
(solutions may be negative or fractions; answers in existing formats).
**World 8 — Geometry** (key `geometry`), 6 skills: perimeter (rectangles, squares, triangles,
composite L-shapes), area_rect_triangle, area_circle_circumference (π ≈ 3.14 — state rounding
rules explicitly; accept answers within the documented tolerance; or ask "in terms of π" as a
choice), angles (triangle sum, straight line, around a point, vertically opposite), pythagoras
(integer triples + "round to 1 decimal" cases with tolerance), volume_cuboid.
- Questions with figures carry an optional `figure` object (new contract field): a small JSON
  description, e.g. `{"type":"rect","w":8,"h":5,"labels":{...}}`, `{"type":"triangle",
  "sides":[3,4,5],"right_angle":true,"labels":...}`, `{"type":"circle","r":4}`,
  `{"type":"angles","kind":"straight","known":[130],"unknown":"x"}`, `{"type":"cuboid",...}`,
  `{"type":"lshape",...}`. Document every type. Numeric tolerance support in the answer checker
  where needed (documented per question; never accept clearly wrong answers).
- Lessons (11) and diagnoses for the new skills (e.g. moved term without changing sign, divided
  only one side, used diameter instead of radius, forgot to halve for triangle area, added legs
  instead of squaring, perimeter vs area confusion, unit confusion).

## Frontend
- Render `figure` as accessible, CSP-safe SVG (no inline style attributes), scaled to fit 390px,
  dark-mode aware, with aria-label describing the figure (5 languages). Figures in practice,
  feedback/review and lessons.
- Keypad: letters not needed (answers numeric/fraction/decimal); confirm `−` and decimal keys show
  for worlds 7–8 where answers can be negative/decimal.
- Themed maps for world 7 (e.g. "puzzle workshop" with balance scales and x-boxes) and world 8
  (e.g. "builder's town" with shapes, compasses, rulers), light and dark.
- Cycle-9 leftovers: world header badge no longer clipped (fix overflow/negative margin on
  `.world-head`); world 6 depth ruler doesn't collide with node labels on 390px.
