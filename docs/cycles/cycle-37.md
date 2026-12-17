# Cycle 37: Triangle angle sum (player suggestion #12)

Suggestion 12 (es): "En trigonometría creo que no se explica que la suma de los ángulos de un triángulo es 180 siempre, se podría hacer algunos ejercicios al respecto".

## Content
- A new skill, `triangle_angle_sum`, in World 8 Geometry, placed right after `angles` and before `pythagoras`. Unlock order follows the existing rules.
  - Its lesson, in 5 languages, explains that the angles of every triangle add up to 180°. It includes a figure, a short "why" (tearing the corners off and lining them up into a straight angle, or parallel lines), and a worked example.
  - It also covers the special cases: equilateral (60° each), isosceles (equal base angles) and right-angled (the other two add up to 90°).
  - The exterior angle of a triangle equals the sum of the two opposite interior angles. Use this only at the hard positions.
- The generator works across difficulty positions:
  - find the missing angle given two angles;
  - isosceles, given the apex angle or a base angle;
  - right triangle, given one acute angle;
  - "can these three angles form a triangle?" (yes/no or choice);
  - angles given as algebraic expressions, e.g. x, 2x, 3x, then find x (top positions);
  - exterior angle (top positions).
  - Use the existing figure system (`figure.rs`) to draw the triangle with the given angles marked and the unknown labelled "?". The figure must be consistent with the numbers.
  - Every answer must be checked by the server, and the distractors must be plausible. Use diagnosis codes where the framework supports them, e.g. forgetting to subtract both angles, or using 360.
  - Angles are whole numbers within valid ranges; never generate a degenerate triangle.
- **Trigonometry link** (the suggester mentioned trigonometry): the World 10 lesson for `find_angle` or `trig_ratios_right_triangle` gets one short reminder, "The angles of a triangle add up to 180°, so in a right triangle the two acute angles add up to 90°", with a link to the new skill's lesson.
- **Content updates rule:** the new skill must be announced through the content-updates list, with the one-time notice on Learn and the "New" badge on the skill, the World 8 planet and the map.
- Exams, the daily challenge, mistakes and duels include the new skill automatically wherever the framework does so. Check that World 8's exam and other counts still hold, and update any tests that count skills.
- When released, mark suggestion 12 as applied and answer the player in Spanish.

## Tests
- **Backend:** run the generator over many seeds at every position. Checks:
  - the three angles add up to 180;
  - the answer is correct, and the solver re-solves it;
  - there are no duplicate choices;
  - the figure matches the numbers;
  - the diagnosis codes are right;
  - all 5 languages are present;
  - the curriculum order and the counts are as expected.
- **Frontend:** vitest for the lesson rendering and the figure (if any new renderer is needed), plus i18n completeness.
- **e2e:** the answer helpers (`e2e/lib/answers.ts` and `solver.ts`) can solve the new skill, and a smoke test plays one session of it. The layout spec checks it at 320 px.
