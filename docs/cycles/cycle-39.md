# Cycle 39: Real-life use in every lesson (player suggestion #13)

Suggestion 13 (es): "En cada tema, mostrar un caso de uso práctico de cada tema para eliminar la sensación de que algunas cosas no tienen utilidad en la vida real". We already answered "we'll add a real-life example to each lesson".

## Content
- Every lesson (all 90 skills, Worlds 1 to 16) gets a **"In real life"** section: 1 or 2 short, concrete, age-appropriate situations where the topic is actually used.
  - Each one is 1 to 3 sentences, in all 5 languages (en, es, eu, ca, gl; Catalan uses ’).
  - Optional: a tiny worked "try it" number line, e.g. "A recipe for 4 people needs 300 g of flour; for 6 people…", whose answer is shown.
  - Make them varied and honest: shopping and money, cooking, sport, travel and maps, time and timetables, building and DIY, games, phones and computers, science, nature, music, health, jobs (nurse doses, architect scale, programmer, engineer, pilot), weather, and finance for older pupils.
  - Avoid the same situation over and over (for example, not "shopping" for 20 skills). Make the advanced topics (logarithms, series, matrices, calculus, trigonometry, sets and logic) especially convincing: earthquakes and sound decibels, compound interest, image filters, speed and acceleration, GPS, databases, circuits and so on.
  - Each skill also gets one emoji or icon key for the section, from a fixed small set.
- **Facts must be correct:** no invented statistics; keep numbers realistic and the maths in any example right.

## API and UI
- Lesson response gains `real_life: [{text: L10n-resolved, example?: {question, answer}}]` and `real_life_icon`. Document it in docs/API.md. Old clients ignore it.
- The lesson page shows an "In real life" card after the explanation, or in the most natural place in the existing layout, with the icon. Show the example answer only after "Show answer" is pressed: an accessible disclosure.
- The world map lesson button and the worksheet are unchanged. The worksheet may print the real-life line under the title; optional, only if trivial.
- **Content updates:** this is not a new skill, so no "New" badges. Add one global content-update notice ("Every lesson now shows how it is used in real life"), if the content-updates mechanism supports a non-skill notice. If it does not, skip it and say so.
- When released, mark suggestion 13 as applied and answer the player in Spanish.

## Tests
- **Backend:**
  - every skill has 1 or 2 real-life entries, in all 5 languages, non-empty and length-bounded;
  - the Catalan apostrophe rule;
  - every example's answer is checked where it is numeric, using a small evaluator or a stored expected value;
  - no duplicate texts across skills;
  - the variety rule: no single theme keyword on more than about 15% of the skills;
  - the API shape.
- **Frontend:** vitest for the card, the disclosure, i18n completeness and the shape of older lessons (no `real_life`).
- **e2e:** a lesson shows the card, and the disclosure reveals the answer. Run axe on the lesson page.
