//! Heuristics for worlds 1–3: counting, comparing, place value, sequences, addition,
//! subtraction, multiplication and division of whole numbers.

use super::problem::{sign_of, MissingForm, Num, Problem};
use super::{cde, join, l5, n, off_by_one, rs, slips, wrong_op, Cand, Given, Op};
use crate::l10n::L10n;

/// "43 = 40 + 3", "40 = 4 × 10", "7 = 7".
fn decompose(x: i64) -> String {
    let mut parts = Vec::new();
    let (mut place, mut rest) = (1, x);
    while rest > 0 {
        if rest % 10 != 0 {
            parts.push((rest % 10, place));
        }
        rest /= 10;
        place *= 10;
    }
    parts.reverse();
    match parts.as_slice() {
        [] => format!("{x} = 0"),
        [(d, 1)] => format!("{x} = {d}"),
        [(d, p)] => format!("{x} = {d} × {p}"),
        _ => format!(
            "{x} = {}",
            parts
                .iter()
                .map(|(d, p)| (d * p).to_string())
                .collect::<Vec<_>>()
                .join(" + ")
        ),
    }
}

/// "43 × 3 = 40 × 3 + 3 × 3 = 120 + 9 = 129" (split only when two places are non-zero).
pub(super) fn multiply_expl(a: i64, b: i64) -> String {
    let p = a * b;
    let mut parts = Vec::new();
    let (mut place, mut rest) = (1, a);
    while rest > 0 {
        if rest % 10 != 0 {
            parts.push((rest % 10) * place);
        }
        rest /= 10;
        place *= 10;
    }
    parts.reverse();
    if parts.len() < 2 {
        return format!("{a} × {b} = {p}");
    }
    let split = parts
        .iter()
        .map(|v| format!("{v} × {b}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let partial = parts
        .iter()
        .map(|v| (v * b).to_string())
        .collect::<Vec<_>>()
        .join(" + ");
    format!("{a} × {b} = {split} = {partial} = {p}")
}

/// Place names: (en, es, eu nominative, eu genitive, ca, gl).
fn place_words(place: i64) -> [&'static str; 6] {
    match place {
        1 => [
            "ones",
            "unidades",
            "unitateak",
            "unitateen",
            "unitats",
            "unidades",
        ],
        10 => [
            "tens",
            "decenas",
            "hamarrekoak",
            "hamarrekoen",
            "desenes",
            "decenas",
        ],
        _ => [
            "hundreds",
            "centenas",
            "ehunekoak",
            "ehunekoen",
            "centenes",
            "centenas",
        ],
    }
}

fn digit(x: i64, place: i64) -> i64 {
    (x / place) % 10
}

fn compare_cands(a: Num, b: Num, given: &Given, out: &mut Vec<Cand>, signed: bool) {
    let (va, vb) = (a.value(), b.value());
    let s = sign_of(va, vb);
    if s == "=" {
        return;
    }
    let (sa, sb) = (rs(va), rs(vb));
    if let (true, Num::Int(x), Num::Int(y)) = (signed, a, b) {
        // Compared without the sign.
        let abs_sign = sign_of(super::eval::int(x.abs()), super::eval::int(y.abs()));
        if abs_sign != "=" && abs_sign != s {
            let (lo, hi) = (n(x.min(y)), n(x.max(y)));
            let chi = cde(x.max(y));
            let msg = if x < 0 && y < 0 {
                l5!(
                    "With negative numbers, the further from 0, the smaller: {sa} {s} {sb}. On the number line, {lo} is to the left of {hi}.",
                    "Con números negativos, cuanto más lejos del 0, más pequeño: {sa} {s} {sb}. En la recta numérica, {lo} está a la izquierda de {hi}.",
                    "Zenbaki negatiboetan, zenbat eta urrunago 0tik, orduan eta txikiagoa: {sa} {s} {sb}. Zenbaki-zuzenean, {lo} zenbakia {hi} zenbakiaren ezkerrean dago.",
                    "Amb nombres negatius, com més lluny del 0, més petit: {sa} {s} {sb}. A la recta numèrica, {lo} és a l’esquerra {chi}.",
                    "Cos números negativos, canto máis lonxe do 0, máis pequeno: {sa} {s} {sb}. Na recta numérica, {lo} está á esquerda de {hi}.",
                )
            } else {
                l5!(
                    "Negative numbers are smaller than 0 and than every positive number: {sa} {s} {sb}.",
                    "Los números negativos son menores que 0 y que cualquier número positivo: {sa} {s} {sb}.",
                    "Zenbaki negatiboak 0 baino eta edozein zenbaki positibo baino txikiagoak dira: {sa} {s} {sb}.",
                    "Els nombres negatius són més petits que 0 i que qualsevol nombre positiu: {sa} {s} {sb}.",
                    "Os números negativos son menores ca 0 e ca calquera número positivo: {sa} {s} {sb}.",
                )
            };
            out.push(Cand::text("ignored_sign", abs_sign, msg));
        }
    }
    let rev = if s == "<" { ">" } else { "<" };
    let mut msg = l5!(
        "The sign points the other way: {sa} {s} {sb}. The open side always faces the bigger number.",
        "El signo va al revés: {sa} {s} {sb}. La parte abierta siempre mira al número mayor.",
        "Ikurra alderantziz dago: {sa} {s} {sb}. Alde irekia beti zenbaki handienari begira dago.",
        "El signe va al revés: {sa} {s} {sb}. La part oberta sempre mira cap al nombre més gran.",
        "O signo vai ao revés: {sa} {s} {sb}. A parte aberta sempre mira cara ao número maior.",
    );
    if let (Num::Int(x), Num::Int(y)) = (a, b) {
        if x >= 0 && y >= 0 && x.to_string().len() != y.to_string().len() {
            let big = x.max(y);
            let extra = l5!(
                " {big} has more digits, so it is bigger.",
                " {big} tiene más cifras, así que es mayor.",
                " {big} zenbakiak zifra gehiago ditu; beraz, handiagoa da.",
                " {big} té més xifres; per tant, és més gran.",
                " {big} ten máis cifras; polo tanto, é maior.",
            );
            msg = super::join(&msg, &extra);
        }
    }
    out.push(Cand::text("sign_reversed", rev, msg));
    let _ = given;
}

pub(super) fn candidates(key: &str, p: &Problem, given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    match p {
        P::Count(c) => {
            let g = given.int().map(n).unwrap_or_default();
            let c = *c;
            // "There are 12 stars" / "There is 1 star", in every language.
            let there = if c == 1 {
                L10n::new(
                    "There is 1 star",
                    "Hay 1 estrella",
                    "Izar 1 dago",
                    "Hi ha 1 estrella",
                    "Hai 1 estrela",
                )
            } else {
                l5!(
                    "There are {c} stars",
                    "Hay {c} estrellas",
                    "{c} izar daude",
                    "Hi ha {c} estrelles",
                    "Hai {c} estrelas",
                )
            };
            let how = if c >= 5 {
                L10n::new(
                    " Count the groups of 5 first, then the rest one by one.",
                    " Cuenta primero los grupos de 5 y después el resto, de una en una.",
                    " Zenbatu lehenik 5eko taldeak, eta gero gainerakoak, banan-banan.",
                    " Compta primer els grups de 5 i després la resta, d’una en una.",
                    " Conta primeiro os grupos de 5 e despois o resto, dunha en unha.",
                )
            } else {
                L10n::new(
                    " Touch each star once as you count.",
                    " Toca cada estrella una sola vez al contar.",
                    " Ukitu izar bakoitza behin bakarrik zenbatzean.",
                    " Toca cada estrella una sola vegada quan comptis.",
                    " Toca cada estrela unha soa vez ao contar.",
                )
            };
            let start = l5!("Almost! ", "¡Casi! ", "Ia-ia! ", "Gairebé! ", "Case! ");
            let not_g = l5!(
                ", not {g}.",
                ", no {g}.",
                ", ez {g}.",
                ", no {g}.",
                ", non {g}."
            );
            let msg = join(&join(&join(&start, &there), &not_g), &how);
            for d in [1, -1] {
                out.push(Cand::int("off_by_one", c + d, msg.clone()));
            }
        }
        P::Next(x) => {
            let (g, a, cx) = (x - 1, x + 1, cde(*x));
            out.push(Cand::int(
                "wrong_direction",
                g,
                l5!(
                    "{g} comes before {x}. The question asks for the number after it: {x} + 1 = {a}.",
                    "{g} va antes de {x}. Se pide el número que va después: {x} + 1 = {a}.",
                    "{g} {x} baino lehen dator. Ondoren datorren zenbakia eskatzen da: {x} + 1 = {a}.",
                    "{g} va abans {cx}. Es demana el nombre que va després: {x} + 1 = {a}.",
                    "{g} vai antes de {x}. Pídese o número que vai despois: {x} + 1 = {a}.",
                ),
            ));
            for v in [*x, x + 2] {
                out.push(Cand::int(
                    "off_by_one",
                    v,
                    off_by_one(&format!("{x} + 1 = {a}")),
                ));
            }
        }
        P::Prev(y) => {
            let (g, a, cy) = (y + 1, y - 1, cde(*y));
            out.push(Cand::int(
                "wrong_direction",
                g,
                l5!(
                    "{g} comes after {y}. The question asks for the number before it: {y} − 1 = {a}.",
                    "{g} va después de {y}. Se pide el número que va antes: {y} − 1 = {a}.",
                    "{g} {y} ondoren dator. Aurretik dagoen zenbakia eskatzen da: {y} − 1 = {a}.",
                    "{g} va després {cy}. Es demana el nombre que va abans: {y} − 1 = {a}.",
                    "{g} vai despois de {y}. Pídese o número que vai antes: {y} − 1 = {a}.",
                ),
            ));
            for v in [*y, y - 2] {
                out.push(Cand::int(
                    "off_by_one",
                    v,
                    off_by_one(&format!("{y} − 1 = {a}")),
                ));
            }
        }
        P::Between(a, c) => {
            let m = a + 1;
            // Only the neighbours themselves are 1 away from the answer (a − 1 and c + 1 are 2
            // away and get no diagnosis).
            for v in [*a, *c] {
                out.push(Cand::int(
                    "off_by_one",
                    v,
                    off_by_one(&format!("{a}, {m}, {c}")),
                ));
            }
        }
        P::Compare(a, b) => {
            if key != "compare_fractions" {
                compare_cands(*a, *b, given, out, key == "compare_integers");
            }
        }
        P::Extreme { nums, biggest } => {
            let mut sorted = nums.clone();
            sorted.sort_unstable();
            let order = sorted.iter().map(|v| n(*v)).collect::<Vec<_>>().join(" < ");
            let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
            if key == "compare_integers" && nums.iter().any(|v| *v < 0) {
                let by_abs = if *biggest {
                    nums.iter().max_by_key(|v| v.abs())
                } else {
                    nums.iter().min_by_key(|v| v.abs())
                };
                if let Some(v) = by_abs {
                    out.push(Cand::int(
                        "ignored_sign",
                        *v,
                        l5!(
                            "Mind the signs: compare the numbers on the number line, not their size without the sign. In order: {order}.",
                            "Atención a los signos: compara los números en la recta numérica, no su tamaño sin el signo. Ordenados: {order}.",
                            "Kontuz zeinuekin: alderatu zenbakiak zenbaki-zuzenean, ez zeinurik gabeko tamainaren arabera. Ordenatuta: {order}.",
                            "Compte amb els signes: compara els nombres a la recta numèrica, no la seva mida sense el signe. Ordenats: {order}.",
                            "Coidado cos signos: compara os números na recta numérica, non o seu tamaño sen o signo. Ordenados: {order}.",
                        ),
                    ));
                }
            }
            let (g, a) = if *biggest { (lo, hi) } else { (hi, lo) };
            let (gs, as_) = (n(g), n(a));
            let msg = if *biggest {
                l5!(
                    "{gs} is the smallest number. The question asks for the biggest one: {as_} ({order}).",
                    "{gs} es el número menor. Se pide el mayor: {as_} ({order}).",
                    "{gs} da zenbakirik txikiena. Handiena eskatzen da: {as_} ({order}).",
                    "{gs} és el nombre més petit. Es demana el més gran: {as_} ({order}).",
                    "{gs} é o número menor. Pídese o maior: {as_} ({order}).",
                )
            } else {
                l5!(
                    "{gs} is the biggest number. The question asks for the smallest one: {as_} ({order}).",
                    "{gs} es el número mayor. Se pide el menor: {as_} ({order}).",
                    "{gs} da zenbakirik handiena. Txikiena eskatzen da: {as_} ({order}).",
                    "{gs} és el nombre més gran. Es demana el més petit: {as_} ({order}).",
                    "{gs} é o número maior. Pídese o menor: {as_} ({order}).",
                )
            };
            out.push(Cand::int("biggest_smallest_swapped", g, msg));
        }
        P::Digit { x, place } => {
            let a = digit(*x, *place);
            let w = place_words(*place);
            for other in [1, 10, 100] {
                if other == *place || (other == 100 && *x < 100) {
                    continue;
                }
                let g = digit(*x, other);
                let o = place_words(other);
                let (pen, pes, pca, pgl) = (w[0], w[1], w[4], w[5]);
                let peu = capitalized(w[3]);
                let (oen, oes, oeu, oca, ogl) = (o[0], o[1], o[3], o[4], o[5]);
                out.push(Cand::int(
                    "place_confused",
                    g,
                    l5!(
                        "In {x}, {g} is the {oen} digit. The {pen} digit is {a}.",
                        "En {x}, el {g} es la cifra de las {oes}. La cifra de las {pes} es {a}.",
                        "{x} zenbakian, {g} {oeu} zifra da. {peu} zifra {a} da.",
                        "A {x}, el {g} és la xifra de les {oca}. La xifra de les {pca} és {a}.",
                        "En {x}, o {g} é a cifra das {ogl}. A cifra das {pgl} é {a}.",
                    ),
                ));
            }
            let d = decompose(*x);
            let (pen, pes, peu, pca, pgl) = (w[0], w[1], w[3], w[4], w[5]);
            for g in [*x, x / place] {
                out.push(Cand::int(
                    "whole_number_not_digit",
                    g,
                    l5!(
                        "The question asks for one digit only. {d}, so the {pen} digit is {a}.",
                        "Se pide una sola cifra. {d}, así que la cifra de las {pes} es {a}.",
                        "Zifra bakarra eskatzen da. {d}; beraz, {peu} zifra {a} da.",
                        "Es demana una sola xifra. {d}; per tant, la xifra de les {pca} és {a}.",
                        "Pídese unha soa cifra. {d}; polo tanto, a cifra das {pgl} é {a}.",
                    ),
                ));
            }
        }
        P::Sequence { vals, step, hole } => {
            let start = (0..vals.len()).find_map(|i| vals[i].map(|v| v - step * i as i64));
            let Some(start) = start else { return };
            let full: Vec<i64> = (0..vals.len()).map(|i| start + step * i as i64).collect();
            let seq = full
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let ans = full[*hole];
            let jump = if *step > 0 {
                format!("+{step}")
            } else {
                format!("\u{2212}{}", -step)
            };
            if *hole > 0 {
                let prev = full[hole - 1];
                if step.abs() != 1 {
                    out.push(Cand::int(
                        "counted_by_ones",
                        prev + step.signum(),
                        l5!(
                            "The jump is always {jump}, not 1: {seq}.",
                            "El salto es siempre {jump}, no 1: {seq}.",
                            "Jauzia beti {jump} da, ez 1: {seq}.",
                            "El salt és sempre {jump}, no 1: {seq}.",
                            "O salto é sempre {jump}, non 1: {seq}.",
                        ),
                    ));
                }
                let msg = if *step < 0 {
                    l5!(
                        "Look at the direction: the numbers go down. The jump is {jump}: {seq}.",
                        "Fíjate en la dirección: los números bajan. El salto es {jump}: {seq}.",
                        "Begiratu norabideari: zenbakiak behera doaz. Jauzia {jump} da: {seq}.",
                        "Fixa’t en la direcció: els nombres baixen. El salt és {jump}: {seq}.",
                        "Fíxate na dirección: os números baixan. O salto é {jump}: {seq}.",
                    )
                } else {
                    l5!(
                        "Look at the direction: the numbers go up. The jump is {jump}: {seq}.",
                        "Fíjate en la dirección: los números suben. El salto es {jump}: {seq}.",
                        "Begiratu norabideari: zenbakiak gora doaz. Jauzia {jump} da: {seq}.",
                        "Fixa’t en la direcció: els nombres pugen. El salt és {jump}: {seq}.",
                        "Fíxate na dirección: os números soben. O salto é {jump}: {seq}.",
                    )
                };
                out.push(Cand::int("wrong_direction", prev - step, msg));
            }
            for v in [ans + step, ans - step] {
                if v >= 0 {
                    out.push(Cand::int(
                        "skipped_step",
                        v,
                        l5!(
                            "One jump too many or too few. Write the jumps one by one: {seq}.",
                            "Un salto de más o de menos. Escribe los saltos uno a uno: {seq}.",
                            "Jauzi bat gehiegi edo gutxiegi. Idatzi jauziak banan-banan: {seq}.",
                            "Un salt de més o de menys. Escriu els salts un per un: {seq}.",
                            "Un salto de máis ou de menos. Escribe os saltos un a un: {seq}.",
                        ),
                    ));
                }
            }
        }
        P::Add(a, b) => {
            let s = a + b;
            let chain = format!("{a} + {b} = {s}");
            let (oa, ob, ta, tb) = (a % 10, b % 10, a / 10, b / 10);
            let os = oa + ob;
            if os >= 10 {
                let msg = if ta > 0 && tb > 0 {
                    let (u, t) = (os % 10, ta + tb + 1);
                    l5!(
                        "{oa} + {ob} = {os}: write {u} and carry 1 ten. Then {ta} + {tb} + 1 = {t} tens, so {a} + {b} = {s}.",
                        "{oa} + {ob} = {os}: escribe {u} y te llevas 1 decena. Después, {ta} + {tb} + 1 = {t} decenas, así que {a} + {b} = {s}.",
                        "{oa} + {ob} = {os}: idatzi {u} eta eraman hamarreko 1. Gero, {ta} + {tb} + 1 = {t} hamarreko; beraz, {a} + {b} = {s}.",
                        "{oa} + {ob} = {os}: escriu {u} i te n’emportes 1 desena. Després, {ta} + {tb} + 1 = {t} desenes; per tant, {a} + {b} = {s}.",
                        "{oa} + {ob} = {os}: escribe {u} e levas 1 decena. Despois, {ta} + {tb} + 1 = {t} decenas; polo tanto, {a} + {b} = {s}.",
                    )
                } else if os == 10 {
                    l5!(
                        "{oa} + {ob} makes 10: you forgot the ten. {chain}.",
                        "{oa} + {ob} son 10: se te ha olvidado la decena. {chain}.",
                        "{oa} + {ob} 10 dira: hamarrekoa ahaztu zaizu. {chain}.",
                        "{oa} + {ob} fan 10: t’has deixat la desena. {chain}.",
                        "{oa} + {ob} son 10: esqueciches a decena. {chain}.",
                    )
                } else {
                    l5!(
                        "{oa} + {ob} = {os}, more than 10: you forgot the ten. {chain}.",
                        "{oa} + {ob} = {os}, más de 10: se te ha olvidado la decena. {chain}.",
                        "{oa} + {ob} = {os}, 10 baino gehiago: hamarrekoa ahaztu zaizu. {chain}.",
                        "{oa} + {ob} = {os}, més de 10: t’has deixat la desena. {chain}.",
                        "{oa} + {ob} = {os}, máis de 10: esqueciches a decena. {chain}.",
                    )
                };
                out.push(Cand::int("forgot_carry", s - 10, msg));
                if ta + tb > 0 {
                    let u = os - 10;
                    out.push(Cand::int(
                        "carry_written",
                        (ta + tb) * 100 + os,
                        l5!(
                            "{oa} + {ob} = {os} = 10 + {u}: write only {u} and carry the ten to the tens. {chain}.",
                            "{oa} + {ob} = {os} = 10 + {u}: escribe solo {u} y lleva la decena a las decenas. {chain}.",
                            "{oa} + {ob} = {os} = 10 + {u}: idatzi {u} bakarrik, eta eraman hamarrekoa hamarrekoetara. {chain}.",
                            "{oa} + {ob} = {os} = 10 + {u}: escriu només {u} i passa la desena a les desenes. {chain}.",
                            "{oa} + {ob} = {os} = 10 + {u}: escribe só {u} e leva a decena ás decenas. {chain}.",
                        ),
                    ));
                }
            }
            let (big, small) = (a.max(b), a.min(b));
            out.push(Cand::int(
                "wrong_operation",
                big - small,
                wrong_op(
                    Op::Sub,
                    &format!("{big} − {small} = {}", big - small),
                    "+",
                    &chain,
                ),
            ));
            slips(out, s, &chain);
        }
        P::Sub(a, b) => {
            let d = a - b;
            let chain = format!("{a} − {b} = {d}");
            let (oa, ob, ta, tb) = (a % 10, b % 10, a / 10, b / 10);
            if ob > oa {
                let k = ob - oa;
                if ta == 1 && tb == 0 {
                    if oa > 0 {
                        out.push(Cand::int(
                            "smaller_from_larger",
                            10 + k,
                            l5!(
                                "In {a} − {b} you can't swap the ones ({ob} − {oa}). Take {b} away from the whole {a}: {a} − {oa} = 10, and 10 − {k} = {d}.",
                                "En {a} − {b} no vale darle la vuelta a las unidades ({ob} − {oa}). Quita {b} a {a} entero: {a} − {oa} = 10, y 10 − {k} = {d}.",
                                "{a} − {b} eragiketan ezin dira unitateak trukatu ({ob} − {oa}). Kendu {b} {a} osoari: {a} − {oa} = 10, eta 10 − {k} = {d}.",
                                "A {a} − {b} no val girar les unitats ({ob} − {oa}). Treu {b} a tot el {a}: {a} − {oa} = 10, i 10 − {k} = {d}.",
                                "En {a} − {b} non vale darlle a volta ás unidades ({ob} − {oa}). Quítalle {b} a todo o {a}: {a} − {oa} = 10, e 10 − {k} = {d}.",
                            ),
                        ));
                    }
                } else {
                    let (x, y, t1, o10) = (oa + 10 - ob, ta - 1 - tb, ta - 1, oa + 10);
                    out.push(Cand::int(
                        "smaller_from_larger",
                        (ta - tb) * 10 + k,
                        l5!(
                            "In the ones you can't do {oa} − {ob}, and you can't swap them ({ob} − {oa}). Borrow 1 ten: {o10} − {ob} = {x}, and the tens go down: {t1} − {tb} = {y}. So {a} − {b} = {d}.",
                            "En las unidades no se puede hacer {oa} − {ob}, y no vale darle la vuelta ({ob} − {oa}). Pide 1 decena: {o10} − {ob} = {x}, y las decenas bajan: {t1} − {tb} = {y}. Así que {a} − {b} = {d}.",
                            "Unitateetan ezin da {oa} − {ob} egin, eta ezin dira trukatu ({ob} − {oa}). Hartu hamarreko 1 maileguan: {o10} − {ob} = {x}, eta hamarrekoak bat jaisten dira: {t1} − {tb} = {y}. Beraz, {a} − {b} = {d}.",
                            "A les unitats no es pot fer {oa} − {ob}, i no val girar-ho ({ob} − {oa}). Demana 1 desena: {o10} − {ob} = {x}, i les desenes baixen: {t1} − {tb} = {y}. Per tant, {a} − {b} = {d}.",
                            "Nas unidades non se pode facer {oa} − {ob}, e non vale darlle a volta ({ob} − {oa}). Pide 1 decena: {o10} − {ob} = {x}, e as decenas baixan: {t1} − {tb} = {y}. Polo tanto, {a} − {b} = {d}.",
                        ),
                    ));
                    let y = ta - 1 - tb;
                    out.push(Cand::int(
                        "forgot_borrow",
                        d + 10,
                        l5!(
                            "You borrowed a ten for the ones but did not take it from the tens: {ta} − 1 − {tb} = {y}. So {a} − {b} = {d}.",
                            "Has pedido una decena para las unidades, pero no se la has quitado a las decenas: {ta} − 1 − {tb} = {y}. Así que {a} − {b} = {d}.",
                            "Hamarreko bat hartu duzu unitateetarako, baina ez diozu hamarrekoei kendu: {ta} − 1 − {tb} = {y}. Beraz, {a} − {b} = {d}.",
                            "Has demanat una desena per a les unitats, però no l’has treta de les desenes: {ta} − 1 − {tb} = {y}. Per tant, {a} − {b} = {d}.",
                            "Pediches unha decena para as unidades, pero non lla quitaches ás decenas: {ta} − 1 − {tb} = {y}. Polo tanto, {a} − {b} = {d}.",
                        ),
                    ));
                }
            }
            out.push(Cand::int(
                "wrong_operation",
                a + b,
                wrong_op(Op::Add, &format!("{a} + {b} = {}", a + b), "−", &chain),
            ));
            slips(out, d, &chain);
        }
        P::Missing { form, x, y } => {
            // (answer, opposite mistake, right chain, check, wrong chain, what was done)
            let (ans, wrong, right, check) = match form {
                MissingForm::SecondAddend => (
                    y - x,
                    y + x,
                    format!("{y} − {x} = {}", y - x),
                    format!("{x} + {} = {y}", y - x),
                ),
                MissingForm::FirstAddend => (
                    y - x,
                    y + x,
                    format!("{y} − {x} = {}", y - x),
                    format!("{} + {x} = {y}", y - x),
                ),
                MissingForm::Subtrahend => (
                    x - y,
                    x + y,
                    format!("{x} − {y} = {}", x - y),
                    format!("{x} − {} = {y}", x - y),
                ),
                MissingForm::Minuend => (
                    x + y,
                    y - x,
                    format!("{y} + {x} = {}", x + y),
                    format!("{} − {x} = {y}", x + y),
                ),
            };
            let (did, wchain) = match form {
                MissingForm::Minuend => (
                    [
                        "You subtracted",
                        "Has restado",
                        "Kendu egin duzu",
                        "Has restat",
                        "Restaches",
                    ],
                    format!("{y} − {x} = {wrong}"),
                ),
                MissingForm::Subtrahend => (
                    [
                        "You added",
                        "Has sumado",
                        "Batu egin duzu",
                        "Has sumat",
                        "Sumaches",
                    ],
                    format!("{x} + {y} = {wrong}"),
                ),
                _ => (
                    [
                        "You added",
                        "Has sumado",
                        "Batu egin duzu",
                        "Has sumat",
                        "Sumaches",
                    ],
                    format!("{y} + {x} = {wrong}"),
                ),
            };
            let (den, des, deu, dca, dgl) = (did[0], did[1], did[2], did[3], did[4]);
            // 10 − ? = 5: the working and the check are the same equation (10 − 5 = 5); say
            // it once (cycle 16).
            let same = right == check;
            if wrong >= 0 {
                out.push(Cand::int(
                    "wrong_operation",
                    wrong,
                    if same {
                        l5!(
                            "{den} ({wchain}). To find the missing number: {right}.",
                            "{des} ({wchain}). Para encontrar el número que falta: {right}.",
                            "{deu} ({wchain}). Falta den zenbakia aurkitzeko: {right}.",
                            "{dca} ({wchain}). Per trobar el nombre que falta: {right}.",
                            "{dgl} ({wchain}). Para atopar o número que falta: {right}.",
                        )
                    } else {
                        l5!(
                            "{den} ({wchain}). To find the missing number: {right}. Check: {check}.",
                            "{des} ({wchain}). Para encontrar el número que falta: {right}. Comprueba: {check}.",
                            "{deu} ({wchain}). Falta den zenbakia aurkitzeko: {right}. Egiaztatu: {check}.",
                            "{dca} ({wchain}). Per trobar el nombre que falta: {right}. Comprova-ho: {check}.",
                            "{dgl} ({wchain}). Para atopar o número que falta: {right}. Compróbao: {check}.",
                        )
                    },
                ));
            }
            let chain = if same {
                right.clone()
            } else {
                format!("{right}; {check}")
            };
            for d in [1, -1] {
                out.push(Cand::int("off_by_one", ans + d, off_by_one(&chain)));
            }
        }
        P::Mul(a, b) => {
            let p = a * b;
            let chain = if key == "multiply_one_digit" {
                multiply_expl(*a, *b)
            } else {
                format!("{a} × {b} = {p}")
            };
            if key == "multiply_one_digit" && *a >= 10 {
                mul_column_cands(*a, *b, &chain, out);
            }
            // Adding instead of multiplying is the likelier slip (4 × 2 answered 6).
            out.push(Cand::int(
                "wrong_operation",
                a + b,
                wrong_op(Op::Add, &format!("{a} + {b} = {}", a + b), "×", &chain),
            ));
            // One group too many / too few, for either factor: "y groups of x". Only when the
            // number of groups is small (a times-table count); "one 3 too few" in 3 × 46 is no
            // help.
            for (x, y) in [(*a, *b), (*b, *a)] {
                if x < 2 || y > 12 {
                    continue;
                }
                let (up, down) = (y + 1, y - 1);
                let (gu, gd) = (x * up, x * down);
                out.push(Cand::int(
                    "times_off_by_one",
                    gu,
                    l5!(
                        "{gu} is {x} × {up}: one {x} too many. {a} × {b} = {p}.",
                        "{gu} es {x} × {up}: un {x} de más. {a} × {b} = {p}.",
                        "{gu} = {x} × {up}: {x} bat gehiegi. {a} × {b} = {p}.",
                        "{gu} és {x} × {up}: un {x} de més. {a} × {b} = {p}.",
                        "{gu} é {x} × {up}: un {x} de máis. {a} × {b} = {p}.",
                    ),
                ));
                if down >= 1 {
                    out.push(Cand::int(
                        "times_off_by_one",
                        gd,
                        l5!(
                            "{gd} is {x} × {down}: one {x} too few. {a} × {b} = {p}.",
                            "{gd} es {x} × {down}: un {x} de menos. {a} × {b} = {p}.",
                            "{gd} = {x} × {down}: {x} bat gutxiegi. {a} × {b} = {p}.",
                            "{gd} és {x} × {down}: un {x} de menys. {a} × {b} = {p}.",
                            "{gd} é {x} × {down}: un {x} de menos. {a} × {b} = {p}.",
                        ),
                    ));
                }
            }
            slips(out, p, &chain);
        }
        P::Div(a, d) => {
            let q = a / d;
            let chain = format!("{a} ÷ {d} = {q}");
            out.push(Cand::int(
                "wrong_operation",
                a * d,
                wrong_op(
                    Op::Mul,
                    &format!("{a} × {d} = {}", a * d),
                    "÷",
                    &format!("{chain}, {q} × {d} = {a}"),
                ),
            ));
            if a > d {
                out.push(Cand::int(
                    "wrong_operation",
                    a - d,
                    wrong_op(
                        Op::Sub,
                        &format!("{a} − {d} = {}", a - d),
                        "÷",
                        &format!("{chain}, {q} × {d} = {a}"),
                    ),
                ));
            }
            for g in [q + 1, q - 1] {
                let x = g * d;
                out.push(Cand::int(
                    "off_by_one",
                    g,
                    l5!(
                        "Check with a multiplication: {g} × {d} = {x}, not {a}. {q} × {d} = {a}, so {chain}.",
                        "Compruébalo con una multiplicación: {g} × {d} = {x}, no {a}. {q} × {d} = {a}, así que {chain}.",
                        "Egiaztatu biderketa batekin: {g} × {d} = {x}, ez {a}. {q} × {d} = {a}; beraz, {chain}.",
                        "Comprova-ho amb una multiplicació: {g} × {d} = {x}, no {a}. {q} × {d} = {a}; per tant, {chain}.",
                        "Compróbao cunha multiplicación: {g} × {d} = {x}, non {a}. {q} × {d} = {a}; polo tanto, {chain}.",
                    ),
                ));
            }
        }
        P::DivRem { a, d, remainder } => {
            let (q, r) = (a / d, a % d);
            let eq = format!("{a} = {d} × {q} + {r}");
            if *remainder {
                out.push(Cand::int(
                    "remainder_quotient_swapped",
                    q,
                    l5!(
                        "{q} is the quotient (how many times {d} fits). The remainder is what is left over: {eq}, so the remainder is {r}.",
                        "{q} es el cociente (las veces que cabe {d}). El resto es lo que sobra: {eq}, así que el resto es {r}.",
                        "{q} zatidura da ({d} zenbat aldiz sartzen den). Hondarra soberan geratzen dena da: {eq}; beraz, hondarra {r} da.",
                        "{q} és el quocient (les vegades que hi cap el {d}). El residu és el que sobra: {eq}; per tant, el residu és {r}.",
                        "{q} é o cociente (as veces que cabe o {d}). O resto é o que sobra: {eq}; polo tanto, o resto é {r}.",
                    ),
                ));
                if let Some(g) = given.int().filter(|g| *g >= *d) {
                    out.push(Cand::int(
                        "remainder_too_big",
                        g,
                        l5!(
                            "A remainder must be smaller than the divisor, {d}. If {g} were left, {d} would still fit again: {eq}.",
                            "El resto tiene que ser menor que el divisor, {d}. Si sobraran {g}, todavía cabría otro {d}: {eq}.",
                            "Hondarrak zatitzailea ({d}) baino txikiagoa izan behar du. {g} soberan geratuko balira, {d} beste behin sartuko litzateke: {eq}.",
                            "El residu ha de ser més petit que el divisor, {d}. Si en sobressin {g}, encara hi cabria un altre {d}: {eq}.",
                            "O resto ten que ser menor ca o divisor, {d}. Se sobrasen {g}, aínda cabería outro {d}: {eq}.",
                        ),
                    ));
                }
            } else {
                out.push(Cand::int(
                    "remainder_quotient_swapped",
                    r,
                    l5!(
                        "{r} is the remainder (what is left over). The quotient is how many times {d} fits in {a}: {eq}, so the quotient is {q}.",
                        "{r} es el resto (lo que sobra). El cociente es las veces que cabe {d} en {a}: {eq}, así que el cociente es {q}.",
                        "{r} hondarra da (soberan geratzen dena). Zatidura {d} zenbat aldiz sartzen den {a} zenbakian da: {eq}; beraz, zatidura {q} da.",
                        "{r} és el residu (el que sobra). El quocient és les vegades que el {d} cap a {a}: {eq}; per tant, el quocient és {q}.",
                        "{r} é o resto (o que sobra). O cociente é as veces que cabe o {d} en {a}: {eq}; polo tanto, o cociente é {q}.",
                    ),
                ));
                let (g, pg) = (q + 1, (q + 1) * d);
                out.push(Cand::int(
                    "off_by_one",
                    g,
                    l5!(
                        "{d} × {g} = {pg}, which is more than {a}. So the quotient is {q}: {eq}.",
                        "{d} × {g} = {pg}, que es más que {a}. Así que el cociente es {q}: {eq}.",
                        "{d} × {g} = {pg}, eta hori {a} baino gehiago da. Beraz, zatidura {q} da: {eq}.",
                        "{d} × {g} = {pg}, que és més que {a}. Per tant, el quocient és {q}: {eq}.",
                        "{d} × {g} = {pg}, que é máis ca {a}. Polo tanto, o cociente é {q}: {eq}.",
                    ),
                ));
                out.push(Cand::int(
                    "off_by_one",
                    q - 1,
                    l5!(
                        "{d} still fits once more: {eq}, and the remainder {r} is smaller than {d}.",
                        "Todavía cabe otro {d}: {eq}, y el resto, {r}, es menor que {d}.",
                        "{d} beste behin sartzen da oraindik: {eq}, eta hondarra ({r}) {d} baino txikiagoa da.",
                        "Encara hi cap un altre {d}: {eq}, i el residu, {r}, és més petit que {d}.",
                        "Aínda cabe outro {d}: {eq}, e o resto, {r}, é menor ca {d}.",
                    ),
                ));
            }
        }
        _ => {}
    }
}

/// Column mistakes in "a × b" with a ≥ 10: carries dropped, place value lost, only the ones
/// multiplied.
fn mul_column_cands(a: i64, b: i64, chain: &str, out: &mut Vec<Cand>) {
    let digits: Vec<i64> = a
        .to_string()
        .chars()
        .rev()
        .map(|c| c as i64 - '0' as i64)
        .collect();
    // Carries dropped: every column keeps only its last digit, except the leftmost.
    let mut no_carry = 0;
    let mut place = 1;
    for (i, d) in digits.iter().enumerate() {
        let prod = d * b;
        if i + 1 == digits.len() {
            no_carry += prod * place;
        } else {
            no_carry += (prod % 10) * place;
        }
        place *= 10;
    }
    let first_carry = digits[..digits.len() - 1]
        .iter()
        .copied()
        .find(|d| d * b >= 10);
    if let Some(d) = first_carry {
        let (x, u, c) = (d * b, (d * b) % 10, (d * b) / 10);
        out.push(Cand::int(
            "forgot_carry",
            no_carry,
            l5!(
                "{d} × {b} = {x}: write {u} and carry {c} to the next column; don't forget to add it. {chain}.",
                "{d} × {b} = {x}: escribe {u} y llevas {c} a la columna siguiente; no olvides sumarlo. {chain}.",
                "{d} × {b} = {x}: idatzi {u} eta eraman {c} hurrengo zutabera; ez ahaztu hura batzea. {chain}.",
                "{d} × {b} = {x}: escriu {u} i te n’emportes {c} a la columna següent; no oblidis sumar-les. {chain}.",
                "{d} × {b} = {x}: escribe {u} e levas {c} á columna seguinte; non esquezas sumalo. {chain}.",
            ),
        ));
    }
    // Place value lost: digit products added as if they were all ones.
    let lost: i64 = digits.iter().map(|d| d * b).sum();
    let lead = digits[digits.len() - 1];
    let lead_val = lead * 10i64.pow(digits.len() as u32 - 1);
    out.push(Cand::int(
        "partial_product",
        lost,
        l5!(
            "Don't forget the place value: in {a}, the {lead} is worth {lead_val}. {chain}.",
            "No olvides el valor de posición: en {a}, el {lead} vale {lead_val}. {chain}.",
            "Ez ahaztu posizio-balioa: {a} zenbakian, {lead} zifrak {lead_val} balio du. {chain}.",
            "No oblidis el valor de posició: a {a}, el {lead} val {lead_val}. {chain}.",
            "Non esquezas o valor de posición: en {a}, o {lead} vale {lead_val}. {chain}.",
        ),
    ));
    // Only the ones multiplied.
    let o = a % 10;
    let ca = cde(a);
    out.push(Cand::int(
        "partial_product",
        a - o + o * b,
        l5!(
            "You multiplied only the ones. Every part of {a} must be multiplied by {b}: {chain}.",
            "Solo has multiplicado las unidades. Hay que multiplicar por {b} cada parte de {a}: {chain}.",
            "Unitateak bakarrik biderkatu dituzu. {a} zenbakiaren zati guztiak biderkatu behar dira: {chain}.",
            "Només has multiplicat les unitats. Cal multiplicar per {b} cada part {ca}: {chain}.",
            "Só multiplicaches as unidades. Hai que multiplicar por {b} cada parte de {a}: {chain}.",
        ),
    ));
}

/// First letter in upper case (sentence start).
fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
