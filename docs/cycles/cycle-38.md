# Cycle 38: Printable worksheets (roadmap)

Goal: a teacher, parent or player can print a worksheet for any unlocked skill, and practise on paper. This pairs well with classroom mode (cycle 33).

## Who and where
- Any logged-in user can print a worksheet for a skill they have unlocked. Teachers can print any skill from their class view and the assignment screens.
- Entry points:
  - a "Print worksheet" action on the lesson page;
  - the world map skill menu or the skill node's lesson/book button, if that fits naturally;
  - the teacher class view next to each assignment.
- Players are not asked whether a skill is unlocked if they come from the lesson; the server enforces it.

## Content
- `GET /api/skills/:id/worksheet?count=10|20&seed=` returns a deterministic set of questions for that skill, using the existing generators at a sensible spread of difficulty positions, with answers. The seed makes it reproducible, so it can be reprinted or shared within a class.
  - It needs authentication. It is rate limited, using the existing limiter pattern.
  - It never affects progress, stars, XP, the streak, weekly goals, mistakes or the anti-farming rules. Document this in docs/API.md.
- Interactive-only question types (drag, sliders, clock setting and so on) must be turned into paper-friendly forms, or excluded with a fallback. Every question on the sheet must be answerable with a pen. Choice questions show lettered options.
- Figures (triangles, number lines, clocks, charts and so on) print as crisp SVG, in black and white.

## Print view
- Route `/worksheet/:skillId?count=&seed=`. The screen shows a preview plus "Print" (`window.print()`) and "New questions" (a new seed).
  - Print CSS: A4 and Letter safe; no app chrome (header, tab bar, footer); black on white; and page breaks never split a question.
- **Page 1:** the title (skill and world), lines for name, date and class, short instructions, and the numbered questions with answer space.
- **Last page:** an answer key on a separate page, with answers only (and short working where the generator provides it). It can be toggled ("Include answer key", on by default).
- A small footer with "MathClass" and the seed code, so a teacher can reprint the same sheet.
- All 5 languages (en, es, eu, ca, gl; Catalan ’). The sheet follows the UI language, or a language picker on the preview for teachers.
- Accessible preview: proper headings, an ordered list, focusable controls, and no sideways scroll at 320.

## Tests
- **Backend:**
  - the same seed gives the same sheet;
  - the count is respected;
  - locked skills are refused for players but allowed for teachers;
  - no state is touched (compare the user row and the progress before and after);
  - paper-friendly conversion for every skill type: loop over every skill, generate a sheet, and assert each question is printable;
  - the rate limit.
- **Frontend:** vitest for the preview, the answer-key toggle, the new-seed action, the print CSS classes and i18n completeness.
- **e2e:** open a worksheet from a lesson, check the questions and the answer key render, and use `page.pdf()` (Chromium) to check it produces 2 or more pages with no app chrome. Run axe on the preview.
