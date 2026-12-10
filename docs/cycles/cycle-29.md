# Cycle 29 — World 15: Advanced calculus

Branch `cycle-29-world-15`. All text in en, es, eu, ca, gl (Catalan ’). Same quality bar and
process as Worlds 13/14 (docs/cycles/cycle-27.md, cycle-28.md): generators with 3 tiers,
interactive variants where natural, independent re-solve in testmath.rs, hand-written lessons,
diagnoses with truth checks (every code fires on generated questions), exams automatic, unlocked
after world 14 with the usual rule (append; never renumber). Backend writes contract changes into
docs/API.md FIRST. Prompts localized (decimals per locale, percent spacing), negative second
operands bracketed, no dropped terms, Galician contractions.

Builds on the existing `calculus` world (derivative_power_rule, tangent_slope, stationary_points,
integral_basic: polynomials only). Don't duplicate those.

## Skills (key `adv_calculus`), 5
- `product_quotient_rule`: derivatives of products and quotients of polynomials (and simple
  xⁿ·(ax + b) forms); answer as a value f′(a) (integer/fraction) or as a choice of expressions.
- `chain_rule`: (ax + b)ⁿ, (x² + c)ⁿ, √(ax + b) via exponents; value at a point or expression
  choice. Optional exp/log derivatives (eˣ, ln x, e^(kx)) only as choices, consistent with World 14
  notation.
- `optimisation`: word problems with quadratic/cubic models (max area of a fenced field, max
  volume of an open box with integer cut, min cost) with exact answers.
- `area_under_curve`: definite integrals of polynomials as areas, including area between a curve
  and the x-axis where it crosses (split at the root; answer as exact fraction), and between two
  curves (line and parabola).
- `differential_equations_intro`: dy/dx = k·x^n (integrate, use an initial condition to find C),
  dy/dx = ky exponential growth recognised (choice), checking whether a function solves a DE
  (choice).
- Figures: graph with the curve and the shaded area for `area_under_curve` (add an `areas`/shaded
  field to the graph figure if missing; parity rule: describe what's drawn, never the area value),
  optimisation diagrams where helpful (box net / fenced field) using existing figure kinds. The
  World 14 rule applies: a figure must never let the answer be read off (no curve through the
  asked point on a numbered scale, no shaded area with a readable value).

## Content-update notice
Append a `kind: "world"` entry for World 15 (5 languages), newest first.

## Frontend
- Notation: f′(x), f″(x), dy/dx, ∫ₐᵇ f(x) dx with limits rendered as sub/superscripts, √(…)
  roots, e^(kx); read aloud in 5 languages ("the integral from 0 to 2 of…", "d y by d x",
  "f prime of x").
- Shaded area rendering on graphs (light/dark, 360/390/1280), with the parity description.
- Both QuestionCard and PracticeView (they're separate copies) and long choices never clipped.
- World 15 themed map (e.g. "river delta of change": tangents as bridges, a reservoir filling as
  an integral, a boat optimising its route), light and dark; reward icon + celebration.
- Keep the cycle 28 scenery-clearance rule (sprites never on nodes/buttons, and not cropped at
  the 360px edge).

## e2e
- Extend the independent solver to World 15 (+ fixtures), @deep covers it (deep_all worldsDone
  15); @i18n/@a11y page for a World 15 question with a figure; content-update tests expect the
  new entry (one notice covers all unseen).

## Tests
- Usual backend/frontend/e2e tests as in cycles 27/28.
