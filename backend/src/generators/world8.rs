//! World 8 — geometry: perimeter, area, circles, angles, Pythagoras, volume. Every question has
//! a `figure` (docs/API.md, "Figures"); circle and rounded Pythagoras answers carry a tolerance.

use super::{choice_q, ranked_choices, tier, tr, typed, wants_choice, Input, Question, MINUS};
use crate::answer::Ratio;
use crate::diagnosis::{eval, geometry, problem::decimal};
use crate::figure::{labels, AngleKind, Figure, Highlight, Labels, Position};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

type T5 = [&'static str; 5];

/// "of the …" in each language (en, es, eu genitive, ca, gl).
const RECT: T5 = [
    "the rectangle",
    "del rectángulo",
    "laukizuzenaren",
    "del rectangle",
    "do rectángulo",
];
const SQUARE: T5 = [
    "the square",
    "del cuadrado",
    "karratuaren",
    "del quadrat",
    "do cadrado",
];
const TRIANGLE: T5 = [
    "the triangle",
    "del triángulo",
    "triangeluaren",
    "del triangle",
    "do triángulo",
];
const SHAPE: T5 = [
    "the shape",
    "de la figura",
    "irudiaren",
    "de la figura",
    "da figura",
];
const CUBOID: T5 = [
    "the cuboid",
    "del ortoedro",
    "ortoedroaren",
    "de l’ortoedre",
    "do ortoedro",
];
const CUBE: T5 = ["the cube", "del cubo", "kuboaren", "del cub", "do cubo"];

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn len(v: i64, u: &str) -> String {
    format!("{v} {u}")
}

fn perimeter_prompt(n: T5, u: &str) -> L10n {
    tr(
        format!("What is the perimeter of {}? (in {u})", n[0]),
        format!("¿Cuál es el perímetro {}? (en {u})", n[1]),
        format!("Zein da {} perimetroa? ({u}-tan)", n[2]),
        format!("Quin és el perímetre {}? (en {u})", n[3]),
        format!("Cal é o perímetro {}? (en {u})", n[4]),
    )
}

fn area_prompt(n: T5, u: &str) -> L10n {
    tr(
        format!("What is the area of {}? (in {u}²)", n[0]),
        format!("¿Cuál es el área {}? (en {u}²)", n[1]),
        format!("Zein da {} azalera? ({u}²-tan)", n[2]),
        format!("Quina és l’àrea {}? (en {u}²)", n[3]),
        format!("Cal é a área {}? (en {u}²)", n[4]),
    )
}

/// "The perimeter/area of … is N. How long is side x?"
fn missing_side_prompt(n: T5, perimeter: bool, total: &str, u: &str) -> L10n {
    let (en, es, eu, ca, gl) = if perimeter {
        (
            "perimeter",
            "El perímetro",
            "perimetroa",
            "El perímetre",
            "O perímetro",
        )
    } else {
        ("area", "El área", "azalera", "L’àrea", "A área")
    };
    tr(
        format!(
            "The {en} of {} is {total}. How long is side x? (in {u})",
            n[0]
        ),
        format!("{es} {} es {total}. ¿Cuánto mide el lado x? (en {u})", n[1]),
        format!(
            "{} {eu} {total} da. Zenbat neurtzen du x aldeak? ({u}-tan)",
            cap(n[2])
        ),
        format!("{ca} {} és {total}. Quant fa el costat x? (en {u})", n[3]),
        format!("{gl} {} é {total}. Canto mide o lado x? (en {u})", n[4]),
    )
}

/// `lead: formula` in every language.
fn lead(t: [&str; 5], formula: &str) -> L10n {
    tr(
        format!("{}: {formula}", t[0]),
        format!("{}: {formula}", t[1]),
        format!("{}: {formula}", t[2]),
        format!("{}: {formula}", t[3]),
        format!("{}: {formula}", t[4]),
    )
}

/// Whole-number answer: typed, or a choice among typical mistakes.
#[allow(clippy::too_many_arguments)]
fn int_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: &str,
    answer: i64,
    mistakes: &[i64],
    explanation: L10n,
    figure: Figure,
) -> Question {
    let q = if choice {
        let mut cands: Vec<String> = mistakes
            .iter()
            .filter(|m| **m > 0)
            .map(|m| m.to_string())
            .collect();
        for d in [10, -10, 1, 2, -1, 5] {
            if answer + d > 0 {
                cands.push((answer + d).to_string());
            }
        }
        let choices = ranked_choices(rng, &answer.to_string(), cands);
        choice_q(
            prompt,
            expression.to_string(),
            choices,
            answer.to_string(),
            Some(explanation),
        )
    } else {
        typed(
            Input::Integer,
            prompt,
            expression.to_string(),
            answer.to_string(),
            Some(explanation),
        )
    };
    q.with_figure(figure)
}

fn dec(r: Ratio) -> String {
    decimal(r).unwrap_or_else(|| format!("{}/{}", r.num, r.den))
}

// ------------------------------------------------------------------ figures

/// Sides of something called a rectangle: never equal (that would be a square).
fn rect_dims<R: Rng + ?Sized>(
    rng: &mut R,
    w: std::ops::RangeInclusive<i64>,
    h: std::ops::RangeInclusive<i64>,
) -> (i64, i64) {
    loop {
        let (a, b) = (rng.gen_range(w.clone()), rng.gen_range(h.clone()));
        if a != b {
            return (a, b);
        }
    }
}

fn rect_fig(w: i64, h: i64, square: bool, hl: Highlight, l: Labels) -> Figure {
    Figure::Rect {
        w,
        h,
        equal_sides: square,
        highlight: Some(hl),
        labels: l,
        wall: None,
    }
}

/// (p, h, s): a right triangle with horizontal leg p, vertical leg h, hypotenuse s.
fn leg_pairs() -> Vec<(i64, i64, i64)> {
    const TRIPLES: [(i64, i64, i64); 8] = [
        (3, 4, 5),
        (6, 8, 10),
        (5, 12, 13),
        (9, 12, 15),
        (8, 15, 17),
        (12, 16, 20),
        (7, 24, 25),
        (15, 20, 25),
    ];
    TRIPLES
        .iter()
        .flat_map(|&(a, b, c)| [(a, b, c), (b, a, c)])
        .collect()
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn tri_fig(
    points: [[f64; 2]; 3],
    right: Option<&str>,
    height: bool,
    hl: Option<Highlight>,
    l: Labels,
) -> Figure {
    Figure::Triangle {
        points: points.map(|p| p.map(round2)),
        right_angle: right.map(String::from),
        height,
        highlight: hl,
        labels: l,
        angles: Default::default(),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

// ------------------------------------------------------------------ perimeter

pub(super) fn perimeter<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let c = wants_choice(i);
    let kind = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(2..5),
        _ => rng.gen_range(5..8),
    };
    let u = "cm";
    match kind {
        // square
        1 => {
            let s = rng.gen_range(2..=15);
            let fig = rect_fig(s, s, true, Highlight::Perimeter, labels([("w", len(s, u))]));
            let p = 4 * s;
            let expl = lead(
                [
                    "A square has 4 equal sides",
                    "Un cuadrado tiene 4 lados iguales",
                    "Karratuak 4 alde berdin ditu",
                    "Un quadrat té 4 costats iguals",
                    "Un cadrado ten 4 lados iguais",
                ],
                &format!("P = 4 × {s} = {p} {u}"),
            );
            int_q(
                rng,
                c,
                perimeter_prompt(SQUARE, u),
                "P = ?",
                p,
                &[s * s, 2 * s, s],
                expl,
                fig,
            )
        }
        // triangle with whole sides
        2 => {
            let pairs = leg_pairs();
            let (pts, ab, bc, ca) = if rng.gen_bool(0.4) {
                let &(b, a, h) = pairs.choose(rng).unwrap();
                ([[0.0, 0.0], [b as f64, 0.0], [0.0, a as f64]], b, h, a)
            } else {
                let &&(p, h, s1) = pairs
                    .iter()
                    .filter(|x| x.1 <= 12)
                    .collect::<Vec<_>>()
                    .choose(rng)
                    .unwrap();
                let others: Vec<&(i64, i64, i64)> = pairs.iter().filter(|x| x.1 == h).collect();
                let &&(q, _, s2) = others.choose(rng).unwrap();
                (
                    [[0.0, 0.0], [(p + q) as f64, 0.0], [p as f64, h as f64]],
                    p + q,
                    s2,
                    s1,
                )
            };
            let fig = tri_fig(
                pts,
                None,
                false,
                Some(Highlight::Perimeter),
                labels([("AB", len(ab, u)), ("BC", len(bc, u)), ("CA", len(ca, u))]),
            );
            let p = ab + bc + ca;
            let expl = lead(
                [
                    "Add the three sides",
                    "Suma los tres lados",
                    "Batu hiru aldeak",
                    "Suma els tres costats",
                    "Suma os tres lados",
                ],
                &format!("P = {ab} + {bc} + {ca} = {p} {u}"),
            );
            int_q(
                rng,
                c,
                perimeter_prompt(TRIANGLE, u),
                "P = ?",
                p,
                &[ab + bc, ab + ca, bc + ca],
                expl,
                fig,
            )
        }
        // L-shape
        3 | 6 => lshape_perimeter(rng, c, u),
        // mixed units: one side in metres
        5 => {
            let wt = rng.gen_range(11..=25);
            let w = 10 * wt;
            let h = rng.gen_range(2..=9) * 10 + rng.gen_range(0..=1) * 5;
            let wl = if wt % 10 == 0 {
                format!("{} m", wt / 10)
            } else {
                format!("{}.{} m", wt / 10, wt % 10)
            };
            let fig = rect_fig(
                w,
                h,
                false,
                Highlight::Perimeter,
                labels([("w", wl.clone()), ("h", len(h, u))]),
            );
            let p = 2 * (w + h);
            let f = format!("{wl} = {w} {u}. P = 2 × ({w} + {h}) = {p} {u}");
            let expl = lead(
                [
                    "First write both sides in cm",
                    "Primero pasa los dos lados a cm",
                    "Lehenik, idatzi bi aldeak cm-tan",
                    "Primer passa els dos costats a cm",
                    "Primeiro pasa os dous lados a cm",
                ],
                &f,
            );
            let mut prompt = perimeter_prompt(RECT, u);
            prompt = super::join(
                &prompt,
                " ",
                &tr(
                    "Careful with the units!",
                    "¡Cuidado con las unidades!",
                    "Kontuz unitateekin!",
                    "Compte amb les unitats!",
                    "Coidado coas unidades!",
                ),
            );
            int_q(
                rng,
                c,
                prompt,
                "P = ?",
                p,
                &[2 * (wt + h), w + h],
                expl,
                fig,
            )
        }
        // missing side from the perimeter
        7 => {
            if rng.gen_bool(0.5) {
                let s = rng.gen_range(3..=20);
                let p = 4 * s;
                let fig = rect_fig(
                    s,
                    s,
                    true,
                    Highlight::Perimeter,
                    labels([("w", "x".into())]),
                );
                let expl = lead(
                    [
                        "The 4 sides are equal",
                        "Los 4 lados son iguales",
                        "4 aldeak berdinak dira",
                        "Els 4 costats són iguals",
                        "Os 4 lados son iguais",
                    ],
                    &format!("x = {p} ÷ 4 = {s} {u}"),
                );
                int_q(
                    rng,
                    c,
                    missing_side_prompt(SQUARE, true, &len(p, u), u),
                    &format!("P = {p} {u}, x = ?"),
                    s,
                    &[p / 2, p - 4, p / 2 - s],
                    expl,
                    fig,
                )
            } else {
                let (w, h) = rect_dims(rng, 4..=20, 2..=12);
                let p = 2 * (w + h);
                let fig = rect_fig(
                    w,
                    h,
                    false,
                    Highlight::Perimeter,
                    labels([("w", "x".into()), ("h", len(h, u))]),
                );
                let half = w + h;
                let expl = lead(
                    [
                        "Half the perimeter is one length plus one width",
                        "La mitad del perímetro es un largo más un ancho",
                        "Perimetroaren erdia luzera bat gehi zabalera bat da",
                        "La meitat del perímetre és una llargada més una amplada",
                        "A metade do perímetro é un longo máis un ancho",
                    ],
                    &format!("x + {h} = {p} ÷ 2 = {half}, x = {half} {MINUS} {h} = {w} {u}"),
                );
                int_q(
                    rng,
                    c,
                    missing_side_prompt(RECT, true, &len(p, u), u),
                    &format!("P = {p} {u}, x = ?"),
                    w,
                    &[p - h, half, p - 2 * h],
                    expl,
                    fig,
                )
            }
        }
        // rectangle
        _ => {
            let (w, h) = rect_dims(rng, 3..=20, 2..=12);
            let fig = rect_fig(
                w,
                h,
                false,
                Highlight::Perimeter,
                labels([("w", len(w, u)), ("h", len(h, u))]),
            );
            let p = 2 * (w + h);
            let expl = lead(
                [
                    "Two lengths and two widths",
                    "Dos largos y dos anchos",
                    "Bi luzera eta bi zabalera",
                    "Dues llargades i dues amplades",
                    "Dous longos e dous anchos",
                ],
                &format!("P = 2 × ({w} + {h}) = {p} {u}"),
            );
            int_q(
                rng,
                c,
                perimeter_prompt(RECT, u),
                "P = ?",
                p,
                &[w * h, w + h, 2 * w + h],
                expl,
                fig,
            )
        }
    }
}

fn lshape_dims<R: Rng + ?Sized>(rng: &mut R) -> (i64, i64, i64, i64) {
    let w = rng.gen_range(6..=14);
    let h = rng.gen_range(5..=12);
    (w, h, rng.gen_range(2..=w - 3), rng.gen_range(2..=h - 3))
}

fn lshape_fig(w: i64, h: i64, cw: i64, ch: i64, hl: Highlight, u: &str) -> Figure {
    Figure::Lshape {
        w,
        h,
        cut_w: cw,
        cut_h: ch,
        highlight: Some(hl),
        labels: labels([
            ("bottom", len(w, u)),
            ("left", len(h, u)),
            ("step_h", len(cw, u)),
            ("step_v", len(ch, u)),
        ]),
    }
}

fn lshape_perimeter<R: Rng + ?Sized>(rng: &mut R, c: bool, u: &str) -> Question {
    let (w, h, cw, ch) = lshape_dims(rng);
    let (top, right) = (w - cw, h - ch);
    let p = 2 * (w + h);
    let f = format!(
        "{w} {MINUS} {cw} = {top}, {h} {MINUS} {ch} = {right}. P = {w} + {right} + {cw} + {ch} + {top} + {h} = {p} {u}"
    );
    let expl = lead(
        [
            "First find the two missing sides",
            "Primero halla los dos lados que faltan",
            "Lehenik, aurkitu falta diren bi aldeak",
            "Primer troba els dos costats que falten",
            "Primeiro acha os dous lados que faltan",
        ],
        &f,
    );
    int_q(
        rng,
        c,
        perimeter_prompt(SHAPE, u),
        "P = ?",
        p,
        &[w + h + cw + ch, w * h - cw * ch, p - cw - ch],
        expl,
        lshape_fig(w, h, cw, ch, Highlight::Perimeter, u),
    )
}

// ------------------------------------------------------------------ area_rect_triangle

pub(super) fn area_rect_triangle<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let c = wants_choice(i);
    let u = "cm";
    let kind = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(2..4),
        _ => rng.gen_range(4..7),
    };
    match kind {
        1 => {
            let s = rng.gen_range(2..=12);
            let a = s * s;
            let expl = lead(
                [
                    "Side × side",
                    "Lado × lado",
                    "Aldea × aldea",
                    "Costat × costat",
                    "Lado × lado",
                ],
                &format!("A = {s} × {s} = {a} {u}²"),
            );
            int_q(
                rng,
                c,
                area_prompt(SQUARE, u),
                "A = ?",
                a,
                &[4 * s, 2 * s],
                expl,
                rect_fig(s, s, true, Highlight::Area, labels([("w", len(s, u))])),
            )
        }
        // right triangle
        2 => {
            let (a, b) = loop {
                let (a, b) = (rng.gen_range(2..=12), rng.gen_range(3..=14));
                if (a * b) % 2 == 0 {
                    break (a, b);
                }
            };
            let mut l = labels([("AB", len(b, u)), ("CA", len(a, u))]);
            let hyp = leg_pairs()
                .iter()
                .find(|x| x.0 == b && x.1 == a)
                .map(|x| x.2);
            if let Some(hc) = hyp {
                l.insert("BC".into(), len(hc, u));
            }
            let ar = a * b / 2;
            let expl = lead(
                [
                    "Base × height ÷ 2 (the two sides at the right angle)",
                    "Base × altura ÷ 2 (los dos lados del ángulo recto)",
                    "Oinarria × altuera ÷ 2 (angelu zuzeneko bi aldeak)",
                    "Base × altura ÷ 2 (els dos costats de l’angle recte)",
                    "Base × altura ÷ 2 (os dous lados do ángulo recto)",
                ],
                &format!("A = {b} × {a} ÷ 2 = {ar} {u}²"),
            );
            let mut m = vec![a * b, a + b];
            if let Some(hc) = hyp {
                m.push(b * hc / 2);
                m.push(a + b + hc);
            }
            int_q(
                rng,
                c,
                area_prompt(TRIANGLE, u),
                "A = ?",
                ar,
                &m,
                expl,
                tri_fig(
                    [[0.0, 0.0], [b as f64, 0.0], [0.0, a as f64]],
                    Some("A"),
                    false,
                    Some(Highlight::Area),
                    l,
                ),
            )
        }
        // triangle with a height inside
        3 | 6 => {
            let pairs: Vec<(i64, i64, i64)> = leg_pairs()
                .into_iter()
                .filter(|x| x.1 <= 12 && x.0 <= 12)
                .collect();
            let &(p, h, s) = pairs.choose(rng).unwrap();
            let mut base = p + rng.gen_range(2..=10);
            if (base * h) % 2 == 1 {
                base += 1;
            }
            let ar = base * h / 2;
            let expl = lead(
                [
                    "Base × height ÷ 2 (the height is the dashed line)",
                    "Base × altura ÷ 2 (la altura es la línea discontinua)",
                    "Oinarria × altuera ÷ 2 (altuera marra etena da)",
                    "Base × altura ÷ 2 (l’altura és la línia discontínua)",
                    "Base × altura ÷ 2 (a altura é a liña descontinua)",
                ],
                &format!("A = {base} × {h} ÷ 2 = {ar} {u}²"),
            );
            int_q(
                rng,
                c,
                area_prompt(TRIANGLE, u),
                "A = ?",
                ar,
                &[base * h, base * s / 2, base * s],
                expl,
                tri_fig(
                    [[0.0, 0.0], [base as f64, 0.0], [p as f64, h as f64]],
                    None,
                    true,
                    Some(Highlight::Area),
                    labels([("AB", len(base, u)), ("h", len(h, u)), ("CA", len(s, u))]),
                ),
            )
        }
        4 => {
            let (w, h, cw, ch) = lshape_dims(rng);
            let (big, cut) = (w * h, cw * ch);
            let ar = big - cut;
            let expl = lead(
                [
                    "The big rectangle minus the missing corner",
                    "El rectángulo grande menos la esquina que falta",
                    "Laukizuzen handia ken falta den izkina",
                    "El rectangle gran menys la cantonada que falta",
                    "O rectángulo grande menos a esquina que falta",
                ],
                &format!("A = {w} × {h} {MINUS} {cw} × {ch} = {big} {MINUS} {cut} = {ar} {u}²"),
            );
            int_q(
                rng,
                c,
                area_prompt(SHAPE, u),
                "A = ?",
                ar,
                &[big, big + cut, 2 * (w + h)],
                expl,
                lshape_fig(w, h, cw, ch, Highlight::Area, u),
            )
        }
        5 => {
            let (w, h) = rect_dims(rng, 3..=15, 2..=12);
            let a = w * h;
            let expl = lead(
                [
                    "Area = length × width",
                    "Área = largo × ancho",
                    "Azalera = luzera × zabalera",
                    "Àrea = llargada × amplada",
                    "Área = longo × ancho",
                ],
                &format!("x × {h} = {a}, x = {a} ÷ {h} = {w} {u}"),
            );
            int_q(
                rng,
                c,
                missing_side_prompt(RECT, false, &format!("{a} {u}²"), u),
                &format!("A = {a} {u}², x = ?"),
                w,
                &[a - h, a / 2 - h, a * h],
                expl,
                rect_fig(
                    w,
                    h,
                    false,
                    Highlight::Area,
                    labels([("w", "x".into()), ("h", len(h, u))]),
                ),
            )
        }
        _ => {
            let (w, h) = rect_dims(rng, 3..=15, 2..=12);
            let a = w * h;
            let expl = lead(
                [
                    "Length × width",
                    "Largo × ancho",
                    "Luzera × zabalera",
                    "Llargada × amplada",
                    "Longo × ancho",
                ],
                &format!("A = {w} × {h} = {a} {u}²"),
            );
            int_q(
                rng,
                c,
                area_prompt(RECT, u),
                "A = ?",
                a,
                &[2 * (w + h), w + h],
                expl,
                rect_fig(
                    w,
                    h,
                    false,
                    Highlight::Area,
                    labels([("w", len(w, u)), ("h", len(h, u))]),
                ),
            )
        }
    }
}

// ------------------------------------------------------------------ area_circle_circumference

fn circle_prompt(area: bool, u: &str) -> L10n {
    if area {
        tr(
            format!("Find the area of the circle. Use π ≈ 3.14 and round to 1 decimal place. (in {u}²)"),
            format!("Halla el área del círculo. Usa π ≈ 3,14 y redondea a 1 decimal. (en {u}²)"),
            format!("Kalkulatu zirkuluaren azalera. Erabili π ≈ 3,14 eta biribildu hamartar batera. ({u}²-tan)"),
            format!("Calcula l’àrea del cercle. Fes servir π ≈ 3,14 i arrodoneix a 1 decimal. (en {u}²)"),
            format!("Calcula a área do círculo. Usa π ≈ 3,14 e arredonda a 1 decimal. (en {u}²)"),
        )
    } else {
        tr(
            format!("Find the circumference (the length around the circle). Use π ≈ 3.14 and round to 1 decimal place. (in {u})"),
            format!("Halla la longitud de la circunferencia. Usa π ≈ 3,14 y redondea a 1 decimal. (en {u})"),
            format!("Kalkulatu zirkunferentziaren luzera. Erabili π ≈ 3,14 eta biribildu hamartar batera. ({u}-tan)"),
            format!("Calcula la longitud de la circumferència. Fes servir π ≈ 3,14 i arrodoneix a 1 decimal. (en {u})"),
            format!("Calcula a lonxitude da circunferencia. Usa π ≈ 3,14 e arredonda a 1 decimal. (en {u})"),
        )
    }
}

fn circle_pi_prompt(area: bool, u: &str) -> L10n {
    if area {
        tr(
            format!("What is the area of the circle in terms of π? (in {u}²)"),
            format!("¿Cuál es el área del círculo en función de π? (en {u}²)"),
            format!("Zein da zirkuluaren azalera, π-ren bidez adierazita? ({u}²-tan)"),
            format!("Quina és l’àrea del cercle en funció de π? (en {u}²)"),
            format!("Cal é a área do círculo en función de π? (en {u}²)"),
        )
    } else {
        tr(
            format!("What is the circumference of the circle in terms of π? (in {u})"),
            format!("¿Cuál es la longitud de la circunferencia en función de π? (en {u})"),
            format!("Zein da zirkunferentziaren luzera, π-ren bidez adierazita? ({u}-tan)"),
            format!("Quina és la longitud de la circumferència en funció de π? (en {u})"),
            format!("Cal é a lonxitude da circunferencia en función de π? (en {u})"),
        )
    }
}

/// `3.14 × k` with its rounding: `= 50.24 ≈ 50.2` (or `= 78.5` when nothing is rounded).
fn approx_tail(k: i64) -> String {
    let exact = eval::mul(eval::int(k), Ratio::new(314, 100).unwrap()).unwrap();
    let (center, _) = geometry::circle(eval::int(k));
    if exact == center {
        format!("= {}", dec(exact))
    } else {
        format!("= {} ≈ {}", dec(exact), dec(center))
    }
}

pub(super) fn area_circle_circumference<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let u = if rng.gen_bool(0.8) { "cm" } else { "m" };
    let r: i64 = rng.gen_range(1..=12);
    let d = 2 * r;
    let (area, d_shown) = match t {
        0 => (false, rng.gen_bool(0.5)),
        1 => (true, false),
        _ => (rng.gen_bool(0.6), true),
    };
    let area = if wants_choice(i) {
        rng.gen_bool(0.5)
    } else {
        area
    };
    let fig = Figure::Circle {
        r,
        highlight: Some(if area {
            Highlight::Area
        } else {
            Highlight::Perimeter
        }),
        labels: if d_shown {
            labels([("d", len(d, u))])
        } else {
            labels([("r", len(r, u))])
        },
    };
    let half = if d_shown {
        tr(
            format!("The radius is half the diameter: r = {d} ÷ 2 = {r} {u}. "),
            format!("El radio es la mitad del diámetro: r = {d} ÷ 2 = {r} {u}. "),
            format!("Erradioa diametroaren erdia da: r = {d} ÷ 2 = {r} {u}. "),
            format!("El radi és la meitat del diàmetre: r = {d} ÷ 2 = {r} {u}. "),
            format!("O raio é a metade do diámetro: r = {d} ÷ 2 = {r} {u}. "),
        )
    } else {
        L10n::same("")
    };
    let expression = if area { "A = ?" } else { "C = ?" };
    let unit = if area {
        format!("{u}²")
    } else {
        u.to_string()
    };
    if wants_choice(i) {
        let k = if area { r * r } else { d };
        let ans = geometry::pi_term(k);
        let cands = if area {
            vec![
                geometry::pi_term(d),
                geometry::pi_term(d * d),
                geometry::pi_term(r),
                geometry::pi_term(k + 1),
                geometry::pi_term(2 * k),
            ]
        } else {
            vec![
                geometry::pi_term(r * r),
                geometry::pi_term(r),
                geometry::pi_term(4 * r),
                geometry::pi_term(k + 1),
                geometry::pi_term(2 * k),
            ]
        };
        let f = if area {
            format!("A = π × r^2 = π × {r}^2 = {} {unit}", geometry::pi_term(k))
        } else {
            format!(
                "C = 2 × π × r = 2 × π × {r} = {} {unit}",
                geometry::pi_term(k)
            )
        };
        let expl = super::join(&half, "", &L10n::same(f));
        let choices = ranked_choices(rng, &ans, cands);
        return choice_q(
            circle_pi_prompt(area, u),
            expression.into(),
            choices,
            ans,
            Some(expl),
        )
        .with_figure(fig);
    }
    let k = if area { r * r } else { 2 * r };
    let (center, tol) = geometry::circle(eval::int(k));
    let f = if area {
        format!(
            "A = π × r^2 ≈ 3.14 × {r}^2 = 3.14 × {k} {} {unit}",
            approx_tail(k)
        )
    } else if d_shown {
        format!("C = π × d ≈ 3.14 × {d} {} {unit}", approx_tail(k))
    } else {
        format!("C = 2 × π × r ≈ 2 × 3.14 × {r} {} {unit}", approx_tail(k))
    };
    let expl = super::join(&half, "", &L10n::same(f));
    typed(
        Input::Decimal,
        circle_prompt(area, u),
        expression.into(),
        dec(center),
        Some(expl),
    )
    .with_figure(fig)
    .with_tolerance(dec(tol))
}

// ------------------------------------------------------------------ angles

fn angle_prompt() -> L10n {
    tr(
        "What is the size of angle x? (in degrees)",
        "¿Cuánto mide el ángulo x? (en grados)",
        "Zenbat neurtzen du x angeluak? (gradutan)",
        "Quant mesura l’angle x? (en graus)",
        "Canto mide o ángulo x? (en graos)",
    )
}

fn five<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    rng.gen_range(lo / 5..=hi / 5) * 5
}

pub(super) fn angles<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let kind = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(2..5),
        _ => rng.gen_range(5..8),
    };
    let deg = |v: i64| format!("{v}°");
    let minus_all = |total: i64, ks: &[i64]| {
        let mut s = deg(total);
        for k in ks {
            s.push_str(&format!(" {MINUS} {}", deg(*k)));
        }
        s
    };
    let (kind_f, known, position, ans, other, lead_t): (
        AngleKind,
        Vec<i64>,
        Option<Position>,
        i64,
        i64,
        [&str; 5],
    ) = match kind {
        0 | 3 => {
            let known = if kind == 0 {
                vec![five(rng, 20, 160)]
            } else {
                let a = five(rng, 20, 100);
                vec![a, five(rng, 20, 160 - a)]
            };
            let s: i64 = known.iter().sum();
            (
                AngleKind::Straight,
                known,
                None,
                180 - s,
                360 - s,
                [
                    "Angles on a straight line add up to 180°",
                    "Los ángulos sobre una recta suman 180°",
                    "Zuzen baten gaineko angeluen batura 180° da",
                    "Els angles sobre una recta sumen 180°",
                    "Os ángulos sobre unha recta suman 180°",
                ],
            )
        }
        1 | 5 => {
            let k = five(rng, 30, 150);
            let opposite = kind == 1;
            (
                AngleKind::Vertical,
                vec![k],
                Some(if opposite {
                    Position::Opposite
                } else {
                    Position::Adjacent
                }),
                if opposite { k } else { 180 - k },
                if opposite { 180 - k } else { k },
                if opposite {
                    [
                        "Vertically opposite angles are equal",
                        "Los ángulos opuestos por el vértice son iguales",
                        "Erpinez aurkako angeluak berdinak dira",
                        "Els angles oposats pel vèrtex són iguals",
                        "Os ángulos opostos polo vértice son iguais",
                    ]
                } else {
                    [
                        "Neighbouring angles on a straight line add up to 180°",
                        "Los ángulos contiguos sobre una recta suman 180°",
                        "Zuzen bateko angelu auzokideen batura 180° da",
                        "Els angles contigus sobre una recta sumen 180°",
                        "Os ángulos contiguos sobre unha recta suman 180°",
                    ]
                },
            )
        }
        2 | 7 => {
            let known = if kind == 7 {
                vec![90, five(rng, 20, 70)]
            } else {
                let a = five(rng, 25, 110);
                vec![a, five(rng, 25, 155 - a)]
            };
            let s: i64 = known.iter().sum();
            (
                AngleKind::Triangle,
                known,
                None,
                180 - s,
                360 - s,
                [
                    "The angles of a triangle add up to 180°",
                    "Los ángulos de un triángulo suman 180°",
                    "Triangelu baten angeluen batura 180° da",
                    "Els angles d’un triangle sumen 180°",
                    "Os ángulos dun triángulo suman 180°",
                ],
            )
        }
        _ => {
            let mut known = vec![five(rng, 60, 150), five(rng, 40, 120)];
            if kind == 6 {
                known.push(five(rng, 30, 80));
            }
            let s: i64 = known.iter().sum();
            (
                AngleKind::Point,
                known,
                None,
                360 - s,
                180 - s,
                [
                    "Angles around a point add up to 360°",
                    "Los ángulos alrededor de un punto suman 360°",
                    "Puntu baten inguruko angeluen batura 360° da",
                    "Els angles al voltant d’un punt sumen 360°",
                    "Os ángulos arredor dun punto suman 360°",
                ],
            )
        }
    };
    let f = match kind_f {
        AngleKind::Vertical if position == Some(Position::Opposite) => format!("x = {}", deg(ans)),
        AngleKind::Vertical => format!("x = {} = {}", minus_all(180, &known), deg(ans)),
        AngleKind::Point => format!("x = {} = {}", minus_all(360, &known), deg(ans)),
        _ => format!("x = {} = {}", minus_all(180, &known), deg(ans)),
    };
    let fig = Figure::Angles {
        kind: kind_f,
        known,
        unknown: "x".into(),
        position,
    };
    int_q(
        rng,
        wants_choice(i),
        angle_prompt(),
        "x = ?",
        ans,
        &[other, ans + 10, ans - 10],
        lead(lead_t, &f),
        fig,
    )
}

// ------------------------------------------------------------------ pythagoras

fn pyth_prompt(round: bool) -> L10n {
    let p = tr(
        "The triangle has a right angle. How long is side x? (in cm)",
        "El triángulo tiene un ángulo recto. ¿Cuánto mide el lado x? (en cm)",
        "Triangeluak angelu zuzen bat du. Zenbat neurtzen du x aldeak? (cm-tan)",
        "El triangle té un angle recte. Quant fa el costat x? (en cm)",
        "O triángulo ten un ángulo recto. Canto mide o lado x? (en cm)",
    );
    if round {
        super::join(
            &p,
            " ",
            &tr(
                "Round to 1 decimal place.",
                "Redondea a 1 decimal.",
                "Biribildu hamartar batera.",
                "Arrodoneix a 1 decimal.",
                "Arredonda a 1 decimal.",
            ),
        )
    } else {
        p
    }
}

pub(super) fn pythagoras<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let u = "cm";
    // hyp_asked, a (vertical leg CA or hypotenuse), b (base AB or known leg)
    let (hyp_asked, round) = match t {
        0 => (true, false),
        1 => (false, false),
        _ => (rng.gen_bool(0.5), true),
    };
    let pairs = leg_pairs();
    let (a, b, c) = if round {
        loop {
            let (a, b) = (rng.gen_range(2..=12), rng.gen_range(2..=12));
            let sq = a * a + b * b;
            let k = crate::diagnosis::problem::isqrt(sq);
            if k * k != sq && a != b {
                break (a, b, 0);
            }
        }
    } else {
        **pairs
            .iter()
            .filter(|x| x.2 <= 25)
            .collect::<Vec<_>>()
            .choose(rng)
            .unwrap()
    };
    let u2 = |v: i64| len(v, u);
    if hyp_asked {
        // legs: CA = a (vertical), AB = b
        let sq = a * a + b * b;
        let (val, tol) = geometry::sqrt_rounded(sq).unwrap();
        let fig = tri_fig(
            [[0.0, 0.0], [b as f64, 0.0], [0.0, a as f64]],
            Some("A"),
            false,
            None,
            labels([("AB", u2(b)), ("CA", u2(a)), ("BC", "x".into())]),
        );
        let root = if tol.is_some() {
            format!("x = √{sq} ≈ {} {u}", dec(val))
        } else {
            format!("x = √{sq} = {} {u}", dec(val))
        };
        let f = format!("x^2 = {b}^2 + {a}^2 = {} + {} = {sq}, {root}", b * b, a * a);
        let expl = lead(
            [
                "Pythagoras: the longest side squared is the sum of the squares of the other two",
                "Pitágoras: el lado mayor al cuadrado es la suma de los cuadrados de los otros dos",
                "Pitagoras: alderik luzeenaren karratua beste bien karratuen batura da",
                "Pitàgores: el costat més llarg al quadrat és la suma dels quadrats dels altres dos",
                "Pitágoras: o lado maior ao cadrado é a suma dos cadrados dos outros dous",
            ],
            &f,
        );
        pyth_question(rng, i, round, val, tol, &[a + b, sq], expl, fig)
    } else {
        // hypotenuse BC = h, known leg AB = b, unknown leg CA.
        let (h, leg) = if round {
            loop {
                let h = rng.gen_range(5..=15);
                let leg = rng.gen_range(2..h);
                let sq = h * h - leg * leg;
                let k = crate::diagnosis::problem::isqrt(sq);
                if k * k != sq {
                    break (h, leg);
                }
            }
        } else {
            (c, b)
        };
        let sq = h * h - leg * leg;
        let (val, tol) = geometry::sqrt_rounded(sq).unwrap();
        let other = (sq as f64).sqrt();
        let fig = tri_fig(
            [[0.0, 0.0], [leg as f64, 0.0], [0.0, other]],
            Some("A"),
            false,
            None,
            labels([("AB", u2(leg)), ("BC", u2(h)), ("CA", "x".into())]),
        );
        let root = if tol.is_some() {
            format!("x = √{sq} ≈ {} {u}", dec(val))
        } else {
            format!("x = √{sq} = {} {u}", dec(val))
        };
        let f = format!(
            "x^2 = {h}^2 {MINUS} {leg}^2 = {} {MINUS} {} = {sq}, {root}",
            h * h,
            leg * leg
        );
        let expl = lead(
            [
                "For a shorter side, subtract the squares",
                "Para un lado corto, resta los cuadrados",
                "Alde labur bat aurkitzeko, kendu karratuak",
                "Per a un costat curt, resta els quadrats",
                "Para un lado curto, resta os cadrados",
            ],
            &f,
        );
        let wrong_add = geometry::sqrt_rounded(h * h + leg * leg).map(|x| x.0);
        let mut m = vec![h - leg, sq];
        if let Some(w) = wrong_add.filter(|w| w.den == 1) {
            m.push(w.num as i64);
        }
        pyth_question(rng, i, round, val, tol, &m, expl, fig)
    }
}

#[allow(clippy::too_many_arguments)]
fn pyth_question<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    round: bool,
    val: Ratio,
    tol: Option<Ratio>,
    mistakes: &[i64],
    expl: L10n,
    fig: Figure,
) -> Question {
    if !round {
        return int_q(
            rng,
            wants_choice(i),
            pyth_prompt(false),
            "x = ?",
            val.num as i64,
            mistakes,
            expl,
            fig,
        );
    }
    let ans = dec(val);
    if wants_choice(i) {
        let mut cands: Vec<String> = mistakes.iter().map(|m| m.to_string()).collect();
        for d in [10, -10, 5] {
            if let Some(v) = eval::add(val, Ratio::new(d, 10).unwrap()) {
                cands.push(dec(v));
            }
        }
        let choices = ranked_choices(rng, &ans, cands);
        return choice_q(pyth_prompt(true), "x = ?".into(), choices, ans, Some(expl))
            .with_figure(fig);
    }
    let q = typed(
        Input::Decimal,
        pyth_prompt(true),
        "x = ?".into(),
        ans,
        Some(expl),
    )
    .with_figure(fig);
    match tol {
        Some(t) => q.with_tolerance(dec(t)),
        None => q,
    }
}

// ------------------------------------------------------------------ volume_cuboid

fn volume_prompt(n: T5, u: &str) -> L10n {
    tr(
        format!("What is the volume of {}? (in {u}³)", n[0]),
        format!("¿Cuál es el volumen {}? (en {u}³)", n[1]),
        format!("Zein da {} bolumena? ({u}³-tan)", n[2]),
        format!("Quin és el volum {}? (en {u}³)", n[3]),
        format!("Cal é o volume {}? (en {u}³)", n[4]),
    )
}

pub(super) fn volume_cuboid<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let c = wants_choice(i);
    let u = if t == 1 && rng.gen_bool(0.3) {
        "m"
    } else {
        "cm"
    };
    let cube = rng.gen_ratio(1, 4);
    let (l, w, h) = if cube {
        let s = rng.gen_range(2..=[5, 8, 10][t]);
        (s, s, s)
    } else {
        let r = [6, 10, 12][t];
        (
            rng.gen_range(2..=r),
            rng.gen_range(2..=r.min(8)),
            rng.gen_range(2..=r),
        )
    };
    let v = l * w * h;
    if t == 2 && !cube && rng.gen_bool(0.6) {
        // Missing edge: the height is x.
        let fig = Figure::Cuboid {
            l,
            w,
            h,
            labels: labels([("l", len(l, u)), ("w", len(w, u)), ("h", "x".into())]),
        };
        let base = l * w;
        let f = format!("{l} × {w} × x = {base} × x = {v}, x = {v} ÷ {base} = {h} {u}");
        let expl = lead(
            [
                "Volume = length × width × height",
                "Volumen = largo × ancho × alto",
                "Bolumena = luzera × zabalera × altuera",
                "Volum = llargada × amplada × alçada",
                "Volume = longo × ancho × alto",
            ],
            &f,
        );
        let prompt = tr(
            format!("The volume of the cuboid is {v} {u}³. How long is edge x? (in {u})"),
            format!("El volumen del ortoedro es {v} {u}³. ¿Cuánto mide la arista x? (en {u})"),
            format!("Ortoedroaren bolumena {v} {u}³ da. Zenbat neurtzen du x ertzak? ({u}-tan)"),
            format!("El volum de l’ortoedre és {v} {u}³. Quant fa l’aresta x? (en {u})"),
            format!("O volume do ortoedro é {v} {u}³. Canto mide a aresta x? (en {u})"),
        );
        return int_q(
            rng,
            c,
            prompt,
            &format!("V = {v} {u}³, x = ?"),
            h,
            &[v - base, v / l, v - l - w],
            expl,
            fig,
        );
    }
    let lab = if cube {
        labels([("l", len(l, u))])
    } else {
        labels([("l", len(l, u)), ("w", len(w, u)), ("h", len(h, u))])
    };
    let fig = Figure::Cuboid {
        l,
        w,
        h,
        labels: lab,
    };
    let (name, lead_t, m) = if cube {
        (
            CUBE,
            [
                "All edges of a cube are equal: side × side × side",
                "Todas las aristas de un cubo son iguales: lado × lado × lado",
                "Kubo baten ertz guztiak berdinak dira: aldea × aldea × aldea",
                "Totes les arestes d’un cub són iguals: costat × costat × costat",
                "Todas as arestas dun cubo son iguais: lado × lado × lado",
            ],
            vec![3 * l, l * l, 6 * l * l],
        )
    } else {
        (
            CUBOID,
            [
                "Length × width × height",
                "Largo × ancho × alto",
                "Luzera × zabalera × altuera",
                "Llargada × amplada × alçada",
                "Longo × ancho × alto",
            ],
            vec![l * w, l + w + h, l * h, 2 * (l * w + l * h + w * h)],
        )
    };
    let expl = lead(lead_t, &format!("V = {l} × {w} × {h} = {v} {u}³"));
    int_q(rng, c, volume_prompt(name, u), "V = ?", v, &m, expl, fig)
}
