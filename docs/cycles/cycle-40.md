# Cycle 40: Avatar & cosmetics (roadmap) and the 5-cycle deep regression

## Avatar
- Every player has a simple, original SVG avatar built from parts:
  - face or skin tone (6);
  - hair style (8) and hair colour (8);
  - eyes (5);
  - mouth (5);
  - accessory (none, glasses, hat, headphones, crown, star clip, …: 8 or more);
  - background colour or shape (8).
- New players get a random friendly default. Existing players get a deterministic default derived from their id, so nothing changes until they choose.
- An avatar editor on the Profile shows each part as a row of tappable swatches, with a live preview, Save and Randomise. It must be accessible: radio groups with labels in 5 languages and ≥44px targets.
- The avatar shows on:
  - the Profile;
  - the header button, small;
  - the leaderboards;
  - friends and friend requests;
  - duels (both players);
  - the teacher's class roster.
  - It replaces or sits beside the current initial or emoji, wherever one exists.
- Everything is original art: no copyrighted characters, nothing realistic, and inclusive skin tones.

## Unlockable cosmetics (no purchases)
- Some parts are locked and earned with progress:
  - the crown, after reaching 3 world medals;
  - the star clip, at a 7-day streak;
  - the headphones, after 10 badges;
  - special backgrounds for each completed world, or a "planet" background after finishing the matching world;
  - a gold frame at level 10.
- The rules are server-side. Locked parts show a lock and their condition ("Finish 3 worlds"). Each unlock produces a one-time "New look unlocked!" toast after the session that earned it.
- No currency and no purchases.

## API
Document it first in docs/API.md.
- `/api/auth/me` and the other user objects that show avatars (leaderboard rows, friends, duel players, class roster) gain `avatar: {face, hair, hair_color, eyes, mouth, accessory, background, frame}`, or null meaning the default.
- `PATCH /api/me` accepts `avatar`. The server validates every part exists and is unlocked for that user; otherwise it returns 400 `validation_error`.
- `GET /api/me/avatar-parts` returns the catalogue with locked or unlocked state and conditions, or that information is folded into /me.
- Session finish gains `new_cosmetics: [part ids]`.
- Export includes the avatar. Delete removes it. Migration 0018.
- Privacy: an avatar is a cosmetic choice and is not personal data beyond that; it is safe to show to friends and classmates.

## Deep regression (every 5th cycle, Sonnet)
- Re-solve the maths across all 90 skills.
- Anti-farming checks.
- Privacy: export, delete, leaderboard visibility and class privacy.
- Concurrency: double finish, race on weekly goals and shields.
- Rate limits.
- Release logs.
- Report to the Manager. Any bug found is fixed in this cycle, or in a hotfix if it is serious.

## Tests
- **Backend:**
  - validation, including locked parts and unknown parts;
  - unlock conditions, with exactly one toast for each unlock;
  - the default is deterministic;
  - every user payload carries the avatar;
  - export and delete.
- **Frontend:**
  - an avatar renderer snapshot for each part;
  - the editor: keyboard use, save, randomise, locked parts;
  - the avatar appears in every place listed;
  - i18n.
- **e2e:** edit and save the avatar; it is visible on the leaderboard or friends; a locked part cannot be chosen. Run axe on the editor.
