# Cycle 21 — Interactive question types and varied rewards (suggestion #5)

Branch `cycle-21-interactive`. All text in en, es, eu, ca, gl. Unit tests for everything (a fix or
feature needs a test that fails without it).

Suggestion #5 (player, es): "Creo que habría que añadir más variedad en los retos, por ejemplo,
cambiar las estrellas por otros elementos, crear situaciones interactivas, que las respuestas no sean
solo escribir o seleccionar (podría ser también relacionar con diferentes elementos)..."

Goal: besides typing and choosing, questions can ask the player to **match** (relate items),
**order** (sort items) and **place a value on a number line**. Rewards look different per world
instead of always stars.

## API contract (Backend writes it into docs/API.md first; Frontend codes against it)

Question payload (everywhere a question is sent: practice, lesson-practice, exam, daily, duel,
mistakes review, session review) gains optional fields; existing kinds are unchanged.

- `kind: "match"` — `match: { left: string[], right: string[] }`, 3–4 items each, `right` shuffled.
  Answer string: for each left index in order, the index of its right partner, comma-separated with
  no spaces, e.g. `"2,0,1"`. Every right index used exactly once.
- `kind: "order"` — `order: { items: string[], direction: "asc" | "desc" }`, 3–5 items shuffled.
  Answer: item indices in the chosen order, comma-separated, e.g. `"3,1,0,2"`. All item values
  distinct (no ties). The prompt says what to sort by, e.g. "Order from smallest to largest".
- `kind: "number_line"` — `number_line: { min: string, max: string, step: string, labels: string[] }`
  (decimal/fraction strings; `labels` = which tick values are printed, e.g. only the ends and a few
  middles). Answer: the tick value as a number string (`"3/4"`, `"-2"`, `"0.6"`). Must be exactly a
  tick (min + k·step); the target is always on a tick and is never a printed label.
- `input` for the new kinds is `"match"`, `"order"`, `"number_line"` (UI hint; extend the enum).
- Items/labels are display strings using the same maths notation MathText already renders
  (fractions `3/4`, `x^2`, `√`, `π`, `%`, units). No free text from users anywhere.
- Correct answer exposure: same rules as today (the answer is only revealed after answering, in
  feedback/review). Feedback/review for the new kinds return the correct arrangement in the same
  encoding so the UI can show it.
- Malformed answers for the new kinds (wrong count, repeated index, out of range, non-tick value):
  `400 invalid_answer` and the question stays unanswered (no XP, no mistake recorded). Document it.

## Backend
- `Kind` gains `Match`, `Order`, `NumberLine`; `Question` gains the optional structured fields.
  Server stores the canonical answer; checking is exact for match/order (index strings after
  validation) and numeric equality for number_line (reuse `parse_number`, so `0.75` = `3/4`).
- **Careful:** `parse_number`/`answers_match` must never read `"1,0"` as a decimal for match/order
  (Spanish decimal comma). Dispatch on kind before any numeric parsing. Session rules
  (`session_rules.rs`: no duplicate question, no consecutive equivalent answers) must treat
  match/order answers as opaque (identity = kind + prompt + items), and must not call a match answer
  "equivalent" to a numeric one. Add tests for exactly this.
- Generators: add interactive variants to suitable existing skills (keep the skill's maths, change
  the answer format). Mix: in an eligible skill, about 1 question in 4 is interactive; never more
  than 2 in a row; a 10-question session in an eligible skill has at least 1. Suggested (Backend may
  adjust, list the final mapping in the report):
  - order: compare_numbers, place_value, compare_fractions, decimals_fractions, compare_integers,
    powers/square_roots (order values), angles (order by size, text items like "obtuse 120°" only
    if unambiguous) — use desc sometimes.
  - match: times_tables / division_facts (expression ↔ value), equivalent_fractions,
    percent_to_fraction_decimal (percent ↔ fraction/decimal), evaluate_expressions, one_step_equations
    (equation ↔ solution), function_values, special_angles (sin 30° ↔ 1/2), derivative_power_rule
    (function ↔ derivative). Distractor-free: each left has exactly one valid partner (no two
    right items equal in value).
  - number_line: before_after / count_to_20 (integers), fraction_of_shape or equivalent_fractions
    (fractions on 0–1 or 0–2), decimals_fractions (decimals), compare_integers / add_sub_integers
    (negatives, result of a sum placed on the line).
- Explanations (L10n, 5 languages) for the new variants.
- Works in exam, daily (same questions for everyone that day), duels (both players get identical
  question data), mistakes (wrong interactive answers can be retried; store the given answer),
  diagnosis/placement if it picks questions from these skills, and the data export.
- Anti-cheat as today: the canonical answer never in the question payload; shuffles must not leak
  the answer (e.g. right list not in partner order more often than chance; order items not already
  sorted — reshuffle if sorted or if identity permutation for match).
- Tests: generator invariants for every eligible skill across many seeds (distinct values, valid
  encodings, one solution, answer not leaked by order, target on tick and not a label), checker
  (correct, wrong, malformed → 400, `0.75` vs `3/4` on the number line, `"1,0"` never numeric),
  session mix rules, duels/daily determinism, mistakes retry with an interactive question,
  testmath re-solver extended to solve the new kinds independently.

## Frontend
- New components (or QuestionCard sub-components): `MatchInput`, `OrderInput`, `NumberLineInput`.
  Used everywhere QuestionCard / PracticeView renders a question (practice, lesson practice, exam,
  daily, duel, mistakes, review screens), plus feedback showing the correct arrangement.
- **Accessibility (WCAG 2.2, keep cycle 20 at axe 0 serious/critical):** dragging is optional,
  never required (2.5.7). Every interaction works by tap/click and by keyboard:
  - match: pick a left item, then its partner on the right (or a select per row); pairs shown with
    colour + number/letter (not colour alone); undo a pair; Check enabled when all paired.
  - order: drag to reorder (pointer) and Move up / Move down buttons per item; keyboard: focus an
    item, Space to grab, arrows to move, Space to drop; announce positions via the live region
    ("3/4 moved to position 2 of 4").
  - number_line: a draggable marker snapping to ticks plus tap-on-line, and a slider role
    (`role="slider"`, aria-valuemin/max/now/valuetext, arrows step, Home/End); value spoken with
    `speakMath`; targets ≥ 24px.
  - Live-region question announcement (cycle 20) includes the instruction for these kinds.
  - Reduced motion respected; works at 390px (no horizontal page scroll) and 1280px, light/dark.
- **Varied rewards:** the 1–3 "stars" become world-themed reward icons (e.g. stars, shells, gems,
  leaves, planets, crystals, …): one icon set per world, chosen from the world theme; StarRow (or a
  new RewardRow) gets a `world` prop. Semantics unchanged (aria-label still "N of 3", and the word
  in each language may stay "stars" or name the icon — keep it short and consistent). Map nodes,
  session results, profile and anywhere stars appear for a skill use the world's icon. Keep an
  inline SVG approach (CSP: no external images). The results screen gets a small varied celebration
  per world (respecting reduced motion).
- i18n: all new strings in 5 languages (Catalan in-word apostrophes are ’).
- Tests: each input component (tap flow, keyboard flow, drag optional, answer encoding, reset/undo,
  disabled Check until complete), feedback rendering of the correct arrangement, reward icon per
  world and its aria-label, a11y spec additions (axe on the new inputs), i18n completeness.

## Out of scope
New skills/worlds (no content-update notice needed this cycle), chat or free text between users.
