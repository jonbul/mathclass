# Cycle 46: Algebra III (suggestion 17)

A player asked for "Algebra III? Ekuazio sistemak, bigarren mailako ekuazio sistemak, bi baino maila
altuagoa duten ekuazioak (ruffini), ekuazio birkarratuak, ekuazio arrazionalak eta irrazionalak".

## What
A new world 17, `algebra_3` ("Algebra III"), appended after world 16. Skills, in this order:

1. `linear_systems_three`: 3 equations, 3 unknowns, by substitution/elimination; starts with
   triangular systems. (2×2 linear systems already exist: `simultaneous_equations`.)
2. `ruffini_division`: divide a polynomial by (x − a); remainder; is a a root?
3. `higher_degree_equations`: degree 3 and 4 with whole roots, by Ruffini or common factor.
4. `biquadratic_equations`: ax⁴ + bx² + c = 0 with t = x²; how many real solutions.
5. `rational_equations`: unknown in the denominator; excluded values.
6. `irrational_equations`: unknown under a square root; check for false solutions.
7. `nonlinear_systems`: a line and a quadratic, sum/product, x² + y².

- One clear right answer per question, stated in the prompt when there are several solutions ("the
  largest solution", "how many real solutions?", "the value of y"), following `quadratic_equations`.
  Whole answers where possible. Coefficients small enough to work out on paper.
- Difficulty grows within a session. At least 4 question types per skill, some of them about the
  method (which substitution, which value is excluded, which solution is false).
- Explanations show the method step by step. Diagnosis covers the typical errors (sign of a in
  Ruffini, giving t instead of x, forgetting ± or zero root, keeping a false or excluded solution).
- Lesson for each skill (Ruffini's table laid out readably at 320 px and by a screen reader), an
  "In real life" card, related-skill links. Five languages written natively, standard school terms.
- World art, colour, badges, rewards, exam and everything else a world has, as in worlds 13–16.
  Reuse existing styles; no redesign.

## Rules
- No existing player loses anything: finished worlds, unlocks, badges, ids. Someone who finished all
  16 worlds finds world 17 open. An exam pass of world 17 works like the others.
- One-time notice and New badge (`content_updates.rs`, kind for a new world).
- Everything that lists or samples skills keeps working: daily, duels, mistakes, worksheets,
  assignments, offline, speech, leaderboards.
- The e2e solver solves every new question independently of the generator.

## Tests
Per skill: thousands of generated questions with the answer checked by substituting into the equation
(and that no other solution fits the prompt), five languages, no "1x", "+ −3" or "0x" forms, all types
reachable, lesson/diagnosis coverage; existing-player rules; layout of the longest expressions at
320 px.
