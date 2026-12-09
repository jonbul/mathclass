#!/usr/bin/env node
// Markdown summary of one or more Playwright JSON reports (+ optional k6 summary export).
// Used for the GitHub job summary and for .state/e2e/last-summary.md (ops/e2e.sh).
//
//   node ci/summary.mjs [--title T] [--json a.json --json b.json …] [--env env.json]
//                       [--k6 summary.json] [--elapsed seconds] [--report path]
import { existsSync, readFileSync } from 'node:fs'

const args = process.argv.slice(2)
const all = (name) => args.flatMap((a, i) => (a === name ? [args[i + 1]] : []))
const one = (name) => all(name)[0]

const SUITES = ['@smoke', '@full', '@i18n', '@a11y', '@deep', '@unit']
const readJson = (f) => {
  try {
    return f && existsSync(f) ? JSON.parse(readFileSync(f, 'utf8')) : null
  } catch {
    return null
  }
}

function* walk(suite, parents = []) {
  for (const s of suite.suites ?? []) yield* walk(s, [...parents, s.title])
  for (const spec of suite.specs ?? []) yield { spec, parents }
}

const rows = new Map() // `${suite}|${project}` → counts
const failures = []
const flaky = []
let axeSerious = 0
let axeOther = 0
let axeScans = 0
let reports = 0

for (const file of all('--json')) {
  const rep = readJson(file)
  if (!rep) continue
  reports++
  for (const top of rep.suites ?? []) {
    for (const { spec, parents } of walk(top, [top.title])) {
      const tags = [...(spec.tags ?? []).map((t) => (t.startsWith('@') ? t : '@' + t)), ...(spec.title.match(/@\w+/g) ?? [])]
      const suite = SUITES.find((s) => tags.includes(s)) ?? '(untagged)'
      for (const t of spec.tests ?? []) {
        const key = `${suite}|${t.projectName}`
        const r = rows.get(key) ?? { suite, project: t.projectName, passed: 0, failed: 0, flaky: 0, skipped: 0, ms: 0 }
        const results = t.results ?? []
        r.ms += results.reduce((a, x) => a + (x.duration ?? 0), 0)
        const outcome = t.status // expected | unexpected | flaky | skipped
        if (outcome === 'expected') r.passed++
        else if (outcome === 'flaky') {
          r.flaky++
          flaky.push(`${t.projectName} › ${[...parents.slice(1), spec.title].join(' › ')}`)
        } else if (outcome === 'skipped') r.skipped++
        else {
          r.failed++
          const err = results.at(-1)?.error?.message ?? results.at(-1)?.errors?.[0]?.message ?? ''
          failures.push({
            name: `${t.projectName} › ${[...parents.slice(1), spec.title].join(' › ')}`,
            file: `${spec.file}:${spec.line}`,
            error: err.replace(/\u001b\[[0-9;]*m/g, '').split('\n').filter(Boolean).slice(0, 3).join(' ⏎ ').slice(0, 300),
          })
        }
        for (const a of t.annotations ?? []) {
          if (a.type === 'axe-serious') axeSerious += Number(a.description) || 0
          if (a.type === 'axe-other') axeOther += Number(a.description) || 0
          if (a.type === 'axe-scans') axeScans += Number(a.description) || 0
        }
        rows.set(key, r)
      }
    }
  }
}

const env = readJson(one('--env'))
const k6 = readJson(one('--k6'))
const out = []
out.push(`## ${one('--title') ?? 'MathClass e2e'}`)
out.push('')
if (env) out.push(`Target \`${env.baseUrl}\` · version \`${env.version}\` · run \`${env.runId ?? '-'}\` · ${env.startedAt}`)
if (one('--elapsed')) out.push(`Wall time: ${Math.round(Number(one('--elapsed')))} s`)
out.push('')
const list = [...rows.values()].sort((a, b) => SUITES.indexOf(a.suite) - SUITES.indexOf(b.suite) || a.project.localeCompare(b.project))
if (!reports && all('--json').length) out.push(`**❌ FAILED** — no Playwright report found${one('--status') ? ` (exit ${one('--status')})` : ''}.`)
else if (reports) {
  const tot = list.reduce((a, r) => ({ p: a.p + r.passed, f: a.f + r.failed, k: a.k + r.flaky, s: a.s + r.skipped }), { p: 0, f: 0, k: 0, s: 0 })
  const bad = tot.f || (one('--status') && one('--status') !== '0')
  out.push(`**${bad ? '❌ FAILED' : '✅ PASSED'}** — ${tot.p} passed, ${tot.f} failed, ${tot.k} flaky, ${tot.s} skipped`)
  out.push('')
  out.push('| suite | project | passed | failed | flaky | skipped | test time |')
  out.push('|---|---|---:|---:|---:|---:|---:|')
  for (const r of list) out.push(`| ${r.suite} | ${r.project} | ${r.passed} | ${r.failed} | ${r.flaky} | ${r.skipped} | ${(r.ms / 1000).toFixed(0)} s |`)
}
if (axeScans) {
  out.push('')
  out.push(`Axe: ${axeScans} scans, **${axeSerious} serious/critical** violations, ${axeOther} minor/moderate (reported, not failing).`)
}
if (k6?.metrics) {
  const d = k6.metrics.http_req_duration ?? {}
  const f = k6.metrics.http_req_failed ?? {}
  const reqs = k6.metrics.http_reqs ?? {}
  const p95 = d['p(95)'] ?? d.values?.['p(95)']
  const rate = f.value ?? f.rate ?? f.values?.rate
  out.push('')
  out.push(`Load (k6): p95 **${p95 != null ? Number(p95).toFixed(0) + ' ms' : '?'}**, error rate **${rate != null ? (rate * 100).toFixed(2) + ' %' : '?'}**, ${reqs.count ?? reqs.values?.count ?? '?'} requests.`)
}
if (failures.length) {
  out.push('')
  out.push('### Failures')
  for (const f of failures.slice(0, 30)) out.push(`- **${f.name}** (\`${f.file}\`): ${f.error}`)
  if (failures.length > 30) out.push(`- … and ${failures.length - 30} more`)
}
if (flaky.length) {
  out.push('')
  out.push('### Flaky (passed on retry)')
  for (const f of flaky.slice(0, 20)) out.push(`- ${f}`)
}
if (one('--report')) {
  out.push('')
  out.push(`HTML report: \`${one('--report')}\``)
}
process.stdout.write(out.join('\n') + '\n')
