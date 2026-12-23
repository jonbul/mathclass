//! Linear programming (cycle 49, extra skills of world 17): half-planes, feasible regions and the
//! best value of a function over them (docs/API.md "Linear programming notation"). Every region is
//! bounded and has whole vertices, and the best vertex is always only one.

use super::world9::{r, sentences};
use super::{choice_q, int, ranked_choices, tier, typed, wants_choice, Input, Question};
use crate::diagnosis::functions::GRAPHS;
use crate::diagnosis::l5;
use crate::diagnosis::linprog::{
    amounts_text, border_rule, corners, cut, how_drawn, meet_whole, point_text, side_rule, status,
    system_text, Goal, Ineq, Op, DRAWN, NAMES, P, STATUS,
};
use crate::figure::{Figure, GraphArea, GraphBorder, GraphPoint};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// Half-planes are drawn from −5 to 5.
const W: i64 = 5;

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// Sentences that may already end in a full stop.
fn steps(parts: &[L10n]) -> L10n {
    let cut = |s: &str| s.trim_end_matches('.').to_string();
    let open: Vec<L10n> = parts
        .iter()
        .map(|p| L10n::new(cut(&p.en), cut(&p.es), cut(&p.eu), cut(&p.ca), cut(&p.gl)))
        .collect();
    sentences(&open)
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Labels of the choices that are words.
pub fn choice_labels(choices: &[String]) -> Option<Vec<L10n>> {
    choices.iter().map(|c| label(c)).collect()
}

fn label(key: &str) -> Option<L10n> {
    Some(match key {
        "yes_inside" => l5!(
            "Yes: it is inside the half-plane",
            "Sí: está dentro del semiplano",
            "Bai: planoerdiaren barruan dago",
            "Sí: és dins del semiplà",
            "Si: está dentro do semiplano",
        ),
        "yes_border" => l5!(
            "Yes: it is on the border, and the border is included",
            "Sí: está en la frontera, y la frontera está incluida",
            "Bai: mugan dago, eta muga barne dago",
            "Sí: és a la frontera, i la frontera hi està inclosa",
            "Si: está na fronteira, e a fronteira está incluída",
        ),
        "no_border" => l5!(
            "No: it is on the border, and the border is not included",
            "No: está en la frontera, y la frontera no está incluida",
            "Ez: mugan dago, eta muga ez dago barne",
            "No: és a la frontera, i la frontera no hi està inclosa",
            "Non: está na fronteira, e a fronteira non está incluída",
        ),
        "no_outside" => l5!(
            "No: it is on the other side of the border",
            "No: está al otro lado de la frontera",
            "Ez: mugaren beste aldean dago",
            "No: és a l’altre costat de la frontera",
            "Non: está ao outro lado da fronteira",
        ),
        "solid_with" => l5!(
            "Solid border, and the side of (0, 0) is shaded",
            "Frontera continua, y se sombrea el lado de (0, 0)",
            "Muga marra jarraituz, eta (0, 0) puntuaren aldea itzaleztatuta",
            "Frontera contínua, i s’ombreja el costat de (0, 0)",
            "Fronteira continua, e sombréase o lado de (0, 0)",
        ),
        "solid_without" => l5!(
            "Solid border, and the side without (0, 0) is shaded",
            "Frontera continua, y se sombrea el lado que no tiene (0, 0)",
            "Muga marra jarraituz, eta (0, 0) puntua ez duen aldea itzaleztatuta",
            "Frontera contínua, i s’ombreja el costat que no té (0, 0)",
            "Fronteira continua, e sombréase o lado que non ten (0, 0)",
        ),
        "dashed_with" => l5!(
            "Dashed border, and the side of (0, 0) is shaded",
            "Frontera discontinua, y se sombrea el lado de (0, 0)",
            "Muga marra etenez, eta (0, 0) puntuaren aldea itzaleztatuta",
            "Frontera discontínua, i s’ombreja el costat de (0, 0)",
            "Fronteira descontinua, e sombréase o lado de (0, 0)",
        ),
        "dashed_without" => l5!(
            "Dashed border, and the side without (0, 0) is shaded",
            "Frontera discontinua, y se sombrea el lado que no tiene (0, 0)",
            "Muga marra etenez, eta (0, 0) puntua ez duen aldea itzaleztatuta",
            "Frontera discontínua, i s’ombreja el costat que no té (0, 0)",
            "Fronteira descontinua, e sombréase o lado que non ten (0, 0)",
        ),
        _ => return None,
    })
}

// ------------------------------------------------------------------ drawings

fn r4(v: f64) -> f64 {
    let v = (v * 1e4).round() / 1e4;
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// The window cut by the half-planes, as a polygon.
fn clip(v: &[Ineq], lo: f64, hi: f64) -> Vec<[f64; 2]> {
    let mut poly = vec![[lo, lo], [hi, lo], [hi, hi], [lo, hi]];
    for i in v {
        // ≥ 0 inside.
        let s = if matches!(i.op, Op::Le | Op::Lt) {
            -1.0
        } else {
            1.0
        };
        let d = |p: &[f64; 2]| s * (i.a as f64 * p[0] + i.b as f64 * p[1] - i.c as f64);
        let mut out: Vec<[f64; 2]> = vec![];
        for (k, p) in poly.iter().enumerate() {
            let q = &poly[(k + 1) % poly.len()];
            let (dp, dq) = (d(p), d(q));
            if dp >= 0.0 {
                out.push(*p);
            }
            if dp * dq < 0.0 {
                let t = dp / (dp - dq);
                out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
            }
        }
        out.dedup_by(|p, q| (p[0] - q[0]).abs() + (p[1] - q[1]).abs() < 1e-9);
        poly = out;
    }
    poly.iter().map(|p| [r4(p[0]), r4(p[1])]).collect()
}

/// The part of the border inside the window.
fn border_line(i: &Ineq, lo: f64, hi: f64) -> GraphBorder {
    let (a, b, c) = (i.a as f64, i.b as f64, i.c as f64);
    let mut pts: Vec<[f64; 2]> = vec![];
    for e in [lo, hi] {
        if i.b != 0 {
            pts.push([e, (c - a * e) / b]);
        }
        if i.a != 0 {
            pts.push([(c - b * e) / a, e]);
        }
    }
    let inside = |v: f64| v >= lo - 1e-9 && v <= hi + 1e-9;
    pts.retain(|p| inside(p[0]) && inside(p[1]));
    pts.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let (from, to) = (pts[0], pts[pts.len() - 1]);
    GraphBorder {
        from: from.map(r4),
        to: to.map(r4),
        dashed: i.op.strict(),
    }
}

/// The solutions of a system in the window lo…hi, with some named points.
fn draw(v: &[Ineq], lo: i64, hi: i64, points: &[P]) -> Figure {
    let (l, h) = (lo as f64, hi as f64);
    let pts = clip(v, l, h);
    let xs = pts.iter().map(|p| p[0]);
    let area = GraphArea {
        from: xs.clone().fold(f64::INFINITY, f64::min),
        to: xs.fold(f64::NEG_INFINITY, f64::max),
        points: pts,
    };
    Figure::Graph {
        x_range: [lo, hi],
        y_range: [lo, hi],
        x_step: 1,
        y_step: 1,
        poly: None,
        points: points
            .iter()
            .zip(NAMES)
            .map(|(p, name)| GraphPoint {
                x: p.0 as f64,
                y: p.1 as f64,
                label: Some(name.into()),
            })
            .collect(),
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![area],
        borders: v.iter().map(|i| border_line(i, l, h)).collect(),
    }
}

// ------------------------------------------------------------------ one inequality

/// A half-plane whose border cuts the axes at whole numbers of the window. t = 0: positive cuts
/// or a border along an axis; later also negative cuts and `y > 2x − 1`.
fn half<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Ineq {
    let op = *[Op::Le, Op::Ge, Op::Lt, Op::Gt].choose(rng).unwrap();
    if t == 0 && rng.gen_bool(0.35) {
        let k = *[1, 2, 3, 4, -1, -2, -3].choose(rng).unwrap();
        return if rng.gen_bool(0.5) {
            Ineq::new(1, 0, op, k)
        } else {
            Ineq::new(0, 1, op, k)
        };
    }
    let cut = |rng: &mut R| {
        let v = rng.gen_range(1..=4);
        if t > 0 && rng.gen_bool(0.4) {
            -v
        } else {
            v
        }
    };
    let (p, q) = (cut(rng), cut(rng));
    // x/p + y/q = 1.
    let g = gcd(p, q) * p.signum() * q.signum() * p.signum();
    let (a, b, c) = (q / g, p / g, p * q / g);
    if t > 0 && b.abs() == 1 && rng.gen_bool(0.6) {
        return Ineq {
            a: a * b,
            b: 1,
            c: c * b,
            op,
            solved: true,
        };
    }
    Ineq::new(a, b, op, c)
}

/// Half-planes that a player may take for `i`, all different: the other side, the other kind of
/// border, x and y swapped, the border through the opposite cuts.
fn mistaken<R: Rng + ?Sized>(rng: &mut R, i: &Ineq) -> Vec<Ineq> {
    let mut last = vec![i.swapped(), Ineq { c: -i.c, ..*i }];
    last.shuffle(rng);
    let both = i.with(i.op.flipped().other_border());
    let mut out: Vec<Ineq> = vec![];
    for w in [i.with(i.op.flipped()), i.with(i.op.other_border())]
        .into_iter()
        .chain(last)
        .chain([both])
    {
        if !w.same(i) && !out.iter().any(|o| o.same(&w)) {
            out.push(w);
        }
    }
    out.truncate(3);
    out
}

/// The points of a square with whole coordinates.
fn lattice(lo: i64, hi: i64) -> Vec<P> {
    (lo..=hi)
        .flat_map(|x| (lo..=hi).map(move |y| (x, y)))
        .collect()
}

fn each_check(v: &[(P, &Ineq)]) -> String {
    let v: Vec<String> = v
        .iter()
        .map(|(p, i)| format!("{}: {}", point_text(*p), i.check(*p)))
        .collect();
    v.join("; ")
}

/// Which point is a solution (`yes`), or is not.
fn solution_point<R: Rng + ?Sized>(rng: &mut R, t: usize, yes: bool) -> Question {
    let i = half(rng, t);
    let mut all = lattice(if t == 0 { 0 } else { -W }, W);
    all.retain(|p| !i.on_border(*p));
    all.shuffle(rng);
    let (ins, outs): (Vec<P>, Vec<P>) = all.into_iter().partition(|p| i.holds(*p));
    let (mut good, mut bad) = if yes { (ins, outs) } else { (outs, ins) };
    if good.is_empty() || bad.len() < 3 {
        return solution_point(rng, t, yes);
    }
    // A point whose swapped twin is wrong, when there is one.
    let twin = |p: P| (p.1, p.0);
    if let Some(k) = good.iter().position(|p| bad.contains(&twin(*p))) {
        good.swap(0, k);
        let at = bad.iter().position(|p| *p == twin(good[0])).unwrap_or(0);
        bad.swap(0, at);
    }
    let ans = good[0];
    let mut shown = vec![ans];
    shown.extend(&bad[..3]);
    shown.sort_unstable();
    let lines: Vec<(P, &Ineq)> = shown.iter().map(|p| (*p, &i)).collect();
    let (lines, at, text) = (each_check(&lines), point_text(ans), i.text());
    let last = if yes {
        l5!(
            "Only {at} meets {text}",
            "Solo {at} cumple {text}",
            "{at} puntuak bakarrik betetzen du {text}",
            "Només {at} compleix {text}",
            "Só {at} cumpre {text}",
        )
    } else {
        l5!(
            "All meet {text} except {at}",
            "Todos cumplen {text} menos {at}",
            "Guztiek betetzen dute {text}, {at} puntuak izan ezik",
            "Tots compleixen {text} menys {at}",
            "Todos cumpren {text} menos {at}",
        )
    };
    let prompt = if yes {
        l5!(
            "Which of these points is a solution of the inequality?",
            "¿Cuál de estos puntos es solución de la inecuación?",
            "Puntu hauetako zein da inekuazioaren soluzioa?",
            "Quin d’aquests punts és solució de la inequació?",
            "Cal destes puntos é solución da inecuación?",
        )
    } else {
        l5!(
            "Which of these points is not a solution of the inequality?",
            "¿Cuál de estos puntos no es solución de la inecuación?",
            "Puntu hauetako zein ez da inekuazioaren soluzioa?",
            "Quin d’aquests punts no és solució de la inequació?",
            "Cal destes puntos non é solución da inecuación?",
        )
    };
    shown.shuffle(rng);
    choice_q(
        prompt,
        text,
        shown.into_iter().map(point_text).collect(),
        at,
        Some(steps(&[
            l5!(
                "Put the coordinates of each point in place of x and y. {lines}",
                "Sustituye x e y por las coordenadas de cada punto. {lines}",
                "Ordezkatu x eta y puntu bakoitzaren koordenatuekin. {lines}",
                "Substitueix x i y per les coordenades de cada punt. {lines}",
                "Substitúe x e y polas coordenadas de cada punto. {lines}",
            ),
            last,
        ])),
    )
}

/// Is this point a solution, and why: inside, on the border (included or not) or outside.
fn point_status<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let want = *STATUS.choose(rng).unwrap();
    let (i, p) = loop {
        let i = half(rng, t);
        let mut all = lattice(-W, W);
        all.retain(|p| status(&i, *p) == want);
        if let Some(p) = all.choose(rng) {
            break (i, *p);
        }
    };
    let (at, check) = (point_text(p), i.check(p));
    let mut parts = vec![l5!(
        "Put the point {at} in the inequality: {check}",
        "Sustituye el punto {at} en la inecuación: {check}",
        "Ordezkatu {at} puntua inekuazioan: {check}",
        "Substitueix el punt {at} a la inequació: {check}",
        "Substitúe o punto {at} na inecuación: {check}",
    )];
    if i.on_border(p) {
        parts.push(l5!(
            "Both sides are equal: the point is on the border",
            "Los dos lados son iguales: el punto está en la frontera",
            "Bi aldeak berdinak dira: puntua mugan dago",
            "Els dos costats són iguals: el punt és a la frontera",
            "Os dous lados son iguais: o punto está na fronteira",
        ));
        parts.push(border_rule(i.op.strict()));
    }
    parts.push(if i.holds(p) {
        l5!(
            "So it is a solution",
            "Por tanto, es solución",
            "Beraz, soluzioa da",
            "Per tant, és solució",
            "Polo tanto, é solución"
        )
    } else {
        l5!(
            "So it is not a solution",
            "Por tanto, no es solución",
            "Beraz, ez da soluzioa",
            "Per tant, no és solució",
            "Polo tanto, non é solución",
        )
    });
    choice_q(
        l5!(
            "Is the point {at} a solution of the inequality?",
            "¿Es el punto {at} solución de la inecuación?",
            "{at} puntua inekuazioaren soluzioa al da?",
            "És el punt {at} solució de la inequació?",
            "É o punto {at} solución da inecuación?",
        ),
        i.text(),
        strings(&STATUS),
        want.to_string(),
        Some(steps(&parts)),
    )
}

/// The two cuts of a border with the axes, or where it is parallel to one.
fn border_step(i: &Ineq) -> L10n {
    let line = i.border();
    if i.a == 0 || i.b == 0 {
        return l5!(
            "The border is the line {line}, parallel to one of the axes",
            "La frontera es la recta {line}, paralela a uno de los ejes",
            "Muga {line} zuzena da, ardatz batekiko paraleloa",
            "La frontera és la recta {line}, paral·lela a un dels eixos",
            "A fronteira é a recta {line}, paralela a un dos eixes",
        );
    }
    let (px, py) = (
        point_text((cut(i, true).unwrap_or(0), 0)),
        point_text((0, cut(i, false).unwrap_or(0))),
    );
    l5!(
        "The border is the line {line}, which goes through {px} and {py}",
        "La frontera es la recta {line}, que pasa por {px} y {py}",
        "Muga {line} zuzena da, {px} eta {py} puntuetatik igarotzen dena",
        "La frontera és la recta {line}, que passa per {px} i {py}",
        "A fronteira é a recta {line}, que pasa por {px} e {py}",
    )
}

fn which_drawn<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let i = half(rng, t);
    let wrong = mistaken(rng, &i).iter().map(Ineq::text).collect();
    let choices = ranked_choices(rng, &i.text(), wrong);
    choice_q(
        l5!(
            "Which inequality is drawn? The shaded part shows its solutions, and a dashed border is not included.",
            "¿Qué inecuación está dibujada? La parte sombreada son sus soluciones, y una frontera discontinua no está incluida.",
            "Zein inekuazio dago marraztuta? Zati itzaleztatua haren soluzioak dira, eta muga etena ez dago barne.",
            "Quina inequació està dibuixada? La part ombrejada són les seves solucions, i una frontera discontínua no hi està inclosa.",
            "Que inecuación está debuxada? A parte sombreada son as súas solucións, e unha fronteira descontinua non está incluída.",
        ),
        "?".into(),
        choices,
        i.text(),
        Some(steps(&[
            border_step(&i),
            border_rule(i.op.strict()),
            side_rule(&i),
        ])),
    )
    .with_figure(draw(&[i], -W, W, &[]))
}

/// Four drawings under their letters, the right one among them.
fn pick<R: Rng + ?Sized>(
    rng: &mut R,
    prompt: L10n,
    right: Vec<Ineq>,
    wrong: Vec<Vec<Ineq>>,
    (lo, hi): (i64, i64),
    mut parts: Vec<L10n>,
) -> Question {
    let expression = system_text(&right);
    let mut all: Vec<(bool, Vec<Ineq>)> = wrong.into_iter().map(|w| (false, w)).collect();
    all.push((true, right));
    all.shuffle(rng);
    let k = all.iter().position(|v| v.0).unwrap_or(0);
    let g = ["A", "B", "C", "D"][k];
    parts.push(l5!(
        "It is graph {g}",
        "Es la gráfica {g}",
        "{g} grafikoa da",
        "És la gràfica {g}",
        "É a gráfica {g}",
    ));
    let graphs = all.iter().map(|v| draw(&v.1, lo, hi, &[])).collect();
    let choices = strings(&GRAPHS);
    choice_q(
        prompt,
        expression,
        choices,
        GRAPHS[k].into(),
        Some(steps(&parts)),
    )
    .with_figure(Figure::Graphs { graphs })
}

fn which_half_plane<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let i = half(rng, t);
    let wrong = mistaken(rng, &i).into_iter().map(|w| vec![w]).collect();
    pick(
        rng,
        l5!(
            "Which graph shows the solutions of the inequality? A dashed border is not included.",
            "¿Qué gráfica muestra las soluciones de la inecuación? Una frontera discontinua no está incluida.",
            "Zein grafikok erakusten ditu inekuazioaren soluzioak? Muga etena ez dago barne.",
            "Quina gràfica mostra les solucions de la inequació? Una frontera discontínua no hi està inclosa.",
            "Que gráfica mostra as solucións da inecuación? Unha fronteira descontinua non está incluída.",
        ),
        vec![i],
        wrong,
        (-W, W),
        vec![border_step(&i), border_rule(i.op.strict()), side_rule(&i)],
    )
}

fn how_is_it_drawn<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let i = half(rng, t);
    let ans = how_drawn(&i).expect("the border never goes through (0, 0)");
    choice_q(
        l5!(
            "How is this inequality drawn?",
            "¿Cómo se dibuja esta inecuación?",
            "Nola marrazten da inekuazio hau?",
            "Com es dibuixa aquesta inequació?",
            "Como se debuxa esta inecuación?",
        ),
        i.text(),
        strings(&DRAWN),
        ans.into(),
        Some(steps(&[border_rule(i.op.strict()), side_rule(&i)])),
    )
}

fn border_cut<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let i = loop {
        let i = half(rng, t);
        if i.a != 0 && i.b != 0 {
            break i;
        }
    };
    let on_x = rng.gen_bool(0.5);
    let v = cut(&i, on_x).expect("whole cuts");
    let other = cut(&i, !on_x).expect("whole cuts");
    let (axis, zero, eq) = if on_x {
        ("x", "y", i.border())
    } else {
        ("y", "x", i.border())
    };
    let at = int(v);
    super::world9::num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "At which value of {axis} does the border of the inequality cut the {axis}-axis?",
            "¿En qué valor de {axis} corta la frontera de la inecuación al eje {axis}?",
            "Zein {axis} baliotan ebakitzen du inekuazioaren mugak {axis} ardatza?",
            "En quin valor de {axis} talla la frontera de la inequació l’eix {axis}?",
            "En que valor de {axis} corta a fronteira da inecuación o eixe {axis}?",
        ),
        format!("{} → {axis} = ?", i.text()),
        r(v, 1),
        &[r(other, 1), r(-v, 1), r(i.c, 1)],
        steps(&[
            l5!(
                "The border is the line {eq}",
                "La frontera es la recta {eq}",
                "Muga {eq} zuzena da",
                "La frontera és la recta {eq}",
                "A fronteira é a recta {eq}",
            ),
            l5!(
                "On the {axis}-axis {zero} = 0, and that gives {axis} = {at}",
                "En el eje {axis}, {zero} = 0, y queda {axis} = {at}",
                "{axis} ardatzean {zero} = 0 da, eta {axis} = {at} geratzen da",
                "A l’eix {axis}, {zero} = 0, i queda {axis} = {at}",
                "No eixe {axis}, {zero} = 0, e queda {axis} = {at}",
            ),
        ]),
    )
}

pub(super) fn linear_inequalities_plane<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    match (t, rng.gen_range(0..5)) {
        (0, 0) => solution_point(rng, 0, true),
        (0, 1) => border_cut(rng, 0, wants_choice(i)),
        (0, 2) => which_drawn(rng, 0),
        (0, 3) => how_is_it_drawn(rng, 0),
        (0, _) => which_half_plane(rng, 0),
        (1, 0) => solution_point(rng, 1, true),
        (1, 1) => border_cut(rng, 1, wants_choice(i)),
        (1, 2) => which_drawn(rng, 1),
        (1, 3) => point_status(rng, 1),
        (1, _) => how_is_it_drawn(rng, 1),
        (_, 0) => solution_point(rng, 2, false),
        (_, 1) => which_drawn(rng, 2),
        (_, 2) => which_half_plane(rng, 2),
        _ => point_status(rng, 2),
    }
}

// ------------------------------------------------------------------ regions

/// A bounded region: its inequalities and its vertices, in turn.
#[derive(Clone)]
struct Region {
    v: Vec<Ineq>,
    at: Vec<P>,
}

impl Region {
    /// Only if every vertex is a whole point of 0…8, every inequality is a side of it, and it is
    /// large enough to see and to have points inside.
    fn new(v: Vec<Ineq>) -> Option<Region> {
        let at = corners(&v)?;
        let ok = at.len() == v.len()
            && at
                .iter()
                .all(|p| (0..=8).contains(&p.0) && (0..=8).contains(&p.1))
            && v.iter()
                .all(|i| at.iter().filter(|p| i.on_border(**p)).count() == 2);
        let twice: i64 = (0..at.len())
            .map(|k| {
                let (p, q) = (at[k], at[(k + 1) % at.len()]);
                p.0 * q.1 - q.0 * p.1
            })
            .sum();
        let near = |p: P, q: P| (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2) < 4;
        let apart = (0..at.len()).all(|k| !near(at[k], at[(k + 1) % at.len()]));
        let region = Region { v, at };
        (ok && twice >= 12 && apart && region.inner().len() >= 2).then_some(region)
    }

    /// The whole points inside, on no border.
    fn inner(&self) -> Vec<P> {
        let mut all = lattice(0, 8);
        all.retain(|p| self.v.iter().all(|i| i.holds(*p) && !i.on_border(*p)));
        all
    }

    fn hi(&self) -> i64 {
        let top = self.at.iter().map(|p| p.0.max(p.1)).max().unwrap_or(0);
        (top + 1).max(6)
    }

    fn figure(&self, named: bool) -> Figure {
        let pts: &[P] = if named { &self.at } else { &[] };
        draw(&self.v, -1, self.hi(), pts)
    }
}

const X0: Ineq = Ineq {
    a: 1,
    b: 0,
    c: 0,
    op: Op::Ge,
    solved: false,
};
const Y0: Ineq = Ineq {
    a: 0,
    b: 1,
    c: 0,
    op: Op::Ge,
    solved: false,
};

fn tries<R: Rng + ?Sized>(rng: &mut R, mut f: impl FnMut(&mut R) -> Option<Region>) -> Region {
    loop {
        if let Some(r) = f(rng) {
            return r;
        }
    }
}

/// x ≥ 0, y ≥ 0 and one more side.
fn corner_triangle<R: Rng + ?Sized>(rng: &mut R) -> Region {
    tries(rng, |rng| {
        let (p, q): (i64, i64) = (rng.gen_range(3..=8), rng.gen_range(3..=8));
        let g = gcd(p, q);
        let i = Ineq::new(q / g, p / g, Op::Le, p * q / g);
        (i.a <= 5 && i.b <= 5).then_some(())?;
        Region::new(vec![X0, Y0, i])
    })
}

/// x ≥ 0, y ≥ 0 and two more sides.
fn corner_quad<R: Rng + ?Sized>(rng: &mut R) -> Region {
    tries(rng, |rng| {
        let p = (rng.gen_range(1..=6), rng.gen_range(1..=6));
        let mut line = || {
            let (a, b) = *[
                (1, 0),
                (0, 1),
                (1, 1),
                (1, 1),
                (2, 1),
                (1, 2),
                (3, 1),
                (1, 3),
                (3, 2),
                (2, 3),
            ]
            .choose(rng)
            .unwrap();
            Ineq::new(a, b, Op::Le, a * p.0 + b * p.1)
        };
        Region::new(vec![X0, Y0, line(), line()])
    })
}

/// `k` sides in any direction.
fn free_region<R: Rng + ?Sized>(rng: &mut R, k: usize) -> Region {
    tries(rng, |rng| {
        let mut v = vec![];
        let mut p = (0, 0);
        for j in 0..k {
            // Two sides through each whole point, so that few tries are needed.
            if j % 2 == 0 {
                p = (rng.gen_range(0..=8), rng.gen_range(0..=8));
            }
            let (a, b) = *[
                (1, 0),
                (0, 1),
                (1, 1),
                (1, 1),
                (1, -1),
                (1, -1),
                (2, 1),
                (1, 2),
                (2, -1),
                (1, -2),
            ]
            .choose(rng)
            .unwrap();
            let op = if rng.gen_bool(0.5) { Op::Le } else { Op::Ge };
            v.push(Ineq::new(a, b, op, a * p.0 + b * p.1));
        }
        // (−3 ≤ x: only sides that a player would write.)
        v.iter().all(|i| i.c >= 0 || i.b < 0).then_some(())?;
        v.sort_by_key(|i| (i.a != 0 && i.b != 0, i.a == 0));
        Region::new(v)
    })
}

fn region<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Region {
    match (t, rng.gen_range(0..4)) {
        (0, 0..=2) => corner_triangle(rng),
        (0, _) | (1, 0..=1) => corner_quad(rng),
        (1, _) => free_region(rng, 3),
        (_, 0) => corner_quad(rng),
        (_, 1) => free_region(rng, 3),
        _ => free_region(rng, 4),
    }
}

/// Two half-planes that cut (their region goes on without end, so it is never drawn).
fn wedge<R: Rng + ?Sized>(rng: &mut R) -> Vec<Ineq> {
    loop {
        let (i, j) = (half(rng, 0), half(rng, 0));
        if i.a * j.b != i.b * j.a {
            return vec![i, j];
        }
    }
}

fn point_in_region<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let v = if t == 0 && rng.gen_bool(0.5) {
        wedge(rng)
    } else {
        region(rng, t).v
    };
    let mut all = lattice(0, 8);
    all.retain(|p| v.iter().all(|i| !i.on_border(*p)));
    all.shuffle(rng);
    let missed = |p: &P| v.iter().filter(|i| !i.holds(*p)).count();
    let Some(ans) = all.iter().find(|p| missed(p) == 0).copied() else {
        return point_in_region(rng, t);
    };
    // Points that miss only one inequality, not always the same one.
    let mut bad: Vec<(usize, P)> = all
        .iter()
        .filter(|p| missed(p) == 1)
        .map(|p| (v.iter().position(|i| !i.holds(*p)).unwrap_or(0), *p))
        .collect();
    let mut seen = vec![];
    // (Cached: the key depends on what came before, so it is worked out once for each.)
    bad.sort_by_cached_key(|(k, _)| {
        let again = seen.iter().filter(|s| *s == k).count();
        seen.push(*k);
        again
    });
    if bad.len() < 3 {
        return point_in_region(rng, t);
    }
    bad.truncate(3);
    let lines: Vec<(P, &Ineq)> = bad.iter().map(|(k, p)| (*p, &v[*k])).collect();
    let good: Vec<String> = v.iter().map(|i| i.check(ans)).collect();
    let (at, good, lines) = (point_text(ans), good.join("; "), each_check(&lines));
    let mut choices: Vec<String> = bad.iter().map(|(_, p)| point_text(*p)).collect();
    choices.push(at.clone());
    choices.shuffle(rng);
    choice_q(
        l5!(
            "Which of these points belongs to the region? It has to meet all the inequalities.",
            "¿Cuál de estos puntos pertenece a la región? Tiene que cumplir todas las inecuaciones.",
            "Puntu hauetako zein dago eskualdean? Inekuazio guztiak bete behar ditu.",
            "Quin d’aquests punts pertany a la regió? Ha de complir totes les inequacions.",
            "Cal destes puntos pertence á rexión? Ten que cumprir todas as inecuacións.",
        ),
        system_text(&v),
        choices,
        at.clone(),
        Some(steps(&[
            l5!(
                "The point {at} meets them all: {good}",
                "El punto {at} las cumple todas: {good}",
                "{at} puntuak guztiak betetzen ditu: {good}",
                "El punt {at} les compleix totes: {good}",
                "O punto {at} cúmpreas todas: {good}",
            ),
            l5!(
                "Each of the others misses one: {lines}",
                "A cada uno de los demás le falla una: {lines}",
                "Beste puntu bakoitzak bat ez du betetzen: {lines}",
                "A cadascun dels altres li’n falla una: {lines}",
                "A cada un dos demais fállalle unha: {lines}",
            ),
        ])),
    )
}

/// Which inequality a point outside the region does not meet.
fn which_fails<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let g = if t == 1 {
        corner_quad(rng)
    } else {
        free_region(rng, 4)
    };
    let mut all = lattice(0, 8);
    all.retain(|p| {
        g.v.iter().all(|i| !i.on_border(*p)) && g.v.iter().filter(|i| !i.holds(*p)).count() == 1
    });
    let Some(p) = all.choose(rng).copied() else {
        return which_fails(rng, t);
    };
    let bad = g.v.iter().find(|i| !i.holds(p)).expect("one fails");
    let (at, ans, no) = (point_text(p), bad.text(), bad.check(p));
    let good: Vec<String> =
        g.v.iter()
            .filter(|i| i.holds(p))
            .map(|i| i.check(p))
            .collect();
    let good = good.join("; ");
    let mut choices: Vec<String> = g.v.iter().map(Ineq::text).collect();
    choices.shuffle(rng);
    choice_q(
        l5!(
            "The point {at} is not in the region. Which inequality does it not meet?",
            "El punto {at} no está en la región. ¿Qué inecuación no cumple?",
            "{at} puntua ez dago eskualdean. Zein inekuazio ez du betetzen?",
            "El punt {at} no és a la regió. Quina inequació no compleix?",
            "O punto {at} non está na rexión. Que inecuación non cumpre?",
        ),
        system_text(&g.v),
        choices,
        ans.clone(),
        Some(steps(&[
            l5!(
                "Put {at} in each inequality. These three are met: {good}",
                "Sustituye {at} en cada inecuación. Estas tres se cumplen: {good}",
                "Ordezkatu {at} inekuazio bakoitzean. Hiru hauek betetzen dira: {good}",
                "Substitueix {at} a cada inequació. Aquestes tres es compleixen: {good}",
                "Substitúe {at} en cada inecuación. Estas tres cúmprense: {good}",
            ),
            l5!(
                "This one is not, {ans}: {no}",
                "Esta no, {ans}: {no}",
                "Hau ez, {ans}: {no}",
                "Aquesta no, {ans}: {no}",
                "Esta non, {ans}: {no}",
            ),
        ])),
    )
}

/// The regions that come from one mistake in a side, all different in the window and visible.
fn mistaken_regions<R: Rng + ?Sized>(rng: &mut R, g: &Region, from: usize) -> Vec<Vec<Ineq>> {
    let (lo, hi) = (-1, g.hi());
    let shape = |v: &[Ineq]| -> Vec<bool> {
        // By halves: two regions that look different differ in some of these points.
        let k = 2 * (hi - lo);
        (0..=k)
            .flat_map(|x| (0..=k).map(move |y| (x + 2 * lo, y + 2 * lo)))
            .map(|p| {
                v.iter()
                    .all(|i| Ineq { c: 2 * i.c, ..*i }.holds(p) || 2 * i.c == i.value(p))
            })
            .collect()
    };
    let mut seen = vec![shape(&g.v)];
    let mut ways = vec![];
    for (k, i) in g.v.iter().enumerate().skip(from) {
        ways.push((k, i.with(i.op.flipped())));
        ways.push((k, i.swapped()));
    }
    // Both changed too, in case the single changes are not enough.
    ways.shuffle(rng);
    let mut out: Vec<Vec<Ineq>> = vec![];
    for (k, w) in ways {
        // (x ≤ 4 and y ≤ 4: swapping one would write the other twice.)
        if g.v.iter().any(|o| o.same(&w)) {
            continue;
        }
        let mut v = g.v.clone();
        v[k] = w;
        let s = shape(&v);
        // Large enough to be seen, and each border crosses the window well inside.
        let size = s.iter().filter(|b| **b).count();
        let fits = border_fits(&w, lo, hi);
        if size >= 8 && fits && !seen.contains(&s) && out.len() < 3 {
            seen.push(s);
            out.push(v);
        }
    }
    out
}

/// At least two whole points of the border are inside the window.
fn border_fits(i: &Ineq, lo: i64, hi: i64) -> bool {
    let on = lattice(lo + 1, hi - 1);
    on.iter().filter(|p| i.on_border(**p)).count() >= 2
}

fn region_step(v: &[Ineq]) -> L10n {
    let rows: Vec<String> = v.iter().map(|i| i.border()).collect();
    let rows = rows.join("; ");
    l5!(
        "Draw the border of each inequality: {rows}",
        "Dibuja la frontera de cada inecuación: {rows}",
        "Marraztu inekuazio bakoitzaren muga: {rows}",
        "Dibuixa la frontera de cada inequació: {rows}",
        "Debuxa a fronteira de cada inecuación: {rows}",
    )
}

fn vertices_step(at: &[P]) -> L10n {
    let v: Vec<String> = at.iter().map(|p| point_text(*p)).collect();
    let v = v.join(", ");
    l5!(
        "The vertices of the region are {v}",
        "Los vértices de la región son {v}",
        "Eskualdearen erpinak hauek dira: {v}",
        "Els vèrtexs de la regió són {v}",
        "Os vértices da rexión son {v}",
    )
}

fn which_region<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let g = region(rng, t);
    let wrong = mistaken_regions(rng, &g, 0);
    if wrong.len() < 3 {
        return which_region(rng, t);
    }
    let inner = *g.inner().choose(rng).expect("points inside");
    let good: Vec<String> = g.v.iter().map(|i| i.check(inner)).collect();
    let (at, good) = (point_text(inner), good.join("; "));
    pick(
        rng,
        l5!(
            "Which graph shows the feasible region, the points that meet all the inequalities?",
            "¿Qué gráfica muestra la región factible, es decir, los puntos que cumplen todas las inecuaciones?",
            "Zein grafikok erakusten du eskualde bideragarria, hau da, inekuazio guztiak betetzen dituzten puntuak?",
            "Quina gràfica mostra la regió factible, és a dir, els punts que compleixen totes les inequacions?",
            "Que gráfica mostra a rexión factible, é dicir, os puntos que cumpren todas as inecuacións?",
        ),
        g.v.clone(),
        wrong,
        (-1, g.hi()),
        vec![
            region_step(&g.v),
            vertices_step(&g.at),
            l5!(
                "Check with a point inside, {at}: {good}",
                "Compruébalo con un punto de dentro, {at}: {good}",
                "Egiaztatu barruko puntu batekin, {at}: {good}",
                "Comprova-ho amb un punt de dins, {at}: {good}",
                "Compróbao cun punto de dentro, {at}: {good}",
            ),
        ],
    )
}

/// x ≥ 0 and y ≥ 0 are given: which two inequalities complete the drawn region.
fn which_system<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let g = corner_quad(rng);
    let wrong = mistaken_regions(rng, &g, 2);
    if wrong.len() < 3 {
        return which_system(rng);
    }
    let ans = system_text(&g.v[2..]);
    let mut choices: Vec<String> = wrong.iter().map(|w| system_text(&w[2..])).collect();
    choices.push(ans.clone());
    choices.shuffle(rng);
    let rows: Vec<String> = g.v[2..]
        .iter()
        .map(|i| {
            let on: Vec<String> =
                g.at.iter()
                    .filter(|p| i.on_border(**p))
                    .map(|p| point_text(*p))
                    .collect();
            format!("{} ({})", i.border(), on.join(", "))
        })
        .collect();
    let rows = rows.join("; ");
    let inner = *g.inner().choose(rng).expect("points inside");
    let good: Vec<String> = g.v[2..].iter().map(|i| i.check(inner)).collect();
    let (at, good) = (point_text(inner), good.join("; "));
    choice_q(
        l5!(
            "Which inequalities complete the region of the drawing?",
            "¿Qué inecuaciones completan la región del dibujo?",
            "Zein inekuaziok osatzen dute marrazkiko eskualdea?",
            "Quines inequacions completen la regió del dibuix?",
            "Que inecuacións completan a rexión do debuxo?",
        ),
        "x ≥ 0, y ≥ 0, ?".into(),
        choices,
        ans,
        Some(steps(&[
            l5!(
                "Read two points of each border and find its line: {rows}",
                "Lee dos puntos de cada frontera y halla su recta: {rows}",
                "Irakurri muga bakoitzaren bi puntu eta aurkitu haren zuzena: {rows}",
                "Llegeix dos punts de cada frontera i troba’n la recta: {rows}",
                "Le dous puntos de cada fronteira e acha a súa recta: {rows}",
            ),
            l5!(
                "A point inside, such as {at}, gives the signs: {good}",
                "Un punto de dentro, por ejemplo {at}, da los signos: {good}",
                "Barruko puntu batek, adibidez {at}, zeinuak ematen ditu: {good}",
                "Un punt de dins, per exemple {at}, dona els signes: {good}",
                "Un punto de dentro, por exemplo {at}, dá os signos: {good}",
            ),
        ])),
    )
    .with_figure(g.figure(false))
}

/// The vertex where two borders meet.
fn borders_meet<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let g = if t < 2 {
        corner_quad(rng)
    } else {
        free_region(rng, 4)
    };
    let slanted = |i: &Ineq| i.a != 0 && i.b != 0;
    let mut pairs = vec![];
    for (k, i) in g.v.iter().enumerate() {
        for j in &g.v[k + 1..] {
            // One of them has both letters: something to work out.
            if let Some(p) = meet_whole(i, j).filter(|p| g.at.contains(p)) {
                if slanted(i) && slanted(j) || (t == 0 && (slanted(i) || slanted(j))) {
                    pairs.push((*i, *j, p));
                }
            }
        }
    }
    let Some((i, j, p)) = pairs.choose(rng).copied() else {
        return borders_meet(rng, t, choice);
    };
    let (e, f, at) = (i.border(), j.border(), point_text(p));
    let (x, y) = (int(p.0), int(p.1));
    let (c, d) = (i.check(p), j.check(p));
    let expl = steps(&[
        l5!(
            "Solve the system of the two borders, {e} and {f}: x = {x}, y = {y}",
            "Resuelve el sistema de las dos fronteras, {e} y {f}: x = {x}, y = {y}",
            "Ebatzi bi mugen sistema, {e} eta {f}: x = {x}, y = {y}",
            "Resol el sistema de les dues fronteres, {e} i {f}: x = {x}, y = {y}",
            "Resolve o sistema das dúas fronteiras, {e} e {f}: x = {x}, y = {y}",
        ),
        l5!(
            "Check: {c}; {d}",
            "Comprobación: {c}; {d}",
            "Egiaztapena: {c}; {d}",
            "Comprovació: {c}; {d}",
            "Comprobación: {c}; {d}",
        ),
    ]);
    let prompt = l5!(
        "At which point do the borders of these two inequalities meet?",
        "¿En qué punto se cortan las fronteras de estas dos inecuaciones?",
        "Zein puntutan ebakitzen dira bi inekuazio hauen mugak?",
        "En quin punt es tallen les fronteres d’aquestes dues inequacions?",
        "En que punto se cortan as fronteiras destas dúas inecuacións?",
    );
    let expression = system_text(&[i, j]);
    if !choice {
        let ans = crate::answer::point_str(p.0, p.1);
        return typed(Input::Point, prompt, expression, ans, Some(expl));
    }
    // Points on one of the borders only, and the swapped one.
    let mut near = lattice(0, 8);
    near.retain(|q| *q != p && (i.on_border(*q) != j.on_border(*q)));
    near.shuffle(rng);
    let mut wrong = vec![(p.1, p.0)];
    wrong.extend(near);
    let wrong = wrong.into_iter().map(point_text).collect();
    let choices = ranked_choices(rng, &at, wrong);
    choice_q(prompt, expression, choices, at, Some(expl))
}

/// Which point is a vertex: the others are where borders meet outside, or points of the region
/// that are no corner.
fn which_vertex<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let g = region(rng, t);
    let mut at = g.at.clone();
    at.retain(|p| *p != (0, 0));
    let ans = *at.choose(rng).expect("three vertices");
    let mut outside: Vec<P> = vec![];
    for (k, i) in g.v.iter().enumerate() {
        for j in &g.v[k + 1..] {
            outside.extend(meet_whole(i, j).filter(|p| p.0.abs() <= 12 && p.1.abs() <= 12));
        }
    }
    outside.retain(|p| !g.at.contains(p));
    outside.sort_unstable();
    outside.dedup();
    outside.shuffle(rng);
    outside.truncate(2);
    let mut rest = lattice(0, 8);
    rest.retain(|p| g.v.iter().all(|i| i.holds(*p)) && !g.at.contains(p));
    rest.shuffle(rng);
    // One on a border and one inside, in turn.
    let (on, inside): (Vec<P>, Vec<P>) = rest
        .into_iter()
        .partition(|p| g.v.iter().any(|i| i.on_border(*p)));
    let mut wrong = outside;
    let most = on.len().max(inside.len());
    for k in 0..most {
        wrong.extend(on.get(k));
        wrong.extend(inside.get(k));
    }
    if wrong.len() < 3 {
        return which_vertex(rng, t);
    }
    let wrong = wrong.into_iter().map(point_text).collect();
    let right = point_text(ans);
    let choices = ranked_choices(rng, &right, wrong);
    let two: Vec<&Ineq> = g.v.iter().filter(|i| i.on_border(ans)).collect();
    let (e, f) = (two[0].border(), two[1].border());
    let good: Vec<String> =
        g.v.iter()
            .filter(|i| !i.on_border(ans))
            .map(|i| i.check(ans))
            .collect();
    let good = good.join("; ");
    choice_q(
        l5!(
            "Which of these points is a vertex of the region?",
            "¿Cuál de estos puntos es un vértice de la región?",
            "Puntu hauetako zein da eskualdearen erpin bat?",
            "Quin d’aquests punts és un vèrtex de la regió?",
            "Cal destes puntos é un vértice da rexión?",
        ),
        system_text(&g.v),
        choices,
        right.clone(),
        Some(steps(&[
            l5!(
                "A vertex is where two borders meet, and it has to meet the other inequalities too",
                "Un vértice es donde se cortan dos fronteras, y además tiene que cumplir las demás inecuaciones",
                "Erpin batean bi muga ebakitzen dira, eta gainerako inekuazioak ere bete behar ditu",
                "Un vèrtex és on es tallen dues fronteres, i a més ha de complir les altres inequacions",
                "Un vértice é onde se cortan dúas fronteiras, e ademais ten que cumprir as demais inecuacións",
            ),
            l5!(
                "{right} is on {e} and {f}, and it meets the rest: {good}",
                "{right} está en {e} y en {f}, y cumple el resto: {good}",
                "{right} puntua {e} eta {f} mugetan dago, eta gainerakoa betetzen du: {good}",
                "{right} és a {e} i a {f}, i compleix la resta: {good}",
                "{right} está en {e} e en {f}, e cumpre o resto: {good}",
            ),
        ])),
    )
}

pub(super) fn feasible_region<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..4)) {
        (0, 0) => point_in_region(rng, 0),
        (0, 1) => borders_meet(rng, 0, choice),
        (0, 2) => which_region(rng, 0),
        (0, _) => which_vertex(rng, 0),
        (1, 0) => point_in_region(rng, 1),
        (1, 1) => borders_meet(rng, 1, choice),
        (1, 2) => which_system(rng),
        (1, _) => which_fails(rng, 1),
        (_, 0) => which_region(rng, 2),
        (_, 1) => borders_meet(rng, 2, choice),
        (_, 2) => which_vertex(rng, 2),
        _ if rng.gen_bool(0.5) => which_system(rng),
        _ => which_fails(rng, 2),
    }
}

// ------------------------------------------------------------------ the best value

/// z = px + qy with only one best vertex.
fn goal<R: Rng + ?Sized>(rng: &mut R, at: &[P], max: bool, signed: bool) -> Goal {
    loop {
        let q = rng.gen_range(1..=6);
        let z = Goal {
            p: rng.gen_range(1..=6),
            q: if signed && rng.gen_bool(0.35) { -q } else { q },
        };
        if z.p != z.q && z.best(at, max).is_some_and(|p| p != (0, 0)) {
            return z;
        }
    }
}

fn theorem(max: bool) -> L10n {
    if max {
        l5!(
            "In a bounded region the greatest value of z is always at a vertex",
            "En una región acotada, el valor máximo de z está siempre en un vértice",
            "Eskualde bornatu batean, z-ren balio maximoa beti erpin batean dago",
            "En una regió acotada, el valor màxim de z és sempre en un vèrtex",
            "Nunha rexión acoutada, o valor máximo de z está sempre nun vértice",
        )
    } else {
        l5!(
            "In a bounded region the least value of z is always at a vertex",
            "En una región acotada, el valor mínimo de z está siempre en un vértice",
            "Eskualde bornatu batean, z-ren balio minimoa beti erpin batean dago",
            "En una regió acotada, el valor mínim de z és sempre en un vèrtex",
            "Nunha rexión acoutada, o valor mínimo de z está sempre nun vértice",
        )
    }
}

fn table_step(z: &Goal, at: &[P], max: bool) -> L10n {
    let best = z.best(at, max).expect("one best vertex");
    let (zt, table, v, p) = (z.text(), z.table(at), int(z.at(best)), point_text(best));
    if max {
        l5!(
            "Work out {zt} at each one: {table}. The greatest is {v}, at {p}",
            "Calcula {zt} en cada uno: {table}. El mayor es {v}, en {p}",
            "Kalkulatu {zt} bakoitzean: {table}. Handiena {v} da, {p} puntuan",
            "Calcula {zt} a cadascun: {table}. El més gran és {v}, en {p}",
            "Calcula {zt} en cada un: {table}. O maior é {v}, en {p}",
        )
    } else {
        l5!(
            "Work out {zt} at each one: {table}. The least is {v}, at {p}",
            "Calcula {zt} en cada uno: {table}. El menor es {v}, en {p}",
            "Kalkulatu {zt} bakoitzean: {table}. Txikiena {v} da, {p} puntuan",
            "Calcula {zt} a cadascun: {table}. El més petit és {v}, en {p}",
            "Calcula {zt} en cada un: {table}. O menor é {v}, en {p}",
        )
    }
}

fn z_value<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (p, z) = loop {
        let p = (rng.gen_range(1..=8), rng.gen_range(1..=8));
        let q = rng.gen_range(2..=6);
        let z = Goal {
            p: rng.gen_range(2..=6),
            q: if rng.gen_bool(0.25) { -q } else { q },
        };
        if p.0 != p.1 && z.p != z.q {
            break (p, z);
        }
    };
    let (at, line, x, y) = (point_text(p), z.line(p), int(p.0), int(p.1));
    super::world9::num_q(
        rng,
        choice,
        Input::Integer,
        l5!(
            "What is the value of z at the point {at}?",
            "¿Cuánto vale z en el punto {at}?",
            "Zenbat balio du z-k {at} puntuan?",
            "Quant val z en el punt {at}?",
            "Canto vale z no punto {at}?",
        ),
        format!("{}, {at} → z = ?", z.text()),
        r(z.at(p), 1),
        &[
            r(z.at((p.1, p.0)), 1),
            r(z.p * p.0 - z.q * p.1, 1),
            r(p.0 + p.1, 1),
        ],
        steps(&[l5!(
            "Put x = {x} and y = {y}: z = {line}",
            "Sustituye x = {x} e y = {y}: z = {line}",
            "Ordezkatu x = {x} eta y = {y}: z = {line}",
            "Substitueix x = {x} i y = {y}: z = {line}",
            "Substitúe x = {x} e y = {y}: z = {line}",
        )]),
    )
}

fn best_prompt(max: bool, listed: bool) -> L10n {
    match (max, listed) {
        (true, true) => l5!(
            "These are the vertices of the feasible region. What is the greatest value of z?",
            "Estos son los vértices de la región factible. ¿Cuál es el valor máximo de z?",
            "Hauek dira eskualde bideragarriaren erpinak. Zein da z-ren balio maximoa?",
            "Aquests són els vèrtexs de la regió factible. Quin és el valor màxim de z?",
            "Estes son os vértices da rexión factible. Cal é o valor máximo de z?",
        ),
        (false, true) => l5!(
            "These are the vertices of the feasible region. What is the least value of z?",
            "Estos son los vértices de la región factible. ¿Cuál es el valor mínimo de z?",
            "Hauek dira eskualde bideragarriaren erpinak. Zein da z-ren balio minimoa?",
            "Aquests són els vèrtexs de la regió factible. Quin és el valor mínim de z?",
            "Estes son os vértices da rexión factible. Cal é o valor mínimo de z?",
        ),
        (true, false) => l5!(
            "What is the greatest value of z in the shaded region?",
            "¿Cuál es el valor máximo de z en la región sombreada?",
            "Zein da z-ren balio maximoa eskualde itzaleztatuan?",
            "Quin és el valor màxim de z a la regió ombrejada?",
            "Cal é o valor máximo de z na rexión sombreada?",
        ),
        (false, false) => l5!(
            "What is the least value of z in the shaded region?",
            "¿Cuál es el valor mínimo de z en la región sombreada?",
            "Zein da z-ren balio minimoa eskualde itzaleztatuan?",
            "Quin és el valor mínim de z a la regió ombrejada?",
            "Cal é o valor mínimo de z na rexión sombreada?",
        ),
    }
}

/// A region and a function: the least value is only asked where (0, 0) is no vertex.
fn region_goal<R: Rng + ?Sized>(rng: &mut R, t: usize) -> (Region, Goal, bool) {
    let g = region(rng, t);
    let max = g.at.contains(&(0, 0)) || rng.gen_bool(0.4);
    let z = goal(rng, &g.at, max, t > 1);
    (g, z, max)
}

/// The best value, typed: from the vertices, or from the drawing.
fn best_value<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool, seen: bool) -> Question {
    let (g, z, max) = region_goal(rng, t);
    let v = z.at(z.best(&g.at, max).expect("one best vertex"));
    let mut others: Vec<i64> = g.at.iter().map(|p| z.at(*p)).filter(|x| *x != v).collect();
    others.sort_unstable_by_key(|x| (x - v).abs());
    let others: Vec<_> = others.into_iter().map(|x| r(x, 1)).collect();
    let list: Vec<String> = g.at.iter().map(|p| point_text(*p)).collect();
    let expression = if seen {
        format!("{} → z = ?", z.text())
    } else {
        format!("{}, {} → z = ?", list.join(", "), z.text())
    };
    let mut parts = vec![theorem(max)];
    if seen {
        parts.push(vertices_step(&g.at));
    }
    parts.push(table_step(&z, &g.at, max));
    let q = super::world9::num_q(
        rng,
        choice,
        Input::Integer,
        best_prompt(max, !seen),
        expression,
        r(v, 1),
        &others,
        steps(&parts),
    );
    if seen {
        q.with_figure(g.figure(true))
    } else {
        q
    }
}

/// The best vertex, by its name on the drawing.
fn best_vertex<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let (g, z, max) = region_goal(rng, t);
    let best = z.best(&g.at, max).expect("one best vertex");
    let k = g.at.iter().position(|p| *p == best).unwrap_or(0);
    let named: Vec<String> =
        g.at.iter()
            .zip(NAMES)
            .map(|(p, name)| format!("{name}{}", point_text(*p)))
            .collect();
    let (named, name) = (named.join(", "), NAMES[k]);
    let prompt = if max {
        l5!(
            "At which vertex of the shaded region is z greatest?",
            "¿En qué vértice de la región sombreada es z máxima?",
            "Eskualde itzaleztatuaren zein erpinetan da z maximoa?",
            "En quin vèrtex de la regió ombrejada és z màxima?",
            "En que vértice da rexión sombreada é z máxima?",
        )
    } else {
        l5!(
            "At which vertex of the shaded region is z least?",
            "¿En qué vértice de la región sombreada es z mínima?",
            "Eskualde itzaleztatuaren zein erpinetan da z minimoa?",
            "En quin vèrtex de la regió ombrejada és z mínima?",
            "En que vértice da rexión sombreada é z mínima?",
        )
    };
    choice_q(
        prompt,
        z.text(),
        strings(&NAMES[..g.at.len()]),
        name.into(),
        Some(steps(&[
            l5!(
                "Read the vertices: {named}",
                "Lee los vértices: {named}",
                "Irakurri erpinak: {named}",
                "Llegeix els vèrtexs: {named}",
                "Le os vértices: {named}",
            ),
            table_step(&z, &g.at, max),
            l5!(
                "It is vertex {name}",
                "Es el vértice {name}",
                "{name} erpina da",
                "És el vèrtex {name}",
                "É o vértice {name}"
            ),
        ])),
    )
    .with_figure(g.figure(true))
}

/// Tempting points that are no answer: where borders meet outside the region, best first.
fn outside_meets(v: &[Ineq], at: &[P], z: &Goal, max: bool) -> Vec<P> {
    let mut out: Vec<P> = vec![];
    for (k, i) in v.iter().enumerate() {
        for j in &v[k + 1..] {
            out.extend(meet_whole(i, j).filter(|p| p.0 >= 0 && p.1 >= 0 && !at.contains(p)));
        }
    }
    let sign = if max { -1 } else { 1 };
    out.sort_unstable_by_key(|p| (sign * z.at(*p), *p));
    out.dedup();
    out
}

/// The best point of a system, from start to end.
fn best_point<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let (g, z, max) = region_goal(rng, t);
    let best = z.best(&g.at, max).expect("one best vertex");
    let mut wrong: Vec<P> = outside_meets(&g.v, &g.at, &z, max)
        .into_iter()
        .take(1)
        .collect();
    let mut rest = g.at.clone();
    rest.retain(|p| *p != best);
    rest.shuffle(rng);
    wrong.extend(rest);
    let mut inner = g.inner();
    inner.shuffle(rng);
    wrong.extend(inner);
    let ans = point_text(best);
    let choices = ranked_choices(rng, &ans, wrong.into_iter().map(point_text).collect());
    let prompt = if max {
        l5!(
            "At which point of the feasible region is z greatest?",
            "¿En qué punto de la región factible es z máxima?",
            "Eskualde bideragarriaren zein puntutan da z maximoa?",
            "En quin punt de la regió factible és z màxima?",
            "En que punto da rexión factible é z máxima?",
        )
    } else {
        l5!(
            "At which point of the feasible region is z least?",
            "¿En qué punto de la región factible es z mínima?",
            "Eskualde bideragarriaren zein puntutan da z minimoa?",
            "En quin punt de la regió factible és z mínima?",
            "En que punto da rexión factible é z mínima?",
        )
    };
    choice_q(
        prompt,
        format!("{}, {}", system_text(&g.v), z.text()),
        choices,
        ans,
        Some(steps(&[
            theorem(max),
            vertices_step(&g.at),
            table_step(&z, &g.at, max),
        ])),
    )
}

// ------------------------------------------------------------------ short problems

type T = [&'static str; 5];

/// Two things that are made: who makes them, what each one needs, the total and the profit.
struct Story {
    intro: T,
    /// `{a}` for each x, `{b}` for each y, `{c}` at most.
    need: T,
    /// At most `{n}` in total.
    total: T,
    /// `{p}` € for each x, `{q}` € for each y.
    profit: T,
}

const STORIES: [Story; 4] = [
    Story {
        intro: [
            "A workshop makes x chairs and y tables.",
            "Un taller fabrica x sillas e y mesas.",
            "Tailer batek x aulki eta y mahai egiten ditu.",
            "Un taller fabrica x cadires i y taules.",
            "Un taller fabrica x cadeiras e y mesas.",
        ],
        need: [
            "Each chair needs {a} hours of work and each table {b}, and there are at most {c} hours.",
            "Cada silla necesita {a} horas de trabajo y cada mesa {b}, y hay como máximo {c} horas.",
            "Aulki bakoitzak {a} lanordu behar ditu eta mahai bakoitzak {b}, eta gehienez {c} ordu daude.",
            "Cada cadira necessita {a} hores de feina i cada taula {b}, i hi ha com a màxim {c} hores.",
            "Cada cadeira precisa {a} horas de traballo e cada mesa {b}, e hai como máximo {c} horas.",
        ],
        total: [
            "It has wood for at most {n} pieces of furniture.",
            "Tiene madera para {n} muebles como máximo.",
            "Gehienez {n} altzari egiteko zura du.",
            "Té fusta per a {n} mobles com a màxim.",
            "Ten madeira para {n} mobles como máximo.",
        ],
        profit: [
            "Each chair gives {p} € of profit and each table {q} €.",
            "Cada silla da {p} € de beneficio y cada mesa {q} €.",
            "Aulki bakoitzak {p} €-ko irabazia ematen du eta mahai bakoitzak {q} €-koa.",
            "Cada cadira dona {p} € de benefici i cada taula {q} €.",
            "Cada cadeira dá {p} € de beneficio e cada mesa {q} €.",
        ],
    },
    Story {
        intro: [
            "A bakery makes x sponge cakes and y apple pies.",
            "Una pastelería hace x bizcochos e y tartas de manzana.",
            "Gozotegi batek x bizkotxo eta y sagar-tarta egiten ditu.",
            "Una pastisseria fa x pans de pessic i y pastissos de poma.",
            "Unha pastelaría fai x biscoitos e y tortas de mazá.",
        ],
        need: [
            "Each cake needs {a} eggs and each pie {b}, and there are at most {c} eggs.",
            "Cada bizcocho lleva {a} huevos y cada tarta {b}, y hay como máximo {c} huevos.",
            "Bizkotxo bakoitzak {a} arrautza behar ditu eta tarta bakoitzak {b}, eta gehienez {c} arrautza daude.",
            "Cada pa de pessic porta {a} ous i cada pastís {b}, i hi ha com a màxim {c} ous.",
            "Cada biscoito leva {a} ovos e cada torta {b}, e hai como máximo {c} ovos.",
        ],
        total: [
            "In the oven there is room for at most {n} in total.",
            "En el horno caben como máximo {n} en total.",
            "Labean guztira gehienez {n} sartzen dira.",
            "Al forn n’hi caben com a màxim {n} en total.",
            "No forno caben como máximo {n} en total.",
        ],
        profit: [
            "Each cake gives {p} € of profit and each pie {q} €.",
            "Cada bizcocho da {p} € de beneficio y cada tarta {q} €.",
            "Bizkotxo bakoitzak {p} €-ko irabazia ematen du eta tarta bakoitzak {q} €-koa.",
            "Cada pa de pessic dona {p} € de benefici i cada pastís {q} €.",
            "Cada biscoito dá {p} € de beneficio e cada torta {q} €.",
        ],
    },
    Story {
        intro: [
            "To pay for a trip, a class prints x T-shirts and y bags.",
            "Para pagar un viaje, una clase estampa x camisetas e y bolsas.",
            "Bidaia bat ordaintzeko, ikasgela batek x kamiseta eta y poltsa estanpatzen ditu.",
            "Per pagar un viatge, una classe estampa x samarretes i y bosses.",
            "Para pagar unha viaxe, unha clase estampa x camisetas e y bolsas.",
        ],
        need: [
            "Each T-shirt takes {a} minutes and each bag {b}, and there are at most {c} minutes.",
            "Cada camiseta lleva {a} minutos y cada bolsa {b}, y hay como máximo {c} minutos.",
            "Kamiseta bakoitzak {a} minutu behar ditu eta poltsa bakoitzak {b}, eta gehienez {c} minutu daude.",
            "Cada samarreta necessita {a} minuts i cada bossa {b}, i hi ha com a màxim {c} minuts.",
            "Cada camiseta leva {a} minutos e cada bolsa {b}, e hai como máximo {c} minutos.",
        ],
        total: [
            "They have paint for at most {n} pieces.",
            "Tienen pintura para {n} piezas como máximo.",
            "Gehienez {n} pieza egiteko pintura dute.",
            "Tenen pintura per a {n} peces com a màxim.",
            "Teñen pintura para {n} pezas como máximo.",
        ],
        profit: [
            "Each T-shirt gives {p} € of profit and each bag {q} €.",
            "Cada camiseta da {p} € de beneficio y cada bolsa {q} €.",
            "Kamiseta bakoitzak {p} €-ko irabazia ematen du eta poltsa bakoitzak {q} €-koa.",
            "Cada samarreta dona {p} € de benefici i cada bossa {q} €.",
            "Cada camiseta dá {p} € de beneficio e cada bolsa {q} €.",
        ],
    },
    Story {
        intro: [
            "A farmer plants x rows of tomatoes and y rows of peppers.",
            "Una agricultora planta x filas de tomates e y filas de pimientos.",
            "Baserritar batek x ilara tomate eta y ilara piper landatzen ditu.",
            "Una pagesa planta x fileres de tomàquets i y fileres de pebrots.",
            "Unha labrega planta x filas de tomates e y filas de pementos.",
        ],
        need: [
            "Each row of tomatoes needs {a} litres of water a day and each row of peppers {b}, and there are at most {c} litres.",
            "Cada fila de tomates necesita {a} litros de agua al día y cada fila de pimientos {b}, y hay como máximo {c} litros.",
            "Tomate-ilara bakoitzak {a} litro ur behar ditu egunean eta piper-ilara bakoitzak {b}, eta gehienez {c} litro daude.",
            "Cada filera de tomàquets necessita {a} litres d’aigua al dia i cada filera de pebrots {b}, i hi ha com a màxim {c} litres.",
            "Cada fila de tomates precisa {a} litros de auga ao día e cada fila de pementos {b}, e hai como máximo {c} litros.",
        ],
        total: [
            "There is room for at most {n} rows.",
            "Hay sitio para {n} filas como máximo.",
            "Gehienez {n} ilararentzako lekua dago.",
            "Hi ha lloc per a {n} fileres com a màxim.",
            "Hai sitio para {n} filas como máximo.",
        ],
        profit: [
            "Each row of tomatoes gives {p} € of profit and each row of peppers {q} €.",
            "Cada fila de tomates da {p} € de beneficio y cada fila de pimientos {q} €.",
            "Tomate-ilara bakoitzak {p} €-ko irabazia ematen du eta piper-ilara bakoitzak {q} €-koa.",
            "Cada filera de tomàquets dona {p} € de benefici i cada filera de pebrots {q} €.",
            "Cada fila de tomates dá {p} € de beneficio e cada fila de pementos {q} €.",
        ],
    },
];

const RENT: [T; 3] = [
    [
        "A group rents x canoes and y kayaks.",
        "Un grupo alquila x canoas e y kayaks.",
        "Talde batek x kanoa eta y kayak alokatzen ditu.",
        "Un grup lloga x canoes i y caiacs.",
        "Un grupo aluga x canoas e y kaiaks.",
    ],
    [
        "They need at least {k} boats in total.",
        "Necesitan al menos {k} embarcaciones en total.",
        "Guztira gutxienez {k} ontzi behar dituzte.",
        "Necessiten almenys {k} embarcacions en total.",
        "Necesitan polo menos {k} embarcacións en total.",
    ],
    [
        "There are only {m} canoes and {n} kayaks. Each canoe costs {p} € and each kayak {q} €.",
        "Solo hay {m} canoas y {n} kayaks. Cada canoa cuesta {p} € y cada kayak {q} €.",
        "{m} kanoa eta {n} kayak baino ez daude. Kanoa bakoitzak {p} € balio du eta kayak bakoitzak {q} €.",
        "Només hi ha {m} canoes i {n} caiacs. Cada canoa costa {p} € i cada caiac {q} €.",
        "Só hai {m} canoas e {n} kaiaks. Cada canoa custa {p} € e cada kaiak {q} €.",
    ],
];

/// The sentence with its numbers.
fn tell(t: &T, values: &[(&str, i64)]) -> L10n {
    let v = t.map(|s| {
        values.iter().fold(s.to_string(), |s, (k, v)| {
            s.replace(&format!("{{{k}}}"), &v.to_string())
        })
    });
    let [en, es, eu, ca, gl] = v;
    L10n::new(en, es, eu, ca, gl)
}

fn story_text(parts: &[L10n]) -> L10n {
    let mut out = parts[0].clone();
    for p in &parts[1..] {
        out = super::join(&out, " ", p);
    }
    out
}

/// Which inequality says a sentence of the problem.
fn condition<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let s = STORIES.choose(rng).unwrap();
    let ask = l5!(
        "Which inequality says it?",
        "¿Qué inecuación lo expresa?",
        "Zein inekuaziok adierazten du hori?",
        "Quina inequació ho expressa?",
        "Que inecuación o expresa?",
    );
    let kind = rng.gen_range(0..4);
    let (text, i, wrong, why) = if kind < 2 {
        let (a, b) = two_of(rng, 2, 6);
        let i = loop {
            let i = Ineq::new(a, b, Op::Le, rng.gen_range(6..=20) * 2);
            // (With few hours both orders of the numbers may allow the same whole amounts.)
            let other = i.swapped();
            let mut all = lattice(0, 20).into_iter();
            if all.any(|p| i.holds(p) != other.holds(p)) {
                break i;
            }
        };
        let c = i.c;
        (
            [
                tell(&s.intro, &[]),
                tell(&s.need, &[("a", a), ("b", b), ("c", c)]),
            ],
            i,
            vec![
                i.with(Op::Ge),
                i.swapped(),
                Ineq::new(1, 1, Op::Le, c),
                Ineq::new(a, b, Op::Lt, c),
            ],
            l5!(
                "x of the first need {a}x and y of the second need {b}y, and together they cannot go over {c}: ≤",
                "x de los primeros necesitan {a}x e y de los segundos necesitan {b}y, y juntos no pueden pasar de {c}: ≤",
                "Lehenengoetatik x badira, {a}x behar dira; bigarrenetatik y badira, {b}y; eta guztira ezin da {c} baino gehiago izan: ≤",
                "x dels primers necessiten {a}x i y dels segons necessiten {b}y, i junts no poden passar de {c}: ≤",
                "x dos primeiros precisan {a}x e y dos segundos precisan {b}y, e xuntos non poden pasar de {c}: ≤",
            ),
        )
    } else {
        let n = rng.gen_range(6..=20);
        let least = kind == 3;
        let (op, no) = if least {
            (Op::Ge, Op::Le)
        } else {
            (Op::Le, Op::Ge)
        };
        let i = Ineq::new(1, 1, op, n);
        let text = if least {
            [tell(&RENT[0], &[]), tell(&RENT[1], &[("k", n)])]
        } else {
            [tell(&s.intro, &[]), tell(&s.total, &[("n", n)])]
        };
        let why = if least {
            l5!(
                "The total is x + y, and “at least {n}” is {n} or more: ≥",
                "El total es x + y, y «al menos {n}» es {n} o más: ≥",
                "Guztizkoa x + y da, eta «gutxienez {n}» {n} edo gehiago da: ≥",
                "El total és x + y, i «almenys {n}» és {n} o més: ≥",
                "O total é x + y, e «polo menos {n}» é {n} ou máis: ≥",
            )
        } else {
            l5!(
                "The total is x + y, and “at most {n}” is {n} or fewer: ≤",
                "El total es x + y, y «como máximo {n}» es {n} o menos: ≤",
                "Guztizkoa x + y da, eta «gehienez {n}» {n} edo gutxiago da: ≤",
                "El total és x + y, i «com a màxim {n}» és {n} o menys: ≤",
                "O total é x + y, e «como máximo {n}» é {n} ou menos: ≤",
            )
        };
        let wrong = vec![
            i.with(no),
            i.with(op.other_border()),
            Ineq::new(1, -1, op, n),
        ];
        (text, i, wrong, why)
    };
    let choices = ranked_choices(rng, &i.text(), wrong.iter().map(Ineq::text).collect());
    let ans = i.text();
    let [a, b] = text;
    choice_q(
        story_text(&[a, b, ask]),
        "x ≥ 0, y ≥ 0, ?".into(),
        choices,
        ans.clone(),
        Some(steps(&[why, L10n::same(ans)])),
    )
}

/// Two different numbers.
fn two_of<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> (i64, i64) {
    loop {
        let (a, b) = (rng.gen_range(lo..=hi), rng.gen_range(lo..=hi));
        if a != b {
            return (a, b);
        }
    }
}

fn objective<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let s = STORIES.choose(rng).unwrap();
    let (p, q) = two_of(rng, 2, 12);
    let (p, q) = (5 * p, 5 * q);
    let z = Goal { p, q };
    let ans = z.text();
    let wrong = [(q, p), (p, -q), (1, 1)].map(|(p, q)| Goal { p, q }.text());
    let choices = ranked_choices(rng, &ans, wrong.to_vec());
    choice_q(
        story_text(&[
            tell(&s.intro, &[]),
            tell(&s.profit, &[("p", p), ("q", q)]),
            l5!(
                "Which is the objective function, that is, the total profit z in euros?",
                "¿Cuál es la función objetivo, es decir, el beneficio total z en euros?",
                "Zein da helburu-funtzioa, hau da, guztizko irabazia (z) eurotan?",
                "Quina és la funció objectiu, és a dir, el benefici total z en euros?",
                "Cal é a función obxectivo, é dicir, o beneficio total z en euros?",
            ),
        ]),
        "z = ?".into(),
        choices,
        ans.clone(),
        Some(steps(&[
            l5!(
                "x at {p} € each give {p}x, and y at {q} € each give {q}y. The total profit is the sum",
                "x a {p} € cada uno dan {p}x, e y a {q} € cada uno dan {q}y. El beneficio total es la suma",
                "x bakoitzak {p} € emanda, {p}x; y bakoitzak {q} € emanda, {q}y. Guztizko irabazia batura da",
                "x a {p} € cadascun donen {p}x, i y a {q} € cadascun donen {q}y. El benefici total és la suma",
                "x a {p} € cada un dan {p}x, e y a {q} € cada un dan {q}y. O beneficio total é a suma",
            ),
            L10n::same(ans),
        ])),
    )
}

/// A whole problem: how many of each (`amounts`), or the best profit or cost.
fn story_best<R: Rng + ?Sized>(rng: &mut R, amounts: bool) -> Question {
    let max = rng.gen_bool(0.7);
    let (text, v, at, z) = if max {
        let s = STORIES.choose(rng).unwrap();
        let (v, at, n, (a, b, c)) = loop {
            let (a, b) = two_of(rng, 2, 5);
            let (x, y) = (rng.gen_range(2..=12), rng.gen_range(2..=12));
            let (n, c) = (x + y, a * x + b * y);
            let v = vec![
                X0,
                Y0,
                Ineq::new(1, 1, Op::Le, n),
                Ineq::new(a, b, Op::Le, c),
            ];
            if let Some(at) = corners(&v).filter(|at| at.len() == 4) {
                break (v, at, n, (a, b, c));
            }
        };
        let z = money(rng, &at, true);
        let text = vec![
            tell(&s.intro, &[]),
            tell(&s.need, &[("a", a), ("b", b), ("c", c)]),
            tell(&s.total, &[("n", n)]),
            tell(&s.profit, &[("p", z.p), ("q", z.q)]),
        ];
        (text, v, at, z)
    } else {
        let (m, n) = two_of(rng, 4, 10);
        let k = rng.gen_range(m.max(n) + 1..=m + n - 2);
        let v = vec![
            Ineq::new(1, 0, Op::Le, m),
            Ineq::new(0, 1, Op::Le, n),
            Ineq::new(1, 1, Op::Ge, k),
        ];
        let at = corners(&v).expect("whole vertices");
        let z = money(rng, &at, false);
        let text = vec![
            tell(&RENT[0], &[]),
            tell(&RENT[1], &[("k", k)]),
            tell(&RENT[2], &[("m", m), ("n", n), ("p", z.p), ("q", z.q)]),
        ];
        (text, v, at, z)
    };
    let ask = match (max, amounts) {
        (true, true) => l5!(
            "How many of each give the greatest profit?",
            "¿Cuántos de cada tipo dan el mayor beneficio?",
            "Mota bakoitzeko zenbatek ematen dute irabazirik handiena?",
            "Quants de cada tipus donen el benefici més gran?",
            "Cantos de cada tipo dan o maior beneficio?",
        ),
        (true, false) => l5!(
            "What is the greatest possible profit, in euros?",
            "¿Cuál es el mayor beneficio posible, en euros?",
            "Zein da irabazirik handiena, eurotan?",
            "Quin és el benefici més gran possible, en euros?",
            "Cal é o maior beneficio posible, en euros?",
        ),
        (false, true) => l5!(
            "How many of each have the lowest cost?",
            "¿Cuántas de cada tipo tienen el menor coste?",
            "Mota bakoitzeko zenbatek dute kosturik txikiena?",
            "Quants de cada tipus tenen el cost més baix?",
            "Cantos de cada tipo teñen o menor custo?",
        ),
        (false, false) => l5!(
            "What is the lowest possible cost, in euros?",
            "¿Cuál es el menor coste posible, en euros?",
            "Zein da kosturik txikiena, eurotan?",
            "Quin és el cost més baix possible, en euros?",
            "Cal é o menor custo posible, en euros?",
        ),
    };
    let mut parts = text;
    parts.push(ask);
    let prompt = story_text(&parts);
    let best = z.best(&at, max).expect("one best vertex");
    let expression = format!("{}, {}", system_text(&v), z.text());
    let expl = steps(&[theorem(max), vertices_step(&at), table_step(&z, &at, max)]);
    if !amounts {
        return typed(
            Input::Integer,
            prompt,
            format!("{expression} → z = ?"),
            z.at(best).to_string(),
            Some(expl),
        );
    }
    let mut wrong: Vec<P> = outside_meets(&v, &at, &z, max)
        .into_iter()
        .take(1)
        .collect();
    let mut rest = at.clone();
    rest.retain(|p| *p != best);
    rest.shuffle(rng);
    wrong.extend(rest);
    wrong.push((best.1, best.0));
    // Never two right answers: the others are worse or do not meet some inequality.
    wrong.retain(|p| *p != best);
    let extra = (best.0 + 1, best.1 + 1);
    wrong.push(extra);
    let ans = amounts_text(best);
    let choices = ranked_choices(rng, &ans, wrong.into_iter().map(amounts_text).collect());
    choice_q(prompt, expression, choices, ans, Some(expl))
}

/// Prices in steps of 5 € with only one best vertex, never (0, 0).
fn money<R: Rng + ?Sized>(rng: &mut R, at: &[P], max: bool) -> Goal {
    loop {
        let (p, q) = two_of(rng, 2, 12);
        let z = Goal { p: 5 * p, q: 5 * q };
        let best = z.best(at, max);
        // More often where the two conditions meet: the interesting vertex.
        let axis = best.is_some_and(|p| p.0 == 0 || p.1 == 0);
        if best.is_some() && (!axis || rng.gen_bool(0.3)) {
            return z;
        }
    }
}

pub(super) fn linear_programming<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let choice = wants_choice(i);
    match (tier(i, n), rng.gen_range(0..5)) {
        (0, 0) => z_value(rng, choice),
        (0, 1) => best_vertex(rng, 0),
        (0, 2) => condition(rng),
        (0, 3) => objective(rng),
        (0, _) => best_value(rng, 0, choice, false),
        (1, 0) => best_value(rng, 1, choice, false),
        (1, 1) => best_value(rng, 1, choice, true),
        (1, 2) => best_vertex(rng, 1),
        (1, 3) => best_point(rng, 1),
        (1, _) => condition(rng),
        (_, 0) => best_point(rng, 2),
        (_, 1) => best_vertex(rng, 2),
        (_, 2) => story_best(rng, true),
        _ => story_best(rng, false),
    }
}

/// A function and points where it takes different values, for the match question.
pub(super) fn values<R: Rng + ?Sized>(rng: &mut R, k: usize) -> (Goal, Vec<P>) {
    loop {
        let g = corner_quad(rng);
        let z = goal(rng, &g.at, true, false);
        let mut at = g.at.clone();
        at.shuffle(rng);
        // Without (0, 0) first: its value is given away.
        at.sort_by_key(|p| *p == (0, 0));
        at.truncate(k);
        let mut v: Vec<i64> = at.iter().map(|p| z.at(*p)).collect();
        v.sort_unstable();
        v.dedup();
        if v.len() == k {
            return (z, at);
        }
    }
}

// ------------------------------------------------------------------ drawings of the lessons

/// 2x + 3y ≤ 6.
pub(crate) fn lesson_half_plane() -> Figure {
    draw(&[Ineq::new(2, 3, Op::Le, 6)], -W, W, &[])
}

fn lesson_region(named: bool) -> Figure {
    let v = vec![
        X0,
        Y0,
        Ineq::new(1, 1, Op::Le, 6),
        Ineq::new(2, 1, Op::Le, 8),
    ];
    Region::new(v).expect("a drawable region").figure(named)
}

/// x ≥ 0, y ≥ 0, x + y ≤ 6, 2x + y ≤ 8.
pub(crate) fn lesson_feasible() -> Figure {
    lesson_region(false)
}

pub(crate) fn lesson_best() -> Figure {
    lesson_region(true)
}
