# Cycle 16 — Mistakes practice

Branch `cycle-16-mistakes`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST.

## Feature
- "Fix my mistakes": a practice mode built from the player's recent wrong answers (last 30 days,
  from practice, exams, duels and daily reviews — only the player's own answers). Groups by skill
  and diagnosis code; picks up to 8 "mistake topics", most recent/most frequent first.
- A mistakes session = 10 NEW questions (freshly generated, same skills, difficulty near the one
  they failed at), not the same questions again. When a topic has a diagnosis code, prefer
  generator variants where that mistake is possible (best effort; document).
- Normal checker, lesson/Why? available (it's learning, not a test). After each correct answer on a
  topic, the topic's "fixed" counter rises; a topic counts as **fixed** after 2 correct answers in a
  row in mistakes mode and disappears from the list (it comes back if the player gets it wrong again
  later elsewhere).
- Rewards: XP like practice replays of mastered skills (2 per correct, no 3-star bonus), no stars,
  no best times; counts for the practice streak (it is practice). No farming: same rules as practice
  (empty sessions don't count; concurrency safe).
- API: `GET /api/mistakes` (topics: skill, diagnosis code + localized short label, count, last seen,
  fixed progress), `POST /api/mistakes/start`, then the normal session answer/finish endpoints with
  `kind: "mistakes"` (document).
- Badge `mistakes_fixed_10` ("Bug fixer"): 10 topics fixed.

## Frontend
- Learn page: a "Fix my mistakes" card when there are open topics (count + top 3 topic labels), and
  a page `/mistakes` listing topics with progress (●○ for 2 needed) and a Start button. Empty state
  celebrates ("No mistakes to fix 🎉").
- Results of a mistakes session show topics fixed in this session.

## Leftovers (cycle-15 audit + round-2 minors)
- Backend: no tautology checks in equation explanations ("Check: 22 = 22" — substitute into the x
  side only); no "50/100 = 50/100" in percent_change; off_by_one diagnosis prints a repeated
  equation once; export closes expired duels/exams/daily first; requests racing account deletion
  return 401, not 500 (map RowNotFound on the caller's user row to Unauthorized).
- Frontend: Catalan privacy block uses ’ everywhere (sweep the whole ca locale for straight
  apostrophes inside words, with a test); Galician "seguirán vendo-te" (privacy + profile hint);
  privacy seeBoard says friends still see you "in your friends list and friends leaderboard".
