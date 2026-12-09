# Cycle 20 — Accessibility pass (WCAG 2.2 AA)

Branch `cycle-20-a11y`. Roadmap cycle (cycle 21 = suggestion #5). All text in en, es, eu, ca, gl.
Unit tests for everything. Cycle 20 also gets the Opus deep audit + full-app regression in QA.

## Goals
Children with visual, motor or attention needs can learn with MathClass.

## Requirements
1. **Keyboard-only**: every flow (register/login, learn map, lesson incl. next/prev, practice with
   typed answers, multiple choice and keypad, feedback, results, exam, duel, daily, mistakes,
   friends, profile, suggestions, /claude) works with Tab/Shift+Tab/Enter/Space/Esc; visible focus
   ring (≥ 3:1 contrast in light & dark, `:focus-visible`); no keyboard traps; dialogs trap focus
   while open and return focus to the trigger on close; skip-to-content link.
2. **Screen readers**: figures (rect, triangle, circle, angles, cuboid, lshape, graph) get a text
   alternative generated from the figure JSON in the user's language (e.g. "Right triangle with
   legs 3 cm and 4 cm; the hypotenuse is marked ?"); maths expressions get readable `aria-label`s
   (× → "times", ÷, ², √, fractions, ≤, π, sin, lim, ∫ …) in all 5 languages; question changes,
   correct/incorrect feedback, timers (only at 5 min / 1 min left, not every second), XP and star
   results are announced via a polite live region; icons-only buttons have labels; form errors are
   linked with `aria-describedby`; `lang` attribute follows the UI language.
3. **Reduced motion**: `prefers-reduced-motion` disables confetti/celebration animations, smooth
   scrolling and transitions (instant alternatives).
4. **Zoom & text size**: usable at 200% zoom and at 320 CSS px with no loss of content
   (reflow); no fixed heights that clip text; touch targets ≥ 24×24 (prefer 44).
5. **Contrast**: re-check all text/icon colour pairs incl. badges, world themes, dark mode,
   disabled states hints (AA 4.5:1 text, 3:1 large/UI).
6. **Accessibility statement** on the privacy/help area (short, 5 languages).

## Tests
Vitest: figure descriptions for every figure type and language (snapshot + key facts), maths
speech labels, live-region announcements, focus return in dialogs, reduced-motion switches,
contrast pairs table test. Playwright + axe-core (bundle locally in the scratch folder, not in the
app) on every page at 390/1280, light/dark: 0 serious/critical violations; keyboard-only run of a
full practice session and an exam.
