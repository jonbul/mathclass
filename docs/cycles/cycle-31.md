# Cycle 31 — Hotfix: bugs reported by players and the owner

Branch `cycle-31-hotfix` (from main, worktree /home/jonbul/servers/mathclass-hotfix). Released
before World 16 (cycle 30 continues on its own branch and merges main afterwards).

## 1. Exercise can't be finished: UI stays on an answered question (HIGH, production)
Evidence (release DB/nginx, 15 Dec, user on a ~360px Android phone, Spanish, dark):
session b3edadb2… (skill time_clock). Question idx 2 was a `match` question with items
`["12:55 + 10 min", "8:05 + 30 min", "4:55 + 35 min", "1:05", "5:30", "8:35"]`; the answer
`0,2,1` was POSTed and got **200** at 18:08:02. The UI did NOT move on: the screen still showed the
match question ("3 de 3 unidos", Comprobar). Pressing Comprobar again POSTed the match answer for
the next question (idx 3, `input: time`) → **400 validation_error** ×5 ("Algunos datos no son
válidos. Revisa los campos."). The player was stuck. Screenshot: the owner's photo shows the
match pairs, "3 de 3 unidos", Deshacer / Empezar de nuevo / Comprobar and the red error.
- Find why the practice screen did not show feedback / advance after a 200 for a match answer
  with time items ("8:05 + 30 min" etc. — maybe the feedback/speech/review code throws on these
  strings, or a race between Comprobar and the response). Reproduce in a test (PracticeView with a
  time_clock match question, then the next question) and fix it.
- Defensive: a submit must never be sent for a different question than the one on screen — send
  the question index with the answer and have the server reject a mismatch with a specific error
  (e.g. 409 `question_mismatch`), and the client must then reload the session state and show the
  current question instead of the generic validation error. A thrown error while rendering feedback
  must not leave the screen stuck (catch, log, still show the result and Next).
- Same checks for QuestionCard flows (daily, exam, duel).

## 2. Installed app (PWA) freezes after a deploy / after a while (suggestion #11, HIGH)
"La web instalada … cuando la app se despliega se rompe o al cabo de un rato se congela y los
botones dejan de funcionar." Likely stale service-worker assets / chunk loading after a deploy
(dynamic import of a removed chunk) or a stuck SW update. Fix: detect chunk-load errors and
version changes (API `version` vs build version) and reload safely (keep the user's place), make
the SW update flow robust (skipWaiting + clients.claim with a controlled reload when idle, never in
the middle of an answer), and test it.

## 3. Low-resolution screens: texts don't adapt (owner, HIGH)
On the phone screenshot (≈360×740 CSS px) match/choice items like "8:05 + 30 min" wrap badly and
are cut ("5:30" partly hidden at the top), and some exercises are hard to read. Check every
question kind (choice, match, order, number_line, typed with keypads, figures, matrix-like long
expressions) at 320, 360 and 375 px wide and at short heights (≤ 640 px): text must shrink-to-fit
or wrap cleanly, never clip; the action buttons (Comprobar/Siguiente) must stay reachable.
Match items with "+ 30 min" should not break between number and unit.

## 4. Slider value hidden under the finger (suggestion #16)
In number-line (slider) questions show the current value ABOVE the thumb/bar so the finger never
covers it while dragging (touch), and keep it announced for screen readers.

## 5. Admins can appear on leaderboards (owner decision)
Admins follow the same "show me on leaderboards" setting as everyone (remove the `NOT is_admin`
exclusions in backend/src/leaderboard.rs; keep tests; docs/API.md).

## 6. World skip exam skips its own world (owner decision)
Owner: "the exam should be to skip the world itself: if you do the additions and subtractions exam
you skip that world and start with the next one."
- A world's exam is **available once the world is reached** (any of its skills unlocked, or the
  previous world completed/skipped) and while the world is not yet completed; World 1 gets an
  exam too (owner did not object; assumption, reported to the owner).
- Passing it marks the world **skipped**: all its skills unlock (stars stay 0 — stars are only
  earned by practising), and the **next world opens** exactly as if every skill of the skipped world
  had ≥2 stars. A "Skipped by exam" badge/label replaces the old "Opened by exam" wording.
- Existing passed exams (world_unlocks rows) are interpreted with the new rule automatically (no
  migration of data needed beyond the rule change); the cooldown/perfect-score rules stay.
- Update docs/API.md "World exams" and unlock rules; backend unlock logic (game.rs
  `unlocked_skills`, progress.rs, exam availability), frontend texts in 5 languages, tests (incl.
  the niconiconi case: passed world 2 exam, 0 stars → world 3 open).

## 7. Infrastructure & deployments agent (owner request)
Add a 5th team member "Infra" (Sonnet) to the /claude status page (backend claude_state.rs
normalize_status currently assumes 4 agents; frontend labels in 5 languages). The Manager will use
it for deploys, CI watching, server health and Docker cleanup.

## Tests
Each fix with tests that fail without it; e2e: a @full test that plays a time_clock session with a
match question through to the next question (and at 360 px), a slider test, an exam-skip test.
