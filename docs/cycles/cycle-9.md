# Cycle 9 — Dark mode & themed world maps (user suggestions #1, #2)

Branch `cycle-9-dark-themes`. All text in en, es, eu, ca, gl. Unit tests for everything.
Additive migrations only. Backend writes the contract into docs/API.md FIRST.

## Backend (small)
- `User` gains `theme: "system"|"light"|"dark"` (default `system`); `PATCH /api/me` accepts it
  (anything else → 400).
- Friends: the "20 pending outgoing" limit returns its own error code `too_many_pending` (429)
  instead of `rate_limited`, so the UI can say "cancel a sent request" rather than "wait".
  Document it.

## Frontend
### Dark mode (suggestion #1)
- Theme switcher (System / Light / Dark) in the header menu and profile; default follows
  `prefers-color-scheme`. Persist in localStorage, and on the account via `PATCH /api/me` when
  logged in (account value wins on login, like locale). No flash of the wrong theme on load
  (set the theme class before first paint — CSP-safe: no inline script; use a tiny external
  script loaded first or a CSS-only `prefers-color-scheme` default).
- Every screen readable in dark: map, practice (keypad, feedback colours), MathText (fractions,
  roots, bars), lessons, dialogs, badges SVGs, leaderboard, friends, /claude, offline page,
  Android status/nav bar colour (theme-color meta per scheme). WCAG AA contrast checked by a test
  over the colour tokens (compute contrast ratios for text/background pairs in both themes).
### Themed world maps (suggestion #2)
- Each of the 6 worlds is its own illustrated "map" matching its topic, drawn with original inline
  SVG/CSS (no external assets, no inline style attributes): e.g. Numbers → meadow with counting
  stones; Addition & subtraction → river with bridges; Multiplication & division → orchard rows /
  grid fields; Fractions & decimals → pizza/bakery town or sliced landscape; Percentages & ratios →
  market with scales; Integers & powers → mountain above/below sea level with a power tower.
  Background scenery, themed path style and node decorations; world header banner. Light and dark
  variants. Unknown future worlds fall back to a generic themed map.
- Performance: SVGs lightweight (inline or hashed assets, total added JS+CSS+SVG < 150 KB gzipped),
  smooth scroll on low-end phones (no heavy filters), respects prefers-reduced-motion (gentle
  ambient animations only when allowed).
- Accessibility: decorations are aria-hidden; node labels/contrast unchanged or better.
### Cycle-8 leftovers
- `too_many_pending` → "You already have 20 sent requests waiting. Cancel one to send another."
  (5 langs); stale request (404 on accept/decline/cancel) → "This request is no longer available."
