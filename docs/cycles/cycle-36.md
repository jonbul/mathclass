# Cycle 36 — Weekly goals & streak shields (roadmap)

Goal: give players a small, self-chosen weekly target and a gentle safety net for their streak.

## Weekly goal
- A player picks a weekly goal on Learn, from a short set of choices:
  - **sessions**: 3, 5 or 7 finished practice sessions per week;
  - **stars**: 5, 10 or 20 new stars per week;
  - or "no goal".
  - New players have no goal; a dismissible prompt suggests "3 sessions".
- The week is Monday to Sunday in the player's own timezone. Use the same day logic as the existing streak (`last_active_date`). If the streak uses UTC, use UTC and document it.
- What counts is exactly what already counts for the practice streak: practice sessions and the daily challenge. Exams, lessons and duels follow the same rules as `streak_days`, as documented in docs/API.md. Stars count only when stars actually rise; no farming.
- Progress shows on Learn as a compact ring or bar with "3/5 sessions this week" above the planets and the map. Tapping it opens a small sheet to change the goal. A change applies from now on; progress already made this week stays.
- Reaching the goal:
  - a celebration, a one-time toast or confetti, which respects reduced motion;
  - a +XP bonus once per week (suggested 30 XP); it counts for the level, but follow the existing rules for leaderboard XP and document the decision;
  - **one streak shield** (max 2 held).
- History: the last 8 weeks (goal, progress, reached) on the Profile as a tiny row of dots or bars.

## Streak shield
- A shield protects the streak for exactly one missed day. It is used automatically: when the streak would break because of a single missed day, a shield is spent instead and the streak continues. Two missed days in a row need two shields.
- The player sees shields held (🛡 x N) next to the streak. When a shield is spent, show a one-time notice: "Your shield saved your N-day streak".
- Server-side and race-safe: no double-spend, no farming. Existing streak badges and friends' streak display keep working.

## API
Document everything in docs/API.md first.
- `GET /api/me` gains:
  - `weekly_goal: {kind:'sessions'|'stars', target:int} | null`;
  - `weekly_progress: {week_start:'YYYY-MM-DD', value:int, reached:bool}`;
  - `streak_shields:int`;
  - `shield_used_notice` (null, or the count of streak days saved, until acknowledged).
- `PATCH /api/me` accepts `weekly_goal` (validated, null = none). Add an endpoint to acknowledge the notice, or reuse the existing pattern.
- `GET /api/me/weekly-history` returns the last 8 weeks, or include it in the profile.
- Session-finish responses gain `weekly_progress` and `weekly_goal_reached_now:bool`, plus `shield_earned:bool`.
- The account export includes goals, weekly history and shields; account deletion removes them.
- New migration 0017.

## UI
- 5 languages (en, es, eu, ca, gl; Catalan ’).
- Accessible: the ring has a text equivalent, focus is visible, tap targets are ≥44px, there is no sideways scroll at 320px, and light and dark themes are covered.
- Do not clutter the Learn page. The widget must sit nicely with the daily challenge card, the assigned strip and the planets auto-scroll from cycle 34: the current planet must stay in view after load.

## Tests
- Backend:
  - week boundaries;
  - what counts and what doesn't;
  - goal reached exactly once per week, including racing finishes;
  - shield earn, cap and spend: one miss uses one shield, and two misses with one shield breaks the streak;
  - export and delete.
- Frontend: vitest for the widget, the sheet, the toast, the shield display and the notice, plus i18n completeness.
- e2e: set a goal, finish sessions, and the goal is reached with the bonus once. Add the new seed roles if needed.
