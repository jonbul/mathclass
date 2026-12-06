# Cycle 5 — Badges & leaderboards

Branch `cycle-5-badges-leaderboards`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only (release has real users). **No chat, no free text between users** — the
only user-visible identity of others is their username, level and numbers.

## Contract (Backend writes it into docs/API.md first, then implements)
### Badges
- Catalogue defined server-side (key, icon key, L10n title, L10n description, category). Initial set
  (~16): first_session, perfect_session (10/10), sessions_10/50/200, streak_3/7/30,
  stars_10/50/100, world_complete_<n> for worlds 1–6 (≥1 star on every skill), mastery_world_<n>
  optional (3 stars everywhere), level_5/10/20.
- `GET /api/badges` → `{"badges":[{key,icon,title,description,category,earned_at|null,
  progress:{current,target}|null}]}`.
- `finish` response gains `"new_badges": [Badge]` (awarded atomically in the finish transaction).
- Backfill: on startup, award badges already deserved by existing users (idempotent).
### Leaderboards
- XP history: new table of XP events (user, amount, created_at) written on every finish; backfill
  from existing finished sessions.
- `GET /api/leaderboard?period=week|all` → `{"period","week_start"?,"entries":[{rank,username,
  level,xp}],"me":{rank,xp}|null}` — top 50; week = ISO week, Monday 00:00 Europe/Madrid. Ties share
  rank (ordered by username after). Users with 0 XP in the period excluded.
- Privacy: user setting `show_on_leaderboard` (default true) in `User` and `PATCH /api/me`; hidden
  users are excluded from others' lists but still see their own `me` rank (computed as if listed).
- Admin accounts are excluded from leaderboards.

## Frontend
- Badges page (/badges) grid: earned (colour, date) vs locked (grey, progress bar). Original SVG/CSS
  icons, no external assets. Header/profile link with earned count.
- Results screen: celebrate `new_badges` (toast/modal, accessible, reduced-motion aware).
- Leaderboard page (/leaderboard): tabs Week / All time, highlight own row, own rank pinned when
  outside the top 50, countdown to week reset. Profile settings: "Show me on leaderboards" toggle.
- Nav works at 390px with the extra items (bottom tab bar or menu — keep it clean).

## Cycle-4 QA leftovers
- Backend: eu percent_of_number explanation "80 zenbakiaren % 10 hau da: 80 ÷ 10 = 8; beraz, % 90 hau
  da: 9 × 8 = 72"; ca "es sumen" (not "se sumen") everywhere; skill 96 explanation simplifies first
  (6/8 = 3/4 = 75/100 = 0.75); skill 99 notation clearer (e.g. "220 € + 25 % = ?" or a sentence);
  skill 102 equal case explanation "Same number" (5 langs); skill 91 prompt must not state the
  answer ("What fraction of the bar is shaded?") — the bar in `expression` carries the information.
- Frontend: localise `N%` in MathText (eu "% 10", es/ca/gl "10 %", en "10%"); shaded bars (■/□ runs) in MathText
  get an aria-label like "bar with 8 equal parts, 3 shaded" (5 langs); es `errors.username_taken` "ya está en uso".
