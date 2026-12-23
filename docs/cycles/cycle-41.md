# Cycle 41: Offline practice (roadmap)

Goal: a player can keep practising with no connection, for example on a bus or in a classroom with bad Wi-Fi, and the results sync later. All anti-farming rules still hold.

## Offline pack
- While online, the app (PWA and Android app) downloads an **offline pack** in the background.
  - For the player's current skill and their next 2 unlocked skills, it holds up to 3 sessions' worth of questions each, using the normal session rules (difficulty spread, no repeats).
  - The pack is per user, stored in IndexedDB, and refreshed after each online session or once a day.
  - Cap: about 200 KB. Figures are already JSON.
- New `POST /api/offline/pack` returns signed, server-issued sessions: `{pack_id, expires_at (7 days), sessions: [{offline_session_id, skill_id, questions:[...], signature}]}`.
  - **Answers are NOT included.** Offline sessions are graded when they sync. While offline, the player sees "Answer saved" after each question. The full review (right or wrong and the correct answers) appears after sync.
  - Interactive questions work the same way. Their answers are stored locally.

## Offline UX
- When offline is detected (navigator.onLine plus failed fetches), Learn shows an "Offline" banner and offers "Practise offline" for the skills in the pack. Locked or un-packed skills are disabled, with an explanation.
- Play an offline session: same UI, no lesson fetches unless cached, and no immediate correct/wrong feedback. Finish shows "Saved. We'll check your answers when you're back online."
- On reconnect, sync automatically: `POST /api/offline/sync` with `{pack_id, results:[{offline_session_id, answers:[...], started_at, finished_at}]}`. Then show a summary toast and the review: "You got 8/10 in Fractions — 2 stars!".
- A settings toggle lets the player turn off the offline pack, for example to save storage.

## Anti-farming and integrity (server)
- Each offline session can be synced **once**: unique offline_session_id, signature checked, not expired, and it belongs to the user.
- Grading uses the stored server questions, never client data.
- Timing sanity: finished_at must be at or after started_at; the duration must be plausible (≥ the existing minimum per question); it must fall within the pack's validity window; no future timestamps.
- Stars, XP, the streak and weekly goals are credited as if the session finished at `finished_at`, if that is plausible and within the last 7 days; otherwise at the sync time. Document the streak behaviour exactly: offline days do count for the streak, if they are valid.
- Rewards follow the normal practice rules (no extra XP). Mistakes from offline sessions go into "Fix my mistakes".
- The rate limit applies to pack requests.
- If the skill's progress changed meanwhile (e.g. the player already played it online), it is still graded normally. A replay is a replay.

## Tests
- **Backend:**
  - the pack contents carry no answers;
  - the signature is checked, and tampered sessions are rejected;
  - double sync is rejected, and a concurrent double sync credits once;
  - expired, foreign-user and implausible-timing sessions are rejected;
  - grading is correct;
  - the streak counts the offline day;
  - weekly goals and shields are credited;
  - export and delete.
- **Frontend:**
  - the IndexedDB pack store;
  - the offline detection;
  - an offline session with no feedback;
  - the sync queue and retries;
  - the summary;
  - the toggle;
  - i18n in 5 languages.
- **e2e:** download the pack, go offline (`context.setOffline(true)`), play a session, go online, and check the sync, the stars and XP, and that the review appears. Run axe on the offline banner.
