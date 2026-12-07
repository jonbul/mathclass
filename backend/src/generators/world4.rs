//! World 4 — fractions & decimals.

use super::{
    ca_de, choice_q, decimal_str, frac, frac_reduced, gcd, join, lcm, numeric, pick_choices, tier,
    tr, typed, wants_choice, Input, Question, MINUS,
};
use crate::l10n::L10n;
use rand::Rng;

/// Plausible wrong fractions near n/d (all positive, at least three distinct values).
fn fraction_distractors(n: i64, d: i64) -> Vec<String> {
    let mut v = vec![frac(d, n), frac(n + 1, d), frac(n, d + 1), frac(n + 2, d)];
    if n > 1 {
        v.push(frac(n - 1, d));
    }
    if d > n {
        v.push(frac(n, d - n));
        v.push(frac(d - n, d));
    }
    v
}

/// Fraction question: typed (`Input::Fraction`) or multiple choice.
fn fraction_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    (n, d): (i64, i64),
    answer: String,
    explanation: L10n,
) -> Question {
    if choice {
        let choices = pick_choices(rng, answer.clone(), fraction_distractors(n, d));
        choice_q(prompt, expression, choices, answer, Some(explanation))
    } else {
        typed(
            Input::Fraction,
            prompt,
            expression,
            answer,
            Some(explanation),
        )
    }
}

// ------------------------------------------------------------------ fraction_of_shape

pub(super) fn fraction_of_shape<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (dlo, dhi) = [(2, 6), (4, 10), (5, 12)][t];
    let d: i64 = rng.gen_range(dlo..=dhi);
    let k: i64 = rng.gen_range(1..d);
    let unshaded = t == 2 && rng.gen_bool(0.5);
    let bar = format!("{}{}", "■".repeat(k as usize), "□".repeat((d - k) as usize));
    let (question, ans_n, expl) = if unshaded {
        let m = d - k;
        (
            tr(
                "What fraction of the bar is NOT shaded?",
                "¿Qué fracción de la barra NO está coloreada?",
                "Barraren zer zatiki EZ dago koloreztatuta?",
                "Quina fracció de la barra NO està pintada?",
                "Que fracción da barra NON está coloreada?",
            ),
            m,
            tr(
                format!("Not shaded: {d} {MINUS} {k} = {m} of {d} parts → {m}/{d}"),
                format!("Sin colorear: {d} {MINUS} {k} = {m} de {d} partes → {m}/{d}"),
                format!(
                    "Koloreztatu gabeko zatiak: {d} {MINUS} {k} = {m} ({d} zatitatik) → {m}/{d}"
                ),
                format!(
                    "Sense pintar: {d} {MINUS} {k} = {m} {} parts → {m}/{d}",
                    ca_de(d)
                ),
                format!("Sen colorear: {d} {MINUS} {k} = {m} de {d} partes → {m}/{d}"),
            ),
        )
    } else {
        (
            tr(
                "What fraction of the bar is shaded?",
                "¿Qué fracción de la barra está coloreada?",
                "Barraren zer zatiki dago koloreztatuta?",
                "Quina fracció de la barra està pintada?",
                "Que fracción da barra está coloreada?",
            ),
            k,
            tr(
                format!(
                    "The denominator is the number of equal parts ({d}) and the numerator is the number of shaded parts ({k}): {k}/{d}"
                ),
                format!(
                    "El denominador es el número de partes iguales ({d}) y el numerador, el de partes coloreadas ({k}): {k}/{d}"
                ),
                format!(
                    "Izendatzailea zati berdinen kopurua da ({d}), eta zenbakitzailea, koloreztatutako zatiena ({k}): {k}/{d}"
                ),
                format!(
                    "El denominador és el nombre de parts iguals ({d}) i el numerador, el de parts pintades ({k}): {k}/{d}"
                ),
                format!(
                    "O denominador é o número de partes iguais ({d}) e o numerador, o de partes coloreadas ({k}): {k}/{d}"
                ),
            ),
        )
    };
    fraction_q(
        rng,
        wants_choice(i),
        question,
        bar,
        (ans_n, d),
        frac(ans_n, d),
        expl,
    )
}

// ------------------------------------------------------------------ equivalent_fractions

/// A reduced proper fraction p/q with q in `qlo..=qhi`.
fn reduced_fraction<R: Rng + ?Sized>(rng: &mut R, qlo: i64, qhi: i64) -> (i64, i64) {
    loop {
        let q = rng.gen_range(qlo..=qhi);
        let p = rng.gen_range(1..q);
        if gcd(p, q) == 1 {
            return (p, q);
        }
    }
}

fn missing_prompt(numerator: bool) -> L10n {
    if numerator {
        tr(
            "Find the missing numerator",
            "Encuentra el numerador que falta",
            "Aurkitu falta den zenbakitzailea",
            "Troba el numerador que falta",
            "Atopa o numerador que falta",
        )
    } else {
        tr(
            "Find the missing denominator",
            "Encuentra el denominador que falta",
            "Aurkitu falta den izendatzailea",
            "Troba el denominador que falta",
            "Atopa o denominador que falta",
        )
    }
}

pub(super) fn equivalent_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (qhi, khi) = [(5, 3), (9, 5), (9, 6)][t];
    let (p, q) = reduced_fraction(rng, 2, qhi);
    let k: i64 = rng.gen_range(2..=khi);
    let (bp, bq) = (p * k, q * k);
    let numerator = t == 0 || rng.gen_bool(0.5);
    // Tier 2 sometimes goes the other way (simplifying): bp/bq = ?/q.
    let divide = t == 2 && rng.gen_bool(0.5);
    let (expression, answer, expl) = match (divide, numerator) {
        (false, true) => (
            format!("{p}/{q} = ?/{bq}"),
            bp,
            mult_expl(bq, q, k, &format!("{p} × {k} = {bp}"), p, q, bp, bq),
        ),
        (false, false) => (
            format!("{p}/{q} = {bp}/?"),
            bq,
            mult_expl(bp, p, k, &format!("{q} × {k} = {bq}"), p, q, bp, bq),
        ),
        (true, true) => (
            format!("{bp}/{bq} = ?/{q}"),
            p,
            div_expl(bq, q, k, &format!("{bp} ÷ {k} = {p}"), bp, bq, p, q),
        ),
        (true, false) => (
            format!("{bp}/{bq} = {p}/?"),
            q,
            div_expl(bp, p, k, &format!("{bq} ÷ {k} = {q}"), bp, bq, p, q),
        ),
    };
    numeric(
        rng,
        wants_choice(i),
        missing_prompt(numerator),
        expression,
        answer,
        k.max(3),
        Some(expl),
    )
}

/// "Q ÷ q = k, so multiply the numerator and the denominator by k: step → p/q = P/Q".
#[allow(clippy::too_many_arguments)]
fn mult_expl(big: i64, small: i64, k: i64, step: &str, p: i64, q: i64, bp: i64, bq: i64) -> L10n {
    let tail = format!("{step} → {p}/{q} = {bp}/{bq}");
    tr(
        format!("{big} ÷ {small} = {k}, so multiply the numerator and the denominator by {k}: {tail}"),
        format!("{big} ÷ {small} = {k}, así que multiplica el numerador y el denominador por {k}: {tail}"),
        format!("{big} ÷ {small} = {k}; beraz, zenbakitzailea eta izendatzailea zenbaki beraz biderkatu behar dira ({k}): {tail}"),
        format!("{big} ÷ {small} = {k}; per tant, multiplica el numerador i el denominador per {k}: {tail}"),
        format!("{big} ÷ {small} = {k}; polo tanto, multiplica o numerador e o denominador por {k}: {tail}"),
    )
}

/// "P ÷ p = k, so divide the numerator and the denominator by k: step → P/Q = p/q".
#[allow(clippy::too_many_arguments)]
fn div_expl(big: i64, small: i64, k: i64, step: &str, bp: i64, bq: i64, p: i64, q: i64) -> L10n {
    let tail = format!("{step} → {bp}/{bq} = {p}/{q}");
    tr(
        format!("{big} ÷ {small} = {k}, so divide the numerator and the denominator by {k}: {tail}"),
        format!("{big} ÷ {small} = {k}, así que divide el numerador y el denominador entre {k}: {tail}"),
        format!("{big} ÷ {small} = {k}; beraz, zenbakitzailea eta izendatzailea zenbaki beraz zatitu behar dira ({k}): {tail}"),
        format!("{big} ÷ {small} = {k}; per tant, divideix el numerador i el denominador entre {k}: {tail}"),
        format!("{big} ÷ {small} = {k}; polo tanto, divide o numerador e o denominador entre {k}: {tail}"),
    )
}

// ------------------------------------------------------------------ simplify_fractions

/// "The greatest common divisor of a and b is g: a ÷ g = p and b ÷ g = q → a/b = p/q".
fn gcd_expl(a: i64, b: i64) -> L10n {
    let g = gcd(a, b);
    let (p, q) = (a / g, b / g);
    let steps_and =
        |and: &str| format!("{a} ÷ {g} = {p} {and} {b} ÷ {g} = {q} → {a}/{b} = {p}/{q}");
    tr(
        format!(
            "The greatest common divisor of {a} and {b} is {g}: {}",
            steps_and("and")
        ),
        format!(
            "El máximo común divisor de {a} y {b} es {g}: {}",
            steps_and("y")
        ),
        format!(
            "{a} eta {b} zenbakien zatitzaile komunetako handiena {g} da: {}",
            steps_and("eta")
        ),
        format!(
            "El màxim comú divisor entre {a} i {b} és {g}: {}",
            steps_and("i")
        ),
        format!(
            "O máximo común divisor de {a} e {b} é {g}: {}",
            steps_and("e")
        ),
    )
}

pub(super) fn simplify_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (qhi, klo, khi) = [(6, 2, 3), (10, 2, 6), (12, 3, 12)][t];
    let (mut p, q) = reduced_fraction(rng, 2, qhi);
    // Tier 2: sometimes an improper fraction (still not a whole number).
    if t == 2 && rng.gen_bool(0.3) {
        p += q;
    }
    let k: i64 = rng.gen_range(klo..=khi);
    let (a, b) = (p * k, q * k);
    let prompt = tr(
        "Simplify the fraction to lowest terms",
        "Simplifica la fracción hasta que sea irreducible",
        "Sinplifikatu zatikia, zatiki laburtezina lortu arte",
        "Simplifica la fracció fins que sigui irreductible",
        "Simplifica a fracción ata que sexa irredutible",
    );
    let answer = frac(p, q);
    if wants_choice(i) {
        // Distractors never equal p/q in value (so "4/6"-style equivalents are not offered).
        let cands = vec![
            frac(q, p),
            frac(p + 1, q),
            frac(p, q + 1),
            frac(a / k, b),
            frac(p * 2, q * 3),
            frac(p + 2, q),
        ];
        let choices = pick_choices(rng, answer.clone(), cands);
        return choice_q(
            prompt,
            format!("{a}/{b} = ?"),
            choices,
            answer,
            Some(gcd_expl(a, b)),
        );
    }
    typed(
        Input::Fraction,
        prompt,
        format!("{a}/{b} = ?"),
        answer,
        Some(gcd_expl(a, b)),
    )
    .lowest()
}

// ------------------------------------------------------------------ compare_fractions

pub(super) fn compare_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    // Never the same fraction twice ("3/5 ? 3/5" would only explain "3/5 = 3/5").
    let ((a, b), (c, d)) = loop {
        let pair = compare_pair(rng, t);
        if pair.0 != pair.1 {
            break pair;
        }
    };
    let (a, b, c, d) = if rng.gen_bool(0.5) {
        (a, b, c, d)
    } else {
        (c, d, a, b)
    };
    let sign = match (a * d).cmp(&(c * b)) {
        std::cmp::Ordering::Less => "<",
        std::cmp::Ordering::Greater => ">",
        std::cmp::Ordering::Equal => "=",
    };
    choice_q(
        super::prompts::compare_sign(),
        format!("{a}/{b} ? {c}/{d}"),
        vec!["<".into(), "=".into(), ">".into()],
        sign.into(),
        Some(compare_expl(a, b, c, d, sign)),
    )
}

/// Two fractions to compare for tier `t` (may be equal; the caller re-rolls).
fn compare_pair<R: Rng + ?Sized>(rng: &mut R, t: usize) -> ((i64, i64), (i64, i64)) {
    match t {
        0 => {
            let d = rng.gen_range(3..=10);
            ((rng.gen_range(1..d), d), (rng.gen_range(1..d), d))
        }
        1 => {
            if rng.gen_bool(0.5) {
                // same numerator
                let num = rng.gen_range(1..=5);
                let b = rng.gen_range(num + 1..=10);
                let d = rng.gen_range(num + 1..=10);
                ((num, b), (num, d))
            } else {
                // one denominator is a multiple of the other
                let b = rng.gen_range(2..=5);
                let d = b * rng.gen_range(2..=3);
                ((rng.gen_range(1..b), b), (rng.gen_range(1..d), d))
            }
        }
        _ => {
            if rng.gen_ratio(1, 5) {
                // equivalent fractions
                let (p, q) = reduced_fraction(rng, 2, 6);
                let k = rng.gen_range(2..=3);
                ((p, q), (p * k, q * k))
            } else {
                let b = rng.gen_range(2..=12);
                let d = loop {
                    let d = rng.gen_range(2..=12);
                    if d != b {
                        break d;
                    }
                };
                ((rng.gen_range(1..b), b), (rng.gen_range(1..d), d))
            }
        }
    }
}

/// Why `a/b sign c/d`. Equivalent fractions with different denominators say "both are x/l"
/// instead of repeating "2/4 = 2/4" (cycle 15 leftover).
fn compare_expl(a: i64, b: i64, c: i64, d: i64, sign: &str) -> L10n {
    let result = format!("{a}/{b} {sign} {c}/{d}");
    if b == d {
        let tail = format!("{a} {sign} {c} → {result}");
        tr(
            format!("Same denominator: compare the numerators, {tail}"),
            format!("Mismo denominador: se comparan los numeradores, {tail}"),
            format!("Izendatzaile bera: zenbakitzaileak alderatzen dira, {tail}"),
            format!("Mateix denominador: es comparen els numeradors, {tail}"),
            format!("Mesmo denominador: compáranse os numeradores, {tail}"),
        )
    } else if a == c {
        tr(
            format!("Same numerator: the bigger the denominator, the smaller the parts → {result}"),
            format!("Mismo numerador: cuanto mayor es el denominador, más pequeñas son las partes → {result}"),
            format!("Zenbakitzaile bera: zenbat eta izendatzaile handiagoa, orduan eta zati txikiagoak → {result}"),
            format!("Mateix numerador: com més gran és el denominador, més petites són les parts → {result}"),
            format!("Mesmo numerador: canto maior é o denominador, máis pequenas son as partes → {result}"),
        )
    } else {
        let l = lcm(b, d);
        let (aa, cc) = (a * l / b, c * l / d);
        let mut conv = Vec::new();
        if b != l {
            conv.push(format!("{a}/{b} = {aa}/{l}"));
        }
        if d != l {
            conv.push(format!("{c}/{d} = {cc}/{l}"));
        }
        let conv = |and: &str| conv.join(&format!(" {and} "));
        if aa == cc {
            tr(
                format!(
                    "Common denominator {l}: {}; both are {aa}/{l} → {result}",
                    conv("and")
                ),
                format!(
                    "Denominador común {l}: {}; las dos son {aa}/{l} → {result}",
                    conv("y")
                ),
                format!(
                    "Izendatzaile komuna {l}: {}; biak {aa}/{l} dira → {result}",
                    conv("eta")
                ),
                format!(
                    "Denominador comú {l}: {}; totes dues són {aa}/{l} → {result}",
                    conv("i")
                ),
                format!(
                    "Denominador común {l}: {}; as dúas son {aa}/{l} → {result}",
                    conv("e")
                ),
            )
        } else {
            let tail = format!("{aa}/{l} {sign} {cc}/{l} → {result}");
            tr(
                format!("Common denominator {l}: {}; {tail}", conv("and")),
                format!("Denominador común {l}: {}; {tail}", conv("y")),
                format!("Izendatzaile komuna {l}: {}; {tail}", conv("eta")),
                format!("Denominador comú {l}: {}; {tail}", conv("i")),
                format!("Denominador común {l}: {}; {tail}", conv("e")),
            )
        }
    }
}

// ------------------------------------------------------------------ add_sub_fractions

pub(super) fn add_sub_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (b, d) = match t {
        0 => {
            let d = rng.gen_range(3..=12);
            (d, d)
        }
        1 => {
            let b = rng.gen_range(2..=6);
            let d = b * rng.gen_range(2..=4);
            if rng.gen_bool(0.5) {
                (b, d)
            } else {
                (d, b)
            }
        }
        _ => loop {
            let b = rng.gen_range(2..=10);
            let d = rng.gen_range(2..=10);
            if b != d && b % d != 0 && d % b != 0 {
                break (b, d);
            }
        },
    };
    let mut a = rng.gen_range(1..b);
    let mut c = rng.gen_range(1..d);
    let mut subtract = rng.gen_bool(0.5);
    let (mut b, mut d) = (b, d);
    if subtract {
        match (a * d).cmp(&(c * b)) {
            std::cmp::Ordering::Less => {
                std::mem::swap(&mut a, &mut c);
                std::mem::swap(&mut b, &mut d);
            }
            std::cmp::Ordering::Equal => subtract = false,
            std::cmp::Ordering::Greater => {}
        }
    }
    let l = lcm(b, d);
    let (aa, cc) = (a * l / b, c * l / d);
    let s = if subtract { aa - cc } else { aa + cc };
    let answer = frac_reduced(s, l);
    let op = if subtract { MINUS } else { "+" };
    let expression = format!("{a}/{b} {op} {c}/{d} = ?");
    let simplified = if answer != frac(s, l) {
        format!(" = {answer}")
    } else {
        String::new()
    };
    let simp_word = if simplified.is_empty() {
        tr("", "", "", "", "")
    } else {
        tr(
            " (simplified)",
            " (simplificada)",
            " (sinplifikatuta)",
            " (simplificada)",
            " (simplificada)",
        )
    };
    let expl = if b == d {
        let chain = format!("{a}/{b} {op} {c}/{d} = {s}/{l}{simplified}");
        let lead = if subtract {
            tr(
                "Same denominator: subtract the numerators and keep the denominator",
                "Mismo denominador: se restan los numeradores y se mantiene el denominador",
                "Izendatzaile bera: zenbakitzaileak kendu eta izendatzailea mantendu",
                "Mateix denominador: es resten els numeradors i es manté el denominador",
                "Mesmo denominador: réstanse os numeradores e mantense o denominador",
            )
        } else {
            tr(
                "Same denominator: add the numerators and keep the denominator",
                "Mismo denominador: se suman los numeradores y se mantiene el denominador",
                "Izendatzaile bera: zenbakitzaileak batu eta izendatzailea mantendu",
                "Mateix denominador: es sumen els numeradors i es manté el denominador",
                "Mesmo denominador: súmanse os numeradores e mantense o denominador",
            )
        };
        join(&join(&lead, ": ", &L10n::same(chain)), "", &simp_word)
    } else {
        let chain = format!("{a}/{b} {op} {c}/{d} = {aa}/{l} {op} {cc}/{l} = {s}/{l}{simplified}");
        let lead = tr(
            format!("Common denominator {l}"),
            format!("Denominador común {l}"),
            format!("Izendatzaile komuna {l}"),
            format!("Denominador comú {l}"),
            format!("Denominador común {l}"),
        );
        join(&join(&lead, ": ", &L10n::same(chain)), "", &simp_word)
    };
    let (rn, rd) = (s / gcd(s, l), l / gcd(s, l));
    fraction_q(
        rng,
        wants_choice(i),
        super::prompts::solve(),
        expression,
        (rn, rd),
        answer,
        expl,
    )
}

// ------------------------------------------------------------------ decimals_fractions

/// Explanation for writing `num/d` (d not a power of ten) as a decimal: simplify first when the
/// fraction is not in lowest terms (6/8 = 3/4 = 75/100 = 0.75), then use an equivalent fraction
/// with a power-of-ten denominator.
pub(super) fn fraction_to_decimal_expl(num: i64, d: i64, dec: &str) -> L10n {
    let g = gcd(num, d);
    let (rn, rd) = (num / g, d / g);
    let p10 = [10i64, 100, 1000]
        .into_iter()
        .find(|p| p % rd == 0)
        .unwrap_or(1000);
    let mut chain = format!("{num}/{d}");
    if g > 1 {
        chain.push_str(&format!(" = {rn}/{rd}"));
    }
    if rd != p10 {
        chain.push_str(&format!(" = {}/{p10}", rn * (p10 / rd)));
    }
    chain.push_str(&format!(" = {dec}"));
    if g > 1 {
        tr(
            format!("Simplify first and then use denominator {p10}: {chain}"),
            format!("Primero simplifica y luego usa el denominador {p10}: {chain}"),
            format!("Lehenik sinplifikatu, eta gero erabili {p10} izendatzailea: {chain}"),
            format!("Primer simplifica i després fes servir el denominador {p10}: {chain}"),
            format!("Primeiro simplifica e despois usa o denominador {p10}: {chain}"),
        )
    } else {
        tr(
            format!("Find an equivalent fraction with denominator {p10}: {chain}"),
            format!("Busca una fracción equivalente con denominador {p10}: {chain}"),
            format!("Bilatu {p10} izendatzailea duen zatiki baliokide bat: {chain}"),
            format!("Busca una fracció equivalent amb denominador {p10}: {chain}"),
            format!("Busca unha fracción equivalente con denominador {p10}: {chain}"),
        )
    }
}

pub(super) fn decimals_fractions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let dens: &[i64] = match t {
        0 => &[10, 2, 10, 100],
        1 => &[4, 5, 20, 25, 50, 100],
        _ => &[8, 20, 25, 40, 50, 1000],
    };
    let d = dens[rng.gen_range(0..dens.len())];
    let num = loop {
        let k = rng.gen_range(1..d + if t == 2 { d } else { 0 });
        if k % d != 0 {
            break k;
        }
    };
    let dec = decimal_str(num, d).unwrap_or_default();
    let to_fraction = rng.gen_bool(0.5);
    if to_fraction {
        // decimal → fraction in lowest terms
        let places = dec.split('.').nth(1).map_or(0, str::len) as u32;
        let p10 = 10i64.pow(places);
        let raw = (num * p10) / d;
        let g = gcd(raw, p10);
        let answer = frac(raw / g, p10 / g);
        let base = format!("{dec} = {raw}/{p10}");
        let expl = if g > 1 {
            tr(
                format!("{base}, and simplifying (÷ {g}): {answer}"),
                format!("{base} y, simplificando (÷ {g}): {answer}"),
                format!("{base} eta, sinplifikatuz (÷ {g}): {answer}"),
                format!("{base} i, simplificant (÷ {g}): {answer}"),
                format!("{base} e, simplificando (÷ {g}): {answer}"),
            )
        } else {
            tr(
                format!("{base} (already in lowest terms)"),
                format!("{base} (ya es irreducible)"),
                format!("{base} (laburtezina da jada)"),
                format!("{base} (ja és irreductible)"),
                format!("{base} (xa é irredutible)"),
            )
        };
        let prompt = tr(
            "Write the decimal as a fraction in lowest terms",
            "Escribe el número decimal como fracción irreducible",
            "Idatzi zenbaki hamartarra zatiki laburtezin gisa",
            "Escriu el nombre decimal com a fracció irreductible",
            "Escribe o número decimal como fracción irredutible",
        );
        if wants_choice(i) {
            let (an, ad) = (raw / g, p10 / g);
            return fraction_q(
                rng,
                true,
                prompt,
                format!("{dec} = ?"),
                (an, ad),
                answer,
                expl,
            );
        }
        return typed(
            Input::Fraction,
            prompt,
            format!("{dec} = ?"),
            answer,
            Some(expl),
        )
        .lowest();
    }
    // fraction → decimal
    let prompt = tr(
        "Write the fraction as a decimal",
        "Escribe la fracción como número decimal",
        "Idatzi zatikia zenbaki hamartar gisa",
        "Escriu la fracció com a nombre decimal",
        "Escribe a fracción como número decimal",
    );
    let is_pow10 = [10, 100, 1000].contains(&d);
    let expl = if is_pow10 {
        let chain = format!("{num} ÷ {d} = {dec}");
        tr(
            format!("Divide the numerator by the denominator: {chain}"),
            format!("Divide el numerador entre el denominador: {chain}"),
            format!("Zatitu zenbakitzailea izendatzaileaz: {chain}"),
            format!("Divideix el numerador entre el denominador: {chain}"),
            format!("Divide o numerador entre o denominador: {chain}"),
        )
    } else {
        fraction_to_decimal_expl(num, d, &dec)
    };
    let expression = format!("{num}/{d} = ?");
    if wants_choice(i) {
        let mut cands = Vec::new();
        for (dn, dd) in [(1, 10), (-1, 10), (1, 100), (1, 20), (-1, 100), (1, 2)] {
            let (vn, vd) = (num * dd + dn * d, d * dd);
            if vn > 0 {
                cands.extend(decimal_str(vn, vd));
            }
        }
        cands.push(format!("{num}.{d}"));
        let choices = pick_choices(rng, dec.clone(), cands);
        return choice_q(prompt, expression, choices, dec, Some(expl));
    }
    typed(Input::Decimal, prompt, expression, dec, Some(expl))
}
