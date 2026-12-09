import { request, type FullConfig } from '@playwright/test'
import { mkdirSync, writeFileSync } from 'node:fs'
import { assertSafeTarget, baseUrlFromEnv } from './lib/guard.mjs'
import { hasRun, runDir, runMeta } from './lib/users'

/** Guard + health check; records the target version for the summary. */
export default async function globalSetup(config: FullConfig) {
  const base = assertSafeTarget(baseUrlFromEnv())
  const onlyUnit = config.projects.every((p) => p.name === 'unit') ||
    process.argv.some((a) => a === '--project=unit') ||
    (process.argv.includes('--project') && process.argv[process.argv.indexOf('--project') + 1] === 'unit')
  const reportDir = process.env.E2E_REPORT_DIR ?? 'reports'
  mkdirSync(reportDir, { recursive: true })
  if (onlyUnit) return
  const ctx = await request.newContext({ ignoreHTTPSErrors: true })
  let health: any = null
  for (let i = 0; i < 30; i++) {
    try {
      const r = await ctx.get(`${base}/api/health`, { timeout: 5000 })
      if (r.ok()) {
        health = await r.json()
        if (health?.ok) break
      }
    } catch {
      /* not up yet */
    }
    await new Promise((r) => setTimeout(r, 2000))
  }
  await ctx.dispose()
  if (!health?.ok) throw new Error(`${base}/api/health is not healthy`)
  const env = {
    baseUrl: base,
    version: health.version,
    runId: hasRun() ? runMeta().runId : null,
    runDir: runDir(),
    startedAt: new Date().toISOString(),
  }
  writeFileSync(`${reportDir}/env.json`, JSON.stringify(env, null, 2))
  console.log(`[e2e] target ${base} version ${health.version} run ${env.runId ?? '(none: seeded tests will fail)'}`)
}
