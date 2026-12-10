# Cycle 28 — World 14: Exponentials, logarithms & series

Branch `cycle-28-world-14`. All text in en, es, eu, ca, gl (Catalan ’). Same quality bar and
process as World 12/13 (docs/cycles/cycle-24.md, cycle-27.md): generators with 3 tiers,
interactive variants where natural, independent re-solve in testmath.rs, hand-written lessons,
diagnoses with truth checks, exams automatic, unlocked after world 13 with the usual rule (append;
never renumber). Backend writes contract changes into docs/API.md FIRST. Prompts localized
(decimals per locale). Negative second operands bracketed in explanations; Galician contractions.

## Skills (key `exp_log`), 5
- `powers_exponent_rules`: rational/negative exponents, aⁿ·aᵐ, (aⁿ)ᵐ, a⁻ⁿ, a^(1/n) with exact
  integer or fraction answers.
- `log_basics`: log_b(x) for exact powers, log rules (product, quotient, power), change of base
  only where exact; ln/e only as choices (no calculator needed).
- `exponential_equations`: solve bˣ = c with exact powers (same base rewriting), simple log
  equations log_b(x) = k; top tier x = log_b(c) as a choice.
- `growth_decay`: exponential growth/decay and compound interest with integer-friendly numbers
  (doubling/halving, ×1.1 over 2 years…); rounded answers with tolerance only on the top tier.
- `series_sums`: arithmetic and geometric series sums (Sₙ), infinite geometric sum for |r| < 1
  with exact fraction answers; builds on cycle 26 `sequences` (don't duplicate n-th term work).
- Figures: an exponential curve on the graph figure where it helps (growth vs decay; points on the
  curve). Add a `curves` (sampled polyline) field only if the graph figure lacks one; parity rule
  for descriptions (describe drawn points/curve shape, never an answer).

## Content-update notice
Append a `kind: "world"` entry for World 14 (5 languages), newest first.

## Frontend
- Superscript exponents including negative and fractional (a⁻², a^(1/2) → rendered as a
  superscript fraction or √), log subscripts (log₂ 8) rendered and read aloud correctly in 5
  languages ("log base 2 of 8").
- Answer input accepts fractions and negative numbers for these skills; long choices use the
  cycle 27 wide/long layout in both QuestionCard and PracticeView.
- World 14 themed map (e.g. "mountain observatory": rising curve trails, a growing tree/
  population, a decaying glacier, star sequences), light and dark; reward icon + celebration.

## e2e
- Extend the independent solver to World 14 (+ fixtures), @deep covers it; @i18n/@a11y page for a
  World 14 question; content-update tests expect the new entry (one notice covers all unseen).

## Tests
- Usual backend/frontend/e2e tests as in cycles 24/26/27.
