//! Heuristics for world 4: fractions and decimals.

use super::problem::{decimal, gcd, q, sign_of, Num, Problem};
use super::{decimal_place, ds, eval, inverted, l5, rs, wrong_op, Cand, Given, Op};

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b).max(1) * b
}

fn fr(a: i64, b: i64) -> String {
    format!("{a}/{b}")
}

/// "3/4 = 0.75" style chain for writing n/d as a decimal (like the practice explanation).
fn dec_chain(num: i64, d: i64) -> String {
    let dec = decimal(q(num, d)).unwrap_or_default();
    if [10, 100, 1000].contains(&d) {
        return format!("{num} ÷ {d} = {dec}");
    }
    let g = gcd(num, d).max(1);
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
    chain
}

/// "a/b op c/d = A/l op C/l = s/l (= reduced)".
fn op_chain(a: i64, b: i64, c: i64, d: i64, sub: bool) -> String {
    let op = if sub { "\u{2212}" } else { "+" };
    let l = lcm(b, d);
    let (aa, cc) = (a * l / b, c * l / d);
    let s = if sub { aa - cc } else { aa + cc };
    let mut chain = if b == d {
        format!("{a}/{b} {op} {c}/{d} = {s}/{l}")
    } else {
        format!("{a}/{b} {op} {c}/{d} = {aa}/{l} {op} {cc}/{l} = {s}/{l}")
    };
    let red = rs(q(s, l));
    if red != fr(s, l) {
        chain.push_str(&format!(" = {red}"));
    }
    chain
}

pub(super) fn candidates(p: &Problem, given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    let _ = given;
    match p {
        P::Shape { k, d, unshaded } => {
            let m = if *unshaded { d - k } else { *k };
            let o = d - m;
            out.push(Cand::num(
                "fraction_inverted",
                q(*d, m.max(1)),
                l5!(
                    "Numerator and denominator are swapped. The denominator (bottom) is the number of equal parts, {d}; the numerator (top) is the parts you count, {m}: {m}/{d}.",
                    "Has cambiado el numerador y el denominador. El denominador (abajo) es el número de partes iguales, {d}; el numerador (arriba), las partes que cuentas, {m}: {m}/{d}.",
                    "Zenbakitzailea eta izendatzailea trukatu dituzu. Izendatzailea (behean) zati berdinen kopurua da, {d}; zenbakitzailea (goian), zenbatzen dituzun zatiak, {m}: {m}/{d}.",
                    "Has canviat el numerador i el denominador. El denominador (a baix) és el nombre de parts iguals, {d}; el numerador (a dalt), les parts que comptes, {m}: {m}/{d}.",
                    "Cambiaches o numerador e o denominador. O denominador (abaixo) é o número de partes iguais, {d}; o numerador (arriba), as partes que contas, {m}: {m}/{d}.",
                ),
            ));
            let g = fr(o, *d);
            let cd = super::cde(*d);
            let msg = if *unshaded {
                l5!(
                    "{g} counts the shaded parts. The question asks for the parts that are NOT shaded: {m} of {d} → {m}/{d}.",
                    "{g} cuenta las partes coloreadas. Se piden las que NO están coloreadas: {m} de {d} → {m}/{d}.",
                    "{g} zatikian koloreztatutako zatiak zenbatu dituzu. Koloreztatu GABEKOAK eskatzen dira: {d} zatitatik {m} → {m}/{d}.",
                    "{g} compta les parts pintades. Es demanen les que NO estan pintades: {m} {cd} → {m}/{d}.",
                    "{g} conta as partes coloreadas. Pídense as que NON están coloreadas: {m} de {d} → {m}/{d}.",
                )
            } else {
                l5!(
                    "{g} counts the white parts. The question asks for the shaded parts: {m} of {d} → {m}/{d}.",
                    "{g} cuenta las partes blancas. Se piden las coloreadas: {m} de {d} → {m}/{d}.",
                    "{g} zatikian zati zuriak zenbatu dituzu. Koloreztatutakoak eskatzen dira: {d} zatitatik {m} → {m}/{d}.",
                    "{g} compta les parts blanques. Es demanen les pintades: {m} {cd} → {m}/{d}.",
                    "{g} conta as partes brancas. Pídense as coloreadas: {m} de {d} → {m}/{d}.",
                )
            };
            out.push(Cand::num("shaded_unshaded_swapped", q(o, *d), msg));
            if o > 0 {
                out.push(Cand::num(
                    "part_over_part",
                    q(m, o),
                    l5!(
                        "The denominator must be the total number of parts ({d}), not only the other parts ({o}): {m}/{d}.",
                        "El denominador es el total de partes ({d}), no solo las otras ({o}): {m}/{d}.",
                        "Izendatzailea zati guztien kopurua da ({d}), ez gainerako zatiena bakarrik ({o}): {m}/{d}.",
                        "El denominador és el total de parts ({d}), no només les altres ({o}): {m}/{d}.",
                        "O denominador é o total de partes ({d}), non só as outras ({o}): {m}/{d}.",
                    ),
                ));
            }
        }
        P::Equiv { ln, ld, rn, rd } => {
            // Known pair (from → to) and the term to transform (x → ans).
            let (from, to, x) = match (rn, rd) {
                (None, Some(rd)) => (*ld, *rd, *ln),
                (Some(rn), None) => (*ln, *rn, *ld),
                _ => return,
            };
            let Some(ans) = p.answer().and_then(|a| a.value()) else {
                return;
            };
            let ans = rs(ans);
            if to > from && from > 0 && to % from == 0 {
                let (k, diff) = (to / from, to - from);
                out.push(Cand::int(
                    "added_instead_of_multiplying",
                    x + diff,
                    l5!(
                        "You added {diff} because {from} + {diff} = {to}. But equivalent fractions multiply: {from} × {k} = {to}, so {x} × {k} = {ans}.",
                        "Has sumado {diff} porque {from} + {diff} = {to}. Pero en las fracciones equivalentes se multiplica: {from} × {k} = {to}, así que {x} × {k} = {ans}.",
                        "{diff} batu duzu, {from} + {diff} = {to} delako. Baina zatiki baliokideetan biderkatu egiten da: {from} × {k} = {to}; beraz, {x} × {k} = {ans}.",
                        "Has sumat {diff} perquè {from} + {diff} = {to}. Però a les fraccions equivalents es multiplica: {from} × {k} = {to}; per tant, {x} × {k} = {ans}.",
                        "Sumaches {diff} porque {from} + {diff} = {to}. Pero nas fraccións equivalentes multiplícase: {from} × {k} = {to}; polo tanto, {x} × {k} = {ans}.",
                    ),
                ));
            } else if from > to && to > 0 && from % to == 0 {
                let (k, diff) = (from / to, from - to);
                if x - diff > 0 {
                    out.push(Cand::int(
                        "added_instead_of_multiplying",
                        x - diff,
                        l5!(
                            "You subtracted {diff} because {from} − {diff} = {to}. But equivalent fractions divide: {from} ÷ {k} = {to}, so {x} ÷ {k} = {ans}.",
                            "Has restado {diff} porque {from} − {diff} = {to}. Pero en las fracciones equivalentes se divide: {from} ÷ {k} = {to}, así que {x} ÷ {k} = {ans}.",
                            "{diff} kendu duzu, {from} − {diff} = {to} delako. Baina zatiki baliokideetan zatitu egiten da: {from} ÷ {k} = {to}; beraz, {x} ÷ {k} = {ans}.",
                            "Has restat {diff} perquè {from} − {diff} = {to}. Però a les fraccions equivalents es divideix: {from} ÷ {k} = {to}; per tant, {x} ÷ {k} = {ans}.",
                            "Restaches {diff} porque {from} − {diff} = {to}. Pero nas fraccións equivalentes divídese: {from} ÷ {k} = {to}; polo tanto, {x} ÷ {k} = {ans}.",
                        ),
                    ));
                }
            }
        }
        P::Simplify(a, b) => {
            let g = gcd(*a, *b).max(1);
            let (pn, pd) = (a / g, b / g);
            let chain = format!("{a} ÷ {g} = {pn}, {b} ÷ {g} = {pd} → {pn}/{pd}");
            out.push(Cand::num(
                "fraction_inverted",
                q(pd, pn.max(1)),
                inverted(&chain),
            ));
            let msg = l5!(
                "You changed only one of them. Divide the numerator AND the denominator by the same number ({g}): {chain}.",
                "Solo has cambiado uno de los dos. Hay que dividir el numerador Y el denominador entre el mismo número ({g}): {chain}.",
                "Bietako bat bakarrik aldatu duzu. Zenbakitzailea ETA izendatzailea zenbaki beraz zatitu behar dira ({g}): {chain}.",
                "Només n’has canviat un dels dos. Cal dividir el numerador I el denominador entre el mateix nombre ({g}): {chain}.",
                "Só cambiaches un dos dous. Hai que dividir o numerador E o denominador entre o mesmo número ({g}): {chain}.",
            );
            out.push(Cand::num("divided_one_term", q(pn, *b), msg.clone()));
            out.push(Cand::num("divided_one_term", q(*a, pd), msg));
        }
        P::Compare(Num::Frac(a, b), Num::Frac(c, d)) => {
            let (a, b, c, d) = (*a, *b, *c, *d);
            let s = sign_of(q(a, b), q(c, d));
            let res = format!("{a}/{b} {s} {c}/{d}");
            if a == c && b != d {
                out.push(Cand::text(
                    "bigger_denominator_bigger",
                    sign_of(eval::int(b), eval::int(d)),
                    l5!(
                        "Same numerator: the bigger the denominator, the smaller the parts. That is why {res}.",
                        "Mismo numerador: cuanto mayor es el denominador, más pequeñas son las partes. Por eso {res}.",
                        "Zenbakitzaile bera dute: zenbat eta izendatzaile handiagoa, orduan eta zati txikiagoak. Horregatik, {res}.",
                        "Mateix numerador: com més gran és el denominador, més petites són les parts. Per això {res}.",
                        "Mesmo numerador: canto maior é o denominador, máis pequenas son as partes. Por iso {res}.",
                    ),
                ));
            }
            if b != d && a != c {
                let l = lcm(b, d);
                // A fraction already over the common denominator is not "converted" (no
                // "8/15 = 8/15").
                let to_l = |x: i64, y: i64| {
                    if y == l {
                        format!("{x}/{y}")
                    } else {
                        format!("{x}/{y} = {}/{l}", x * l / y)
                    }
                };
                let conv = format!("{}, {}", to_l(a, b), to_l(c, d));
                out.push(Cand::text(
                    "compared_numerators_only",
                    sign_of(eval::int(a), eval::int(c)),
                    l5!(
                        "You compared only the numerators ({a} and {c}), but the denominators are different, so the parts are not the same size. With a common denominator: {conv} → {res}.",
                        "Has comparado solo los numeradores ({a} y {c}), pero los denominadores son distintos y las partes no son del mismo tamaño. Con un denominador común: {conv} → {res}.",
                        "Zenbakitzaileak bakarrik alderatu dituzu ({a} eta {c}), baina izendatzaileak desberdinak dira, eta zatiak ez dira tamaina berekoak. Izendatzaile komun batekin: {conv} → {res}.",
                        "Només has comparat els numeradors ({a} i {c}), però els denominadors són diferents i les parts no són de la mateixa mida. Amb un denominador comú: {conv} → {res}.",
                        "Comparaches só os numeradores ({a} e {c}), pero os denominadores son distintos e as partes non teñen o mesmo tamaño. Cun denominador común: {conv} → {res}.",
                    ),
                ));
            }
            if s != "=" {
                let rev = if s == "<" { ">" } else { "<" };
                out.push(Cand::text(
                    "sign_reversed",
                    rev,
                    l5!(
                        "The sign points the other way: {res}. The open side always faces the bigger fraction.",
                        "El signo va al revés: {res}. La parte abierta siempre mira a la fracción mayor.",
                        "Ikurra alderantziz dago: {res}. Alde irekia beti zatiki handienari begira dago.",
                        "El signe va al revés: {res}. La part oberta sempre mira cap a la fracció més gran.",
                        "O signo vai ao revés: {res}. A parte aberta sempre mira cara á fracción maior.",
                    ),
                ));
            }
        }
        P::FracOp { a, b, c, d, sub } => {
            let (a, b, c, d, sub) = (*a, *b, *c, *d, *sub);
            let chain = op_chain(a, b, c, d, sub);
            let (num, den) = if sub { (a - c, b - d) } else { (a + c, b + d) };
            let both = if b == d {
                l5!(
                    "The denominator stays the same: only the numerators are added (or subtracted): {chain}.",
                    "El denominador se mantiene: solo se suman (o restan) los numeradores: {chain}.",
                    "Izendatzailea ez da aldatzen: zenbakitzaileak bakarrik batzen (edo kentzen) dira: {chain}.",
                    "El denominador es manté: només se sumen (o resten) els numeradors: {chain}.",
                    "O denominador mantense: só se suman (ou restan) os numeradores: {chain}.",
                )
            } else {
                l5!(
                    "Denominators are not added or subtracted. First write both fractions with the same denominator, then work with the numerators: {chain}.",
                    "Los denominadores no se suman ni se restan. Primero escribe las dos fracciones con el mismo denominador y después opera con los numeradores: {chain}.",
                    "Izendatzaileak ez dira batzen, ezta kentzen ere. Lehenik, idatzi bi zatikiak izendatzaile berarekin, eta gero egin eragiketa zenbakitzaileekin: {chain}.",
                    "Els denominadors no se sumen ni es resten. Primer escriu les dues fraccions amb el mateix denominador i després opera amb els numeradors: {chain}.",
                    "Os denominadores non se suman nin se restan. Primeiro escribe as dúas fraccións co mesmo denominador e despois opera cos numeradores: {chain}.",
                )
            };
            if num > 0 && den > 0 {
                out.push(Cand::num(
                    "added_numerators_and_denominators",
                    q(num, den),
                    both.clone(),
                ));
            }
            if b == d && num > 0 && !sub {
                out.push(Cand::num(
                    "added_numerators_and_denominators",
                    q(num, 2 * b),
                    both,
                ));
            }
            if b != d && num > 0 {
                let msg = l5!(
                    "You worked with the numerators before the denominators were the same. Convert both fractions first: {chain}.",
                    "Has operado con los numeradores antes de igualar los denominadores. Primero convierte las dos fracciones: {chain}.",
                    "Zenbakitzaileekin eragiketa egin duzu izendatzaileak berdindu baino lehen. Lehenik, bihurtu bi zatikiak: {chain}.",
                    "Has operat amb els numeradors abans d’igualar els denominadors. Primer converteix les dues fraccions: {chain}.",
                    "Operaches cos numeradores antes de igualar os denominadores. Primeiro converte as dúas fraccións: {chain}.",
                );
                for den in [b, d, lcm(b, d)] {
                    out.push(Cand::num("no_common_denominator", q(num, den), msg.clone()));
                }
            }
            let other = if sub {
                eval::add(q(a, b), q(c, d))
            } else {
                eval::sub(q(a, b), q(c, d))
            };
            if let Some(o) = other.filter(|o| o.num > 0) {
                let (did, sign, wop) = if sub {
                    (Op::Add, "\u{2212}", "+")
                } else {
                    (Op::Sub, "+", "\u{2212}")
                };
                let wrong = format!("{a}/{b} {wop} {c}/{d} = {}", rs(o));
                out.push(Cand::num(
                    "wrong_operation",
                    o,
                    wrong_op(did, &wrong, sign, &chain),
                ));
            }
        }
        P::FracToDec(num, d) => {
            let (num, d) = (*num, *d);
            let chain = dec_chain(num, d);
            let ans = q(num, d);
            if let Some(v) = crate::answer::parse_number(&format!("{num}.{d}")) {
                out.push(Cand::num(
                    "fraction_bar_as_point",
                    v,
                    l5!(
                        "The fraction bar is not a decimal point: {num}/{d} means {num} ÷ {d}. {chain}.",
                        "La barra de fracción no es una coma decimal: {num}/{d} significa {num} ÷ {d}. {chain}.",
                        "Zatiki-marra ez da koma hamartarra: {num}/{d} idazteak {num} ÷ {d} esan nahi du. {chain}.",
                        "La ratlla de fracció no és una coma decimal: {num}/{d} vol dir {num} ÷ {d}. {chain}.",
                        "A barra de fracción non é unha coma decimal: {num}/{d} significa {num} ÷ {d}. {chain}.",
                    ),
                ));
            }
            for f in [eval::int(10), q(1, 10), eval::int(100), q(1, 100)] {
                if let Some(v) = eval::mul(ans, f) {
                    out.push(Cand::num("decimal_place", v, decimal_place(&chain)));
                }
            }
        }
        P::DecToFrac { raw, p10 } => {
            let (raw, p10) = (*raw, *p10);
            let dec = ds(q(raw, p10));
            let red = q(raw, p10);
            let mut chain = format!("{dec} = {raw}/{p10}");
            if red.den as i64 != p10 {
                chain.push_str(&format!(" = {}", rs(red)));
            }
            let msg = l5!(
                "The number of decimal places gives the denominator: 1 decimal place → 10, 2 → 100, 3 → 1000. {chain}.",
                "El número de decimales indica el denominador: 1 decimal → 10, 2 decimales → 100, 3 decimales → 1000. {chain}.",
                "Hamartar kopuruak adierazten du izendatzailea: hamartar 1 → 10, 2 hamartar → 100, 3 hamartar → 1000. {chain}.",
                "El nombre de decimals indica el denominador: 1 decimal → 10, 2 decimals → 100, 3 decimals → 1000. {chain}.",
                "O número de decimais indica o denominador: 1 decimal → 10, 2 decimais → 100, 3 decimais → 1000. {chain}.",
            );
            if p10 >= 100 {
                out.push(Cand::num(
                    "wrong_power_of_ten",
                    q(raw, p10 / 10),
                    msg.clone(),
                ));
            }
            out.push(Cand::num("wrong_power_of_ten", q(raw, p10 * 10), msg));
            if red.num > 0 {
                out.push(Cand::num(
                    "fraction_inverted",
                    q(red.den as i64, red.num as i64),
                    inverted(&chain),
                ));
            }
        }
        _ => {}
    }
}
