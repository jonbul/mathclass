# Cycle 52 contract (changes to cycle 51)

## Settings
`guests: bool` (default false when missing) in `POST /api/live` and in `settings` of `state` and preview. The `settings` action can't
change it (`invalid_settings` if it differs; missing = unchanged).

## Without a session
- `GET /api/live/{code}`: open guest room → 200 as with a session; a room without guests, unknown, closed or malformed
  → the same 401 `unauthorized`. With a session nothing changes. In guest rooms `host` is `{ "name": "P1", "avatar": null }`.
- `POST /api/live/{code}/guest` (empty JSON body, same-origin checked like the socket) → 201 `{ "code" }` and the cookie `mc_guest`: random
  256-bit token, `HttpOnly; Secure; SameSite=Lax; Path=/api/live/<CODE>; Max-Age=14400`. The server keeps only its hash, in the
  room, in memory. An existing valid token of the same room is kept (200). 401 as above; 409 `live_not_joinable` with `reason`
  (`started|full|locked|removed`). With a session: 409 `already_logged_in`.
- `GET /api/live/{code}/ws`: a valid session wins; otherwise `mc_guest` valid for this room, only if it has guests on. The socket creates
  the member, as in cycle 51 (a token without a connection takes no place; at most 60 unused tokens per room, unused ones expire after 2 min).
- Logging in or registering clears nothing, but the session wins from then on. No other endpoint accepts `mc_guest`.
- Limits per IP (a class shares one): previews without a session 120/60 s (`RATE_LIMIT_LIVE_GUEST_LOOKUP`), tokens 90/600 s
  (`RATE_LIMIT_LIVE_GUEST_JOIN`); socket opens per guest token as per user in cycle 51.
- `POST /api/live` answers as before. `GET /api/live/mine` stays for accounts only.

Details settled while building (backend, 2026-12-26) are marked **[B]**; the full reference is `docs/API.md` "Live Match".
- **[B]** Guests can't read the curriculum, so they get their topics' names: `skills: [{ "id":4, "key":"add_within_20",
  "world_key":"numbers", "title": L10n }]` in the preview without a session and in every `state` of a guest (null for accounts).
- **[B]** The preview without a session also reads `mc_guest`: `can_join`/`reason` are then this guest's (a member can return to a
  started room; `removed`).
- **[B]** `POST …/guest`: any body, or none, is accepted and ignored. 200 also sends the cookie again (4 more hours) and doesn't count for the
  limit. The 61st unused token replaces the oldest unused one. A missing or foreign `Origin` is 403.
- **[B]** The socket without a session and without a valid `mc_guest` for the room is 401 before the upgrade, also when the room closed
  meanwhile (a browser sees 1006): after a failed reconnect a guest's client asks `GET /api/live/{code}` again; 401 there = the room is gone.
- **[B]** Somebody who left the lobby, or lost their place in a full one, is unknown again: a token
  older than 2 minutes stops working then, and `POST …/guest` gives a new one (and a new number).
- **[B]** A pending password change still answers 403 `password_change_required` everywhere, never as a guest.

## Messages
In a guest room every `name` is `P<n>` and every `avatar` is null (the client draws a neutral one from the number), and `players`
entries, for the host only, have `guest: bool`. `me` gains `name` and `guest` in all rooms. `id` remains the member number; `n` = `id`.
`topics.new_to` doesn't count guests, and `new_to_me` is false for them. `me.host` is never true for a guest.
With nobody to take over, `state` has `host_away: true` (lobby and results tell people to wait).

- **[B]** `host_away` is true when no member with an account is present (5 s after the last one drops); in a match it reaches the players
  with the next phase. In rooms without guests it is always false. A host who leaves a lobby where no other account is connected closes the room (4000): nobody else could start it. A host who only lost the connection can return
  even if the room is locked.
- **[B]** `settings.guests` with another value than the room's: `error` `invalid_settings`, nothing changes.
- **[B]** Only players with an account are stored; their `position` is the real one, guests included, and `players` in the data export counts
  only accounts. A match without any player with an account stores nothing.

## Android
`/.well-known/assetlinks.json` served by the web container (static, `application/json`, no redirect): package
`net.ddns.jonbul.mathclass`, `delegate_permission/common.handle_all_urls`, SHA-256 of the certificate of the published APK.
Manifest: `autoVerify` intent filter, https, host `mathclass.jaes.app`, path prefix `/live/`.
- [B] `GET /api/live/{code}` has `member`: the caller (account or guest cookie) is in the room now, so a reload in the lobby goes straight back.
