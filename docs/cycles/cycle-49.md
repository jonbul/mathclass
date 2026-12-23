# Cycle 49: linear programming (suggestion 19)

A player asked for: "Programazio lineala agian?" (linear programming, 2nd year of Bachillerato).

## What
Three extra skills appended to world 17 (`algebra_3`), after `nonlinear_systems`:

1. `linear_inequalities_plane`: the half-plane of `ax + by ≤ c`: is a point a solution, which side is
   shaded, which inequality is drawn, solid or dashed border.
2. `feasible_region`: systems of 2 to 4 inequalities: does a point belong to the region, which system is
   drawn, find a vertex (intersection of two borders).
3. `linear_programming`: maximise or minimise z = ax + by over a region: value of z at a vertex, the
   optimal vertex, the optimal value; short real-life problems (which constraint says this, which
   objective function, how many of each and the best profit).

They are extra skills like the cycle 26 ones (`EXTRA_SKILLS`): they unlock after the previous skill of
their world and never gate another skill or world. Nobody loses stars, the exam, world 18 or a badge.
World 17's exam and `skip` behave as they do for worlds that already have extra skills.

- One clear right answer, stated in the prompt. Bounded regions; whole-number vertices; the optimum is
  at ONE vertex only (never a tie, never an edge). Points asked about are never on a border unless the
  question is about the border, and then the explanation says why (≤ includes it, < does not).
- In the "best value" real-life problems the variables are whole and so are the vertices. Say x, y ≥ 0.
- At least 4 question types per skill; difficulty grows in a session.
- Figure: extend `graph` in the smallest way that works: shaded region (polygon), border lines solid or
  dashed, named vertices A, B, C… The shading must be readable at 320 px, in dark mode, on paper and
  without colour (pattern or clear edge), and the screen-reader text must not give the answer away.
  Reuse the `graphs` figure (A–D) of world 18 where choosing a drawing makes sense.
- Step-by-step explanations, mistake diagnosis (wrong side, border forgotten, axes swapped, minimum for
  maximum, vertex not checked, constraint reversed…), a lesson per skill with a drawing, "In real life"
  cards, related links (linear equations, systems, inequalities). Five languages written natively, with
  standard school terms (es "región factible", "función objetivo"; eu "eskualde bideragarria",
  "helburu-funtzioa"). One-time notice and New badges (content-updates rule).

## Rules
As cycle 48: daily, duels, mistakes, worksheets, assignments, offline and speech keep working; the e2e
solver solves every new question independently of the generator; no redesign of existing screens.

## Tests
Thousands of generated questions per skill, answers checked independently (brute force over the vertices
and over a grid of points), exactly one right choice, drawing and inequalities agree, no "1x"/"+ −"
forms, five languages, all types reachable, lesson and diagnosis coverage, existing-player rules
(progress with world 17 finished before this cycle), layout at 320, 390 and 412 px.
