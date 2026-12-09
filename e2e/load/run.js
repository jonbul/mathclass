// @load: k6 script (Docker image grafana/k6) — ~50 virtual players for 60 s, each doing
// login → start a practice session → answer its 10 questions → finish, again and again.
// Thresholds: p95 < 500 ms for the game requests (start/answer/finish), p95 < 2 s for login
// (argon2 by design), and < 1% failed requests overall (non-2xx/3xx or network errors).
//
// Users: pre-created by the e2e seed (E2E_LOAD_USERS=N → load_1..load_N with count_to_20
// unlocked), read from USERS_FILE (the run's users.json). VU i plays as load_((i-1) mod N + 1).
// By default each VU logs in ONCE (its first iteration), so a run against local QA with the
// production rate limits (10 logins/min per IP+login) never trips them; set LOGIN_EVERY=1 (CI,
// where the compose override raises RATE_LIMIT_LOGIN_MAX) to log in at the start of every
// iteration. Answers are well-formed but not solved (correctness is the @deep suite's job).
//
// Env: BASE_URL (default https://localhost:10010; refused for port 10000), USERS_FILE,
//      VUS (50), DURATION (60s), THINK (seconds between answers, 0.5), LOGIN_EVERY (0|1),
//      P95_MS (500), LOGIN_P95_MS (2000), MAX_FAIL (0.01). TLS: K6_INSECURE_SKIP_TLS_VERIFY=true for self-signed QA/CI.
import http from 'k6/http'
import { check, fail, sleep } from 'k6'
import { Counter, Trend } from 'k6/metrics'

const BASE = (__ENV.BASE_URL || 'https://localhost:10010').replace(/\/+$/, '')
if (/:10000(\/|$)/.test(BASE) || (/jonbul\.ddns\.net/.test(BASE) && !/:10010(\/|$)/.test(BASE))) {
  throw new Error(`[release guard] refusing to load-test ${BASE}`)
}
const META = JSON.parse(open(__ENV.USERS_FILE || '/run/users.json'))
const USERS = Object.keys(META.users)
  .filter((r) => /^load_\d+$/.test(r))
  .sort((a, b) => Number(a.slice(5)) - Number(b.slice(5)))
  .map((r) => META.users[r].username)
if (!USERS.length) throw new Error('no load_N users in USERS_FILE (seed with E2E_LOAD_USERS=N)')

const VUS = Number(__ENV.VUS || 50)
const THINK = Number(__ENV.THINK || 0.5)
const LOGIN_EVERY = __ENV.LOGIN_EVERY === '1'

export const options = {
  scenarios: {
    players: { executor: 'constant-vus', vus: VUS, duration: __ENV.DURATION || '60s', gracefulStop: '30s' },
  },
  // keep the VU's login cookie between iterations (k6 clears the jar per iteration by default)
  noCookiesReset: true,
  thresholds: {
    // game requests (start / answer / finish)
    'http_req_duration{kind:game}': [`p(95)<${Number(__ENV.P95_MS || 500)}`],
    // login hashes the password with argon2 on purpose (~0.1–1 s under load): own budget
    'http_req_duration{kind:login}': [`p(95)<${Number(__ENV.LOGIN_P95_MS || 2000)}`],
    http_req_failed: [`rate<${Number(__ENV.MAX_FAIL || 0.01)}`],
    checks: ['rate>0.99'],
  },
  insecureSkipTLSVerify: true,
  summaryTrendStats: ['avg', 'min', 'med', 'p(90)', 'p(95)', 'p(99)', 'max'],
}

const sessions = new Counter('sessions_finished')
const answerTime = new Trend('answer_duration', true)

const JSON_HDR = { headers: { 'Content-Type': 'application/json' } }

export function setup() {
  // skill id of count_to_20 (ids differ between databases), read with the first user's login
  const r = http.post(`${BASE}/api/auth/login`, JSON.stringify({ login: USERS[0], password: META.password }), JSON_HDR)
  if (r.status !== 200) fail(`setup login failed: ${r.status} ${r.body}`)
  const cur = http.get(`${BASE}/api/curriculum`)
  if (cur.status !== 200) fail(`curriculum: ${cur.status}`)
  for (const w of cur.json('worlds')) for (const s of w.skills) if (s.key === 'count_to_20') return { skillId: s.id }
  fail('count_to_20 not found')
}

/** A well-formed answer for any question kind. */
function anyAnswer(q) {
  switch (q.kind) {
    case 'choice':
      return q.choices[Math.floor(Math.random() * q.choices.length)]
    case 'match':
      return q.match.left.map((_, i) => i).join(',')
    case 'order':
      return q.order.items.map((_, i) => i).join(',')
    case 'number_line':
      return q.number_line.min
    default:
      return String(1 + Math.floor(Math.random() * 20))
  }
}

let loggedIn = false

export default function (data) {
  const user = USERS[(__VU - 1) % USERS.length]
  if (LOGIN_EVERY || !loggedIn) {
    const r = http.post(`${BASE}/api/auth/login`, JSON.stringify({ login: user, password: META.password }), {
      ...JSON_HDR,
      tags: { name: 'login', kind: 'login' },
    })
    if (!check(r, { 'login 200': (x) => x.status === 200 })) {
      sleep(1)
      return
    }
    loggedIn = true
  }
  const s = http.post(`${BASE}/api/skills/${data.skillId}/sessions`, null, { tags: { name: 'start', kind: 'game' } })
  if (!check(s, { 'start 200': (x) => x.status === 200 })) {
    sleep(1)
    return
  }
  const sess = s.json()
  for (const q of sess.questions) {
    sleep(THINK * (0.5 + Math.random()))
    const a = http.post(
      `${BASE}/api/sessions/${sess.session_id}/answer`,
      JSON.stringify({ question_id: q.id, answer: anyAnswer(q) }),
      { ...JSON_HDR, tags: { name: 'answer', kind: 'game' } },
    )
    answerTime.add(a.timings.duration)
    check(a, { 'answer 200': (x) => x.status === 200 })
  }
  const f = http.post(`${BASE}/api/sessions/${sess.session_id}/finish`, null, { tags: { name: 'finish', kind: 'game' } })
  if (check(f, { 'finish 200': (x) => x.status === 200 })) sessions.add(1)
  sleep(THINK)
}
