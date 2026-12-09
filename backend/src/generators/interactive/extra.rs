//! Interactive variants of the cycle 26 skills: match coins with totals or order prices
//! (money_change), match time calculations with the time or order durations (time_clock),
//! match equal measurements or order mixed units (measurement_units), match sequences with
//! their n-th term or place the next term on a line (sequences), and match points with their
//! images (transformations).

use super::{distinct, match_q, number_line_q, order_q, size, Line, Style};
use crate::generators::extra::{dur, eur, in_unit, pt, qty, rule, unit, Tf, WINDOW};
use crate::generators::{int, tier, tr, Question, MINUS};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

/// A coin or note as a match item: `2 €`, `0.50 €`.
fn coin_text(c: i64) -> String {
    if c % 100 == 0 {
        format!("{} €", c / 100)
    } else {
        eur(c)
    }
}

/// The prompt of the price order variant.
pub(crate) fn prices_order_prompt() -> L10n {
    tr(
        "Order the prices from cheapest to most expensive",
        "Ordena los precios del más barato al más caro",
        "Ordenatu prezioak merkeenetik garestienera",
        "Ordena els preus del més barat al més car",
        "Ordena os prezos do máis barato ao máis caro",
    )
}

/// The prompt of the duration order variant.
pub(crate) fn durations_order_prompt() -> L10n {
    tr(
        "Order from shortest to longest",
        "Ordena de más corto a más largo",
        "Ordenatu laburrenetik luzeenera",
        "Ordena del més curt al més llarg",
        "Ordena do máis curto ao máis longo",
    )
}

/// money_change: match groups of coins with their totals, or order prices.
pub(in crate::generators) fn money_change<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    if rng.gen_bool(0.5) {
        let pool: &[i64] = if t == 0 {
            &[10, 20, 50, 100, 200]
        } else {
            &[5, 10, 20, 50, 100, 200, 500]
        };
        let groups = distinct(
            rng,
            size(t, 3, 4),
            |r| {
                let k = r.gen_range(2..=3);
                let mut g: Vec<i64> = (0..k).map(|_| *pool.choose(r).unwrap()).collect();
                g.sort_unstable_by(|a, b| b.cmp(a));
                g
            },
            |g| g.iter().sum::<i64>(),
        );
        let pairs = groups
            .iter()
            .map(|g| {
                let left = g
                    .iter()
                    .map(|c| coin_text(*c))
                    .collect::<Vec<_>>()
                    .join(" + ");
                let total = eur(g.iter().sum());
                let line = format!("{left} = {total}");
                (left, total, line)
            })
            .collect();
        match_q(
            rng,
            tr(
                "Match each group of coins with its total",
                "Relaciona cada grupo de monedas con su total",
                "Lotu txanpon-talde bakoitza bere guztizkoarekin",
                "Relaciona cada grup de monedes amb el seu total",
                "Relaciona cada grupo de moedas co seu total",
            ),
            String::new(),
            tr(
                "Add the coins:",
                "Suma las monedas:",
                "Batu txanponak:",
                "Suma les monedes:",
                "Suma as moedas:",
            ),
            pairs,
        )
    } else {
        // Prices with the same digits in different places, plus near ones.
        let base = rng.gen_range(1..=9) * 100;
        let vals = distinct(
            rng,
            size(t, 4, 5),
            |r| {
                *[
                    base + 5,
                    base + 50,
                    base - 5,
                    base + 10,
                    base + 55,
                    base - 50,
                    base + 15,
                    base + 1,
                ]
                .choose(r)
                .unwrap()
            },
            |v| *v,
        );
        let items = vals
            .iter()
            .filter(|v| **v > 0)
            .map(|v| (eur(*v), *v as f64, None))
            .collect();
        let mut q = order_q(
            rng,
            false,
            Some(tr(
                "Compare the euros first, then the cents:",
                "Compara primero los euros y después los céntimos:",
                "Alderatu lehenik euroak eta gero zentimoak:",
                "Compara primer els euros i després els cèntims:",
                "Compara primeiro os euros e despois os céntimos:",
            )),
            items,
        );
        q.prompt = prices_order_prompt();
        q
    }
}

/// time_clock: match `3:40 + 25 min` with `4:05`, or order durations.
pub(in crate::generators) fn time_clock<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    if rng.gen_bool(0.5) {
        let calcs = distinct(
            rng,
            size(t, 3, 4),
            |r| {
                let start: i64 = r.gen_range(0..144) * 5;
                let d = r.gen_range(2..=11) * 5;
                let later = t == 0 || r.gen_bool(0.6);
                let end = if later { start + d } else { start - d };
                (start, d, later, end.rem_euclid(720))
            },
            |c| c.3,
        );
        let pairs = calcs
            .iter()
            .map(|(s, d, later, e)| {
                let sign = if *later { "+" } else { MINUS };
                let left = format!("{} {sign} {}", crate::answer::time_str(*s), dur(*d));
                let right = crate::answer::time_str(*e);
                let line = format!("{left} = {right}");
                (left, right, line)
            })
            .collect();
        match_q(
            rng,
            tr(
                "Match each calculation with the time it gives",
                "Relaciona cada cálculo con la hora que da",
                "Lotu kalkulu bakoitza ematen duen orduarekin",
                "Relaciona cada càlcul amb l’hora que dona",
                "Relaciona cada cálculo coa hora que dá",
            ),
            String::new(),
            tr(
                "Go through the whole hour:",
                "Pasa por la hora en punto:",
                "Pasatu ordu puntutik:",
                "Passa per l’hora en punt:",
                "Pasa pola hora en punto:",
            ),
            pairs,
        )
    } else {
        let vals = distinct(rng, size(t, 4, 5), |r| r.gen_range(6..=30) * 5, |v| *v);
        // Some in minutes only (`70 min`), the others in hours and minutes.
        let items = vals
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let text = if k % 2 == 0 || *v < 60 {
                    format!("{v} min")
                } else {
                    dur(*v)
                };
                let note = (text != format!("{v} min")).then(|| format!("{text} = {v} min"));
                (text, *v as f64, note)
            })
            .collect();
        let mut q = order_q(
            rng,
            false,
            Some(tr(
                "In minutes (1 h = 60 min):",
                "En minutos (1 h = 60 min):",
                "Minututan (1 h = 60 min):",
                "En minuts (1 h = 60 min):",
                "En minutos (1 h = 60 min):",
            )),
            items,
        );
        q.prompt = durations_order_prompt();
        q
    }
}

/// measurement_units: match equal measurements, or order amounts in mixed units.
pub(in crate::generators) fn measurement_units<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let (bs, ss) = *[
        ("km", "m"),
        ("m", "cm"),
        ("cm", "mm"),
        ("kg", "g"),
        ("l", "ml"),
        ("h", "min"),
    ]
    .choose(rng)
    .unwrap();
    let (big, small) = (unit(bs), unit(ss));
    if rng.gen_bool(0.5) {
        let vals = distinct(
            rng,
            size(t, 3, 4),
            |r| {
                if big.sym == "h" {
                    *[30, 45, 60, 90, 120, 150, 180, 75, 15].choose(r).unwrap()
                } else if t == 0 {
                    r.gen_range(1..=9) * big.base
                } else {
                    r.gen_range(1..=49) * big.base / 10
                }
            },
            |v| *v,
        );
        let fl = format!("1 {} = {} {}", big.sym, big.base / small.base, small.sym);
        let pairs = vals
            .iter()
            .map(|v| {
                let (l, r) = (qty(*v, big), qty(*v, small));
                let line = format!("{l} = {r}");
                (l, r, line)
            })
            .collect();
        match_q(
            rng,
            tr(
                "Match the equal measurements",
                "Relaciona las medidas iguales",
                "Lotu neurri berdinak",
                "Relaciona les mesures iguals",
                "Relaciona as medidas iguais",
            ),
            String::new(),
            L10n::same(format!("{fl}:")),
            pairs,
        )
    } else {
        // Amounts of one quantity in mixed units, close together.
        let units: &[&str] = match big.sym {
            "kg" => &["g", "kg"],
            "l" => &["ml", "l"],
            "h" => &["min", "h"],
            _ => &["mm", "cm", "m"],
        };
        let centre = if big.sym == "h" {
            90
        } else {
            rng.gen_range(6..=25) * 100
        };
        let vals = distinct(
            rng,
            size(t, 4, 5),
            |r| {
                let u = unit(units.choose(r).unwrap());
                let step = if u.sym == "h" {
                    15
                } else {
                    (u.base / 100)
                        .max(1)
                        .max(if u.sym == "cm" { 10 } else { 1 })
                };
                let v = r.gen_range(centre / 2..=centre * 3 / 2) / step * step;
                (v.max(step), u)
            },
            |(v, _)| *v / if big.sym == "h" { 5 } else { 20 },
        );
        let b = unit(units[0]);
        let items = vals
            .iter()
            .map(|(v, u)| {
                let text = qty(*v, *u);
                let note =
                    (u.sym != b.sym).then(|| format!("{text} = {} {}", in_unit(*v, b), b.sym));
                (text, *v as f64, note)
            })
            .collect();
        order_q(rng, false, None, items)
    }
}

/// sequences: match sequences with their n-th term, or place the next term on a line.
pub(in crate::generators) fn sequences<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    if rng.gen_bool(0.5) {
        let rules = distinct(
            rng,
            size(t, 3, 4),
            |r| {
                let d = if t == 2 {
                    *[-3, -2, 2, 3, 4, 5].choose(r).unwrap()
                } else {
                    r.gen_range(2..=6)
                };
                let c = if d < 0 {
                    r.gen_range(10..=20)
                } else {
                    r.gen_range(-3..=6)
                };
                (d, c)
            },
            |rc| *rc,
        );
        let pairs = rules
            .iter()
            .map(|(d, c)| {
                let seq = (1..=3)
                    .map(|k| int(d * k + c))
                    .collect::<Vec<_>>()
                    .join(", ");
                let rl = rule(*d, *c);
                let line = format!("{seq}: a(n) = {rl}");
                (seq, rl, line)
            })
            .collect();
        match_q(
            rng,
            tr(
                "Match each sequence with the formula of its n-th term",
                "Relaciona cada sucesión con la fórmula de su término n-ésimo",
                "Lotu segida bakoitza bere n-garren gaiaren formularekin",
                "Relaciona cada successió amb la fórmula del seu terme n-èsim",
                "Relaciona cada sucesión coa fórmula do seu termo n-ésimo",
            ),
            String::new(),
            tr(
                "The difference is the number before n:",
                "La diferencia es el número que va delante de n:",
                "Diferentzia n-ren aurreko zenbakia da:",
                "La diferència és el nombre que va davant de n:",
                "A diferenza é o número que vai diante de n:",
            ),
            pairs,
        )
    } else {
        let d = if t == 0 {
            rng.gen_range(2..=4)
        } else {
            *[-4, -3, -2, 2, 3, 4, 5].choose(rng).unwrap()
        };
        let start = rng.gen_range(-3..=8);
        let v: Vec<i64> = (0..4).map(|k| start + d * k).collect();
        let ans = start + d * 4;
        let lo = ans - rng.gen_range(3..=17);
        let line = Line {
            m: lo,
            s: 1,
            d: 1,
            ticks: 21,
            style: Style::Int,
        };
        let labels: Vec<i64> = (0..21).filter(|k| (lo + k).rem_euclid(5) == 0).collect();
        let shown = v.iter().map(|x| int(*x)).collect::<Vec<_>>().join(", ");
        let step = if d > 0 {
            format!("+ {d}")
        } else {
            format!("{MINUS} {}", -d)
        };
        let calc = format!("{} {step} = {}", int(v[3]), int(ans));
        number_line_q(
            tr(
                "Place the next term on the number line",
                "Coloca el siguiente término en la recta numérica",
                "Kokatu hurrengo gaia zuzen numerikoan",
                "Col·loca el terme següent a la recta numèrica",
                "Coloca o seguinte termo na recta numérica",
            ),
            format!("{shown}, ?"),
            line,
            ans - lo,
            &labels,
            {
                let d = int(d);
                L10n::new(
                    format!("The difference is {d}: {calc}."),
                    format!("La diferencia es {d}: {calc}."),
                    format!("Diferentzia {d} da: {calc}."),
                    format!("La diferència és {d}: {calc}."),
                    format!("A diferenza é {d}: {calc}."),
                )
            },
        )
    }
}

/// transformations: match three points with their images under one transformation.
pub(in crate::generators) fn transformations<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let tf = match t {
        0 => *[
            Tf::ReflectX,
            Tf::ReflectY,
            Tf::Translate(rng.gen_range(1..=3), -rng.gen_range(1..=3)),
        ]
        .choose(rng)
        .unwrap(),
        1 => *[
            Tf::Rot180,
            Tf::LineX(*[-2, -1, 1, 2].choose(rng).unwrap()),
            Tf::LineY(*[-2, -1, 1, 2].choose(rng).unwrap()),
        ]
        .choose(rng)
        .unwrap(),
        _ => *[Tf::Rot90Cw, Tf::Rot90Acw].choose(rng).unwrap(),
    };
    let names = ["A", "B", "C", "D"];
    let pts = distinct(
        rng,
        size(t, 3, 4).min(3),
        |r| loop {
            let p = (r.gen_range(-5..=5), r.gen_range(-5..=5));
            let q = tf.apply(p);
            if p.0 != 0 && p.1 != 0 && q != p && q.0.abs() < WINDOW && q.1.abs() < WINDOW {
                break p;
            }
        },
        |p| *p,
    );
    let pairs = pts
        .iter()
        .zip(names)
        .map(|(p, nm)| {
            let img = tf.apply(*p);
            let left = format!("{nm}{}", pt(*p));
            let line = format!("{left} → {nm}′{}", pt(img));
            (left, pt(img), line)
        })
        .collect();
    let what = tr(
        "each point",
        "cada punto",
        "puntu bakoitza",
        "cada punt",
        "cada punto",
    );
    let s = tf.sentence(&what);
    let prompt = L10n::new(
        format!("{} Match each point with its image.", s.en),
        format!("{} Relaciona cada punto con su imagen.", s.es),
        format!("{} Lotu puntu bakoitza bere irudiarekin.", s.eu),
        format!("{} Relaciona cada punt amb la seva imatge.", s.ca),
        format!("{} Relaciona cada punto coa súa imaxe.", s.gl),
    );
    match_q(
        rng,
        prompt,
        String::new(),
        tr(
            "The images:",
            "Las imágenes:",
            "Irudiak:",
            "Les imatges:",
            "As imaxes:",
        ),
        pairs,
    )
}
