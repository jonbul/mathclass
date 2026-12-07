# Cycle 19 — Suggestion status "applied" (suggestion #9)

Branch `cycle-19-applied`. All text in en, es, eu, ca, gl. Unit tests for everything.

Suggestion #9 (owner): "En las sugerencias, además de notificar si ha sido aceptada, también si ha
sido aplicada."

## Backend
- Migration 0013 (additive, data preserved): allow status `applied` (replace the CHECK constraint to
  include it); add `applied_at timestamptz NULL`, `applied_version text NULL`. If there is no
  author-notification tracking yet, add `author_notified_status text NULL` (the last status the
  author has seen) — or reuse whatever mechanism already notifies accepted/rejected.
- Only an `accepted` suggestion can become `applied` (409 otherwise); applied is final.
  Admin endpoint (admin-only, CSRF/same rules as the other admin endpoints), e.g.
  `POST /api/admin/suggestions/:id/applied {version?: string ≤ 40 chars}`; version defaults to the
  running build version. Idempotent-safe (second call → 409 or no-op, document).
- The author's suggestions list shows status `applied` with `applied_at` and `applied_version`.
- Notification: the author sees each status change (accepted, rejected, applied) once on the next
  visit — e.g. `GET /api/me/suggestions/unseen` + `POST .../seen`, or a field in /api/me; pick the
  simplest, document in docs/API.md first. Never show other users' suggestions.
- Data export (`/api/me/export`) includes the new fields. Account deletion still works (existing
  CASCADE). Admin stats/`/claude` lists count applied separately.
- Tests: transitions (pending→applied 409, rejected→applied 409, accepted→applied ok, applied→applied),
  admin-only (403 for players, 401 anonymous), version validation, unseen/seen flow per user,
  export fields, migration keeps existing rows (status values unchanged).

## Frontend
- Suggestions page: a distinct "Applied ✓" badge (accessible colour in light/dark) with date
  (24 h/locale format) and "in version …" if present; accepted stays "Accepted — coming soon".
- On the next visit after a status change, a small dismissible notice (toast or card on /learn):
  applied → "Your suggestion is now in MathClass! 🎉" with a link to the suggestions page;
  accepted/rejected → short notice too (reuse existing if present). Shown once.
- /claude admin suggestions list: "Mark as applied" button on accepted suggestions (with optional
  version, defaulting to the current one), applied filter/count.
- Small fix from cycle 18 QA: `index.html` dark `theme-color` must match the manifest dark colour.
- Tests: badge states, notice shown once & dismiss → seen call, admin button visibility/flow,
  theme-color consistency test (index.html vs manifest), all 5 languages.

## Manager (ops)
After this ships, the release step marks suggestions applied when their plan ships, and the
already-shipped #1, #2, #3, #4, #6, #7, #8 are back-filled as applied (Manager does this, not a
migration, since ids differ per environment).
