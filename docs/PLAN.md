# MathClass — product plan

Gamified maths for everybody, from counting to calculus. UI in Basque (eu), Spanish (es), English (en),
Catalan (ca) and Galician (gl). Social features come later — **never any chat or free-text messaging between users**.

## Curriculum (worlds → skills)
1. **Numbers** — counting, comparing, place value, number line
2. **Addition & subtraction** — within 20, within 100, carrying/borrowing, mental maths
3. **Multiplication & division** — times tables, long multiplication, division with remainder
4. **Fractions & decimals** — equivalents, compare, add/sub, decimals ↔ fractions
5. **Percentages & ratios** — percent of, proportions, rule of three
6. **Integers & powers** — negatives, order of operations, powers, square roots
7. **Algebra I** — expressions, one-step & two-step equations
8. **Geometry** — perimeter, area, angles, Pythagoras
9. **Algebra II & functions** — systems, quadratics, linear functions
10. **Trigonometry** — sin/cos/tan, right triangles
11. **Calculus** — limits, derivatives, basic integrals

No email verification (owner decision); email is only a login identifier.

## Game mechanics
XP and levels, 0–3 stars per skill, unlock path, daily streak, badges (later), map of worlds.

## Roadmap (Manager keeps `.state/claude/plans.json` in sync with this)
- Cycle 1: infrastructure, auth (+ forced admin password change), worlds 1–3, practice loop,
  profile stats, `/claude` admin page, i18n eu/es/en.
- Next: worlds 4–6, badges, leaderboards (weekly/all-time), friends (by username, accept/decline),
  friend challenges/duels (same question set, compare scores), Android WebView APK via GitHub
  Actions released on every merge to main, worlds 7–11, accessibility & mobile polish, sound/animations.
