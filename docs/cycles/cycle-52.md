# Cycle 52: Live Match with guests, and links that open in the Android app

Second Live Match cycle (rules agreed with the owner 2026-12-25, go-ahead 2026-12-26). Read `cycle-51.md` and
`cycle-51-contract.md` first: everything there holds unless changed here. Contract: `cycle-52-contract.md`.

## Guests
- When creating a room the host may switch on **"Let people join without an account"**. Off by default. It is fixed for
  the life of the room, so nobody finds their name shown or hidden half-way.
- In such a room **everybody** appears as P1, P2, P3… with a neutral avatar: guests, players with an account and the
  host, to everybody, the host included. Nobody types a name. The server does it: real names and avatars of
  a guest room never leave it (preview, reactions, first answer, top, results, everything). Each player sees clearly which
  one they are ("You are P3"). The number is given on joining and never reused in the room.
- Someone without a session who opens the link of a guest room sees the preview and two choices: "Play as a guest"
  (one tap) or log in. Rooms without guests ask for login, as today. Someone logged in always plays with their account.
- A guest plays exactly like the others: same points, tries, answer time, reconnect, reload.
- A guest never hosts a room and never becomes host. If no player with an account is connected, the role waits; a running match goes on.
- Nothing about a guest is stored in the database, nor in the browser after the room, except the cookie below until it
  expires. After the match a soft invitation to create an account, never blocking.
- A removed guest can't return with the same cookie. Someone determined could clear it: the lobby reminds the host, next to
  the player list of a guest room, that the room can be locked once everybody is in.
- Same safety: no chat, fixed reactions, no XP.

## Links in the Android app
- `https://mathclass.jaes.app/live/<CODE>` opens in the installed app (verified App Link), cold or already running, straight on
  that room; without the app, the browser as today. Only `/live/…`, no other path. Needs the new APK, once.
- The app only accepts that host and a well-formed code; anything else in an intent is ignored.
- If a match is being played in the app, a tapped link must not throw the player out without asking (same rule as leaving).

## Also
- `count_to_20` and `special_angles` become choosable when they have enough different questions for the chosen length, or
  repeats are allowed as late as possible in the match: pick the simpler. Never the same question twice in a row, and
  never a repeat within 10 questions.

## Look
As cycle 51. Five languages, 320/390/412 px and the projector, light and dark, accessible. No existing screen redesigned.
The privacy page stays true: the guest cookie, what guests leave (nothing), and names hidden in guest rooms.

## Tests
Server: every message of a full guest match, serialised, contains no username, real avatar, user id or email; no-session
access gives nothing about rooms without guests (same answer as an unknown code); guest token of one room useless in
another and on every other endpoint; rate limits; host role; removal; rejoin; nothing in the database; an account's own
history and export still right. Sockets with guests and accounts mixed. Frontend: every new state. E2E: a host with an
account and two guests in clean browsers. Android: manifest, asset links and the intent check in unit tests.
