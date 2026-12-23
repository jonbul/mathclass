// Independent @deep solver for the everyday word problems (cycle 45). A question is only its story:
// it is recognised by a phrase of the English text and solved with the numbers read from the text,
// in reading order (`#1`, `#2`, …; a fraction such as 3/4 is one number). Written from the stories,
// never from the server's tables. One line per situation.

import { Q, exact, fail, parseQ, solveX } from './solver-core'

export type StoryQuestion = { kind: string; input?: string; prompt: { en: string }; expression: string; choices?: string[] | null }

type Rule = [phrase: RegExp, solution: string | ((n: Q[]) => Q)]

const RULES: Record<string, Rule[]> = {
  problems_add_sub: [
    [/people on a bus\. At the next stop, .* more get on/, '#1 + #2'],
    [/stickers and you give .* to a friend/, '#1 − #2'],
    [/Her brother is .* years older/, '#1 + #2'],
    [/How many more apples than pears/, '#1 − #2'],
    [/pages do you have left to read/, '#1 − #2'],
    [/board game costs .* You have saved/, '#1 − #2'],
    [/cars have just left a car park/, '#1 + #2'],
    [/buy a book for .* and a notebook/, '#1 − #2 − #3'],
    [/train carriage\. .* get off and .* get on/, '#1 − #2 + #3'],
    [/By how many points does your team win/, '#1 + #2 − #3'],
    [/girls and .* boys in a swimming club/, '#1 + #2'],
    [/years old\. You go to the fair with/, '#2 − #3'],
  ],
  problems_mul_div: [
    [/coloured pencils in each box/, '#1 × #2'],
    [/strawberries are shared equally/, '#1 ÷ #2'],
    [/they make teams of/, '#1 ÷ #2'],
    [/rows with .* seats in each row/, '#1 × #2'],
    [
      /smallest number of cars they need/,
      ([people, seats]) => {
        let cars = Q.of(0)
        for (; cars.mul(seats).cmp(people) < 0; ) cars = cars.add(Q.of(1))
        return cars
      },
    ],
    [
      /How many biscuits are left over/,
      ([left, bag]) => {
        for (; left.cmp(bag) >= 0; ) left = left.sub(bag)
        return left
      },
    ],
    [/pay with a 50-euro note/, '#3 − #1 × #2'],
    [/cards in each and .* loose cards/, '#1 × #2 + #3'],
    [/crates of oranges/, '#1 × #2 − #3'],
    [/They share the cost equally/, '(#2 + #3) ÷ #1'],
    [/buys .* footballs at/, '#2 × #3'],
    [/rolls and sells them in bags/, '#1 ÷ #2 × #3'],
  ],
  problems_fractions: [
    [/What fraction of the pizza is left/, '(#1 − #2) ÷ #1'],
    [/of them walk to school/, '#1 × #2'],
    [/of a cake and your friend eats/, '#1 + #2'],
    [/music lesson lasts .* of an hour/, '60 × #1'],
    [/kg of flour and .* kg of sugar/, '#1 + #2'],
    [/of your money on a book/, '#1 − #1 × #2'],
    [/litres of juice\. How many glasses/, '#1 ÷ #2'],
    [/A rope is .* metres long and you use/, '#1 × #2'],
    [/tomatoes and .* has lettuces/, '1 − #1 − #2'],
    [/kilos of apples\. It sells/, '#1 − #1 × #2 − #3'],
    [/A mountain walk is/, '#1 − #1 × #3'],
    [/You have read .* pages, and that is/, '#1 ÷ #2'],
  ],
  problems_percent: [
    [/of them are in a sports team/, '#1 × #2 ÷ 100'],
    [/How many euros is the discount/, '#1 × #2 ÷ 100'],
    [/A recipe for .* people needs .* eggs/, '#3 ÷ #1 × #2'],
    [/To make green, you mix/, '#3 ÷ #1 × #2'],
    [/A pair of trainers costs/, '#1 × (100 − #2) ÷ 100'],
    [/its population has grown by/, '#1 × (100 + #2) ÷ 100'],
    [/metres of ribbon and cut it into pieces/, '100 × #1 ÷ #2'],
    [/A bike costs .* its price goes down by/, '#1 × (100 − #2) ÷ 100'],
    [/By what percentage has the price gone down/, '(#1 − #2) ÷ #1 × 100'],
    [/litres of petrol every 100 km/, '#4 ÷ #2 × #1 × #3'],
    [/With your club card you get/, '#2 × (100 − #3) ÷ 100'],
    [/For every .* euros you save, your friend saves/, '#3 × #1 ÷ (#1 + #2)'],
  ],
  problems_equations: [
    [/I think of a number and add/, '#2 − #1'],
    [/cinema tickets, all at the same price/, '#2 ÷ #1'],
    [/biscuits in a tin\. You take out/, '#1 + #2'],
    [/crayons are shared equally among/, '#1 × #2'],
    [/A taxi charges/, '(#3 − #1) ÷ #2'],
    [/multiply it by .* and then subtract/, '(#3 + #2) ÷ #1'],
    [/euros saved, and you save .* more every week/, '(#3 − #1) ÷ #2'],
    [/x is the price of one notebook/, '(#3 − #2) ÷ #1'],
    [/times as old as her daughter/, '#2 ÷ (#1 + 1)'],
    [/stickers does the one with fewer have/, '(#1 − #2) ÷ 2'],
    [/A climbing club costs/, '(#4 − #1) ÷ #2'],
    [/One shop rents bikes for/, '#1 ÷ (#3 − #2)'],
  ],
  problems_geometry: [
    [/metres of fence do you need/, '2 × #1 + 2 × #2'],
    [/square metres of carpet/, '#1 × #2'],
    [/little cubes with sides of 1 cm/, '#1 × #2 × #3'],
    [/round pizza is cut into/, '360 ÷ #1'],
    [/from one corner to the opposite one/, '√(#1^2 + #2^2)'],
    [/from the top of a mast to the ground/, '√(#1^2 − #2^2)'],
    [/One tin of paint covers/, '#1 × #2 ÷ #3'],
    [/The radius of a wheel is/, '2 × #1 × #2'],
    [/ribbon all round the edge/, '2 × #1 + 2 × #2'],
    [/It has a square pool/, '#1 × #2 − #3 × #3'],
    [/A square field has sides of/, '4 × #1 × #2'],
    [/An empty fish tank weighs/, '#2 × #3 × #4'],
    [/a roof is an isosceles triangle/, '(180 − #1) ÷ 2'],
  ],
}

export const STORY_SKILLS = Object.keys(RULES)

/** The numbers of a story in reading order (`3/4` and `3.14` are one number each). */
export function storyNumbers(text: string): string[] {
  return text.match(/\d+\/\d+|\d+\.\d+|\d+/g) ?? []
}

/** The number a story asks for (for "which calculation?", what the right one must give). */
export function solveStory(skill: string, q: StoryQuestion): Q {
  const text = q.prompt.en
  const hits = (RULES[skill] ?? fail(`no stories for ${skill}`)).filter(([re]) => re.test(text))
  if (hits.length !== 1) fail(`${hits.length} situations fit: ${text}`)
  const n = storyNumbers(text)
  const how = hits[0][1]
  if (typeof how !== 'string') return how(n.map((s) => parseQ(s)!))
  return exact(how.replace(/#(\d)/g, (_m, i: string) => `(${n[Number(i) - 1] ?? fail(`number ${i} of ${text}`)})`))
}

/** Is this choice (a calculation, or an equation in x) the right one? */
export function storyMatches(want: Q, choice: string): boolean {
  if (!choice.includes('x')) return exact(choice).eq(want)
  const roots = solveX(choice)
  return roots.length === 1 && roots[0].eq(want)
}

export function storyTyped(v: Q, input: string | undefined): string {
  return input === 'decimal' ? (v.toDecimal() ?? fail(`${v} has no exact decimal`)) : v.toString()
}
