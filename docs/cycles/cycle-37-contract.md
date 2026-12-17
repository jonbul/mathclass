# Cycle 37 — backend contract for the Frontend (triangle angle sum)

Full contract: docs/API.md ("Unlock rules", "Lessons", "Figures", "World 8 triangle angle sum
notation", "Diagnosis", "Content updates"). Summary of what is new for the client:

## New skill
- Key `triangle_angle_sum`, world 8 (`geometry`), skill order: `perimeter`, `area_rect_triangle`,
  `area_circle_circumference`, `angles`, **`triangle_angle_sum`**, `pythagoras`, `volume_cuboid`,
  `transformations` (8 skills; the curriculum now has 90 skills).
  Title: "Angles of a triangle" / "Ángulos de un triángulo" / "Triangelu baten angeluak" /
  "Angles d’un triangle" / "Ángulos dun triángulo".
- Unlock: it is an **extra skill** like the cycle 26 ones, but placed in the middle of its world:
  it unlocks when `angles` has ≥ 2 ★ (or by the world 8 exam / grandfathering), and it gates
  **nothing**: `pythagoras` still unlocks from `angles` ≥ 2 ★, and world 9 still opens without it.
  The client just reads `unlocked` as usual (no client rule to change). The map/route draws it
  between `angles` and `pythagoras` (curriculum order, as returned).
- Content update: a new `skills` entry `2026-12-triangle-angles` (`world_key: "geometry"`,
  `skill_keys: ["triangle_angle_sum"]`) → one-time notice on Learn, `is_new` on the skill (the
  existing "New" badges on skill node, World 8 planet and map work from `is_new` as in cycle 26).

## Questions
- Inputs: `integer` (typed) or `choice`. The "can these angles form a triangle?" questions are
  `choice` with `choices: ["T", "F"]` and the existing true/false `choice_labels`
  ("True (T)" / "Verdadero (V)" / …), exactly like `logic_truth_tables`. They have
  `figure: null` (every other question of the skill has a `triangle` figure).
- Expressions (language-neutral, ∠ = U+2220, U+2212 minus, `°` after numbers):
  - `∠A = 50°, ∠B = 60°, ∠C = ?` (missing angle; right triangles list `90°`)
  - `BC = CA, ∠C = 40°, ∠A = ?` (isosceles, apex C given) / `BC = CA, ∠A = 70°, ∠C = ?`
  - `∠A = x, ∠B = 2x, ∠C = x + 20, x = ?` (algebra; answer = x)
  - `∠A = 50°, ∠C = 60°, ∠CBD = ?` (exterior angle at B, D on AB extended beyond B)
  - `∠A = 50°, ∠B = 60°, ∠C = 80°` with prompt "True or false? A triangle can have these three
    angles." → answer `T` when they add up to 180°, else `F`.
- The unknown is labelled `?` in the figure (`angles` entry `"?"`, or `exterior.label`). In the
  isosceles "apex given" case both base angles carry `"?"` (they are equal).

## Figure: `triangle` gets three optional, additive fields (old clients may ignore them)
```json
{"type":"triangle","points":[[0,0],[10,0],[4.2,5.1]],"right_angle":null,"height":false,
 "labels":{},"angles":{"A":"50°","C":"60°"},
 "names":true,
 "equal_sides":["BC","CA"],
 "exterior":{"at":"B","label":"?"}}
```
- `names` (bool, default false): write the vertex letters `A`, `B`, `C` just outside their
  vertices (and `D` at the end of the exterior ray when `exterior` is present).
- `equal_sides` (array of `"AB"`, `"BC"`, `"CA"`; absent = none): draw one small tick mark across
  the middle of each listed side (isosceles triangles: always `["BC","CA"]`).
- `exterior` (object, absent = none): `{"at": "B", "label": "?"}`. Extend side AB beyond B to a
  point D (the extension is half as long as AB, solid line, same style as the sides); draw the
  angle arc at B between ray BD and side BC (outside the triangle) and write `label` next to it.
  In this cycle `at` is always `"B"`. Vertex B is never in `angles` when `exterior` is present.
- Unchanged guarantees: A = (0,0), B on y = 0, C above, points drawn to scale; the drawn angles
  match the numbers (within 1°). For this skill A and B are always acute (0 < C.x < B.x), the
  largest / obtuse / right angle is at C.
- Screen-reader text should mention the new parts (e.g. "sides BC and CA are equal",
  "exterior angle at B: ?").

## Lessons
- `Lesson` gains `related: LessonLink[]` (always present, usually `[]`): lessons worth opening
  from this one, shown as links (same `LessonLink` shape as `prev`/`next`, with `unlocked`;
  a locked one is shown disabled). The World 10 `find_angle` lesson has
  `related: [<triangle_angle_sum link>]` and a tip "The angles of a triangle add up to 180°, so
  in a right triangle the two acute angles add up to 90°." (5 languages).
- The `triangle_angle_sum` lesson example has a `triangle` figure with `names: true`.

## Diagnosis codes (new)
`subtracted_one_angle`, `known_angles_added`, `isosceles_apex_base_confused`,
`interior_for_exterior`, `angle_instead_of_x`, `angle_sum_check` (each has a short label for the
"Fix my mistakes" topics); reused: `wrong_angle_total`, `forgot_to_halve`, `off_by_ten`. Messages
are localized server-side as usual (no client work beyond showing them).

## e2e solver hints
Solve from `expression` alone (the figure repeats it): missing → 180 − the two known angles;
right → 90 − the acute one; `BC = CA, ∠C = a, ∠A = ?` → (180 − a) ÷ 2; `BC = CA, ∠A = b, ∠C = ?`
→ 180 − 2b; `… x = ?` → sum the `kx + b` terms, x = (180 − Σb) ÷ Σk; `∠CBD = ?` → ∠A + ∠C;
three angles without `?` → `T` if they add up to 180, else `F`.
