//! World 7 — algebra I: evaluating expressions, like terms, equations.

use super::{
    choice_q, int, par, ranked_choices, tier, tr, typed, wants_choice, Input, Question, MINUS,
};
use crate::answer::Ratio;
use crate::diagnosis::{algebra, eval, problem::ratio_str, rs};
use crate::l10n::L10n;
use rand::Rng;

/// `" + 5"` / `" − 5"` after a first term.
fn signed(v: i64) -> String {
    if v < 0 {
        format!(" {MINUS} {}", -v)
    } else {
        format!(" + {v}")
    }
}

/// A coefficient of x as written: `x`, `−x`, `3x`, `−3x`.
fn xterm(c: i64) -> String {
    match c {
        1 => "x".into(),
        -1 => format!("{MINUS}x"),
        c => format!("{}x", int(c)),
    }
}

/// Terms (coef, is_x) written in order: `4x + 3 − 6x`.
fn terms_text(ts: &[(i64, bool)]) -> String {
    let mut s = String::new();
    for (i, (c, x)) in ts.iter().enumerate() {
        let body = |v: i64| if *x { xterm(v) } else { v.to_string() };
        if i == 0 {
            s.push_str(&if *x { xterm(*c) } else { int(*c) });
        } else if *c < 0 {
            s.push_str(&format!(" {MINUS} {}", body(-c)));
        } else {
            s.push_str(&format!(" + {}", body(*c)));
        }
    }
    s
}

/// `4 − 6 = −2` (or just `3` for a single number).
fn sum_chain(vals: &[i64]) -> String {
    let mut s = int(vals[0]);
    for v in &vals[1..] {
        s.push_str(&signed(*v));
    }
    if vals.len() > 1 {
        s.push_str(&format!(" = {}", int(vals.iter().sum())));
    }
    s
}

fn join_steps(parts: &[L10n]) -> L10n {
    let mut out = parts[0].clone();
    for p in &parts[1..] {
        out = super::join(&out, ". ", p);
    }
    out
}

/// Integer question with distractors from typical mistakes (negatives allowed).
fn int_question<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    answer: i64,
    mistakes: &[i64],
    explanation: L10n,
) -> Question {
    if choice {
        let mut cands: Vec<String> = mistakes.iter().map(|v| int(*v)).collect();
        for d in [1, -1, 10, 2, -10, 3] {
            cands.push(int(answer + d));
        }
        let choices = ranked_choices(rng, &answer.to_string(), cands);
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

// ------------------------------------------------------------------ evaluate_expressions

fn evaluate_prompt() -> L10n {
    tr(
        "Work out the value of the expression",
        "Calcula el valor de la expresión",
        "Kalkulatu adierazpenaren balioa",
        "Calcula el valor de l’expressió",
        "Calcula o valor da expresión",
    )
}

pub(super) fn evaluate_expressions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let x: i64 = if t == 2 {
        -rng.gen_range(1..=9)
    } else {
        rng.gen_range(1..=9)
    };
    let a: i64 = rng.gen_range(2..=9);
    let b: i64 = rng.gen_range(1..=12);
    let form = match t {
        0 => rng.gen_range(0..3),
        _ => rng.gen_range(1..8),
    };
    let xs = par(x);
    // (expression, chain after "=", answer, typical mistakes)
    let (expr, chain, ans, mistakes): (String, String, i64, Vec<i64>) = match form {
        0 => {
            let r = x + b;
            (
                format!("x + {b}"),
                format!("{} + {b} = {}", int(x), int(r)),
                r,
                vec![],
            )
        }
        1 | 2 => {
            let bb = if form == 1 { b } else { -b };
            let r = a * x + bb;
            let mut m = vec![];
            if x > 0 {
                m.push(10 * a + x + bb);
            } else {
                m.push(a * -x + bb);
            }
            (
                format!("{a}x{}", signed(bb)),
                format!(
                    "{a} × {xs}{} = {}{} = {}",
                    signed(bb),
                    int(a * x),
                    signed(bb),
                    int(r)
                ),
                r,
                m,
            )
        }
        3 | 4 => {
            let bb = if form == 3 { b } else { -b };
            let r = x * x + bb;
            let mut m = vec![2 * x + bb];
            if x < 0 {
                m.push(-x * x + bb);
            }
            (
                format!("x^2{}", signed(bb)),
                format!(
                    "{xs}^2{} = {}{} = {}",
                    signed(bb),
                    x * x,
                    signed(bb),
                    int(r)
                ),
                r,
                m,
            )
        }
        5 | 6 => {
            let bb = if form == 5 { b.min(9) } else { -b.min(9) };
            let inner = x + bb;
            let r = a * inner;
            let mut m = vec![a * x + bb];
            if x < 0 {
                m.push(a * (-x + bb));
            }
            (
                format!("{a}(x{})", signed(bb)),
                format!(
                    "{a} × ({}{}) = {a} × {} = {}",
                    int(x),
                    signed(bb),
                    par(inner),
                    int(r)
                ),
                r,
                m,
            )
        }
        _ => {
            let c = b + 10;
            let ax = a * x;
            let r = c - ax;
            let mut m = vec![];
            if x < 0 {
                m.push(c - a * -x);
            } else {
                m.push(c - (10 * a + x));
            }
            (
                format!("{c} {MINUS} {a}x"),
                format!(
                    "{c} {MINUS} {a} × {xs} = {c} {MINUS} {} = {}",
                    par(ax),
                    int(r)
                ),
                r,
                m,
            )
        }
    };
    let expression = format!("x = {} → {expr} = ?", int(x));
    let sub = chain;
    let expl = tr(
        format!("Replace x with {}: {sub}", int(x)),
        format!("Sustituye x por {}: {sub}", int(x)),
        format!("Ordeztu x {} zenbakiaz: {sub}", int(x)),
        format!("Substitueix x per {}: {sub}", int(x)),
        format!("Substitúe x por {}: {sub}", int(x)),
    );
    int_question(
        rng,
        wants_choice(i),
        evaluate_prompt(),
        expression,
        ans,
        &mistakes,
        expl,
    )
}

// ------------------------------------------------------------------ simplify_like_terms

fn like_prompt() -> L10n {
    tr(
        "Collect like terms and find the missing number",
        "Agrupa los términos semejantes y halla el número que falta",
        "Bildu antzeko gaiak eta aurkitu falta den zenbakia",
        "Agrupa els termes semblants i troba el nombre que falta",
        "Agrupa os termos semellantes e acha o número que falta",
    )
}

fn like_choice_prompt() -> L10n {
    tr(
        "Which expression is equal to this one?",
        "¿Qué expresión es igual a esta?",
        "Zein adierazpen da honen berdina?",
        "Quina expressió és igual a aquesta?",
        "Que expresión é igual a esta?",
    )
}

fn nonzero<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    let v = rng.gen_range(lo..=hi);
    if rng.gen_bool(0.5) {
        v
    } else {
        -v
    }
}

pub(super) fn simplify_like_terms<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    // Terms in order; `bracket` = Some((k, m)) means the first two terms are written k(x ± m).
    type Terms = Vec<(i64, bool)>;
    let (ts, bracket): (Terms, Option<(i64, i64)>) = loop {
        let a: i64 = rng.gen_range(2..=9);
        let ts: Vec<(i64, bool)> = match (t, rng.gen_range(0..3)) {
            (0, 0) | (0, 1) => {
                let b = rng.gen_range(1..=9);
                vec![(a, true), (b, true)]
            }
            (0, _) => vec![(a, true), (-rng.gen_range(1..a), true)],
            (1, 0) => vec![
                (a, true),
                (rng.gen_range(1..=9), false),
                (nonzero(rng, 1, 9), true),
            ],
            (1, _) => vec![
                (a, true),
                (rng.gen_range(1..=9), false),
                (nonzero(rng, 1, 9), true),
                (nonzero(rng, 1, 9), false),
            ],
            (_, 0) => vec![(a, true), (-rng.gen_range(a + 1..=a + 8), true)],
            (_, 1) => vec![
                (nonzero(rng, 2, 9), true),
                (nonzero(rng, 1, 9), false),
                (nonzero(rng, 1, 9), true),
                (nonzero(rng, 1, 12), false),
            ],
            _ => {
                let k = rng.gen_range(2..=5);
                let m = nonzero(rng, 1, 6);
                let ts = vec![(k, true), (k * m, false), (nonzero(rng, 1, 9), true)];
                if k + ts[2].0 != 0 {
                    break (ts, Some((k, m)));
                }
                continue;
            }
        };
        let xa: i64 = ts.iter().filter(|t| t.1).map(|t| t.0).sum();
        if xa != 0 {
            break (ts, None);
        }
    };
    let xa: i64 = ts.iter().filter(|t| t.1).map(|t| t.0).sum();
    let xc: Vec<i64> = ts.iter().filter(|t| t.1).map(|t| t.0).collect();
    let nc: Vec<i64> = ts.iter().filter(|t| !t.1).map(|t| t.0).collect();
    let nb: i64 = nc.iter().sum();
    let lhs = match bracket {
        Some((k, m)) => format!(
            "{k}(x{}){}",
            signed(m),
            after_bracket(&terms_text(&ts[2..]))
        ),
        None => terms_text(&ts),
    };
    let result = algebra::lin_text(algebra::Lin {
        a: eval::int(xa),
        b: eval::int(nb),
    })
    .unwrap_or_default();
    let mut steps = Vec::new();
    if let Some((k, m)) = bracket {
        let e = format!("{k}(x{}) = {k}x{}", signed(m), signed(k * m));
        steps.push(tr(
            format!("Expand the brackets: {e}"),
            format!("Quita los paréntesis: {e}"),
            format!("Kendu parentesiak: {e}"),
            format!("Treu els parèntesis: {e}"),
            format!("Quita as parénteses: {e}"),
        ));
    }
    let xs = sum_chain(&xc);
    steps.push(tr(
        format!("x terms: {xs}, so {}", xterm(xa)),
        format!("Términos con x: {xs}, así que {}", xterm(xa)),
        format!("x duten gaiak: {xs}; beraz, {}", xterm(xa)),
        format!("Termes amb x: {xs}; per tant, {}", xterm(xa)),
        format!("Termos con x: {xs}; polo tanto, {}", xterm(xa)),
    ));
    if !nc.is_empty() {
        let ns = sum_chain(&nc);
        steps.push(tr(
            format!("Numbers: {ns}"),
            format!("Números: {ns}"),
            format!("Zenbakiak: {ns}"),
            format!("Nombres: {ns}"),
            format!("Números: {ns}"),
        ));
    }
    steps.push(tr(
        format!("Result: {result}"),
        format!("Resultado: {result}"),
        format!("Emaitza: {result}"),
        format!("Resultat: {result}"),
        format!("Resultado: {result}"),
    ));
    let expl = join_steps(&steps);

    if wants_choice(i) {
        let all: i64 = ts.iter().map(|t| t.0).sum();
        let abs_x: i64 = xc.iter().map(|v| v.abs()).sum();
        let lt = |a: i64, b: i64| {
            algebra::lin_text(algebra::Lin {
                a: eval::int(a),
                b: eval::int(b),
            })
            .unwrap_or_default()
        };
        let mut cands = vec![
            lt(all, 0),
            lt(abs_x, nb),
            lt(xa, -nb),
            lt(-xa, nb),
            lt(xa + 1, nb),
            lt(xa, nb + 1),
        ];
        if nb == 0 {
            cands.push(lt(xa, xa));
        }
        cands.retain(|c| !c.is_empty() && *c != result);
        let choices = ranked_choices(rng, &result, cands);
        return choice_q(like_choice_prompt(), lhs, choices, result, Some(expl));
    }
    let ask_x = nc.is_empty() || t == 0 || rng.gen_bool(0.6);
    let (expression, ans) = if ask_x {
        let rest = if nb == 0 { String::new() } else { signed(nb) };
        (format!("{lhs} = ?x{rest}"), xa)
    } else {
        (format!("{lhs} = {} + ?", xterm(xa)), nb)
    };
    typed(
        Input::Integer,
        like_prompt(),
        expression,
        ans.to_string(),
        Some(expl),
    )
}

/// The terms after a bracket: `"4x"` → `" + 4x"`, `"−4x"` → `" − 4x"`.
fn after_bracket(rest: &str) -> String {
    match rest.strip_prefix(MINUS) {
        Some(r) => format!(" {MINUS} {r}"),
        None => format!(" + {rest}"),
    }
}

// ------------------------------------------------------------------ equations

/// A linear equation `a·x + b = c·x + d` as written, with its worked solution.
struct LinEq {
    /// `Some(k)`: the x term is written `x/k` (a = 1/k).
    over: Option<i64>,
    a: i64,
    b: i64,
    c: i64,
    d: i64,
    /// Written `k(x + m)` on the left.
    bracket: Option<(i64, i64)>,
    /// Written with the sides swapped (`20 = 3x + 2`).
    swapped: bool,
}

/// `A·x + B` with A = num/den (den 1, or A = 1/k shown as `x/k`).
fn side(a: Ratio, b: i64) -> String {
    let xs = if a.num == 0 {
        String::new()
    } else if a.den == 1 {
        xterm(a.num as i64)
    } else if a.num == 1 {
        format!("x/{}", a.den)
    } else {
        format!("{}x", rs(a))
    };
    if xs.is_empty() {
        return int(b);
    }
    if b == 0 {
        xs
    } else {
        format!("{xs}{}", signed(b))
    }
}

impl LinEq {
    fn a_ratio(&self) -> Ratio {
        match self.over {
            Some(k) => eval::ratio(1, k as i128).unwrap_or(eval::int(0)),
            None => eval::int(self.a),
        }
    }

    fn left_text(&self) -> String {
        match self.bracket {
            Some((k, m)) => format!("{k}(x{})", signed(m)),
            None => side(self.a_ratio(), self.b),
        }
    }

    fn right_text(&self) -> String {
        side(eval::int(self.c), self.d)
    }

    fn text(&self) -> String {
        let (l, r) = (self.left_text(), self.right_text());
        if self.swapped {
            format!("{r} = {l}")
        } else {
            format!("{l} = {r}")
        }
    }

    fn solution(&self) -> Option<Ratio> {
        let a = eval::sub(self.a_ratio(), eval::int(self.c))?;
        eval::div(eval::int(self.d - self.b), a)
    }

    /// Worked steps, each with the equation after it.
    fn explanation(&self) -> L10n {
        let mut steps: Vec<L10n> = Vec::new();
        let a = self.a_ratio();
        let (b, c, d) = (self.b, self.c, self.d);
        if self.swapped {
            let e = format!("{} = {}", self.left_text(), self.right_text());
            steps.push(tr(
                format!("Swap the two sides: {e}"),
                format!("Da la vuelta a la igualdad: {e}"),
                format!("Trukatu bi aldeak: {e}"),
                format!("Gira la igualtat: {e}"),
                format!("Dálle a volta á igualdade: {e}"),
            ));
        }
        if let Some((k, m)) = self.bracket {
            let e = format!("{} = {}", side(a, b), self.right_text());
            let ex = format!("{k}(x{}) = {}", signed(m), side(a, b));
            steps.push(tr(
                format!("Expand the brackets ({ex}): {e}"),
                format!("Quita los paréntesis ({ex}): {e}"),
                format!("Kendu parentesiak ({ex}): {e}"),
                format!("Treu els parèntesis ({ex}): {e}"),
                format!("Quita as parénteses ({ex}): {e}"),
            ));
        }
        let a2 = eval::sub(a, eval::int(c)).unwrap_or(a);
        if c != 0 {
            let e = format!("{} = {}", side(a2, b), int(d));
            let cx = xterm(c);
            steps.push(tr(
                format!("Subtract {cx} from both sides: {e}"),
                format!("Resta {cx} a los dos lados: {e}"),
                format!("Kendu {cx} bi aldeei: {e}"),
                format!("Resta {cx} als dos costats: {e}"),
                format!("Resta {cx} aos dous lados: {e}"),
            ));
        }
        let rhs = d - b;
        if b != 0 {
            let e = format!("{} = {}", side(a2, 0), int(rhs));
            let v = b.abs();
            steps.push(if b > 0 {
                tr(
                    format!("Subtract {v} from both sides: {e}"),
                    format!("Resta {v} a los dos lados: {e}"),
                    format!("Kendu {v} bi aldeei: {e}"),
                    format!("Resta {v} als dos costats: {e}"),
                    format!("Resta {v} aos dous lados: {e}"),
                )
            } else {
                tr(
                    format!("Add {v} to both sides: {e}"),
                    format!("Suma {v} a los dos lados: {e}"),
                    format!("Batu {v} bi aldeei: {e}"),
                    format!("Suma {v} als dos costats: {e}"),
                    format!("Suma {v} aos dous lados: {e}"),
                )
            });
        }
        let sol = self.solution().unwrap_or(eval::int(0));
        if a2 != eval::int(1) {
            let e = format!("x = {}", rs(sol));
            if a2.den != 1 {
                let k = a2.den;
                steps.push(tr(
                    format!("Multiply both sides by {k}: {e}"),
                    format!("Multiplica los dos lados por {k}: {e}"),
                    format!("Biderkatu bi aldeak {k} zenbakiaz: {e}"),
                    format!("Multiplica els dos costats per {k}: {e}"),
                    format!("Multiplica os dous lados por {k}: {e}"),
                ));
            } else {
                let k = par(a2.num as i64);
                let e = if sol.den == 1 {
                    e
                } else {
                    format!("x = {} ÷ {k} = {}", int(rhs), rs(sol))
                };
                steps.push(tr(
                    format!("Divide both sides by {k}: {e}"),
                    format!("Divide los dos lados entre {k}: {e}"),
                    format!("Zatitu bi aldeak {k} zenbakiaz: {e}"),
                    format!("Divideix els dos costats entre {k}: {e}"),
                    format!("Divide os dous lados entre {k}: {e}"),
                ));
            }
        }
        if sol.den == 1 {
            let x = sol.num as i64;
            let (l, r) = if self.swapped {
                (self.right_text(), self.left_text())
            } else {
                (self.left_text(), self.right_text())
            };
            // Substitute only into the side(s) with x: a number side would only give a
            // tautology like "22 = 22" (cycle 16).
            let sub = |side: &str| -> Option<String> {
                if !side.contains('x') {
                    return None;
                }
                let v = algebra::value_at(side, x).map(rs)?;
                Some(format!("{} = {v}", algebra::substitute(side, x)?))
            };
            let checks: Vec<String> = [sub(&l), sub(&r)].into_iter().flatten().collect();
            match checks.as_slice() {
                [one] => steps.push(tr(
                    format!("Check: {one}"),
                    format!("Comprobación: {one}"),
                    format!("Egiaztapena: {one}"),
                    format!("Comprovació: {one}"),
                    format!("Comprobación: {one}"),
                )),
                [a, b] => steps.push(tr(
                    format!("Check: {a} and {b}"),
                    format!("Comprobación: {a} y {b}"),
                    format!("Egiaztapena: {a} eta {b}"),
                    format!("Comprovació: {a} i {b}"),
                    format!("Comprobación: {a} e {b}"),
                )),
                _ => {}
            }
        }
        if steps.is_empty() {
            let e = format!("x = {}", rs(sol));
            steps.push(tr(e.clone(), e.clone(), e.clone(), e.clone(), e));
        }
        join_steps(&steps)
    }

    /// Typical wrong answers (for the choices).
    fn mistakes(&self) -> Vec<Ratio> {
        let mut out = Vec::new();
        let a = eval::sub(self.a_ratio(), eval::int(self.c)).unwrap_or(eval::int(1));
        let (b, d) = (self.b, self.d);
        let push = |out: &mut Vec<Ratio>, v: Option<Ratio>| {
            if let Some(v) = v {
                out.push(v);
            }
        };
        // Moved b without changing its sign.
        push(&mut out, eval::div(eval::int(d + b), a));
        // Forgot to divide / divided one side.
        if a != eval::int(1) {
            out.push(eval::int(d - b));
            push(&mut out, eval::mul(eval::int(d - b), a));
        }
        if let Some(s) = self.solution() {
            out.push(eval::neg(s));
        }
        out
    }
}

fn eq_prompt(neg_frac: bool) -> L10n {
    if neg_frac {
        tr(
            "Solve the equation: what is x? (It can be negative or a fraction.)",
            "Resuelve la ecuación: ¿cuánto vale x? (Puede ser negativo o una fracción.)",
            "Ebatzi ekuazioa: zenbat da x? (Negatiboa edo zatiki bat izan daiteke.)",
            "Resol l’equació: quant val x? (Pot ser negatiu o una fracció.)",
            "Resolve a ecuación: canto vale x? (Pode ser negativo ou unha fracción.)",
        )
    } else {
        tr(
            "Solve the equation: what is x?",
            "Resuelve la ecuación: ¿cuánto vale x?",
            "Ebatzi ekuazioa: zenbat da x?",
            "Resol l’equació: quant val x?",
            "Resolve a ecuación: canto vale x?",
        )
    }
}

fn eq_question<R: Rng + ?Sized>(rng: &mut R, i: usize, e: LinEq, neg_frac: bool) -> Question {
    let sol = e.solution().unwrap_or(eval::int(0));
    let answer = ratio_str(sol);
    let expl = e.explanation();
    if wants_choice(i) {
        let mut cands: Vec<String> = e.mistakes().into_iter().map(rs).collect();
        if sol.den == 1 {
            let s = sol.num as i64;
            cands.extend([int(s + 1), int(s - 1), int(s + 2), int(s + 10)]);
        } else {
            cands.push(rs(eval::div(eval::int(1), sol).unwrap_or(sol)));
            cands.push(rs(eval::add(sol, eval::int(1)).unwrap_or(sol)));
        }
        if !neg_frac {
            cands.retain(|c| !c.starts_with(MINUS) && !c.contains('/'));
        }
        let choices = ranked_choices(rng, &answer, cands);
        return choice_q(eq_prompt(neg_frac), e.text(), choices, answer, Some(expl));
    }
    let input = if sol.den == 1 {
        Input::Integer
    } else {
        Input::Fraction
    };
    typed(input, eq_prompt(neg_frac), e.text(), answer, Some(expl))
}

fn plain(a: i64, b: i64, d: i64) -> LinEq {
    LinEq {
        over: None,
        a,
        b,
        c: 0,
        d,
        bracket: None,
        swapped: false,
    }
}

pub(super) fn one_step_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let x: i64 = rng.gen_range(2..=15);
    let k: i64 = rng.gen_range(2..=9);
    let b: i64 = rng.gen_range(1..=20);
    let e = match (t, rng.gen_range(0..2)) {
        (0, 0) => plain(1, b, x + b),
        (0, _) => {
            let b = rng.gen_range(1..=x.max(2) - 1).max(1);
            plain(1, -b, x - b)
        }
        (1, 0) => plain(k, 0, k * x),
        (1, _) => LinEq {
            swapped: true,
            ..plain(1, b, x + b)
        },
        (_, 0) => LinEq {
            over: Some(k),
            ..plain(1, 0, rng.gen_range(2..=10))
        },
        (_, _) => {
            let a = rng.gen_range(6..=12);
            plain(a, 0, a * x)
        }
    };
    eq_question(rng, i, e, false)
}

pub(super) fn two_step_equations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let x: i64 = rng.gen_range(1..=10);
    let a: i64 = rng.gen_range(2..=6);
    let b: i64 = rng.gen_range(1..=15);
    let e = match (t, rng.gen_range(0..2)) {
        (0, 0) => plain(a, b, a * x + b),
        (0, _) => {
            let x = rng.gen_range(3..=10);
            let b = rng.gen_range(1..a * x);
            plain(a, -b, a * x - b)
        }
        (1, 0) => LinEq {
            over: Some(a),
            ..plain(1, b, x + b)
        },
        (1, _) => LinEq {
            swapped: true,
            ..plain(a, b, a * x + b)
        },
        (_, 0) => {
            let m = if rng.gen_bool(0.5) {
                rng.gen_range(1..=6)
            } else {
                -rng.gen_range(1..x.max(2))
            };
            let x = if x + m <= 0 { 1 - m } else { x };
            LinEq {
                bracket: Some((a, m)),
                ..plain(a, a * m, a * (x + m))
            }
        }
        (_, _) => {
            let x = rng.gen_range(2..=6);
            let c = 20 + rng.gen_range(0..=30);
            // c − a·x = d with d > 0
            let a = rng.gen_range(2..=(c - 1) / x).min(6);
            LinEq {
                over: None,
                a: -a,
                b: c,
                c: 0,
                d: c - a * x,
                bracket: None,
                swapped: false,
            }
        }
    };
    eq_question(rng, i, e, false)
}

pub(super) fn equations_negatives_fractions<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let a: i64 = rng.gen_range(2..=9);
    let e = match (t, rng.gen_range(0..2)) {
        (0, 0) => {
            let x = -rng.gen_range(1..=12);
            let b = rng.gen_range(-x + 1..=-x + 15);
            plain(1, b, x + b)
        }
        (0, _) => {
            let x = -rng.gen_range(2..=10);
            plain(a, 0, a * x)
        }
        (1, 0) => {
            let x = -rng.gen_range(1..=8);
            let b = nonzero(rng, 1, 15);
            plain(a, b, a * x + b)
        }
        (1, _) => {
            // a·x = d with a non-whole solution.
            let d = loop {
                let d = nonzero(rng, 1, 30);
                if d % a != 0 {
                    break d;
                }
            };
            plain(a, 0, d)
        }
        (_, 0) => {
            // a·x + b = c·x + d, a > c > 0.
            let c = rng.gen_range(1..a);
            let x = nonzero(rng, 1, 8);
            let b = nonzero(rng, 1, 12);
            plain(a, b, 0).with_rhs_x(c, x)
        }
        (_, _) => {
            // k(x + m) = d with a fraction or negative solution.
            let k = rng.gen_range(2..=5);
            let m = nonzero(rng, 1, 6);
            let d = loop {
                let d = nonzero(rng, 1, 25);
                let sol_num = d - k * m; // k·x = d − k·m
                if sol_num != 0 && (sol_num % k != 0 || sol_num < 0) {
                    break d;
                }
            };
            LinEq {
                bracket: Some((k, m)),
                ..plain(k, k * m, d)
            }
        }
    };
    eq_question(rng, i, e, true)
}

impl LinEq {
    /// Put `c·x + d` on the right so that the solution is `x`.
    fn with_rhs_x(mut self, c: i64, x: i64) -> Self {
        self.c = c;
        // a·x + b = c·x + d  ⇔  d = (a − c)·x + b
        self.d = (self.a - c) * x + self.b;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cycle 16: no explanation of any generated equation checks a bare number against
    /// itself ("Check: 22 = 22 and …").
    #[test]
    fn equation_checks_are_never_tautologies() {
        use rand::{rngs::StdRng, SeedableRng};
        let mut rng = StdRng::seed_from_u64(16);
        for key in [
            "one_step_equations",
            "two_step_equations",
            "equations_negatives_fractions",
        ] {
            for _ in 0..300 {
                for i in 0..10 {
                    let q = crate::generators::generate_at(key, &mut rng, i, 10).unwrap();
                    let Some(ex) = q.explanation else { continue };
                    for text in ex.all() {
                        let Some((_, check)) = text.rsplit_once(": ") else {
                            continue;
                        };
                        for part in check.split([' ']).collect::<Vec<_>>().windows(3) {
                            if part[1] == "=" && part[0] == part[2] {
                                let n = part[0];
                                let bare = n.chars().all(|c| c.is_ascii_digit() || c == '\u{2212}');
                                assert!(
                                    !bare || !text.contains(&format!(": {n} = {n}")),
                                    "{key}: {text}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn helpers_write_terms() {
        assert_eq!(
            terms_text(&[(4, true), (3, false), (-6, true)]),
            "4x + 3 − 6x"
        );
        assert_eq!(terms_text(&[(1, true), (-1, true)]), "x − x");
        assert_eq!(terms_text(&[(-2, true), (5, false)]), "−2x + 5");
        assert_eq!(sum_chain(&[4, -6]), "4 − 6 = −2");
        assert_eq!(sum_chain(&[3]), "3");
        assert_eq!(side(eval::int(1), -4), "x − 4");
        assert_eq!(side(eval::ratio(1, 4).unwrap(), 2), "x/4 + 2");
        assert_eq!(side(eval::int(0), -7), "−7");
        let e = LinEq {
            bracket: Some((3, -2)),
            ..plain(3, -6, 12)
        };
        assert_eq!(e.text(), "3(x − 2) = 12");
        assert_eq!(e.solution(), Some(eval::int(6)));
        let e = plain(2, 3, 11);
        assert_eq!(e.text(), "2x + 3 = 11");
        let ex = e.explanation();
        assert_eq!(
            ex.en,
            "Subtract 3 from both sides: 2x = 8. Divide both sides by 2: x = 4. Check: 2 × 4 + 3 = 11"
        );
        let e = LinEq {
            swapped: true,
            ..plain(1, 6, 15)
        };
        assert_eq!(e.text(), "15 = x + 6");
        // Cycle 16: the check substitutes into the x side only (no "15 = 15" tautology).
        let ex = e.explanation();
        assert!(ex.en.ends_with("Check: 9 + 6 = 15"), "{}", ex.en);
        assert!(!ex.en.contains("15 = 15"), "{}", ex.en);
        assert!(ex.es.ends_with("Comprobación: 9 + 6 = 15"), "{}", ex.es);
        let e = plain(5, 2, 0).with_rhs_x(2, -3);
        assert_eq!(e.text(), "5x + 2 = 2x − 7");
        assert!(e
            .explanation()
            .en
            .contains("Subtract 2x from both sides: 3x + 2 = −7"));
        let e = plain(4, 0, 6);
        assert!(
            e.explanation().en.ends_with("x = 6 ÷ 4 = 3/2"),
            "{:?}",
            e.explanation()
        );
    }
}
