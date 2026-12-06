//! World 6 — integers & powers.

use super::{
    ca_de, choice_q, int, int_choices, numeric, par, tier, tr, typed, wants_choice, Input,
    Question, MINUS,
};
use crate::l10n::L10n;
use rand::Rng;

/// Integer question (negatives allowed): typed, or multiple choice with signed distractors.
fn int_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    answer: i64,
    spread: i64,
    explanation: L10n,
) -> Question {
    if choice {
        let choices = int_choices(rng, answer, spread);
        choice_q(
            prompt,
            expression,
            choices,
            answer.to_string(),
            Some(explanation),
        )
    } else {
        typed(
            Input::Integer,
            prompt,
            expression,
            answer.to_string(),
            Some(explanation),
        )
    }
}

/// Non-zero integer in -r..=r.
fn nonzero<R: Rng + ?Sized>(rng: &mut R, r: i64) -> i64 {
    loop {
        let v = rng.gen_range(-r..=r);
        if v != 0 {
            return v;
        }
    }
}

// ------------------------------------------------------------------ compare_integers

pub(super) fn compare_integers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let r = [10, 20, 100][tier(i, n)];
    if i.is_multiple_of(2) {
        let (a, b) = loop {
            let a = rng.gen_range(-r..=r);
            let b = if rng.gen_ratio(1, 8) {
                a
            } else {
                rng.gen_range(-r..=r)
            };
            if a < 0 || b < 0 {
                break (a, b);
            }
        };
        let sign = match a.cmp(&b) {
            std::cmp::Ordering::Less => "<",
            std::cmp::Ordering::Greater => ">",
            std::cmp::Ordering::Equal => "=",
        };
        let res = format!("{} {sign} {}", int(a), int(b));
        let expl = if a == b {
            tr(
                format!("Same number: {res}"),
                format!("Es el mismo número: {res}"),
                format!("Zenbaki bera da: {res}"),
                format!("És el mateix nombre: {res}"),
                format!("É o mesmo número: {res}"),
            )
        } else {
            let (x, y) = (a.min(b), a.max(b));
            let (xs, ys) = (int(x), int(y));
            tr(
                format!("On the number line, {xs} is to the left of {ys}: {res}"),
                format!("En la recta numérica, {xs} está a la izquierda de {ys}: {res}"),
                format!("Zenbaki-zuzenean, {xs} zenbakia {ys} zenbakiaren ezkerrean dago: {res}"),
                format!(
                    "A la recta numèrica, {xs} és a l’esquerra {}: {res}",
                    ca_de(y)
                ),
                format!("Na recta numérica, {xs} está á esquerda de {ys}: {res}"),
            )
        };
        return choice_q(
            super::prompts::compare_sign(),
            format!("{} ? {}", int(a), int(b)),
            vec!["<".into(), "=".into(), ">".into()],
            sign.into(),
            Some(expl),
        );
    }
    let nums = loop {
        let mut nums: Vec<i64> = Vec::new();
        while nums.len() < 4 {
            let v = rng.gen_range(-r..=r);
            if !nums.contains(&v) {
                nums.push(v);
            }
        }
        if nums.iter().any(|v| *v < 0) {
            break nums;
        }
    };
    let biggest = rng.gen_bool(0.5);
    let ans = if biggest {
        nums.iter().max()
    } else {
        nums.iter().min()
    }
    .copied()
    .unwrap_or(0);
    let mut sorted = nums.clone();
    sorted.sort_unstable();
    let order = sorted
        .iter()
        .map(|v| int(*v))
        .collect::<Vec<_>>()
        .join(" < ");
    let expl = tr(
        format!("From smallest to largest: {order}"),
        format!("De menor a mayor: {order}"),
        format!("Txikienetik handienera: {order}"),
        format!("De més petit a més gran: {order}"),
        format!("De menor a maior: {order}"),
    );
    choice_q(
        if biggest {
            super::prompts::biggest()
        } else {
            super::prompts::smallest()
        },
        nums.iter().map(|v| int(*v)).collect::<Vec<_>>().join("   "),
        nums.iter().map(|v| int(*v)).collect(),
        ans.to_string(),
        Some(expl),
    )
}

// ------------------------------------------------------------------ add_sub_integers

/// How to add x + y (both non-zero), ending with the result.
fn addition_rule(x: i64, y: i64) -> L10n {
    let r = x + y;
    let sum = format!("{} + {} = {}", int(x), par(y), int(r));
    if (x > 0) == (y > 0) {
        let abs = format!("{} + {} = {}", x.abs(), y.abs(), x.abs() + y.abs());
        tr(
            format!("Same signs: add {abs} and keep the sign → {sum}"),
            format!("Mismo signo: se suman {abs} y se mantiene el signo → {sum}"),
            format!("Zeinu bera: batu egiten dira ({abs}) eta zeinua mantentzen da → {sum}"),
            format!("Mateix signe: es sumen {abs} i es manté el signe → {sum}"),
            format!("Mesmo signo: súmanse {abs} e mantense o signo → {sum}"),
        )
    } else if r == 0 {
        tr(
            format!("Opposite numbers add up to 0 → {sum}"),
            format!("Dos números opuestos suman 0 → {sum}"),
            format!("Bi zenbaki aurkakoen batura 0 da → {sum}"),
            format!("Dos nombres oposats sumen 0 → {sum}"),
            format!("Dous números opostos suman 0 → {sum}"),
        )
    } else {
        let (big, small) = if x.abs() > y.abs() { (x, y) } else { (y, x) };
        let abs = format!(
            "{} {MINUS} {} = {}",
            big.abs(),
            small.abs(),
            big.abs() - small.abs()
        );
        let z = int(big);
        tr(
            format!("Different signs: subtract {abs} and take the sign of the number with the larger absolute value ({z}) → {sum}"),
            format!("Signos distintos: se restan {abs} y se pone el signo del número con mayor valor absoluto ({z}) → {sum}"),
            format!("Zeinu desberdinak: kendu egiten dira ({abs}) eta balio absolutu handiena duen zenbakiaren zeinua jartzen da ({z}) → {sum}"),
            format!("Signes diferents: es resten {abs} i es posa el signe del nombre amb més valor absolut ({z}) → {sum}"),
            format!("Signos distintos: réstanse {abs} e ponse o signo do número con maior valor absoluto ({z}) → {sum}"),
        )
    }
}

pub(super) fn add_sub_integers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (a, b, subtract) = loop {
        let (a, b, sub) = match t {
            // a ± positive b, a may be negative
            0 => (nonzero(rng, 10), rng.gen_range(1..=10), rng.gen_bool(0.5)),
            // adding a negative number
            1 => (nonzero(rng, 15), -rng.gen_range(1..=15), rng.gen_bool(0.3)),
            // subtracting negatives, bigger numbers
            _ => (nonzero(rng, 30), nonzero(rng, 30), rng.gen_bool(0.7)),
        };
        let r = if sub { a - b } else { a + b };
        // Every question involves a negative number somewhere.
        if a < 0 || b < 0 || r < 0 {
            break (a, b, sub);
        }
    };
    let op = if subtract { MINUS } else { "+" };
    let expression = format!("{} {op} {} = ?", int(a), par(b));
    let answer = if subtract { a - b } else { a + b };
    let expl = if subtract {
        let conv = format!("{} {MINUS} {} = {} + {}", int(a), par(b), int(a), par(-b));
        let lead = tr(
            format!("Subtracting is adding the opposite: {conv}"),
            format!("Restar es sumar el opuesto: {conv}"),
            format!("Kentzea aurkakoa batzea da: {conv}"),
            format!("Restar és sumar l’oposat: {conv}"),
            format!("Restar é sumar o oposto: {conv}"),
        );
        super::join(&lead, ". ", &addition_rule(a, -b))
    } else {
        addition_rule(a, b)
    };
    int_q(
        rng,
        wants_choice(i),
        super::prompts::solve(),
        expression,
        answer,
        4,
        expl,
    )
}

// ------------------------------------------------------------------ mul_div_integers

fn sign_sym(v: i64) -> &'static str {
    if v < 0 {
        "(−)"
    } else {
        "(+)"
    }
}

pub(super) fn mul_div_integers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let divide = t == 2 || (t == 1 && rng.gen_bool(0.4));
    let (x, y) = loop {
        let (x, y) = match t {
            0 => (nonzero(rng, 10), nonzero(rng, 10)),
            _ => (nonzero(rng, 12), nonzero(rng, 12)),
        };
        if (x < 0 || y < 0) && x.abs() > 1 && y.abs() > 1 {
            break (x, y);
        }
    };
    // Division: (x·y) ÷ y = x.
    let (a, b, r, sym) = if divide {
        (x * y, y, x, "÷")
    } else {
        (x, y, x * y, "×")
    };
    let expression = format!("{} {sym} {} = ?", int(a), par(b));
    let rule = format!("{} {sym} {} = {}", sign_sym(a), sign_sym(b), sign_sym(r));
    let abs = format!("{} {sym} {} = {}", a.abs(), b.abs(), r.abs());
    let fin = format!("{} {sym} {} = {}", int(a), par(b), int(r));
    let expl = tr(
        format!("Rule of signs: {rule} (same signs give +, different signs give −). {abs}, so {fin}"),
        format!("Regla de los signos: {rule} (signos iguales dan +, signos distintos dan −). {abs}, así que {fin}"),
        format!("Zeinuen araua: {rule} (zeinu berdinek + ematen dute, eta desberdinek, −). {abs}; beraz, {fin}"),
        format!("Regla dels signes: {rule} (signes iguals donen +, signes diferents donen −). {abs}; per tant, {fin}"),
        format!("Regra dos signos: {rule} (signos iguais dan +, signos distintos dan −). {abs}; polo tanto, {fin}"),
    );
    int_q(
        rng,
        wants_choice(i),
        super::prompts::solve(),
        expression,
        r,
        r.abs().clamp(3, 12),
        expl,
    )
}

// ------------------------------------------------------------------ order_of_operations

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok {
    Num(i64),
    Op(char),
    L,
    R,
}

/// Tokens from a template: letters `a`–`e` take `vals`, digits are literals.
fn tokens(template: &str, vals: &[i64]) -> Vec<Tok> {
    template
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            'a'..='e' => Tok::Num(vals[(c as u8 - b'a') as usize]),
            '0'..='9' => Tok::Num(c as i64 - '0' as i64),
            '(' => Tok::L,
            ')' => Tok::R,
            op => Tok::Op(op),
        })
        .collect()
}

fn render(ts: &[Tok]) -> String {
    let mut s = String::new();
    for t in ts {
        match t {
            Tok::Num(v) => s.push_str(&int(*v)),
            Tok::Op('^') => s.push('^'),
            Tok::Op('+') => s.push_str(" + "),
            Tok::Op('-') => s.push_str(&format!(" {MINUS} ")),
            Tok::Op('*') => s.push_str(" × "),
            Tok::Op('/') => s.push_str(" ÷ "),
            Tok::Op(c) => s.push(*c),
            Tok::L => s.push('('),
            Tok::R => s.push(')'),
        }
    }
    s
}

/// Remove brackets around a single number: "(8)" → "8".
fn strip(mut ts: Vec<Tok>) -> Vec<Tok> {
    while let Some(i) = (0..ts.len().saturating_sub(2))
        .find(|&i| ts[i] == Tok::L && matches!(ts[i + 1], Tok::Num(_)) && ts[i + 2] == Tok::R)
    {
        ts.remove(i + 2);
        ts.remove(i);
    }
    ts
}

/// One evaluation step following the order of operations (innermost brackets first, then
/// powers, then × ÷ left to right, then + − left to right). `None` unless the result is a whole
/// number in 1..=1000 (no negatives, inexact divisions or zeros).
fn step(ts: &[Tok]) -> Option<Vec<Tok>> {
    let (lo, hi) = match ts.iter().position(|t| *t == Tok::R) {
        Some(r) => (ts[..r].iter().rposition(|t| *t == Tok::L)? + 1, r),
        None => (0, ts.len()),
    };
    let seg = &ts[lo..hi];
    let find = |ops: &[char]| {
        seg.iter()
            .position(|t| matches!(t, Tok::Op(c) if ops.contains(c)))
    };
    let j = lo
        + find(&['^'])
            .or_else(|| find(&['*', '/']))
            .or_else(|| find(&['+', '-']))?;
    let (Tok::Num(x), Tok::Op(op), Tok::Num(y)) =
        (*ts.get(j.checked_sub(1)?)?, ts[j], *ts.get(j + 1)?)
    else {
        return None;
    };
    let v = match op {
        '+' => x + y,
        '-' => x - y,
        '*' => x * y,
        '/' if y != 0 && x % y == 0 => x / y,
        '^' if (0..=4).contains(&y) => x.checked_pow(y as u32)?,
        _ => return None,
    };
    // Zero intermediates make trivial steps ("11 × 0"), so they are avoided too.
    if !(1..=1000).contains(&v) {
        return None;
    }
    let mut out = ts[..j - 1].to_vec();
    out.push(Tok::Num(v));
    out.extend_from_slice(&ts[j + 2..]);
    Some(strip(out))
}

/// Evaluate step by step: (every intermediate expression, result).
fn evaluate(ts: Vec<Tok>) -> Option<(Vec<String>, i64)> {
    let mut states = vec![render(&ts)];
    let mut cur = ts;
    while cur.len() > 1 {
        cur = step(&cur)?;
        states.push(render(&cur));
    }
    match cur.as_slice() {
        [Tok::Num(v)] => Some((states, *v)),
        _ => None,
    }
}

const TEMPLATES: [&[&str]; 3] = [
    &[
        "a + b * c",
        "a * b + c",
        "a - b * c",
        "a * b - c",
        "a + b / c",
        "a - b / c",
    ],
    &[
        "(a + b) * c",
        "a * (b - c)",
        "a + b * c - d",
        "a * b + c * d",
        "(a + b) / c",
        "a * b - c * d",
    ],
    &[
        "(a + b) * c - d",
        "a^2 + b * c",
        "(a - b)^2 + c",
        "a + b * (c - d)",
        "a^2 - b * c",
        "(a + b * c) / d",
        "a * (b + c) - d / e",
    ],
];

pub(super) fn order_of_operations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let pool = TEMPLATES[t];
    let template = pool[rng.gen_range(0..pool.len())];
    let hi = [10, 12, 12][t];
    let (states, answer) = loop {
        let vals: Vec<i64> = (0..5).map(|_| rng.gen_range(2..=hi)).collect();
        if let Some(r) = evaluate(tokens(template, &vals)) {
            break r;
        }
    };
    let expression = format!("{} = ?", states[0]);
    let chain = states.join(" = ");
    let expl = tr(
        format!("Brackets first, then powers, then × and ÷, then + and − (left to right): {chain}"),
        format!("Primero los paréntesis, luego las potencias, después × y ÷, y al final + y − (de izquierda a derecha): {chain}"),
        format!("Lehenik parentesiak, gero berreketak, ondoren × eta ÷, eta azkenik + eta − (ezkerretik eskuinera): {chain}"),
        format!("Primer els parèntesis, després les potències, llavors × i ÷ i, al final, + i − (d’esquerra a dreta): {chain}"),
        format!("Primeiro as parénteses, despois as potencias, logo × e ÷ e, ao final, + e − (de esquerda a dereita): {chain}"),
    );
    numeric(
        rng,
        wants_choice(i),
        tr(
            "Calculate (mind the order of operations)",
            "Calcula (respeta la jerarquía de las operaciones)",
            "Kalkulatu (kontuan hartu eragiketen hierarkia)",
            "Calcula (respecta la jerarquia de les operacions)",
            "Calcula (respecta a xerarquía das operacións)",
        ),
        expression,
        answer,
        (answer / 5).max(3),
        Some(expl),
    )
}

// ------------------------------------------------------------------ powers

/// "2 × 2 × 2" (e factors of b).
fn factors(b: i64, e: u32) -> String {
    vec![b.to_string(); e as usize].join(" × ")
}

fn power_expl(b: i64, e: u32) -> L10n {
    let r = b.pow(e);
    match e {
        0 => tr(
            format!("Any number (except 0) to the power of 0 is 1: {b}^0 = 1"),
            format!("Todo número (excepto el 0) elevado a 0 es 1: {b}^0 = 1"),
            format!("Edozein zenbaki (0 izan ezik) 0ra berretuta, 1 da: {b}^0 = 1"),
            format!("Qualsevol nombre (excepte el 0) elevat a 0 és 1: {b}^0 = 1"),
            format!("Calquera número (agás o 0) elevado a 0 é 1: {b}^0 = 1"),
        ),
        1 => tr(
            format!("Any number to the power of 1 is itself: {b}^1 = {b}"),
            format!("Todo número elevado a 1 es igual a sí mismo: {b}^1 = {b}"),
            format!("Edozein zenbaki 1era berretuta, zenbaki bera da: {b}^1 = {b}"),
            format!("Qualsevol nombre elevat a 1 és ell mateix: {b}^1 = {b}"),
            format!("Calquera número elevado a 1 é el mesmo: {b}^1 = {b}"),
        ),
        _ if b == 10 => {
            let s = format!("10^{e} = {r}");
            tr(
                format!("A power of 10 is a 1 followed by as many zeros as the exponent: {s}"),
                format!("Una potencia de 10 es un 1 seguido de tantos ceros como indica el exponente: {s}"),
                format!("10en berreketa bat 1 bat da, eta atzetik berretzaileak adina zero ditu: {s}"),
                format!("Una potència de 10 és un 1 seguit de tants zeros com indica l’exponent: {s}"),
                format!("Unha potencia de 10 é un 1 seguido de tantos ceros como indica o expoñente: {s}"),
            )
        }
        _ => {
            let s = format!("{b}^{e} = {} = {r}", factors(b, e));
            tr(
                format!("The exponent tells how many times the base is multiplied by itself: {s}"),
                format!("El exponente indica cuántas veces se multiplica la base por sí misma: {s}"),
                format!("Berretzaileak adierazten du oinarria zenbat aldiz biderkatzen den bere buruarekin: {s}"),
                format!("L’exponent indica quantes vegades es multiplica la base per ella mateixa: {s}"),
                format!("O expoñente indica cantas veces se multiplica a base por si mesma: {s}"),
            )
        }
    }
}

pub(super) fn powers<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let roll = rng.gen_range(0..10);
    let (b, e): (i64, u32) = match t {
        0 => match roll {
            0 | 1 => (rng.gen_range(2..=9), 1),
            2 => (rng.gen_range(2..=9), 0),
            _ => (rng.gen_range(2..=10), 2),
        },
        1 => match roll {
            0 => (rng.gen_range(11..=99), rng.gen_range(0..=1)),
            1..=3 => (10, rng.gen_range(2..=6)),
            _ => (rng.gen_range(2..=5), 3),
        },
        _ => match roll {
            0 => (rng.gen_range(100..=999), 0),
            1 | 2 => (10, rng.gen_range(3..=6)),
            3..=5 => (2, rng.gen_range(4..=8)),
            6 | 7 => (3, rng.gen_range(3..=4)),
            _ => (rng.gen_range(4..=6), 3),
        },
    };
    let r = b.pow(e);
    // Tier 2: sometimes ask for the missing exponent instead.
    if t == 2 && e >= 2 && b != 10 && rng.gen_bool(0.35) {
        let ch = format!("{} = {r}", factors(b, e));
        let expl = tr(
            format!("{ch}: the base appears {e} times, so the exponent is {e}"),
            format!("{ch}: la base aparece {e} veces, así que el exponente es {e}"),
            format!("{ch}: oinarria {e} aldiz agertzen da; beraz, berretzailea {e} da"),
            format!("{ch}: la base hi apareix {e} vegades; per tant, l’exponent és {e}"),
            format!("{ch}: a base aparece {e} veces; polo tanto, o expoñente é {e}"),
        );
        return numeric(
            rng,
            wants_choice(i),
            tr(
                "Find the missing exponent",
                "Encuentra el exponente que falta",
                "Aurkitu falta den berretzailea",
                "Troba l’exponent que falta",
                "Atopa o expoñente que falta",
            ),
            format!("{b}^? = {r}"),
            e as i64,
            2,
            Some(expl),
        );
    }
    numeric(
        rng,
        wants_choice(i),
        tr(
            "Calculate the power",
            "Calcula la potencia",
            "Kalkulatu berreketa",
            "Calcula la potència",
            "Calcula a potencia",
        ),
        format!("{b}^{e} = ?"),
        r,
        (r / 5).max(3),
        Some(power_expl(b, e)),
    )
}

// ------------------------------------------------------------------ square_roots

fn between(lo: i64, n: i64) -> String {
    format!("{lo} < √{n} < {}", lo + 1)
}

pub(super) fn square_roots<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    if t == 2 && rng.gen_bool(0.5) {
        // Non-perfect square: between which whole numbers?
        let m = loop {
            let m: i64 = rng.gen_range(2..=150);
            let k = isqrt(m);
            if k * k != m {
                break m;
            }
        };
        let k = isqrt(m);
        let answer = between(k, m);
        let mut lows = vec![k + 1, k + 2, m / 2, k - 1, k + 3];
        lows.retain(|&l| l >= 1 && l != k);
        lows.dedup();
        let mut choices = vec![answer.clone()];
        for l in lows {
            let c = between(l, m);
            if choices.len() < 4 && !choices.contains(&c) {
                choices.push(c);
            }
        }
        use rand::seq::SliceRandom;
        choices.shuffle(rng);
        let (k2, k12) = (k * k, (k + 1) * (k + 1));
        let sq = |and: &str| {
            format!(
                "{k} × {k} = {k2} {and} {} × {} = {k12}; {k2} < {m} < {k12}",
                k + 1,
                k + 1
            )
        };
        let expl = tr(
            format!("{}, so {answer}", sq("and")),
            format!("{}, así que {answer}", sq("y")),
            format!("{}; beraz, {answer}", sq("eta")),
            format!("{}; per tant, {answer}", sq("i")),
            format!("{}; polo tanto, {answer}", sq("e")),
        );
        return choice_q(
            tr(
                "Between which two whole numbers is this square root?",
                "¿Entre qué dos números enteros está esta raíz cuadrada?",
                "Zein bi zenbaki osoren artean dago erro karratu hau?",
                "Entre quins dos nombres enters es troba aquesta arrel quadrada?",
                "Entre que dous números enteiros está esta raíz cadrada?",
            ),
            format!("√{m}"),
            choices,
            answer,
            Some(expl),
        );
    }
    let (lo, hi) = [(1, 10), (4, 15), (11, 20)][t];
    let k: i64 = rng.gen_range(lo..=hi);
    let m = k * k;
    let base = format!("{k} × {k} = {m}");
    let res = format!("√{m} = {k}");
    let expl = tr(
        format!("{base}, so {res}"),
        format!("{base}, así que {res}"),
        format!("{base}; beraz, {res}"),
        format!("{base}; per tant, {res}"),
        format!("{base}; polo tanto, {res}"),
    );
    numeric(
        rng,
        wants_choice(i),
        tr(
            "Calculate the square root",
            "Calcula la raíz cuadrada",
            "Kalkulatu erro karratua",
            "Calcula l’arrel quadrada",
            "Calcula a raíz cadrada",
        ),
        format!("√{m} = ?"),
        k,
        3,
        Some(expl),
    )
}

/// Integer square root (floor).
fn isqrt(m: i64) -> i64 {
    let mut k = (m as f64).sqrt() as i64;
    while k * k > m {
        k -= 1;
    }
    while (k + 1) * (k + 1) <= m {
        k += 1;
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_by_step_evaluation() {
        let (states, v) = evaluate(tokens("a + b * c", &[3, 4, 2, 0, 0])).unwrap();
        assert_eq!(states, vec!["3 + 4 × 2", "3 + 8", "11"]);
        assert_eq!(v, 11);
        let (states, v) = evaluate(tokens("(a - b)^2 + c", &[5, 2, 1, 0, 0])).unwrap();
        assert_eq!(states, vec!["(5 − 2)^2 + 1", "3^2 + 1", "9 + 1", "10"]);
        assert_eq!(v, 10);
        let (states, _) = evaluate(tokens("a * b - c * d", &[2, 6, 3, 2, 0])).unwrap();
        assert_eq!(states, vec!["2 × 6 − 3 × 2", "12 − 3 × 2", "12 − 6", "6"]);
        // Inexact division and negative intermediate results are rejected.
        assert!(evaluate(tokens("a + b / c", &[1, 7, 2, 0, 0])).is_none());
        assert!(evaluate(tokens("a - b * c", &[2, 3, 4, 0, 0])).is_none());
    }

    #[test]
    fn integer_square_root() {
        for m in 0..500 {
            let k = isqrt(m);
            assert!(k * k <= m && (k + 1) * (k + 1) > m);
        }
    }

    #[test]
    fn addition_rule_texts() {
        let e = addition_rule(-7, 3);
        assert!(
            e.en.contains("Different signs") && e.en.ends_with("= \u{2212}4"),
            "{e:?}"
        );
        assert!(e.es.contains("mayor valor absoluto (\u{2212}7)"));
        let s = addition_rule(-2, -5);
        assert!(s.en.starts_with("Same signs: add 2 + 5 = 7"), "{s:?}");
        assert!(s.en.ends_with("\u{2212}2 + (\u{2212}5) = \u{2212}7"));
        assert!(addition_rule(4, -4).en.starts_with("Opposite numbers"));
    }
}
