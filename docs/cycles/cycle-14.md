# Cycle 14 — Daily challenge (user suggestion #4)

Branch `cycle-14-daily-challenge`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST.
Suggestion: "Un reto diario con preguntas de diferentes tipos, basadas en el nivel del jugador".

## Rules
- One challenge per player per day (day = Europe/Madrid calendar day, same helper as the weekly
  leaderboard). 8 questions, mixed from skills the player has unlocked, weighted towards their
  level: mostly recent/weak skills (lowest stars, recently practised), a few review questions from
  mastered skills, and 1 "stretch" question from the next locked skill only if the player has ≥2
  stars on its predecessor... no — keep it simple and safe: only unlocked skills. Difficulty from
  the player's stars on each skill (0–1 star → easier positions, 3 stars → harder). A brand-new
  player gets world 1 questions.
- Questions generated once per day and stored (reloading/resuming gives the same set). 15-minute
  time limit once started; no lesson/Why?/hint during play; review with diagnoses at the end.
- Reward (no farming): completing gives a fixed bonus of 30 XP (+20 if ≥7/8), once per day,
  counted in weekly leaderboard XP like other XP. Does not change skill stars or best times.
  Daily-challenge streak (consecutive days completed, Madrid days) separate from the practice
  streak; badges `daily_3`, `daily_7`, `daily_30` ("On a roll", "Week warrior", "Monthly master").
- Admin may play (no leaderboard as usual).

## Frontend
- A "Daily challenge" card at the top of the Learn page: today's state (new / in progress with
  time left / done with score), daily streak flame, countdown to the next challenge (Madrid
  midnight). Header/nav dot when today's challenge is not done.
- Play screen reuses QuestionCard (exam style, "Daily challenge — 3/8", timer, no lesson/Why?).
  Result: score, XP earned, streak, review with diagnoses; friendly celebration.

## Cycle-13 leftovers (QA minors)
- Backend: `find_side` diagnoses the degrees/radians mistake; lesson 511 wording ("mixing up the
  sides gives the other acute angle, 90° − x"); no "4/5 = 4/5" repeats in trig explanations;
  es/eu/ca/gl lesson step decimals use the locale comma in prose (keep the documented notation for
  expressions only if the checker needs it — document); power-rule/integral prose uses x^n in a
  form MathText renders.
- Frontend: MathText renders symbolic exponents (x^n, x^(n − 1), x^(n + 1)) as superscripts; graph
  y-axis tick numbers get a halo/background so they never sit unreadably on the curve.
