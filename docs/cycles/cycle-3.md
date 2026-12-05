# Cycle 3 — Catalan (ca) & Galician (gl)

Branch `cycle-3-languages`. Supported locales become **en, es, eu, ca, gl**. Every fix/feature
ships with unit tests (ops/MANAGER.md). Translations must be genuine, natural Catalan and Galician
(standard IEC Catalan; RAG normative Galician) — not machine-literal Spanish.

## Contract changes (docs/API.md — Backend updates the doc)
- `L10n` = `{"en","es","eu","ca","gl"}` — all five always present.
- `locale` accepts `en|es|eu|ca|gl` on register and `PATCH /api/me`.

## Backend
1. L10n type with 5 fields; every curriculum title/description, every generated prompt and
   explanation (all 15 skills, singular/plural rules per language) in ca and gl.
2. Locale validation for the two new codes. Existing DB data unchanged (additive; if curriculum
   text is stored in DB, add columns/JSON keys additively and re-seed idempotently).
3. Tests: every L10n produced by curriculum + generators (many seeds, all skills) has 5 non-empty
   fields; ca/gl plural forms correct (e.g. "1 desena / 3 desenes", "1 decena / 3 decenas" gl).

## Frontend
1. `ca.ts` and `gl.ts` locale files with every key (typed against en, parity test covers 5).
2. Language switcher shows EU · ES · CA · GL · EN (must fit at 390px — use a compact dropdown/menu
   if 5 buttons don't fit); browser-language detection maps `ca*`/`gl*`; `<html lang>` updated.
3. Date/time/number formatting for ca/gl (24h, decimal comma), with a safe fallback if the browser
   lacks the locale data.
4. L10n display picks the current locale, fallback es → en.
5. QA leftover: browser back between two practice pages (/practice/2 → /practice/1) mid-session
   must ask for confirmation (`onBeforeRouteUpdate` or router-level guard). Test it.
6. nginx: assets send a single `Cache-Control: public, max-age=31536000, immutable` (no duplicate).
