//! Cycle 37, `triangle_angle_sum`: a stored question recovered from its expression (docs/API.md
//! "World 8 triangle angle sum notation"), solved independently of the generator, plus the
//! mistake heuristics (subtracting only one angle, adding instead of subtracting, 360° instead
//! of 180°, isosceles apex/base mix-ups, the interior instead of the exterior angle, an angle
//! instead of x, and true/false without checking the sum).

use super::problem::Ans;
use super::{eval, l5, off_by_ten, Cand, Given};
use crate::answer::Ratio;

/// Skill keys handled here.
pub const KEYS: &[&str] = &["triangle_angle_sum"];

const MINUS: &str = "\u{2212}";
const ANGLE: char = '\u{2220}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tri {
    /// Two angles given (neither 90°), find the third.
    Missing { k1: i64, k2: i64 },
    /// Right triangle: one acute angle given.
    Right { acute: i64 },
    /// Isosceles, apex angle given: a base angle.
    IsoApex { apex: i64 },
    /// Isosceles, a base angle given: the apex angle.
    IsoBase { base: i64 },
    /// The angles as `k·x + b`: find x.
    Algebra { terms: Vec<(i64, i64)> },
    /// The exterior angle at B from the interior angles at A and C.
    Exterior { a: i64, c: i64 },
    /// True/false: can a triangle have these angles?
    Possible { angles: [i64; 3] },
}

/// `50°` → 50.
fn degrees(s: &str) -> Option<i64> {
    let v: i64 = s.trim().strip_suffix('°')?.parse().ok()?;
    (v > 0 && v < 360).then_some(v)
}

/// `∠A = 50°` → ("A", "50°").
fn angle_part(s: &str) -> Option<(&str, &str)> {
    let (l, r) = s.split_once(" = ")?;
    Some((l.trim().strip_prefix(ANGLE)?, r.trim()))
}

/// `x`, `2x`, `x + 20`, `2x − 10` → (k, b).
pub fn lin(s: &str) -> Option<(i64, i64)> {
    let s = s.replace(MINUS, "-");
    let (head, b) = match s.split_once(' ') {
        None => (s.as_str(), 0),
        Some((h, rest)) => {
            let (sign, v) = rest.split_once(' ')?;
            let v: i64 = v.parse().ok()?;
            (
                h,
                match sign {
                    "+" => v,
                    "-" => -v,
                    _ => return None,
                },
            )
        }
    };
    let k = head.strip_suffix('x')?;
    let k: i64 = if k.is_empty() { 1 } else { k.parse().ok()? };
    (k > 0).then_some((k, b))
}

pub fn parse(e: &str) -> Option<Tri> {
    let parts: Vec<&str> = e.trim().split(", ").collect();
    let distinct = |vs: &[&str]| {
        vs.iter().all(|v| ["A", "B", "C"].contains(v))
            && (0..vs.len()).all(|i| !vs[i + 1..].contains(&vs[i]))
    };
    if parts.first() == Some(&"BC = CA") {
        let [_, given, asked] = parts.as_slice() else {
            return None;
        };
        let (gv, gt) = angle_part(given)?;
        let (av, at) = angle_part(asked)?;
        (at == "?").then_some(())?;
        let g = degrees(gt)?;
        return match (gv, av) {
            ("C", "A" | "B") if g < 180 => Some(Tri::IsoApex { apex: g }),
            ("A" | "B", "C") if g < 90 => Some(Tri::IsoBase { base: g }),
            _ => None,
        };
    }
    match parts.as_slice() {
        [a, b, c, "x = ?"] => {
            let ps = [angle_part(a)?, angle_part(b)?, angle_part(c)?];
            distinct(&ps.map(|p| p.0)).then_some(())?;
            let terms = ps.iter().map(|p| lin(p.1)).collect::<Option<Vec<_>>>()?;
            Some(Tri::Algebra { terms })
        }
        [a, c, last] if *last == format!("{ANGLE}CBD = ?") => {
            let (va, ta) = angle_part(a)?;
            let (vc, tc) = angle_part(c)?;
            (va == "A" && vc == "C").then_some(())?;
            let (a, c) = (degrees(ta)?, degrees(tc)?);
            (a + c < 180).then_some(Tri::Exterior { a, c })
        }
        [k1, k2, asked] if asked.ends_with(" = ?") => {
            let (v1, t1) = angle_part(k1)?;
            let (v2, t2) = angle_part(k2)?;
            let (va, _) = angle_part(asked)?;
            distinct(&[v1, v2, va]).then_some(())?;
            let (k1, k2) = (degrees(t1)?, degrees(t2)?);
            (k1 + k2 < 180).then_some(())?;
            match (k1, k2) {
                (90, a) | (a, 90) => Some(Tri::Right { acute: a }),
                _ => Some(Tri::Missing { k1, k2 }),
            }
        }
        [a, b, c] => {
            let ps = [angle_part(a)?, angle_part(b)?, angle_part(c)?];
            distinct(&ps.map(|p| p.0)).then_some(())?;
            let mut angles = [0; 3];
            for (i, p) in ps.iter().enumerate() {
                angles[i] = degrees(p.1)?;
            }
            Some(Tri::Possible { angles })
        }
        _ => None,
    }
}

fn q(n: i64, d: i64) -> Option<Ratio> {
    Ratio::new(n as i128, d as i128)
}

impl Tri {
    pub fn answer(&self) -> Option<Ans> {
        let num = |v: i64| (v > 0).then(|| Ans::Num(eval::int(v)));
        match self {
            Tri::Missing { k1, k2 } => num(180 - k1 - k2),
            Tri::Right { acute } => num(90 - acute),
            Tri::IsoApex { apex } => Some(Ans::Num(q(180 - apex, 2)?)),
            Tri::IsoBase { base } => num(180 - 2 * base),
            Tri::Algebra { terms } => {
                let k: i64 = terms.iter().map(|t| t.0).sum();
                let b: i64 = terms.iter().map(|t| t.1).sum();
                Some(Ans::Num(q(180 - b, k)?))
            }
            Tri::Exterior { a, c } => num(a + c),
            Tri::Possible { angles } => Some(Ans::Text(
                if angles.iter().sum::<i64>() == 180 {
                    "T"
                } else {
                    "F"
                }
                .into(),
            )),
        }
    }
}

fn d(v: i64) -> String {
    format!("{v}°")
}

fn wrong_total(chain: &str) -> crate::l10n::L10n {
    l5!(
        "The angles of a triangle add up to 180°, not 360°: {chain}.",
        "Los ángulos de un triángulo suman 180°, no 360°: {chain}.",
        "Triangelu baten angeluen batura 180° da, ez 360°: {chain}.",
        "Els angles d’un triangle sumen 180°, no 360°: {chain}.",
        "Os ángulos dun triángulo suman 180°, non 360°: {chain}.",
    )
}

fn slips(ans: i64, chain: &str, out: &mut Vec<Cand>) {
    for g in [ans + 10, ans - 10] {
        if g > 0 {
            out.push(Cand::int(
                "off_by_ten",
                g,
                off_by_ten(&g.to_string(), chain),
            ));
        }
    }
}

/// `kx + b` as written (own copy of the notation).
fn lin_text(k: i64, b: i64) -> String {
    let h = if k == 1 { "x".into() } else { format!("{k}x") };
    match b {
        0 => h,
        b if b > 0 => format!("{h} + {b}"),
        b => format!("{h} {MINUS} {}", -b),
    }
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Tri(t) = p else {
        return;
    };
    match t {
        Tri::Missing { k1, k2 } => {
            let (k1, k2) = (*k1, *k2);
            let ans = 180 - k1 - k2;
            let chain = format!("? = 180° {MINUS} {} {MINUS} {} = {}", d(k1), d(k2), d(ans));
            for (k, other) in [(k1, k2), (k2, k1)] {
                let (dk, dother) = (d(k), d(other));
                out.push(Cand::int(
                    "subtracted_one_angle",
                    180 - k,
                    l5!(
                        "You subtracted only {dk} from 180°. Subtract both known angles, {dk} and {dother}: {chain}.",
                        "Has restado solo {dk} a 180°. Resta los dos ángulos conocidos, {dk} y {dother}: {chain}.",
                        "180°-ri {dk} bakarrik kendu diozu. Kendu ezagutzen diren bi angeluak, {dk} eta {dother}: {chain}.",
                        "Has restat només {dk} a 180°. Resta els dos angles coneguts, {dk} i {dother}: {chain}.",
                        "Restaches só {dk} a 180°. Resta os dous ángulos coñecidos, {dk} e {dother}: {chain}.",
                    ),
                ));
            }
            let s = d(k1 + k2);
            let (d1, d2) = (d(k1), d(k2));
            out.push(Cand::int(
                "known_angles_added",
                k1 + k2,
                l5!(
                    "{d1} + {d2} = {s} is the two known angles together. The third angle is what is left of 180°: {chain}.",
                    "{d1} + {d2} = {s} son los dos ángulos conocidos juntos. El tercer ángulo es lo que falta hasta 180°: {chain}.",
                    "{d1} + {d2} = {s} ezagutzen diren bi angeluak batera dira. Hirugarren angelua 180° arte falta dena da: {chain}.",
                    "{d1} + {d2} = {s} són els dos angles coneguts junts. El tercer angle és el que falta fins a 180°: {chain}.",
                    "{d1} + {d2} = {s} son os dous ángulos coñecidos xuntos. O terceiro ángulo é o que falta ata 180°: {chain}.",
                ),
            ));
            out.push(Cand::int(
                "wrong_angle_total",
                360 - k1 - k2,
                wrong_total(&chain),
            ));
            slips(ans, &chain, out);
        }
        Tri::Right { acute } => {
            let a = *acute;
            let ans = 90 - a;
            let da = d(a);
            let chain = format!("? = 180° {MINUS} 90° {MINUS} {da} = {}", d(ans));
            out.push(Cand::int(
                "subtracted_one_angle",
                180 - a,
                l5!(
                    "You subtracted only {da} from 180°. The right angle (90°) is one of the three angles too: {chain}.",
                    "Has restado solo {da} a 180°. El ángulo recto (90°) también es uno de los tres ángulos: {chain}.",
                    "180°-ri {da} bakarrik kendu diozu. Angelu zuzena (90°) ere hiru angeluetako bat da: {chain}.",
                    "Has restat només {da} a 180°. L’angle recte (90°) també és un dels tres angles: {chain}.",
                    "Restaches só {da} a 180°. O ángulo recto (90°) tamén é un dos tres ángulos: {chain}.",
                ),
            ));
            let s = d(90 + a);
            out.push(Cand::int(
                "known_angles_added",
                90 + a,
                l5!(
                    "90° + {da} = {s} is the two known angles together. The third angle is what is left of 180°: {chain}.",
                    "90° + {da} = {s} son los dos ángulos conocidos juntos. El tercer ángulo es lo que falta hasta 180°: {chain}.",
                    "90° + {da} = {s} ezagutzen diren bi angeluak batera dira. Hirugarren angelua 180° arte falta dena da: {chain}.",
                    "90° + {da} = {s} són els dos angles coneguts junts. El tercer angle és el que falta fins a 180°: {chain}.",
                    "90° + {da} = {s} son os dous ángulos coñecidos xuntos. O terceiro ángulo é o que falta ata 180°: {chain}.",
                ),
            ));
            out.push(Cand::int("wrong_angle_total", 270 - a, wrong_total(&chain)));
            slips(ans, &chain, out);
        }
        Tri::IsoApex { apex } => {
            let a = *apex;
            if a % 2 != 0 {
                return;
            }
            let ans = (180 - a) / 2;
            let (da, two) = (d(a), d(180 - a));
            let chain = format!("? = (180° {MINUS} {da}) ÷ 2 = {}", d(ans));
            out.push(Cand::int(
                "forgot_to_halve",
                180 - a,
                l5!(
                    "180° {MINUS} {da} = {two} is both base angles together. They are equal, so each one is half of it: {chain}.",
                    "180° {MINUS} {da} = {two} son los dos ángulos de la base juntos. Son iguales, así que cada uno es la mitad: {chain}.",
                    "180° {MINUS} {da} = {two} oinarriko bi angeluak batera dira. Berdinak dira; beraz, bakoitza erdia da: {chain}.",
                    "180° {MINUS} {da} = {two} són els dos angles de la base junts. Són iguals, així que cadascun n’és la meitat: {chain}.",
                    "180° {MINUS} {da} = {two} son os dous ángulos da base xuntos. Son iguais, así que cada un é a metade: {chain}.",
                ),
            ));
            if 180 - 2 * a > 0 {
                out.push(Cand::int(
                    "isosceles_apex_base_confused",
                    180 - 2 * a,
                    l5!(
                        "{da} is the angle at C, between the two equal sides; it is not a base angle. The two base angles, A and B, are the equal ones: {chain}.",
                        "{da} es el ángulo en C, entre los dos lados iguales; no es un ángulo de la base. Los iguales son los dos ángulos de la base, A y B: {chain}.",
                        "{da} C erpineko angelua da, bi alde berdinen artekoa; ez da oinarriko angelu bat. Oinarriko bi angeluak, A eta B, dira berdinak: {chain}.",
                        "{da} és l’angle a C, entre els dos costats iguals; no és un angle de la base. Els iguals són els dos angles de la base, A i B: {chain}.",
                        "{da} é o ángulo en C, entre os dous lados iguais; non é un ángulo da base. Os iguais son os dous ángulos da base, A e B: {chain}.",
                    ),
                ));
            }
            out.push(Cand::int(
                "wrong_angle_total",
                (360 - a) / 2,
                wrong_total(&chain),
            ));
            slips(ans, &chain, out);
        }
        Tri::IsoBase { base } => {
            let b = *base;
            let ans = 180 - 2 * b;
            let db = d(b);
            let chain = format!("? = 180° {MINUS} 2 × {db} = {}", d(ans));
            out.push(Cand::int(
                "subtracted_one_angle",
                180 - b,
                l5!(
                    "You subtracted only one base angle. In an isosceles triangle the other base angle is {db} too: {chain}.",
                    "Has restado solo un ángulo de la base. En un triángulo isósceles el otro ángulo de la base también mide {db}: {chain}.",
                    "Oinarriko angelu bakarra kendu duzu. Triangelu isoszele batean oinarriko beste angeluak ere {db} neurtzen du: {chain}.",
                    "Has restat només un angle de la base. En un triangle isòsceles l’altre angle de la base també fa {db}: {chain}.",
                    "Restaches só un ángulo da base. Nun triángulo isóscele o outro ángulo da base tamén mide {db}: {chain}.",
                ),
            ));
            if (180 - b) % 2 == 0 {
                out.push(Cand::int(
                    "isosceles_apex_base_confused",
                    (180 - b) / 2,
                    l5!(
                        "{db} is a base angle, not the angle at C. The two base angles are equal, so both are {db}: {chain}.",
                        "{db} es un ángulo de la base, no el ángulo en C. Los dos ángulos de la base son iguales, así que los dos miden {db}: {chain}.",
                        "{db} oinarriko angelu bat da, ez C erpinekoa. Oinarriko bi angeluak berdinak dira; beraz, biek {db} neurtzen dute: {chain}.",
                        "{db} és un angle de la base, no l’angle a C. Els dos angles de la base són iguals, així que tots dos fan {db}: {chain}.",
                        "{db} é un ángulo da base, non o ángulo en C. Os dous ángulos da base son iguais, así que os dous miden {db}: {chain}.",
                    ),
                ));
            }
            out.push(Cand::int(
                "wrong_angle_total",
                360 - 2 * b,
                wrong_total(&chain),
            ));
            slips(ans, &chain, out);
        }
        Tri::Algebra { terms } => {
            let k: i64 = terms.iter().map(|t| t.0).sum();
            let b: i64 = terms.iter().map(|t| t.1).sum();
            if (180 - b) % k != 0 {
                return;
            }
            let x = (180 - b) / k;
            let sum_text = terms
                .iter()
                .map(|t| {
                    let s = lin_text(t.0, t.1);
                    if s.contains(' ') {
                        format!("({s})")
                    } else {
                        s
                    }
                })
                .collect::<Vec<_>>()
                .join(" + ");
            let chain = format!("{sum_text} = 180, x = {x}");
            for t in terms {
                let v = t.0 * x + t.1;
                if v == x {
                    continue;
                }
                let name = lin_text(t.0, t.1);
                let dv = d(v);
                out.push(Cand::int(
                    "angle_instead_of_x",
                    v,
                    l5!(
                        "{dv} is the angle {name}. The question asks for x: {chain}.",
                        "{dv} es el ángulo {name}. La pregunta pide x: {chain}.",
                        "{dv} {name} angelua da. Galderak x eskatzen du: {chain}.",
                        "{dv} és l’angle {name}. La pregunta demana x: {chain}.",
                        "{dv} é o ángulo {name}. A pregunta pide x: {chain}.",
                    ),
                ));
            }
            if (360 - b) % k == 0 {
                out.push(Cand::int(
                    "wrong_angle_total",
                    (360 - b) / k,
                    wrong_total(&chain),
                ));
            }
        }
        Tri::Exterior { a, c } => {
            let (a, c) = (*a, *c);
            let ans = a + c;
            let b = 180 - a - c;
            let (da, dc, db, dans) = (d(a), d(c), d(b), d(ans));
            let chain = format!("? = {da} + {dc} = {dans}");
            out.push(Cand::int(
                "interior_for_exterior",
                b,
                l5!(
                    "{db} is the angle inside the triangle at B. The exterior angle ∠CBD is next to it on the straight line ABD, so 180° {MINUS} {db} = {dans}; that is {da} + {dc}.",
                    "{db} es el ángulo interior del triángulo en B. El ángulo exterior ∠CBD está a su lado sobre la recta ABD, así que 180° {MINUS} {db} = {dans}; es decir, {da} + {dc}.",
                    "{db} triangeluaren B erpineko barne-angelua da. ∠CBD kanpo-angelua haren ondoan dago ABD zuzenean; beraz, 180° {MINUS} {db} = {dans}, hau da, {da} + {dc}.",
                    "{db} és l’angle interior del triangle a B. L’angle exterior ∠CBD és al seu costat sobre la recta ABD, així que 180° {MINUS} {db} = {dans}; és a dir, {da} + {dc}.",
                    "{db} é o ángulo interior do triángulo en B. O ángulo exterior ∠CBD está ao seu carón sobre a recta ABD, así que 180° {MINUS} {db} = {dans}; é dicir, {da} + {dc}.",
                ),
            ));
            slips(ans, &chain, out);
        }
        Tri::Possible { angles } => {
            let s: i64 = angles.iter().sum();
            let [a, b, c] = angles.map(d);
            let ds = d(s);
            let chain = format!("{a} + {b} + {c} = {ds}");
            if s == 180 {
                out.push(Cand::text(
                    "angle_sum_check",
                    "F",
                    l5!(
                        "Add them up: {chain}. Three angles that add up to exactly 180° are the angles of a triangle, so it is true.",
                        "Súmalos: {chain}. Tres ángulos que suman exactamente 180° son los ángulos de un triángulo, así que es verdadero.",
                        "Batu itzazu: {chain}. Batura zehazki 180° duten hiru angelu triangelu baten angeluak dira; beraz, egia da.",
                        "Suma’ls: {chain}. Tres angles que sumen exactament 180° són els angles d’un triangle, així que és vertader.",
                        "Súmaos: {chain}. Tres ángulos que suman exactamente 180° son os ángulos dun triángulo, así que é verdadeiro.",
                    ),
                ));
            } else {
                out.push(Cand::text(
                    "angle_sum_check",
                    "T",
                    l5!(
                        "Add them up: {chain}, not 180°. The angles of every triangle add up to 180°, so it is false.",
                        "Súmalos: {chain}, no 180°. Los ángulos de cualquier triángulo suman 180°, así que es falso.",
                        "Batu itzazu: {chain}, ez 180°. Edozein triangeluren angeluen batura 180° da; beraz, faltsua da.",
                        "Suma’ls: {chain}, no 180°. Els angles de qualsevol triangle sumen 180°, així que és fals.",
                        "Súmaos: {chain}, non 180°. Os ángulos de calquera triángulo suman 180°, así que é falso.",
                    ),
                ));
            }
        }
    }
}
