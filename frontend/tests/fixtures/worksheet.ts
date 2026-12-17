// Cycle 38: a worksheet payload in the docs/API.md "Worksheets" shape, one question of every paper
// form (write with a figure, time, point, choice with labels, match, order, number line, matrix).
// Used by the unit tests and by scripts/render-worksheet (preview / PDF screenshots).
import type { Worksheet, WorksheetQuestion } from '@/api/types'

export const L = (en: string, more: Partial<Record<'es' | 'eu' | 'ca' | 'gl', string>> = {}) => ({
  en,
  es: more.es ?? `${en} (es)`,
  eu: more.eu ?? `${en} (eu)`,
  ca: more.ca ?? `${en} (ca)`,
  gl: more.gl ?? `${en} (gl)`,
})

const base = {
  input: 'integer' as const,
  instruction: null,
  figure: null,
  choices: null,
  match: null,
  order: null,
  number_line: null,
  matrix: null,
  working: null,
}
const ans = (text: string, over: Partial<WorksheetQuestion['answer']> = {}) => ({ text, letter: null, label: null, letters: null, ...over })

export function worksheetQuestions(): WorksheetQuestion[] {
  return [
    {
      ...base,
      number: 1,
      format: 'write',
      prompt: L('Find the missing angle', { es: 'Halla el ángulo que falta' }),
      expression: 'x = ?',
      figure: { type: 'triangle', points: [[0, 0], [10, 0], [4, 6]], right_angle: null, height: false, labels: {}, angles: { A: '50°', B: '60°', C: '?' }, names: true } as never,
      answer: ans('70'),
      working: L('180 − 50 − 60 = 70'),
    },
    { ...base, number: 2, format: 'write', input: 'time', prompt: L('What time is it?'), expression: '', figure: { type: 'clock', hour: 3, minute: 5 } as never, answer: ans('3:05') },
    { ...base, number: 3, format: 'write', input: 'point', prompt: L('Write the point'), expression: 'P = ?', answer: ans('(3, -2)') },
    {
      ...base,
      number: 4,
      format: 'choice',
      input: 'choice',
      prompt: L('True or false?'),
      instruction: L('Circle the letter of the right answer.', { es: 'Rodea la letra de la respuesta correcta.' }),
      expression: '7 × 8 = 56',
      choices: [
        { letter: 'A', text: 'T', label: L('True', { es: 'Verdadero' }) },
        { letter: 'B', text: 'F', label: L('False', { es: 'Falso' }) },
      ],
      answer: ans('T', { letter: 'A', label: L('True', { es: 'Verdadero' }) }),
    },
    {
      ...base,
      number: 5,
      format: 'choice',
      input: 'choice',
      prompt: L('Choose the result'),
      instruction: L('Circle the letter of the right answer.'),
      expression: '3/4 + 1/8',
      choices: [
        { letter: 'A', text: '7/8', label: null },
        { letter: 'B', text: '4/12', label: null },
        { letter: 'C', text: '1', label: null },
      ],
      answer: ans('7/8', { letter: 'A' }),
    },
    {
      ...base,
      number: 6,
      format: 'match',
      input: 'match',
      prompt: L('Match each product with its result'),
      instruction: L('Write the letter of its partner next to each number.'),
      expression: '',
      match: { left: ['7 × 8', '6 × 9', '4 × 7'], right: [{ letter: 'A', text: '54' }, { letter: 'B', text: '28' }, { letter: 'C', text: '56' }] },
      answer: ans('1 → C, 2 → A, 3 → B', { letters: ['C', 'A', 'B'] }),
    },
    {
      ...base,
      number: 7,
      format: 'order',
      input: 'order',
      prompt: L('Order the fractions, smallest first'),
      instruction: L('Write the letters in the right order.'),
      expression: '',
      order: { items: [{ letter: 'A', text: '3/4' }, { letter: 'B', text: '1/2' }, { letter: 'C', text: '1/3' }], direction: 'asc' },
      answer: ans('1/3 < 1/2 < 3/4', { letters: ['C', 'B', 'A'] }),
    },
    {
      ...base,
      number: 8,
      format: 'number_line',
      input: 'number_line',
      prompt: L('Mark 3/4 on the number line'),
      instruction: L('Mark the answer on the number line with an arrow.'),
      expression: '3/4',
      number_line: { min: '0', max: '1', step: '1/4', labels: ['0', '1/2', '1'] },
      answer: ans('3/4'),
    },
    {
      ...base,
      number: 9,
      format: 'matrix',
      input: 'matrix',
      prompt: L('Add the matrices'),
      instruction: L('Write a number in every box of the matrix.'),
      expression: '[[1, 2], [3, 4]] + [[0, -4], [0, 0]]',
      matrix: { rows: 2, cols: 2 },
      answer: ans('[[1, -2], [3, 4]]'),
    },
    { ...base, number: 10, format: 'write', prompt: L('Work it out'), expression: '47 + 38 = ?', answer: ans('85') },
  ]
}

export function worksheet(over: Partial<Worksheet> = {}): Worksheet {
  return {
    skill_id: 5,
    skill_key: 'mixed',
    title: L('Mixed practice', { es: 'Práctica mixta' }),
    world: { id: 2, key: 'w2', title: L('World 2', { es: 'Mundo 2' }) },
    seed: 'K7P2QX',
    count: 10,
    instructions: L('Answer every question in the space given. Show your working.', { es: 'Responde en el espacio. Muestra tus cálculos.' }),
    questions: worksheetQuestions(),
    ...over,
  }
}
