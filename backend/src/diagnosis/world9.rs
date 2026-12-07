//! Heuristics for world 9: expanding/factorising, quadratic equations, linear functions,
//! function values and simultaneous equations.

use super::adv::{rational_roots, set_text, Adv, Which};
use super::poly::{self, Poly};
use super::problem::Problem;
use super::{eval, l5, n, rs, Cand, Given};
use crate::answer::Ratio;

/// `(x + 3)(x − 5)` → (3, −5): two monic brackets.
fn monic_pair(s: &str) -> Option<(i64, i64)> {
    let inner = s.strip_prefix('(')?.strip_suffix(')')?;
    let (l, r) = inner.split_once(")(")?;
    let c = |t: &str| -> Option<i64> {
        let p = poly::parse(t)?;
        (p.degree() == 1 && p.coef(1) == eval::int(1) && p.coef(0).den == 1)
            .then_some(p.coef(0).num as i64)
    };
    Some((c(l)?, c(r)?))
}

/// `(x + 4)^2` → 4.
fn square(s: &str) -> Option<i64> {
    let p = poly::parse(s.strip_suffix("^2")?)?;
    (p.degree() == 1 && p.coef(1) == eval::int(1) && p.coef(0).den == 1)
        .then_some(p.coef(0).num as i64)
}

fn full_text(s: &str) -> Option<String> {
    poly::text(&poly::parse(s)?)
}

pub(super) fn candidates(p: &Problem, given: &Given, out: &mut Vec<Cand>) {
    let Problem::Adv(a) = p else { return };
    match a {
        Adv::Identity { lhs, rhs } => {
            let Some(k) = Adv::identity_value(lhs, rhs) else {
                return;
            };
            let ks = rs(k);
            // The expanded side, for the messages.
            let (prod, full) = if rhs.contains('?') {
                (lhs.as_str(), full_text(lhs))
            } else {
                (rhs.as_str(), None)
            };
            let full = full.map(|f| format!("{prod} = {f}"));
            if let Some((a, b)) = monic_pair(prod).filter(|_| rhs.contains('?')) {
                let (sum, pr) = (a + b, a * b);
                let f = full.clone().unwrap_or_default();
                let (prs, an, bp, sms) = (n(pr), n(a), super::par(b), n(sum));
                if rhs.contains("?x") {
                    out.push(Cand::int(
                        "sum_product_confused",
                        pr,
                        l5!(
                            "{prs} is the product of the numbers, which gives the number term. The x-term comes from adding them: {an} + {bp} = {sms}. {f}.",
                            "{prs} es el producto de los números, que da el término independiente. El término en x sale de sumarlos: {an} + {bp} = {sms}. {f}.",
                            "{prs} zenbakien biderkadura da, eta gai askea ematen du. x-ren gaia batuz lortzen da: {an} + {bp} = {sms}. {f}.",
                            "{prs} és el producte dels nombres, que dona el terme independent. El terme en x surt de sumar-los: {an} + {bp} = {sms}. {f}.",
                            "{prs} é o produto dos números, que dá o termo independente. O termo en x sae de sumalos: {an} + {bp} = {sms}. {f}.",
                        ),
                    ));
                } else {
                    out.push(Cand::int(
                        "sum_product_confused",
                        sum,
                        l5!(
                            "{sms} is the sum of the numbers, which gives the x-term. The number term is their product: {an} × {bp} = {prs}. {f}.",
                            "{sms} es la suma de los números, que da el término en x. El término independiente es su producto: {an} × {bp} = {prs}. {f}.",
                            "{sms} zenbakien batura da, eta x-ren gaia ematen du. Gai askea haien biderkadura da: {an} × {bp} = {prs}. {f}.",
                            "{sms} és la suma dels nombres, que dona el terme en x. El terme independent és el seu producte: {an} × {bp} = {prs}. {f}.",
                            "{sms} é a suma dos números, que dá o termo en x. O termo independente é o seu produto: {an} × {bp} = {prs}. {f}.",
                        ),
                    ));
                }
            }
            if let Some(a) = square(prod).filter(|_| rhs.contains("?x")) {
                let f = full.clone().unwrap_or_default();
                let br = &prod[..prod.len() - 2];
                let (an, ap, two) = (n(a), super::par(a), n(2 * a));
                out.push(Cand::int(
                    "forgot_middle_term",
                    0,
                    l5!(
                        "{prod} means {br}{br} (two brackets), so there is a middle term: {an} + {ap} = {two}. {f}.",
                        "{prod} significa {br}{br} (dos paréntesis), así que hay un término central: {an} + {ap} = {two}. {f}.",
                        "{prod} {br}{br} da (bi parentesi); beraz, erdiko gai bat dago: {an} + {ap} = {two}. {f}.",
                        "{prod} vol dir {br}{br} (dos parèntesis), així que hi ha un terme central: {an} + {ap} = {two}. {f}.",
                        "{prod} significa {br}{br} (dúas parénteses), así que hai un termo central: {an} + {ap} = {two}. {f}.",
                    ),
                ));
            }
            if k.num != 0 {
                let f = match &full {
                    Some(f) => f.clone(),
                    None => format!("{lhs} = {}", rhs.replace('?', &par_r(k))),
                };
                out.push(Cand::num(
                    "wrong_sign",
                    eval::neg(k),
                    l5!(
                        "Right size, wrong sign: the number is {ks}. Check the signs when you multiply: {f}.",
                        "El valor es correcto, pero el signo no: el número es {ks}. Revisa los signos al multiplicar: {f}.",
                        "Balioa zuzena da, baina zeinua ez: zenbakia {ks} da. Begiratu zeinuak biderkatzean: {f}.",
                        "El valor és correcte, però el signe no: el nombre és {ks}. Revisa els signes en multiplicar: {f}.",
                        "O valor é correcto, pero o signo non: o número é {ks}. Revisa os signos ao multiplicar: {f}.",
                    ),
                ));
            }
        }
        Adv::FactorChoice(f) => {
            let Some(g) = poly::parse(&given.raw) else {
                return;
            };
            let (ft, gt) = (
                poly::text(f).unwrap_or_default(),
                poly::text(&g).unwrap_or_default(),
            );
            if g.degree() != 2 || g == *f {
                return;
            }
            let (gr, pq, ps) = (
                given.raw.clone(),
                n(f.coef(0).num as i64),
                n(f.coef(1).num as i64),
            );
            let msg = l5!(
                "{gr} multiplies out to {gt}, not {ft}. Look for two numbers whose product is {pq} and whose sum is {ps}.",
                "{gr} da {gt} al multiplicar, no {ft}. Busca dos números cuyo producto sea {pq} y cuya suma sea {ps}.",
                "{gr} biderkatuta {gt} da, ez {ft}. Bilatu biderkadura {pq} eta batura {ps} duten bi zenbaki.",
                "{gr} dona {gt} en multiplicar, no {ft}. Busca dos nombres el producte dels quals sigui {pq} i la suma {ps}.",
                "{gr} dá {gt} ao multiplicar, non {ft}. Busca dous números cuxo produto sexa {pq} e cuxa suma sexa {ps}.",
            );
            let code = if g.coef(0) == f.coef(0) && g.coef(1) == eval::neg(f.coef(1)) {
                "wrong_sign"
            } else if g.coef(0) == f.coef(0) {
                "sum_product_confused"
            } else {
                return;
            };
            out.push(Cand::text(code, given.raw.clone(), msg));
        }
        Adv::Quadratic { poly: f, which } => {
            let Some(r) = rational_roots(f) else { return };
            let sol = format!("x = {} / x = {}", rs(r[0]), rs(r[1]));
            let symmetric = f.coef(1).num == 0;
            let (r0, r1) = (rs(r[0]), rs(r[1]));
            match which {
                Which::Both => {
                    let flipped = vec![eval::neg(r[1]), eval::neg(r[0])];
                    out.push(Cand::text(
                        "root_sign_flipped",
                        set_text(&flipped),
                        flipped_msg(&sol),
                    ));
                }
                Which::Larger | Which::Smaller => {
                    let larger = *which == Which::Larger;
                    if symmetric && !larger {
                        out.push(Cand::num(
                            "forgot_negative_root",
                            r[1],
                            l5!(
                                "x^2 has two square roots: {r1} and {r0}. The smaller solution is {r0}.",
                                "x^2 tiene dos raíces cuadradas: {r1} y {r0}. La solución menor es {r0}.",
                                "x^2-k bi erro karratu ditu: {r1} eta {r0}. Soluzio txikiena {r0} da.",
                                "x^2 té dues arrels quadrades: {r1} i {r0}. La solució més petita és {r0}.",
                                "x^2 ten dúas raíces cadradas: {r1} e {r0}. A solución menor é {r0}.",
                            ),
                        ));
                    }
                    let (asked, other) = if larger {
                        (r1.clone(), r0.clone())
                    } else {
                        (r0.clone(), r1.clone())
                    };
                    let msg = if larger {
                        l5!(
                            "{other} is the smaller solution ({sol}). The larger one is {asked}.",
                            "{other} es la solución menor ({sol}). La mayor es {asked}.",
                            "{other} soluzio txikiena da ({sol}). Handiena {asked} da.",
                            "{other} és la solució més petita ({sol}). La més gran és {asked}.",
                            "{other} é a solución menor ({sol}). A maior é {asked}.",
                        )
                    } else {
                        l5!(
                            "{other} is the larger solution ({sol}). The smaller one is {asked}.",
                            "{other} es la solución mayor ({sol}). La menor es {asked}.",
                            "{other} soluzio handiena da ({sol}). Txikiena {asked} da.",
                            "{other} és la solució més gran ({sol}). La més petita és {asked}.",
                            "{other} é a solución maior ({sol}). A menor é {asked}.",
                        )
                    };
                    let ov = if larger { r[0] } else { r[1] };
                    out.push(Cand::num("biggest_smallest_swapped", ov, msg));
                    if !symmetric {
                        for v in [r[0], r[1]] {
                            out.push(Cand::num(
                                "root_sign_flipped",
                                eval::neg(v),
                                flipped_msg(&sol),
                            ));
                        }
                    }
                }
            }
        }
        Adv::Line { p1, p2, ask_b } => {
            let Some((m, b)) = Adv::line(*p1, *p2) else {
                return;
            };
            let (dy, dx) = (p2.1 - p1.1, p2.0 - p1.0);
            let (ms, bs) = (rs(m), rs(b));
            let slope = format!("m = {} ÷ {} = {ms}", n(dy), super::par(dx));
            if *ask_b {
                out.push(Cand::num(
                    "slope_intercept_confused",
                    m,
                    l5!(
                        "{ms} is the slope m. The intercept b is where the line crosses the y axis: b = {bs}.",
                        "{ms} es la pendiente m. La ordenada en el origen b es donde la recta corta el eje y: b = {bs}.",
                        "{ms} malda da, m. Jatorriko ordenatua, b, zuzenak y ardatza ebakitzen duen tokia da: b = {bs}.",
                        "{ms} és el pendent m. L’ordenada a l’origen b és on la recta talla l’eix y: b = {bs}.",
                        "{ms} é a pendente m. A ordenada na orixe b é onde a recta corta o eixe y: b = {bs}.",
                    ),
                ));
                for (x, y) in [*p1, *p2] {
                    if let Some(w) =
                        eval::mul(m, eval::int(x)).and_then(|mx| eval::add(eval::int(y), mx))
                    {
                        let line = format!(
                            "b = {} \u{2212} {} × {} = {bs}",
                            n(y),
                            par_r(m),
                            super::par(x)
                        );
                        out.push(Cand::num(
                            "intercept_sign_error",
                            w,
                            l5!(
                                "From y = mx + b you get b = y − mx (subtract, do not add): {line}.",
                                "De y = mx + b sale b = y − mx (resta, no sumes): {line}.",
                                "y = mx + b ekuaziotik b = y − mx ateratzen da (kendu, ez batu): {line}.",
                                "De y = mx + b surt b = y − mx (resta, no sumis): {line}.",
                                "De y = mx + b sae b = y − mx (resta, non sumes): {line}.",
                            ),
                        ));
                    }
                }
            } else {
                if dy != 0 {
                    out.push(Cand::num(
                        "rise_run_swapped",
                        super::problem::q(dx, dy),
                        l5!(
                            "The slope is the change in y divided by the change in x (rise over run), not the other way round: {slope}.",
                            "La pendiente es el cambio en y dividido entre el cambio en x, no al revés: {slope}.",
                            "Malda y-ren aldaketa zati x-ren aldaketa da, ez alderantziz: {slope}.",
                            "El pendent és el canvi en y dividit pel canvi en x, no al revés: {slope}.",
                            "A pendente é o cambio en y dividido entre o cambio en x, non ao revés: {slope}.",
                        ),
                    ));
                }
                out.push(Cand::num(
                    "slope_intercept_confused",
                    b,
                    l5!(
                        "{bs} is the intercept b. The slope m is how much y changes when x goes up by 1: {slope}.",
                        "{bs} es la ordenada en el origen b. La pendiente m es cuánto cambia y cuando x aumenta 1: {slope}.",
                        "{bs} jatorriko ordenatua da, b. Malda, m, x 1 handitzean y zenbat aldatzen den da: {slope}.",
                        "{bs} és l’ordenada a l’origen b. El pendent m és quant canvia y quan x augmenta 1: {slope}.",
                        "{bs} é a ordenada na orixe b. A pendente m é canto cambia y cando x aumenta 1: {slope}.",
                    ),
                ));
                if m.num != 0 {
                    out.push(Cand::num(
                        "wrong_sign",
                        eval::neg(m),
                        l5!(
                            "Right size, wrong sign. Subtract in the same order on top and below: {slope}.",
                            "El valor es correcto, pero el signo no. Resta en el mismo orden arriba y abajo: {slope}.",
                            "Balioa zuzena da, baina zeinua ez. Kendu ordena berean goian eta behean: {slope}.",
                            "El valor és correcte, però el signe no. Resta en el mateix ordre a dalt i a baix: {slope}.",
                            "O valor é correcto, pero o signo non. Resta na mesma orde arriba e abaixo: {slope}.",
                        ),
                    ));
                }
            }
        }
        Adv::FnValue { defs, calls, arg } => {
            let Some(v) = Adv::call_value(defs, calls, *arg) else {
                return;
            };
            let vs = rs(v);
            if calls.len() == 2 {
                let rev: Vec<char> = calls.iter().rev().copied().collect();
                if let Some(w) = Adv::call_value(defs, &rev, *arg) {
                    let (o, i) = (calls[0], calls[1]);
                    let mid = Adv::call_value(defs, &calls[1..], *arg)
                        .map(rs)
                        .unwrap_or_default();
                    let a = n(*arg);
                    out.push(Cand::num(
                        "composition_order",
                        w,
                        l5!(
                            "{o}({i}({a})) means: first {i}, then {o}. {i}({a}) = {mid}, {o}({mid}) = {vs}.",
                            "{o}({i}({a})) significa: primero {i} y después {o}. {i}({a}) = {mid}, {o}({mid}) = {vs}.",
                            "{o}({i}({a})) esan nahi du: lehenik {i}, gero {o}. {i}({a}) = {mid}, {o}({mid}) = {vs}.",
                            "{o}({i}({a})) vol dir: primer {i} i després {o}. {i}({a}) = {mid}, {o}({mid}) = {vs}.",
                            "{o}({i}({a})) significa: primeiro {i} e despois {o}. {i}({a}) = {mid}, {o}({mid}) = {vs}.",
                        ),
                    ));
                }
            } else if *arg < 0 {
                let f = &defs
                    .iter()
                    .find(|d| d.0 == calls[0])
                    .map(|d| d.1.clone())
                    .unwrap_or_default();
                let a = n(*arg);
                if f.coef(2).num != 0 {
                    if let Some(w) = neg_square_value(f, *arg) {
                        let sq = arg * arg;
                        out.push(Cand::num(
                            "squared_negative",
                            w,
                            l5!(
                                "({a})^2 = {sq}: a negative number squared is positive. f({a}) = {vs}.",
                                "({a})^2 = {sq}: un número negativo al cuadrado es positivo. f({a}) = {vs}.",
                                "({a})^2 = {sq}: zenbaki negatibo baten karratua positiboa da. f({a}) = {vs}.",
                                "({a})^2 = {sq}: un nombre negatiu al quadrat és positiu. f({a}) = {vs}.",
                                "({a})^2 = {sq}: un número negativo ao cadrado é positivo. f({a}) = {vs}.",
                            ),
                        ));
                    }
                }
                let na = n(-arg);
                if let Some(w) = f.at_int(-arg) {
                    out.push(Cand::num(
                        "ignored_sign",
                        w,
                        l5!(
                            "Keep the minus sign: x = {a}, not {na}. f({a}) = {vs}.",
                            "Mantén el signo menos: x = {a}, no {na}. f({a}) = {vs}.",
                            "Mantendu minus zeinua: x = {a}, ez {na}. f({a}) = {vs}.",
                            "Mantén el signe menys: x = {a}, no {na}. f({a}) = {vs}.",
                            "Mantén o signo menos: x = {a}, non {na}. f({a}) = {vs}.",
                        ),
                    ));
                }
            }
        }
        Adv::Simul { eqs, ask_y } => {
            let Some((x, y)) = Adv::simul_solution(eqs) else {
                return;
            };
            let (xs, ys) = (rs(x), rs(y));
            let (asked, other, got) = if *ask_y { ("y", "x", x) } else { ("x", "y", y) };
            let gs = rs(got);
            let av = if *ask_y { ys.clone() } else { xs.clone() };
            out.push(Cand::num(
                "solved_for_other_variable",
                got,
                l5!(
                    "{gs} is the value of {other}. The solution is x = {xs}, y = {ys}, so {asked} = {av}.",
                    "{gs} es el valor de {other}. La solución es x = {xs}, y = {ys}, así que {asked} = {av}.",
                    "{gs} {other}-ren balioa da. Soluzioa x = {xs}, y = {ys} da; beraz, {asked} = {av}.",
                    "{gs} és el valor de {other}. La solució és x = {xs}, y = {ys}, així que {asked} = {av}.",
                    "{gs} é o valor de {other}. A solución é x = {xs}, y = {ys}, así que {asked} = {av}.",
                ),
            ));
            let v = if *ask_y { y } else { x };
            if v.num != 0 {
                out.push(Cand::num(
                    "wrong_sign",
                    eval::neg(v),
                    l5!(
                        "Right size, wrong sign: x = {xs}, y = {ys}. Put them back into both equations to check.",
                        "El valor es correcto, pero el signo no: x = {xs}, y = {ys}. Sustitúyelos en las dos ecuaciones para comprobarlo.",
                        "Balioa zuzena da, baina zeinua ez: x = {xs}, y = {ys}. Ordeztu bi ekuazioetan egiaztatzeko.",
                        "El valor és correcte, però el signe no: x = {xs}, y = {ys}. Substitueix-los a les dues equacions per comprovar-ho.",
                        "O valor é correcto, pero o signo non: x = {xs}, y = {ys}. Substitúeos nas dúas ecuacións para comprobalo.",
                    ),
                ));
            }
        }
        _ => {}
    }
}

fn flipped_msg(sol: &str) -> crate::l10n::L10n {
    l5!(
        "Read the signs carefully: (x − a) = 0 gives x = a, and (x + a) = 0 gives x = −a. The solutions are {sol}.",
        "Lee bien los signos: (x − a) = 0 da x = a, y (x + a) = 0 da x = −a. Las soluciones son {sol}.",
        "Irakurri zeinuak arretaz: (x − a) = 0 eginda x = a, eta (x + a) = 0 eginda x = −a. Soluzioak {sol} dira.",
        "Llegeix bé els signes: (x − a) = 0 dona x = a, i (x + a) = 0 dona x = −a. Les solucions són {sol}.",
        "Le ben os signos: (x − a) = 0 dá x = a, e (x + a) = 0 dá x = −a. As solucións son {sol}.",
    )
}

/// f(a) with every even power of a negative `a` taken as negative ((−3)^2 → −9).
pub(crate) fn neg_square_value(f: &Poly, a: i64) -> Option<Ratio> {
    let mut v = eval::int(0);
    for (k, c) in f.0.iter().enumerate() {
        let mut p = a.checked_pow(k as u32)?;
        if a < 0 && k > 0 && k % 2 == 0 {
            p = -p;
        }
        v = eval::add(v, eval::mul(*c, eval::int(p))?)?;
    }
    Some(v)
}

/// A fraction as a second operand: negatives in brackets.
fn par_r(v: Ratio) -> String {
    if v.num < 0 {
        format!("({})", rs(v))
    } else {
        rs(v)
    }
}
