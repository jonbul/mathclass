# Cycle 2 — QA fixes & polish

Branch `cycle-2-polish`. Every fix ships with a unit test that fails without it (see ops/MANAGER.md).

## Backend
1. **Explanations/content** (`generators.rs`, `curriculum.rs`): correct singular/plural in en/es/eu
   ("1 ten", "1 decena", Basque: "hamarreko 1" etc.); remove useless breakdowns like
   "90 × 3 = 90 × 3 + 0 × 3" (only show the tens/ones split when both parts are non-zero and it helps).
   Skill 4: ask for the **tens digit** ("What is the tens digit of 390?" / es / eu) — or ask how many
   tens in total, but wording and answer must agree. Skill 15: say "whole-number quotient (ignore
   the remainder)" in all 3 languages, or make questions divide exactly. Review all 15 skills'
   prompts/explanations in all languages for similar issues.
2. **JSON errors everywhere**: 405 method-not-allowed and any other framework-generated error
   (e.g. body too large 413 from axum) return the contract error JSON. Add `method_not_allowed` and
   `payload_too_large` codes to docs/API.md (Backend may edit the Error codes line of docs/API.md).
3. **No XP farming**: replaying a skill that already had 3 stars before this session gives
   XP = 2 per correct answer (no 3-star bonus). Document in docs/API.md (XP line).
   `finish` response unchanged in shape.
4. **Empty sessions**: finishing a session with 0 answered questions → stars 0, xp 0, does NOT
   count for `sessions_played` or the streak (still marks the session finished).

## Frontend
1. Change-password page: on `invalid_credentials` show "Current password is incorrect" (eu/es/en),
   not the login message.
2. `formatTime` (and any other time formatting) uses 24h (`hourCycle: 'h23'`) in all locales.
3. "+10 XP" feedback badge must not wrap on mobile; take XP per correct answer from the finish
   result rather than hard-coding where possible (keep the per-answer badge but hide it when the
   skill was already mastered — 3 stars in the curriculum — showing "+2 XP" instead).
4. Hide the "Press 1–4…" keyboard hint on touch (coarse pointer) devices.
5. Answer hint must match the keypad: show decimals with the locale separator ("3,5" for eu/es,
   "3.5" for en); keypad shows the matching decimal key; both `,` and `.` still accepted.
6. Leaving practice mid-session through header navigation also asks for confirmation (router guard).
7. Language picked before login: if the user explicitly switched language on this device before
   logging in, keep it and save it to the account (PATCH /api/me) instead of overwriting it.
8. nginx: add `Strict-Transport-Security: max-age=31536000` and a strict
   `Content-Security-Policy` (self only; allow inline styles only if Vue needs them), plus
   `X-Content-Type-Options: nosniff`, `Referrer-Policy: same-origin`. nginx: return JSON
   `{"error":"payload_too_large",...}` for 413 on `/api/`.
