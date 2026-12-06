# Cycle 4 — Worlds 4–6

Branch `cycle-4-worlds-4-6`. All text in **en, es, eu, ca, gl** (genuine, natural). Unit tests for
everything (ops/MANAGER.md). Additive only: existing worlds/skills/progress untouched; unlock rule
already chains world 3 → world 4.

## New content (Backend)
**World 4 — Fractions & decimals** (key `fractions_decimals`), 6 skills:
fraction_of_shape/meaning (what fraction is shaded → use text like "3 of 8 equal parts"),
equivalent_fractions (missing numerator/denominator), simplify_fractions (answer must be in lowest
terms: `4/6` is wrong for "simplify 8/12", `2/3` right), compare_fractions (choice: <, =, >),
add_sub_fractions (same then different denominators; any equivalent value accepted, explanation
shows common denominator and simplified result), decimals_fractions (convert both ways; decimals
with `,` or `.`).
**World 5 — Percentages & ratios** (key `percent_ratio`), 5 skills: percent_to_fraction_decimal,
percent_of_number, percent_change (increase/decrease, final price), ratios (simplify a:b; answer as
`a:b` — extend answer parsing for ratios, compared in lowest terms), proportions (rule of three,
word problems with simple contexts — no names of real people/brands).
**World 6 — Integers & powers** (key `integers_powers`), 6 skills: compare_integers,
add_sub_integers, mul_div_integers (sign rules in explanation), order_of_operations (PEMDAS-style,
explanation step by step), powers (incl. exponent 0 and 1, powers of 10), square_roots (perfect
squares; "between which integers" as choice for non-perfect).
Difficulty rises within the 10 questions as in worlds 1–3. Explanations always teach the method.

## Contract change (Backend updates docs/API.md)
Question gets optional `"input": "integer" | "decimal" | "fraction" | "ratio" | "choice"` telling
the UI which keys to show. Answer parsing: ratio `a:b`; for questions flagged `"lowest_terms"`
(server-side only) the answer must be fully reduced.

## Frontend
1. Use `input` to adapt the keypad/hint: show `/` for fraction, `:` for ratio, `-` whenever
   negatives are possible (integer world 6), decimal key for decimal; allow typing `:`.
2. Nice rendering of fractions in expressions/prompts (`3/4` → stacked fraction) and powers
   (`2^3` → 2³) and `√` — pure CSS/HTML, CSP-safe, accessible (aria-label "3 over 4").
3. World map: worlds 4–6 with their own colour/icon themes; map still smooth with 6 worlds.

## Cycle-3 QA leftovers
- Backend: ca "Taules del 2, del 5 i del 10", gl "Táboas do 2, do 5 e do 10"; ca curriculum text uses
  the same apostrophe as the UI (’); locale validation: register with `""` or whitespace-padded
  values → 400 (omitted field still defaults to en); no trimming on either endpoint.
- Frontend: ca `errors.username_taken` "Aquest nom d’usuari ja està en ús.", gl "Ese nome de usuario
  xa está en uso."; ca `claude.noPlans` "Encara no hi ha plans", gl "Aínda non hai plans"; ca username
  hint "xifres" instead of "números"; translate the "Tester" agent label (ca "Verificador",
  gl "Probador", es "Verificador", eu "Probatzailea").
