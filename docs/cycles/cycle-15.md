# Cycle 15 — Privacy & polish (deep-audit cycle)

Branch `cycle-15-privacy-polish`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only (deleting a user's rows is data deletion, not a schema change).
Backend writes the contract into docs/API.md FIRST. This is a 5th cycle: QA round 1 is a deep
Opus audit of this cycle AND of the whole app.

## Backend
1. **Delete my account** (`DELETE /api/me`, body `{password, confirm: "<username>"}`): verifies the
   password; removes the user and ALL their data (sessions, progress, answers, xp events, badges,
   friendships and requests in both directions, duels (opponent keeps a "deleted player" placeholder
   result? → simpler and safer: cancel/delete the user's duels; opponent's head-to-head stats drop
   them), exams, daily challenges, suggestions (keep text anonymised? → delete), login sessions).
   The admin account cannot delete itself (`admin_cannot_delete` 403). Rate limited. After deletion
   the cookie is cleared and the username/email become free. Test with a DB-free unit test of the
   statement list + a check that every table with a user reference is covered (fail if a new table
   referencing users is not handled).
2. **Download my data** (`GET /api/me/export`): JSON with profile (no password hash), progress,
   badges, sessions summary, xp history, friends (usernames only), duels (own data + opponent
   username/score only after finished), exams, daily challenges, suggestions. `Content-Disposition:
   attachment`. Never other users' private data.
3. **Decimal commas in practice text**: explanations and diagnoses in es/eu/ca/gl show decimals with
   a comma in prose (answers/expressions keep the documented formats; checker unchanged).
4. Leftovers: lesson 374 "side^3" → one-letter base or "³"; skill 94 equal-fraction explanations
   without "2/4 = 2/4" repeats.

## Frontend
1. Profile → "Your data" section: **Download my data** (saves the JSON file), **Delete my account**
   (danger zone: explains what is deleted, asks for password and typing the username, final
   confirmation; on success logs out and shows a goodbye page). Not shown for admin.
2. Streak flame: day number readable at every tier (halo/pill, shrink for 3 digits).
3. Privacy note page (`/privacy`, linked from footer/profile/register): what we store (email,
   username, progress), no ads, no tracking, no chat, how to export/delete. 5 languages.
