//! World 11 — calculus intro: limits, the power rule, tangent slopes, stationary points and
//! definite integrals of polynomials (docs/API.md, "Worlds 9–11 notation"). Exact answers.

use super::world9::{lf, num_q, nz, pt, ptext, r, sentences, step_for, subst_line};
use super::{int, tier, tr, wants_choice, Input, Question};
use crate::answer::Ratio;
use crate::diagnosis::poly::Poly;
use crate::diagnosis::{eval, rs};
use crate::figure::{Figure, GraphPoint};
use crate::l10n::L10n;
use rand::Rng;

fn ev(cs: &[i64], x: i64) -> i64 {
    cs.iter()
        .enumerate()
        .map(|(k, c)| c * x.pow(k as u32))
        .sum()
}

fn deriv(cs: &[i64]) -> Vec<i64> {
    cs.iter()
        .enumerate()
        .skip(1)
        .map(|(k, c)| c * k as i64)
        .collect()
}

/// Polynomial product of integer coefficient lists.
fn pmul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut v = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            v[i + j] += x * y;
        }
    }
    v
}

// ------------------------------------------------------------------ limits_basic

fn limit_prompt() -> L10n {
    tr(
        "Work out the limit",
        "Calcula el límite",
        "Kalkulatu limitea",
        "Calcula el límit",
        "Calcula o límite",
    )
}

pub(super) fn limits_basic<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let a = nz(rng, 1, 5);
    let at = int(a);
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(1..3),
        _ => rng.gen_range(2..4),
    };
    let fac = lf(1, -a);
    let zero_zero = tr(
        format!("Putting x = {at} straight in gives 0/0, so first factorise and cancel {fac}"),
        format!("Al sustituir x = {at} sale 0/0, así que primero factoriza y simplifica {fac}"),
        format!("x = {at} zuzenean ordezkatuz 0/0 ateratzen da; beraz, lehenik faktorizatu eta sinplifikatu {fac}"),
        format!("En substituir x = {at} surt 0/0, així que primer factoritza i simplifica {fac}"),
        format!("Ao substituír x = {at} sae 0/0, así que primeiro factoriza e simplifica {fac}"),
    );
    let (expression, ans, mistakes, expl): (String, Ratio, Vec<Ratio>, L10n) = match form {
        0 => {
            // Plain substitution.
            let cs = vec![rng.gen_range(-6..=6), nz(rng, 1, 5), nz(rng, 1, 2)];
            let v = ev(&cs, a);
            let e = format!("lim x→{at} ({}) = ?", ptext(&cs));
            let line = subst_line("f", &cs, a).replacen(&format!("f({at}) = "), "", 1);
            let expl = tr(
                format!("No 0/0 here: just put x = {at} in: {line}"),
                format!("Aquí no sale 0/0: basta con sustituir x = {at}: {line}"),
                format!("Hemen ez da 0/0 ateratzen: nahikoa da x = {at} ordeztea: {line}"),
                format!("Aquí no surt 0/0: n’hi ha prou de substituir x = {at}: {line}"),
                format!("Aquí non sae 0/0: abonda con substituír x = {at}: {line}"),
            );
            (e, eval::int(v), vec![eval::int(-v), eval::int(0)], expl)
        }
        1 | 2 => {
            // (x − a)(x + b) / (x − a) → a + b ; form 1 uses b = a (x² − a²).
            let b = if form == 1 {
                a
            } else {
                loop {
                    let b = nz(rng, 1, 6);
                    if b != -a {
                        break b;
                    }
                }
            };
            let num = pmul(&[-a, 1], &[b, 1]);
            let e = format!("lim x→{at} ({})/{fac} = ?", ptext(&num));
            let v = a + b;
            let prod = format!("{fac}{}", lf(1, b));
            let line = format!(
                "{prod} ÷ {fac} = {}, {at} + {} = {}",
                super::world9::lin_in(1, b),
                super::par(b),
                int(v)
            );
            (
                e,
                eval::int(v),
                vec![eval::int(0), eval::int(-v), eval::int(a * b)],
                sentences(&[zero_zero.clone(), L10n::same(line)]),
            )
        }
        _ => {
            if rng.gen_bool(0.5) {
                // (x − a)(x + b) / ((x − a)(x + c)) → (a + b)/(a + c)
                let (b, c) = loop {
                    let (b, c) = (nz(rng, 1, 6), nz(rng, 1, 6));
                    if b != c && a + c != 0 && a + b != 0 {
                        break (b, c);
                    }
                };
                let num = pmul(&[-a, 1], &[b, 1]);
                let den = pmul(&[-a, 1], &[c, 1]);
                let e = format!("lim x→{at} ({})/({}) = ?", ptext(&num), ptext(&den));
                let v = r(a + b, a + c);
                let line = format!(
                    "{}/{} → ({at} + {}) ÷ ({at} + {}) = {}",
                    lf(1, b),
                    lf(1, c),
                    super::par(b),
                    super::par(c),
                    rs(v)
                );
                (
                    e,
                    v,
                    vec![eval::int(0), r(a + c, a + b), eval::int(1)],
                    sentences(&[zero_zero.clone(), L10n::same(line)]),
                )
            } else {
                // (x³ − a³)/(x − a) → 3a²
                let e = format!(
                    "lim x→{at} ({})/({}) = ?",
                    ptext(&[-a * a * a, 0, 0, 1]),
                    ptext(&[-a, 1])
                );
                let q = ptext(&[a * a, a, 1]);
                let line = format!(
                    "{} = {}({q}), {}^2 + {} × {} + {} = {}",
                    ptext(&[-a * a * a, 0, 0, 1]),
                    lf(1, -a),
                    super::par(a),
                    int(a),
                    super::par(a),
                    a * a,
                    3 * a * a
                );
                (
                    e,
                    eval::int(3 * a * a),
                    vec![eval::int(0), eval::int(a * a), eval::int(-3 * a * a)],
                    sentences(&[zero_zero.clone(), L10n::same(line)]),
                )
            }
        }
    };
    num_q(
        rng,
        wants_choice(i),
        Input::Fraction,
        limit_prompt(),
        expression,
        ans,
        &mistakes,
        expl,
    )
}

// ------------------------------------------------------------------ derivative_power_rule

fn deriv_prompt() -> L10n {
    tr(
        "Differentiate with the power rule and find the missing number",
        "Deriva con la regla de la potencia y halla el número que falta",
        "Deribatu berreturaren erregelarekin eta aurkitu falta den zenbakia",
        "Deriva amb la regla de la potència i troba el nombre que falta",
        "Deriva coa regra da potencia e acha o número que falta",
    )
}

fn power_rule() -> L10n {
    tr(
        "Power rule: the derivative of a·x^n is n·a·x^(n − 1), and a constant becomes 0",
        "Regla de la potencia: la derivada de a·x^n es n·a·x^(n − 1), y una constante da 0",
        "Berreturaren erregela: a·x^n gaiaren deribatua n·a·x^(n − 1) da, eta konstante bat 0 bihurtzen da",
        "Regla de la potència: la derivada de a·x^n és n·a·x^(n − 1), i una constant dona 0",
        "Regra da potencia: a derivada de a·x^n é n·a·x^(n − 1), e unha constante dá 0",
    )
}

pub(super) fn derivative_power_rule<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    if t == 0 {
        let k: usize = rng.gen_range(2..=5);
        let c = rng.gen_range(1..=9);
        let mut cs = vec![0; k + 1];
        cs[k] = c;
        let d = c * k as i64;
        let dt = ptext(&{
            let mut v = vec![0; k];
            v[k - 1] = d;
            v
        });
        let ask_exp = rng.gen_bool(0.4);
        let (e, ans, ms) = if ask_exp {
            (
                format!("f(x) = {} → f′(x) = {d}x^?", ptext(&cs)),
                k as i64 - 1,
                vec![k as i64, k as i64 + 1],
            )
        } else {
            let pow = if k == 2 {
                String::new()
            } else {
                format!("^{}", k - 1)
            };
            (
                format!("f(x) = {} → f′(x) = ?x{pow}", ptext(&cs)),
                d,
                vec![c, c * (k as i64 - 1), c + k as i64],
            )
        };
        let line = format!("f′(x) = {k} × {c}x^{} = {dt}", k - 1);
        let m: Vec<Ratio> = ms.into_iter().map(eval::int).collect();
        return num_q(
            rng,
            choice,
            Input::Integer,
            deriv_prompt(),
            e,
            eval::int(ans),
            &m,
            sentences(&[power_rule(), L10n::same(line)]),
        );
    }
    let deg = if t == 1 {
        rng.gen_range(2..=3)
    } else {
        rng.gen_range(3..=4)
    };
    let mut cs: Vec<i64> = (0..=deg).map(|_| rng.gen_range(-6..=6)).collect();
    cs[deg] = nz(rng, 1, 4);
    if cs[0] == 0 {
        cs[0] = nz(rng, 1, 9);
    }
    let a = rng.gen_range(-3..=3);
    let d = deriv(&cs);
    let v = ev(&d, a);
    let expression = format!("f(x) = {} → f′({}) = ?", ptext(&cs), int(a));
    let line = format!("f′(x) = {}, {}", ptext(&d), subst_line("f′", &d, a));
    // n·x^n not reduced; x^(n−1) without the factor n; constant kept; f(a).
    let not_reduced: i64 = cs
        .iter()
        .enumerate()
        .map(|(k, c)| c * k as i64 * a.pow(k as u32))
        .sum();
    let no_factor: i64 = cs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, c)| c * a.pow(k as u32 - 1))
        .sum();
    let ms = [not_reduced, no_factor, v + cs[0], ev(&cs, a), -v];
    let m: Vec<Ratio> = ms.into_iter().map(eval::int).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        deriv_prompt(),
        expression,
        eval::int(v),
        &m,
        sentences(&[power_rule(), L10n::same(line)]),
    )
}

// ------------------------------------------------------------------ tangent_slope

fn tangent_prompt(ask_b: bool, a: i64) -> L10n {
    let a = int(a);
    if ask_b {
        tr(
            format!("The tangent to the curve at x = {a} is the line y = mx + b. What is b?"),
            format!("La tangente a la curva en x = {a} es la recta y = mx + b. ¿Cuánto vale b?"),
            format!("Kurbaren x = {a} puntuko zuzen ukitzailea y = mx + b da. Zenbat da b?"),
            format!("La tangent a la corba a x = {a} és la recta y = mx + b. Quant val b?"),
            format!("A tanxente á curva en x = {a} é a recta y = mx + b. Canto vale b?"),
        )
    } else {
        tr(
            format!("What is the slope m of the tangent to the curve at x = {a}?"),
            format!("¿Cuál es la pendiente m de la tangente a la curva en x = {a}?"),
            format!("Zein da kurbaren x = {a} puntuko zuzen ukitzailearen malda, m?"),
            format!("Quin és el pendent m de la tangent a la corba a x = {a}?"),
            format!("Cal é a pendente m da tanxente á curva en x = {a}?"),
        )
    }
}

/// The graph of `cs` around x = a with the point and the tangent.
fn tangent_graph(cs: &[i64], a: i64) -> Figure {
    let (x0, x1) = ((a - 3).min(-1), (a + 3).max(1));
    let fa = ev(cs, a);
    let mut ys: Vec<i64> = (x0..=x1).map(|x| ev(cs, x)).collect();
    ys.extend([0, fa]);
    let lo = (*ys.iter().min().unwrap()).max(fa - 12).min(0) - 1;
    let hi = (*ys.iter().max().unwrap()).min(fa + 12).max(0) + 1;
    Figure::Graph {
        x_range: [x0, x1],
        y_range: [lo, hi],
        x_step: step_for(x1 - x0),
        y_step: step_for(hi - lo),
        poly: Some(cs.iter().map(|c| *c as f64).collect()),
        points: vec![GraphPoint {
            x: a as f64,
            y: fa as f64,
            label: Some(pt(a, fa)),
        }],
        tangent_at: Some(a as f64),
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

pub(super) fn tangent_slope<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let cs: Vec<i64> = if t < 2 {
        vec![rng.gen_range(-5..=5), rng.gen_range(-4..=4), nz(rng, 1, 2)]
    } else {
        vec![
            rng.gen_range(-3..=3),
            rng.gen_range(-3..=3),
            rng.gen_range(-2..=2),
            nz(rng, 1, 1),
        ]
    };
    let a = rng.gen_range(-2..=3);
    let ask_b = t >= 1 && rng.gen_bool(0.5);
    let d = deriv(&cs);
    let m = ev(&d, a);
    if m == 0 || a == 0 && ask_b {
        return tangent_slope(rng, i, n);
    }
    let fa = ev(&cs, a);
    let b = fa - m * a;
    let expression = format!(
        "f(x) = {}, x = {} → {}",
        ptext(&cs),
        int(a),
        if ask_b { "b = ?" } else { "m = ?" }
    );
    let slope = tr(
        format!(
            "The slope of the tangent is f′({}): f′(x) = {}, {}",
            int(a),
            ptext(&d),
            subst_line("f′", &d, a)
        ),
        format!(
            "La pendiente de la tangente es f′({}): f′(x) = {}, {}",
            int(a),
            ptext(&d),
            subst_line("f′", &d, a)
        ),
        format!(
            "Zuzen ukitzailearen malda f′({}) da: f′(x) = {}, {}",
            int(a),
            ptext(&d),
            subst_line("f′", &d, a)
        ),
        format!(
            "El pendent de la tangent és f′({}): f′(x) = {}, {}",
            int(a),
            ptext(&d),
            subst_line("f′", &d, a)
        ),
        format!(
            "A pendente da tanxente é f′({}): f′(x) = {}, {}",
            int(a),
            ptext(&d),
            subst_line("f′", &d, a)
        ),
    );
    let (ans, ms, expl) = if ask_b {
        let line = format!(
            "{}, b = {} \u{2212} {} × {} = {}",
            subst_line("f", &cs, a),
            int(fa),
            super::par(m),
            super::par(a),
            int(b)
        );
        let pt_t = tr(
            format!("The tangent goes through the point of the curve: {line}"),
            format!("La tangente pasa por el punto de la curva: {line}"),
            format!("Zuzen ukitzailea kurbaren puntutik igarotzen da: {line}"),
            format!("La tangent passa pel punt de la corba: {line}"),
            format!("A tanxente pasa polo punto da curva: {line}"),
        );
        (b, vec![fa + m * a, m, fa, -b], sentences(&[slope, pt_t]))
    } else {
        let not_reduced: i64 = cs
            .iter()
            .enumerate()
            .map(|(k, c)| c * k as i64 * a.pow(k as u32))
            .sum();
        (m, vec![fa, not_reduced, -m], sentences(&[slope]))
    };
    let m: Vec<Ratio> = ms.into_iter().map(eval::int).collect();
    let mut q = num_q(
        rng,
        wants_choice(i),
        Input::Integer,
        tangent_prompt(ask_b, a),
        expression,
        eval::int(ans),
        &m,
        expl,
    );
    q.figure = Some(tangent_graph(&cs, a));
    q
}

// ------------------------------------------------------------------ stationary_points

fn stationary_prompt(max: bool) -> L10n {
    if max {
        tr(
            "Find the x-coordinate of the maximum point of f",
            "Halla la coordenada x del punto máximo de f",
            "Aurkitu f-ren puntu maximoaren x koordenatua",
            "Troba la coordenada x del punt màxim de f",
            "Acha a coordenada x do punto máximo de f",
        )
    } else {
        tr(
            "Find the x-coordinate of the minimum point of f",
            "Halla la coordenada x del punto mínimo de f",
            "Aurkitu f-ren puntu minimoaren x koordenatua",
            "Troba la coordenada x del punt mínim de f",
            "Acha a coordenada x do punto mínimo de f",
        )
    }
}

pub(super) fn stationary_points<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let (cs, max, ans, ms, expl): (Vec<i64>, bool, i64, Vec<i64>, L10n) = if t < 2 {
        // a(x − h)² + k
        let a = if t == 0 {
            rng.gen_range(1..=3)
        } else {
            nz(rng, 1, 3)
        };
        let h = nz(rng, 1, 6);
        let k = rng.gen_range(-9..=9);
        let cs = vec![a * h * h + k, -2 * a * h, a];
        let d = deriv(&cs);
        let line = format!(
            "f′(x) = {} = 0, {} = {}, x = {}",
            ptext(&d),
            ptext(&[0, d[1]]),
            int(-d[0]),
            int(h)
        );
        let kind = if a > 0 {
            tr(
                "a minimum",
                "un mínimo",
                "minimo bat",
                "un mínim",
                "un mínimo",
            )
        } else {
            tr(
                "a maximum",
                "un máximo",
                "maximo bat",
                "un màxim",
                "un máximo",
            )
        };
        let expl = tr(
            format!("At a stationary point the slope is 0: {line}. The x^2 term is {} so it is {}", if a > 0 { "positive" } else { "negative" }, kind.en),
            format!("En un punto estacionario la pendiente es 0: {line}. El término en x^2 es {}, así que es {}", if a > 0 { "positivo" } else { "negativo" }, kind.es),
            format!("Puntu geldikor batean malda 0 da: {line}. x^2 gaia {} da; beraz, {} da", if a > 0 { "positiboa" } else { "negatiboa" }, kind.eu),
            format!("En un punt estacionari el pendent és 0: {line}. El terme en x^2 és {}, així que és {}", if a > 0 { "positiu" } else { "negatiu" }, kind.ca),
            format!("Nun punto estacionario a pendente é 0: {line}. O termo en x^2 é {}, así que é {}", if a > 0 { "positivo" } else { "negativo" }, kind.gl),
        );
        (cs, a < 0, h, vec![-h, 2 * h, k], expl)
    } else {
        // s·(2x³ − 3(p+q)x² + 6pq·x): f′ = 6s(x − p)(x − q)
        let (p, q) = loop {
            let p = rng.gen_range(-4..=4);
            let q = rng.gen_range(-4..=4);
            if p < q && p != 0 && q != 0 {
                break (p, q);
            }
        };
        let s = if rng.gen_bool(0.5) { 1 } else { -1 };
        let cs = vec![0, 6 * p * q * s, -3 * (p + q) * s, 2 * s];
        let max = rng.gen_bool(0.5);
        // s > 0: maximum at the smaller root.
        let (xmax, xmin) = if s > 0 { (p, q) } else { (q, p) };
        let ans = if max { xmax } else { xmin };
        let other = if max { xmin } else { xmax };
        let d = deriv(&cs);
        let dd = deriv(&d);
        let line = format!(
            "f′(x) = {} = {}{}{}, x = {} or x = {}",
            ptext(&d),
            int(6 * s),
            lf(1, -p),
            lf(1, -q),
            int(p),
            int(q)
        );
        let check = format!(
            "f″(x) = {}: f″({}) = {}",
            ptext(&dd),
            int(ans),
            int(ev(&dd, ans))
        );
        let line = line.replace(" or ", " / ");
        let expl = tr(
            format!("Set f′(x) = 0: {line}. A negative f″ means a maximum, a positive f″ a minimum: {check}"),
            format!("Iguala f′(x) = 0: {line}. Si f″ es negativa hay un máximo; si es positiva, un mínimo: {check}"),
            format!("Berdindu f′(x) = 0: {line}. f″ negatiboa bada maximoa dago; positiboa bada, minimoa: {check}"),
            format!("Iguala f′(x) = 0: {line}. Si f″ és negativa hi ha un màxim; si és positiva, un mínim: {check}"),
            format!("Iguala f′(x) = 0: {line}. Se f″ é negativa hai un máximo; se é positiva, un mínimo: {check}"),
        );
        (cs, max, ans, vec![other, -ans], expl)
    };
    let expression = format!("f(x) = {} → x = ?", ptext(&cs));
    let m: Vec<Ratio> = ms.into_iter().map(eval::int).collect();
    num_q(
        rng,
        choice,
        Input::Integer,
        stationary_prompt(max),
        expression,
        eval::int(ans),
        &m,
        sentences(&[expl]),
    )
}

// ------------------------------------------------------------------ integral_basic

fn integral_prompt() -> L10n {
    tr(
        "Work out the definite integral",
        "Calcula la integral definida",
        "Kalkulatu integral mugatua",
        "Resol la integral definida",
        "Calcula a integral definida",
    )
}

pub(super) fn integral_basic<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (cs, a, b): (Vec<i64>, i64, i64) = match t {
        0 => {
            // Integer results: 2k·x + c from 0 to b.
            let k = rng.gen_range(1..=4);
            (vec![rng.gen_range(0..=5), 2 * k], 0, rng.gen_range(1..=4))
        }
        1 => {
            let a = rng.gen_range(0..=2);
            (
                vec![
                    rng.gen_range(-4..=4),
                    rng.gen_range(-4..=4),
                    rng.gen_range(1..=3),
                ],
                a,
                a + rng.gen_range(1..=3),
            )
        }
        _ => {
            let a = rng.gen_range(-2..=1);
            (
                vec![
                    rng.gen_range(-4..=4),
                    rng.gen_range(-4..=4),
                    rng.gen_range(-3..=3),
                    nz(rng, 1, 4),
                ],
                a,
                a + rng.gen_range(1..=3),
            )
        }
    };
    let f = Poly::from_ints(&cs);
    let g = f.antideriv().unwrap();
    let (gb, ga) = (g.at_int(b).unwrap(), g.at_int(a).unwrap());
    let ans = eval::sub(gb, ga).unwrap();
    // Mistakes.
    let not_div = Poly::from_ints(&{
        let mut v = vec![0];
        v.extend(cs.iter());
        v
    });
    let nd = eval::sub(not_div.at_int(b).unwrap(), not_div.at_int(a).unwrap()).unwrap();
    let d = f.deriv();
    let diff = eval::sub(d.at_int(b).unwrap(), d.at_int(a).unwrap()).unwrap();
    let mistakes = [gb, eval::neg(ans), nd, diff];
    let gtext = antideriv_text(&cs);
    let expression = format!("∫_{}^{} ({}) dx = ?", int(a), int(b), ptext(&cs));
    let line = format!(
        "F(x) = {gtext}, F({}) {} F({}) = {} {} {} = {}",
        int(b),
        '\u{2212}',
        int(a),
        rs(gb),
        '\u{2212}',
        par_r(ga),
        rs(ans)
    );
    let expl = tr(
        format!("Integrate each term (x^n → x^(n + 1) ÷ (n + 1)), then subtract: upper limit minus lower limit. {line}"),
        format!("Integra cada término (x^n → x^(n + 1) ÷ (n + 1)) y resta: límite superior menos límite inferior. {line}"),
        format!("Integratu gai bakoitza (x^n → x^(n + 1) ÷ (n + 1)), eta kendu: goiko muga ken beheko muga. {line}"),
        format!("Integra cada terme (x^n → x^(n + 1) ÷ (n + 1)) i resta: límit superior menys límit inferior. {line}"),
        format!("Integra cada termo (x^n → x^(n + 1) ÷ (n + 1)) e resta: límite superior menos límite inferior. {line}"),
    );
    num_q(
        rng,
        wants_choice(i),
        Input::Fraction,
        integral_prompt(),
        expression,
        ans,
        &mistakes,
        sentences(&[expl]),
    )
}

fn par_r(v: Ratio) -> String {
    super::world9::par_r(v)
}

/// `x^3 + x`, `x^3/3 − 2x` (fractions written as `x^3/3`, `2x^3/3`).
fn antideriv_text(cs: &[i64]) -> String {
    let mut s = String::new();
    for k in (0..cs.len()).rev() {
        let c = cs[k];
        if c == 0 {
            continue;
        }
        let p = k as i64 + 1;
        let v = r(c, p);
        let xp = if p == 1 {
            "x".to_string()
        } else {
            format!("x^{p}")
        };
        let (num, den) = (v.num.abs(), v.den);
        let body = match (num, den) {
            (1, 1) => xp,
            (n, 1) => format!("{n}{xp}"),
            (1, d) => format!("{xp}/{d}"),
            (n, d) => format!("{n}{xp}/{d}"),
        };
        if s.is_empty() {
            if v.num < 0 {
                s.push('\u{2212}');
            }
        } else {
            s.push_str(if v.num < 0 { " \u{2212} " } else { " + " });
        }
        s.push_str(&body);
    }
    s
}
