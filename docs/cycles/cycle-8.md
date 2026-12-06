# Cycle 8 — Friends & Android APK

Branch `cycle-8-friends-android`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. **Never any chat or free text between users** — friends only see each
other's username, level, XP, weekly XP, streak, stars and badges count.

## Backend — Friends (contract into docs/API.md FIRST)
- `POST /api/friends/requests` `{username}` → 201 request (case-insensitive lookup; errors:
  not_found, cannot add yourself, already friends, request already pending (either direction — if
  the other user already sent one, accept it instead and return the friendship), max 20 pending
  outgoing → 429). Admins can be added like anyone.
- `GET /api/friends/requests` → `{"incoming":[{id,username,level,created_at}],
  "outgoing":[{id,username,created_at}]}`.
- `POST /api/friends/requests/{id}/accept`, `POST /api/friends/requests/{id}/decline` (recipient
  only), `DELETE /api/friends/requests/{id}` (sender cancels).
- `GET /api/friends` → `[{username, level, xp, weekly_xp, streak_days, stars_total,
  badges_count, last_active_date|null, since}]` sorted by weekly_xp desc.
- `DELETE /api/friends/{username}` removes the friendship (both sides).
- `GET /api/leaderboard?period=week|all&scope=friends` → same shape as global, including me
  (friends + yourself; privacy flag does NOT hide you from friends).
- `User` (auth/me) gains `incoming_friend_requests: number` for a nav badge.
- Rate-limit request creation (e.g. 30/hour per user). No user search/listing endpoint — you must
  know the exact username.

## Frontend — Friends
- `/friends` page: add-by-username form, incoming requests (accept/decline), outgoing (cancel),
  friends list with their stats cards, remove friend (confirm). Nav entry with incoming badge
  (bottom bar at 390px — keep it ≤5 items: e.g. move Badges into Profile or use a "More" item).
- Leaderboard gets a "Friends" scope toggle (Week/All time × Global/Friends).

## Frontend — Android APK (Capacitor WebView shell)
- Capacitor (latest stable) in `frontend/`, app id `net.ddns.jonbul.mathclass`, name "MathClass",
  `server.url = "https://jonbul.ddns.net:10000"` (loads the live site → web updates need no new
  APK), splash/background colour from the app theme, original app icon (generate PNGs from an SVG
  you design; no external assets), back button navigates history, external links open outside.
  Offline: a small bundled fallback page "No connection — try again" in 5 languages (detect
  navigator language).
- GitHub Actions workflow `.github/workflows/android.yml`: on push to `main` → build a **signed
  release APK** with secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`,
  `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD` (Manager creates them), versionCode = run number,
  versionName = `1.0.<run>`; publish a GitHub Release tagged `apk-<run>` with `mathclass.apk`
  attached, and keep a moving release `latest-apk` (same asset name) for a stable download URL:
  `https://github.com/jonbul/mathclass/releases/download/latest-apk/mathclass.apk`. If secrets are
  missing, fall back to a debug-signed APK and say so in the release notes.
- Web: a "Get the Android app" link (profile/footer) to that URL, hidden inside the app itself
  (detect Capacitor).
- Do not build the APK locally (no Android SDK on the server); validate the workflow with
  `actionlint` via Docker and make sure `npx cap sync android` works in a node container.
