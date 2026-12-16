# Cycle 30 — World 16: Logic, sets & matrices

Branch `cycle-30-world-16`. All text in en, es, eu, ca, gl (Catalan ’). Same quality bar and
process as Worlds 13–15 (docs/cycles/cycle-27.md … cycle-29.md): generators with 3 tiers,
interactive variants where natural, independent re-solve in testmath.rs, hand-written lessons,
diagnoses with truth checks (every code fires on generated questions), exams automatic, unlocked
after world 15 with the usual rule (append; never renumber). Backend writes contract changes into
docs/API.md FIRST. Prompts localized (decimals, percent spacing), negative second operands
bracketed, no dropped terms, Galician contractions, "=" for exact values. Figures never reveal the
answer.

## Skills (key `logic_matrices`), 5
- `sets_venn`: union, intersection, difference, complement of small finite sets (answer as a set
  `{1, 3, 5}` in ascending order, or a count); two- and three-set Venn counting word problems
  (inclusion–exclusion) with integer answers.
- `logic_truth_tables`: ¬, ∧, ∨, →, ↔; evaluate a compound statement for given truth values;
  fill a truth-table column (order/match interactive); equivalence checks (choice), e.g.
  ¬(p ∧ q) ≡ ¬p ∨ ¬q. Answers as T/F localized labels (V/F in es/ca/gl, E/F or Egia/Gezurra in eu —
  decide one notation per locale and document it).
- `matrix_operations`: add/subtract, scalar multiple, transpose of 2×2 and 2×3 matrices;
  one entry asked ("entry (2, 1) of A + B") or the whole matrix via a matrix input.
- `matrix_multiplication`: products of 2×2 by 2×2 and 2×3 by 3×2 (entry or whole matrix), whether
  a product is defined and its size (choice), AB ≠ BA example (choice).
- `determinants_systems`: 2×2 determinant (and 3×3 on the top tier via cofactors with small
  entries), invertibility, the 2×2 inverse (entries as fractions), solving 2×2 linear systems via
  the inverse or Cramer’s rule with integer/fraction answers.
- Figures: a Venn diagram figure kind (2 or 3 circles with region counts/elements; the asked region
  shown as "?", never the answer); matrices rendered as bracketed grids (notation in the API, e.g.
  `[[1, 2], [3, 4]]` in expressions/choices).

## Matrix answer input
- A new `input: "matrix"` with rows/cols: the frontend shows a grid of small inputs (keyboard and
  screen-reader friendly, minus key, fractions), sends a canonical string the API documents.

## Carry-over (small, from cycle 29 QA)
- Diagnoses: quotient rule without squaring the denominator; line-only/parabola-only areas that
  still return null in some sign cases.
- Fence (rect) optimisation figure: an optional wall marker (backend field + frontend drawing).

## Content-update notice
Append a `kind: "world"` entry for World 16 (5 languages), newest first.

## Frontend
- Rendering + read-aloud in 5 languages: set notation (∪ ∩ ∖ ∈ ∉ ⊂, {…}, A′ / Aᶜ complement,
  n(A)), logic symbols (¬ ∧ ∨ → ↔ ≡ — "not p", "p and q", "if p then q", "p if and only if q"),
  matrices as grids ("2 by 2 matrix, row 1: 1, 2; row 2: 3, 4"), det(A), A⁻¹, Aᵀ.
- Venn figure rendering (light/dark, 360/390/1280), parity-rule description.
- Matrix input component (both QuestionCard and PracticeView — separate copies), long choices
  never clipped (matrix choices may need the one-per-row layout).
- World 16 themed map (e.g. "castle of logic": gates with switches, a courtyard tiled as a
  matrix, overlapping fountains as a Venn diagram), light and dark; reward icon + celebration;
  scenery-clearance rules from cycles 28/29.

## e2e
- Extend the independent solver to World 16 (+ fixtures), @deep covers it (deep_all worldsDone
  16); @i18n/@a11y page for a World 16 question (one with a Venn figure, one with matrix input);
  content-update tests expect the new entry.

## Tests
- Usual backend/frontend/e2e tests as in cycles 27–29.
