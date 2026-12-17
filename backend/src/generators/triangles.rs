//! World 8, cycle 37: `triangle_angle_sum` — the three angles of a triangle add up to 180°.
//! Missing angles, right and isosceles triangles, "can these angles form a triangle?",
//! angles written with x and exterior angles (docs/API.md "World 8 triangle angle sum
//! notation"). Every question but the true/false ones has a `triangle` figure drawn to scale
//! with the given angles marked and the unknown labelled `?`.

use super::{choice_q, ranked_choices, tier, tr, typed, wants_choice, Input, Question, MINUS};
use crate::figure::{Exterior, Figure, Labels};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// The angle sign of the expressions (U+2220).
pub const ANGLE: &str = "\u{2220}";
const VERTS: [&str; 3] = ["A", "B", "C"];

/// Degrees as written: `50°`.
fn deg(v: i64) -> String {
    format!("{v}°")
}

/// A random multiple of `step` in `lo..=hi` (`lo` rounded up to a multiple).
fn pick<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64, step: i64) -> i64 {
    let lo = (lo + step - 1) / step;
    let hi = hi / step;
    rng.gen_range(lo..=hi.max(lo)) * step
}

/// The vertices A = (0, 0), B = (10, 0) and C above AB for the angles `a` at A and `b` at B
/// (both acute), rounded to 2 decimals like every figure.
pub(crate) fn triangle_points(a: i64, b: i64) -> [[f64; 2]; 3] {
    let (ta, tb) = ((a as f64).to_radians().tan(), (b as f64).to_radians().tan());
    let x = 10.0 * tb / (ta + tb);
    let r = |v: f64| (v * 100.0).round() / 100.0;
    [[0.0, 0.0], [10.0, 0.0], [r(x), r(x * ta)]]
}

/// The triangle figure for the angles `[a, b, c]` at A, B, C with the given angle labels.
fn figure(angles: [i64; 3], marks: &[(&str, String)], isosceles: bool, exterior: bool) -> Figure {
    let right = angles[2] == 90 && !marks.iter().any(|(v, _)| *v == "C");
    Figure::Triangle {
        points: triangle_points(angles[0], angles[1]),
        right_angle: right.then(|| "C".to_string()),
        height: false,
        highlight: None,
        labels: Labels::new(),
        angles: marks
            .iter()
            .map(|(v, t)| (v.to_string(), t.clone()))
            .collect(),
        names: true,
        equal_sides: if isosceles {
            vec!["BC".into(), "CA".into()]
        } else {
            Vec::new()
        },
        exterior: exterior.then(|| Exterior {
            at: "B".into(),
            label: "?".into(),
        }),
    }
}

fn find_prompt() -> L10n {
    tr(
        "Find the angle marked ? (in degrees).",
        "Halla el ángulo marcado con ? (en grados).",
        "Aurkitu ? ikurrarekin markatutako angelua (gradutan).",
        "Troba l’angle marcat amb ? (en graus).",
        "Acha o ángulo marcado con ? (en graos).",
    )
}

/// `lead` + " " + the find prompt.
fn with_lead(lead: [&str; 5]) -> L10n {
    let f = find_prompt();
    tr(
        format!("{} {}", lead[0], f.en),
        format!("{} {}", lead[1], f.es),
        format!("{} {}", lead[2], f.eu),
        format!("{} {}", lead[3], f.ca),
        format!("{} {}", lead[4], f.gl),
    )
}

/// `lead: chain` in every language.
fn expl(lead: [&str; 5], chain: &str) -> L10n {
    tr(
        format!("{}: {chain}", lead[0]),
        format!("{}: {chain}", lead[1]),
        format!("{}: {chain}", lead[2]),
        format!("{}: {chain}", lead[3]),
        format!("{}: {chain}", lead[4]),
    )
}

const SUM_180: [&str; 5] = [
    "The angles of a triangle add up to 180°",
    "Los ángulos de un triángulo suman 180°",
    "Triangelu baten angeluen batura 180° da",
    "Els angles d’un triangle sumen 180°",
    "Os ángulos dun triángulo suman 180°",
];

/// A whole-number answer, typed or as a choice among the typical mistakes (all positive).
#[allow(clippy::too_many_arguments)]
fn num_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    answer: i64,
    mistakes: &[i64],
    explanation: L10n,
    fig: Figure,
) -> Question {
    let q = if choice {
        let mut cands: Vec<String> = mistakes
            .iter()
            .filter(|m| **m > 0 && **m < 360)
            .map(|m| m.to_string())
            .collect();
        for d in [10, -10, 5, -5, 20, 1, 2] {
            if answer + d > 0 {
                cands.push((answer + d).to_string());
            }
        }
        let choices = ranked_choices(rng, &answer.to_string(), cands);
        choice_q(
            prompt,
            expression,
            choices,
            answer.to_string(),
            Some(explanation),
        )
    } else {
        typed(
            Input::Integer,
            prompt,
            expression,
            answer.to_string(),
            Some(explanation),
        )
    };
    q.with_figure(fig)
}

/// `∠A = 50°, ∠B = 60°, ∠C = ?`: the known angles in vertex order, then the asked one.
fn expression(known: &[(&str, String)], asked: &str) -> String {
    let mut parts: Vec<String> = known
        .iter()
        .map(|(v, t)| format!("{ANGLE}{v} = {t}"))
        .collect();
    parts.push(format!("{asked} = ?"));
    parts.join(", ")
}

/// Three whole angles (multiples of `step`, each at least `min`, none 90°, not all 60°) that
/// add up to 180°, the largest last (at C, so A and B are acute).
fn three_angles<R: Rng + ?Sized>(rng: &mut R, step: i64, min: i64) -> [i64; 3] {
    loop {
        let a = pick(rng, min, 180 - 2 * min, step);
        let b = pick(rng, min, 180 - a - min, step);
        let c = 180 - a - b;
        if c < min || [a, b, c].contains(&90) || (a == 60 && b == 60) {
            continue;
        }
        let mut v = [a, b, c];
        v.sort_unstable();
        if rng.gen_bool(0.5) {
            v.swap(0, 1);
        }
        return v;
    }
}

/// Two angles given, find the third.
fn missing<R: Rng + ?Sized>(rng: &mut R, choice: bool, step: i64, min: i64) -> Question {
    let ang = three_angles(rng, step, min);
    let u = rng.gen_range(0..3);
    let known: Vec<(&str, String)> = (0..3)
        .filter(|i| *i != u)
        .map(|i| (VERTS[i], deg(ang[i])))
        .collect();
    let ks: Vec<i64> = (0..3).filter(|i| *i != u).map(|i| ang[i]).collect();
    let (k1, k2) = (ks[0], ks[1]);
    let ans = ang[u];
    let mut marks = known.clone();
    marks.push((VERTS[u], "?".into()));
    let chain = format!(
        "? = 180° {MINUS} {} {MINUS} {} = {}",
        deg(k1),
        deg(k2),
        deg(ans)
    );
    num_q(
        rng,
        choice,
        find_prompt(),
        expression(&known, &format!("{ANGLE}{}", VERTS[u])),
        ans,
        &[180 - k1, 180 - k2, k1 + k2, 360 - k1 - k2],
        expl(SUM_180, &chain),
        figure(ang, &marks, false, false),
    )
}

/// A right triangle (right angle at C), one acute angle given.
fn right<R: Rng + ?Sized>(rng: &mut R, choice: bool, step: i64) -> Question {
    let a = pick(rng, 20, 70, step);
    let ang = [a, 90 - a, 90];
    let (k, u) = if rng.gen_bool(0.5) { (0, 1) } else { (1, 0) };
    let known = vec![(VERTS[k], deg(ang[k])), ("C", deg(90))];
    let ans = ang[u];
    let marks = vec![(VERTS[k], deg(ang[k])), (VERTS[u], "?".to_string())];
    let chain = format!("? = 90° {MINUS} {} = {}", deg(ang[k]), deg(ans));
    num_q(
        rng,
        choice,
        with_lead([
            "The triangle has a right angle at C.",
            "El triángulo tiene un ángulo recto en C.",
            "Triangeluak angelu zuzen bat du C erpinean.",
            "El triangle té un angle recte a C.",
            "O triángulo ten un ángulo recto en C.",
        ]),
        expression(&known, &format!("{ANGLE}{}", VERTS[u])),
        ans,
        &[180 - ang[k], 90 + ang[k], 270 - ang[k]],
        expl(
            [
                "The angles add up to 180° and the right angle is 90°, so the two acute angles add up to 90°",
                "Los ángulos suman 180° y el recto mide 90°, así que los dos agudos suman 90°",
                "Angeluen batura 180° da eta angelu zuzenak 90° neurtzen du; beraz, bi angelu zorrotzen batura 90° da",
                "Els angles sumen 180° i el recte fa 90°, així que els dos aguts sumen 90°",
                "Os ángulos suman 180° e o recto mide 90°, así que os dous agudos suman 90°",
            ],
            &chain,
        ),
        figure(ang, &marks, false, false),
    )
}

const ISOSCELES: [&str; 5] = [
    "The triangle is isosceles: BC = CA.",
    "El triángulo es isósceles: BC = CA.",
    "Triangelua isoszelea da: BC = CA.",
    "El triangle és isòsceles: BC = CA.",
    "O triángulo é isóscele: BC = CA.",
];

const ISO_EXPR: &str = "BC = CA";

/// Isosceles (apex C), the apex angle given: find a base angle.
fn iso_apex<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let apex = loop {
        let v = pick(rng, 20, 150, 2);
        if v != 60 {
            break v;
        }
    };
    let base = (180 - apex) / 2;
    let ang = [base, base, apex];
    let u = if rng.gen_bool(0.5) { "A" } else { "B" };
    let apex_mark = if apex == 90 {
        // The right-angle square marks C.
        vec![]
    } else {
        vec![("C", deg(apex))]
    };
    let mut marks = apex_mark;
    marks.push(("A", "?".into()));
    marks.push(("B", "?".into()));
    let chain = format!("? = (180° {MINUS} {}) ÷ 2 = {}", deg(apex), deg(base));
    let expr = format!("{ISO_EXPR}, {ANGLE}C = {}, {ANGLE}{u} = ?", deg(apex));
    num_q(
        rng,
        choice,
        with_lead(ISOSCELES),
        expr,
        base,
        &[180 - apex, 180 - 2 * apex, (360 - apex) / 2, apex],
        expl(
            [
                "The two base angles of an isosceles triangle are equal",
                "Los dos ángulos de la base de un triángulo isósceles son iguales",
                "Triangelu isoszele baten oinarriko bi angeluak berdinak dira",
                "Els dos angles de la base d’un triangle isòsceles són iguals",
                "Os dous ángulos da base dun triángulo isóscele son iguais",
            ],
            &chain,
        ),
        figure(ang, &marks, true, false),
    )
}

/// Isosceles (apex C), a base angle given: find the apex angle.
fn iso_base<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let base = loop {
        let v = pick(rng, 20, 85, 1);
        if v != 60 && v != 45 {
            break v;
        }
    };
    let apex = 180 - 2 * base;
    let ang = [base, base, apex];
    let g = if rng.gen_bool(0.5) { "A" } else { "B" };
    let marks = vec![(g, deg(base)), ("C", "?".to_string())];
    let chain = format!("? = 180° {MINUS} 2 × {} = {}", deg(base), deg(apex));
    let expr = format!("{ISO_EXPR}, {ANGLE}{g} = {}, {ANGLE}C = ?", deg(base));
    num_q(
        rng,
        choice,
        with_lead(ISOSCELES),
        expr,
        apex,
        &[180 - base, (180 - base) / 2, 360 - 2 * base, base],
        {
            let b = deg(base);
            tr(
                format!("The base angles of an isosceles triangle are equal, so both are {b}: {chain}"),
                format!("Los ángulos de la base de un triángulo isósceles son iguales; los dos miden {b}: {chain}"),
                format!("Triangelu isoszele baten oinarriko angeluak berdinak dira; biek {b} neurtzen dute: {chain}"),
                format!("Els angles de la base d’un triangle isòsceles són iguals; tots dos fan {b}: {chain}"),
                format!("Os ángulos da base dun triángulo isóscele son iguais; os dous miden {b}: {chain}"),
            )
        },
        figure(ang, &marks, true, false),
    )
}

/// "True or false? A triangle can have these three angles."
fn true_false<R: Rng + ?Sized>(rng: &mut R, step: i64) -> Question {
    let mut ang = three_angles(rng, step, 15).to_vec();
    if rng.gen_bool(0.5) {
        // Change one angle so that they no longer add up to 180°.
        loop {
            let i = rng.gen_range(0..3);
            let d = *[5, -5, 10, -10, 20, -20, 30].choose(rng).unwrap();
            let v = ang[i] + d;
            if (5..=170).contains(&v) {
                ang[i] = v;
                break;
            }
        }
    }
    ang.shuffle(rng);
    let sum: i64 = ang.iter().sum();
    let ok = sum == 180;
    let expr = ang
        .iter()
        .zip(VERTS)
        .map(|(a, v)| format!("{ANGLE}{v} = {}", deg(*a)))
        .collect::<Vec<_>>()
        .join(", ");
    let chain = format!(
        "{} + {} + {} = {}",
        deg(ang[0]),
        deg(ang[1]),
        deg(ang[2]),
        deg(sum)
    );
    let e = if ok {
        tr(
            format!("{chain}, so these can be the angles of a triangle."),
            format!("{chain}, así que pueden ser los ángulos de un triángulo."),
            format!("{chain}; beraz, triangelu baten angeluak izan daitezke."),
            format!("{chain}, així que poden ser els angles d’un triangle."),
            format!("{chain}, así que poden ser os ángulos dun triángulo."),
        )
    } else {
        tr(
            format!("{chain}, not 180°, so no triangle has these angles."),
            format!("{chain}, no 180°, así que ningún triángulo tiene estos ángulos."),
            format!("{chain}, ez 180°; beraz, ez dago angelu hauek dituen triangelurik."),
            format!("{chain}, no 180°, així que cap triangle no té aquests angles."),
            format!("{chain}, non 180°, así que ningún triángulo ten estes ángulos."),
        )
    };
    choice_q(
        tr(
            "True or false? A triangle can have these three angles.",
            "¿Verdadero o falso? Un triángulo puede tener estos tres ángulos.",
            "Egia ala faltsua? Triangelu batek hiru angelu hauek izan ditzake.",
            "Vertader o fals? Un triangle pot tenir aquests tres angles.",
            "Verdadeiro ou falso? Un triángulo pode ter estes tres ángulos.",
        ),
        expr,
        vec!["T".into(), "F".into()],
        if ok { "T" } else { "F" }.into(),
        Some(e),
    )
}

/// `kx + b` as written: `x`, `2x`, `x + 20`, `2x − 10`.
pub(crate) fn lin_text(k: i64, b: i64) -> String {
    let head = if k == 1 {
        "x".to_string()
    } else {
        format!("{k}x")
    };
    match b {
        0 => head,
        b if b > 0 => format!("{head} + {b}"),
        b => format!("{head} {MINUS} {}", -b),
    }
}

/// The angles written with x: find x.
fn algebra<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    // (k, b) per angle, and x.
    let (terms, x) = loop {
        if rng.gen_bool(0.5) {
            // k1·x, k2·x, k3·x with k1 + k2 + k3 dividing 180.
            let ks = [
                rng.gen_range(1..=4),
                rng.gen_range(1..=5),
                rng.gen_range(1..=6),
            ];
            let sum: i64 = ks.iter().sum();
            if 180 % sum != 0 || (ks[0] == ks[1] && ks[1] == ks[2]) {
                continue;
            }
            let x = 180 / sum;
            break (ks.map(|k| (k, 0)), x);
        }
        let ks = [1, rng.gen_range(1..=2), rng.gen_range(1..=2)];
        let x = rng.gen_range(15..=50);
        let b1 = pick(rng, -20, 40, 5);
        let b2 = pick(rng, -20, 40, 5);
        let b3 = 180 - (ks[0] + ks[1] + ks[2]) * x - b1 - b2;
        if b3.abs() > 80 || (b1 == 0 && b2 == 0 && b3 == 0) {
            continue;
        }
        break ([(ks[0], b1), (ks[1], b2), (ks[2], b3)], x);
    };
    let mut terms = terms.to_vec();
    terms.shuffle(rng);
    let val = |t: &(i64, i64)| t.0 * x + t.1;
    if terms.iter().any(|t| val(t) < 15 || val(t) == 90) {
        return algebra(rng, choice);
    }
    // Largest angle at C (A and B acute).
    terms.sort_by_key(val);
    if rng.gen_bool(0.5) {
        terms.swap(0, 1);
    }
    let ang = [val(&terms[0]), val(&terms[1]), val(&terms[2])];
    if ang[2] == 90 || (ang[0] == ang[1] && ang[1] == ang[2]) {
        return algebra(rng, choice);
    }
    let texts: Vec<String> = terms.iter().map(|t| lin_text(t.0, t.1)).collect();
    let marks: Vec<(&str, String)> = VERTS.iter().copied().zip(texts.iter().cloned()).collect();
    let expr = format!(
        "{}, x = ?",
        marks
            .iter()
            .map(|(v, t)| format!("{ANGLE}{v} = {t}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let k: i64 = terms.iter().map(|t| t.0).sum();
    let b: i64 = terms.iter().map(|t| t.1).sum();
    let sum_text = texts
        .iter()
        .map(|t| {
            if t.contains(' ') {
                format!("({t})")
            } else {
                t.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" + ");
    let chain = if b == 0 {
        format!("{sum_text} = 180 → {k}x = 180 → x = {x}")
    } else {
        format!(
            "{sum_text} = 180 → {} = 180 → {k}x = {} → x = {x}",
            lin_text(k, b),
            180 - b
        )
    };
    let mut mistakes: Vec<i64> = ang.to_vec();
    if (360 - b) % k == 0 {
        mistakes.push((360 - b) / k);
    }
    num_q(
        rng,
        choice,
        tr(
            "The angles of the triangle are written with x. Find x.",
            "Los ángulos del triángulo están escritos con x. Halla x.",
            "Triangeluaren angeluak x-rekin idatzita daude. Aurkitu x.",
            "Els angles del triangle estan escrits amb x. Troba x.",
            "Os ángulos do triángulo están escritos con x. Acha x.",
        ),
        expr,
        x,
        &mistakes,
        expl(SUM_180, &chain),
        figure(ang, &marks, false, false),
    )
}

/// The exterior angle at B (AB extended to D) from the two opposite interior angles A and C.
fn exterior<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (a, b, c) = loop {
        let a = pick(rng, 20, 85, 1);
        let c = pick(rng, 20, 130, 1);
        let b = 180 - a - c;
        if (20..=85).contains(&b) && c != 90 {
            break (a, b, c);
        }
    };
    let ans = a + c;
    let known = vec![("A", deg(a)), ("C", deg(c))];
    let chain = format!("? = {} + {} = {}", deg(a), deg(c), deg(ans));
    num_q(
        rng,
        choice,
        tr(
            "Side AB is extended to D. Find the exterior angle ∠CBD marked ? (in degrees).",
            "El lado AB se prolonga hasta D. Halla el ángulo exterior ∠CBD marcado con ? (en grados).",
            "AB aldea D-raino luzatzen da. Aurkitu ? ikurrarekin markatutako ∠CBD kanpo-angelua (gradutan).",
            "El costat AB es prolonga fins a D. Troba l’angle exterior ∠CBD marcat amb ? (en graus).",
            "O lado AB prolóngase ata D. Acha o ángulo exterior ∠CBD marcado con ? (en graos).",
        ),
        expression(&known, &format!("{ANGLE}CBD")),
        ans,
        &[b, 360 - a - c, 180 - a, 180 - c],
        expl(
            [
                "An exterior angle equals the sum of the two opposite interior angles",
                "Un ángulo exterior es igual a la suma de los dos ángulos interiores opuestos",
                "Kanpo-angelu bat aurkako bi barne-angeluen baturaren berdina da",
                "Un angle exterior és igual a la suma dels dos angles interiors oposats",
                "Un ángulo exterior é igual á suma dos dous ángulos interiores opostos",
            ],
            &chain,
        ),
        figure([a, b, c], &known, false, true),
    )
}

pub(super) fn triangle_angle_sum<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let c = wants_choice(i);
    match tier(i, n) {
        0 => {
            if rng.gen_bool(0.6) {
                missing(rng, c, 5, 20)
            } else {
                right(rng, c, 5)
            }
        }
        1 => match rng.gen_range(0..5) {
            0 => iso_apex(rng, c),
            1 => iso_base(rng, c),
            2 => true_false(rng, 5),
            3 => right(rng, c, 1),
            _ => missing(rng, c, 1, 15),
        },
        _ => match rng.gen_range(0..5) {
            0 | 1 => algebra(rng, c),
            2 | 3 => exterior(rng, c),
            _ => true_false(rng, 1),
        },
    }
}
