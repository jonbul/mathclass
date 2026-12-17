//! World 10 — trigonometry: ratios in right triangles, missing sides and angles (SOHCAHTOA),
//! exact values at special angles, sine and cosine rules. Right triangles have the right angle
//! at B and the marked angle at A or C; rounded answers carry tolerance 0.1 (docs/API.md).

use super::world9::{r, sentences};
use super::{choice_q, ranked_choices, tier, tr, typed, wants_choice, Input, Question};
use crate::diagnosis::adv::{
    general_solve, right_angle_from, right_side, round1, special_value, Method, Role, Trig,
};
use crate::diagnosis::problem::{decimal, ratio_str};
use crate::diagnosis::rs;
use crate::figure::{labels, Figure, Labels};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

pub(super) const TOL: &str = "0.1";

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// `5.7` (ASCII, whole numbers without `.0`).
pub(super) fn d1(v: f64) -> String {
    decimal(round1(v)).unwrap_or_default()
}

/// The role names in each language: opposite, adjacent, hypotenuse.
fn role_name(role: Role) -> [&'static str; 5] {
    match role {
        Role::Opp => ["opposite", "opuesto", "aurkakoa", "oposat", "oposto"],
        Role::Adj => ["adjacent", "contiguo", "ondokoa", "adjacent", "contiguo"],
        Role::Hyp => [
            "hypotenuse",
            "hipotenusa",
            "hipotenusa",
            "hipotenusa",
            "hipotenusa",
        ],
    }
}

/// Right triangle with the right angle at B; the marked angle at A (`at_a`) or C.
/// Returns the figure and the label keys of (opp, adj, hyp).
fn right_fig(opp: f64, adj: f64, at_a: bool, lab: &[(Role, String)], mark: &str) -> Figure {
    let (pts, keys) = if at_a {
        (
            [[0.0, 0.0], [adj, 0.0], [adj, opp]],
            [("BC", Role::Opp), ("AB", Role::Adj), ("CA", Role::Hyp)],
        )
    } else {
        (
            [[0.0, 0.0], [opp, 0.0], [opp, adj]],
            [("AB", Role::Opp), ("BC", Role::Adj), ("CA", Role::Hyp)],
        )
    };
    let mut l = Labels::new();
    for (role, text) in lab {
        let k = keys.iter().find(|k| k.1 == *role).unwrap().0;
        l.insert(k.to_string(), text.clone());
    }
    Figure::Triangle {
        points: pts.map(|p| p.map(round2)),
        right_angle: Some("B".into()),
        height: false,
        highlight: None,
        labels: l,
        angles: labels([(if at_a { "A" } else { "C" }, mark.to_string())]),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

/// A rounded-decimal question (tolerance 0.1) or a choice among rounded values.
#[allow(clippy::too_many_arguments)]
fn rounded_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: &str,
    value: f64,
    mistakes: &[f64],
    expl: L10n,
    fig: Figure,
) -> Question {
    let ans = d1(value);
    let q = if choice {
        let a = round1(value);
        let far = |v: f64| (v - a.num as f64 / a.den as f64).abs() > 0.15 && v > 0.0;
        let mut cands: Vec<String> = mistakes
            .iter()
            .filter(|v| far(**v))
            .map(|v| d1(*v))
            .collect();
        for dlt in [1.0, -1.0, 2.5, -2.5, 5.0] {
            if far(value + dlt) {
                cands.push(d1(value + dlt));
            }
        }
        let ch = ranked_choices(rng, &ans, cands);
        choice_q(prompt, expression.to_string(), ch, ans, Some(expl))
    } else {
        typed(
            Input::Decimal,
            prompt,
            expression.to_string(),
            ans,
            Some(expl),
        )
        .with_tolerance(TOL)
    };
    q.with_figure(fig)
}

const TRIPLES: &[(i64, i64, i64)] = &[
    (3, 4, 5),
    (5, 12, 13),
    (8, 15, 17),
    (7, 24, 25),
    (6, 8, 10),
    (9, 12, 15),
    (20, 21, 29),
    (12, 16, 20),
];

// ------------------------------------------------------------------ trig_ratios_right_triangle

fn ratio_prompt() -> L10n {
    tr(
        "Use the right triangle. Write the ratio as a fraction",
        "Usa el triángulo rectángulo. Escribe la razón como fracción",
        "Erabili triangelu zuzena. Idatzi arrazoia zatiki gisa",
        "Fes servir el triangle rectangle. Escriu la raó com a fracció",
        "Usa o triángulo rectángulo. Escribe a razón como fracción",
    )
}

fn soh(f: Trig) -> (Role, Role) {
    match f {
        Trig::Sin => (Role::Opp, Role::Hyp),
        Trig::Cos => (Role::Adj, Role::Hyp),
        Trig::Tan => (Role::Opp, Role::Adj),
    }
}

/// "sin θ = opposite ÷ hypotenuse" in five languages.
fn rule(f: Trig, ang: &str) -> L10n {
    let (a, b) = soh(f);
    let (a, b) = (role_name(a), role_name(b));
    let n = f.name();
    tr(
        format!("{n} {ang} = {} ÷ {}", a[0], b[0]),
        format!("{n} {ang} = {} ÷ {}", a[1], b[1]),
        format!("{n} {ang} = {} ÷ {}", a[2], b[2]),
        format!("{n} {ang} = {} ÷ {}", a[3], b[3]),
        format!("{n} {ang} = {} ÷ {}", a[4], b[4]),
    )
}

pub(super) fn trig_ratios_right_triangle<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let &(a, b, h) = TRIPLES.choose(rng).unwrap();
    let (opp, adj) = if rng.gen_bool(0.5) { (a, b) } else { (b, a) };
    let f = match t {
        0 => [Trig::Sin, Trig::Cos][rng.gen_range(0..2)],
        _ => [Trig::Sin, Trig::Cos, Trig::Tan][rng.gen_range(0..3)],
    };
    let at_a = t < 2 || rng.gen_bool(0.5);
    let val = |role: Role| match role {
        Role::Opp => opp,
        Role::Adj => adj,
        Role::Hyp => h,
    };
    let (top, bot) = soh(f);
    let ans = r(val(top), val(bot));
    let cm = |v: i64| format!("{v} cm");
    let fig = right_fig(
        opp as f64,
        adj as f64,
        at_a,
        &[
            (Role::Opp, cm(opp)),
            (Role::Adj, cm(adj)),
            (Role::Hyp, cm(h)),
        ],
        "θ",
    );
    // `sin θ = 6/10 = 3/5`, but never `sin θ = 4/5 = 4/5` (already in lowest terms).
    let raw = format!("{}/{}", val(top), val(bot));
    let line = if raw == rs(ans) {
        format!("{} θ = {raw}", f.name())
    } else {
        format!("{} θ = {raw} = {}", f.name(), rs(ans))
    };
    let expl = sentences(&[super::join(&rule(f, "θ"), ": ", &L10n::same(line))]);
    let swapped = match f {
        Trig::Sin => r(adj, h),
        Trig::Cos => r(opp, h),
        Trig::Tan => r(adj, opp),
    };
    let mistakes = [
        swapped,
        r(val(bot), val(top)),
        r(opp, adj),
        r(adj, h),
        r(opp, h),
    ];
    let expression = format!("{} θ = ?", f.name());
    let q = if wants_choice(i) {
        let cands: Vec<String> = mistakes.iter().map(|m| rs(*m)).collect();
        let ch = ranked_choices(rng, &ratio_str(ans), cands);
        choice_q(ratio_prompt(), expression, ch, ratio_str(ans), Some(expl))
    } else {
        typed(
            Input::Fraction,
            ratio_prompt(),
            expression,
            ratio_str(ans),
            Some(expl),
        )
    };
    q.with_figure(fig)
}

// ------------------------------------------------------------------ find_side

fn side_prompt() -> L10n {
    tr(
        "Find the side x (in cm). Round to 1 decimal place",
        "Halla el lado x (en cm). Redondea a 1 decimal",
        "Aurkitu x aldea (cm-tan). Biribildu hamartar batera",
        "Troba el costat x (en cm). Arrodoneix a 1 decimal",
        "Acha o lado x (en cm). Arredonda a 1 decimal",
    )
}

/// Which ratio links two roles.
fn ratio_for(a: Role, b: Role) -> Trig {
    let has = |r: Role| a == r || b == r;
    if has(Role::Hyp) && has(Role::Opp) {
        Trig::Sin
    } else if has(Role::Hyp) {
        Trig::Cos
    } else {
        Trig::Tan
    }
}

pub(super) fn find_side<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let deg: i64 = rng.gen_range(20..=70);
    let k: i64 = rng.gen_range(4..=20);
    let roles = [Role::Opp, Role::Adj, Role::Hyp];
    let (known, want) = loop {
        let a = *roles.choose(rng).unwrap();
        let b = *roles.choose(rng).unwrap();
        // Tier 0: the unknown is found by multiplying (hypotenuse known, or tan with adj).
        let mult = a == Role::Hyp || (a == Role::Adj && b == Role::Opp);
        if a != b && (t > 0 || mult) {
            break (a, b);
        }
    };
    let d = deg as f64;
    let v = right_side(d, (known, k as f64), want);
    // The whole triangle, for the drawing.
    let hyp = right_side(d, (known, k as f64), Role::Hyp);
    let opp = hyp * Trig::Sin.at_deg(d);
    let adj = hyp * Trig::Cos.at_deg(d);
    let at_a = t < 2 || rng.gen_bool(0.5);
    let fig = right_fig(
        opp,
        adj,
        at_a,
        &[(known, format!("{k} cm")), (want, "x".into())],
        &format!("{deg}°"),
    );
    let f = ratio_for(known, want);
    let (top, _) = soh(f);
    let fname = f.name();
    let ratio = f.at_deg(d);
    let multiply = top == want;
    let calc = if multiply {
        format!("x = {k} × {fname} {deg}° ≈ {k} × {:.4} ≈ {}", ratio, d1(v))
    } else {
        format!("x = {k} ÷ {fname} {deg}° ≈ {k} ÷ {:.4} ≈ {}", ratio, d1(v))
    };
    let rl = rule(f, &format!("{deg}°"));
    let expl = sentences(&[
        super::join(
            &tr(
                "Choose the ratio that links the known side and x: ",
                "Elige la razón que relaciona el lado conocido y x: ",
                "Aukeratu alde ezaguna eta x lotzen dituen arrazoia: ",
                "Tria la raó que relaciona el costat conegut i x: ",
                "Escolle a razón que relaciona o lado coñecido e x: ",
            ),
            "",
            &rl,
        ),
        L10n::same(calc),
    ]);
    // Mistakes: the other ratio (sin ↔ cos), × and ÷ swapped, radians.
    let other = match f {
        Trig::Sin => Trig::Cos,
        Trig::Cos => Trig::Sin,
        Trig::Tan => Trig::Tan,
    };
    let kk = k as f64;
    let (o, rad) = (other.at_deg(d), f.at_deg(d.to_degrees()));
    let mistakes = if multiply {
        vec![kk * o, kk / ratio, kk * rad]
    } else {
        vec![kk / o, kk * ratio, kk / rad]
    };
    rounded_q(
        rng,
        wants_choice(i),
        side_prompt(),
        "x = ?",
        v,
        &mistakes,
        expl,
        fig,
    )
}

// ------------------------------------------------------------------ find_angle

fn angle_prompt() -> L10n {
    tr(
        "Find the angle x (in degrees). Round to 1 decimal place",
        "Halla el ángulo x (en grados). Redondea a 1 decimal",
        "Aurkitu x angelua (gradutan). Biribildu hamartar batera",
        "Troba l’angle x (en graus). Arrodoneix a 1 decimal",
        "Acha o ángulo x (en graos). Arredonda a 1 decimal",
    )
}

pub(super) fn find_angle<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (pair, a, b) = loop {
        let pair = match t {
            0 => (Role::Opp, Role::Adj),
            _ => [
                (Role::Opp, Role::Adj),
                (Role::Opp, Role::Hyp),
                (Role::Adj, Role::Hyp),
            ][rng.gen_range(0..3)],
        };
        let a: i64 = rng.gen_range(3..=15);
        let b: i64 = rng.gen_range(3..=20);
        if pair.1 == Role::Hyp && a >= b {
            continue;
        }
        let v = right_angle_from((pair.0, a as f64), (pair.1, b as f64)).unwrap();
        if (12.0..=78.0).contains(&v) {
            break (pair, a, b);
        }
    };
    let v = right_angle_from((pair.0, a as f64), (pair.1, b as f64)).unwrap();
    let f = ratio_for(pair.0, pair.1);
    let (opp, adj) = {
        let hyp = right_side(v, (pair.0, a as f64), Role::Hyp);
        (hyp * Trig::Sin.at_deg(v), hyp * Trig::Cos.at_deg(v))
    };
    let at_a = t < 2 || rng.gen_bool(0.5);
    let cm = |x: i64| format!("{x} cm");
    let fig = right_fig(opp, adj, at_a, &[(pair.0, cm(a)), (pair.1, cm(b))], "x");
    let inv = match f {
        Trig::Sin => "sin⁻¹",
        Trig::Cos => "cos⁻¹",
        Trig::Tan => "tan⁻¹",
    };
    let calc = format!("{} x = {a}/{b}, x = {inv}({a}/{b}) ≈ {}°", f.name(), d1(v));
    let expl = sentences(&[
        super::join(
            &tr(
                "Both known sides give the ratio: ",
                "Los dos lados conocidos dan la razón: ",
                "Bi alde ezagunek arrazoia ematen dute: ",
                "Els dos costats coneguts donen la raó: ",
                "Os dous lados coñecidos dan a razón: ",
            ),
            "",
            &rule(f, "x"),
        ),
        tr(
            format!("Then use the inverse key: {calc} (calculator in degrees)"),
            format!("Después usa la tecla inversa: {calc} (calculadora en grados)"),
            format!("Gero, erabili alderantzizko tekla: {calc} (kalkulagailua gradutan)"),
            format!("Després fes servir la tecla inversa: {calc} (calculadora en graus)"),
            format!("Despois usa a tecla inversa: {calc} (calculadora en graos)"),
        ),
    ]);
    let q = a as f64 / b as f64;
    let wrong_ratio = match f {
        Trig::Tan => q.asin().to_degrees(),
        _ => q.atan().to_degrees(),
    };
    let mistakes = [90.0 - v, v.to_radians(), wrong_ratio];
    rounded_q(
        rng,
        wants_choice(i),
        angle_prompt(),
        "x = ?",
        v,
        &mistakes,
        expl,
        fig,
    )
}

// ------------------------------------------------------------------ special_angles

fn special_prompt() -> L10n {
    tr(
        "Choose the exact value",
        "Elige el valor exacto",
        "Aukeratu balio zehatza",
        "Tria el valor exacte",
        "Escolle o valor exacto",
    )
}

fn special_inverse_prompt() -> L10n {
    tr(
        "x is an angle between 0° and 90°. How many degrees is x?",
        "x es un ángulo entre 0° y 90°. ¿Cuántos grados mide x?",
        "x 0° eta 90° arteko angelua da. Zenbat gradu ditu x-k?",
        "x és un angle entre 0° i 90°. Quants graus fa x?",
        "x é un ángulo entre 0° e 90°. Cantos graos mide x?",
    )
}

fn special_table() -> L10n {
    tr(
        "Remember: sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2; cos goes the other way (cos 30° = √3/2, cos 60° = 1/2) and tan = sin ÷ cos (tan 30° = √3/3, tan 45° = 1, tan 60° = √3)",
        "Recuerda: sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2; el coseno va al revés (cos 30° = √3/2, cos 60° = 1/2) y tan = sin ÷ cos (tan 30° = √3/3, tan 45° = 1, tan 60° = √3)",
        "Gogoratu: sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2; kosinua alderantziz doa (cos 30° = √3/2, cos 60° = 1/2) eta tan = sin ÷ cos (tan 30° = √3/3, tan 45° = 1, tan 60° = √3)",
        "Recorda: sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2; el cosinus va a l’inrevés (cos 30° = √3/2, cos 60° = 1/2) i tan = sin ÷ cos (tan 30° = √3/3, tan 45° = 1, tan 60° = √3)",
        "Lembra: sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2; o coseno vai ao revés (cos 30° = √3/2, cos 60° = 1/2) e tan = sin ÷ cos (tan 30° = √3/3, tan 45° = 1, tan 60° = √3)",
    )
}

pub(super) fn special_angles<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let fs = [Trig::Sin, Trig::Cos, Trig::Tan];
    let f = if t == 0 {
        fs[rng.gen_range(0..2)]
    } else {
        fs[rng.gen_range(0..3)]
    };
    let mut degs = vec![30, 45, 60];
    if t == 2 && f != Trig::Tan {
        degs.extend([0, 90]);
    }
    let deg = *degs.choose(rng).unwrap();
    let value = special_value(f, deg).unwrap();
    let forward = t == 0 || i.is_multiple_of(2) || [0, 90].contains(&deg);
    let line = format!("{} {deg}° = {value}", f.name());
    let expl = sentences(&[special_table(), L10n::same(line)]);
    if forward {
        let other = match f {
            Trig::Sin => special_value(Trig::Cos, deg),
            Trig::Cos => special_value(Trig::Sin, deg),
            Trig::Tan => special_value(Trig::Tan, 90 - deg),
        };
        let mut out = vec![value.to_string()];
        let pool = ["1/2", "√2/2", "√3/2", "√3/3", "√3", "1", "0"];
        let mut cands: Vec<&str> = other.into_iter().collect();
        let mut rest: Vec<&str> = pool.to_vec();
        rest.shuffle(rng);
        cands.extend(rest);
        for c in cands {
            if out.len() < 4 && !out.iter().any(|o| o == c) {
                out.push(c.to_string());
            }
        }
        out.shuffle(rng);
        return choice_q(
            special_prompt(),
            format!("{} {deg}° = ?", f.name()),
            out,
            value.to_string(),
            Some(expl),
        );
    }
    let expression = format!("{} x = {value} → x = ?", f.name());
    let mut cands: Vec<String> = vec![(90 - deg).to_string()];
    for d in [30, 45, 60, 90, 0] {
        cands.push(d.to_string());
    }
    let ans = deg.to_string();
    if wants_choice(i) {
        let ch = ranked_choices(rng, &ans, cands);
        return choice_q(special_inverse_prompt(), expression, ch, ans, Some(expl));
    }
    typed(
        Input::Integer,
        special_inverse_prompt(),
        expression,
        ans,
        Some(expl),
    )
}

// ------------------------------------------------------------------ sine_cosine_rule

fn general_prompt(side: bool) -> L10n {
    if side {
        side_prompt()
    } else {
        angle_prompt()
    }
}

/// A whole triangle: sides opposite angles (in degrees), all three of each.
struct Tri {
    s: [f64; 3],
    a: [f64; 3],
}

fn from_sas(b: f64, c: f64, ang_a: f64) -> Tri {
    let cosd = |d: f64| Trig::Cos.at_deg(d);
    let a = (b * b + c * c - 2.0 * b * c * cosd(ang_a)).sqrt();
    let ang_b = ((a * a + c * c - b * b) / (2.0 * a * c))
        .acos()
        .to_degrees();
    Tri {
        s: [a, b, c],
        a: [ang_a, ang_b, 180.0 - ang_a - ang_b],
    }
}

/// A triangle, its given sides and angles, and the unknown (is a side, index).
type Setup = (Tri, [Option<i64>; 3], [Option<i64>; 3], (bool, usize));

pub(super) fn sine_cosine_rule<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let method = match t {
        0 => [Method::CosSide, Method::SinSide][rng.gen_range(0..2)],
        1 => [Method::CosSide, Method::SinSide, Method::CosAngle][rng.gen_range(0..3)],
        _ => [Method::CosAngle, Method::SinAngle, Method::CosSide][rng.gen_range(0..3)],
    };
    // Build the triangle with abstract indices 0, 1, 2 (side k opposite angle k); given data;
    // the unknown (is_side, index).
    let (tri, sides, angles, unknown) = loop {
        let (tri, sides, angles, unknown): Setup = match method {
            Method::CosSide => {
                let (b, c) = (rng.gen_range(4..=12), rng.gen_range(4..=12));
                let ang = rng.gen_range(25..=120);
                let tri = from_sas(b as f64, c as f64, ang as f64);
                (
                    tri,
                    [None, Some(b), Some(c)],
                    [Some(ang), None, None],
                    (true, 0),
                )
            }
            Method::CosAngle => {
                let s = [
                    rng.gen_range(3..=12),
                    rng.gen_range(3..=12),
                    rng.gen_range(3..=12),
                ];
                let (a, b, c) = (s[0] as f64, s[1] as f64, s[2] as f64);
                if a >= b + c || b >= a + c || c >= a + b {
                    continue;
                }
                let ang_a = ((b * b + c * c - a * a) / (2.0 * b * c))
                    .acos()
                    .to_degrees();
                let tri = from_sas(b, c, ang_a);
                (
                    tri,
                    [Some(s[0]), Some(s[1]), Some(s[2])],
                    [None; 3],
                    (false, 0),
                )
            }
            Method::SinSide => {
                let a0 = rng.gen_range(30..=80);
                let a1 = rng.gen_range(30..=80);
                let s1 = rng.gen_range(4..=15);
                // Tier 1+: the angle opposite x is not given (180° − the others).
                let a2 = 180 - a0 - a1;
                let sind = |d: i64| Trig::Sin.at_deg(d as f64);
                let k = s1 as f64 / sind(a1);
                let tri = Tri {
                    s: [k * sind(a0), s1 as f64, k * sind(a2)],
                    a: [a0 as f64, a1 as f64, a2 as f64],
                };
                if t > 0 && rng.gen_bool(0.5) {
                    // Give angles 1 and 2, ask side 0.
                    (
                        tri,
                        [None, Some(s1), None],
                        [None, Some(a1), Some(a2)],
                        (true, 0),
                    )
                } else {
                    (
                        tri,
                        [None, Some(s1), None],
                        [Some(a0), Some(a1), None],
                        (true, 0),
                    )
                }
            }
            Method::SinAngle => {
                let a1 = rng.gen_range(40..=110);
                let s1 = rng.gen_range(6..=15);
                let s0 = rng.gen_range(3..s1);
                let v = s0 as f64 * Trig::Sin.at_deg(a1 as f64) / s1 as f64;
                let a0 = v.asin().to_degrees();
                let a2 = 180.0 - a0 - a1 as f64;
                let k = s1 as f64 / Trig::Sin.at_deg(a1 as f64);
                let tri = Tri {
                    s: [s0 as f64, s1 as f64, k * Trig::Sin.at_deg(a2)],
                    a: [a0, a1 as f64, a2],
                };
                (
                    tri,
                    [Some(s0), Some(s1), None],
                    [None, Some(a1), None],
                    (false, 0),
                )
            }
        };
        // No right angle (that is SOHCAHTOA, and it would be drawn without its mark).
        if tri.a.iter().all(|a| *a >= 20.0 && (a - 90.0).abs() >= 3.0)
            && tri.s.iter().all(|s| *s >= 2.0)
        {
            break (tri, sides, angles, unknown);
        }
    };
    // Vertex order: the largest angle at C, the other two at A and B in random order.
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|x, y| tri.a[*x].partial_cmp(&tri.a[*y]).unwrap());
    let mut order = [idx[0], idx[1], idx[2]];
    if rng.gen_bool(0.5) {
        order.swap(0, 1);
    }
    // order[v] = abstract index at vertex v.
    let perm = |arr: &[Option<i64>; 3]| [arr[order[0]], arr[order[1]], arr[order[2]]];
    let (ps, pa) = (perm(&sides), perm(&angles));
    let pu = (
        unknown.0,
        order.iter().position(|o| *o == unknown.1).unwrap(),
    );
    let true_val = if unknown.0 {
        tri.s[unknown.1]
    } else {
        tri.a[unknown.1]
    };
    let (solved, how) = general_solve(&ps, &pa, pu).expect("solvable");
    debug_assert!((solved - true_val).abs() < 1e-6);
    // Drawing: A = (0,0), B = (c,0), C = b·(cos A, sin A).
    let (sb, sc) = (tri.s[order[1]], tri.s[order[2]]);
    let ang_a = tri.a[order[0]];
    let pts = [
        [0.0, 0.0],
        [sc, 0.0],
        [sb * Trig::Cos.at_deg(ang_a), sb * Trig::Sin.at_deg(ang_a)],
    ];
    let mut l = Labels::new();
    let mut angl = Labels::new();
    let side_keys = ["BC", "CA", "AB"];
    let vk = ["A", "B", "C"];
    for v in 0..3 {
        if let Some(s) = ps[v] {
            l.insert(side_keys[v].into(), format!("{s} cm"));
        }
        if let Some(a) = pa[v] {
            angl.insert(vk[v].into(), format!("{a}°"));
        }
    }
    if pu.0 {
        l.insert(side_keys[pu.1].into(), "x".into());
    } else {
        angl.insert(vk[pu.1].into(), "x".into());
    }
    let fig = Figure::Triangle {
        points: pts.map(|p| p.map(round2)),
        right_angle: None,
        height: false,
        highlight: None,
        labels: l,
        angles: angl,
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    };
    // Explanation and mistakes per rule.
    let (u, j, k) = (pu.1, (pu.1 + 1) % 3, (pu.1 + 2) % 3);
    let (rule_l, calc, mistakes): (L10n, String, Vec<f64>) = match how {
        Method::CosSide => {
            let (bj, ck, au) = (ps[j].unwrap(), ps[k].unwrap(), pa[u].unwrap());
            let sq =
                (bj * bj + ck * ck) as f64 - 2.0 * (bj * ck) as f64 * Trig::Cos.at_deg(au as f64);
            let plus =
                (bj * bj + ck * ck) as f64 + 2.0 * (bj * ck) as f64 * Trig::Cos.at_deg(au as f64);
            let rad = (bj * bj + ck * ck) as f64 - 2.0 * (bj * ck) as f64 * (au as f64).cos();
            (
                tr(
                    "Two sides and the angle between them: use the cosine rule",
                    "Dos lados y el ángulo que forman: usa el teorema del coseno",
                    "Bi alde eta haien arteko angelua: erabili kosinuaren teorema",
                    "Dos costats i l’angle que formen: fes servir el teorema del cosinus",
                    "Dous lados e o ángulo que forman: usa o teorema do coseno",
                ),
                format!(
                    "x^2 = {bj}^2 + {ck}^2 − 2 × {bj} × {ck} × cos {au}° ≈ {:.2}, x ≈ {}",
                    sq,
                    d1(sq.sqrt())
                ),
                vec![plus.sqrt(), sq, rad.abs().sqrt()],
            )
        }
        Method::SinSide => {
            let o = [j, k]
                .into_iter()
                .find(|o| ps[*o].is_some() && pa[*o].is_some())
                .unwrap();
            let so = ps[o].unwrap() as f64;
            let ao = pa[o].unwrap() as f64;
            let au = match pa[u] {
                Some(a) => a as f64,
                None => 180.0 - pa.iter().flatten().sum::<i64>() as f64,
            };
            let pre = if pa[u].is_none() {
                let others: Vec<i64> = pa.iter().flatten().copied().collect();
                format!("180° − {}° − {}° = {}°, ", others[0], others[1], au)
            } else {
                String::new()
            };
            let sind = |d: f64| Trig::Sin.at_deg(d);
            (
                tr(
                    "An angle and the side opposite it are known: use the sine rule, x ÷ sin X = side ÷ sin(its opposite angle)",
                    "Se conocen un ángulo y su lado opuesto: usa el teorema del seno, x ÷ sin X = lado ÷ sin(su ángulo opuesto)",
                    "Angelu bat eta haren aurkako aldea ezagunak dira: erabili sinuaren teorema, x ÷ sin X = aldea ÷ sin(haren aurkako angelua)",
                    "Es coneixen un angle i el costat oposat: fes servir el teorema del sinus, x ÷ sin X = costat ÷ sin(el seu angle oposat)",
                    "Coñécense un ángulo e o lado oposto: usa o teorema do seno, x ÷ sin X = lado ÷ sin(o seu ángulo oposto)",
                ),
                format!(
                    "{pre}x = {} × sin {}° ÷ sin {}° ≈ {}",
                    so as i64,
                    au,
                    ao as i64,
                    d1(so * sind(au) / sind(ao))
                ),
                vec![
                    so * sind(ao) / sind(au),
                    so * au.sin() / ao.sin(),
                ],
            )
        }
        Method::CosAngle => {
            let (au, bj, ck) = (ps[u].unwrap(), ps[j].unwrap(), ps[k].unwrap());
            let c = (bj * bj + ck * ck - au * au) as f64 / (2 * bj * ck) as f64;
            (
                tr(
                    "Three sides are known: use the cosine rule for the angle",
                    "Se conocen los tres lados: usa el teorema del coseno para el ángulo",
                    "Hiru aldeak ezagunak dira: erabili kosinuaren teorema angelurako",
                    "Es coneixen els tres costats: fes servir el teorema del cosinus per a l’angle",
                    "Coñécense os tres lados: usa o teorema do coseno para o ángulo",
                ),
                format!(
                    "cos x = ({bj}^2 + {ck}^2 − {au}^2) ÷ (2 × {bj} × {ck}) ≈ {:.4}, x ≈ {}°",
                    c,
                    d1(c.acos().to_degrees())
                ),
                vec![c.acos(), 180.0 - c.acos().to_degrees()],
            )
        }
        Method::SinAngle => {
            let o = [j, k]
                .into_iter()
                .find(|o| ps[*o].is_some() && pa[*o].is_some())
                .unwrap();
            let (su, so, ao) = (ps[u].unwrap(), ps[o].unwrap(), pa[o].unwrap());
            let v = su as f64 * Trig::Sin.at_deg(ao as f64) / so as f64;
            (
                tr(
                    "An angle and the side opposite it are known: use the sine rule, sin x ÷ (side opposite x) = sin(known angle) ÷ (its opposite side)",
                    "Se conocen un ángulo y su lado opuesto: usa el teorema del seno, sin x ÷ (lado opuesto a x) = sin(ángulo conocido) ÷ (su lado opuesto)",
                    "Angelu bat eta haren aurkako aldea ezagunak dira: erabili sinuaren teorema, sin x ÷ (x-ren aurkako aldea) = sin(angelu ezaguna) ÷ (haren aurkako aldea)",
                    "Es coneixen un angle i el costat oposat: fes servir el teorema del sinus, sin x ÷ (costat oposat a x) = sin(angle conegut) ÷ (el seu costat oposat)",
                    "Coñécense un ángulo e o lado oposto: usa o teorema do seno, sin x ÷ (lado oposto a x) = sin(ángulo coñecido) ÷ (o seu lado oposto)",
                ),
                format!(
                    "sin x = {su} × sin {ao}° ÷ {so} ≈ {:.4}, x ≈ {}°",
                    v,
                    d1(v.asin().to_degrees())
                ),
                vec![v.asin(), 180.0 - v.asin().to_degrees()],
            )
        }
    };
    let calc = calc.replace('-', "\u{2212}");
    let expl = sentences(&[rule_l, L10n::same(calc)]);
    rounded_q(
        rng,
        wants_choice(i),
        general_prompt(pu.0),
        "x = ?",
        solved,
        &mistakes,
        expl,
        fig,
    )
}
