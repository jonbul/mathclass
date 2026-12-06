import { describe, expect, it } from 'vitest'
import {
  TYPED_KEY,
  inputHintKey,
  inputMode,
  keyLabel,
  keypadLayout,
  negativesPossible,
  sanitizeAnswer,
} from '@/utils/answer'

const D = ['1', '2', '3', '4', '5', '6', '7', '8', '9']

describe('keypadLayout per input type', () => {
  it('integer: digits only, plus minus when negatives are possible', () => {
    expect(keypadLayout({ input: 'integer', decimal: ',', negatives: false })).toEqual({
      keys: [...D, '0'],
      backSpan: 2,
    })
    expect(keypadLayout({ input: 'integer', decimal: ',', negatives: true })).toEqual({
      keys: [...D, '-', '0'],
      backSpan: 1,
    })
  })
  it('decimal: locale separator, no fraction bar or colon', () => {
    const en = keypadLayout({ input: 'decimal', decimal: '.', negatives: false }).keys
    const es = keypadLayout({ input: 'decimal', decimal: ',', negatives: false }).keys
    expect(en).toContain('.')
    expect(en).not.toContain(',')
    expect(es).toContain(',')
    expect(es).not.toContain('.')
    for (const k of ['/', ':', '-']) expect(es).not.toContain(k)
  })
  it('fraction: shows the fraction bar, no decimal key', () => {
    const { keys, backSpan } = keypadLayout({ input: 'fraction', decimal: ',', negatives: false })
    expect(keys).toContain('/')
    expect(keys).not.toContain(',')
    expect(keys).not.toContain(':')
    expect(keys).not.toContain('-')
    expect((keys.length + backSpan) % 3).toBe(0)
  })
  it('ratio: shows the colon, never minus', () => {
    const { keys } = keypadLayout({ input: 'ratio', decimal: '.', negatives: true })
    expect(keys).toContain(':')
    expect(keys).not.toContain('/')
    expect(keys).not.toContain('-')
    expect(keys).not.toContain('.')
  })
  it('no input field → the previous generic pad', () => {
    expect(keypadLayout({ decimal: ',', negatives: false })).toEqual({
      keys: [...D, '-', '0', ',', '/'],
      backSpan: 2,
    })
    expect(keypadLayout({ input: null, decimal: '.', negatives: false }).keys).toContain('.')
  })
  it('backspace always completes the last row of the 3-column grid', () => {
    for (const input of ['integer', 'decimal', 'fraction', 'ratio', undefined] as const)
      for (const negatives of [true, false]) {
        const { keys, backSpan } = keypadLayout({ input, decimal: ',', negatives })
        expect((keys.length + backSpan) % 3, `${input}/${negatives}`).toBe(0)
      }
  })
  it('labels the minus key with a real minus sign', () => {
    expect(keyLabel('-')).toBe('−')
    expect(keyLabel('/')).toBe('/')
  })
})

describe('negativesPossible', () => {
  it('is true in the integers world', () => {
    expect(negativesPossible('integers_powers', '3 + 4 = ?')).toBe(true)
  })
  it('detects signed numbers but not subtraction', () => {
    expect(negativesPossible('w', '−3 + 5 = ?')).toBe(true)
    expect(negativesPossible('w', '4 × (−2) = ?')).toBe(true)
    expect(negativesPossible('w', '5 + −3 = ?')).toBe(true)
    expect(negativesPossible('w', '12 − 5 = ?')).toBe(false)
    expect(negativesPossible(undefined, '3/4 + 1/4 = ?')).toBe(false)
  })
})

describe('answer typing', () => {
  it('allows the ratio colon and normalises a typed minus sign', () => {
    expect(sanitizeAnswer('3:4')).toBe('3:4')
    expect(sanitizeAnswer('−7')).toBe('-7')
    expect(sanitizeAnswer('3 : 4x')).toBe('3 : 4')
  })
  it('physical keys include the colon', () => {
    for (const k of ['7', ',', '.', '-', '/', ':']) expect(TYPED_KEY.test(k)).toBe(true)
    expect(TYPED_KEY.test('a')).toBe(false)
  })
})

describe('hint and inputmode per input type', () => {
  it('picks the matching hint key', () => {
    expect(inputHintKey('integer', false)).toBe('practice.hintInteger')
    expect(inputHintKey('integer', true)).toBe('practice.hintNegative')
    expect(inputHintKey('decimal', false)).toBe('practice.hintDecimal')
    expect(inputHintKey('fraction', false)).toBe('practice.hintFraction')
    expect(inputHintKey('ratio', false)).toBe('practice.hintRatio')
    expect(inputHintKey(undefined, false)).toBe('practice.inputHint')
  })
  it('uses a keyboard that has the needed symbols', () => {
    expect(inputMode('integer', false)).toBe('numeric')
    expect(inputMode('integer', true)).toBe('text')
    expect(inputMode('decimal', false)).toBe('decimal')
    expect(inputMode('fraction', false)).toBe('text')
    expect(inputMode('ratio', false)).toBe('text')
    expect(inputMode(undefined, false)).toBe('decimal')
  })
})
