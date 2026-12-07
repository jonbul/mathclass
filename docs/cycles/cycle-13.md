# Cycle 13 — Worlds 9–11 (Algebra II & functions, Trigonometry, Calculus)

Branch `cycle-13-worlds-9-11`. All text in en, es, eu, ca, gl. Unit tests for everything. Same
quality bar as worlds 7–8 (cycle 10): generators with rising difficulty, every answer verified
independently in tests, hand-written lessons, mistake diagnoses with truth checks, exams work for
the new worlds automatically. Additive only. Backend writes contract changes into docs/API.md FIRST.

## Backend content
**World 9 — Algebra II & functions** (`algebra_2`), 5 skills: expand_factorise (expand
(x+a)(x+b), factorise common factor/quadratics with integer roots; answer as a value, e.g. "the
constant term" or "the roots" — pick checkable formats and document), quadratic_equations (integer
or simple-fraction roots; answer the larger/smaller root or both as a set if the checker supports
it — document), linear_functions (slope and intercept from two points / from a graph),
function_values (f(x) evaluation incl. composition f(g(2))), simultaneous_equations (2×2, integer
solutions; ask for x or y).
**World 10 — Trigonometry** (`trigonometry`), 5 skills: trig_ratios_right_triangle (sin/cos/tan as
fractions from side lengths), find_side (SOHCAHTOA, round to 1 decimal with tolerance), find_angle
(inverse, degrees to 1 decimal), special_angles (exact values at 30/45/60 as choices with √),
sine_cosine_rule (non-right triangles, rounded with tolerance).
**World 11 — Calculus intro** (`calculus`), 5 skills: limits_basic (polynomial/rational with a
removable discontinuity), derivative_power_rule (d/dx of polynomials, evaluate f'(a)),
tangent_slope (slope of tangent at a point), stationary_points (x of max/min of a quadratic/cubic
with integer answers), integral_basic (definite integrals of polynomials with integer/fraction
results).
- Figures: extend `figure` with `graph` (axes range, a line or parabola via coefficients, marked
  points, optional tangent) and reuse `triangle` with an `angle` label for trig. Document every new
  field; old figure types unchanged.
- 15 lessons, diagnoses (e.g. sign errors in expansion, forgot ± root, swapped rise/run, used
  degrees/radians wrong, sin vs cos swapped, forgot to subtract the lower limit, power rule
  exponent not reduced).

## Frontend
- Render the `graph` figure (axes with ticks/labels, curve, points, tangent) — accurate, readable at
  390px, dark mode, aria-label in 5 languages, no inline styles; trig angle labels on triangles.
- Expression rendering for new notation (f(x), f'(x), ∫ with limits, lim with x→a, √, π, sin/cos/tan,
  degrees °) with tests.
- Themed maps for worlds 9 (e.g. "function city" with roads as graphs), 10 ("lighthouse coast"
  with angles and shadows), 11 ("space observatory" with curves and orbits), light and dark.
- Keypad: minus/decimal/fraction keys as the API's `input` requires.
