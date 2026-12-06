//! Heuristics for world 8: perimeter, area, circles, angles, Pythagoras and volume.

use super::geometry::{circle, sqrt_rounded};
use super::problem::Problem;
use super::{ds, l5, off_by_ten, rs, Cand, Given};
use crate::answer::Ratio;
use crate::figure::AngleKind;

const MINUS: &str = "\u{2212}";

fn q(n: i64, d: i64) -> Ratio {
    super::problem::q(n, d)
}

fn int(v: i64) -> Ratio {
    super::eval::int(v)
}

/// Value `3.14 × k` rounded, matched with the circle tolerance.
fn circle_cand(code: &'static str, k: i64, msg: crate::l10n::L10n) -> Cand {
    let (c, t) = circle(int(k));
    Cand::approx(code, c, t, msg)
}

/// `√n = 5` or `√n ≈ 7.2`.
fn root(n: i64) -> Option<String> {
    let (v, tol) = sqrt_rounded(n)?;
    Some(if tol.is_some() {
        format!("√{n} ≈ {}", ds(v))
    } else {
        format!("√{n} = {}", ds(v))
    })
}

pub(super) fn candidates(p: &Problem, _given: &Given, out: &mut Vec<Cand>) {
    use Problem as P;
    match p {
        P::RectPerimeter {
            w,
            h,
            square,
            lw,
            lh,
        } => {
            let (w, h) = (*w, *h);
            let pv = 2 * (w + h);
            let chain = if *square {
                format!("P = 4 × {w} = {pv}")
            } else {
                format!("P = 2 × ({w} + {h}) = {pv}")
            };
            let area = w * h;
            out.push(Cand::int(
                "perimeter_area_confused",
                area,
                l5!(
                    "{area} is the area (the inside). The perimeter is the length all around: {chain}.",
                    "{area} es el área (el interior). El perímetro es la longitud de todo el contorno: {chain}.",
                    "{area} azalera da (barrualdea). Perimetroa inguru osoaren luzera da: {chain}.",
                    "{area} és l’àrea (l’interior). El perímetre és la longitud de tot el contorn: {chain}.",
                    "{area} é a área (o interior). O perímetro é a lonxitude de todo o contorno: {chain}.",
                ),
            ));
            let two = w + h;
            out.push(Cand::int(
                "two_sides_only",
                two,
                l5!(
                    "{two} is only two of the four sides. Add all four: {chain}.",
                    "{two} son solo dos de los cuatro lados. Suma los cuatro: {chain}.",
                    "{two} lau aldeetatik bi baino ez dira. Batu laurak: {chain}.",
                    "{two} són només dos dels quatre costats. Suma’ls tots quatre: {chain}.",
                    "{two} son só dous dos catro lados. Suma os catro: {chain}.",
                ),
            ));
            if *lw != int(w) || *lh != int(h) {
                let wrong = super::eval::add(*lw, *lh).and_then(|s| super::eval::mul(s, int(2)));
                let (a, b) = (ds(*lw), ds(*lh));
                let msg = l5!(
                    "The sides use different units ({a} and {b}). Change them to cm first: {chain}.",
                    "Los lados usan unidades distintas ({a} y {b}). Pásalos primero a cm: {chain}.",
                    "Aldeek unitate desberdinak dituzte ({a} eta {b}). Lehenik, pasatu cm-tara: {chain}.",
                    "Els costats fan servir unitats diferents ({a} i {b}). Primer passa’ls a cm: {chain}.",
                    "Os lados usan unidades distintas ({a} e {b}). Pásaos primeiro a cm: {chain}.",
                );
                if let Some(v) = wrong {
                    out.push(Cand::num("unit_confusion", v, msg.clone()));
                }
                // "1.2 m" read as 12 cm.
                if lw.den == 10 {
                    out.push(Cand::int("unit_confusion", 2 * (lw.num as i64 + h), msg));
                }
            }
            perimeter_slips(pv, &chain, out);
        }
        P::TriPerimeter(s) => {
            let pv: i64 = s.iter().sum();
            let chain = format!("P = {} + {} + {} = {pv}", s[0], s[1], s[2]);
            perimeter_slips(pv, &chain, out);
        }
        P::LPerimeter { w, h, cw, ch } => {
            let (w, h, cw, ch) = (*w, *h, *cw, *ch);
            let (top, right) = (w - cw, h - ch);
            let pv = 2 * (w + h);
            let chain = format!(
                "{w} {MINUS} {cw} = {top}, {h} {MINUS} {ch} = {right}, P = {w} + {right} + {cw} + {ch} + {top} + {h} = {pv}"
            );
            let msg = l5!(
                "Every side counts, also the two without a number: {chain}.",
                "Cuentan todos los lados, también los dos que no tienen número: {chain}.",
                "Alde guztiak kontatzen dira, baita zenbakirik ez duten biak ere: {chain}.",
                "Compten tots els costats, també els dos que no tenen nombre: {chain}.",
                "Contan todos os lados, tamén os dous que non teñen número: {chain}.",
            );
            out.push(Cand::int("missing_sides", w + h + cw + ch, msg.clone()));
            out.push(Cand::int("missing_sides", pv - cw - ch, msg));
            let area = w * h - cw * ch;
            out.push(Cand::int(
                "perimeter_area_confused",
                area,
                l5!(
                    "{area} is the area (the inside). The perimeter is the length all around: {chain}.",
                    "{area} es el área (el interior). El perímetro es la longitud de todo el contorno: {chain}.",
                    "{area} azalera da (barrualdea). Perimetroa inguru osoaren luzera da: {chain}.",
                    "{area} és l’àrea (l’interior). El perímetre és la longitud de tot el contorn: {chain}.",
                    "{area} é a área (o interior). O perímetro é a lonxitude de todo o contorno: {chain}.",
                ),
            ));
            perimeter_slips(pv, &chain, out);
        }
        P::RectArea { w, h, square } => {
            let (w, h) = (*w, *h);
            let a = w * h;
            let chain = format!("A = {w} × {h} = {a}");
            let per = 2 * (w + h);
            out.push(Cand::int(
                "perimeter_area_confused",
                per,
                l5!(
                    "{per} is the perimeter (the length around). The area is the inside: {chain}.",
                    "{per} es el perímetro (el contorno). El área es el interior: {chain}.",
                    "{per} perimetroa da (ingurua). Azalera barrualdea da: {chain}.",
                    "{per} és el perímetre (el contorn). L’àrea és l’interior: {chain}.",
                    "{per} é o perímetro (o contorno). A área é o interior: {chain}.",
                ),
            ));
            let sum = w + h;
            let msg = if *square {
                l5!(
                    "The area of a square is side × side, not side + side: {chain}.",
                    "El área de un cuadrado es lado × lado, no lado + lado: {chain}.",
                    "Karratu baten azalera aldea × aldea da, ez aldea + aldea: {chain}.",
                    "L’àrea d’un quadrat és costat × costat, no costat + costat: {chain}.",
                    "A área dun cadrado é lado × lado, non lado + lado: {chain}.",
                )
            } else {
                l5!(
                    "The area is length × width, not length + width: {chain}.",
                    "El área es largo × ancho, no largo + ancho: {chain}.",
                    "Azalera luzera × zabalera da, ez luzera + zabalera: {chain}.",
                    "L’àrea és llargada × amplada, no llargada + amplada: {chain}.",
                    "A área é longo × ancho, non longo + ancho: {chain}.",
                )
            };
            out.push(Cand::int("wrong_operation", sum, msg));
        }
        P::TriArea {
            base,
            height,
            slant,
        } => {
            let (b, h) = (*base, *height);
            let a = q(b * h, 2);
            let chain = format!("A = {b} × {h} ÷ 2 = {}", rs(a));
            let full = b * h;
            out.push(Cand::int(
                "forgot_to_halve",
                full,
                l5!(
                    "{b} × {h} = {full} is the whole rectangle; the triangle is half of it: {chain}.",
                    "{b} × {h} = {full} es el rectángulo entero; el triángulo es la mitad: {chain}.",
                    "{b} × {h} = {full} laukizuzen osoa da; triangelua horren erdia da: {chain}.",
                    "{b} × {h} = {full} és el rectangle sencer; el triangle n’és la meitat: {chain}.",
                    "{b} × {h} = {full} é o rectángulo enteiro; o triángulo é a metade: {chain}.",
                ),
            ));
            if let Some(s) = slant.filter(|s| *s != h) {
                out.push(Cand::num(
                    "used_slant_side",
                    q(b * s, 2),
                    l5!(
                        "{s} is a slanted side. The height meets the base at a right angle: {chain}.",
                        "{s} es un lado inclinado. La altura forma un ángulo recto con la base: {chain}.",
                        "{s} alde etzana da. Altuerak angelu zuzena osatzen du oinarriarekin: {chain}.",
                        "{s} és un costat inclinat. L’altura forma un angle recte amb la base: {chain}.",
                        "{s} é un lado inclinado. A altura forma un ángulo recto coa base: {chain}.",
                    ),
                ));
            }
        }
        P::LArea { w, h, cw, ch } => {
            let (w, h, cw, ch) = (*w, *h, *cw, *ch);
            let (big, cut) = (w * h, cw * ch);
            let a = big - cut;
            let chain = format!("A = {w} × {h} {MINUS} {cw} × {ch} = {big} {MINUS} {cut} = {a}");
            let msg = l5!(
                "The corner of {cw} × {ch} is missing, so subtract it: {chain}.",
                "Falta la esquina de {cw} × {ch}, así que réstala: {chain}.",
                "{cw} × {ch} izkina falta da; beraz, kendu egin behar da: {chain}.",
                "Falta la cantonada de {cw} × {ch}; per tant, resta-la: {chain}.",
                "Falta a esquina de {cw} × {ch}; polo tanto, réstaa: {chain}.",
            );
            out.push(Cand::int("forgot_cut_out", big, msg.clone()));
            out.push(Cand::int("forgot_cut_out", big + cut, msg));
            let per = 2 * (w + h);
            out.push(Cand::int(
                "perimeter_area_confused",
                per,
                l5!(
                    "{per} is the perimeter (the length around). The area is the inside: {chain}.",
                    "{per} es el perímetro (el contorno). El área es el interior: {chain}.",
                    "{per} perimetroa da (ingurua). Azalera barrualdea da: {chain}.",
                    "{per} és el perímetre (el contorn). L’àrea és l’interior: {chain}.",
                    "{per} é o perímetro (o contorno). A área é o interior: {chain}.",
                ),
            ));
        }
        P::MissingSide {
            total,
            perimeter,
            square,
            other,
        } => {
            let (t, o) = (*total, *other);
            match (perimeter, square) {
                (true, true) => {
                    let s = q(t, 4);
                    let chain = format!("x = {t} ÷ 4 = {}", rs(s));
                    out.push(Cand::num(
                        "two_sides_only",
                        q(t, 2),
                        l5!(
                            "A square has 4 equal sides, so divide by 4: {chain}.",
                            "Un cuadrado tiene 4 lados iguales; por eso se divide entre 4: {chain}.",
                            "Karratuak 4 alde berdin ditu; beraz, zatitu 4z: {chain}.",
                            "Un quadrat té 4 costats iguals; per això es divideix entre 4: {chain}.",
                            "Un cadrado ten 4 lados iguais; por iso se divide entre 4: {chain}.",
                        ),
                    ));
                }
                (true, false) => {
                    let half = q(t, 2);
                    let x = q(t - 2 * o, 2);
                    let chain = format!(
                        "x + {o} = {t} ÷ 2 = {}, x = {} {MINUS} {o} = {}",
                        rs(half),
                        rs(half),
                        rs(x)
                    );
                    out.push(Cand::int(
                        "two_sides_only",
                        t - o,
                        l5!(
                            "The perimeter has two lengths and two widths: {chain}.",
                            "El perímetro tiene dos largos y dos anchos: {chain}.",
                            "Perimetroak bi luzera eta bi zabalera ditu: {chain}.",
                            "El perímetre té dues llargades i dues amplades: {chain}.",
                            "O perímetro ten dous longos e dous anchos: {chain}.",
                        ),
                    ));
                }
                (false, _) => {
                    let x = q(t, o);
                    let chain = format!("x = {t} ÷ {o} = {}", rs(x));
                    out.push(Cand::int(
                        "wrong_operation",
                        t - o,
                        l5!(
                            "Area = x × {o}, so divide the area by {o}: {chain}.",
                            "Área = x × {o}; por eso se divide el área entre {o}: {chain}.",
                            "Azalera = x × {o}; beraz, zatitu azalera {o} zenbakiaz: {chain}.",
                            "Àrea = x × {o}; per això es divideix l’àrea entre {o}: {chain}.",
                            "Área = x × {o}; por iso se divide a área entre {o}: {chain}.",
                        ),
                    ));
                }
            }
        }
        P::Circle {
            r,
            d_shown,
            area,
            pi_terms,
        } => circle_cands(*r, *d_shown, *area, *pi_terms, out),
        P::Angle {
            kind,
            known,
            opposite,
        } => {
            let sum: i64 = known.iter().sum();
            let minus = |total: i64| {
                let mut s = format!("{total}°");
                for k in known {
                    s.push_str(&format!(" {MINUS} {k}°"));
                }
                s
            };
            match kind {
                AngleKind::Straight | AngleKind::Triangle => {
                    let ans = 180 - sum;
                    let chain = format!("x = {} = {ans}°", minus(180));
                    let msg = if *kind == AngleKind::Straight {
                        l5!(
                            "Angles on a straight line add up to 180°, not 360°: {chain}.",
                            "Los ángulos sobre una recta suman 180°, no 360°: {chain}.",
                            "Zuzen baten gaineko angeluen batura 180° da, ez 360°: {chain}.",
                            "Els angles sobre una recta sumen 180°, no 360°: {chain}.",
                            "Os ángulos sobre unha recta suman 180°, non 360°: {chain}.",
                        )
                    } else {
                        l5!(
                            "The angles of a triangle add up to 180°, not 360°: {chain}.",
                            "Los ángulos de un triángulo suman 180°, no 360°: {chain}.",
                            "Triangelu baten angeluen batura 180° da, ez 360°: {chain}.",
                            "Els angles d’un triangle sumen 180°, no 360°: {chain}.",
                            "Os ángulos dun triángulo suman 180°, non 360°: {chain}.",
                        )
                    };
                    out.push(Cand::int("wrong_angle_total", 360 - sum, msg));
                    angle_slips(ans, &chain, out);
                }
                AngleKind::Point => {
                    let ans = 360 - sum;
                    let chain = format!("x = {} = {ans}°", minus(360));
                    if sum < 180 {
                        out.push(Cand::int(
                            "wrong_angle_total",
                            180 - sum,
                            l5!(
                                "Angles around a point add up to 360°, not 180°: {chain}.",
                                "Los ángulos alrededor de un punto suman 360°, no 180°: {chain}.",
                                "Puntu baten inguruko angeluen batura 360° da, ez 180°: {chain}.",
                                "Els angles al voltant d’un punt sumen 360°, no 180°: {chain}.",
                                "Os ángulos arredor dun punto suman 360°, non 180°: {chain}.",
                            ),
                        ));
                    }
                    angle_slips(ans, &chain, out);
                }
                AngleKind::Vertical => {
                    let k = known[0];
                    if *opposite {
                        out.push(Cand::int(
                            "opposite_adjacent_confused",
                            180 - k,
                            l5!(
                                "x is vertically opposite the {k}° angle, and vertically opposite angles are equal: x = {k}°.",
                                "x es opuesto por el vértice al ángulo de {k}°, y los ángulos opuestos por el vértice son iguales: x = {k}°.",
                                "x eta {k}°-ko angelua erpinez aurkakoak dira, eta erpinez aurkako angeluak berdinak dira: x = {k}°.",
                                "x és oposat pel vèrtex a l’angle de {k}°, i els angles oposats pel vèrtex són iguals: x = {k}°.",
                                "x é oposto polo vértice ao ángulo de {k}°, e os ángulos opostos polo vértice son iguais: x = {k}°.",
                            ),
                        ));
                    } else {
                        let ans = 180 - k;
                        let chain = format!("x = 180° {MINUS} {k}° = {ans}°");
                        out.push(Cand::int(
                            "opposite_adjacent_confused",
                            k,
                            l5!(
                                "x is next to the {k}° angle on a straight line, not opposite it, so together they make 180°: {chain}.",
                                "x está junto al ángulo de {k}° sobre una recta, no enfrente, así que juntos suman 180°: {chain}.",
                                "x {k}°-ko angeluaren ondoan dago zuzen batean, ez aurrez aurre; beraz, biek batera 180° egiten dute: {chain}.",
                                "x és al costat de l’angle de {k}° sobre una recta, no al davant; per tant, junts sumen 180°: {chain}.",
                                "x está xunto ao ángulo de {k}° sobre unha recta, non enfronte; polo tanto, xuntos suman 180°: {chain}.",
                            ),
                        ));
                        angle_slips(ans, &chain, out);
                    }
                }
            }
        }
        P::Pyth { a, b, hyp_asked } => {
            let (a, b) = (*a, *b);
            if *hyp_asked {
                let sq = a * a + b * b;
                let Some(rt) = root(sq) else { return };
                let chain = format!(
                    "x^2 = {a}^2 + {b}^2 = {} + {} = {sq}, x = {rt}",
                    a * a,
                    b * b
                );
                let ab = a + b;
                out.push(Cand::int(
                    "added_legs",
                    ab,
                    l5!(
                        "Don’t add the sides ({a} + {b} = {ab}): square them, add the squares and take the square root: {chain}.",
                        "No sumes los lados ({a} + {b} = {ab}): elévalos al cuadrado, suma los cuadrados y haz la raíz cuadrada: {chain}.",
                        "Ez batu aldeak ({a} + {b} = {ab}): egin karratuak, batu karratuak eta atera erro karratua: {chain}.",
                        "No sumis els costats ({a} + {b} = {ab}): eleva’ls al quadrat, suma els quadrats i fes l’arrel quadrada: {chain}.",
                        "Non sumes os lados ({a} + {b} = {ab}): elévaos ao cadrado, suma os cadrados e fai a raíz cadrada: {chain}.",
                    ),
                ));
                forgot_root(sq, &chain, out);
            } else {
                let sq = a * a - b * b;
                let Some(rt) = root(sq) else { return };
                let chain = format!(
                    "x^2 = {a}^2 {MINUS} {b}^2 = {} {MINUS} {} = {sq}, x = {rt}",
                    a * a,
                    b * b
                );
                if let Some((v, tol)) = sqrt_rounded(a * a + b * b) {
                    let msg = l5!(
                        "x is a shorter side, so subtract the squares: {chain}.",
                        "x es un lado corto, así que resta los cuadrados: {chain}.",
                        "x alde laburra da; beraz, kendu karratuak: {chain}.",
                        "x és un costat curt; per tant, resta els quadrats: {chain}.",
                        "x é un lado curto; polo tanto, resta os cadrados: {chain}.",
                    );
                    out.push(match tol {
                        Some(t) => Cand::approx("added_squares_for_leg", v, t, msg),
                        None => Cand::num("added_squares_for_leg", v, msg),
                    });
                }
                forgot_root(sq, &chain, out);
            }
        }
        P::Volume { l, w, h } => {
            let (l, w, h) = (*l, *w, *h);
            let v = l * w * h;
            let chain = format!("V = {l} × {w} × {h} = {v}");
            if l == w && w == h {
                let t = 3 * l;
                out.push(Cand::int(
                    "multiplied_base_exponent",
                    t,
                    l5!(
                        "The volume of a cube is side × side × side, not side × 3: {chain}.",
                        "El volumen de un cubo es lado × lado × lado, no lado × 3: {chain}.",
                        "Kubo baten bolumena aldea × aldea × aldea da, ez aldea × 3: {chain}.",
                        "El volum d’un cub és costat × costat × costat, no costat × 3: {chain}.",
                        "O volume dun cubo é lado × lado × lado, non lado × 3: {chain}.",
                    ),
                ));
                out.push(Cand::int(
                    "forgot_dimension",
                    l * l,
                    l5!(
                        "A cube has three dimensions: multiply three times. {chain}.",
                        "Un cubo tiene tres dimensiones: multiplica las tres. {chain}.",
                        "Kubo batek hiru dimentsio ditu: biderkatu hirurak. {chain}.",
                        "Un cub té tres dimensions: multiplica-les totes tres. {chain}.",
                        "Un cubo ten tres dimensións: multiplica as tres. {chain}.",
                    ),
                ));
            } else {
                let msg = l5!(
                    "Use all three dimensions (length, width and height): {chain}.",
                    "Usa las tres dimensiones (largo, ancho y alto): {chain}.",
                    "Erabili hiru dimentsioak (luzera, zabalera eta altuera): {chain}.",
                    "Fes servir les tres dimensions (llargada, amplada i alçada): {chain}.",
                    "Usa as tres dimensións (longo, ancho e alto): {chain}.",
                );
                for two in [l * w, l * h, w * h] {
                    out.push(Cand::int("forgot_dimension", two, msg.clone()));
                }
                let sum = l + w + h;
                out.push(Cand::int(
                    "wrong_operation",
                    sum,
                    l5!(
                        "Multiply the three edges, don’t add them ({l} + {w} + {h} = {sum}): {chain}.",
                        "Multiplica las tres aristas, no las sumes ({l} + {w} + {h} = {sum}): {chain}.",
                        "Biderkatu hiru ertzak, ez batu ({l} + {w} + {h} = {sum}): {chain}.",
                        "Multiplica les tres arestes, no les sumis ({l} + {w} + {h} = {sum}): {chain}.",
                        "Multiplica as tres arestas, non as sumes ({l} + {w} + {h} = {sum}): {chain}.",
                    ),
                ));
            }
        }
        P::VolumeMissing { v, p: a, q: b } => {
            let (v, a, b) = (*v, *a, *b);
            let base = a * b;
            let x = q(v, base);
            let chain = format!("{a} × {b} = {base}, x = {v} ÷ {base} = {}", rs(x));
            out.push(Cand::num(
                "forgot_dimension",
                q(v, a),
                l5!(
                    "Divide by both known edges (their product): {chain}.",
                    "Divide entre las dos aristas conocidas (su producto): {chain}.",
                    "Zatitu ezagutzen diren bi ertzen biderkaduraz: {chain}.",
                    "Divideix entre les dues arestes conegudes (el seu producte): {chain}.",
                    "Divide entre as dúas arestas coñecidas (o seu produto): {chain}.",
                ),
            ));
            out.push(Cand::int(
                "wrong_operation",
                v - base,
                l5!(
                    "V = {a} × {b} × x, so divide (don’t subtract): {chain}.",
                    "V = {a} × {b} × x; por eso se divide (no se resta): {chain}.",
                    "V = {a} × {b} × x; beraz, zatitu (ez kendu): {chain}.",
                    "V = {a} × {b} × x; per això es divideix (no es resta): {chain}.",
                    "V = {a} × {b} × x; por iso se divide (non se resta): {chain}.",
                ),
            ));
        }
        _ => {}
    }
}

fn perimeter_slips(pv: i64, chain: &str, out: &mut Vec<Cand>) {
    for d in [10, -10] {
        let g = pv + d;
        if g > 0 {
            out.push(Cand::int(
                "off_by_ten",
                g,
                off_by_ten(&g.to_string(), chain),
            ));
        }
    }
}

fn angle_slips(ans: i64, chain: &str, out: &mut Vec<Cand>) {
    perimeter_slips(ans, chain, out);
}

fn forgot_root(sq: i64, chain: &str, out: &mut Vec<Cand>) {
    out.push(Cand::int(
        "forgot_square_root",
        sq,
        l5!(
            "{sq} is x^2, not x. Take the square root: {chain}.",
            "{sq} es x^2, no x. Haz la raíz cuadrada: {chain}.",
            "{sq} x^2 da, ez x. Atera erro karratua: {chain}.",
            "{sq} és x^2, no x. Fes l’arrel quadrada: {chain}.",
            "{sq} é x^2, non x. Fai a raíz cadrada: {chain}.",
        ),
    ));
}

fn circle_cands(r: i64, d_shown: bool, area: bool, pi_terms: bool, out: &mut Vec<Cand>) {
    let d = 2 * r;
    let k = if area { r * r } else { d };
    let (c, _) = circle(int(k));
    let ex = super::eval::mul(int(k), q(314, 100)).unwrap_or(int(0));
    let tail = if ex == c {
        format!("= {}", ds(c))
    } else {
        format!("= {} ≈ {}", ds(ex), ds(c))
    };
    let formula = match (area, pi_terms) {
        (true, true) => format!("A = π × {r}^2 = {}", super::geometry::pi_term(k)),
        (false, true) => format!("C = 2 × π × {r} = {}", super::geometry::pi_term(k)),
        (true, false) => format!("A = π × {r}^2 ≈ 3.14 × {k} {tail}"),
        (false, false) => format!("C = 2 × π × {r} ≈ 3.14 × {d} {tail}"),
    };
    let push = |out: &mut Vec<Cand>, code: &'static str, kk: i64, msg: crate::l10n::L10n| {
        if pi_terms {
            out.push(Cand::text(code, super::geometry::pi_term(kk), msg));
        } else {
            out.push(circle_cand(code, kk, msg));
        }
    };
    if d_shown {
        let wrong = if area { d * d } else { 2 * d };
        push(
            out,
            "diameter_for_radius",
            wrong,
            l5!(
                "{d} is the diameter; the radius is half of it: r = {d} ÷ 2 = {r}. {formula}.",
                "{d} es el diámetro; el radio es la mitad: r = {d} ÷ 2 = {r}. {formula}.",
                "{d} diametroa da; erradioa horren erdia da: r = {d} ÷ 2 = {r}. {formula}.",
                "{d} és el diàmetre; el radi n’és la meitat: r = {d} ÷ 2 = {r}. {formula}.",
                "{d} é o diámetro; o raio é a metade: r = {d} ÷ 2 = {r}. {formula}.",
            ),
        );
    }
    if !area && !d_shown {
        push(
            out,
            "radius_for_diameter",
            r,
            l5!(
                "π × {r} uses the radius. The circumference is π × diameter, and the diameter is twice the radius ({d}): {formula}.",
                "π × {r} usa el radio. La longitud es π × diámetro, y el diámetro es el doble del radio ({d}): {formula}.",
                "π × {r} egitean erradioa erabili duzu. Luzera π × diametroa da, eta diametroa erradioaren bikoitza da ({d}): {formula}.",
                "π × {r} fa servir el radi. La longitud és π × diàmetre, i el diàmetre és el doble del radi ({d}): {formula}.",
                "π × {r} usa o raio. A lonxitude é π × diámetro, e o diámetro é o dobre do raio ({d}): {formula}.",
            ),
        );
    }
    if area {
        push(
            out,
            "area_circumference_confused",
            d,
            l5!(
                "That is the circumference (2 × π × r). The area is π × r × r: {formula}.",
                "Eso es la longitud de la circunferencia (2 × π × r). El área es π × r × r: {formula}.",
                "Hori zirkunferentziaren luzera da (2 × π × r). Azalera π × r × r da: {formula}.",
                "Això és la longitud de la circumferència (2 × π × r). L’àrea és π × r × r: {formula}.",
                "Iso é a lonxitude da circunferencia (2 × π × r). A área é π × r × r: {formula}.",
            ),
        );
    } else {
        push(
            out,
            "area_circumference_confused",
            r * r,
            l5!(
                "That is the area (π × r × r). The circumference is 2 × π × r: {formula}.",
                "Eso es el área (π × r × r). La longitud de la circunferencia es 2 × π × r: {formula}.",
                "Hori azalera da (π × r × r). Zirkunferentziaren luzera 2 × π × r da: {formula}.",
                "Això és l’àrea (π × r × r). La longitud de la circumferència és 2 × π × r: {formula}.",
                "Iso é a área (π × r × r). A lonxitude da circunferencia é 2 × π × r: {formula}.",
            ),
        );
    }
    if !pi_terms {
        out.push(Cand::approx(
            "forgot_pi",
            int(k),
            q(5, 100),
            l5!(
                "Don’t forget to multiply by π ≈ 3.14: {formula}.",
                "No olvides multiplicar por π ≈ 3,14: {formula}.",
                "Ez ahaztu π ≈ 3,14 zenbakiaz biderkatzea: {formula}.",
                "No oblidis multiplicar per π ≈ 3,14: {formula}.",
                "Non esquezas multiplicar por π ≈ 3,14: {formula}.",
            ),
        ));
    }
}
