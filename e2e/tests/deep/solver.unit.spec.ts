// Unit tests of the independent @deep solver (no server needed).
// 1. The maths core (rationals, parser, polynomials, equation solving) on hand-written cases.
// 2. Hand-written questions for tricky formats.
// 3. fixtures/solver-cases.json: ~860 questions of every skill, kind and prompt template captured
//    once from the generators (cycle 22) with the answer the server stored at the time; the
//    solver must reproduce each (by value, within the documented tolerance).
import { test, expect } from '@playwright/test'
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { Poly, Q, exact, fval, parseQ, poly, solveUnknown, solveX, linear2 } from '../../lib/solver-core'
import { SOLVER_SKILLS, solve, wrongAnswer, type Question } from '../../lib/solver'

const HERE = dirname(fileURLToPath(import.meta.url))
type Case = Question & { skill: string; answer: string; tolerance?: string; lowest_terms?: boolean }
const CASES: Case[] = JSON.parse(readFileSync(join(HERE, 'fixtures', 'solver-cases.json'), 'utf8'))

/** All 113 skill keys of the curriculum (world 12 since cycle 24, five extra skills since cycle 26,
 *  world 13 since cycle 27, world 14 since cycle 28, world 15 since cycle 29, world 16 since
 *  cycle 30, six everyday word problem skills since cycle 45, world 17 since cycle 46, world 18 since cycle 48,
 *  linear programming since cycle 49). */
const ALL_SKILLS = [
  'count_to_20', 'before_after', 'compare_numbers', 'place_value', 'skip_counting',
  'add_within_20', 'sub_within_20', 'add_within_100', 'sub_within_100', 'missing_number',
  'times_tables_2_5_10', 'times_tables', 'division_facts', 'multiply_one_digit', 'division_remainder',
  'fraction_of_shape', 'equivalent_fractions', 'simplify_fractions', 'compare_fractions', 'add_sub_fractions',
  'decimals_fractions', 'percent_to_fraction_decimal', 'percent_of_number', 'percent_change', 'ratios',
  'proportions', 'compare_integers', 'add_sub_integers', 'mul_div_integers', 'order_of_operations', 'powers',
  'square_roots', 'evaluate_expressions', 'simplify_like_terms', 'one_step_equations', 'two_step_equations',
  'equations_negatives_fractions', 'perimeter', 'area_rect_triangle', 'area_circle_circumference', 'angles',
  'triangle_angle_sum', 'pythagoras', 'volume_cuboid', 'expand_factorise', 'quadratic_equations', 'linear_functions',
  'function_values', 'simultaneous_equations', 'trig_ratios_right_triangle', 'find_side', 'find_angle',
  'special_angles', 'sine_cosine_rule', 'limits_basic', 'derivative_power_rule', 'tangent_slope',
  'stationary_points', 'integral_basic',
  'mean_median_mode', 'range_spread', 'read_charts', 'pie_charts', 'probability_basic', 'combined_events',
  'money_change', 'time_clock', 'measurement_units', 'sequences', 'transformations',
  'distance_midpoint', 'line_equations', 'circles_plane', 'vectors_basic', 'vector_length_dot',
  'powers_exponent_rules', 'log_basics', 'exponential_equations', 'growth_decay', 'series_sums',
  'product_quotient_rule', 'chain_rule', 'optimisation', 'area_under_curve', 'differential_equations_intro',
  'sets_venn', 'logic_truth_tables', 'matrix_operations', 'matrix_multiplication', 'determinants_systems',
  'problems_add_sub', 'problems_mul_div', 'problems_fractions', 'problems_percent', 'problems_equations', 'problems_geometry',
  'linear_systems_three', 'ruffini_division', 'higher_degree_equations', 'biquadratic_equations', 'rational_equations',
  'irrational_equations', 'nonlinear_systems',
  'function_domain', 'limits_infinity', 'asymptotes', 'growth_intervals', 'curvature_inflection', 'complete_graph',
  'area_between_curves',
  'linear_inequalities_plane', 'feasible_region', 'linear_programming',
]

const num = (s: string) => parseQ(s)!.toNumber()

test.describe('solver core @deep @unit', () => {
  test('rationals and number parsing', () => {
    expect(parseQ('−7/2')!.toString()).toBe('-7/2')
    expect(parseQ('6/8')!.toString()).toBe('3/4')
    expect(parseQ('3,5')!.toString()).toBe('7/2')
    expect(parseQ('0.75')!.toDecimal()).toBe('0.75')
    expect(parseQ('13/8')!.toDecimal()).toBe('1.625')
    expect(parseQ('1/3')!.toDecimal()).toBeNull()
    expect(parseQ('abc')).toBeNull()
    expect(parseQ('1/0')).toBeNull()
    expect(new Q(4n, 9n).sqrt()!.toString()).toBe('2/3')
    expect(new Q(2n).sqrt()).toBeNull()
  })

  test('parser precedence and notation', () => {
    expect(exact('2 + 8 ÷ 2').toString()).toBe('6')
    expect(exact('(2 + 3) × 11').toString()).toBe('55')
    expect(exact('5^2 + 4 × 2').toString()).toBe('33')
    expect(exact('−2 + (−12)').toString()).toBe('-14')
    expect(exact('28 − (−12)').toString()).toBe('40')
    expect(exact('−6 × (−3)').toString()).toBe('18')
    expect(exact('25% × 48').toString()).toBe('12')
    expect(exact('√196').toString()).toBe('14')
    expect(exact('3/4 − 3/8').toString()).toBe('3/8')
    expect(exact('−x^2 + 2x', { vars: { x: Q.of(3) } }).toString()).toBe('-3')
    expect(exact('5(x + 5)', { vars: { x: Q.of(-6) } }).toString()).toBe('-5')
    expect(poly('(x + 3)(x − 5)').key()).toBe(poly('x^2 − 2x − 15').key())
    expect(poly('(x + 4)^2').key()).toBe('16,8,1')
    expect(fval('√3/2')).toBeCloseTo(Math.sqrt(3) / 2, 12)
    expect(fval('sin 30°')).toBeCloseTo(0.5, 12)
    expect(fval('tan 45°')).toBeCloseTo(1, 12)
    expect(fval('16π')).toBeCloseTo(16 * Math.PI, 9)
  })

  test('unknowns, equations, polynomials', () => {
    expect(solveUnknown('? − 2 = 7').toString()).toBe('9')
    expect(solveUnknown('2/9 = 8/?').toString()).toBe('36')
    expect(solveUnknown('2^? = 64').toString()).toBe('6')
    expect(solveUnknown('3/4 = ?%').toString()).toBe('75')
    expect(solveUnknown('(x + 3)(x − 5) = x^2 + ?x − 15').toString()).toBe('-2')
    expect(solveUnknown('x^2 − 49 = (x + 7)(x − ?)').toString()).toBe('7')
    expect(solveUnknown('6x + 15 = ?(2x + 5)').toString()).toBe('3')
    expect(solveUnknown('4x + 3 − 6x = ?x + 3').toString()).toBe('-2')
    expect(solveX('3(x − 2) = 12').map(String)).toEqual(['6'])
    expect(solveX('5x + 2 = 2x − 7').map(String)).toEqual(['-3'])
    expect(solveX('2x^2 − 3x − 2 = 0').map(String)).toEqual(['-1/2', '2'])
    expect(solveX('x^2 + 6x = 16').map(String)).toEqual(['-8', '2'])
    expect(linear2('2x + y = 9').map(String)).toEqual(['2', '1', '9'])
    const f = poly('x^3 − 2x^2 + 5')
    expect(f.derivative().at(Q.of(2)).toString()).toBe('4')
    expect(poly('3x^2 + 1').antiderivative().at(Q.of(2)).toString()).toBe('10')
    expect(poly('x^2 − 9').divRoot(Q.of(3)).key()).toBe(poly('x + 3').key())
    expect(() => poly('x^2 + 1').divRoot(Q.of(1))).toThrow()
    expect(new Poly([]).deg).toBe(-1)
  })
})

test.describe('solver formats @deep @unit', () => {
  const q = (o: Partial<Question> & { expression: string }): Question => ({
    kind: 'numeric',
    input: 'integer',
    prompt: { en: 'Solve' },
    choices: null,
    ...o,
  })

  test('every curriculum skill has a solver and fixtures', () => {
    expect([...SOLVER_SKILLS].sort()).toEqual([...ALL_SKILLS].sort())
    for (const s of ALL_SKILLS) expect(CASES.some((c) => c.skill === s), `fixtures for ${s}`).toBeTruthy()
    // every kind is represented
    for (const k of ['numeric', 'choice', 'match', 'order', 'number_line'])
      expect(CASES.some((c) => c.kind === k), k).toBeTruthy()
  })

  test('typed answers follow the input type', () => {
    expect(solve('decimals_fractions', q({ input: 'decimal', prompt: { en: 'Write the fraction as a decimal' }, expression: '16/25 = ?' }))).toBe('0.64')
    expect(solve('simplify_fractions', q({ input: 'fraction', expression: '8/12 = ?' }))).toBe('2/3')
    expect(solve('ratios', q({ input: 'ratio', expression: '12:8 = ?' }))).toBe('3:2')
    expect(solve('equations_negatives_fractions', q({ input: 'fraction', expression: '2(x + 5) = −7' }))).toBe('-17/2')
  })

  test('choices are picked by value, text or proximity', () => {
    // minus sign U+2212 in choices
    expect(solve('mul_div_integers', q({ kind: 'choice', input: 'choice', expression: '27 ÷ (−3) = ?', choices: ['9', '−9', '−17', '−18'] }))).toBe('−9')
    // in terms of π
    const circle = { type: 'circle', r: 1, labels: { d: '2 m' } }
    expect(solve('area_circle_circumference', q({ kind: 'choice', input: 'choice', prompt: { en: 'What is the area of the circle in terms of π? (in m²)' }, expression: 'A = ?', choices: ['2π', '4π', 'π'], figure: circle }))).toBe('π')
    // rounded value: nearest choice
    const tri = { type: 'triangle', points: [[0, 0], [6, 0], [6, 8]], right_angle: 'B', height: false, labels: { AB: '6 cm', BC: '8 cm' }, angles: { A: 'x' } }
    expect(solve('find_angle', q({ kind: 'choice', input: 'choice', expression: 'x = ?', choices: ['36.9', '54.1', '0.9', '53.1'], figure: tri }))).toBe('53.1')
    // factorised forms compared as polynomials
    expect(solve('expand_factorise', q({ kind: 'choice', input: 'choice', prompt: { en: 'Which is the factorised form?' }, expression: 'x^2 − 4x − 32', choices: ['(x + 4)(x + 8)', '(x − 4)(x + 8)', '(x − 8)(x + 4)', '(x − 8)(x − 4)'] }))).toBe('(x − 8)(x + 4)')
    // solution sets
    expect(solve('quadratic_equations', q({ kind: 'choice', input: 'choice', prompt: { en: 'Solve the equation. Which are the solutions?' }, expression: '2x^2 − 11x + 14 = 0', choices: ['{−7/2, −2}', '{−7/2, 2}', '{−2, 7/2}', '{2, 7/2}'] }))).toBe('{2, 7/2}')
    // two choices with the same value are ambiguous unless one is written canonically
    expect(() => solve('add_within_20', q({ kind: 'choice', input: 'choice', expression: '1 + 1 = ?', choices: ['3', '4'] }))).toThrow(/0 choices/)
  })

  test('interactive kinds', () => {
    expect(solve('times_tables', q({ kind: 'match', input: 'match', expression: '', match: { left: ['7 × 8', '6 × 9', '4 × 7'], right: ['54', '28', '56'] } }))).toBe('2,0,1')
    expect(solve('compare_fractions', q({ kind: 'order', input: 'order', expression: '', order: { items: ['3/4', '1/2', '5/6', '1/3'], direction: 'asc' } }))).toBe('3,1,0,2')
    expect(solve('decimals_fractions', q({ kind: 'number_line', input: 'number_line', expression: '4/10', number_line: { min: '0', max: '1', step: '0.1', labels: ['0', '0.5', '1'] } }))).toBe('2/5')
    expect(solve('special_angles', q({ kind: 'match', input: 'match', expression: '', match: { left: ['tan 30°', 'tan 60°', 'sin 45°', 'cos 60°'], right: ['√3', '√2/2', '√3/3', '1/2'] } }))).toBe('2,0,1,3')
    expect(solve('derivative_power_rule', q({ kind: 'match', input: 'match', expression: '', match: { left: ['2x^2', 'x^2', '3x^3'], right: ['2x', '9x^2', '4x'] } }))).toBe('2,0,1')
    // a target on a printed label is refused (the API says it never is)
    expect(() => solve('count_to_20', q({ kind: 'number_line', input: 'number_line', expression: '★★★★★', number_line: { min: '0', max: '20', step: '1', labels: ['0', '5', '10', '15', '20'] } }))).toThrow(/label/)
  })

  test('cycle 26 skills: money, clock, units, sequences, transformations', () => {
    const coins = { type: 'coins', items: [200, 50, 20, 5] }
    expect(solve('money_change', q({ input: 'decimal', expression: '? €', figure: coins }))).toBe('2.75')
    expect(solve('money_change', q({ input: 'decimal', expression: '1.25 € + 0.80 € = ?' }))).toBe('2.05')
    expect(solve('money_change', q({ input: 'decimal', expression: '5.00 € − 3.65 € = ?' }))).toBe('1.35')
    expect(solve('money_change', q({ input: 'integer', expression: '1.40 € ÷ 0.20 € = ?' }))).toBe('7')
    const clock = { type: 'clock', hour: 3, minute: 40 }
    expect(solve('time_clock', q({ input: 'time', expression: '?', figure: clock }))).toBe('3:40')
    expect(solve('time_clock', q({ input: 'time', expression: '+ 25 min = ?', figure: clock }))).toBe('4:05')
    expect(solve('time_clock', q({ input: 'time', expression: '12:20 − 30 min = ?' }))).toBe('11:50')
    expect(solve('time_clock', q({ input: 'time', expression: '3:40 + 1 h 35 min = ?' }))).toBe('5:15')
    expect(solve('time_clock', q({ input: 'integer', expression: '2:45 → 4:10 = ? min' }))).toBe('85')
    expect(solve('time_clock', q({ kind: 'choice', input: 'choice', expression: '?', figure: clock, choices: ['8:15', '4:40', '3:40', '3:08'] }))).toBe('3:40')
    expect(solve('measurement_units', q({ input: 'decimal', expression: '3.5 m = ? cm' }))).toBe('350')
    expect(solve('measurement_units', q({ input: 'decimal', expression: '90 min = ? h' }))).toBe('1.5')
    expect(solve('measurement_units', q({ input: 'decimal', expression: '2 h 15 min = ? min' }))).toBe('135')
    expect(solve('measurement_units', q({ input: 'decimal', expression: '1.2 kg + 350 g = ? g' }))).toBe('1550')
    expect(solve('measurement_units', q({ input: 'decimal', expression: '2 m − 35 cm = ? cm' }))).toBe('165')
    expect(solve('measurement_units', q({ kind: 'choice', input: 'choice', prompt: { en: 'Which is the longest?' }, expression: '1.2 m, 115 cm, 1050 mm, 0.9 m', choices: ['115 cm', '1.2 m', '0.9 m', '1050 mm'] }))).toBe('1.2 m')
    expect(solve('sequences', q({ input: 'integer', expression: '8, 5, 2, −1, ?' }))).toBe('-4')
    expect(solve('sequences', q({ input: 'integer', expression: '80, 40, 20, ?' }))).toBe('10')
    expect(solve('sequences', q({ input: 'integer', expression: '5, ?, 13, 17' }))).toBe('9')
    expect(solve('sequences', q({ input: 'integer', expression: 'a(n) = 3n + 2 = 47 → n = ?' }))).toBe('15')
    expect(solve('sequences', q({ input: 'integer', expression: 'a(n) = −2n − 3 → a(10) = ?' }))).toBe('-23')
    expect(solve('sequences', q({ kind: 'choice', input: 'choice', expression: '16, 13, 10, 7 → a(n) = ?', choices: ['−3n + 16', '−2n + 18', '16n − 3', '−3n + 19'] }))).toBe('−3n + 19')
    const tq = (p: string, e: string) => q({ input: 'point', prompt: { en: p }, expression: e })
    expect(solve('transformations', tq('Translate A 4 units right and 1 unit down. What are the coordinates of A′?', 'A(2, 3) → A′ = ?'))).toBe('(6, 2)')
    expect(solve('transformations', tq('Reflect A in the line x = 2. What are the coordinates of A′?', 'A(5, 3) → A′ = ?'))).toBe('(-1, 3)')
    expect(solve('transformations', tq('Rotate A 90° clockwise about the origin. What are the coordinates of A′?', 'A(2, 3) → A′ = ?'))).toBe('(3, -2)')
    expect(solve('transformations', tq('Reflect triangle ABC in the y-axis. What are the coordinates of B′?', 'A(1, 1), B(4, 1), C(1, 3) → B′ = ?'))).toBe('(-4, 1)')
    // interactive items
    expect(solve('time_clock', q({ kind: 'match', input: 'match', expression: '', match: { left: ['3:40 + 25 min', '11:50 + 20 min', '4:10 − 50 min'], right: ['3:20', '4:05', '12:10'] } }))).toBe('1,2,0')
    expect(solve('measurement_units', q({ kind: 'order', input: 'order', expression: '', order: { items: ['1.2 m', '115 cm', '1050 mm'], direction: 'asc' } }))).toBe('2,1,0')
    expect(solve('sequences', q({ kind: 'match', input: 'match', expression: '', match: { left: ['5, 8, 11', '2, 4, 6'], right: ['2n', '3n + 2'] } }))).toBe('1,0')
    expect(solve('transformations', q({ kind: 'match', input: 'match', prompt: { en: 'Reflect each point in the x-axis. Match each point with its image.' }, expression: '', match: { left: ['A(2, 3)', 'B(−1, 4)'], right: ['(−1, −4)', '(2, −3)'] } }))).toBe('1,0')
    // wrong answers keep the format
    expect(wrongAnswer('time_clock', q({ input: 'time', expression: '?', figure: clock }))).toBe('3:47')
    expect(wrongAnswer('transformations', tq('Reflect A in the x-axis.', 'A(2, 3) → A′ = ?'))).toBe('(3, -3)')
  })

  test('world 13 shapes (cycle 27)', () => {
    const w = (skill: string, input: string, en: string, e: string, choices?: string[]) =>
      solve(skill, q({ kind: choices ? 'choice' : 'numeric', input: choices ? 'choice' : input, prompt: { en }, expression: e, choices: choices ?? null }))
    expect(w('distance_midpoint', 'integer', 'Find the length of AB.', 'A(1, 2), B(4, 6) → AB = ?')).toBe('5')
    expect(w('distance_midpoint', 'decimal', 'Find the length of AB. Round to 1 decimal place.', 'A(1, 2), B(4, 7) → AB = ?')).toBe('5.8')
    expect(w('distance_midpoint', '', 'Find the exact length of AB.', 'A(1, 2), B(4, 7) → AB = ?', ['7', '√34', '34', '√30'])).toBe('√34')
    expect(w('distance_midpoint', 'point', '', 'A(2, 3), B(6, −1) → M = ?')).toBe('(4, 1)')
    expect(w('distance_midpoint', 'point', '', 'A(1, 2), M(3, 5) → B = ?')).toBe('(5, 8)')
    expect(w('line_equations', 'fraction', '', 'A(1, 2), B(5, 4) → m = ?')).toBe('1/2')
    expect(w('line_equations', 'integer', '', 'm = 3, A(2, 1) → b = ?')).toBe('-5')
    expect(w('line_equations', '', '', 'A(1, 5), B(3, 9) → y = ?', ['y = 3x + 2', 'y = 2x + 3', 'y = 2x − 3', 'y = −2x + 3'])).toBe('y = 2x + 3')
    expect(w('line_equations', 'fraction', '', 'y = 2x + 1 → m⊥ = ?')).toBe('-1/2')
    expect(w('line_equations', 'fraction', '', 'y = −x + 4 → m∥ = ?')).toBe('-1')
    expect(w('circles_plane', 'point', '', '(x − 2)^2 + (y + 3)^2 = 25 → C = ?')).toBe('(2, -3)')
    expect(w('circles_plane', 'integer', '', 'x^2 + (y − 1)^2 = 16 → r = ?')).toBe('4')
    expect(w('circles_plane', '', '', '(x − 1)^2 + (y − 2)^2 = 25, P(4, 6) → ?', ['inside', 'on', 'outside'])).toBe('on')
    expect(w('circles_plane', 'integer', '', 'C(1, 2), P(4, 6) → r = ?')).toBe('5')
    expect(w('circles_plane', '', '', 'C(2, −3), r = 5 → ?', ['(x + 2)^2 + (y − 3)^2 = 25', '(x − 2)^2 + (y + 3)^2 = 25', '(x − 2)^2 + (y + 3)^2 = 5'])).toBe('(x − 2)^2 + (y + 3)^2 = 25')
    expect(w('vectors_basic', 'point', '', 'u = (3, −1), v = (2, 4) → 2u − 3v = ?')).toBe('(0, -14)')
    expect(w('vectors_basic', 'point', '', 'u = (3, −1) → −2u = ?')).toBe('(-6, 2)')
    expect(w('vectors_basic', 'point', '', 'A(1, 2), B(4, −1) → AB = ?')).toBe('(3, -3)')
    expect(w('vectors_basic', 'point', '', 'u = (3, 1), u + v = (5, −2) → v = ?')).toBe('(2, -3)')
    expect(w('vector_length_dot', 'integer', '', 'u = (−3, 4) → |u| = ?')).toBe('5')
    expect(w('vector_length_dot', 'integer', '', 'u = (2, 3), v = (4, −1) → u · v = ?')).toBe('5')
    expect(w('vector_length_dot', 'integer', '', 'u = (2, 3), v = (k, −4), u ⊥ v → k = ?')).toBe('6')
    expect(w('vector_length_dot', '', '', 'u = (2, 3), v ⊥ u → v = ?', ['(2, −3)', '(3, −2)', '(3, 2)', '(−2, −3)'])).toBe('(3, −2)')
    const m = (skill: string, e: string, left: string[], right: string[]) =>
      solve(skill, q({ kind: 'match', input: 'match', expression: e, match: { left, right } }))
    expect(m('line_equations', '', ['y = 2x + 1', 'y = −3x'], ['−3', '2'])).toBe('1,0')
    expect(m('vectors_basic', 'u = (3, −1), v = (2, 4)', ['u + v', 'u − v', '2u'], ['(6, −2)', '(5, 3)', '(1, −5)'])).toBe('1,2,0')
    expect(m('vector_length_dot', '', ['(3, 4)', '(−6, 8)'], ['10', '5'])).toBe('1,0')
  })

  test('world 14 shapes (cycle 28)', () => {
    const w = (skill: string, input: string, en: string, e: string, choices?: string[]) =>
      solve(skill, q({ kind: choices ? 'choice' : 'numeric', input: choices ? 'choice' : input, prompt: { en }, expression: e, choices: choices ?? null }))
    expect(w('powers_exponent_rules', 'integer', '', '2^3 × 2^4 = 2^?')).toBe('7')
    expect(w('powers_exponent_rules', 'integer', '', '5^8 ÷ 5^2 = 5^?')).toBe('6')
    expect(w('powers_exponent_rules', 'integer', '', '(3^2)^3 = 3^?')).toBe('6')
    expect(w('powers_exponent_rules', 'integer', '', '(a^2)^3 × a^(−4) = a^?')).toBe('2')
    expect(w('powers_exponent_rules', 'integer', '', 'a^3 × a^(−5) = a^?')).toBe('-2')
    expect(w('powers_exponent_rules', 'fraction', '', '2^(−3) = ?')).toBe('1/8')
    expect(w('powers_exponent_rules', 'fraction', '', '(2/3)^(−2) = ?')).toBe('9/4')
    expect(w('powers_exponent_rules', 'fraction', '', '16^(−3/4) = ?')).toBe('1/8')
    expect(w('powers_exponent_rules', '', '', '27^(2/3) = ?', ['18', '9', '3', '1/9'])).toBe('9')
    expect(w('log_basics', 'fraction', '', 'log₂ 8 = ?')).toBe('3')
    expect(w('log_basics', 'fraction', '', 'log₁₀ 1000 = ?')).toBe('3')
    expect(w('log_basics', 'fraction', '', 'log₂ (1/8) = ?')).toBe('-3')
    expect(w('log_basics', 'fraction', '', 'log₉ 3 = ?')).toBe('1/2')
    expect(w('log_basics', 'fraction', '', 'log₃ (9^4) = ?')).toBe('8')
    expect(w('log_basics', 'integer', '', 'log₂ 4 + log₂ 8 = log₂ ?')).toBe('32')
    expect(w('log_basics', 'integer', '', 'log₂ 40 − log₂ 5 = log₂ ?')).toBe('8')
    expect(w('log_basics', 'fraction', '', 'log₆ 4 + log₆ 9 = ?')).toBe('2')
    expect(w('log_basics', 'fraction', '', 'log₈ 32 = ?')).toBe('5/3')
    expect(w('log_basics', '', 'Which expression is equal to log₂ 7?', 'log₂ 7 = ?', ['ln 2 ÷ ln 7', 'ln 7 ÷ ln 2', 'ln 7 − ln 2', '7 ÷ 2'])).toBe('ln 7 ÷ ln 2')
    expect(w('exponential_equations', 'fraction', '', '2^x = 32 → x = ?')).toBe('5')
    expect(w('exponential_equations', 'fraction', '', '4^x = 8 → x = ?')).toBe('3/2')
    expect(w('exponential_equations', 'fraction', '', '9^x = 1/27 → x = ?')).toBe('-3/2')
    expect(w('exponential_equations', 'fraction', '', '2^(x + 1) = 16 → x = ?')).toBe('3')
    expect(w('exponential_equations', 'fraction', '', '8^x = 4^(x + 1) → x = ?')).toBe('2')
    expect(w('exponential_equations', 'fraction', '', 'log₂ x = 5 → x = ?')).toBe('32')
    expect(w('exponential_equations', 'fraction', '', 'log₃ x = −2 → x = ?')).toBe('1/9')
    expect(w('exponential_equations', 'fraction', '', 'log₂ (x − 1) = 3 → x = ?')).toBe('9')
    expect(w('exponential_equations', '', 'Solve the equation. Choose the exact value of x.', '3^x = 7 → x = ?', ['log₇ 3', 'log₃ 7', '7/3', 'log₃ 4'])).toBe('log₃ 7')
    expect(w('growth_decay', 'integer', '', 'N(t) = 300 × 2^t → N(4) = ?')).toBe('4800')
    expect(w('growth_decay', 'integer', '', 'm(t) = 640 × (1/2)^t → m(3) = ?')).toBe('80')
    expect(w('growth_decay', 'integer', '', 'A(t) = 2000 × 1.1^t → A(2) = ?')).toBe('2420')
    expect(w('growth_decay', 'decimal', '', 'A(t) = 500 × 1.08^t → A(2) = ?')).toBe('583.2')
    expect(w('growth_decay', 'decimal', 'Round to 1 decimal place.', 'm(t) = 200 × 0.9^t → m(5) = ?')).toBe('118.1')
    expect(w('growth_decay', 'integer', '', 'A(t) = 500 × 0.85^t → ?%')).toBe('15')
    expect(w('growth_decay', 'integer', '', 'N(t) = 300 × 2^t, N(t) = 4800 → t = ?')).toBe('4')
    expect(w('series_sums', 'integer', '', '3, 7, 11, … → S(10) = ?')).toBe('210')
    expect(w('series_sums', 'integer', '', '20, 17, 14, … → S(12) = ?')).toBe('42')
    expect(w('series_sums', 'integer', '', '5 + 8 + 11 + … + 50 = ?')).toBe('440')
    expect(w('series_sums', 'integer', '', '2, 6, 18, … → S(5) = ?')).toBe('242')
    expect(w('series_sums', 'fraction', '', '9, −3, 1, … → S(∞) = ?')).toBe('27/4')
    expect(w('series_sums', 'integer', '', '0, −6, −12, … → S(14) = ?')).toBe('-546')
    const m = (skill: string, left: string[], right: string[]) =>
      solve(skill, q({ kind: 'match', input: 'match', expression: '', match: { left, right } }))
    expect(m('powers_exponent_rules', ['2^(−3)', '27^(1/3)', '5^0'], ['1', '1/8', '3'])).toBe('1,2,0')
    expect(m('log_basics', ['log₂ 8', 'log₉ 3'], ['1/2', '3'])).toBe('1,0')
    expect(m('exponential_equations', ['2^x = 8', '4^x = 1/2'], ['−1/2', '3'])).toBe('1,0')
  })

  test('world 15 shapes (cycle 29)', () => {
    const w = (skill: string, input: string, en: string, e: string, choices?: string[]) =>
      solve(skill, q({ kind: choices ? 'choice' : 'numeric', input: choices ? 'choice' : input, prompt: { en }, expression: e, choices: choices ?? null }))
    const pq = 'product_quotient_rule'
    expect(w(pq, 'fraction', '', 'f(x) = (2x + 1)(x − 3) → f′(2) = ?')).toBe('3')
    expect(w(pq, 'fraction', '', 'f(x) = x^2(3x − 1) → f′(1) = ?')).toBe('7')
    expect(w(pq, 'fraction', '', 'f(x) = (x^2 + 1)(2x − 3) → f′(−1) = ?')).toBe('14')
    expect(w(pq, 'fraction', '', 'f(x) = (2x + 1)/(x − 3) → f′(4) = ?')).toBe('-7')
    expect(w(pq, 'fraction', '', 'f(x) = (x^2 + 1)/(x + 2) → f′(1) = ?')).toBe('4/9')
    expect(w(pq, '', '', 'f(x) = x^2(4x + 1) → f′(x) = ?', ['8x', '12x^2 + 2x', '8x^2 + 2x', '4x^3 + x^2'])).toBe('12x^2 + 2x')
    expect(w(pq, '', '', 'f(x) = (3x − 1)/(x + 2) → f′(x) = ?', ['−7/(x + 2)^2', '7/(x + 2)', '7/(x + 2)^2', '3'])).toBe('7/(x + 2)^2')
    const ch = 'chain_rule'
    expect(w(ch, 'fraction', '', 'f(x) = (3x + 1)^4 → f′(0) = ?')).toBe('12')
    expect(w(ch, 'fraction', '', 'f(x) = (x^2 + 3)^3 → f′(1) = ?')).toBe('96')
    expect(w(ch, 'fraction', '', 'f(x) = √(2x + 1) → f′(4) = ?')).toBe('1/3')
    expect(w(ch, 'fraction', '', 'f(x) = √(x^2 + 9) → f′(4) = ?')).toBe('4/5')
    expect(w(ch, '', '', 'f(x) = (2x − 5)^3 → f′(x) = ?', ['3(2x − 5)^2', '6(2x − 5)^3', '6(2x − 5)^2', '2(2x − 5)^2'])).toBe('6(2x − 5)^2')
    expect(w(ch, '', '', 'f(x) = e^(3x) → f′(x) = ?', ['e^(3x)', 'e^(3x)/3', '3e^(3x − 1)', '3e^(3x)'])).toBe('3e^(3x)')
    expect(w(ch, '', '', 'f(x) = e^(−2x) → f′(x) = ?', ['−e^(−2x)/2', '−2e^(−2x)', 'e^(−2x)', '−2e^(−2x − 1)'])).toBe('−2e^(−2x)')
    expect(w(ch, '', '', 'f(x) = ln(2x + 1) → f′(x) = ?', ['1/(2x + 1)', '(2x + 1)/2', '2/(2x + 1)', '2/x'])).toBe('2/(2x + 1)')
    const op = 'optimisation'
    const big = 'Which value of x gives the largest area?'
    expect(w(op, 'integer', big, 'A(x) = x(20 − x), 0 < x < 20 → x = ?')).toBe('10')
    expect(w(op, 'integer', big, 'A(x) = x(60 − 2x), 0 < x < 30 → A = ?')).toBe('450')
    expect(w(op, 'integer', big, 'V(x) = x(30 − 2x)^2, 0 < x < 15 → V = ?')).toBe('2000')
    expect(w(op, 'integer', big, 'V(x) = x(24 − 2x)(9 − 2x), 0 < x < 4.5 → x = ?')).toBe('2')
    expect(w(op, 'integer', 'smallest cost', 'C(x) = 2x^2 − 40x + 500, x > 0 → C = ?')).toBe('300')
    expect(w(op, 'integer', 'largest profit', 'P(x) = −x^3 + 15x^2 − 48x + 10, 0 < x < 10 → x = ?')).toBe('8')
    const ar = 'area_under_curve'
    expect(w(ar, 'fraction', '', 'y = x^2 + 1, 0 ≤ x ≤ 3 → A = ?')).toBe('12')
    expect(w(ar, 'fraction', '', 'y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?')).toBe('23/3')
    expect(w(ar, 'fraction', '', 'y = x^2 − 4x, 0 ≤ x ≤ 4 → A = ?')).toBe('32/3')
    expect(w(ar, 'fraction', '', 'y = x^2, y = 2x → A = ?')).toBe('4/3')
    const de = 'differential_equations_intro'
    expect(w(de, 'fraction', '', 'dy/dx = 6x^2, y(0) = 5 → y(2) = ?')).toBe('21')
    expect(w(de, 'fraction', '', 'dy/dx = 3x^2 − 4x, y(1) = 2 → y(3) = ?')).toBe('12')
    expect(w(de, 'fraction', '', 'dy/dx = x^2 + 1, y(0) = 2 → y(2) = ?')).toBe('20/3')
    expect(w(de, '', '', 'dy/dx = 3y, y(0) = 5 → y = ?', ['y = 3e^(5x)', 'y = 5 + 3x', 'y = 5e^(3x)', 'y = 5e^x'])).toBe('y = 5e^(3x)')
    expect(w(de, '', '', 'dy/dx = −2y, y(0) = 50 → y = ?', ['y = −2e^(50x)', 'y = 50e^(−2x)', 'y = 50 − 2x', 'y = 50e^x'])).toBe('y = 50e^(−2x)')
    expect(w(de, '', '', 'dy/dx = 2x + 3 → y = ?', ['y = 2', 'y = 2x^2 + 3x + 7', 'y = x^2 + 3x + 7', 'y = 2x + 3'])).toBe('y = x^2 + 3x + 7')
    const m = (skill: string, left: string[], right: string[]) =>
      solve(skill, q({ kind: 'match', input: 'match', expression: '', match: { left, right } }))
    expect(m(pq, ['x^2(3x − 1)', '(2x + 1)(x − 3)'], ['4x − 5', '9x^2 − 2x'])).toBe('1,0')
    expect(m(ch, ['(2x + 1)^3', '(3x − 2)^2'], ['6(3x − 2)', '6(2x + 1)^2'])).toBe('1,0')
    expect(m(ar, ['∫_0^2 (3x^2) dx', '∫_−1^1 (2x + 1) dx'], ['2', '8'])).toBe('1,0')
  })

  test('world 16 shapes (cycle 30)', () => {
    const w = (skill: string, input: string, en: string, e: string, choices?: string[], figure?: Record<string, any>) =>
      solve(
        skill,
        q({
          kind: choices ? 'choice' : 'numeric',
          input: choices ? 'choice' : input,
          prompt: { en },
          expression: e,
          choices: choices ?? null,
          figure: (figure as any) ?? null,
        }),
      )
    const s = 'sets_venn'
    const sets = 'U = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, A = {1, 2, 5, 8}, B = {2, 3, 5}'
    expect(w(s, '', '', `${sets} → A ∪ B = ?`, ['{2, 5}', '{1, 2, 3, 5, 8}', '{1, 8}', '∅'])).toBe('{1, 2, 3, 5, 8}')
    expect(w(s, '', '', `${sets} → (A ∪ B)′ = ?`, ['{4, 6, 7, 9, 10}', '{1, 2, 3, 5, 8}', '{3}', '∅'])).toBe('{4, 6, 7, 9, 10}')
    expect(w(s, 'integer', '', 'A = {1, 2, 5, 8}, B = {2, 3, 5} → n(A ∖ B) = ?')).toBe('2')
    const venn = { type: 'venn', sets: ['A', 'B'], regions: { A: '?', AB: '3', B: '4', '': '5' } }
    expect(w(s, 'integer', '', 'n(A) = 13 → n(A ∖ B) = ?', undefined, venn)).toBe('10')
    const venn3 = {
      type: 'venn',
      sets: ['A', 'B', 'C'],
      regions: { '': '4', A: '?', B: '6', AB: '2', C: '5', AC: '3', BC: '1', ABC: '2' },
    }
    expect(w(s, 'integer', '', 'n(A) = 15 → n(A ∩ B′ ∩ C′) = ?', undefined, venn3)).toBe('8')
    expect(w(s, 'integer', '', 'n(U) = 30, n(A) = 18, n(B) = 12, n(A ∩ B) = 5 → n((A ∪ B)′) = ?')).toBe('5')
    expect(w(s, 'integer', '', 'n(A) = 18, n(B) = 12, n(A ∪ B) = 25 → n(A ∩ B) = ?')).toBe('5')
    expect(
      w(s, 'integer', '', 'n(A) = 20, n(B) = 18, n(C) = 15, n(A ∩ B) = 7, n(A ∩ C) = 5, n(B ∩ C) = 4, n(A ∩ B ∩ C) = 2 → n(A ∪ B ∪ C) = ?'),
    ).toBe('39')
    const shaded = { type: 'venn', sets: ['A', 'B'], regions: {}, shaded: ['A'] }
    expect(w(s, '', '', 'A, B', ['A ∩ B', 'A ∖ B', 'B ∖ A', 'A ∪ B'], shaded)).toBe('A ∖ B')
    const l = 'logic_truth_tables'
    expect(w(l, '', '', 'p = T, q = F: (p ∧ ¬q) → q', ['T', 'F'])).toBe('F')
    expect(w(l, '', '', 'p = F, q = F, r = T: (p → q) ∧ r', ['T', 'F'])).toBe('T')
    expect(w(l, '', '', '¬(p ∧ q) ≡ ?', ['¬p ∧ ¬q', '¬p ∨ ¬q', 'p ∧ q', 'p → q'])).toBe('¬p ∨ ¬q')
    expect(w(l, '', '', 'p → q ≡ ?', ['q → p', '¬p → ¬q', '¬q → ¬p', 'p ∧ q'])).toBe('¬q → ¬p')
    expect(w(l, 'integer', 'Make its truth table with every combination of p, q, r (8 rows): in how many rows is it true?', '(p ∧ q) → r')).toBe('7')
    const mo = 'matrix_operations'
    const ab = 'A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]]'
    expect(w(mo, 'matrix', '', `${ab} → A + B = ?`)).toBe('[[3, 4], [1, 7]]')
    expect(w(mo, 'matrix', '', `${ab} → 2A − 3B = ?`)).toBe('[[1, -17], [12, -1]]')
    expect(w(mo, 'integer', '', `${ab} → (A − B)₁₂ = ?`)).toBe('-6')
    expect(w(mo, 'matrix', '', 'A = [[2, −1, 3], [3, 4, 1]] → Aᵀ = ?')).toBe('[[2, 3], [-1, 4], [3, 1]]')
    expect(w(mo, 'integer', '', 'A = [[2, −1], [3, 4]] → (−3A)₂₁ = ?')).toBe('-9')
    const mm = 'matrix_multiplication'
    expect(w(mm, 'matrix', '', 'A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?')).toBe('[[0, 9], [7, -1]]')
    expect(w(mm, 'matrix', '', 'A = [[1, 2, −1], [3, 1, 2]], B = [[2, 1], [1, −3], [4, 2]] → AB = ?')).toBe('[[0, -7], [15, 4]]')
    expect(w(mm, 'integer', '', 'A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → (BA)₂₁ = ?')).toBe('11')
    expect(w(mm, '', '', 'A: 2 × 3, B: 3 × 4 → AB = ?', ['3 × 3', '2 × 4', 'not_defined', '4 × 2'])).toBe('2 × 4')
    expect(w(mm, '', '', 'A: 2 × 3, B: 2 × 4 → AB = ?', ['3 × 2', '2 × 4', 'not_defined', '4 × 2'])).toBe('not_defined')
    expect(
      w(mm, '', '', 'A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?', ['[[5, 3], [11, −6]]', '[[0, 9], [7, −1]]', '[[2, 2], [−3, −4]]', '[[0, 7], [9, −1]]']),
    ).toBe('[[0, 9], [7, −1]]')
    const d = 'determinants_systems'
    expect(w(d, 'integer', '', 'A = [[3, 1], [2, 4]] → det(A) = ?')).toBe('10')
    expect(w(d, 'integer', '', 'A = [[1, 2, −1], [3, −1, 2], [2, 1, 1]] → det(A) = ?')).toBe('-6')
    expect(w(d, 'integer', '', 'A = [[k, 2], [3, 6]] → k = ?')).toBe('1')
    expect(w(d, 'integer', '', 'A = [[k, −4], [3, −6]] → k = ?')).toBe('2')
    expect(w(d, 'fraction', '', 'A = [[4, 7], [2, 6]] → (A⁻¹)₁₂ = ?')).toBe('-7/10')
    expect(w(d, 'matrix', '', 'A = [[4, 7], [2, 6]] → A⁻¹ = ?')).toBe('[[3/5, -7/10], [-1/5, 2/5]]')
    expect(w(d, 'fraction', '', '2x + y = 5, x − 3y = −1 → x = ?')).toBe('2')
    expect(w(d, 'fraction', '', '−x + 2y = 3, 3x − y = 1 → y = ?')).toBe('2')
    const m = (skill: string, e: string, left: string[], right: string[]) =>
      solve(skill, q({ kind: 'match', input: 'match', expression: e, match: { left, right } }))
    expect(m(s, 'A = {1, 2, 5}, B = {2, 3}', ['A ∪ B', 'A ∩ B', 'A ∖ B'], ['{2}', '{1, 5}', '{1, 2, 3, 5}'])).toBe('2,0,1')
    expect(m(l, '(p, q) = (T, T), (T, F), (F, T), (F, F)', ['p ∧ q', 'p → q'], ['T, F, T, T', 'T, F, F, F'])).toBe('1,0')
    expect(m(mo, ab, ['(A + B)₁₁', '(A − B)₂₁'], ['5', '3'])).toBe('1,0')
    expect(m(mm, 'A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]]', ['(AB)₁₂', '(BA)₁₁'], ['5', '9'])).toBe('1,0')
    expect(m(d, '', ['[[3, 1], [2, 4]]', '[[1, 2], [3, 4]]'], ['−2', '10'])).toBe('1,0')
    // Wrong typed matrices keep the size.
    const wq = q({ kind: 'numeric', input: 'matrix', expression: `${ab} → A + B = ?` })
    expect(wrongAnswer(mo, wq)).toBe('[[10, 4], [1, 7]]')
  })

  test('everyday word problems (cycle 45): read from the story alone', () => {
    const w = (skill: string, en: string, input = 'integer', choices?: string[]) =>
      solve(skill, q({ kind: choices ? 'choice' : 'numeric', input: choices ? 'choice' : input, prompt: { en }, expression: '', choices: choices ?? null }))
    expect(w('problems_add_sub', 'There are 45 people in a train carriage. At the station, 18 get off and 12 get on. How many people are in the carriage now?')).toBe('39')
    const cars = (n: number) => `${n} people are going on a trip by car, and 5 fit in each car. What is the smallest number of cars they need so that everyone can go?`
    expect(w('problems_mul_div', cars(23))).toBe('5')
    expect(w('problems_mul_div', cars(25))).toBe('5')
    expect(w('problems_mul_div', 'You put 19 biscuits in bags of 4 and fill as many bags as you can. How many biscuits are left over?')).toBe('3')
    expect(w('problems_fractions', 'You eat 1/6 of a cake and your friend eats 2/6. What fraction of the cake do you eat altogether?', 'fraction')).toBe('1/2')
    expect(w('problems_geometry', 'The radius of a wheel is 20 cm. How many centimetres does the wheel roll forward in one full turn? Use 3.14 for π.', 'decimal')).toBe('125.6')
    const pens = 'You buy 3 notebooks at the same price and a pen for 5 euros. You pay 11 euros in total. If x is the price of one notebook, which equation fits?'
    expect(w('problems_equations', pens, '', ['3x − 5 = 11', '5x + 3 = 11', '3x + 5 = 11', 'x + 3 + 5 = 11'])).toBe('3x + 5 = 11')
    expect(() => w('problems_add_sub', 'How many?')).toThrow(/0 situations/)
  })

  test('sine rule picks the drawn triangle when two fit', () => {
    // a = 6, c = 7, b = 3 (three sides): angle B by the cosine rule
    const f = { type: 'triangle', points: [[0, 0], [7, 0], [1.57, 2.56]], right_angle: null, height: false, labels: { AB: '7 cm', BC: '6 cm', CA: '3 cm' }, angles: { B: 'x' } }
    expect(solve('sine_cosine_rule', q({ input: 'decimal', expression: 'x = ?', figure: f }))).toBe('25.2')
  })
})

test.describe('solver vs captured questions @deep @unit', () => {
  for (const skill of ALL_SKILLS) {
    test(`${skill}`, () => {
      const cases = CASES.filter((c) => c.skill === skill)
      for (const c of cases) {
        const got = solve(skill, c)
        const want = c.answer
        const msg = `${skill} ${c.kind} ${JSON.stringify(c.expression)} ${c.prompt.en}: got ${got}, stored ${want}`
        if (c.input === 'time' || c.input === 'point' || c.input === 'matrix') {
          // cycle 26: canonical `h:mm` / `(x, y)` text; cycle 30: canonical `[[1, -2], [3/5, 4]]`
          expect(got, msg).toBe(want)
        } else if (c.kind === 'choice' || c.kind === 'match' || c.kind === 'order' || c.input === 'ratio') {
          expect(got.replace(/−/g, '-'), msg).toBe(want.replace(/−/g, '-'))
        } else if (c.lowest_terms) {
          expect(got, msg).toBe(want)
        } else {
          const tol = c.tolerance ? Number(c.tolerance) : 0
          expect(Math.abs(num(got) - num(want)), msg).toBeLessThanOrEqual(tol + 1e-9)
        }
        // the wrong answer used by the suite is well-formed and never the stored answer
        const wrong = wrongAnswer(skill, c)
        expect(wrong.replace(/−/g, '-'), `wrong answer for ${msg}`).not.toBe(want.replace(/−/g, '-'))
        if (c.kind === 'choice') expect(c.choices).toContain(wrong)
      }
    })
  }
})
