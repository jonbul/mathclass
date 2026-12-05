# Cycle 1 — Foundation

Branch `cycle-1-foundation`. Contract: `docs/API.md` (implement all of it). Deployment:
`deploy/docker-compose.yml` builds `backend/` (Dockerfile, serves :8080) and `frontend/`
(Dockerfile, nginx on :443 with `/ssl/fullchain.pem` + `/ssl/privkey.pem`, proxies `/api/` to
`http://api:8080`). QA URL: https://jonbul.ddns.net:10010 (also https://localhost:10010 with -k).

## Backend (`backend/`)
- Rust stable, Axum, Tokio, SQLx (Postgres, **runtime queries — no compile-time `query!` macros**,
  embedded migrations via `sqlx::migrate!`), argon2 password hashing, tracing.
- Multi-stage Dockerfile (rust:1-bookworm builder with dependency caching → debian:bookworm-slim
  runtime, non-root friendly: container runs as uid 1000).
- Startup: run migrations, seed curriculum (idempotent upsert by key), seed admin from
  `ADMIN_USERNAME/ADMIN_EMAIL/ADMIN_INITIAL_PASSWORD` if that username doesn't exist
  (`is_admin=true, must_change_password=true`).
- Curriculum content: worlds 1–3 (numbers, addition & subtraction, multiplication & division),
  4–5 skills each, trilingual titles/descriptions/prompts (en/es/eu — real Basque, e.g.
  "Batuketa", "Kenketa", "Biderketa", "Zatiketa"). Question generators per skill with
  increasing difficulty; mix numeric and multiple choice.
- Session expiry 30 days; basic login rate limit (in-memory, per IP+login, e.g. 10/min).
- Unit tests for answer parsing/comparison, stars/XP/level, unlock rules.

## Frontend (`frontend/`)
- Vue 3 + Vite + TypeScript + Vue Router + Pinia + vue-i18n (eu, es, en; detect browser
  language, switcher in header, persist via `PATCH /api/me` when logged in and localStorage).
- Pages: landing (/), login, register, forced change-password (route guard when
  `must_change_password`), world map (/learn) showing worlds/skills with lock state and stars,
  practice (/practice/:skillId) — one question at a time, numeric keypad-friendly input,
  instant feedback, progress bar, results screen with stars/XP/level-up animation,
  profile (/profile) with stats, and **/claude** (admin only; others get redirected).
- /claude page: current state & cycle, current task, the 4 agents with state/task/updated time,
  plans list (by status), history timeline, and a control: "Stop after current cycle" / "Resume"
  with confirmation. Auto-refresh every 15 s.
- Look: playful but clean, mobile-first, accessible (contrast, focus states, keyboard), works
  well on phones (later wrapped as Android WebView). No external CDNs (self-contained build).
- Multi-stage Dockerfile: node:22-alpine build → nginx:alpine with `nginx.conf` (443 ssl, SPA
  fallback, gzip, cache headers for hashed assets, `/api/` proxy).

## Out of scope this cycle
Badges, leaderboards, friends, Android, email. Never any chat.
