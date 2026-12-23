# Cycle 48: the study of functions (suggestion 18)

A player asked for: "Funtzioetan, asintotak kalkulatzen ikastea, limiteak, eta funtzio baten adierazpen
grafiko osoa. Baita integralak azalerak kalkulatzeko".

## What
A new world 18, `function_study` ("The study of functions"), appended after world 17. Skills, in order:

1. `function_domain`: values x cannot take (denominators, square roots, logarithms); cuts with the axes.
2. `limits_infinity`: limits when x → ±∞ of polynomials and rational functions; one-sided limits at a
   point where the denominator is 0 (+∞ or −∞).
3. `asymptotes`: vertical, horizontal and oblique asymptotes of a rational function.
4. `growth_intervals`: sign of f′, where the function grows and falls, maximum or minimum.
5. `curvature_inflection`: sign of f″, inflection points, concave up/down.
6. `complete_graph`: put it all together: which graph is this function's, which function is this graph's,
   which statement is true.
7. `area_between_curves`: areas with integrals: part below the axis, between a curve and a line, between
   two curves.

- World 11 already teaches simple limits, derivatives, stationary points and basic integrals, and world
  15 the area under a curve. Build on them, don't repeat them; link the lessons.
- One clear right answer per question, stated in the prompt. Numbers that work out on paper. ±∞
  answers are choices, not typed. At least 4 question types per skill; difficulty grows in a session.
- "Concave/convex" is used with opposite meanings in different school books: always say it with words
  or a drawing (opens upwards ∪ / downwards ∩), never the word alone.
- Graphs: use the existing `graph` figure. Curves with asymptotes are drawn in separate branches (never
  a line across the asymptote), asymptotes dashed and named; readable at 320 px, in dark mode, on
  paper, without colour, and described for a screen reader without giving the answer away.
- Explanations step by step, mistake diagnosis, a lesson per skill with a graph where it helps, "In real
  life" cards, related links. Five languages written natively, standard school terms.
- World art, colour, badges, rewards and exam as in world 17. No redesign of existing screens.

## Rules
As cycle 46: no existing player loses anything; world 18 opens after world 17; one-time notice and New
badge; daily, duels, mistakes, worksheets, assignments, offline and speech keep working; the e2e solver
solves every new question independently of the generator.

## Also
The tab names on /claude break inside a word on phones ("Sugerencia/s"): fixed by the manager.

## Tests
Thousands of generated questions per skill, answers checked numerically (evaluate the function near the
point, far away, or integrate numerically), exactly one right choice, drawn graph and formula agree, no
"1x"/"+ −" forms, five languages, all types reachable, lesson/diagnosis coverage, existing-player rules,
layout at 320 px.
