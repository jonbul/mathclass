# Cycle 7 — Lessons & mistake review

Branch `cycle-7-lessons-mistakes`. Goal (owner): a player who doesn't know how to do an operation
must be able to learn it inside the app instead of getting stuck and bored. All text in en, es,
eu, ca, gl — natural, friendly, short sentences, suitable for children and adults. Unit tests for
everything. Additive migrations only. Backend writes the contract into docs/API.md FIRST.

## 1. Lessons (all 32 skills)
- `GET /api/skills/{id}/lesson` (auth; allowed for unlocked skills — locked → 403) →
  `{"skill_id", "title": L10n, "intro": L10n, "steps": [L10n], "example": {"expression": "47 + 38 = ?",
  "steps": [{"text": L10n, "expression": "…"|null}], "answer": "85"}, "tips": [L10n],
  "common_mistakes": [L10n]}`.
  Content is hand-written per skill (not generic): the method step by step, one fully worked
  example using the same expression notation as questions (fractions `3/4`, powers `2^3`, `√`,
  U+2212 minus, `%`), 1–3 tips, 1–3 common mistakes. Maths must be correct.
- Curriculum skill gains `"lesson_seen": bool` (per user; set by `POST /api/skills/{id}/lesson/seen`).

## 2. Mistake diagnosis
- Answer response gains `"diagnosis": {"code": "forgot_carry", "message": L10n} | null` for wrong
  answers. Per-skill heuristics comparing the wrong answer with typical errors, e.g.: forgot to
  carry / borrow, subtracted smaller digit from larger, off by one, added numerators AND
  denominators, didn't find common denominator, didn't simplify (value right but not lowest terms
  — already a separate rule: say so explicitly), wrong sign (sign rules), left-to-right instead of
  order of operations, percent used as a number, confused ×/÷ or +/−, multiplied base×exponent,
  digit transposition, remainder/quotient swapped. Message explains *why* the answer is wrong and
  how to fix it (references the specific numbers). Null when no heuristic fits (the normal
  explanation still shows).
- `GET /api/sessions/{id}/review` (owner only) → all questions with `your_answer`, `correct_answer`,
  `correct`, `explanation`, `diagnosis`.

## Frontend
- Lesson screen (`/lesson/:skillId`): intro, numbered steps, worked example revealed step by step
  ("Next step" button, MathText rendering), tips, common mistakes, "Practise now" button.
  Opens automatically before the first practice of a skill (`lesson_seen` false); afterwards
  reachable from the map node and a "Help / Lesson" button in practice (opens as an overlay/modal
  without losing the session).
- During practice: a wrong answer shows the diagnosis (highlighted "Why?" box) above the
  explanation; after 3 wrong answers in a row, gently suggest opening the lesson.
- Results: "Review your mistakes" section listing each wrong question (expression, your answer,
  correct answer, diagnosis, explanation) + "Review the lesson" button; empty state for a perfect
  run.

## Cycle-6 QA leftovers (frontend)
- Map "Play/next" marker and auto-scroll: if no unlocked skill has 0 stars, target the first
  unlocked skill with <2 stars whose next skill is locked (the one blocking progress).
- Suggestions page: after a 429 keep the typed text and reload the list.
- /claude suggestions: use the server `counts` instead of counting the (capped) list.
