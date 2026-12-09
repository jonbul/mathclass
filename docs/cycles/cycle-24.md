# Cycle 24 — World 12: Statistics & probability, plus "new content" notices (owner)

Branch `cycle-24-world-12`. All text in en, es, eu, ca, gl (Catalan in-word apostrophes ’). Unit
tests for everything. Same quality bar as worlds 9–11 (docs/cycles/cycle-13.md): generators with
rising difficulty, every answer verified independently in tests, hand-written lessons, mistake
diagnoses with truth checks, exams work for the new world automatically. Additive only. Backend
writes contract changes into docs/API.md FIRST.

## Backend content — World 12 (`statistics`), 6 skills
Unlocked after world 11 with the usual 2-star rule (append; never renumber old keys/ids).
- `mean_median_mode`: from a small data list (5–9 values); ask mean (integer or 1 decimal), median
  (odd/even count), mode (unique mode only).
- `range_spread`: range; for older tiers also "which set is more spread" as choice.
- `read_charts`: read bar charts, pictograms and simple tables (figure!) — value of a category,
  difference between two, total.
- `pie_charts`: read a pie chart (figure) — fraction/percentage/count of a sector given the total.
- `probability_basic`: probability of an event with dice, coins, spinners, bags of coloured balls;
  answer as a fraction in lowest terms (or decimal/percent where the prompt says so); include
  "impossible / certain / likely" as choices on low tiers.
- `combined_events`: two independent events (two dice, coin + die, with/without replacement for
  top tier), counting outcomes (sample-space size, listing), P(A and B), P(A or B) for mutually
  exclusive events.
- Interactive kinds (cycle 21) where natural: order (order data / order probabilities from least
  to most likely), match (event ↔ probability), number_line (place a probability on 0–1).
- Figures: new `bar_chart` (categories, values, axis max/step, optional pictogram glyph) and
  `pie_chart` (sectors with labels and values; never print the asked value), plus a simple `table`
  if needed. Document every new field; old figure types unchanged. Figure descriptions for screen
  readers must never leak the answer (cycle 20 rule; the frontend's describeFigure).
- 6 lessons, diagnoses (median without sorting, mean divided by wrong count, mode vs median
  confusion, range = max not max−min, probability as count not fraction, added instead of
  multiplied for independent events, forgot to simplify).
- The e2e independent solver (`e2e/lib/solver*.ts`) must be extended to solve every new skill,
  and the @deep suite must cover them (all skills test picks them up automatically: verify).

## Content-update notices (owner rule: whenever a world or skills are added, players are told)
- Backend: a versioned content-updates list in code (e.g. `content_updates.rs`): each entry
  `{ id: "2026-12-world-12", date, kind: "world"|"skills", world_key, skill_keys[], title[5],
  body[5] }`. Later cycles only append entries.
- Per-user tracking (migration, additive): the last content-update id the user has seen, or a
  seen-set table. New users (registered after an entry) never see old entries.
- API (document first): `GET /api/content-updates/unseen` → entries newer than what the user saw
  (localized); `POST /api/content-updates/seen {ids}`; the learn/map payload marks worlds/skills
  as `is_new: true` until the player has opened that world/skill once (or until seen + N days —
  pick the simplest, document; opening the skill/world clears it).
- Frontend: a one-time dismissible notice on Learn ("New in MathClass: World 12 — Statistics &
  probability", with a "Take me there" button that scrolls/opens the world), announced politely
  (LiveAnnouncer) and coexisting with SuggestionNotice (queue them; never two at once; no
  auto-scroll fight — reuse the cycle 19 settled/auto-scroll logic). A "New" badge (text, not colour
  only) on the world header and the new skill nodes until opened.
- Data export includes the seen state; account deletion cascades.

## Frontend
- Render `bar_chart` / `pie_chart` (/ `table`) figures: accurate, readable at 390px, dark mode,
  pattern or label per sector (not colour alone), aria descriptions in 5 languages that never leak
  the answer.
- Themed map for world 12 (e.g. "fairground / carnival of chance": dice, spinners, balloons,
  bunting as bar charts), light and dark; reward icon for world 12 (e.g. a die) in utils/rewards.ts
  with its celebration.
- Probability keypad/input as the API's `input` requires (fractions).

## Tests
- Backend: generator invariants for every skill over many seeds, independent re-solve in
  testmath.rs, figure fields, unlock chain to world 12, content-update API (unseen/seen per user,
  new users don't get old entries, is_new cleared on open), migration keeps data.
- Frontend: figures (render + description no-leak), notice queueing with SuggestionNotice, New
  badges, world 12 theme/reward, 5 locales.
- e2e: solver + @deep for world 12; a @full test for the content-update notice and New badge; the
  @i18n/@a11y suites pick up world 12 pages (add states if needed).
