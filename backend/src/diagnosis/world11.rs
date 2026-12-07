//! Heuristics for world 11: limits, the power rule, tangents, stationary points and definite
//! integrals.

use super::adv::{Adv, DerivAsk};
use super::poly::Poly;
use super::problem::Problem;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::Ratio;

/// Σ k·c_k·a^k: the power rule without lowering the exponent.
fn not_reduced(f: &Poly, a: Ratio) -> Option<Ratio> {
    let mut v = eval::int(0);
    for (k, c) in f.0.iter().enumerate().skip(1) {
        let mut p = eval::int(1);
        for _ in 0..k {
            p = eval::mul(p, a)?;
        }
        v = eval::add(v, eval::mul(eval::mul(*c, eval::int(k as i64))?, p)?)?;
    }
    Some(v)
}

/// Σ c_k·a^(k−1): the power rule without the factor k.
fn no_factor(f: &Poly, a: Ratio) -> Option<Ratio> {
    let mut v = eval::int(0);
    for (k, c) in f.0.iter().enumerate().skip(1) {
        let mut p = eval::int(1);
        for _ in 0..k - 1 {
            p = eval::mul(p, a)?;
        }
        v = eval::add(v, eval::mul(*c, p)?)?;
    }
    Some(v)
}

fn power_msg(right: &str) -> crate::l10n::L10n {
    l5!(
        "Power rule: x^n becomes n·x^(n − 1): multiply by the old exponent and lower it by 1. The answer is {right}.",
        "Regla de la potencia: x^n pasa a n·x^(n − 1): multiplica por el exponente y bájalo en 1. La respuesta es {right}.",
        "Berreturaren erregela: x^n n·x^(n − 1) bihurtzen da: biderkatu berretzaileaz eta jaitsi 1. Erantzuna {right} da.",
        "Regla de la potència: x^n passa a n·x^(n − 1): multiplica per l’exponent i abaixa’l 1. La resposta és {right}.",
        "Regra da potencia: x^n pasa a n·x^(n − 1): multiplica polo expoñente e báixao en 1. A resposta é {right}.",
    )
}

pub(super) fn candidates(p: &Problem, _given: &Given, out: &mut Vec<Cand>) {
    let Problem::Adv(adv) = p else { return };
    let Some(ans) = adv.answer().and_then(|a| a.value()) else {
        return;
    };
    let right = rs(ans);
    match adv {
        Adv::Limit { a, num: _, den } => {
            let at = n(*a);
            if den.at_int(*a).is_some_and(|v| v.num == 0) {
                out.push(Cand::int(
                    "zero_over_zero",
                    0,
                    l5!(
                        "x = {at} gives 0/0, which is not 0: it means “factorise and cancel first”. After cancelling, the limit is {right}.",
                        "x = {at} da 0/0, que no es 0: significa «factoriza y simplifica primero». Tras simplificar, el límite es {right}.",
                        "x = {at} ordeztuz 0/0 ateratzen da, eta hori ez da 0: «lehenik faktorizatu eta sinplifikatu» esan nahi du. Sinplifikatu ondoren, limitea {right} da.",
                        "x = {at} dona 0/0, que no és 0: vol dir «factoritza i simplifica primer». Després de simplificar, el límit és {right}.",
                        "x = {at} dá 0/0, que non é 0: significa «factoriza e simplifica primeiro». Despois de simplificar, o límite é {right}.",
                    ),
                ));
            }
        }
        Adv::Deriv { f, ask } => match ask {
            DerivAsk::Coef(e) => {
                let c = f.coef(*e as usize + 1);
                out.push(Cand::num("forgot_power_factor", c, power_msg(&right)));
            }
            DerivAsk::Exp(_) => {
                out.push(Cand::int(
                    "exponent_not_reduced",
                    f.degree() as i64,
                    power_msg(&right),
                ));
            }
            DerivAsk::At(a) => {
                let x = eval::int(*a);
                if let Some(v) = not_reduced(f, x) {
                    out.push(Cand::num("exponent_not_reduced", v, power_msg(&right)));
                }
                if let Some(v) = no_factor(f, x) {
                    out.push(Cand::num("forgot_power_factor", v, power_msg(&right)));
                }
                let c0 = f.coef(0);
                if c0.num != 0 {
                    if let Some(v) = eval::add(ans, c0) {
                        let cs = rs(c0);
                        out.push(Cand::num(
                            "constant_not_dropped",
                            v,
                            l5!(
                                "The constant {cs} does not change, so its derivative is 0. f′ = {right}.",
                                "La constante {cs} no cambia, así que su derivada es 0. f′ = {right}.",
                                "{cs} konstantea ez da aldatzen; beraz, haren deribatua 0 da. f′ = {right}.",
                                "La constant {cs} no canvia, així que la seva derivada és 0. f′ = {right}.",
                                "A constante {cs} non cambia, así que a súa derivada é 0. f′ = {right}.",
                            ),
                        ));
                    }
                }
                if let Some(v) = f.at(x) {
                    let at = n(*a);
                    let fv = rs(v);
                    out.push(Cand::num(
                        "function_not_derivative",
                        v,
                        l5!(
                            "{fv} is f({at}), the value of the function. Differentiate first: f′({at}) = {right}.",
                            "{fv} es f({at}), el valor de la función. Deriva primero: f′({at}) = {right}.",
                            "{fv} f({at}) da, funtzioaren balioa. Lehenik deribatu: f′({at}) = {right}.",
                            "{fv} és f({at}), el valor de la funció. Deriva primer: f′({at}) = {right}.",
                            "{fv} é f({at}), o valor da función. Deriva primeiro: f′({at}) = {right}.",
                        ),
                    ));
                }
            }
        },
        Adv::Tangent { f, a, ask_b } => {
            let x = eval::int(*a);
            let at = n(*a);
            let (Some(fa), Some(m)) = (f.at(x), f.deriv().at(x)) else {
                return;
            };
            let (fv, ms) = (rs(fa), rs(m));
            if *ask_b {
                if let Some(w) = eval::mul(m, x).and_then(|mx| eval::add(fa, mx)) {
                    out.push(Cand::num(
                        "intercept_sign_error",
                        w,
                        l5!(
                            "From y = mx + b: b = y − mx = {fv} − ({ms}) × ({at}) = {right} (subtract, do not add).",
                            "De y = mx + b: b = y − mx = {fv} − ({ms}) × ({at}) = {right} (resta, no sumes).",
                            "y = mx + b ekuaziotik: b = y − mx = {fv} − ({ms}) × ({at}) = {right} (kendu, ez batu).",
                            "De y = mx + b: b = y − mx = {fv} − ({ms}) × ({at}) = {right} (resta, no sumis).",
                            "De y = mx + b: b = y − mx = {fv} − ({ms}) × ({at}) = {right} (resta, non sumes).",
                        ),
                    ));
                }
                out.push(Cand::num(
                    "slope_intercept_confused",
                    m,
                    l5!(
                        "{ms} is the slope m = f′({at}). The question asks for b: b = {right}.",
                        "{ms} es la pendiente m = f′({at}). Se pide b: b = {right}.",
                        "{ms} malda da, m = f′({at}). b eskatzen da: b = {right}.",
                        "{ms} és el pendent m = f′({at}). Es demana b: b = {right}.",
                        "{ms} é a pendente m = f′({at}). Pídese b: b = {right}.",
                    ),
                ));
            } else {
                out.push(Cand::num(
                    "function_not_derivative",
                    fa,
                    l5!(
                        "{fv} is f({at}), the height of the point. The slope of the tangent is f′({at}) = {right}.",
                        "{fv} es f({at}), la altura del punto. La pendiente de la tangente es f′({at}) = {right}.",
                        "{fv} f({at}) da, puntuaren altuera. Zuzen ukitzailearen malda f′({at}) = {right} da.",
                        "{fv} és f({at}), l’altura del punt. El pendent de la tangent és f′({at}) = {right}.",
                        "{fv} é f({at}), a altura do punto. A pendente da tanxente é f′({at}) = {right}.",
                    ),
                ));
                if let Some(v) = not_reduced(f, x) {
                    out.push(Cand::num("exponent_not_reduced", v, power_msg(&right)));
                }
            }
        }
        Adv::Stationary { f, max } => {
            let Some((mx, mn)) = Adv::stationary(f) else {
                return;
            };
            let other = if *max { mn } else { mx };
            if let Some(o) = other {
                let os = rs(o);
                let msg = if *max {
                    l5!(
                        "At x = {os} the curve has its minimum (f″ > 0). The maximum is at x = {right}.",
                        "En x = {os} la curva tiene su mínimo (f″ > 0). El máximo está en x = {right}.",
                        "x = {os} puntuan kurbak minimoa du (f″ > 0). Maximoa x = {right} puntuan dago.",
                        "A x = {os} la corba té el mínim (f″ > 0). El màxim és a x = {right}.",
                        "En x = {os} a curva ten o seu mínimo (f″ > 0). O máximo está en x = {right}.",
                    )
                } else {
                    l5!(
                        "At x = {os} the curve has its maximum (f″ < 0). The minimum is at x = {right}.",
                        "En x = {os} la curva tiene su máximo (f″ < 0). El mínimo está en x = {right}.",
                        "x = {os} puntuan kurbak maximoa du (f″ < 0). Minimoa x = {right} puntuan dago.",
                        "A x = {os} la corba té el màxim (f″ < 0). El mínim és a x = {right}.",
                        "En x = {os} a curva ten o seu máximo (f″ < 0). O mínimo está en x = {right}.",
                    )
                };
                out.push(Cand::num("max_min_swapped", o, msg));
            }
            if f.degree() == 2 {
                // −b/a instead of −b/(2a).
                if let Some(v) = eval::div(eval::neg(f.coef(1)), f.coef(2)) {
                    out.push(Cand::num("forgot_power_factor", v, power_msg(&right)));
                }
            }
            if ans.num != 0 {
                out.push(Cand::num(
                    "wrong_sign",
                    eval::neg(ans),
                    l5!(
                        "Right size, wrong sign. Solve f′(x) = 0 carefully: x = {right}.",
                        "El valor es correcto, pero el signo no. Resuelve f′(x) = 0 con cuidado: x = {right}.",
                        "Balioa zuzena da, baina zeinua ez. Ebatzi f′(x) = 0 arretaz: x = {right}.",
                        "El valor és correcte, però el signe no. Resol f′(x) = 0 amb compte: x = {right}.",
                        "O valor é correcto, pero o signo non. Resolve f′(x) = 0 con coidado: x = {right}.",
                    ),
                ));
            }
        }
        Adv::Integral { f, a, b } => {
            let Some(g) = f.antideriv() else { return };
            let (Some(gb), Some(ga)) = (g.at_int(*b), g.at_int(*a)) else {
                return;
            };
            let (an, bn, gbs, gas) = (n(*a), n(*b), rs(gb), rs(ga));
            if ga.num != 0 {
                out.push(Cand::num(
                    "forgot_lower_limit",
                    gb,
                    l5!(
                        "{gbs} is only F({bn}). Subtract F at the lower limit too: F({bn}) − F({an}) = {gbs} − ({gas}) = {right}.",
                        "{gbs} es solo F({bn}). Resta también F en el límite inferior: F({bn}) − F({an}) = {gbs} − ({gas}) = {right}.",
                        "{gbs} F({bn}) baino ez da. Kendu F beheko mugan ere: F({bn}) − F({an}) = {gbs} − ({gas}) = {right}.",
                        "{gbs} és només F({bn}). Resta també F al límit inferior: F({bn}) − F({an}) = {gbs} − ({gas}) = {right}.",
                        "{gbs} é só F({bn}). Resta tamén F no límite inferior: F({bn}) − F({an}) = {gbs} − ({gas}) = {right}.",
                    ),
                ));
            }
            if ans.num != 0 {
                out.push(Cand::num(
                    "limits_swapped",
                    eval::neg(ans),
                    l5!(
                        "Upper limit minus lower limit: F({bn}) − F({an}), not the other way round. The answer is {right}.",
                        "Límite superior menos límite inferior: F({bn}) − F({an}), no al revés. La respuesta es {right}.",
                        "Goiko muga ken beheko muga: F({bn}) − F({an}), ez alderantziz. Erantzuna {right} da.",
                        "Límit superior menys límit inferior: F({bn}) − F({an}), no al revés. La resposta és {right}.",
                        "Límite superior menos límite inferior: F({bn}) − F({an}), non ao revés. A resposta é {right}.",
                    ),
                ));
            }
            let mut nd = vec![eval::int(0)];
            nd.extend(f.0.iter().copied());
            let nd = Poly(nd);
            if let (Some(x), Some(y)) = (nd.at_int(*b), nd.at_int(*a)) {
                if let Some(v) = eval::sub(x, y) {
                    out.push(Cand::num(
                        "antiderivative_not_divided",
                        v,
                        l5!(
                            "When the power goes up by 1, divide by the new power: x^n → x^(n + 1) ÷ (n + 1). The answer is {right}.",
                            "Al subir la potencia en 1, divide entre la nueva potencia: x^n → x^(n + 1) ÷ (n + 1). La respuesta es {right}.",
                            "Berretzailea 1 igotzean, zatitu berretzaile berriaz: x^n → x^(n + 1) ÷ (n + 1). Erantzuna {right} da.",
                            "En pujar la potència 1, divideix per la nova potència: x^n → x^(n + 1) ÷ (n + 1). La resposta és {right}.",
                            "Ao subir a potencia en 1, divide entre a nova potencia: x^n → x^(n + 1) ÷ (n + 1). A resposta é {right}.",
                        ),
                    ));
                }
            }
            let d = f.deriv();
            if let (Some(x), Some(y)) = (d.at_int(*b), d.at_int(*a)) {
                if let Some(v) = eval::sub(x, y) {
                    out.push(Cand::num(
                        "differentiated_instead",
                        v,
                        l5!(
                            "That uses the derivative. Integrating goes the other way: x^n → x^(n + 1) ÷ (n + 1). The answer is {right}.",
                            "Eso usa la derivada. Integrar es lo contrario: x^n → x^(n + 1) ÷ (n + 1). La respuesta es {right}.",
                            "Horrek deribatua erabiltzen du. Integratzea alderantzizkoa da: x^n → x^(n + 1) ÷ (n + 1). Erantzuna {right} da.",
                            "Això fa servir la derivada. Integrar és el contrari: x^n → x^(n + 1) ÷ (n + 1). La resposta és {right}.",
                            "Iso usa a derivada. Integrar é o contrario: x^n → x^(n + 1) ÷ (n + 1). A resposta é {right}.",
                        ),
                    ));
                }
            }
        }
        _ => {}
    }
}
