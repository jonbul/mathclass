# Cycle 51 contract: Live Match

Errors use the API's usual JSON. All endpoints need a session (temporary-password rule included).
`code`: 6 characters from `ABCDEFGHJKMNPQRSTUVWXYZ23456789`, case-insensitive on input. Link: `/live/<CODE>`.

Details settled while building (backend, 2026-12-25) are marked **[B]**; the full reference is
`docs/API.md` "Live Match".

## REST
- `GET /api/live/topics` → `{ "skill_ids": [..] }`: skills whose generator gives enough allowed question types.
  Names/worlds come from the curriculum the client already has.
- `GET /api/live/mine` → `{ "code": "ABC234" | null }`: room where I'm host or player and that is still open.
- `POST /api/live` `{ "skill_ids":[1..5 distinct], "questions":5|10|15|20, "pace":"quick|normal|notebook",
  "host_plays":true }` → 201 `{ "code" }`. 400 `validation_error`; 409 `live_room_open` with `code` if I host an open room.
- `GET /api/live/{code}` → `{ code, host:{name,avatar}, phase, players, max_players:30, skill_ids, questions, pace,
  can_join, reason }`; `reason`: null | `started` | `full` | `locked` | `removed`. Unknown/closed → 404.
  Code lookups and socket opens are limited per user (60 / 60 s, `RATE_LIMIT_LIVE_JOIN`); creation 20 / 3600 s
  (`RATE_LIMIT_LIVE_CREATE`).
- `GET /api/health` gains `live_matches`: number of matches being played (not lobbies or results).

## WebSocket `GET /api/live/{code}/ws`
Session cookie; `Origin` must match the request host (403 otherwise). Connecting joins the room (or returns to
it). A second connection of the same user replaces the first (close 4001). Text JSON only, client messages ≤ 1 KiB,
about 10 per second at most. Server pings every 20 s and drops a silent connection after 45 s.
Close codes: 4001 replaced, 4003 removed, 4004 not found or closed, 4005 started, 4006 full, 4007 locked,
4008 too many messages, 4010 session no longer valid, 4000 room closed. The client reconnects by itself (0.5 s growing to 5 s)
on any other close, never on 400x.

### Server → client
`state`: full personal snapshot, sent on connect and at every phase or lobby change. The client only draws the last one.
```json
{ "type":"state", "code":"ABC234", "phase":"lobby|countdown|question|reveal|sudden_intro|results",
  "me": { "id":3, "host":true, "plays":true, "score":8, "position":2, "tries_left":3, "done":false,
          "correct":null, "points":null, "in_sudden_death":false },
  "settings": { "skill_ids":[4,9], "questions":10, "pace":"normal", "host_plays":true },
  "locked": false, "max_players":30, "player_count":12, "connected_count":11,
  "players":[{"id":3,"name":"ane","avatar":{},"host":true,"connected":true,"plays":true}],
  "topics":[{"skill_id":4,"new_to_me":true,"new_to":5}],
  "round":4, "sudden_death":false, "sudden_round":null, "ends_in_ms":41200,
  "question":{}, "answered":7, "answering":12,
  "answer":null, "explanation":null, "round_first":null,
  "top":[{"id":3,"name":"ane","avatar":{},"score":8,"position":1}],
  "winners":[3], "expires_in_ms":1700000 }
```
- `id`s are room member numbers, not user ids. `players` in `lobby` and `results` for everyone, and always
  for the host (needed to remove somebody); otherwise `null`. It never carries scores.
- `question`: same shape as practice (`QuestionOut`, all languages), in `question` and `reveal`. `answer`, `explanation`,
  `round_first` (`{id,name}` of the first correct) only in `reveal`. `new_to` only for the host.
- `top` has at most positions 1–3 (shared places: at most 5 entries, plus `top_more` = how many more); from round 1
  on; players with 0 points are not listed. `position` is null for a host-only member and before anyone has scored.
- Fields that don't apply to the phase are `null`.

`progress` `{answered, answering, ends_in_ms}` during a question (time changes after the first correct answer).
`answer_result` `{round, correct, tries_left}` only to its author (points come with the `reveal` state). `invalid_answer` `{round}`: no try used.
`reaction` `{id, name, reaction}`. `error` `{code}` for refused actions (`not_host`, `not_enough_players`, `bad_message`…).

### Client → server
`answer {round, answer, elapsed_ms}` · `start` · `lock {locked}` · `remove {id}` · `end` (host ends the match: results with the
points so far, no sudden death) · `again` (results → lobby) · `settings {skill_ids, questions, pace, host_plays}`
(host, lobby) · `reaction {reaction}` (lobby, reveal, results; 1 per second) · `leave`.
In sudden death `round` keeps counting. Late or repeated answers are ignored without an error.

**[B]** `leave` is answered with close 4000. 1013 = the client read too slowly (it reconnects). A
message over 1 KiB or binary → `error` `bad_message`. Other `error` codes: `wrong_phase`, `room_full`,
`invalid_settings`, `unknown_player`, `internal`. 429 `live_busy` on creation when there are 200 rooms.
A missing `Origin` is also 403; no session is 401, before the upgrade (a browser sees 1006).
**[B]** `tries_left` is null for who doesn't answer this round and outside `question`/`reveal`; `round` is null in
the lobby; `answered`/`answering` also in `reveal`; `expires_in_ms` in `lobby` and `results` (results close
after 30 min too). During a match only the host gets a `state` when somebody connects or drops.
**[B]** A host who only hosts doesn't count among the 30 nor in `player_count`/`connected_count`. In a full lobby
somebody new takes the place of the player disconnected longest. Who leaves during a match is out of the
ranking unless they return before it ends.

## Timing
**[B]** The countdown comes before every question, also in sudden death (after `sudden_intro`).
Countdown 3 s, reveal 4 s, sudden_intro 4 s. A dropped player counts as connected for 5 s. At sudden death, if only
one tied player is connected, wait up to 15 s for the others, then that player wins.

**[B]** The 2 minutes with everybody gone close matches and results; an empty lobby waits its 30 minutes.

## Answer time
**[B]** "Question sent" is the start of the question for everybody, also for who connects in the middle of it.
`elapsed_ms`: whole ms on the client's monotonic clock (`performance.now()`) from the question being drawn to sending. It
continues, not restarts, after a reconnect or reload in the same round (then use the server's `ends_in_ms`).
The server measures each connection's round trip with its pings (one at connect, one at each countdown, then every 20 s; median
of the last 5) and keeps `server_ms` = arrival − question sent. Effective time = `elapsed_ms` clamped to
[`server_ms` − allowance, `server_ms`], allowance = min(round trip + 150 ms, 1500 ms). Missing or invalid `elapsed_ms` →
`server_ms`. Equal times: arrival order. A client can delay its pongs, so the 1500 ms cap is the real bound.
Points are given at the end of the round by effective time. An answer arriving up to 1500 ms after the time ran out
counts if its effective time is within it; the round waits that long only while a connected player hasn't finished.
Sudden death: after the first correct answer wait 1500 ms (or until all have finished), then the lowest effective time wins.

## Server
One task per room owns its state (pure state machine + injected clock), rooms in memory, per-connection bounded
queues: a slow client is dropped, never waited for. No DB work while judging answers. At most 200 rooms.
Session validity is checked again every 60 s. Finished matches are saved in migration `0021_live_matches.sql`: `live_matches`
and `live_match_players` (score, position; deleted with the account; included in the data export).
On shutdown the sockets are closed so the API stops promptly.
`ops/deploy.sh release`: after the build and just before replacing containers, if release health says
`live_matches` > 0 wait up to 15 min, then stop with a clear message; `FORCE_LIVE=1` skips it. A missing field means 0.
The web container's `/api/live/*/ws` needs its own nginx location with Upgrade headers and a longer read timeout.
