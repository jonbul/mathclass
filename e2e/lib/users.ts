// Run users created by seed/plan.mjs + seed/apply.sh (see seed/roles.mjs for the roles).
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

export type RunUser = {
  role: string
  username: string
  email: string
  /** Raw `mc_session` token of a session created by the seed (null for noSession roles). */
  token: string | null
  admin: boolean
  locale: string
}
export type RunMeta = {
  runId: string
  prefix: string
  password: string
  createdAt: string
  admin: boolean
  users: Record<string, Omit<RunUser, 'role'>>
}

const E2E_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')

/** The run directory: E2E_RUN_DIR, else the newest e2e/.run/<id> (handy when iterating locally). */
export function runDir(): string | null {
  if (process.env.E2E_RUN_DIR) return resolve(process.env.E2E_RUN_DIR)
  const base = join(E2E_ROOT, '.run')
  if (!existsSync(base)) return null
  const dirs = readdirSync(base)
    .map((d) => join(base, d))
    .filter((d) => existsSync(join(d, 'users.json')))
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)
  return dirs[0] ?? null
}

let cached: RunMeta | null = null
export function runMeta(): RunMeta {
  if (cached) return cached
  const dir = runDir()
  const file = dir && join(dir, 'users.json')
  if (!file || !existsSync(file)) {
    throw new Error(
      'No seeded e2e run found. Run the suite through ops/e2e.sh (local QA) or plan + apply the seed first:\n' +
        '  node seed/plan.mjs --out .run/<id> && seed/apply.sh .run/<id>/seed.sql docker mathclass-qa-db-1\n' +
        'then set E2E_RUN_DIR=.run/<id>.',
    )
  }
  cached = JSON.parse(readFileSync(file, 'utf8')) as RunMeta
  return cached
}

export function hasRun(): boolean {
  try {
    runMeta()
    return true
  } catch {
    return false
  }
}

export function runUser(role: string): RunUser {
  const meta = runMeta()
  const u = meta.users[role]
  if (!u) throw new Error(`role "${role}" is not in this run (admin roles only exist with E2E_ADMIN=1; add new roles in seed/roles.mjs)`)
  return { role, ...u }
}

export function runPassword(): string {
  return runMeta().password
}

/** A fresh, unique username for users a test creates itself (e.g. through the register form). */
export function freshUsername(tag: string): string {
  const meta = runMeta()
  const rnd = Math.random().toString(36).slice(2, 5)
  const name = `${meta.prefix}${tag}${rnd}`
  if (name.length > 24) throw new Error(`username too long: ${name}`)
  return name
}
