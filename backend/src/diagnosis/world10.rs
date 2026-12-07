//! Heuristics for world 10: trigonometric ratios, SOHCAHTOA sides and angles, special angles,
//! sine and cosine rules. Rounded answers are matched with the documented tolerance (0.1).

use super::adv::{
    general_solve, right_angle_from, right_side, round1, special_value, tol, Adv, Method, Role,
    Trig,
};
use super::problem::{decimal, q, Problem};
use super::{l5, Cand, Given};
use crate::l10n::L10n;

fn d1(v: f64) -> String {
    decimal(round1(v)).unwrap_or_default()
}

fn approx(code: &'static str, v: f64, msg: L10n) -> Option<Cand> {
    (v.is_finite() && v > 0.0).then(|| Cand::approx(code, round1(v), tol(), msg))
}

/// Like [`approx`] but the value may be negative: what a calculator in radians shows.
fn approx_signed(code: &'static str, v: f64, msg: L10n) -> Option<Cand> {
    (v.is_finite() && v != 0.0).then(|| Cand::approx(code, round1(v), tol(), msg))
}

fn radians_msg(right: &str) -> L10n {
    l5!(
        "Your calculator was in radians. Switch it to degrees (DEG): the answer is {right}.",
        "Tu calculadora estaba en radianes. Ponla en grados (DEG): la respuesta es {right}.",
        "Zure kalkulagailua radianetan zegoen. Jarri gradutan (DEG): erantzuna {right} da.",
        "La teva calculadora estava en radians. Posa-la en graus (DEG): la resposta és {right}.",
        "A túa calculadora estaba en radiáns. Pona en graos (DEG): a resposta é {right}.",
    )
}

fn swapped_msg(right: &str) -> L10n {
    l5!(
        "Sine and cosine are mixed up: sin = opposite ÷ hypotenuse, cos = adjacent ÷ hypotenuse. The answer is {right}.",
        "Has confundido seno y coseno: sin = opuesto ÷ hipotenusa, cos = contiguo ÷ hipotenusa. La respuesta es {right}.",
        "Sinua eta kosinua nahastu dituzu: sin = aurkakoa ÷ hipotenusa, cos = ondokoa ÷ hipotenusa. Erantzuna {right} da.",
        "Has confós sinus i cosinus: sin = oposat ÷ hipotenusa, cos = adjacent ÷ hipotenusa. La resposta és {right}.",
        "Confundiches seno e coseno: sin = oposto ÷ hipotenusa, cos = contiguo ÷ hipotenusa. A resposta é {right}.",
    )
}

fn wrong_ratio_msg(right: &str) -> L10n {
    l5!(
        "That is a different ratio. SOHCAHTOA: sin = opposite ÷ hypotenuse, cos = adjacent ÷ hypotenuse, tan = opposite ÷ adjacent. The answer is {right}.",
        "Esa es otra razón. sin = opuesto ÷ hipotenusa, cos = contiguo ÷ hipotenusa, tan = opuesto ÷ contiguo. La respuesta es {right}.",
        "Hori beste arrazoi bat da. sin = aurkakoa ÷ hipotenusa, cos = ondokoa ÷ hipotenusa, tan = aurkakoa ÷ ondokoa. Erantzuna {right} da.",
        "Aquesta és una altra raó. sin = oposat ÷ hipotenusa, cos = adjacent ÷ hipotenusa, tan = oposat ÷ adjacent. La resposta és {right}.",
        "Esa é outra razón. sin = oposto ÷ hipotenusa, cos = contiguo ÷ hipotenusa, tan = oposto ÷ contiguo. A resposta é {right}.",
    )
}

pub(super) fn candidates(p: &Problem, _given: &Given, out: &mut Vec<Cand>) {
    let Problem::Adv(a) = p else { return };
    match a {
        Adv::TrigRatio { f, opp, adj, hyp } => {
            let (o, d, h) = (*opp, *adj, *hyp);
            let (top, bot) = match f {
                Trig::Sin => (o, h),
                Trig::Cos => (d, h),
                Trig::Tan => (o, d),
            };
            let right = super::rs(q(top, bot));
            let name = f.name();
            let raw = format!("{top}/{bot}");
            let frac = if raw == right {
                raw
            } else {
                format!("{raw} = {right}")
            };
            out.push(Cand::num(
                "fraction_inverted",
                q(bot, top),
                l5!(
                    "The ratio is upside down: {name} θ = {frac}.",
                    "La razón está al revés: {name} θ = {frac}.",
                    "Arrazoia alderantziz dago: {name} θ = {frac}.",
                    "La raó està al revés: {name} θ = {frac}.",
                    "A razón está ao revés: {name} θ = {frac}.",
                ),
            ));
            match f {
                Trig::Sin => out.push(Cand::num("sin_cos_swapped", q(d, h), swapped_msg(&right))),
                Trig::Cos => out.push(Cand::num("sin_cos_swapped", q(o, h), swapped_msg(&right))),
                Trig::Tan => {}
            }
            for (x, y) in [(o, h), (d, h), (o, d), (d, o), (h, o), (h, d)] {
                out.push(Cand::num(
                    "wrong_trig_ratio",
                    q(x, y),
                    wrong_ratio_msg(&right),
                ));
            }
        }
        Adv::RightSide { deg, known, want } => {
            let dg = *deg as f64;
            let k = known.1 as f64;
            let v = right_side(dg, (known.0, k), *want);
            let right = d1(v);
            // sin and cos swapped: the same roles with the complementary angle.
            let sw = right_side(90.0 - dg, (known.0, k), *want);
            if known.0 == Role::Hyp || *want == Role::Hyp {
                out.extend(approx("sin_cos_swapped", sw, swapped_msg(&right)));
            }
            // × and ÷ swapped: k·r instead of k ÷ r, or the other way round.
            let ratio = v / k;
            out.extend(approx(
                "multiply_divide_swapped",
                k / ratio,
                l5!(
                    "Rearrange carefully: when x is on the bottom of the ratio, divide; when it is on top, multiply. The answer is {right}.",
                    "Despeja con cuidado: si x está en el denominador de la razón, divide; si está en el numerador, multiplica. La respuesta es {right}.",
                    "Askatu arretaz: x arrazoiaren izendatzailean badago, zatitu; zenbakitzailean badago, biderkatu. Erantzuna {right} da.",
                    "Aïlla amb compte: si x és al denominador de la raó, divideix; si és al numerador, multiplica. La resposta és {right}.",
                    "Despexa con coidado: se x está no denominador da razón, divide; se está no numerador, multiplica. A resposta é {right}.",
                ),
            ));
            // Radians: the same formula with the angle read in radians.
            // In radians the result is often negative: typed as shown, or without the sign
            // (a length).
            let rad = right_side(dg.to_degrees(), (known.0, k), *want);
            out.extend(approx_signed(
                "degrees_radians_confused",
                rad,
                radians_msg(&right),
            ));
            if rad < 0.0 {
                out.extend(approx(
                    "degrees_radians_confused",
                    -rad,
                    radians_msg(&right),
                ));
            }
        }
        Adv::RightAngle { a, b } => {
            let Some(v) = right_angle_from((a.0, a.1 as f64), (b.0, b.1 as f64)) else {
                return;
            };
            let right = format!("{}°", d1(v));
            out.extend(approx("sin_cos_swapped", 90.0 - v, swapped_msg(&right)));
            out.extend(approx(
                "degrees_radians_confused",
                v.to_radians(),
                radians_msg(&right),
            ));
            let r = a.1 as f64 / b.1 as f64;
            for w in [r.atan(), r.asin(), r.acos()] {
                out.extend(approx(
                    "wrong_trig_ratio",
                    w.to_degrees(),
                    wrong_ratio_msg(&right),
                ));
            }
        }
        Adv::Special { f, deg } => {
            let Some(right) = special_value(*f, *deg) else {
                return;
            };
            let name = f.name();
            let line = format!("{name} {deg}° = {right}");
            match f {
                Trig::Tan => {
                    let wd = 90 - deg;
                    if let Some(w) = special_value(Trig::Tan, wd) {
                        out.push(Cand::text(
                            "fraction_inverted",
                            w,
                            l5!(
                                "{w} is tan {wd}°, the value upside down. {line} (tan = sin ÷ cos).",
                                "{w} es tan {wd}°, el valor al revés. {line} (tan = sin ÷ cos).",
                                "{w} tan {wd}° da, balioa alderantziz. {line} (tan = sin ÷ cos).",
                                "{w} és tan {wd}°, el valor al revés. {line} (tan = sin ÷ cos).",
                                "{w} é tan {wd}°, o valor ao revés. {line} (tan = sin ÷ cos).",
                            ),
                        ));
                    }
                }
                _ => {
                    let other = if *f == Trig::Sin {
                        Trig::Cos
                    } else {
                        Trig::Sin
                    };
                    if let Some(w) = special_value(other, *deg) {
                        let on = other.name();
                        out.push(Cand::text(
                            "sin_cos_swapped",
                            w,
                            l5!(
                                "{w} is {on} {deg}°. {line}.",
                                "{w} es {on} {deg}°. {line}.",
                                "{w} {on} {deg}° da. {line}.",
                                "{w} és {on} {deg}°. {line}.",
                                "{w} é {on} {deg}°. {line}.",
                            ),
                        ));
                    }
                }
            }
        }
        Adv::SpecialInverse { f, value } => {
            let Some(super::problem::Ans::Num(d)) = a.answer() else {
                return;
            };
            let deg = d.num as i64;
            let name = f.name();
            let w = 90 - deg;
            if *f != Trig::Tan {
                out.push(Cand::int(
                    "sin_cos_swapped",
                    w,
                    l5!(
                        "{value} is the value at {w}° of the other function. {name} {deg}° = {value}, so x = {deg}.",
                        "{value} es el valor en {w}° de la otra función. {name} {deg}° = {value}, así que x = {deg}.",
                        "{value} beste funtzioaren balioa da {w}°-tan. {name} {deg}° = {value}; beraz, x = {deg}.",
                        "{value} és el valor a {w}° de l’altra funció. {name} {deg}° = {value}, així que x = {deg}.",
                        "{value} é o valor en {w}° da outra función. {name} {deg}° = {value}, así que x = {deg}.",
                    ),
                ));
            }
        }
        Adv::General {
            sides,
            angles,
            unknown,
        } => {
            let Some((v, how)) = general_solve(sides, angles, *unknown) else {
                return;
            };
            let right = if unknown.0 {
                d1(v)
            } else {
                format!("{}°", d1(v))
            };
            let (u, j, k) = (unknown.1, (unknown.1 + 1) % 3, (unknown.1 + 2) % 3);
            match how {
                Method::CosSide => {
                    let (Some(b), Some(c), Some(au)) = (sides[j], sides[k], angles[u]) else {
                        return;
                    };
                    let (b, c) = (b as f64, c as f64);
                    let cs = (au as f64).to_radians().cos();
                    let sq = b * b + c * c - 2.0 * b * c * cs;
                    out.extend(approx(
                        "cosine_rule_sign",
                        (b * b + c * c + 2.0 * b * c * cs).sqrt(),
                        l5!(
                            "The cosine rule has a minus: x^2 = b^2 + c^2 − 2bc·cos A. The answer is {right}.",
                            "El teorema del coseno lleva un menos: x^2 = b^2 + c^2 − 2bc·cos A. La respuesta es {right}.",
                            "Kosinuaren teoremak minus bat du: x^2 = b^2 + c^2 − 2bc·cos A. Erantzuna {right} da.",
                            "El teorema del cosinus porta un menys: x^2 = b^2 + c^2 − 2bc·cos A. La resposta és {right}.",
                            "O teorema do coseno leva un menos: x^2 = b^2 + c^2 − 2bc·cos A. A resposta é {right}.",
                        ),
                    ));
                    let sqs = d1(sq);
                    out.extend(approx(
                        "forgot_square_root",
                        sq,
                        l5!(
                            "{sqs} is x^2. Take the square root: x = √{sqs} ≈ {right}.",
                            "{sqs} es x^2. Haz la raíz cuadrada: x = √{sqs} ≈ {right}.",
                            "{sqs} x^2 da. Atera erro karratua: x = √{sqs} ≈ {right}.",
                            "{sqs} és x^2. Fes l’arrel quadrada: x = √{sqs} ≈ {right}.",
                            "{sqs} é x^2. Fai a raíz cadrada: x = √{sqs} ≈ {right}.",
                        ),
                    ));
                    let rad = b * b + c * c - 2.0 * b * c * (au as f64).cos();
                    if rad > 0.0 {
                        out.extend(approx(
                            "degrees_radians_confused",
                            rad.sqrt(),
                            radians_msg(&right),
                        ));
                    }
                }
                Method::SinSide => {
                    let Some(o) = [j, k]
                        .into_iter()
                        .find(|o| sides[*o].is_some() && angles[*o].is_some())
                    else {
                        return;
                    };
                    let so = sides[o].unwrap_or(0) as f64;
                    let ao = angles[o].unwrap_or(0) as f64;
                    let au = match angles[u] {
                        Some(x) => x as f64,
                        None => 180.0 - angles.iter().flatten().sum::<i64>() as f64,
                    };
                    let sind = |d: f64| d.to_radians().sin();
                    out.extend(approx(
                        "sine_rule_inverted",
                        so * sind(ao) / sind(au),
                        l5!(
                            "Keep each side with the sine of its opposite angle: x ÷ sin X = a ÷ sin A, so x = a × sin X ÷ sin A. The answer is {right}.",
                            "Cada lado va con el seno de su ángulo opuesto: x ÷ sin X = a ÷ sin A, así que x = a × sin X ÷ sin A. La respuesta es {right}.",
                            "Alde bakoitza bere aurkako angeluaren sinuarekin doa: x ÷ sin X = a ÷ sin A; beraz, x = a × sin X ÷ sin A. Erantzuna {right} da.",
                            "Cada costat va amb el sinus del seu angle oposat: x ÷ sin X = a ÷ sin A, així que x = a × sin X ÷ sin A. La resposta és {right}.",
                            "Cada lado vai co seno do seu ángulo oposto: x ÷ sin X = a ÷ sin A, así que x = a × sin X ÷ sin A. A resposta é {right}.",
                        ),
                    ));
                    out.extend(approx(
                        "degrees_radians_confused",
                        so * au.sin() / ao.sin(),
                        radians_msg(&right),
                    ));
                }
                Method::CosAngle | Method::SinAngle => {
                    out.extend(approx(
                        "degrees_radians_confused",
                        v.to_radians(),
                        radians_msg(&right),
                    ));
                }
            }
        }
        _ => {}
    }
}
