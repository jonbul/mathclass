/// Cycle 11 leftover: the triangle's height label "h" never overlaps a side, the dashed height,
/// the foot's square or another label (tall narrow triangles used to put it across side CA).
import { describe, expect, it } from 'vitest'
import { FONT, figureModel, textWidth, type FigLabel, type FigModel } from '@/utils/figure'

type P = [number, number]
/** Text box of a label (same upper-bound metrics the drawing uses). Independent of figure.ts. */
function box(l: FigLabel): [number, number, number, number] {
  const w = textWidth(l.text)
  const left = l.anchor === 'start' ? l.x : l.anchor === 'end' ? l.x - w : l.x - w / 2
  return [left, l.y - FONT / 2, left + w, l.y + FONT / 2]
}
/** Segment p→q against box b, by sampling (deliberately not the code under test). */
function hits(p: P, q: P, b: number[], m = 1): boolean {
  const n = 200
  for (let i = 0; i <= n; i++) {
    const x = p[0] + ((q[0] - p[0]) * i) / n
    const y = p[1] + ((q[1] - p[1]) * i) / n
    if (x > b[0] - m && x < b[2] + m && y > b[1] - m && y < b[3] + m) return true
  }
  return false
}
const inside = (poly: P[], p: P) => {
  let c = false
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]
    const [xj, yj] = poly[j]
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) c = !c
  }
  return c
}
const overlap = (a: number[], b: number[]) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
/** All M/L segments of a path. */
function segments(d: string): [P, P][] {
  const out: [P, P][] = []
  for (const sub of d.split('M').slice(1)) {
    const n = sub.match(/-?\d+(?:\.\d+)?/g)!.map(Number)
    const pts: P[] = []
    for (let i = 0; i + 1 < n.length; i += 2) pts.push([n[i], n[i + 1]])
    if (/Z/.test(sub)) pts.push(pts[0])
    for (let i = 0; i + 1 < pts.length; i++) out.push([pts[i], pts[i + 1]])
  }
  return out
}

function problems(mm: FigModel, h: string): string[] {
  const out: string[] = []
  const hl = mm.labels.find((l) => l.text === h)
  if (!hl) return ['no h label']
  const hb = box(hl)
  // every drawn line (sides, dashed height, the foot's square, base extension), except the
  // filled area path (same outline as the side path)
  for (const p of mm.paths.filter((p) => !p.cls.startsWith('fill'))) {
    for (const [a, b] of segments(p.d)) if (hits(a, b, hb)) out.push(`h touches ${p.cls} ${a}→${b}`)
  }
  for (const o of mm.labels) if (o !== hl && overlap(hb, box(o))) out.push(`h overlaps label ${o.text}`)
  // beside the dashed line it must be inside the triangle (just outside a side it would read as
  // that side's length) unless the dashed line itself runs outside the triangle
  const dash = mm.paths.find((p) => p.cls === 'line dash')!
  const [[top]] = segments(dash.d)
  const dimension = mm.paths.some((p) => p.cls === 'line thin')
  const cy = (hb[1] + hb[3]) / 2
  if (!dimension && !inside(mm.outline as P[], [(hb[0] + hb[2]) / 2, cy]) && inside(mm.outline as P[], [top[0], cy]))
    out.push('h is outside the triangle, next to a side')
  // and it is inside the drawing
  const [vx, vy, vw, vh] = mm.viewBox.split(' ').map(Number)
  if (hb[0] < vx || hb[2] > vx + vw || hb[1] < vy || hb[3] > vy + vh) out.push('h outside the viewBox')
  return out
}

/** The backend's "triangle with a height inside" (backend/src/generators/world8.rs), every case. */
function generated() {
  const triples: [number, number, number][] = [
    [3, 4, 5], [6, 8, 10], [5, 12, 13], [9, 12, 15], [8, 15, 17], [12, 16, 20], [7, 24, 25], [15, 20, 25],
  ]
  const pairs = triples.flatMap(([a, b, c]) => [[a, b, c], [b, a, c]] as [number, number, number][]).filter((x) => x[0] <= 12 && x[1] <= 12)
  const out: { points: P[]; labels: Record<string, string> }[] = []
  for (const [p, h, s] of pairs) {
    for (let add = 2; add <= 10; add++) {
      let base = p + add
      if ((base * h) % 2 === 1) base += 1
      out.push({ points: [[0, 0], [base, 0], [p, h]], labels: { AB: `${base} cm`, h: `${h} cm`, CA: `${s} cm` } })
    }
  }
  return out
}

const tri = (points: P[], labels: Record<string, string>) =>
  figureModel({ type: 'triangle', points, height: true, highlight: 'area', labels }) as FigModel

describe('triangle height label never collides (cycle 11)', () => {
  it('the reported tall narrow triangle [[0,0],[7,0],[5,12]]', () => {
    const mm = tri([[0, 0], [7, 0], [5, 12]], { AB: '7 cm', h: '12 cm', CA: '13 cm' })
    expect(problems(mm, '12 cm')).toEqual([])
  })

  it('every triangle the generator can make, in every locale notation', () => {
    const all = generated()
    expect(all.length).toBeGreaterThan(60)
    for (const g of all) {
      for (const loc of ['en', 'es'] as const) {
        const mm = figureModel({ type: 'triangle', points: g.points, height: true, highlight: 'area', labels: g.labels }, loc) as FigModel
        expect(problems(mm, g.labels.h), JSON.stringify(g.points)).toEqual([])
      }
    }
  })

  it('a wide sweep of apex positions, heights and label lengths (incl. obtuse feet and all three side labels)', () => {
    let n = 0
    for (const base of [3, 5, 8, 12, 20]) {
      for (const apexX of [-4, 0, 1, base / 3, base / 2, base - 1, base, base + 3]) {
        for (const h of [1, 2, 4, 7, 12, 20, 30]) {
          for (const labels of <Record<string, string>[]>[{ h: 'h' }, { h: `${h} cm`, AB: `${base} cm` }, { h: '12.5 cm', AB: `${base} cm`, BC: '9 cm', CA: '11 cm' }]) {
            const mm = tri([[0, 0], [base, 0], [apexX, h]], labels)
            expect(problems(mm, labels.h), JSON.stringify({ base, apexX, h, labels })).toEqual([])
            n++
          }
        }
      }
    }
    expect(n).toBeGreaterThan(800)
  })

  it('keeps the classic placement when there is room: beside the dashed line at half height', () => {
    const mm = tri([[0, 0], [8, 0], [3, 4]], { AB: '8 cm', CA: '5 cm', h: '4 cm' })
    const [, , C] = mm.outline
    const h = mm.labels.find((l) => l.text === '4 cm')!
    expect(h.anchor).toBe('start')
    expect(h.x).toBeGreaterThan(C[0])
    expect(h.y).toBeCloseTo((C[1] + mm.outline[0][1]) / 2, 1)
    // no dimension line needed
    expect(mm.paths.filter((p) => p.cls === 'line thin')).toHaveLength(0)
  })

  it('a very narrow triangle measures the height outside with a dimension line', () => {
    const mm = tri([[0, 0], [2, 0], [1, 20]], { AB: '2 cm', h: '20 cm' })
    const [A, B, C] = mm.outline
    const dim = mm.paths.find((p) => p.cls === 'line thin')!
    expect(dim).toBeTruthy()
    const [[top, bottom]] = segments(dim.d)
    expect(top[1]).toBeCloseTo(C[1], 0)
    expect(bottom[1]).toBeCloseTo(A[1], 0)
    expect(top[0]).toBeGreaterThan(Math.max(A[0], B[0], C[0]))
    const h = mm.labels.find((l) => l.text === '20 cm')!
    expect(h.x).toBeGreaterThan(top[0])
  })
})
