# Cycle 33 — Classroom mode (roadmap)

Branch `cycle-33-classroom`. Roadmap idea promoted after World 16 (owner had no objection to the
default). All text in en, es, eu, ca, gl (Catalan ’). **No messaging or free text between users**
(only fixed, translated texts and the class name).

## Roles
- A user becomes a **teacher** when the admin grants it on /claude (admin-only) — new
  `is_teacher` flag (additive migration). A teacher keeps playing like any user.
- Any user can **join a class** with a join code (8 chars, unambiguous alphabet, case-insensitive),
  and leave it at any time. A user may be in at most 3 classes. Teachers can't join their own.

## Teacher features (new "My classes" page, only for teachers)
- Create a class (name 1–40 chars, profanity-free like usernames; max 10 classes per teacher),
  rename, regenerate the join code, archive (pupils leave automatically; data kept 30 days).
- Class view: pupils (username + avatar only), each with level, stars, last active date,
  current world, sessions this week, and **weak skills** (lowest accuracy over the last 30 days
  from existing session data, min 10 answers). Sortable; nothing else of the pupil (no email,
  friends, duels, suggestions).
- Per-skill overview: for each skill of a chosen world, how many pupils have 0/1/2/3 stars and
  the class accuracy.
- **Assignments**: pick a skill (or a world's skip exam) and an optional due date; pupils see it.
  Status per pupil: not started / in progress / done (done = the skill reached ≥2 stars, or the
  exam passed, after the assignment was created). Max 20 open assignments per class.
- Remove a pupil from the class.

## Pupil side
- Profile → "Classes": join with code, see joined classes (name + teacher username), leave.
- Learn page: an "Assigned" strip at the top with open assignments (skill + due date, done
  ticks), tapping opens the skill / exam. Badge "Homework hero" for 10 assignments done.
- Privacy: joining shows exactly what the teacher can see (fixed text, 5 languages) and needs a
  confirm; the privacy page and data export/delete include class membership and assignments.
  Account delete removes memberships; leaving a class hides the pupil from it immediately.

## Rules
- Rate limits on join attempts (brute-force of codes), creation and assignment endpoints.
- Every teacher endpoint checks the class belongs to the caller; pupil data only for members.
- Leaderboards unchanged (a class leaderboard is out of scope).

## Docs / tests
- Backend writes docs/API.md FIRST (all endpoints, errors, limits), unit tests for every rule
  (ownership, limits, code brute-force, privacy, assignment status), additive migrations only.
- Frontend: views, 5 locales, a11y, 320–1280 layouts, vitest for all flows.
- e2e: @full teacher creates class → pupil joins → assignment → pupil completes → status done;
  @deep authz (non-member / non-teacher access → 403/404), rate limits.
