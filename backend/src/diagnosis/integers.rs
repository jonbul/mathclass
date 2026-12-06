//! Heuristics for world 6: integers, order of operations, powers and square roots.

use super::eval::{self, Mode};
use super::problem::{between_text, isqrt, ops_tokens, Problem};
use super::{between_low, in_order, l5, n, off_by_one, par, rs, wrong_op, Cand, Given, Op};
use crate::l10n::L10n;

/// Sign rule explanation for x + y (y may be negative), ending with `chain`.
fn add_rule(x: i64, y: i64, chain: &str) -> L10n {
    if (x > 0) == (y > 0) {
        l5!(
            "Same signs: add and keep the sign → {chain}.",
            "Mismo signo: se suman y se mantiene el signo → {chain}.",
            "Zeinu bera: batu eta zeinua mantendu → {chain}.",
            "Mateix signe: se sumen i es manté el signe → {chain}.",
            "Mesmo signo: súmanse e mantense o signo → {chain}.",
        )
    } else {
        let z = n(if x.abs() > y.abs() { x } else { y });
        l5!(
            "Different signs: subtract the sizes and keep the sign of the number further from 0 ({z}) → {chain}.",
            "Signos distintos: se restan y se pone el signo del número más lejano al 0 ({z}) → {chain}.",
            "Zeinu desberdinak: kendu, eta jarri 0tik urrunen dagoen zenbakiaren zeinua ({z}) → {chain}.",
            "Signes diferents: es resten i es posa el signe del nombre més allunyat del 0 ({z}) → {chain}.",
            "Signos distintos: réstanse e ponse o signo do número máis afastado do 0 ({z}) → {chain}.",
        )
    }
}

fn factors(b: i64, e: u32) -> String {
    vec![b.to_string(); e as usize].join(" × ")
}

pub(super) fn candidates(p: &Problem, given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    match p {
        P::IntAddSub { a, b, sub } => {
            let (a, b, sub) = (*a, *b, *sub);
            let r = if sub { a - b } else { a + b };
            let op = if sub { "\u{2212}" } else { "+" };
            let chain = format!("{} {op} {} = {}", n(a), par(b), n(r));
            let y = if sub { -b } else { b };
            let mut rule = add_rule(a, y, &chain);
            if sub {
                let conv = format!("{} \u{2212} {} = {} + {}", n(a), par(b), n(a), par(-b));
                let lead = l5!(
                    "Subtracting is adding the opposite: {conv}. ",
                    "Restar es sumar el opuesto: {conv}. ",
                    "Kentzea aurkakoa batzea da: {conv}. ",
                    "Restar és sumar l’oposat: {conv}. ",
                    "Restar é sumar o oposto: {conv}. ",
                );
                rule = super::join(&lead, &rule);
            }
            if r != 0 {
                let head = l5!(
                    "The size is right, but the sign is wrong. ",
                    "El número está bien, pero el signo no. ",
                    "Zenbakia ondo dago, baina zeinua ez. ",
                    "El nombre és correcte, però el signe no. ",
                    "O número está ben, pero o signo non. ",
                );
                out.push(Cand::int("wrong_sign", -r, super::join(&head, &rule)));
            }
            if sub && b < 0 {
                let (na, nb, abs, rr) = (n(a), par(b), -b, n(r));
                out.push(Cand::int(
                    "subtracting_negative",
                    a + b,
                    l5!(
                        "Subtracting a negative number is the same as adding: {na} − {nb} = {na} + {abs} = {rr}.",
                        "Restar un número negativo es lo mismo que sumar: {na} − {nb} = {na} + {abs} = {rr}.",
                        "Zenbaki negatibo bat kentzea batzea bezala da: {na} − {nb} = {na} + {abs} = {rr}.",
                        "Restar un nombre negatiu és el mateix que sumar: {na} − {nb} = {na} + {abs} = {rr}.",
                        "Restar un número negativo é o mesmo que sumar: {na} − {nb} = {na} + {abs} = {rr}.",
                    ),
                ));
            }
            if !sub && b < 0 {
                let (na, nb, abs) = (n(a), par(b), -b);
                let rr = n(r);
                out.push(Cand::int(
                    "ignored_sign",
                    a - b,
                    l5!(
                        "Adding a negative number makes the result smaller: {na} + {nb} = {na} − {abs} = {rr}.",
                        "Sumar un número negativo hace el resultado más pequeño: {na} + {nb} = {na} − {abs} = {rr}.",
                        "Zenbaki negatibo bat batzean, emaitza txikiagoa da: {na} + {nb} = {na} − {abs} = {rr}.",
                        "Sumar un nombre negatiu fa el resultat més petit: {na} + {nb} = {na} − {abs} = {rr}.",
                        "Sumar un número negativo fai o resultado máis pequeno: {na} + {nb} = {na} − {abs} = {rr}.",
                    ),
                ));
            }
            if !sub && a < 0 && b > 0 {
                let na = n(a);
                out.push(Cand::int(
                    "ignored_sign",
                    -a + b,
                    l5!(
                        "{na} is negative. Start at {na} on the number line and move {b} to the right: {chain}.",
                        "{na} es negativo. Empieza en {na} en la recta numérica y avanza {b} hacia la derecha: {chain}.",
                        "{na} negatiboa da. Hasi zenbaki-zuzeneko {na} puntuan, eta egin {b} urrats eskuinera: {chain}.",
                        "{na} és negatiu. Comença a {na} a la recta numèrica i avança {b} cap a la dreta: {chain}.",
                        "{na} é negativo. Comeza en {na} na recta numérica e avanza {b} cara á dereita: {chain}.",
                    ),
                ));
            }
            let (other, did, wop) = if sub {
                (a + b, Op::Add, "+")
            } else {
                (a - b, Op::Sub, "\u{2212}")
            };
            let wrong = format!("{} {wop} {} = {}", n(a), par(b), n(other));
            out.push(Cand::int(
                "wrong_operation",
                other,
                wrong_op(did, &wrong, op, &chain),
            ));
            for d in [1, -1] {
                out.push(Cand::int("off_by_one", r + d, off_by_one(&chain)));
            }
        }
        P::IntMulDiv { a, b, div } => {
            let (a, b, div) = (*a, *b, *div);
            let (r, sym) = if div { (a / b, "÷") } else { (a * b, "×") };
            let chain = format!("{} {sym} {} = {}", n(a), par(b), n(r));
            let s = |v: i64| if v < 0 { "(−)" } else { "(+)" };
            let rule = format!("{} {sym} {} = {}", s(a), s(b), s(r));
            if r != 0 {
                out.push(Cand::int(
                    "wrong_sign",
                    -r,
                    l5!(
                        "The size is right, but the sign is wrong. Rule of signs: same signs give +, different signs give −. {rule}, so {chain}.",
                        "El número está bien, pero el signo no. Regla de los signos: signos iguales dan +, signos distintos dan −. {rule}, así que {chain}.",
                        "Zenbakia ondo dago, baina zeinua ez. Zeinuen araua: zeinu berdinek + ematen dute, eta desberdinek, −. {rule}; beraz, {chain}.",
                        "El nombre és correcte, però el signe no. Regla dels signes: signes iguals donen +, signes diferents donen −. {rule}; per tant, {chain}.",
                        "O número está ben, pero o signo non. Regra dos signos: signos iguais dan +, signos distintos dan −. {rule}; polo tanto, {chain}.",
                    ),
                ));
            }
            let (other, did) = if div {
                (a * b, Op::Mul)
            } else {
                (a + b, Op::Add)
            };
            let wsym = if div { "×" } else { "+" };
            let wrong = format!("{} {wsym} {} = {}", n(a), par(b), n(other));
            out.push(Cand::int(
                "wrong_operation",
                other,
                wrong_op(did, &wrong, sym, &chain),
            ));
        }
        P::Ops(expr) => {
            let Some(t) = ops_tokens(expr) else { return };
            let Some((ans, steps)) = eval::worked_steps(&t) else {
                return;
            };
            let ans_s = rs(ans);
            let order = in_order(&steps);
            let (oen, oes, oeu, oca, ogl) = (order.en, order.es, order.eu, order.ca, order.gl);
            if let Some(v) = eval::eval_tokens(&t, Mode::LeftToRight) {
                let g = rs(v);
                out.push(Cand::num(
                    "left_to_right",
                    v,
                    l5!(
                        "You worked from left to right ({g}). Brackets and powers come first, then × and ÷, then + and −: {oen}. The answer is {ans_s}.",
                        "Has calculado de izquierda a derecha ({g}). Primero van los paréntesis y las potencias, luego × y ÷, y al final + y −: {oes}. El resultado es {ans_s}.",
                        "Ezkerretik eskuinera kalkulatu duzu ({g}). Lehenik parentesiak eta berreketak, gero × eta ÷, eta azkenik + eta −: {oeu}. Emaitza {ans_s} da.",
                        "Has calculat d’esquerra a dreta ({g}). Primer van els parèntesis i les potències, després × i ÷, i al final + i −: {oca}. El resultat és {ans_s}.",
                        "Calculaches de esquerda a dereita ({g}). Primeiro van as parénteses e as potencias, logo × e ÷, e ao final + e −: {ogl}. O resultado é {ans_s}.",
                    ),
                ));
            }
            if expr.contains('(') {
                if let Some(v) = eval::eval_tokens(&t, Mode::IgnoreBrackets) {
                    out.push(Cand::num(
                        "ignored_brackets",
                        v,
                        l5!(
                            "The brackets change the order, so work them out first: {oen}. The answer is {ans_s}.",
                            "Los paréntesis cambian el orden; por eso se calculan primero: {oes}. El resultado es {ans_s}.",
                            "Parentesiek ordena aldatzen dute; horregatik, lehenik kalkulatzen dira: {oeu}. Emaitza {ans_s} da.",
                            "Els parèntesis canvien l’ordre; per això es calculen primer: {oca}. El resultat és {ans_s}.",
                            "As parénteses cambian a orde; por iso calcúlanse primeiro: {ogl}. O resultado é {ans_s}.",
                        ),
                    ));
                }
            }
        }
        P::Power(b, e) => {
            let (b, e) = (*b, *e);
            let Some(r) = b.checked_pow(e) else { return };
            match e {
                0 => {
                    let msg = l5!(
                        "Any number (except 0) to the power of 0 is 1: {b}^0 = 1.",
                        "Todo número (excepto el 0) elevado a 0 es 1: {b}^0 = 1.",
                        "Edozein zenbaki (0 izan ezik) 0ra berretuta, 1 da: {b}^0 = 1.",
                        "Qualsevol nombre (excepte el 0) elevat a 0 és 1: {b}^0 = 1.",
                        "Calquera número (agás o 0) elevado a 0 é 1: {b}^0 = 1.",
                    );
                    out.push(Cand::int("power_zero_or_one", 0, msg.clone()));
                    out.push(Cand::int("power_zero_or_one", b, msg));
                }
                1 => {
                    out.push(Cand::int(
                        "power_zero_or_one",
                        1,
                        l5!(
                            "Any number to the power of 1 is itself: {b}^1 = {b}.",
                            "Todo número elevado a 1 es igual a sí mismo: {b}^1 = {b}.",
                            "Edozein zenbaki 1era berretuta, zenbaki bera da: {b}^1 = {b}.",
                            "Qualsevol nombre elevat a 1 és ell mateix: {b}^1 = {b}.",
                            "Calquera número elevado a 1 é el mesmo: {b}^1 = {b}.",
                        ),
                    ));
                }
                _ => {
                    let f = factors(b, e);
                    let be = b * e as i64;
                    out.push(Cand::int(
                        "multiplied_base_exponent",
                        be,
                        l5!(
                            "{b}^{e} is not {b} × {e}. The exponent says how many times {b} is multiplied by itself: {f} = {r}.",
                            "{b}^{e} no es {b} × {e}. El exponente indica cuántas veces se multiplica {b} por sí mismo: {f} = {r}.",
                            "{b}^{e} ez da {b} × {e}. Berretzaileak adierazten du {b} zenbat aldiz biderkatzen den bere buruarekin: {f} = {r}.",
                            "{b}^{e} no és {b} × {e}. L’exponent indica quantes vegades es multiplica {b} per ell mateix: {f} = {r}.",
                            "{b}^{e} non é {b} × {e}. O expoñente indica cantas veces se multiplica {b} por si mesmo: {f} = {r}.",
                        ),
                    ));
                    let msg = l5!(
                        "Count the factors: {b}^{e} means exactly {e} factors of {b}: {f} = {r}.",
                        "Cuenta los factores: {b}^{e} son exactamente {e} factores iguales a {b}: {f} = {r}.",
                        "Zenbatu faktoreak: {b}^{e} idazteak {b} zenbakiaren {e} faktore esan nahi du, ez gehiago ez gutxiago: {f} = {r}.",
                        "Compta els factors: {b}^{e} vol dir exactament {e} factors iguals a {b}: {f} = {r}.",
                        "Conta os factores: {b}^{e} significa exactamente {e} factores iguais a {b}: {f} = {r}.",
                    );
                    if let Some(v) = b.checked_pow(e + 1) {
                        out.push(Cand::int("exponent_off_by_one", v, msg.clone()));
                    }
                    out.push(Cand::int("exponent_off_by_one", b.pow(e - 1), msg));
                }
            }
        }
        P::PowerExp { b, r } => {
            let (b, r) = (*b, *r);
            let Some(e) = super::problem::exponent_of(b, r) else {
                return;
            };
            let f = factors(b, e as u32);
            if r % b == 0 {
                let g = r / b;
                out.push(Cand::int(
                    "multiplied_base_exponent",
                    g,
                    l5!(
                        "{b} × {g} = {r}, but a power multiplies {b} by itself: {f} = {r}, so the exponent is {e}.",
                        "{b} × {g} = {r}, pero una potencia multiplica {b} por sí mismo: {f} = {r}, así que el exponente es {e}.",
                        "{b} × {g} = {r}, baina berreketa batean {b} bere buruarekin biderkatzen da: {f} = {r}; beraz, berretzailea {e} da.",
                        "{b} × {g} = {r}, però una potència multiplica {b} per ell mateix: {f} = {r}; per tant, l’exponent és {e}.",
                        "{b} × {g} = {r}, pero unha potencia multiplica {b} por si mesmo: {f} = {r}; polo tanto, o expoñente é {e}.",
                    ),
                ));
            }
            let msg = l5!(
                "Count the factors again: {f} = {r} has {e} factors, so the exponent is {e}.",
                "Vuelve a contar los factores: en {f} = {r} hay {e} factores, así que el exponente es {e}.",
                "Zenbatu berriro faktoreak: {f} = {r} biderketan {e} faktore daude; beraz, berretzailea {e} da.",
                "Torna a comptar els factors: a {f} = {r} hi ha {e} factors; per tant, l’exponent és {e}.",
                "Volve contar os factores: en {f} = {r} hai {e} factores; polo tanto, o expoñente é {e}.",
            );
            out.push(Cand::int("exponent_off_by_one", e + 1, msg.clone()));
            out.push(Cand::int("exponent_off_by_one", e - 1, msg));
        }
        P::Sqrt(m) => {
            let m = *m;
            let k = isqrt(m);
            if m % 2 == 0 {
                let g = m / 2;
                let g2 = g * g;
                out.push(Cand::int(
                    "halved_instead_of_root",
                    g,
                    l5!(
                        "The square root is not half: {g} × {g} = {g2}, not {m}. Look for the number that multiplied by itself gives {m}: {k} × {k} = {m}.",
                        "La raíz cuadrada no es la mitad: {g} × {g} = {g2}, no {m}. Busca el número que multiplicado por sí mismo da {m}: {k} × {k} = {m}.",
                        "Erro karratua ez da erdia: {g} × {g} = {g2}, ez {m}. Bilatu bere buruarekin biderkatuta {m} ematen duen zenbakia: {k} × {k} = {m}.",
                        "L’arrel quadrada no és la meitat: {g} × {g} = {g2}, no {m}. Busca el nombre que, multiplicat per ell mateix, dona {m}: {k} × {k} = {m}.",
                        "A raíz cadrada non é a metade: {g} × {g} = {g2}, non {m}. Busca o número que, multiplicado por si mesmo, dá {m}: {k} × {k} = {m}.",
                    ),
                ));
            }
            for g in [k + 1, k - 1] {
                let g2 = g * g;
                out.push(Cand::int(
                    "off_by_one",
                    g,
                    l5!(
                        "Check by multiplying it by itself: {g} × {g} = {g2}, not {m}. {k} × {k} = {m}.",
                        "Compruébalo multiplicándolo por sí mismo: {g} × {g} = {g2}, no {m}. {k} × {k} = {m}.",
                        "Egiaztatu bere buruarekin biderkatuz: {g} × {g} = {g2}, ez {m}. {k} × {k} = {m}.",
                        "Comprova-ho multiplicant-lo per ell mateix: {g} × {g} = {g2}, no {m}. {k} × {k} = {m}.",
                        "Compróbao multiplicándoo por si mesmo: {g} × {g} = {g2}, non {m}. {k} × {k} = {m}.",
                    ),
                ));
            }
        }
        P::SqrtBetween(m) => {
            let m = *m;
            let k = isqrt(m);
            let Some(l) = between_low(&given.text) else {
                return;
            };
            if l == k || !(0..=1000).contains(&l) {
                return;
            }
            let (l1, l2, l12) = (l + 1, l * l, (l + 1) * (l + 1));
            let (k1, k2, k12) = (k + 1, k * k, (k + 1) * (k + 1));
            let msg = l5!(
                "Square the bounds: {l} × {l} = {l2} and {l1} × {l1} = {l12}, and {m} is not between them. {k} × {k} = {k2} < {m} < {k12} = {k1} × {k1}.",
                "Eleva los extremos al cuadrado: {l} × {l} = {l2} y {l1} × {l1} = {l12}, y {m} no está entre ellos. {k} × {k} = {k2} < {m} < {k12} = {k1} × {k1}.",
                "Egin muturren karratua: {l} × {l} = {l2} eta {l1} × {l1} = {l12}, eta {m} ez dago horien artean. {k} × {k} = {k2} < {m} < {k12} = {k1} × {k1}.",
                "Eleva els extrems al quadrat: {l} × {l} = {l2} i {l1} × {l1} = {l12}, i {m} no hi és entremig. {k} × {k} = {k2} < {m} < {k12} = {k1} × {k1}.",
                "Eleva os extremos ao cadrado: {l} × {l} = {l2} e {l1} × {l1} = {l12}, e {m} non está entre eles. {k} × {k} = {k2} < {m} < {k12} = {k1} × {k1}.",
            );
            let code = if l == m / 2 {
                "halved_instead_of_root"
            } else if (l - k).abs() == 1 {
                "off_by_one"
            } else {
                return;
            };
            out.push(Cand::text(code, between_text(l, m), msg));
        }
        _ => {}
    }
}
