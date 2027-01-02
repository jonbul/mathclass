// Test users ("roles") every run creates for itself. Each role becomes one user named
// `e2e<runid>_<role>` with the run's password and a ready login session, plus the progress below,
// all written by SQL into the TEST database only (never through production endpoints).
//
// Adding a role: add an entry here, then use `runUser('<role>')` (lib/users.ts) in a test.
// Keys of `skills` are skill KEYS (ids differ between databases); `stars` 0 still creates a
// progress row, which unlocks the skill ("grandfathering", docs/API.md → Curriculum).
//
// Fields:
//   skills:       { skill_key: stars }      progress rows (best_score derived from stars)
//   worldsDone:   n                         3 stars on every skill of worlds 1..n
//   exceptSkills: [skill_key]               … except these (cycle 45: skills added after they were done)
//   lessonsSeen:  true | [skill_key]        lesson_views rows (true = every seeded skill), so the
//                                           lesson does not auto-open before the first practice
//   locale:       'en' | 'es' | …          server locale (default en)
//   theme:        'system' | 'light' | 'dark'
//   friendsWith:  [role]                    friendship rows (both ways)
//   suggestions:  [{ text, status, reason }] already-written suggestions (status as admin set it)
//   admin:        true                      is_admin (ONLY created when E2E_ADMIN=1, i.e. in CI)
//   onlyWithAdmin: true                     role only exists with E2E_ADMIN=1
//   teacher:      true                      is_teacher (cycle 33, classroom mode)
//   noSession:    true                      no pre-made login session (UI login tests)
//   registeredAt: 'YYYY-MM-DD'              backdated users.created_at (cycle 24: an account older
//                                           than a content update gets its notice and New badges)

/** Browser projects that run the @smoke suite; each gets its own users (suffix = code). */
export const SMOKE_PROJECTS = { chromium: 'c', firefox: 'f', webkit: 'w', mobile: 'm' }

export const LOCALES = ['en', 'es', 'eu', 'ca', 'gl']

/** One user per (viewport, scheme) for @a11y so the four combinations run in parallel. */
export const A11Y_COMBOS = ['390l', '390d', '1280l', '1280d']

const KIND_SKILLS = { count_to_20: 0, compare_numbers: 0, times_tables_2_5_10: 0 }
/** World 12 skills with figures (cycle 24): bar charts / pictograms / tables and pie charts. */
const CHART_SKILLS = { read_charts: 0, pie_charts: 0 }
/** Cycle 26 extra skills with clocks, coins, grids and time / point answers (@i18n, @a11y). */
const EXTRA_SKILLS = { time_clock: 0, money_change: 0, transformations: 0 }
/** World 13 (cycle 27): distance_midpoint questions always show a graph with the points (@i18n, @a11y). */
const WORLD13_SKILLS = { distance_midpoint: 0 }
/** World 14 (cycle 28): log_basics questions show logarithms with subscript bases (@i18n, @a11y). */
const WORLD14_SKILLS = { log_basics: 0 }
/** World 15 (cycle 29): area_under_curve questions show a graph with shaded regions and integrals (@i18n, @a11y). */
const WORLD15_SKILLS = { area_under_curve: 0 }
/**
 * World 16 (cycle 30): sets_venn questions show Venn figures (regions, "?", shading) and set
 * notation; matrix_operations questions show matrices as grids and ask for whole matrices in the
 * grid input (@i18n, @a11y).
 */
const WORLD16_SKILLS = { sets_venn: 0, matrix_operations: 0 }
/** World 8 (cycle 37): triangle_angle_sum questions draw a triangle with vertex letters and "?" (@i18n, @a11y). */
const TRIANGLE_SKILLS = { triangle_angle_sum: 0 }
/** Cycle 45: an everyday word problem, a story of two or three sentences and no expression (@i18n, @a11y). */
const STORY_SKILLS = { problems_add_sub: 0 }
/** World 17 (cycle 46): ruffini_division questions show Ruffini's table and long divisions (@i18n, @a11y). */
const WORLD17_SKILLS = { ruffini_division: 0 }
/** World 18 (cycle 48): complete_graph questions show four small graphs, asymptotes and statements (@i18n, @a11y). */
const WORLD18_SKILLS = { complete_graph: 0 }
/** Linear programming (cycle 49): feasible_region questions show shaded regions with borders (@i18n, @a11y). */
const LINPROG_ROLE_SKILLS = { feasible_region: 0 }
const LINPROG = ['linear_inequalities_plane', 'feasible_region', 'linear_programming']
const WORD_PROBLEMS = ['problems_add_sub', 'problems_mul_div', 'problems_fractions', 'problems_percent', 'problems_equations', 'problems_geometry']

/** @param {{ loadUsers?: number }} [opts] */
export function buildRoles({ loadUsers = 0 } = {}) {
  /** @type {Record<string, any>} */
  const roles = {}
  for (const code of Object.values(SMOKE_PROJECTS)) {
    // one question of each kind, by tap and by keyboard
    roles[`kinds_${code}`] = { skills: KIND_SKILLS, lessonsSeen: true }
    // logout / login through the UI
    roles[`login_${code}`] = { skills: { count_to_20: 1 }, lessonsSeen: true }
  }
  // @full (chromium)
  Object.assign(roles, {
    friend_a: {},
    friend_b: {},
    duel_a: { skills: { count_to_20: 0 }, lessonsSeen: true, friendsWith: ['duel_b'] },
    duel_b: { skills: { count_to_20: 0 }, lessonsSeen: true },
    // cycle 51: a Live Match of three players (live_c plays in Spanish)
    live_a: { skills: { count_to_20: 0 }, lessonsSeen: true },
    live_b: { skills: { count_to_20: 0 }, lessonsSeen: true },
    live_c: { skills: { count_to_20: 0 }, lessonsSeen: true, locale: 'es' },
    // cycle 52: hosts a Live Match for two people without an account
    live_host: { skills: { count_to_20: 0 }, lessonsSeen: true },
    // cycle 55: open rooms
    live_open_a: { skills: { count_to_20: 0 }, lessonsSeen: true },
    live_open_b: { skills: { count_to_20: 0 }, lessonsSeen: true },
    live_open_c: { skills: { count_to_20: 0 }, lessonsSeen: true },
    daily: { skills: { count_to_20: 2 }, lessonsSeen: true },
    exam: { skills: { count_to_20: 0 }, lessonsSeen: true },
    review_exam: { worldsDone: 1, lessonsSeen: true },
    mistakes: { skills: { count_to_20: 0 }, lessonsSeen: true },
    badges: { skills: { count_to_20: 0 }, lessonsSeen: true },
    leader: { skills: { count_to_20: 0 }, lessonsSeen: true },
    suggest: {
      suggestions: [
        { text: '[e2e] automated test suggestion (accepted)', status: 'accepted', reason: '[e2e] ok' },
        { text: '[e2e] automated test suggestion (rejected)', status: 'rejected', reason: '[e2e] not now' },
      ],
    },
    suggest_admin: { admin: true },
    // a pending suggestion for the admin review test (only with E2E_ADMIN=1)
    suggest_pend: {
      onlyWithAdmin: true,
      suggestions: [{ text: '[e2e] automated test suggestion (pending)', status: 'pending' }],
    },
    // /claude tab menu and roadmap (cycle 23; admin, so only with E2E_ADMIN=1)
    claude_admin: { admin: true },
    profile: { skills: { count_to_20: 3, before_after: 1 }, lessonsSeen: true },
    // cycle 57: players from before the age question
    asks_age: { asksAge: true, lessonsSeen: true },
    asks_age_kid: { asksAge: true, lessonsSeen: true },
    deleteme: { skills: { count_to_20: 1 }, lessonsSeen: true },
    pwa: {},
    worlds: { worldsDone: 3, lessonsSeen: true },
    // cycle 31: small-phone layout, the time_clock match flow and the slider value bubble
    layout: { worldsDone: 3, skills: { sequences: 3, fraction_of_shape: 3, money_change: 3, sets_venn: 0, matrix_operations: 0, ruffini_division: 0, complete_graph: 0, feasible_region: 0, triangle_angle_sum: 0, problems_fractions: 0, problems_geometry: 0 }, lessonsSeen: true },
    // cycle 24: an old account (before the world 12 release) that has world 12 unlocked
    newcontent: { registeredAt: '2026-01-01', worldsDone: 11, lessonsSeen: true },
    // cycle 26: an old account (before the extra-skills release) for the "skills" notice (no lesson
    // views, so the new skills still carry their New badges)
    newskills: { registeredAt: '2026-01-01', worldsDone: 12 },
    // cycle 27: an old account (before the world 13 release) with world 13 unlocked: it gets all
    // three notices, world 13's first (newest first)
    newworld13: { registeredAt: '2026-01-01', worldsDone: 12, lessonsSeen: true },
    // cycle 28: an old account (before the world 14 release) with world 14 unlocked: it gets all
    // four notices, world 14's first (newest first)
    newworld14: { registeredAt: '2026-01-01', worldsDone: 13, lessonsSeen: true },
    // cycle 29: an old account (before the world 15 release) with world 15 unlocked: it gets all
    // five notices, world 15's first (newest first)
    newworld15: { registeredAt: '2026-01-01', worldsDone: 14, lessonsSeen: true },
    // cycle 30: an old account (before the world 16 release) with world 16 unlocked: it gets all
    // six notices, world 16's first (newest first)
    newworld16: { registeredAt: '2026-01-01', worldsDone: 15, lessonsSeen: true },
    // cycle 37: an old account with world 16 unlocked: it gets all seven notices, the triangle skill's first
    newtriangle: { registeredAt: '2026-01-01', worldsDone: 15, lessonsSeen: true },
    // cycle 45: an old account with worlds 1–8 done before the word problems: they come open and lock nothing
    newstories: { registeredAt: '2026-01-01', worldsDone: 8, exceptSkills: WORD_PROBLEMS, lessonsSeen: true },
    // cycle 46: an old account that finished the 16 worlds: world 17 is open and announced first
    newworld17: { registeredAt: '2026-01-01', worldsDone: 16, lessonsSeen: true },
    // cycle 46: every world 17 skill, at phone widths (longest equations, Ruffini's table and lesson)
    algebra3: { worldsDone: 17, lessonsSeen: true },
    // cycle 48: an old account that finished the 17 worlds: world 18 is open and announced first
    newworld18: { registeredAt: '2026-01-01', worldsDone: 17, lessonsSeen: true },
    // cycle 48: every world 18 skill, at phone widths (graphs, asymptotes, statements)
    functions: { worldsDone: 18, lessonsSeen: true },
    // cycle 49: an old account that had finished the 17 worlds before linear programming came
    newlinprog: { registeredAt: '2026-01-01', worldsDone: 17, exceptSkills: LINPROG, lessonsSeen: true },
    // cycle 49: the three linear programming skills, at phone widths
    linprog: { worldsDone: 17, lessonsSeen: true },
    // cycle 45: everyday word problem practices (a whole story as the question)
    stories: { skills: { problems_add_sub: 0, problems_equations: 0 }, lessonsSeen: true },
    // cycle 30: a matrix_operations practice answered through the grid input
    matrix: { skills: { matrix_operations: 0 }, lessonsSeen: true },
    // cycle 37: a triangle_angle_sum practice (figure with vertex letters, "?", ticks, exterior angle)
    triangle: { skills: { triangle_angle_sum: 0 }, lessonsSeen: true },
    // cycle 38: a printable worksheet opened from the triangle lesson (preview, answer key, PDF, axe)
    worksheet: { skills: { triangle_angle_sum: 0 }, lessonsSeen: true },
    // cycle 39: the "In real life" card on an unlocked lesson (disclosure, axe)
    reallife: { skills: { add_within_100: 0 }, lessonsSeen: true },
    // cycle 40: edit and save the avatar (Profile), seen by a friend; no progress, so the crown,
    // headphones, star clip, gold frame and planets are all locked for avatar_a
    avatar_a: { friendsWith: ['avatar_b'] },
    avatar_b: {},
    // cycle 34: the planet overview (3 worlds done → planets by default, world 4 is current); one
    // role per viewport (the test plays a skill) and one for the "Planets | Map" switch
    planets_320: { worldsDone: 3, lessonsSeen: true },
    planets_390: { worldsDone: 3, lessonsSeen: true },
    planets_1280: { worldsDone: 3, lessonsSeen: true },
    planets_switch: { worldsDone: 3, lessonsSeen: true },
    // cycle 41: offline practice — download the pack, play offline, sync (only count_to_20 is
    // unlocked, so the pack holds that skill alone); a second user for axe on the offline banner
    offline: { skills: { count_to_20: 0 }, lessonsSeen: true },
    offline_axe: { skills: { count_to_20: 0 }, lessonsSeen: true },
    // cycle 34: an old account on the overview: "Take me there" opens the newest world's own map
    // (world 17 since cycle 49, for its three new skills)
    newplanets: { registeredAt: '2026-01-01', worldsDone: 17, lessonsSeen: true },
  })
  // @i18n: one user per language, with some progress so the pages have content
  for (const l of LOCALES) {
    // world 12 chart skills unlocked (cycle 24): the map and a chart question are checked too
    roles[`i18n_${l}`] = { locale: l, skills: { count_to_20: 3, before_after: 2, compare_numbers: 0, ...CHART_SKILLS, ...EXTRA_SKILLS, ...WORLD13_SKILLS, ...WORLD14_SKILLS, ...WORLD15_SKILLS, ...WORLD16_SKILLS, ...TRIANGLE_SKILLS, ...STORY_SKILLS, ...WORLD17_SKILLS, ...WORLD18_SKILLS, ...LINPROG_ROLE_SKILLS }, lessonsSeen: true }
  }
  // @a11y
  for (const c of A11Y_COMBOS) {
    roles[`a11y_${c}`] = {
      skills: { ...KIND_SKILLS, count_to_20: 3, before_after: 2, ...CHART_SKILLS, ...EXTRA_SKILLS, ...WORLD13_SKILLS, ...WORLD14_SKILLS, ...WORLD15_SKILLS, ...WORLD16_SKILLS, ...TRIANGLE_SKILLS, ...STORY_SKILLS, ...WORLD17_SKILLS, ...WORLD18_SKILLS, ...LINPROG_ROLE_SKILLS },
      lessonsSeen: true,
      theme: c.endsWith('d') ? 'dark' : 'light',
      friendsWith: [],
    }
  }
  // @a11y of the admin-only /claude tabs (only with E2E_ADMIN=1)
  roles.claude_a11y = { admin: true }
  roles.a11y_friend = { friendsWith: A11Y_COMBOS.map((c) => `a11y_${c}`) }
  // @deep (Backend agent's API suite): plain users, add more or richer roles as needed
  for (let i = 1; i <= 8; i++) roles[`deep_${i}`] = {}
  roles.deep_all = { worldsDone: 18, lessonsSeen: true } // World 13 since cycle 27, World 14 since cycle 28, World 15 since cycle 29, World 16 since cycle 30, World 17 since cycle 46, World 18 since cycle 48
  // @deep: daily challenge mixing every world; two friends (every skill unlocked) for duels
  roles.deep_daily = { worldsDone: 12, lessonsSeen: true }
  roles.deep_duel_a = { worldsDone: 12, lessonsSeen: true, friendsWith: ['deep_duel_b'] }
  roles.deep_duel_b = { worldsDone: 12, lessonsSeen: true }
  // @deep: malformed answers and concurrency on every kind (isolated XP per user)
  roles.deep_bad = { worldsDone: 12, lessonsSeen: true }
  roles.deep_conc = { worldsDone: 12, lessonsSeen: true }
  // @deep: content updates (cycle 24): an account older than the world 12 release
  roles.deep_news = { registeredAt: '2026-01-01', worldsDone: 12, lessonsSeen: true }
  // @deep: classroom (cycle 33): two teachers, pupils (one with world 1 done for exam/skill
  // assignments), an outsider, and a pupil for the join rate limit
  roles.deep_teach_a = { teacher: true }
  roles.deep_teach_b = { teacher: true }
  roles.deep_pupil_1 = { skills: { count_to_20: 0 }, lessonsSeen: true }
  roles.deep_pupil_2 = { skills: { count_to_20: 0 }, lessonsSeen: true }
  roles.deep_pupil_3 = {}
  roles.deep_pupil_4 = {}
  roles.deep_outsider = {}
  roles.deep_brute = {}
  // @load (k6): load_1..load_N with count_to_20 unlocked, only when E2E_LOAD_USERS=N
  for (let i = 1; i <= loadUsers; i++) roles[`load_${i}`] = { skills: { count_to_20: 0 }, lessonsSeen: true }
  return roles
}
