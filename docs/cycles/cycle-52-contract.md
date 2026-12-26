# Cycle 52 contract (changes to cycle 51)

## Settings
`guests: bool` (default false when missing) in `POST /api/live` and in `settings` of `state` and preview. The `settings` action can't
change it (`invalid_settings` if it differs; missing = unchanged).

## Without a session
- `GET /api/live/{code}`: open guest room → 200 as with a session; a room without guests, unknown, closed or malformed
  → the same 401 `unauthorized`. With a session nothing changes. In guest rooms `host` is `{ "name": "P1", "avatar": null }`.
- `POST /api/live/{code}/guest` (empty JSON body, same-origin checked like the socket) → 201 `{ "code" }` and the cookie `mc_guest`: random
  256-bit token, `HttpOnly; Secure; SameSite=Lax; Path=/api/live; Max-Age=14400`. The server keeps only its hash, in the
  room, in memory. An existing valid token of the same room is kept (200). 401 as above; 409 `live_not_joinable` with `reason`
  (`started|full|locked|removed`). With a session: 409 `already_logged_in`.
- `GET /api/live/{code}/ws`: a valid session wins; otherwise `mc_guest` valid for this room, only if it has guests on. The socket creates
  the member, as in cycle 51 (a token without a connection takes no place; at most 60 unused tokens per room, unused ones expire after 2 min).
- Logging in or registering clears nothing, but the session wins from then on. No other endpoint accepts `mc_guest`.
- Limits per IP (a class shares one): previews without a session 120/60 s (`RATE_LIMIT_LIVE_GUEST_LOOKUP`), tokens 90/600 s
  (`RATE_LIMIT_LIVE_GUEST_JOIN`); socket opens per guest token as per user in cycle 51.
- `POST /api/live` answers as before. `GET /api/live/mine` stays for accounts only.

## Messages
In a guest room every `name` is `P<n>` and every `avatar` is null (the client draws a neutral one from the number), and `players`
entries, for the host only, have `guest: bool`. `me` gains `name` and `guest` in all rooms. `id` remains the member number; `n` = `id`.
`topics.new_to` doesn't count guests, and `new_to_me` is false for them. `me.host` is never true for a guest.
With nobody to take over, `state` has `host_away: true` (lobby and results tell people to wait).

## Android
`/.well-known/assetlinks.json` served by the web container (static, `application/json`, no redirect): package
`net.ddns.jonbul.mathclass`, `delegate_permission/common.handle_all_urls`, SHA-256 of the certificate of the published APK.
Manifest: `autoVerify` intent filter, https, host `mathclass.jaes.app`, path prefix `/live/`.
