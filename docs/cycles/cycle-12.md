# Cycle 12 — Friend duels

Branch `cycle-12-duels`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST.
**No chat or free text between users, ever** (owner rule): duels carry no messages; only
predefined reactions are allowed (see below).

## Rules
- A player challenges a **friend** on a skill both can open (unlocked for both; else 409
  `duel_skill_locked` naming who lacks it — do not reveal anything beyond that).
- Duel = 10 questions generated ONCE and stored; both players get exactly the same questions in
  the same order. Each plays at their own time (asynchronous), like a practice session, with the
  same checker/tolerance/figures, but no lesson/Why?/hint during play; review with diagnoses after.
- Score = correct answers; tie broken by total time; equal → draw. Result revealed to each player
  only after they have played (the challenger sees "waiting for X" until the opponent finishes).
- Lifecycle: `pending` (opponent hasn't accepted) → `active` → `finished`; opponent can decline;
  challenger can cancel while pending; pending expires after 48 h, active after 72 h (whoever did
  not play loses by forfeit; if neither played → expired, no result).
- Limits: max 5 open duels per user (`too_many_duels` 429); one open duel per friend pair; only
  between friends (unfriending cancels open duels).
- Rewards: duels give normal practice XP for correct answers? NO — to avoid farming with a friend:
  duels give **no XP, no stars, no best times**, and don't count for streaks/leaderboard. Stats:
  wins/losses/draws per user and head-to-head per friend. Badges: `first_duel` ("Challenger"),
  `duel_wins_5` ("Duelist"), `duel_wins_25` ("Champion").
- After both finish, each player may send one **predefined reaction** (👏 "Well played", 🔥
  "Rematch?", 🤝 "Good game") — a fixed enum, no text. "Rematch" = one tap to create a new duel on
  the same skill.
- Visible only to the two players. Admin excluded like leaderboards.

## Frontend
- Friends page: "Challenge" button per friend → pick a skill (only skills both can open; the API
  lists them) → confirm. Duels section/page: incoming (accept/decline), waiting, to play, results
  (head-to-head, both scores and times, question-by-question ✓/✗ comparison after both finished),
  reactions, rematch. Badge on the Friends tab for duels waiting for the user.
- Duel play screen reuses the exam-style screen (no lesson/Why?/XP, "Duel vs <name> — 3/10").
- Results with a friendly tone (win celebration; loss encouraging).

## Cycle-11 leftovers (QA minors)
- Exam screen starts at the top on mobile (scroll to top when the question phase starts, focus with
  preventScroll), also after answering.
- Exam review: "No answer" text contrast ≥ 4.5:1 on the pink box (light and dark).
- `/exam/<world 1>` explains World 1 is the start (no exam) instead of "not available yet".
- Exam start conflict (`exam_in_progress`) shows the remaining time of the running exam.
