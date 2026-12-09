# Cycle 26 — More skills in existing worlds

Branch `cycle-26-extra-skills`. All text in en, es, eu, ca, gl (Catalan ’). Unit tests for
everything; same quality bar as worlds 9–12 (generators with tiers, independent re-solve in
testmath.rs, hand-written lessons, diagnoses with truth checks, interactive variants where natural).
Additive only: append skills at the END of their world (never renumber or reorder existing keys/ids;
existing progress, stars and unlocks must stay valid — think about the unlock rule: adding a skill at
the end of a world must not re-lock the next world for players who already unlocked it). Backend
writes contract changes into docs/API.md FIRST.

## New skills (5)
- World 2 or 3 (pick the best fit, document): `time_clock` — read an analogue clock (new `clock`
  figure: hour and minute hands, 5-minute or 1-minute steps by tier), "what time will it be in 25
  minutes?", durations; answers as `h:mm` (document the accepted format; 12-hour clock face, no
  am/pm ambiguity in prompts).
- World 2 or 3: `money_change` — prices and change with euro coins/notes (emoji or a simple `coins`
  figure), totals, change from a note; answers in euros with 2 decimals (accept `3,50` and `3.50`).
- World 4 (fractions & decimals) or 5: `measurement_units` — convert mm/cm/m/km, g/kg, ml/l,
  minutes/hours; decimal answers.
- World 8 (geometry): `transformations` — translate, reflect (in x/y axis or a line x=k / y=k) and
  rotate (90°/180° about the origin) a point or a small shape on a grid (reuse/extend the graph
  figure with a grid and points); answer as coordinates `(x, y)` (document the format and the
  checker) or as a choice.
- World 7 (algebra I): `sequences` — next term, missing term, nth term of arithmetic sequences
  (`3n + 2`), simple geometric next term; interactive order/number_line where natural.

## Content-update notice (owner rule)
Append an entry `kind: "skills"` to the content-updates list naming the five skills and their
worlds (5 languages), so existing players get the one-time notice and New badges on those skills.

## Frontend
- Render the new `clock` (and `coins` if used) figures: accurate, 390px, dark mode, screen-reader
  description following the parity rule (describe what is drawn, e.g. hand positions; never the
  computed answer of "in 25 minutes").
- Grid/transform rendering for `transformations` (points labelled A, A′), readable at 390px.
- Answer inputs: time `h:mm` (keypad with `:`), money with decimal comma/point, coordinates `(x, y)`
  if typed (keypad with `(`, `,`, `)` and minus) — or choices; follow the API's `input`.
- Skills update notice: uses the content-update entry (kind skills) → "Take me there" focuses the
  first new skill node.

## e2e
- Extend the independent solver (`e2e/lib/solver*.ts`) to all 5 skills (+ fixtures) and make sure
  @deep covers them; add the new pages/states to @i18n/@a11y where needed.

## Tests
- Backend: generator invariants over many seeds, re-solver, figure fields, unlock rule unchanged for
  existing players (a player who had unlocked world N+1 before keeps it), content-update entry.
- Frontend: figures + descriptions, new inputs, notice for a skills update, 5 locales.
