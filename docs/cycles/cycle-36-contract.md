# Cycle 36 — backend contract for the Frontend (weekly goals & streak shields)

Full contract: docs/API.md → "Weekly goals & streak shields (since cycle 36)". Summary:

## Types
```ts
type WeeklyGoal = { kind: 'sessions'; target: 3 | 5 | 7 } | { kind: 'stars'; target: 5 | 10 | 20 } | null
type WeeklyProgress = { week_start: string /* YYYY-MM-DD, Monday, UTC week */; value: number; reached: boolean }
```

## `User` (every `{user}` response: register, login, GET /api/auth/me, change-password, PATCH /api/me)
New fields, always present:
- `weekly_goal: WeeklyGoal` (null = no goal; new players have null → show the "3 sessions" prompt)
- `weekly_progress: WeeklyProgress` — `value` = progress of the goal's kind (sessions count, or
  stars risen this week); with no goal it is the sessions count
- `streak_shields: number` (0..2)
- `shield_used_notice: number | null` — N = streak days saved → show "Your shield saved your
  N-day streak" once, then call the ack endpoint

## Endpoints
- `PATCH /api/me` body may contain `weekly_goal`: omitted = unchanged, `null` = clear,
  `{kind, target}` with an allowed pair. Invalid → 400 `validation_error`.
  Response: `{user, weekly_goal_reached_now: boolean, shield_earned: boolean, weekly_bonus_xp: 0 | 30}`
  — the goal can be reached right away when the week's progress already meets the new target
  (then celebrate like after a finish).
- `POST /api/me/shield-notice/seen` (no body) → `{user}` with `shield_used_notice: null`. Idempotent.
- `GET /api/me/weekly-history` → `{weeks: [{week_start, goal: WeeklyGoal, value, reached}]}` —
  always 8 entries, oldest first, current week last.
- `POST /api/sessions/{id}/finish` (practice and mistakes) gains:
  `weekly_progress: WeeklyProgress`, `weekly_goal_reached_now: boolean`, `shield_earned: boolean`,
  `weekly_bonus_xp: 0 | 30`, `streak_shields: number` (after), `shields_spent: number` (0..2).
  `xp_gained` = session XP only; `total_xp`/`level`/`level_up` include the bonus.
  `streak_days` already accounts for spent shields. If `shields_spent > 0` the user's
  `shield_used_notice` is now set (refresh `/auth/me` or show the notice from it).

## Rules the UI may rely on
- Week = Monday–Sunday **UTC** (same day rule as the practice streak).
- Counts: practice and "Fix my mistakes" sessions with ≥1 answer (exactly the streak rule).
  The daily challenge, exams, lessons and duels do NOT count (they don't count for the streak
  either). Stars count only when a skill's best stars rise.
- Reached at most once per week; +30 XP (counts for level and leaderboards) and +1 shield (max 2;
  `shield_earned: false` when already at 2).
- Shields are spent automatically at the next counting finish, one per missed day; not enough
  shields → streak resets to 1 and no shield is spent.
- Export gains `weekly_goals: {goal, streak_shields, shield_used_notice, weeks: [...]}`; XP source
  `"weekly_goal"`.
