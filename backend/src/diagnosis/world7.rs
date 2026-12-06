//! Heuristics for world 7: evaluating expressions, like terms and linear equations.

use super::algebra::{self, Lin, Term};
use super::eval::{self, Mode};
use super::problem::Problem;
use super::{l5, n, par, rs, Cand, Given};
use crate::answer::Ratio;
use crate::l10n::L10n;

const MINUS: &str = "\u{2212}";

fn whole(r: Ratio) -> Option<i64> {
    (r.den == 1).then_some(r.num as i64)
}

/// `4 − 6 = −2` (a single value is just written).
fn sum_chain(vals: &[Ratio]) -> String {
    let mut s = rs(vals[0]);
    for v in &vals[1..] {
        if v.num < 0 {
            s.push_str(&format!(" {MINUS} {}", rs(eval::neg(*v))));
        } else {
            s.push_str(&format!(" + {}", rs(*v)));
        }
    }
    if vals.len() > 1 {
        let total = vals
            .iter()
            .try_fold(eval::int(0), |a, b| eval::add(a, *b))
            .unwrap_or(eval::int(0));
        s.push_str(&format!(" = {}", rs(total)));
    }
    s
}

/// "x terms: 4 − 6 = −2; numbers: 3 − 7 = −4 → −2x − 4" in five languages.
fn like_summary(ts: &[Term]) -> Option<L10n> {
    let xs: Vec<Ratio> = ts.iter().filter(|t| t.x).map(|t| t.coef).collect();
    let ns: Vec<Ratio> = ts.iter().filter(|t| !t.x).map(|t| t.coef).collect();
    let res = algebra::lin_text(Lin::of(ts)?)?;
    let xc = if xs.is_empty() {
        "0".to_string()
    } else {
        sum_chain(&xs)
    };
    Some(if ns.is_empty() {
        l5!(
            "x terms: {xc} → {res}",
            "términos con x: {xc} → {res}",
            "x duten gaiak: {xc} → {res}",
            "termes amb x: {xc} → {res}",
            "termos con x: {xc} → {res}",
        )
    } else {
        let nc = sum_chain(&ns);
        l5!(
            "x terms: {xc}; numbers: {nc} → {res}",
            "términos con x: {xc}; números: {nc} → {res}",
            "x duten gaiak: {xc}; zenbakiak: {nc} → {res}",
            "termes amb x: {xc}; nombres: {nc} → {res}",
            "termos con x: {xc}; números: {nc} → {res}",
        )
    })
}

/// The text with its first letter upper-cased (for a summary that starts a sentence).
fn sentence(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `A·x` as written in a worked step: `2x`, `x`, `x/4`, `−3x`.
fn ax(a: Ratio) -> String {
    if a.den == 1 {
        match a.num {
            1 => "x".into(),
            -1 => format!("{MINUS}x"),
            v => format!("{}x", n(v as i64)),
        }
    } else if a.num == 1 {
        format!("x/{}", a.den)
    } else {
        format!("{}x", rs(a))
    }
}

/// Worked solution of `A·x + B = C`: "2x = 11 − 3 = 8, x = 8 ÷ 2 = 4".
fn worked(a: Ratio, b: Ratio, c: Ratio) -> Option<String> {
    let rhs = eval::sub(c, b)?;
    let sol = eval::div(rhs, a)?;
    let mut parts = Vec::new();
    if b.num != 0 {
        let op = if b.num > 0 {
            format!("{} {MINUS} {}", rs(c), rs(b))
        } else {
            format!("{} + {}", rs(c), rs(eval::neg(b)))
        };
        parts.push(format!("{} = {op} = {}", ax(a), rs(rhs)));
    }
    if a != eval::int(1) {
        if a.den != 1 && a.num == 1 {
            parts.push(format!("x = {} × {} = {}", rs(rhs), a.den, rs(sol)));
        } else if a.den == 1 {
            parts.push(format!(
                "x = {} ÷ {} = {}",
                rs(rhs),
                par(a.num as i64),
                rs(sol)
            ));
        } else {
            return None;
        }
    }
    if parts.is_empty() {
        parts.push(format!("x = {}", rs(sol)));
    }
    Some(parts.join(", "))
}

fn wrong_sign_msg(ws: &str) -> L10n {
    l5!(
        "The size is right, but the sign is wrong: {ws}.",
        "El número está bien, pero el signo no: {ws}.",
        "Zenbakia ondo dago, baina zeinua ez: {ws}.",
        "El nombre és correcte, però el signe no: {ws}.",
        "O número está ben, pero o signo non: {ws}.",
    )
}

fn moved_msg(ws: &str) -> L10n {
    l5!(
        "A term changes its operation when it moves to the other side: + becomes − and − becomes +. {ws}.",
        "Un término cambia de operación al pasar al otro lado: + pasa a − y − pasa a +. {ws}.",
        "Gai bat beste aldera pasatzean, eragiketa aldatzen zaio: + − bihurtzen da, eta − +. {ws}.",
        "Un terme canvia d’operació quan passa a l’altre costat: + passa a − i − passa a +. {ws}.",
        "Un termo cambia de operación ao pasar ao outro lado: + pasa a − e − pasa a +. {ws}.",
    )
}

fn brackets_msg(rest: &str) -> L10n {
    l5!(
        "The number in front of the brackets multiplies everything inside: {rest}.",
        "El número delante del paréntesis multiplica todo lo de dentro: {rest}.",
        "Parentesiaren aurreko zenbakiak barruko guztia biderkatzen du: {rest}.",
        "El nombre davant del parèntesi multiplica tot el que hi ha dins: {rest}.",
        "O número diante da paréntese multiplica todo o de dentro: {rest}.",
    )
}

/// `2x` with x = 3 read as 23: every "<digits>x" glued to the digits of x.
fn juxtaposed(expr: &str, x: i64) -> Option<(Ratio, String)> {
    if x <= 0
        || !expr
            .chars()
            .zip(expr.chars().skip(1))
            .any(|(a, b)| a.is_ascii_digit() && b == 'x')
    {
        return None;
    }
    let mut glued = String::new();
    let mut prev: Option<char> = None;
    for c in expr.chars() {
        if c == 'x' && prev.is_some_and(|p| p.is_ascii_digit()) {
            glued.push_str(&x.to_string());
        } else {
            glued.push(c);
        }
        prev = Some(c);
    }
    // The coefficient in front of the (first) x.
    let a: String = {
        let i = expr.find('x')?;
        expr[..i]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .chars()
            .rev()
            .collect()
    };
    if a.is_empty() {
        return None;
    }
    Some((eval::eval(&algebra::substitute(&glued, x)?)?, a))
}

pub(super) fn candidates(p: &Problem, _given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    match p {
        P::Evaluate { x, expr } => {
            let x = *x;
            let (Some(sub), Some(ans)) = (algebra::substitute(expr, x), algebra::value_at(expr, x))
            else {
                return;
            };
            let chain = format!("{sub} = {}", rs(ans));
            if let Some((v, a)) = juxtaposed(expr, x) {
                out.push(Cand::num(
                    "juxtaposed_digits",
                    v,
                    l5!(
                        "{a}x means {a} × x, not the number {a}{x}: {chain}.",
                        "{a}x significa {a} × x, no el número {a}{x}: {chain}.",
                        "{a}x idazteak {a} × x esan nahi du, ez {a}{x} zenbakia: {chain}.",
                        "{a}x vol dir {a} × x, no el nombre {a}{x}: {chain}.",
                        "{a}x significa {a} × x, non o número {a}{x}: {chain}.",
                    ),
                ));
            }
            if expr.contains("x^2") {
                if let Some(v) = algebra::value_at(&expr.replace("x^2", "2x"), x) {
                    out.push(Cand::num(
                        "multiplied_base_exponent",
                        v,
                        l5!(
                            "x^2 means x × x, not 2 × x: {chain}.",
                            "x^2 significa x × x, no 2 × x: {chain}.",
                            "x^2 idazteak x × x esan nahi du, ez 2 × x: {chain}.",
                            "x^2 vol dir x × x, no 2 × x: {chain}.",
                            "x^2 significa x × x, non 2 × x: {chain}.",
                        ),
                    ));
                }
                if x < 0 {
                    if let Some(v) = algebra::value_at(&expr.replace("x^2", "(0 \u{2212} x^2)"), x)
                    {
                        let (xs, x2) = (par(x), x * x);
                        out.push(Cand::num(
                            "squared_negative",
                            v,
                            l5!(
                                "The square of a negative number is positive: {xs} × {xs} = {x2}. {chain}.",
                                "El cuadrado de un número negativo es positivo: {xs} × {xs} = {x2}. {chain}.",
                                "Zenbaki negatibo baten karratua positiboa da: {xs} × {xs} = {x2}. {chain}.",
                                "El quadrat d’un nombre negatiu és positiu: {xs} × {xs} = {x2}. {chain}.",
                                "O cadrado dun número negativo é positivo: {xs} × {xs} = {x2}. {chain}.",
                            ),
                        ));
                    }
                }
            }
            if expr.contains('(') {
                if let Some(v) =
                    eval::tokenize(&sub).and_then(|t| eval::eval_tokens(&t, Mode::IgnoreBrackets))
                {
                    out.push(Cand::num("ignored_brackets", v, brackets_msg(&chain)));
                }
            }
            if x < 0 {
                if let Some(v) = algebra::value_at(expr, -x) {
                    let xs = n(x);
                    out.push(Cand::num(
                        "ignored_sign",
                        v,
                        l5!(
                            "x is {xs}, a negative number: keep its sign. {chain}.",
                            "x vale {xs}, un número negativo: mantén su signo. {chain}.",
                            "x = {xs} da, zenbaki negatibo bat: mantendu zeinua. {chain}.",
                            "x val {xs}, un nombre negatiu: mantén-ne el signe. {chain}.",
                            "x vale {xs}, un número negativo: mantén o seu signo. {chain}.",
                        ),
                    ));
                }
            }
        }
        P::LikeTerms { lhs, ask_x } => {
            let Some(ts) = algebra::terms(lhs, false) else {
                return;
            };
            let Some(sum) = like_summary(&ts) else { return };
            let (se, ses, seu, sca, sgl) = (sum.en, sum.es, sum.eu, sum.ca, sum.gl);
            // Sentence starts after a full stop: capitalised ("... entre sí. Términos con x: ...").
            let (ces, cca, cgl) = (sentence(&ses), sentence(&sca), sentence(&sgl));
            let pick = |ts: &[Term], abs: bool| {
                ts.iter()
                    .filter(|t| t.x == *ask_x)
                    .map(|t| {
                        if abs {
                            Ratio {
                                num: t.coef.num.abs(),
                                den: t.coef.den,
                            }
                        } else {
                            t.coef
                        }
                    })
                    .try_fold(eval::int(0), eval::add)
            };
            let Some(correct) = pick(&ts, false) else {
                return;
            };
            if ts.iter().any(|t| t.x) && ts.iter().any(|t| !t.x) {
                if let Some(all) = ts
                    .iter()
                    .try_fold(eval::int(0), |a, t| eval::add(a, t.coef))
                {
                    out.push(Cand::num(
                        "combined_unlike_terms",
                        all,
                        l5!(
                            "Only like terms can be added: x terms with x terms and numbers with numbers. {se}.",
                            "Solo se suman términos semejantes: los términos con x entre sí y los números entre sí. {ces}.",
                            "Antzeko gaiak bakarrik batu daitezke: x duten gaiak elkarrekin, eta zenbakiak elkarrekin. {seu}.",
                            "Només se sumen termes semblants: els termes amb x entre ells i els nombres entre ells. {cca}.",
                            "Só se suman termos semellantes: os termos con x entre si e os números entre si. {cgl}.",
                        ),
                    ));
                }
            }
            if let Some(v) = pick(&ts, true) {
                out.push(Cand::num(
                    "ignored_sign",
                    v,
                    l5!(
                        "Watch the signs: a minus belongs to the term after it. {se}.",
                        "Cuidado con los signos: el menos va con el término que le sigue. {ces}.",
                        "Kontuz zeinuekin: minus zeinua atzetik datorren gaiarena da. {seu}.",
                        "Compte amb els signes: el menys va amb el terme que el segueix. {cca}.",
                        "Coidado cos signos: o menos vai co termo que o segue. {cgl}.",
                    ),
                ));
            }
            if correct.num != 0 {
                out.push(Cand::num(
                    "wrong_sign",
                    eval::neg(correct),
                    l5!(
                        "The size is right, but the sign is wrong. {se}.",
                        "El número está bien, pero el signo no. {ces}.",
                        "Zenbakia ondo dago, baina zeinua ez. {seu}.",
                        "El nombre és correcte, però el signe no. {cca}.",
                        "O número está ben, pero o signo non. {cgl}.",
                    ),
                ));
            }
            if lhs.contains('(') {
                if let Some(v) = algebra::terms(lhs, true).and_then(|w| pick(&w, false)) {
                    out.push(Cand::num(
                        "ignored_brackets",
                        v,
                        brackets_l5(&ses, &seu, &sca, &sgl, &se),
                    ));
                }
            }
        }
        P::LikeChoice(lhs) => {
            let Some(ts) = algebra::terms(lhs, false) else {
                return;
            };
            let (Some(l), Some(sum)) = (Lin::of(&ts), like_summary(&ts)) else {
                return;
            };
            let lt = |a: Ratio, b: Ratio| algebra::lin_text(Lin { a, b });
            let (se, ses, seu, sca, sgl) = (sum.en, sum.es, sum.eu, sum.ca, sum.gl);
            // Sentence starts after a full stop: capitalised ("... entre sí. Términos con x: ...").
            let (ces, cca, cgl) = (sentence(&ses), sentence(&sca), sentence(&sgl));
            if ts.iter().any(|t| t.x) && ts.iter().any(|t| !t.x) {
                if let Some(t) = eval::add(l.a, l.b).and_then(|s| lt(s, eval::int(0))) {
                    out.push(Cand::text(
                        "combined_unlike_terms",
                        t,
                        l5!(
                            "Only like terms can be added: x terms with x terms and numbers with numbers. {se}.",
                            "Solo se suman términos semejantes: los términos con x entre sí y los números entre sí. {ces}.",
                            "Antzeko gaiak bakarrik batu daitezke: x duten gaiak elkarrekin, eta zenbakiak elkarrekin. {seu}.",
                            "Només se sumen termes semblants: els termes amb x entre ells i els nombres entre ells. {cca}.",
                            "Só se suman termos semellantes: os termos con x entre si e os números entre si. {cgl}.",
                        ),
                    ));
                }
            }
            let abs_x = ts.iter().filter(|t| t.x).try_fold(eval::int(0), |a, t| {
                eval::add(
                    a,
                    Ratio {
                        num: t.coef.num.abs(),
                        den: t.coef.den,
                    },
                )
            });
            if let Some(t) = abs_x.and_then(|ax| lt(ax, l.b)) {
                out.push(Cand::text(
                    "ignored_sign",
                    t,
                    l5!(
                        "Watch the signs: a minus belongs to the term after it. {se}.",
                        "Cuidado con los signos: el menos va con el término que le sigue. {ces}.",
                        "Kontuz zeinuekin: minus zeinua atzetik datorren gaiarena da. {seu}.",
                        "Compte amb els signes: el menys va amb el terme que el segueix. {cca}.",
                        "Coidado cos signos: o menos vai co termo que o segue. {cgl}.",
                    ),
                ));
            }
            for t in [lt(l.a, eval::neg(l.b)), lt(eval::neg(l.a), l.b)]
                .into_iter()
                .flatten()
            {
                out.push(Cand::text(
                    "wrong_sign",
                    t,
                    l5!(
                        "One sign is wrong. {se}.",
                        "Hay un signo equivocado. {ces}.",
                        "Zeinu bat oker dago. {seu}.",
                        "Hi ha un signe equivocat. {cca}.",
                        "Hai un signo equivocado. {cgl}.",
                    ),
                ));
            }
        }
        P::Equation { lhs, rhs } => equation(lhs, rhs, out),
        _ => {}
    }
}

fn brackets_l5(es: &str, eu: &str, ca: &str, gl: &str, en: &str) -> L10n {
    l5!(
        "The number in front of the brackets multiplies everything inside: {en}.",
        "El número delante del paréntesis multiplica todo lo de dentro: {es}.",
        "Parentesiaren aurreko zenbakiak barruko guztia biderkatzen du: {eu}.",
        "El nombre davant del parèntesi multiplica tot el que hi ha dins: {ca}.",
        "O número diante da paréntese multiplica todo o de dentro: {gl}.",
    )
}

fn equation(lhs: &str, rhs: &str, out: &mut Vec<Cand>) {
    let (Some(l), Some(r)) = (algebra::lin(lhs), algebra::lin(rhs)) else {
        return;
    };
    let zero = eval::int(0);
    if l.a != zero && r.a != zero {
        // x on both sides: a·x + b = c·x + d.
        let (Some(a2), Some(a_plus)) = (eval::sub(l.a, r.a), eval::add(l.a, r.a)) else {
            return;
        };
        let Some(rest) = worked(a2, l.b, r.b) else {
            return;
        };
        let first = format!(
            "{} = {}",
            super::algebra::lin_text(Lin { a: a2, b: l.b }).unwrap_or_default(),
            rs(r.b)
        );
        let ws = format!("{first}, {rest}");
        let Some(sol) = algebra::solve(lhs, rhs) else {
            return;
        };
        if let Some(v) = eval::sub(r.b, l.b).and_then(|d| eval::div(d, a_plus)) {
            out.push(Cand::num("moved_without_sign_change", v, moved_msg(&ws)));
        }
        if let Some(v) = eval::add(r.b, l.b).and_then(|d| eval::div(d, a2)) {
            out.push(Cand::num("moved_without_sign_change", v, moved_msg(&ws)));
        }
        if sol.num != 0 {
            out.push(Cand::num("wrong_sign", eval::neg(sol), wrong_sign_msg(&ws)));
        }
        return;
    }
    // x on one side: A·x + B = C.
    let (side, c) = if r.a == zero { (l, r.b) } else { (r, l.b) };
    let (a, b) = (side.a, side.b);
    if a == zero {
        return;
    }
    let Some(ws) = worked(a, b, c) else { return };
    let Some(rhs_v) = eval::sub(c, b) else { return };
    let Some(sol) = eval::div(rhs_v, a) else {
        return;
    };
    if b.num != 0 {
        if let Some(v) = eval::add(c, b).and_then(|s| eval::div(s, a)) {
            out.push(Cand::num("moved_without_sign_change", v, moved_msg(&ws)));
        }
    }
    if let Some(k) = whole(a).filter(|k| k.abs() >= 2) {
        let ks = par(k);
        out.push(Cand::num(
            "divided_one_side",
            rhs_v,
            l5!(
                "Divide both sides by {ks}, not only the x side: {ws}.",
                "Divide los dos lados entre {ks}, no solo el lado de la x: {ws}.",
                "Zatitu bi aldeak {ks} zenbakiaz, ez x-ren aldea bakarrik: {ws}.",
                "Divideix els dos costats entre {ks}, no només el costat de la x: {ws}.",
                "Divide os dous lados entre {ks}, non só o lado da x: {ws}.",
            ),
        ));
        if k > 0 {
            let ax_s = ax(a);
            let undo = l5!(
                "{ax_s} means {k} × x, so undo it by dividing: {ws}.",
                "{ax_s} significa {k} × x; para deshacerlo, divide: {ws}.",
                "{ax_s} idazteak {k} × x esan nahi du; desegiteko, zatitu: {ws}.",
                "{ax_s} vol dir {k} × x; per desfer-ho, divideix: {ws}.",
                "{ax_s} significa {k} × x; para desfacelo, divide: {ws}.",
            );
            if let Some(v) = eval::sub(rhs_v, a) {
                out.push(Cand::num("wrong_operation", v, undo.clone()));
            }
            if let Some(v) = eval::mul(rhs_v, a) {
                out.push(Cand::num("wrong_operation", v, undo));
            }
        }
        if rhs_v.num != 0 {
            if let Some(v) = eval::div(a, rhs_v) {
                let (r1, r2) = (rs(rhs_v), n(k));
                out.push(Cand::num(
                    "fraction_inverted",
                    v,
                    l5!(
                        "Divide {r1} by {r2}, not {r2} by {r1}: {ws}.",
                        "Divide {r1} entre {r2}, no {r2} entre {r1}: {ws}.",
                        "Zatitu {r1} {r2} zenbakiaz, ez {r2} {r1} zenbakiaz: {ws}.",
                        "Divideix {r1} entre {r2}, no {r2} entre {r1}: {ws}.",
                        "Divide {r1} entre {r2}, non {r2} entre {r1}: {ws}.",
                    ),
                ));
            }
        }
    } else if a.den > 1 && a.num == 1 {
        let k = a.den;
        if let Some(v) = eval::div(rhs_v, eval::int(k as i64)) {
            out.push(Cand::num(
                "wrong_operation",
                v,
                l5!(
                    "x/{k} means x ÷ {k}, so undo it by multiplying by {k}: {ws}.",
                    "x/{k} significa x ÷ {k}; para deshacerlo, multiplica por {k}: {ws}.",
                    "x/{k} idazteak x ÷ {k} esan nahi du; desegiteko, biderkatu {k} zenbakiaz: {ws}.",
                    "x/{k} vol dir x ÷ {k}; per desfer-ho, multiplica per {k}: {ws}.",
                    "x/{k} significa x ÷ {k}; para desfacelo, multiplica por {k}: {ws}.",
                ),
            ));
        }
    }
    if lhs.contains('(') {
        if let Some(wrong) = algebra::terms(lhs, true).and_then(|t| Lin::of(&t)) {
            if let Some(v) = eval::sub(c, wrong.b).and_then(|d| eval::div(d, wrong.a)) {
                let exp = format!("{lhs} = {}", algebra::lin_text(side).unwrap_or_default());
                out.push(Cand::num(
                    "ignored_brackets",
                    v,
                    brackets_msg(&format!("{exp}. {ws}")),
                ));
            }
        }
    }
    if sol.num != 0 {
        out.push(Cand::num("wrong_sign", eval::neg(sol), wrong_sign_msg(&ws)));
    }
}
