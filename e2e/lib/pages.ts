// The pages the @i18n and @a11y suites visit. `ready` is a selector that means "rendered".
export type PageDef = { name: string; path: (ids: Record<string, number>) => string; ready: string }

export const PUBLIC_PAGES: PageDef[] = [
  { name: 'home', path: () => '/', ready: '#main h1' },
  { name: 'login', path: () => '/login', ready: '#login' },
  { name: 'register', path: () => '/register', ready: '#username' },
  { name: 'privacy', path: () => '/privacy', ready: '#main h1' },
  { name: 'goodbye', path: () => '/goodbye', ready: '#main h1' },
  { name: 'not-found', path: () => '/no-such-page', ready: '#main h1' },
]

export const APP_PAGES: PageDef[] = [
  // cycle 34: the run's @i18n / @a11y roles have ≥3 worlds reached, so /learn opens the planet
  // overview; one world's own map (`/learn/world/<key>`) has the nodes
  { name: 'learn', path: () => '/learn', ready: '[data-testid="planet"], a.node' },
  { name: 'learn-world', path: () => '/learn/world/numbers', ready: 'a.node' },
  { name: 'lesson', path: (ids) => `/lesson/${ids.count_to_20}`, ready: '.practise-now' },
  { name: 'practice', path: (ids) => `/practice/${ids.before_after}`, ready: '.qcard' },
  // cycle 24: world 12 chart questions (every read_charts question has a bar chart / pictogram /
  // table, every pie_charts question a pie chart)
  { name: 'practice-bar-chart', path: (ids) => `/practice/${ids.read_charts}`, ready: '.qcard [data-testid="figure"]' },
  { name: 'practice-pie-chart', path: (ids) => `/practice/${ids.pie_charts}`, ready: '.qcard [data-testid="figure"]' },
  // cycle 26: every first (typed / choice) transformations question has a grid with the point or
  // triangle; time_clock and money_change questions show a clock / coins on some questions (time
  // and money inputs on the others)
  { name: 'practice-transformations', path: (ids) => `/practice/${ids.transformations}`, ready: '.qcard' },
  { name: 'practice-clock', path: (ids) => `/practice/${ids.time_clock}`, ready: '.qcard' },
  { name: 'practice-money', path: (ids) => `/practice/${ids.money_change}`, ready: '.qcard' },
  // cycle 27: world 13 — every typed / choice distance_midpoint question has a graph with the
  // points A and B (the skill has no interactive questions), so the first question has a figure
  { name: 'practice-coordinates', path: (ids) => `/practice/${ids.distance_midpoint}`, ready: '.qcard' },
  // cycle 28: world 14 — every log_basics question uses logarithms with subscript bases (`log₂ 8`,
  // `log₂ (1/8)`), typed with fraction / negative answers, or a match of logarithms and values
  { name: 'practice-logarithms', path: (ids) => `/practice/${ids.log_basics}`, ready: '.qcard' },
  // cycle 29: world 15 — every typed / choice area_under_curve question has a graph with the curve
  // and the shaded region(s); its match questions pair integrals `∫_0^2 (3x^2) dx` (limits as
  // sub/superscripts) with values. The first question may be a match, so wait for the card only.
  { name: 'practice-areas', path: (ids) => `/practice/${ids.area_under_curve}`, ready: '.qcard' },
  // cycle 30: world 16 — sets_venn questions with a Venn figure (counts, the asked "?", shaded
  // regions) and set notation; matrix_operations questions with matrices drawn as grids and the
  // matrix answer grid (or a match of entries). Wait for the card only.
  { name: 'practice-venn', path: (ids) => `/practice/${ids.sets_venn}`, ready: '.qcard' },
  { name: 'practice-matrix', path: (ids) => `/practice/${ids.matrix_operations}`, ready: '.qcard' },
  // cycle 37: world 8 — triangle_angle_sum questions draw a triangle with vertex letters A, B, C,
  // the given angles and the asked "?" (the true / false ones have no figure). Wait for the card only.
  { name: 'practice-triangle', path: (ids) => `/practice/${ids.triangle_angle_sum}`, ready: '.qcard' },
  // cycle 45: an everyday word problem — the prompt is a story of two or three sentences
  { name: 'practice-story', path: (ids) => `/practice/${ids.problems_add_sub}`, ready: '.qcard' },
  // cycle 46: world 17 — Ruffini's table (a table figure) and long polynomial divisions
  { name: 'practice-ruffini', path: (ids) => `/practice/${ids.ruffini_division}`, ready: '.qcard' },
  // cycle 48: world 18 — graphs with asymptotes, four small graphs, statements about a graph
  { name: 'practice-graphs', path: (ids) => `/practice/${ids.complete_graph}`, ready: '.qcard' },
  // cycle 49: shaded regions with solid and dashed borders, systems of inequalities
  { name: 'practice-region', path: (ids) => `/practice/${ids.feasible_region}`, ready: '.qcard' },
  { name: 'mistakes', path: () => '/mistakes', ready: '#main h1' },
  { name: 'daily', path: () => '/daily', ready: '#main h1' },
  { name: 'exam', path: () => '/exam/addition_subtraction', ready: '#main h1' },
  { name: 'badges', path: () => '/badges', ready: '#main h1' },
  { name: 'leaderboard', path: () => '/leaderboard', ready: '#main h1' },
  { name: 'friends', path: () => '/friends', ready: '#main h1' },
  { name: 'duels', path: () => '/duels', ready: '#main h1' },
  { name: 'live', path: () => '/live', ready: '#live-code' },
  { name: 'suggestions', path: () => '/suggestions', ready: '#main h1' },
  { name: 'profile', path: () => '/profile', ready: '#main h1' },
]
