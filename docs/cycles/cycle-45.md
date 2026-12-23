# Cycle 45: everyday word problems (suggestion 20)

A player asked for "BURUKETAK!": problems from daily life that apply what has been learned.

## What
Six new skills, each the LAST of its world: `problems_add_sub` (2), `problems_mul_div` (3),
`problems_fractions` (4), `problems_percent` (5), `problems_equations` (7), `problems_geometry` (8).
Title in the player's words: "Everyday problems: <topic>" / "Buruketak: …" / "Problemas: …" etc.

- They use only what that world and earlier ones teach. At least 8 different situations per skill, of
  which at least 3 need two steps (worlds 3+), with the difficulty growing inside a session like the
  other skills. A session never repeats a situation unless it runs out.
- The text is the question: a short story (at most ~200 characters, 2-3 sentences) and one clear
  question. The answer's unit is named in the question ("How many euros…?"). If rounding or decimals
  matter, the text says what is wanted. Always one right answer; numbers realistic (prices, ages,
  distances, recipes, screens, buses…); euros, metric units.
- World 7: the player reads the story and finds the unknown, not "solve this equation".
- Mostly typed answers; choices where the question is which operation or plan fits.
- Some problems carry one number that is not needed (at most 1 in 4), never as a trick in the first
  half of a session.
- All five languages written natively, not word by word. Plurals and Basque declension must be right
  for every number the generator can produce: choose ranges or wording that avoid "1 apples". People
  are unnamed or have short neutral names; nobody is stereotyped. No sad, dangerous or brand content.
- Each has a lesson (read, find the data, choose the operation, calculate, check it makes sense),
  an "In real life" card, an explanation per question that shows the operation, and mistake diagnosis
  for the typical errors (wrong operation, stopped after the first step, used the extra number).

## Rules
- Existing players: the new skills lock nothing that was open (as `triangle_angle_sum` did, cycle 37);
  world exams and world completion keep working for people who had already finished them. World exams
  include the new skill the way they do any other. IDs of existing skills do not change.
- Content updates: one-time notice and New badge (docs in ops/MANAGER.md, `content_updates.rs`).
- Everything that lists or samples skills keeps working: daily, duels, mistakes practice, worksheets
  (long texts must print well), classroom assignments, offline packs, speech.
- The long text must read well at 320 and 412 px without hiding the answer box more than needed.
- The e2e solver (`e2e/lib`) solves every new question from what the client receives, checking the
  answer independently of the generator.

## Tests
Per skill: thousands of generated questions in five languages with the answer recomputed from the
numbers in the text, no leftover placeholders, singular/plural guard, length limit, all situations
reachable, lesson/diagnosis coverage; unlock and completion rules for existing players; frontend tests
for anything changed there.
