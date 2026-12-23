import { describe, expect, it } from 'vitest'
import conf from '../nginx.conf?raw'

/** Body of the first `location <path> { … }` block (no nested blocks inside these locations). */
function locationBlock(path: string): string {
  const start = conf.indexOf(`location ${path} {`)
  expect(start, `location ${path} not found`).toBeGreaterThanOrEqual(0)
  return conf.slice(start, conf.indexOf('}', start))
}
const directives = (block: string) =>
  block
    .split('\n')
    .map((l) => l.replace(/#.*/, '').trim())
    .filter(Boolean)

describe('nginx.conf', () => {
  it('sends a single immutable Cache-Control for hashed assets (no `expires` duplicate)', () => {
    const lines = directives(locationBlock('/assets/'))
    expect(lines.filter((l) => /^expires\b/.test(l))).toEqual([])
    const cc = lines.filter((l) => /^add_header\s+Cache-Control\b/i.test(l))
    expect(cc).toEqual(['add_header Cache-Control "public, max-age=31536000, immutable" always;'])
    // the snippet re-adds the security headers (add_header in a block drops inherited ones)
    expect(lines).toContain('include /etc/nginx/snippets/security-headers.conf;')
  })

  it('never caches the HTML shell', () => {
    const lines = directives(locationBlock('/'))
    expect(lines.filter((l) => /^expires\b/.test(l))).toEqual([])
    expect(lines).toContain('add_header Cache-Control "no-cache" always;')
  })

  it('believes the visitor address only on the port of the host nginx', () => {
    expect(conf).toMatch(/map \$server_port \$client_ip \{\s+8081\s+\$http_x_forwarded_for;\s+default\s+\$remote_addr;\s+\}/)
    const lines = directives(locationBlock('/api/'))
    expect(lines).toContain('proxy_set_header X-Forwarded-For $client_ip;')
    expect(lines).toContain('proxy_set_header X-Real-IP $client_ip;')
    expect(conf).not.toContain('$proxy_add_x_forwarded_for')
  })
})
