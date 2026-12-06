//! Heuristics for world 5: percentages, ratios and proportions.

use super::problem::{gcd, q, Problem};
use super::{cde, decimal_place, ds, eval, inverted, l5, pct, rs, Cand, Given};

pub(super) fn candidates(p: &Problem, given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    let _ = given;
    match p {
        P::PctToFrac(pc) => {
            let pc = *pc;
            let red = q(pc, 100);
            let mut chain = format!("{pc}% = {pc}/100");
            if red.den != 100 {
                chain.push_str(&format!(" = {}", rs(red)));
            }
            let msg = l5!(
                "Per cent means out of 100, so the denominator is 100: {chain}.",
                "Por ciento significa de cada 100, así que el denominador es 100: {chain}.",
                "Ehuneko batek 100etik esan nahi du; beraz, izendatzailea 100 da: {chain}.",
                "Per cent vol dir de cada 100; per tant, el denominador és 100: {chain}.",
                "Por cento significa de cada 100; polo tanto, o denominador é 100: {chain}.",
            );
            out.push(Cand::num("wrong_power_of_ten", q(pc, 10), msg.clone()));
            out.push(Cand::num("wrong_power_of_ten", q(pc, 1000), msg));
            out.push(Cand::num(
                "fraction_inverted",
                q(red.den as i64, red.num as i64),
                inverted(&chain),
            ));
        }
        P::PctToDec(pc) => {
            let pc = *pc;
            let dec = ds(q(pc, 100));
            let chain = format!("{pc}% = {pc}/100 = {dec}");
            out.push(Cand::int(
                "percent_as_number",
                pc,
                l5!(
                    "{pc} is the percentage itself. As a decimal you divide by 100: {pc}/100 = {dec}.",
                    "{pc} es el propio porcentaje. Para pasarlo a decimal se divide entre 100: {pc}/100 = {dec}.",
                    "{pc} ehunekoa bera da. Hamartar bihurtzeko, 100ez zatitzen da: {pc}/100 = {dec}.",
                    "{pc} és el mateix percentatge. Per passar-lo a decimal es divideix entre 100: {pc}/100 = {dec}.",
                    "{pc} é a propia porcentaxe. Para pasala a decimal divídese entre 100: {pc}/100 = {dec}.",
                ),
            ));
            for d in [10, 1000] {
                out.push(Cand::num("decimal_place", q(pc, d), decimal_place(&chain)));
            }
        }
        P::DecToPct { raw, p10 } => {
            let (raw, p10) = (*raw, *p10);
            let dec = ds(q(raw, p10));
            let ans = q(raw * 100, p10);
            let pv = rs(ans);
            let chain = format!("{dec} × 100 = {pv}");
            out.push(Cand::num(
                "percent_as_number",
                q(raw, p10),
                l5!(
                    "To write {dec} as a percentage, multiply by 100: {chain}, so {pv}%.",
                    "Para escribir {dec} como porcentaje, multiplica por 100: {chain}, es decir, {pv} %.",
                    "{dec} ehuneko gisa idazteko, biderkatu 100ez: {chain}; hau da, % {pv}.",
                    "Per escriure {dec} com a percentatge, multiplica per 100: {chain}, és a dir, {pv} %.",
                    "Para escribir {dec} como porcentaxe, multiplica por 100: {chain}, é dicir, {pv} %.",
                ),
            ));
            for f in [q(1, 10), eval::int(10)] {
                if let Some(v) = eval::mul(ans, f) {
                    out.push(Cand::num("decimal_place", v, decimal_place(&chain)));
                }
            }
        }
        P::FracToPct(a, d) => {
            let (a, d) = (*a, *d);
            if d == 0 || 100 % d != 0 {
                return;
            }
            let pp = a * (100 / d);
            let ps = pct(pp);
            let (pen, pes, peu, pca, pgl) = (ps.en, ps.es, ps.eu, ps.ca, ps.gl);
            let chain = format!("{a}/{d} = {pp}/100");
            if a != pp {
                out.push(Cand::int(
                    "percent_as_number",
                    a,
                    l5!(
                        "{a} is the numerator, not the percentage. Make the denominator 100: {chain} = {pen}.",
                        "{a} es el numerador, no el porcentaje. Haz que el denominador sea 100: {chain} = {pes}.",
                        "{a} zenbakitzailea da, ez ehunekoa. Lortu 100 izendatzailea: {chain} = {peu}.",
                        "{a} és el numerador, no el percentatge. Fes que el denominador sigui 100: {chain} = {pca}.",
                        "{a} é o numerador, non a porcentaxe. Fai que o denominador sexa 100: {chain} = {pgl}.",
                    ),
                ));
            }
            for f in [q(1, 10), eval::int(10)] {
                if let Some(v) = eval::mul(eval::int(pp), f) {
                    out.push(Cand::num("decimal_place", v, decimal_place(&chain)));
                }
            }
        }
        P::PctOf { p: pc, whole } => {
            let (pc, w) = (*pc, *whole);
            let r = q(pc * w, 100);
            let rv = rs(r);
            let chain = format!("{w} × {pc} ÷ 100 = {rv}");
            let ps = pct(pc);
            let (pen, pes, peu, pca, pgl) = (ps.en, ps.es, ps.eu, ps.ca, ps.gl);
            let msg = l5!(
                "{pen} does not mean {pc} units: it means {pc} out of every 100. {chain}.",
                "El {pes} no son {pc} unidades: significa {pc} de cada 100. {chain}.",
                "{peu} ez da {pc} unitate: 100etik {pc} esan nahi du. {chain}.",
                "El {pca} no són {pc} unitats: vol dir {pc} de cada 100. {chain}.",
                "O {pgl} non son {pc} unidades: significa {pc} de cada 100. {chain}.",
            );
            if w > pc {
                out.push(Cand::int("percent_as_number", w - pc, msg.clone()));
            }
            out.push(Cand::int("percent_as_number", w + pc, msg));
            if pc != 50 && pc != 100 {
                if let Some(rest) = eval::sub(eval::int(w), r) {
                    let ps2 = pct(100 - pc);
                    let (qen, qes, qeu, qca, qgl) = (ps2.en, ps2.es, ps2.eu, ps2.ca, ps2.gl);
                    let g = rs(rest);
                    let cw = cde(w);
                    out.push(Cand::num(
                        "complement",
                        rest,
                        l5!(
                            "{g} is the other part ({qen} of {w}). The question asks for {pen}: {chain}.",
                            "{g} es la otra parte (el {qes} de {w}). Se pide el {pes}: {chain}.",
                            "{g} beste zatia da ({w} zenbakiaren {qeu}). {peu} eskatzen da: {chain}.",
                            "{g} és l’altra part (el {qca} {cw}). Es demana el {pca}: {chain}.",
                            "{g} é a outra parte (o {qgl} de {w}). Pídese o {pgl}: {chain}.",
                        ),
                    ));
                }
            }
            for f in [q(1, 10), eval::int(10)] {
                if let Some(v) = eval::mul(r, f) {
                    out.push(Cand::num("decimal_place", v, decimal_place(&chain)));
                }
            }
        }
        P::PriceChange { price, p: pc, up } => {
            let (price, pc, up) = (*price, *pc, *up);
            let d = q(price * pc, 100);
            let dv = rs(d);
            let Some(r) = (if up {
                eval::add(eval::int(price), d)
            } else {
                eval::sub(eval::int(price), d)
            }) else {
                return;
            };
            let rv = rs(r);
            let op = if up { "+" } else { "\u{2212}" };
            let fin = format!("{price} {op} {dv} = {rv} €");
            let ps = pct(pc);
            let (pen, pes, peu, pca, pgl) = (ps.en, ps.es, ps.eu, ps.ca, ps.gl);
            let msg = if up {
                l5!(
                    "{dv} € is the increase. The question asks for the final price: {fin}.",
                    "{dv} € es la subida. Se pide el precio final: {fin}.",
                    "{dv} € igoera da. Azken prezioa eskatzen da: {fin}.",
                    "{dv} € és l’augment. Es demana el preu final: {fin}.",
                    "{dv} € é a suba. Pídese o prezo final: {fin}.",
                )
            } else {
                l5!(
                    "{dv} € is the discount. The question asks for the final price: {fin}.",
                    "{dv} € es el descuento. Se pide el precio final: {fin}.",
                    "{dv} € deskontua da. Azken prezioa eskatzen da: {fin}.",
                    "{dv} € és el descompte. Es demana el preu final: {fin}.",
                    "{dv} € é o desconto. Pídese o prezo final: {fin}.",
                )
            };
            out.push(Cand::num("only_the_change", d, msg));
            let other = if up {
                eval::sub(eval::int(price), d)
            } else {
                eval::add(eval::int(price), d)
            };
            if let Some(o) = other {
                let msg = if up {
                    l5!(
                        "An increase makes the price go up, so add: {fin}.",
                        "Una subida hace que el precio suba, así que se suma: {fin}.",
                        "Igoera batek prezioa igotzen du; beraz, batu egiten da: {fin}.",
                        "Un augment fa pujar el preu; per tant, se suma: {fin}.",
                        "Unha suba fai subir o prezo; polo tanto, súmase: {fin}.",
                    )
                } else {
                    l5!(
                        "A discount makes the price go down, so subtract: {fin}.",
                        "Un descuento hace que el precio baje, así que se resta: {fin}.",
                        "Deskontu batek prezioa jaisten du; beraz, kendu egiten da: {fin}.",
                        "Un descompte fa baixar el preu; per tant, es resta: {fin}.",
                        "Un desconto fai baixar o prezo; polo tanto, réstase: {fin}.",
                    )
                };
                out.push(Cand::num("wrong_direction", o, msg));
            }
            let part = format!("{price} × {pc} ÷ 100 = {dv}");
            let cp = cde(price);
            let naive = if up { price + pc } else { price - pc };
            out.push(Cand::int(
                "percent_as_number",
                naive,
                l5!(
                    "{pen} is not {pc} €: first work out {pen} of {price}: {part}. Then {fin}.",
                    "El {pes} no son {pc} €: primero calcula el {pes} de {price}: {part}. Después, {fin}.",
                    "{peu} ez da {pc} €: lehenik, kalkulatu {price} zenbakiaren {peu}: {part}. Gero, {fin}.",
                    "El {pca} no són {pc} €: primer calcula el {pca} {cp}: {part}. Després, {fin}.",
                    "O {pgl} non son {pc} €: primeiro calcula o {pgl} de {price}: {part}. Despois, {fin}.",
                ),
            ));
        }
        P::PctChange { a, b } => {
            let (a, b) = (*a, *b);
            let c = (b - a).abs();
            if a == 0 || b == 0 {
                return;
            }
            let pv = rs(q(c * 100, a));
            let ps = pct((c * 100) / a);
            let (pen, pes, peu, pca, pgl) = (ps.en, ps.es, ps.eu, ps.ca, ps.gl);
            // Already out of 100: no "50/100 = 50/100".
            let ratio = if a == 100 {
                format!("{c}/100")
            } else {
                format!("{c}/{a} = {pv}/100")
            };
            out.push(Cand::int(
                "only_the_change",
                c,
                l5!(
                    "{c} € is how much the price changed. As a percentage of the original price: {ratio}, so {pen}.",
                    "{c} € es lo que ha cambiado el precio. Como porcentaje del precio inicial: {ratio}, es decir, el {pes}.",
                    "{c} € da prezioak izan duen aldaketa. Hasierako prezioaren ehuneko gisa: {ratio}; hau da, {peu}.",
                    "{c} € és el que ha canviat el preu. Com a percentatge del preu inicial: {ratio}, és a dir, el {pca}.",
                    "{c} € é o que cambiou o prezo. Como porcentaxe do prezo inicial: {ratio}, é dicir, o {pgl}.",
                ),
            ));
            let wb_msg = l5!(
                    "Compare the change with the original price ({a} €), not the new one ({b} €): {ratio}, so {pen}.",
                    "Compara el cambio con el precio inicial ({a} €), no con el nuevo ({b} €): {ratio}, es decir, el {pes}.",
                    "Alderatu aldaketa hasierako prezioarekin ({a} €), ez berriarekin ({b} €): {ratio}; hau da, {peu}.",
                    "Compara el canvi amb el preu inicial ({a} €), no amb el nou ({b} €): {ratio}, és a dir, el {pca}.",
                    "Compara o cambio co prezo inicial ({a} €), non co novo ({b} €): {ratio}, é dicir, o {pgl}.",
                );
            // Divided by the new price: the exact value, or that value rounded / cut to a whole
            // number (33 for 100/3).
            let exact = q(c * 100, b);
            out.push(Cand::num("wrong_base", exact, wb_msg.clone()));
            if (c * 100) % b != 0 {
                for w in [(c * 100) / b, (c * 200 + b) / (2 * b)] {
                    out.push(Cand::int("wrong_base", w, wb_msg.clone()));
                }
            }
        }
        P::RatioSimplify(x, y) => {
            let (x, y) = (*x, *y);
            let g = gcd(x, y).max(1);
            let (a, b) = (x / g, y / g);
            if a != b {
                out.push(Cand::num(
                    "ratio_reversed",
                    q(b, a),
                    l5!(
                        "The order matters in a ratio: keep the terms in the same order as in {x}:{y}. The answer is {a}:{b}.",
                        "En una razón importa el orden: mantén los términos en el mismo orden que en {x}:{y}. La respuesta es {a}:{b}.",
                        "Arrazoi batean ordenak garrantzia du: gaiak {x}:{y} arrazoian bezala ordenatu behar dira. Erantzuna {a}:{b} da.",
                        "En una raó l’ordre importa: mantén els termes en el mateix ordre que a {x}:{y}. La resposta és {a}:{b}.",
                        "Nunha razón importa a orde: mantén os termos na mesma orde ca en {x}:{y}. A resposta é {a}:{b}.",
                    ),
                ));
            }
        }
        P::RatioMissing { a, b, c } => {
            let (a, b, c) = (*a, *b, *c);
            if a > 0 && c > a && c % a == 0 {
                let (k, diff, d) = (c / a, c - a, b * (c / a));
                out.push(Cand::int(
                    "added_instead_of_multiplying",
                    b + diff,
                    l5!(
                        "You added {diff} because {a} + {diff} = {c}. But equivalent ratios multiply both terms: {a} × {k} = {c}, so {b} × {k} = {d}.",
                        "Has sumado {diff} porque {a} + {diff} = {c}. Pero en las razones equivalentes se multiplican los dos términos: {a} × {k} = {c}, así que {b} × {k} = {d}.",
                        "{diff} batu duzu, {a} + {diff} = {c} delako. Baina arrazoi baliokideetan bi gaiak biderkatzen dira: {a} × {k} = {c}; beraz, {b} × {k} = {d}.",
                        "Has sumat {diff} perquè {a} + {diff} = {c}. Però a les raons equivalents es multipliquen els dos termes: {a} × {k} = {c}; per tant, {b} × {k} = {d}.",
                        "Sumaches {diff} porque {a} + {diff} = {c}. Pero nas razóns equivalentes multiplícanse os dous termos: {a} × {k} = {c}; polo tanto, {b} × {k} = {d}.",
                    ),
                ));
            }
        }
        P::Proportion { a, t, b } => {
            let (a, t, b) = (*a, *t, *b);
            if a == 0 || b == 0 {
                return;
            }
            let ans = rs(q(t * b, a));
            let chain = if t % a == 0 {
                let u = t / a;
                format!("{t} ÷ {a} = {u}, {u} × {b} = {ans}")
            } else {
                format!("{t} × {b} ÷ {a} = {} ÷ {a} = {ans}", t * b)
            };
            let add = t + (b - a);
            if add > 0 {
                out.push(Cand::int(
                    "added_instead_of_multiplying",
                    add,
                    l5!(
                        "In a proportion you multiply; you don't add the difference. {chain}.",
                        "En una proporción se multiplica, no se suma la diferencia. {chain}.",
                        "Proportzio batean biderkatu egiten da; ez da aldea batzen. {chain}.",
                        "En una proporció es multiplica, no se suma la diferència. {chain}.",
                        "Nunha proporción multiplícase, non se suma a diferenza. {chain}.",
                    ),
                ));
            }
            out.push(Cand::num(
                "divided_wrong_way",
                q(t * a, b),
                l5!(
                    "You did the rule of three upside down ({t} × {a} ÷ {b}). It is {t} × {b} ÷ {a}: {chain}.",
                    "Has hecho la regla de tres al revés ({t} × {a} ÷ {b}). Es {t} × {b} ÷ {a}: {chain}.",
                    "Hiruko erregela alderantziz egin duzu ({t} × {a} ÷ {b}). {t} × {b} ÷ {a} da: {chain}.",
                    "Has fet la regla de tres al revés ({t} × {a} ÷ {b}). És {t} × {b} ÷ {a}: {chain}.",
                    "Fixeches a regra de tres ao revés ({t} × {a} ÷ {b}). É {t} × {b} ÷ {a}: {chain}.",
                ),
            ));
        }
        _ => {}
    }
}
