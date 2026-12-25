# Cycle 51: Live Match (real-time game, first version)

Owner's idea, rules approved 2026-12-25. Names: en "Live Match", es "Partida en vivo", eu/ca/gl written natively.
API and WebSocket messages: `cycle-51-contract.md`.

## Rules
**Room.** 2 to **30** players, accounts only. Join by link, code or QR. The host chooses 1–5 topics, 5/10/15/20
questions (default 10), the pace, and whether to play or only host. The host's own locked topics may be chosen; the lobby
says which topics are new to you, and tells the host how many players have each one locked. The host can lock the
room, remove players (they can't return) and start with ≥ 2 connected players. One open room per host; it closes
30 minutes after creation if not started.

**Rounds.** 3-2-1 countdown, then the same question for everybody, each in their own language. Only choice and short
typed answers (integer, decimal, fraction, ratio, time); never point, matrix or interactive kinds. Correct answers
score 5, 3, 2, then 1 for everyone else, ordered by answer time (see "Answer time"). Tries: 3 typed, 1 choice; a malformed
answer costs no try. After the first correct answer the time left becomes at most the "after" time. The round ends
when every connected player has finished or time runs out; the answer is shown for 4 s.

| pace | question | after first correct |
|---|---|---|
| quick | 30 s | 10 s |
| normal (default) | 60 s | 20 s |
| notebook | 120 s | 40 s |

**Answer time (owner, 2026-12-25).** The order uses the time measured on the player's device, from the question being
drawn to the answer being sent, so a slow connection doesn't lose points. The server only believes it within what that
player's measured delay can explain, so a false time gains almost nothing. Points are therefore known when the round
ends: during the question a player sees "Correct!", and the points at the reveal.

**Tie for first place.** Only the tied players go on; the others watch. One try per question, the first correct answer
wins. After 5 questions without a winner they share the win. If the best score is 0 there is no sudden death and
no winner ("nobody scored this time", kind wording).

**End.** Everybody sees the top 3 (shared places allowed); each player sees their own position and points
privately. During the game: own points and position, and the current top 3. Nobody is ever shown as last, and other
players' lower positions are never sent to the client. "Play again" (host) returns the same group to the lobby.

**Connection.** Nobody new after the start. A player who loses the connection returns to the current round with their
points and tries. Someone absent never blocks a round. Host leaves, or is gone 30 s (5 min in the lobby): the longest-present connected
player becomes host. Everybody gone 2 minutes: the match closes.

**Safety.** No chat, only the fixed reactions of Duels. No XP, stars, streak, badges or leaderboard effect.
The correct answer never reaches a client before the round ends. Calculators and notebooks are fine: no wording
that calls them cheating.

## Not in this cycle
Guests, links that open the Android app, statistics, badges, "Lightning" mode. Keep the design ready for guests
(a player is a room member with a display name and avatar; don't spread `user_id` through the messages).

## Also
- Registrations per IP: default 10/60 s → 40/600 s (a class signing up from one Wi-Fi).
- `ops/deploy.sh release` must not cut a running match (see contract, health).

## Look
A new card on Home and an entry beside Duels; existing screens are not redesigned. Works at 320, 390, 412 px and
on a projector (host-only screen: big question, how many have answered, top 3), light and dark. Soft timer, no
flashing, reduced motion respected; time and results are announced to screen readers without noise; nothing told by
colour alone.

## Tests
Pure room state machine with injected time: scoring order by answer time, false times, tries, times, end of round, reconnect, host change, ties,
sudden death, shared win, zero scores, 30 players, removal. Real sockets: a full match with 30 clients, answers arriving
together, disconnects, wrong origin, no session. Nothing sent during a question contains the answer or lower
positions. Frontend: store/protocol, every phase, reconnect, five languages. E2E: a full match with 3 browsers.
