# Cycle 38 contract: worksheets (Backend → Frontend)

Full contract: docs/API.md, section "Worksheets (since cycle 38)". Summary:

- `GET /api/skills/{skill_id}/worksheet?count=10|20&seed=<code>` (auth, cookie as usual).
  - `count` 10 (default) or 20, else 400 `validation_error`.
  - `seed` optional: 1–16 letters/digits (case-insensitive, returned uppercased). Absent/empty →
    the server picks a 6-character code and returns it in `seed`. "New questions" = call without
    `seed` and write the returned `seed` into the URL (`/worksheet/:skillId?count=&seed=`).
  - Same skill + seed + count → byte-identical sheet for every user.
  - 401 no session; 403 `forbidden` locked skill (teachers, `user.is_teacher`, may open any
    skill); 404 unknown skill; 429 `rate_limited` (60 per 10 min per user, every call counts).
  - No side effects at all (no session, XP, streak, goals, mistakes, `is_new`…).

Response:
```json
{"skill_id": 8, "skill_key": "add_within_100", "title": L10n,
 "world": {"id": 2, "key": "…", "title": L10n},
 "seed": "K7P2QX", "count": 10,
 "instructions": L10n,
 "questions": [{
   "number": 1,
   "format": "write" | "choice" | "match" | "order" | "number_line" | "matrix",
   "input": "integer" | "decimal" | "fraction" | "ratio" | "time" | "point" | "matrix" | "choice" | "match" | "order" | "number_line",
   "prompt": L10n,
   "instruction": L10n | null,
   "expression": "47 + 38 = ?",
   "figure": Figure | null,
   "choices": [{"letter": "A", "text": "12", "label": L10n | null}] | null,
   "match": {"left": ["7 × 8", "6 × 9"], "right": [{"letter": "A", "text": "54"}, {"letter": "B", "text": "56"}]} | null,
   "order": {"items": [{"letter": "A", "text": "3/4"}, {"letter": "B", "text": "1/2"}], "direction": "asc" | "desc"} | null,
   "number_line": {"min": "0", "max": "1", "step": "1/4", "labels": ["0", "1/2", "1"]} | null,
   "matrix": {"rows": 2, "cols": 2} | null,
   "answer": {"text": "85", "letter": "B" | null, "label": L10n | null, "letters": ["B", "A"] | null},
   "working": L10n | null
 }]}
```
Every key of a question is always present (`null` when unused). Exactly one of
`choices`/`match`/`order`/`number_line`/`matrix` is non-null, matching `format` (none for `write`).

Rendering notes:
- `prompt`/`expression`/`figure`/`input` are the practice values: render with MathText and the
  existing Figure component (black on white for print). `input` decides the answer space:
  `time` → `__ : __`, `point` → `( __ , __ )`, others a line.
- `instruction` (5 languages, null for `write`) goes under the prompt: choice "Circle the letter
  of the right answer.", match "Write the letter of its partner next to each number.", order
  "Write the letters in the right order.", number_line "Mark the answer on the number line with
  an arrow.", matrix "Write a number in every box of the matrix.".
- `choice`: show `label` (localized) when non-null, else `text` (e.g. T/F, inside/on/outside).
- `match`: number the `left` items 1, 2, … yourself; `right` items carry letters.
- `order`: items carry letters; pupils write the letters in order.
- `number_line`: draw ticks at `min + k·step` (≤ 21 ticks) and print only `labels`.
- `matrix`: empty `rows` × `cols` grid.
- Answer key: `answer.text` always (MathText; for match `"1 → C, 2 → A"`, for order items joined
  with `" < "`/`" > "`); `letter` (+ `label`) for choice; `letters` for match (partner of each
  left item in order) and order (letters in the asked order). `working` = optional short
  explanation.
- Language: every L10n has all 5 languages; pick by UI language (no `lang` parameter).
