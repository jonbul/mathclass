# Cycle 17 — Next lesson button + fixes reported as suggestions

Branch `cycle-17-next-lesson`. All text in en, es, eu, ca, gl. Unit tests for everything.

## Suggestion #7 (feature)
"Habría que añadir un botón al final de las lecciones para pasar directamente a la siguiente
lección y no tener que salir siempre al mapa para avanzar."
- At the end of a lesson: primary "Practise this skill" (as now) and a "Next lesson →" button
  that opens the next skill's lesson in curriculum order when that skill is unlocked; if it is
  locked, show it disabled with "Get 2 ★ here to unlock the next lesson" (or the exam hint); at the
  last skill of the curriculum, no next button. Also "← Previous lesson". Backend: lesson response
  gains `next` / `prev` `{skill_id, title, unlocked}` (document in API.md) — or the frontend
  derives it from the curriculum it already has (choose the simplest correct one; document).

## Bug from suggestion #6
"Hay bastantes veces que el número a resolver ya se ha hecho antes o que la misma respuesta se
repite de forma consecutiva."
- Within one session (practice, mistakes, exam, duel, daily): no duplicate question (same prompt
  + expression + figure) and no two consecutive questions with the same correct answer. Where a
  generator has a tiny answer space, retry generation (bounded) and document any skill where it
  is impossible. Test: generate many sessions for every skill and assert both rules.

## Bug from suggestion #8 (owner)
"Las ecuaciones aparecen partidas en varias líneas y se ven confusas cuando son 2 seguidas."
- Expressions (MathText) must never wrap inside an equation; a whole equation stays on one line
  (`white-space: nowrap` per equation/expression unit, allowing breaks only between separate
  equations/sentences), and if an equation is wider than the screen it scrolls horizontally
  within its own box (or scales down slightly) instead of breaking. Two equations in one
  question (e.g. simultaneous equations) are shown stacked, one per line, aligned. Check at 320px
  and 390px with the longest expressions of every skill (worlds 7–11 especially). Tests.
