# Cycle 11 — World skip exam (user suggestion #3)

Branch `cycle-11-world-exam`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST.

## Rules (owner-approved: "Hacer un examen para saltarse un mundo, requiere nota perfecta")
- Every world N ≥ 2 has a **skip exam**, available when world N is still not fully unlocked AND
  the user can already reach world N−1 (any skill of N−1 unlocked). World 1 has none (it is the start).
- Exam = 12 questions mixing ALL skills of world N (each skill at least once, harder levels
  included), same question generators/answer checker/tolerance/figures as practice. No lessons,
  no hints, no "Why?" during the exam (show the review with diagnoses at the end).
- **Perfect score (12/12) passes**: every skill of world N becomes unlocked (record a
  `world_unlocks` row; the unlock rule becomes "previous skill ≥2 stars OR world unlocked by exam";
  first skill of world N+1 also follows the normal rule — it needs 2 stars on the last skill of N
  OR world N+1's own exam). Does NOT give stars, XP or best times (no farming); stars stay 0 so the
  player can still practise and earn them. One-off badge `exam_passed` ("Shortcut!").
- Fail → cooldown 24 h per world before retrying (server-enforced, `exam_cooldown` 429 with
  `retry_at`). Exams in progress expire after 30 minutes. Only one active exam per user.
- Leaderboards/streaks unaffected. Admin excluded as usual.
- API: `GET /api/worlds/{key}/exam` (availability, cooldown, passed), `POST .../exam/start`,
  answer/finish like sessions (reuse session machinery with `kind: "exam"` if cleaner — document).

## Frontend
- On the map, a locked world shows a "Skip with an exam" card under its header (availability,
  cooldown countdown, or "Passed ✓"), with a short explanation of the rules before starting.
- Exam screen reuses practice (figures, keypad) without lesson/Why?/hint buttons, a clear
  "Exam — 3/12" header and no "+XP". Result: pass → celebration + "World N unlocked!" and scroll to
  it; fail → score, review with diagnoses, cooldown time, encouragement to practise instead.
- Map shows exam-unlocked skills as open (0 stars) normally.

## Cycle-10 leftovers (QA minors)
- Backend: Basque `radius_for_diameter` message is untrue ("π × 7 erradioa da") — fix to say the
  radius was used; "1π" → "π" in choices/explanations/diagnoses; rectangles never generated with
  w = h when called a rectangle; capitalise sentences after a full stop in es/ca/gl like-terms
  diagnosis. Tests for each.
- Frontend: triangle height label "h" never overlaps a side or its label (tall narrow triangles,
  e.g. points [[0,0],[7,0],[5,12]]); collision-check test over many generated triangles.
