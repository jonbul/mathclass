//! Cycle 26 skills (money, clock, units, sequences, transformations): a stored question
//! recovered from its expression, English prompt and figure (docs/API.md "Cycle 26 skills
//! notation"), solved independently of the generators, plus the mistake heuristics.

use super::problem::{int_tok, Ans};
use super::{decimal_place, l5, n, Cand, Given};
use crate::answer::{parse_number, Ratio};
use crate::figure::Figure;

/// Skill keys handled here.
pub const KEYS: &[&str] = &[
    "money_change",
    "time_clock",
    "measurement_units",
    "sequences",
    "transformations",
];

/// A transformation of the plane (own copy: the diagnosis re-solves independently).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Translate(i64, i64),
    ReflectX,
    ReflectY,
    LineX(i64),
    LineY(i64),
    Cw,
    Acw,
    Half,
}

impl Move {
    fn image(self, (x, y): (i64, i64)) -> (i64, i64) {
        match self {
            Move::Translate(a, b) => (x + a, y + b),
            Move::ReflectX => (x, -y),
            Move::ReflectY => (-x, y),
            Move::LineX(k) => (k + (k - x), y),
            Move::LineY(k) => (x, k + (k - y)),
            Move::Cw => (y, -x),
            Move::Acw => (-y, x),
            Move::Half => (-x, -y),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Extra {
    /// Coins and notes in cents (the `coins` figure).
    Coins(Vec<i64>),
    /// Prices in cents to add.
    MoneySum(Vec<i64>),
    /// Paid − price, in cents.
    Change { paid: i64, price: i64 },
    /// How many coins of `coin` cents make `total` cents.
    CoinCount { total: i64, coin: i64 },
    /// The clock shows this many minutes past 12.
    ReadClock(i64),
    /// `start` ± `d` minutes.
    Shift { start: i64, d: i64, later: bool },
    /// Minutes from `a` to `b` (minutes past 12, `a < b`).
    Duration { a: i64, b: i64 },
    /// A value in base units (mm, g, ml, min) converted from unit `from` to unit `to` (sizes in
    /// base units).
    Convert { v: Ratio, from: i64, to: i64 },
    /// `h h m min = ? min`.
    HoursMinutes { h: i64, m: i64 },
    /// `a ± b` (base units) written in unit `to`; `a_shown`/`b_shown` the numbers as written.
    Mixed {
        a: Ratio,
        b: Ratio,
        add: bool,
        to: i64,
        a_shown: Ratio,
        b_shown: Ratio,
    },
    /// The longest/heaviest (`most`) or shortest/lightest of `items` (text, base value).
    Extreme {
        items: Vec<(String, Ratio)>,
        most: bool,
    },
    /// The next term of a sequence.
    Next(Vec<i64>),
    /// The missing term (`None`) of an arithmetic sequence.
    Missing(Vec<Option<i64>>),
    /// `a(n) = dn + c`, its `n`-th term.
    Nth { d: i64, c: i64, n: i64 },
    /// `a(n) = dn + c = val`, find n.
    Which { d: i64, c: i64, val: i64 },
    /// The rule of the arithmetic sequence `terms`.
    Rule(Vec<i64>),
    /// The image of `p` (named `name`) under `mv`.
    Image {
        mv: Move,
        p: (i64, i64),
        name: String,
    },
}

// ------------------------------------------------------------------ parsing helpers

/// `3.65 €` / `2 €` → cents.
fn cents(s: &str) -> Option<i64> {
    let v = parse_number(s.trim().strip_suffix(" €")?)?;
    let c = v.num * 100;
    (c % v.den == 0 && !s.contains('/')).then(|| (c / v.den) as i64)
}

/// `3:05` → minutes past 12 (hour 1–12).
fn clock_time(s: &str) -> Option<i64> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    ((1..=12).contains(&h) && (0..60).contains(&m)).then_some((h % 12) * 60 + m)
}

/// `25 min`, `1 h`, `1 h 35 min` → minutes.
fn duration(s: &str) -> Option<i64> {
    let w: Vec<&str> = s.split(' ').collect();
    match w.as_slice() {
        [m, "min"] => m.parse().ok(),
        [h, "h"] => Some(h.parse::<i64>().ok()? * 60),
        [h, "h", m, "min"] => Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?),
        _ => None,
    }
}

/// The size of a unit in its quantity's base unit, and the quantity.
fn unit_size(sym: &str) -> Option<(i64, u8)> {
    Some(match sym {
        "mm" => (1, 0),
        "cm" => (10, 0),
        "m" => (1000, 0),
        "km" => (1_000_000, 0),
        "g" => (1, 1),
        "kg" => (1000, 1),
        "ml" => (1, 2),
        "l" => (1000, 2),
        "min" => (1, 3),
        "h" => (60, 3),
        _ => return None,
    })
}

/// `3.5 m` → (the number, base value, unit size, quantity).
fn amount(s: &str) -> Option<(Ratio, Ratio, i64, u8)> {
    let (num, sym) = s.trim().split_once(' ')?;
    let v = parse_number(num)?;
    (!num.contains('/')).then_some(())?;
    let (size, q) = unit_size(sym)?;
    Some((v, Ratio::new(v.num * size as i128, v.den)?, size, q))
}

fn terms(s: &str) -> Option<Vec<i64>> {
    s.split(", ").map(int_tok).collect()
}

/// `3n + 2`, `n`, `−2n + 20`, `n − 4`, `3n` → (d, c).
fn rule(s: &str) -> Option<(i64, i64)> {
    let s = s.trim();
    let (lead, rest) = match s.find(" + ").or_else(|| s.find(" − ")) {
        Some(i) => (&s[..i], &s[i..]),
        None => (s, ""),
    };
    let coef = lead.strip_suffix('n')?;
    let d = match coef {
        "" => 1,
        "−" => -1,
        c => int_tok(c)?,
    };
    let c = if rest.is_empty() {
        0
    } else if let Some(r) = rest.strip_prefix(" + ") {
        int_tok(r)?
    } else {
        -int_tok(rest.strip_prefix(" − ")?)?
    };
    Some((d, c))
}

/// `A(2, −3)` items of a list → [(name, point)].
fn named_points(s: &str) -> Option<Vec<(String, (i64, i64))>> {
    let mut out = Vec::new();
    let mut rest = s.trim();
    while !rest.is_empty() {
        let open = rest.find('(')?;
        let close = rest.find(')')?;
        let name = rest[..open].trim().to_string();
        let (x, y) = rest[open + 1..close].split_once(", ")?;
        out.push((name, (int_tok(x)?, int_tok(y)?)));
        rest = rest[close + 1..].trim_start_matches(", ").trim();
    }
    (!out.is_empty()).then_some(out)
}

/// The number after `marker` (U+2212 allowed).
fn int_after(t: &str, marker: &str) -> Option<i64> {
    let r = &t[t.find(marker)? + marker.len()..];
    let tok: String = r
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '−')
        .collect();
    int_tok(&tok)
}

/// The transformation of an English prompt (docs/API.md forms).
fn moves(p: &str) -> Option<Move> {
    if p.starts_with("Translate ") {
        let s = p.split('.').next()?;
        let mut a = 0;
        let mut b = 0;
        let w: Vec<&str> = s.split(' ').collect();
        for (i, word) in w.iter().enumerate() {
            let k = |j: usize| -> Option<i64> { w.get(j)?.parse().ok() };
            match *word {
                "right" => a = k(i.checked_sub(2)?)?,
                "left" => a = -k(i.checked_sub(2)?)?,
                "up" => b = k(i.checked_sub(2)?)?,
                "down" => b = -k(i.checked_sub(2)?)?,
                _ => {}
            }
        }
        return ((a, b) != (0, 0)).then_some(Move::Translate(a, b));
    }
    Some(if p.contains("in the x-axis") {
        Move::ReflectX
    } else if p.contains("in the y-axis") {
        Move::ReflectY
    } else if p.contains("in the line x = ") {
        Move::LineX(int_after(p, "in the line x = ")?)
    } else if p.contains("in the line y = ") {
        Move::LineY(int_after(p, "in the line y = ")?)
    } else if p.contains("90° clockwise") {
        Move::Cw
    } else if p.contains("90° anticlockwise") {
        Move::Acw
    } else if p.contains("180°") {
        Move::Half
    } else {
        return None;
    })
}

/// Recover the problem behind a question of a cycle 26 skill. `None` for anything unexpected.
pub fn parse(key: &str, e: &str, p: &str, fig: Option<&Figure>) -> Option<Extra> {
    let e = e.trim();
    use Extra as X;
    Some(match key {
        "money_change" => {
            if e == "? €" {
                let Figure::Coins { items } = fig? else {
                    return None;
                };
                X::Coins(items.clone())
            } else {
                let body = e.strip_suffix(" = ?")?;
                if let Some((a, b)) = body.split_once(" − ") {
                    X::Change {
                        paid: cents(a)?,
                        price: cents(b)?,
                    }
                } else if let Some((a, b)) = body.split_once(" ÷ ") {
                    X::CoinCount {
                        total: cents(a)?,
                        coin: cents(b)?,
                    }
                } else {
                    let v: Option<Vec<i64>> = body.split(" + ").map(cents).collect();
                    let v = v?;
                    (v.len() >= 2).then_some(X::MoneySum(v))?
                }
            }
        }
        "time_clock" => {
            if e == "?" {
                let Figure::Clock { hour, minute } = fig? else {
                    return None;
                };
                X::ReadClock((hour % 12) * 60 + minute)
            } else if let Some((a, b)) = e.split_once(" → ") {
                let b = b.strip_suffix(" = ? min")?;
                let (a, b) = (clock_time(a)?, clock_time(b)?);
                (a < b).then_some(X::Duration { a, b })?
            } else {
                let body = e.strip_suffix(" = ?")?;
                let (start, rest) = match fig {
                    Some(Figure::Clock { hour, minute }) => ((hour % 12) * 60 + minute, body),
                    _ => {
                        let (t, r) = body.split_once(' ')?;
                        (clock_time(t)?, r)
                    }
                };
                let (later, d) = if let Some(d) = rest.strip_prefix("+ ") {
                    (true, d)
                } else {
                    (false, rest.strip_prefix("− ")?)
                };
                X::Shift {
                    start,
                    d: duration(d)?,
                    later,
                }
            }
        }
        "measurement_units" => {
            if !e.contains(" = ? ") {
                let items: Option<Vec<(String, Ratio, u8)>> = e
                    .split(", ")
                    .map(|s| {
                        let (_, v, _, q) = amount(s)?;
                        Some((s.to_string(), v, q))
                    })
                    .collect();
                let items = items?;
                (items.iter().all(|i| i.2 == items[0].2) && items.len() >= 3).then_some(())?;
                let most = if p.contains("longest") || p.contains("heaviest") {
                    true
                } else if p.contains("shortest") || p.contains("lightest") {
                    false
                } else {
                    return None;
                };
                return Some(X::Extreme {
                    items: items.into_iter().map(|(s, v, _)| (s, v)).collect(),
                    most,
                });
            }
            let (lhs, to) = e.split_once(" = ? ")?;
            let (to, tq) = unit_size(to)?;
            if let Some(hm) = lhs.strip_suffix(" min") {
                if let Some((h, m)) = hm.split_once(" h ") {
                    (tq == 3 && to == 1).then_some(())?;
                    return Some(X::HoursMinutes {
                        h: h.parse().ok()?,
                        m: m.parse().ok()?,
                    });
                }
            }
            let (op, add) = if lhs.contains(" + ") {
                (" + ", true)
            } else if lhs.contains(" − ") {
                (" − ", false)
            } else {
                ("", true)
            };
            if op.is_empty() {
                let (_, v, from, q) = amount(lhs)?;
                (q == tq && from != to).then_some(())?;
                X::Convert { v, from, to }
            } else {
                let (a, b) = lhs.split_once(op)?;
                let (an, av, _, aq) = amount(a)?;
                let (bn, bv, _, bq) = amount(b)?;
                (aq == tq && bq == tq).then_some(())?;
                X::Mixed {
                    a: av,
                    b: bv,
                    add,
                    to,
                    a_shown: an,
                    b_shown: bn,
                }
            }
        }
        "sequences" => {
            if let Some(rest) = e.strip_prefix("a(n) = ") {
                if let Some((r, nn)) = rest.split_once(" → a(") {
                    let (d, c) = rule(r)?;
                    let n = nn.strip_suffix(") = ?")?.parse().ok()?;
                    X::Nth { d, c, n }
                } else {
                    let (lhs, _) = rest.split_once(" → n = ?")?;
                    let (r, val) = lhs.rsplit_once(" = ")?;
                    let (d, c) = rule(r)?;
                    X::Which {
                        d,
                        c,
                        val: int_tok(val)?,
                    }
                }
            } else if let Some(t) = e.strip_suffix(" → a(n) = ?") {
                X::Rule(terms(t)?)
            } else if let Some(t) = e.strip_suffix(", ?") {
                let v = terms(t)?;
                (v.len() >= 3).then_some(X::Next(v))?
            } else {
                let v: Option<Vec<Option<i64>>> = e
                    .split(", ")
                    .map(|s| {
                        if s == "?" {
                            Some(None)
                        } else {
                            int_tok(s).map(Some)
                        }
                    })
                    .collect();
                let v = v?;
                (v.iter().filter(|x| x.is_none()).count() == 1 && v.len() >= 4)
                    .then_some(X::Missing(v))?
            }
        }
        "transformations" => {
            let (pts, asked) = e.split_once(" → ")?;
            let name = asked.strip_suffix("′ = ?")?;
            let pts = named_points(pts)?;
            let p0 = pts.iter().find(|(nm, _)| nm == name)?.1;
            X::Image {
                mv: moves(p)?,
                p: p0,
                name: name.to_string(),
            }
        }
        _ => return None,
    })
}

// ------------------------------------------------------------------ answers

/// `h:mm` (hour 1–12) of minutes past 12.
fn hm(m: i64) -> String {
    let m = m.rem_euclid(720);
    let h = m / 60;
    format!("{}:{:02}", if h == 0 { 12 } else { h }, m % 60)
}

/// The canonical point text compared by the diagnosis: `(3, -2)`.
pub fn point_text(p: (i64, i64)) -> String {
    format!("({}, {})", p.0, p.1)
}

fn sum(v: &[i64]) -> i64 {
    v.iter().sum()
}

fn ratio(n: i128, d: i128) -> Ratio {
    Ratio::new(n, d).unwrap_or(Ratio { num: 0, den: 1 })
}

fn cents_value(c: i64) -> Ratio {
    ratio(c as i128, 100)
}

/// (d, c) of an arithmetic list, if it is one.
fn arith(v: &[i64]) -> Option<i64> {
    let d = v.get(1)? - v[0];
    v.windows(2).all(|w| w[1] - w[0] == d).then_some(d)
}

/// The ratio of a geometric list (× r or ÷ r, whole terms), if it is one.
fn geom(v: &[i64]) -> Option<(i64, bool)> {
    let (a, b) = (*v.first()?, *v.get(1)?);
    if a != 0 && b % a == 0 && b / a > 1 {
        let r = b / a;
        return v.windows(2).all(|w| w[1] == w[0] * r).then_some((r, true));
    }
    if b != 0 && a % b == 0 && a / b > 1 {
        let r = a / b;
        return v.windows(2).all(|w| w[0] == w[1] * r).then_some((r, false));
    }
    None
}

impl Extra {
    /// The correct answer.
    pub fn answer(&self) -> Option<Ans> {
        use Extra as X;
        let int = |v: i64| Some(Ans::Num(ratio(v as i128, 1)));
        match self {
            X::Coins(v) | X::MoneySum(v) => Some(Ans::Num(cents_value(sum(v)))),
            X::Change { paid, price } => {
                (paid > price).then_some(())?;
                Some(Ans::Num(cents_value(paid - price)))
            }
            X::CoinCount { total, coin } => {
                (*coin > 0 && total % coin == 0).then_some(())?;
                int(total / coin)
            }
            X::ReadClock(m) => Some(Ans::Text(hm(*m))),
            X::Shift { start, d, later } => {
                Some(Ans::Text(hm(if *later { start + d } else { start - d })))
            }
            X::Duration { a, b } => int(b - a),
            X::Convert { v, to, .. } => Some(Ans::Num(ratio(v.num, v.den * *to as i128))),
            X::HoursMinutes { h, m } => int(h * 60 + m),
            X::Mixed { a, b, add, to, .. } => {
                let s = if *add { 1 } else { -1 };
                let num = a.num * b.den + s * b.num * a.den;
                Some(Ans::Num(ratio(num, a.den * b.den * *to as i128)))
            }
            X::Extreme { items, most } => {
                let key = |r: &Ratio| r.num as f64 / r.den as f64;
                let best = items.iter().map(|i| key(&i.1)).fold(
                    if *most { f64::MIN } else { f64::MAX },
                    |a, b| {
                        if *most {
                            a.max(b)
                        } else {
                            a.min(b)
                        }
                    },
                );
                let hits: Vec<&(String, Ratio)> =
                    items.iter().filter(|i| key(&i.1) == best).collect();
                (hits.len() == 1).then(|| Ans::Text(hits[0].0.clone()))
            }
            X::Next(v) => {
                let last = *v.last()?;
                if let Some(d) = arith(v) {
                    int(last + d)
                } else {
                    let (r, up) = geom(v)?;
                    int(if up { last * r } else { last / r })
                }
            }
            X::Missing(v) => {
                let known: Vec<(i64, i64)> = v
                    .iter()
                    .enumerate()
                    .filter_map(|(i, x)| x.map(|x| (i as i64, x)))
                    .collect();
                let (i0, x0) = known[0];
                let (i1, x1) = known[1];
                let d = (x1 - x0) / (i1 - i0);
                (known.iter().all(|(i, x)| *x == x0 + d * (i - i0))).then_some(())?;
                let hole = v.iter().position(|x| x.is_none())? as i64;
                int(x0 + d * (hole - i0))
            }
            X::Nth { d, c, n } => int(d * n + c),
            X::Which { d, c, val } => {
                (*d != 0 && (val - c) % d == 0 && (val - c) / d >= 1).then_some(())?;
                int((val - c) / d)
            }
            X::Rule(v) => {
                let d = arith(v)?;
                let c = v[0] - d;
                Some(Ans::Text(rule_text(d, c)))
            }
            X::Image { mv, p, .. } => Some(Ans::Text(point_text(mv.image(*p)))),
        }
    }
}

/// `3n + 2` as written in choices (U+2212 minus).
pub fn rule_text(d: i64, c: i64) -> String {
    let lead = match d {
        1 => "n".to_string(),
        -1 => "−n".to_string(),
        _ => format!("{}n", n(d)),
    };
    match c {
        0 => lead,
        c if c > 0 => format!("{lead} + {c}"),
        c => format!("{lead} − {}", -c),
    }
}

// ------------------------------------------------------------------ heuristics

/// Text form of an amount of euros (`2.05 €`).
fn euros(c: i64) -> String {
    format!("{}.{:02} €", c / 100, c.abs() % 100)
}

pub(super) fn candidates(p: &super::problem::Problem, _given: &Given, out: &mut Vec<Cand>) {
    let super::problem::Problem::Extra(x) = p else {
        return;
    };
    use Extra as X;
    match x {
        X::Coins(v) => {
            let k = v.len() as i64;
            let t = euros(sum(v));
            out.push(Cand::int(
                "counted_coins",
                k,
                l5!(
                    "{k} is how many coins and notes there are. Add their values instead: together they make {t}.",
                    "{k} es el número de monedas y billetes. Suma sus valores: juntos hacen {t}.",
                    "{k} txanpon eta billete kopurua da. Batu haien balioak: guztira {t} dira.",
                    "{k} és el nombre de monedes i bitllets. Suma’n els valors: junts fan {t}.",
                    "{k} é o número de moedas e billetes. Suma os seus valores: xuntos fan {t}.",
                ),
            ));
        }
        X::MoneySum(v) => {
            let cs: i64 = v.iter().map(|c| c % 100).sum();
            let total = sum(v);
            if cs >= 100 {
                let (wrong, t) = (euros(total - 100), euros(total));
                out.push(Cand::num(
                    "cents_not_carried",
                    cents_value(total - 100),
                    l5!(
                        "The cents make {cs} cents, that is 100 or more: 100 cents are 1 euro more. Carry it: {t}, not {wrong}.",
                        "Los céntimos suman {cs} céntimos, 100 o más: 100 céntimos son 1 euro más. Llévalo: {t}, no {wrong}.",
                        "Zentimoak {cs} zentimo dira, 100 edo gehiago: 100 zentimo euro 1 gehiago dira. Eraman ezazu: {t}, ez {wrong}.",
                        "Els cèntims sumen {cs} cèntims, 100 o més: 100 cèntims són 1 euro més. Porta’l: {t}, no {wrong}.",
                        "Os céntimos suman {cs} céntimos, 100 ou máis: 100 céntimos son 1 euro máis. Lévao: {t}, non {wrong}.",
                    ),
                ));
            }
            if let [a, b] = v.as_slice() {
                let d = (a - b).abs();
                let (sa, sb, t) = (euros(*a), euros(*b), euros(total));
                out.push(Cand::num(
                    "wrong_operation",
                    cents_value(d),
                    l5!(
                        "You subtracted, but you pay for both things: add them, {sa} + {sb} = {t}.",
                        "Has restado, pero pagas las dos cosas: súmalas, {sa} + {sb} = {t}.",
                        "Kendu egin duzu, baina bi gauzak ordaintzen dituzu: batu, {sa} + {sb} = {t}.",
                        "Has restat, però pagues les dues coses: suma-les, {sa} + {sb} = {t}.",
                        "Restaches, pero pagas as dúas cousas: súmaas, {sa} + {sb} = {t}.",
                    ),
                ));
            }
        }
        X::Change { paid, price } => {
            let (pa, pr, ch) = (euros(*paid), euros(*price), euros(paid - price));
            if price % 100 != 0 {
                let nb = (paid / 100 - price / 100) * 100 + (100 - price % 100);
                if nb != paid - price {
                    out.push(Cand::num(
                        "forgot_borrow",
                        cents_value(nb),
                        l5!(
                            "To take away the cents you used 1 euro of {pa}, so there is 1 euro less left: {pa} − {pr} = {ch}.",
                            "Para quitar los céntimos usaste 1 euro de {pa}, así que queda 1 euro menos: {pa} − {pr} = {ch}.",
                            "Zentimoak kentzeko {pa}-ren euro 1 erabili duzu; beraz, euro 1 gutxiago geratzen da: {pa} − {pr} = {ch}.",
                            "Per treure els cèntims has fet servir 1 euro de {pa}, així que en queda 1 menys: {pa} − {pr} = {ch}.",
                            "Para quitar os céntimos usaches 1 euro de {pa}, así que queda 1 euro menos: {pa} − {pr} = {ch}.",
                        ),
                    ));
                }
            }
            out.push(Cand::num(
                "wrong_operation",
                cents_value(paid + price),
                l5!(
                    "The change is what is left after paying: subtract, {pa} − {pr} = {ch}.",
                    "El cambio es lo que sobra al pagar: resta, {pa} − {pr} = {ch}.",
                    "Itzulkina ordaindu ondoren soberan geratzen dena da: kendu, {pa} − {pr} = {ch}.",
                    "El canvi és el que sobra en pagar: resta, {pa} − {pr} = {ch}.",
                    "O cambio é o que sobra ao pagar: resta, {pa} − {pr} = {ch}.",
                ),
            ));
        }
        X::CoinCount { total, coin } => {
            let k = total / coin;
            let chain = format!("{total} ÷ {coin} = {k}");
            out.push(Cand::int("decimal_place", k * 10, decimal_place(&chain)));
            out.push(Cand::num(
                "decimal_place",
                ratio(k as i128, 10),
                decimal_place(&chain),
            ));
        }
        X::ReadClock(m) => {
            let (h, mm) = (m / 60, m % 60);
            let t = hm(*m);
            if mm % 5 == 0 {
                let hh = if mm == 0 { 12 } else { mm / 5 };
                let hour = if h == 0 { 12 } else { h };
                let w = hm((hh % 12) * 60 + (hour * 5) % 60);
                out.push(Cand::text(
                    "clock_hands_swapped",
                    w.clone(),
                    l5!(
                        "{w} mixes up the hands: the short hand gives the hour, the long hand the minutes. It is {t}.",
                        "{w} confunde las agujas: la corta da la hora y la larga, los minutos. Son las {t}.",
                        "{w}: orratzak nahastu dituzu; laburrak ordua ematen du, eta luzeak, minutuak. {t} dira.",
                        "{w} confon les agulles: la curta dona l’hora i la llarga, els minuts. Són les {t}.",
                        "{w} confunde as agullas: a curta dá a hora e a longa, os minutos. Son as {t}.",
                    ),
                ));
            }
            if mm >= 30 {
                let w = hm(((h + 1) % 12) * 60 + mm);
                let hour = if h == 0 { 12 } else { h };
                out.push(Cand::text(
                    "hour_hand_rounded",
                    w.clone(),
                    l5!(
                        "The short hand is close to the next number but has not reached it yet: the hour is still {hour}. It is {t}, not {w}.",
                        "La aguja corta está cerca del número siguiente, pero todavía no ha llegado: la hora sigue siendo {hour}. Son las {t}, no las {w}.",
                        "Orratz laburra hurrengo zenbakitik gertu dago, baina ez da oraindik iritsi: ordua {hour} da oraindik. {t} dira, ez {w}.",
                        "L’agulla curta és a prop del nombre següent, però encara no hi ha arribat: l’hora continua sent {hour}. Són les {t}, no les {w}.",
                        "A agulla curta está preto do número seguinte, pero aínda non chegou: a hora segue a ser {hour}. Son as {t}, non as {w}.",
                    ),
                ));
            }
        }
        X::Shift { start, d, later } => {
            let right = if *later { start + d } else { start - d };
            let t = hm(right);
            let s = hm(*start);
            // The minutes wrapped past 60 (or below 0) but the hour was not moved.
            let whole = (d / 60) * 60;
            let mins = start % 60 + if *later { d % 60 } else { -(d % 60) };
            if !(0..60).contains(&mins) {
                let w =
                    (start / 60) * 60 + if *later { whole } else { -whole } + mins.rem_euclid(60);
                let wt = hm(w);
                out.push(Cand::text(
                    "hour_not_changed",
                    wt.clone(),
                    l5!(
                        "The minutes went past a whole hour, so the hour changes too: {t}, not {wt}.",
                        "Los minutos pasan de una hora en punto, así que la hora también cambia: {t}, no {wt}.",
                        "Minutuek ordu puntua gainditzen dute; beraz, ordua ere aldatzen da: {t}, ez {wt}.",
                        "Els minuts passen d’una hora en punt, així que l’hora també canvia: {t}, no {wt}.",
                        "Os minutos pasan dunha hora en punto, así que a hora tamén cambia: {t}, non {wt}.",
                    ),
                ));
            }
            let other = hm(if *later { start - d } else { start + d });
            let dd = d.to_string();
            out.push(Cand::text(
                "wrong_operation",
                other,
                if *later {
                    l5!(
                        "Later means adding: {s} + {dd} min = {t}.",
                        "Más tarde significa sumar: {s} + {dd} min = {t}.",
                        "Geroago batzea da: {s} + {dd} min = {t}.",
                        "Més tard vol dir sumar: {s} + {dd} min = {t}.",
                        "Máis tarde significa sumar: {s} + {dd} min = {t}.",
                    )
                } else {
                    l5!(
                        "Earlier means subtracting: {s} − {dd} min = {t}.",
                        "Antes significa restar: {s} − {dd} min = {t}.",
                        "Lehenago kentzea da: {s} − {dd} min = {t}.",
                        "Abans vol dir restar: {s} − {dd} min = {t}.",
                        "Antes significa restar: {s} − {dd} min = {t}.",
                    )
                },
            ));
        }
        X::Duration { a, b } => {
            let as_dec = |m: i64| {
                let h = if m / 60 == 0 { 12 } else { m / 60 };
                h * 100 + m % 60
            };
            let w = as_dec(*b) - as_dec(*a);
            let d = b - a;
            if w != d && w > 0 {
                out.push(Cand::int(
                    "time_as_decimal",
                    w,
                    l5!(
                        "An hour has 60 minutes, not 100, so you cannot subtract the times like decimal numbers. Count on through the whole hours: {d} minutes.",
                        "Una hora tiene 60 minutos, no 100, así que no se pueden restar las horas como números decimales. Cuenta pasando por las horas en punto: {d} minutos.",
                        "Ordu batek 60 minutu ditu, ez 100; beraz, ezin dira orduak zenbaki hamartarrak bezala kendu. Zenbatu ordu puntuetatik pasatuz: {d} minutu.",
                        "Una hora té 60 minuts, no 100, així que no es poden restar les hores com si fossin nombres decimals. Compta passant per les hores en punt: {d} minuts.",
                        "Unha hora ten 60 minutos, non 100, así que non se poden restar as horas coma números decimais. Conta pasando polas horas en punto: {d} minutos.",
                    ),
                ));
            }
        }
        X::Convert { v, from, to } => {
            let value_from = ratio(v.num, v.den * *from as i128);
            let right = ratio(v.num, v.den * *to as i128);
            let (big, small) = if from > to {
                (*from, *to)
            } else {
                (*to, *from)
            };
            let f = (big / small) as i128;
            let times = from > to;
            let rs = super::ds(right);
            let time = big == 60 && small == 1;
            let way = if times {
                ratio(value_from.num, value_from.den * f)
            } else {
                ratio(value_from.num * f, value_from.den)
            };
            out.push(Cand::num(
                "converted_wrong_way",
                way,
                if times {
                    l5!(
                        "The new unit is smaller, so there are more of them: multiply by {f}, don’t divide. The answer is {rs}.",
                        "La nueva unidad es más pequeña, así que hay más: multiplica por {f}, no dividas. La respuesta es {rs}.",
                        "Unitate berria txikiagoa da; beraz, gehiago daude: biderkatu {f}z, ez zatitu. Erantzuna {rs} da.",
                        "La nova unitat és més petita, així que n’hi ha més: multiplica per {f}, no divideixis. La resposta és {rs}.",
                        "A nova unidade é máis pequena, así que hai máis: multiplica por {f}, non dividas. A resposta é {rs}.",
                    )
                } else {
                    l5!(
                        "The new unit is bigger, so there are fewer of them: divide by {f}, don’t multiply. The answer is {rs}.",
                        "La nueva unidad es más grande, así que hay menos: divide entre {f}, no multipliques. La respuesta es {rs}.",
                        "Unitate berria handiagoa da; beraz, gutxiago daude: zatitu {f}z, ez biderkatu. Erantzuna {rs} da.",
                        "La nova unitat és més gran, així que n’hi ha menys: divideix entre {f}, no multipliquis. La resposta és {rs}.",
                        "A nova unidade é máis grande, así que hai menos: divide entre {f}, non multipliques. A resposta é {rs}.",
                    )
                },
            ));
            if time {
                // 100 minutes in an hour: 1.5 h → 150 min; 90 min → 1.30 h (written 1.3).
                let w = if times {
                    ratio(value_from.num * 100, value_from.den)
                } else {
                    let m = (value_from.num / value_from.den) as i64;
                    ratio((m / 60 * 100 + m % 60) as i128, 100)
                };
                out.push(Cand::num(
                    "time_as_decimal",
                    w,
                    l5!(
                        "An hour has 60 minutes, not 100: the answer is {rs}.",
                        "Una hora tiene 60 minutos, no 100: la respuesta es {rs}.",
                        "Ordu batek 60 minutu ditu, ez 100: erantzuna {rs} da.",
                        "Una hora té 60 minuts, no 100: la resposta és {rs}.",
                        "Unha hora ten 60 minutos, non 100: a resposta é {rs}.",
                    ),
                ));
            }
            for g in [10i128, 100, 1000] {
                if g == f {
                    continue;
                }
                let w = if times {
                    ratio(value_from.num * g, value_from.den)
                } else {
                    ratio(value_from.num, value_from.den * g)
                };
                out.push(Cand::num(
                    "wrong_conversion_factor",
                    w,
                    l5!(
                        "Check the factor: between these units it is {f}, not {g}. The answer is {rs}.",
                        "Revisa el factor: entre estas unidades es {f}, no {g}. La respuesta es {rs}.",
                        "Begiratu faktorea: unitate hauen artean {f} da, ez {g}. Erantzuna {rs} da.",
                        "Revisa el factor: entre aquestes unitats és {f}, no {g}. La resposta és {rs}.",
                        "Revisa o factor: entre estas unidades é {f}, non {g}. A resposta é {rs}.",
                    ),
                ));
            }
        }
        X::HoursMinutes { h, m } => {
            let w = h * 100 + m;
            let r = h * 60 + m;
            out.push(Cand::int(
                "time_as_decimal",
                w,
                l5!(
                    "An hour has 60 minutes, not 100: {h} h = {h} × 60 min, so the answer is {r} min.",
                    "Una hora tiene 60 minutos, no 100: {h} h = {h} × 60 min, así que la respuesta es {r} min.",
                    "Ordu batek 60 minutu ditu, ez 100: {h} h = {h} × 60 min; beraz, erantzuna {r} min da.",
                    "Una hora té 60 minuts, no 100: {h} h = {h} × 60 min, així que la resposta és {r} min.",
                    "Unha hora ten 60 minutos, non 100: {h} h = {h} × 60 min, así que a resposta é {r} min.",
                ),
            ));
        }
        X::Mixed {
            add,
            a_shown,
            b_shown,
            ..
        } => {
            let s = if *add { 1 } else { -1 };
            let w = ratio(
                a_shown.num * b_shown.den + s * b_shown.num * a_shown.den,
                a_shown.den * b_shown.den,
            );
            if let Some(Ans::Num(r)) = x.answer() {
                let rs = super::ds(r);
                out.push(Cand::num(
                    "unit_confusion",
                    w,
                    l5!(
                        "The two amounts are in different units: write both in the same unit before you add or subtract. The answer is {rs}.",
                        "Las dos cantidades están en unidades distintas: escríbelas en la misma unidad antes de sumar o restar. La respuesta es {rs}.",
                        "Bi kantitateak unitate desberdinetan daude: idatzi biak unitate berean batu edo kendu aurretik. Erantzuna {rs} da.",
                        "Les dues quantitats són en unitats diferents: escriu-les en la mateixa unitat abans de sumar o restar. La resposta és {rs}.",
                        "As dúas cantidades están en unidades distintas: escríbeas na mesma unidade antes de sumar ou restar. A resposta é {rs}.",
                    ),
                ));
            }
        }
        X::Extreme { .. } => {}
        X::Next(v) => {
            let last = *v.last().unwrap_or(&0);
            if let Some(d) = arith(v) {
                let r = last + d;
                let (rs, ds) = (n(r), n(d));
                if d.abs() != 1 {
                    out.push(Cand::int(
                        "counted_by_ones",
                        last + d.signum(),
                        l5!(
                            "The terms change by {ds} each time, not by 1: the next term is {rs}.",
                            "Los términos cambian de {ds} en {ds}, no de 1 en 1: el siguiente es {rs}.",
                            "Gaiak {ds}na aldatzen dira, ez banaka: hurrengoa {rs} da.",
                            "Els termes canvien de {ds} en {ds}, no d’1 en 1: el següent és {rs}.",
                            "Os termos cambian de {ds} en {ds}, non de 1 en 1: o seguinte é {rs}.",
                        ),
                    ));
                }
                out.push(Cand::int(
                    "wrong_direction",
                    last - d,
                    l5!(
                        "Keep going the same way as the sequence (the difference is {ds}): the next term is {rs}.",
                        "Sigue en el mismo sentido que la sucesión (la diferencia es {ds}): el siguiente es {rs}.",
                        "Jarraitu segidaren norabide berean (diferentzia {ds} da): hurrengoa {rs} da.",
                        "Continua en el mateix sentit que la successió (la diferència és {ds}): el següent és {rs}.",
                        "Continúa no mesmo sentido ca sucesión (a diferenza é {ds}): o seguinte é {rs}.",
                    ),
                ));
                out.push(Cand::int(
                    "skipped_step",
                    last + 2 * d,
                    l5!(
                        "That is one step too far: the next term is only one difference ({ds}) after the last one, {rs}.",
                        "Te has pasado un paso: el siguiente término está a una sola diferencia ({ds}) del último, {rs}.",
                        "Urrats bat gehiegi egin duzu: hurrengo gaia azkenetik diferentzia bakarrera ({ds}) dago, {rs}.",
                        "T’has passat un pas: el terme següent és a una sola diferència ({ds}) de l’últim, {rs}.",
                        "Pasácheste un paso: o seguinte termo está a unha soa diferenza ({ds}) do último, {rs}.",
                    ),
                ));
            } else if let Some((r, up)) = geom(v) {
                let right = if up { last * r } else { last / r };
                let diff = v[1] - v[0];
                let (rs, op) = (n(right), if up { "×" } else { "÷" });
                out.push(Cand::int(
                    "geometric_as_arithmetic",
                    last + diff,
                    l5!(
                        "The difference is not always the same here: each term is the one before {op} {r}. The next term is {rs}.",
                        "Aquí la diferencia no es siempre la misma: cada término es el anterior {op} {r}. El siguiente es {rs}.",
                        "Hemen diferentzia ez da beti berdina: gai bakoitza aurrekoa {op} {r} da. Hurrengoa {rs} da.",
                        "Aquí la diferència no és sempre la mateixa: cada terme és l’anterior {op} {r}. El següent és {rs}.",
                        "Aquí a diferenza non é sempre a mesma: cada termo é o anterior {op} {r}. O seguinte é {rs}.",
                    ),
                ));
            }
        }
        X::Missing(v) => {
            if let Some(Ans::Num(r)) = x.answer() {
                let ans = r.num as i64;
                let hole = v.iter().position(|t| t.is_none()).unwrap_or(0);
                if hole > 0 {
                    if let Some(prev) = v[hole - 1] {
                        let d = ans - prev;
                        let rs = n(ans);
                        out.push(Cand::int(
                            "wrong_direction",
                            prev - d,
                            l5!(
                                "Go the same way as the sequence: the missing term is {rs}.",
                                "Sigue el mismo sentido que la sucesión: el término que falta es {rs}.",
                                "Jarraitu segidaren norabide berean: falta den gaia {rs} da.",
                                "Segueix el mateix sentit que la successió: el terme que falta és {rs}.",
                                "Segue o mesmo sentido ca sucesión: o termo que falta é {rs}.",
                            ),
                        ));
                    }
                }
            }
        }
        X::Nth { d, c, n: k } => {
            let r = d * k + c;
            let rs = n(r);
            let rl = rule_text(*d, *c);
            for kk in [k - 1, k + 1] {
                out.push(Cand::int(
                    "skipped_step",
                    d * kk + c,
                    l5!(
                        "That is a({kk}). Put n = {k} itself in a(n) = {rl}: a({k}) = {rs}.",
                        "Eso es a({kk}). Sustituye n = {k} en a(n) = {rl}: a({k}) = {rs}.",
                        "Hori a({kk}) da. Ordeztu n = {k} a(n) = {rl} formulan: a({k}) = {rs}.",
                        "Això és a({kk}). Substitueix n = {k} a a(n) = {rl}: a({k}) = {rs}.",
                        "Iso é a({kk}). Substitúe n = {k} en a(n) = {rl}: a({k}) = {rs}.",
                    ),
                ));
            }
            if *d > 0 {
                let p10 = 10i64.pow(k.to_string().len() as u32);
                let w = d * p10 + k + c;
                out.push(Cand::int(
                    "juxtaposed_digits",
                    w,
                    l5!(
                        "{d}n means {d} × n, not the digits {d} and {k} side by side: a({k}) = {d} × {k} … = {rs}.",
                        "{d}n significa {d} × n, no las cifras {d} y {k} juntas: a({k}) = {d} × {k} … = {rs}.",
                        "{d}n {d} × n da, ez {d} eta {k} zifrak elkarren ondoan: a({k}) = {d} × {k} … = {rs}.",
                        "{d}n vol dir {d} × n, no les xifres {d} i {k} juntes: a({k}) = {d} × {k} … = {rs}.",
                        "{d}n significa {d} × n, non as cifras {d} e {k} xuntas: a({k}) = {d} × {k} … = {rs}.",
                    ),
                ));
            }
        }
        X::Which { d, c, val } => {
            if *c != 0 {
                let r = (val - c) / d;
                let (w, rl) = (ratio((val + c) as i128, *d as i128), rule_text(*d, *c));
                let lhs = rule_text(*d, 0);
                let vc = n(val - c);
                out.push(Cand::num(
                    "moved_without_sign_change",
                    w,
                    l5!(
                        "When a number moves to the other side of the equation it changes sign: {rl} = {val} → {lhs} = {vc} → n = {r}.",
                        "Cuando un número pasa al otro lado de la ecuación cambia de signo: {rl} = {val} → {lhs} = {vc} → n = {r}.",
                        "Zenbaki bat ekuazioaren beste aldera pasatzen denean, zeinua aldatzen du: {rl} = {val} → {lhs} = {vc} → n = {r}.",
                        "Quan un nombre passa a l’altre costat de l’equació canvia de signe: {rl} = {val} → {lhs} = {vc} → n = {r}.",
                        "Cando un número pasa ao outro lado da ecuación cambia de signo: {rl} = {val} → {lhs} = {vc} → n = {r}.",
                    ),
                ));
            }
        }
        X::Rule(v) => {
            if let Some(d) = arith(v) {
                let c = v[0] - d;
                let (w, r, a1) = (rule_text(v[0], d), rule_text(d, c), v[0]);
                let ds = n(d);
                out.push(Cand::text(
                    "first_term_as_coefficient",
                    w,
                    l5!(
                        "The number before n is the difference ({ds}), not the first term ({a1}): a(n) = {r}.",
                        "El número delante de n es la diferencia ({ds}), no el primer término ({a1}): a(n) = {r}.",
                        "n-ren aurreko zenbakia diferentzia da ({ds}), ez lehen gaia ({a1}): a(n) = {r}.",
                        "El nombre davant de n és la diferència ({ds}), no el primer terme ({a1}): a(n) = {r}.",
                        "O número diante de n é a diferenza ({ds}), non o primeiro termo ({a1}): a(n) = {r}.",
                    ),
                ));
            }
        }
        X::Image { mv, p, name } => {
            let right = mv.image(*p);
            let rt = format!("{name}′({}, {})", n(right.0), n(right.1));
            let (x0, y0) = *p;
            let push = |out: &mut Vec<Cand>, code: &'static str, w: (i64, i64), msg| {
                if w != right {
                    out.push(Cand::text(code, point_text(w), msg));
                }
            };
            push(
                out,
                "coordinates_swapped",
                (right.1, right.0),
                l5!(
                    "Coordinates are written (x, y): x first (across), then y (up or down). {rt}.",
                    "Las coordenadas se escriben (x, y): primero la x (horizontal) y después la y (vertical). {rt}.",
                    "Koordenatuak (x, y) idazten dira: lehenik x (horizontala), gero y (bertikala). {rt}.",
                    "Les coordenades s’escriuen (x, y): primer la x (horitzontal) i després la y (vertical). {rt}.",
                    "As coordenadas escríbense (x, y): primeiro a x (horizontal) e despois a y (vertical). {rt}.",
                ),
            );
            match mv {
                Move::ReflectX | Move::ReflectY | Move::LineX(_) | Move::LineY(_) => {
                    let wrong = match mv {
                        Move::ReflectX => (-x0, y0),
                        Move::ReflectY => (x0, -y0),
                        Move::LineX(k) => (x0, 2 * k - y0),
                        Move::LineY(k) => (2 * k - x0, y0),
                        _ => right,
                    };
                    push(
                        out,
                        "reflected_wrong_axis",
                        wrong,
                        l5!(
                            "That reflection is in the other line. A reflection in a vertical line changes x, in a horizontal line it changes y: {rt}.",
                            "Esa reflexión es respecto de la otra recta. Respecto de una recta vertical cambia la x; respecto de una horizontal, la y: {rt}.",
                            "Islapen hori beste zuzenarekiko da. Zuzen bertikal batekiko x aldatzen da; horizontal batekiko, y: {rt}.",
                            "Aquesta reflexió és respecte de l’altra recta. Respecte d’una recta vertical canvia la x; respecte d’una d’horitzontal, la y: {rt}.",
                            "Esa reflexión é respecto da outra recta. Respecto dunha recta vertical cambia a x; respecto dunha horizontal, a y: {rt}.",
                        ),
                    );
                }
                Move::Translate(a, b) => {
                    for w in [
                        (x0 - a, y0 - b),
                        (x0 + b, y0 + a),
                        (x0 - a, y0 + b),
                        (x0 + a, y0 - b),
                    ] {
                        push(
                            out,
                            "translated_wrong_way",
                            w,
                            l5!(
                                "Right adds to x and left subtracts from x; up adds to y and down subtracts from y: {rt}.",
                                "A la derecha se suma a la x y a la izquierda se resta; hacia arriba se suma a la y y hacia abajo se resta: {rt}.",
                                "Eskuinera x-ri batzen zaio eta ezkerrera kentzen; gora y-ri batzen zaio eta behera kentzen: {rt}.",
                                "A la dreta se suma a la x i a l’esquerra es resta; amunt se suma a la y i avall es resta: {rt}.",
                                "Á dereita súmase á x e á esquerda réstase; cara arriba súmase á y e cara abaixo réstase: {rt}.",
                            ),
                        );
                    }
                }
                Move::Cw | Move::Acw => {
                    let w = if *mv == Move::Cw {
                        Move::Acw.image(*p)
                    } else {
                        Move::Cw.image(*p)
                    };
                    push(
                        out,
                        "rotated_wrong_way",
                        w,
                        l5!(
                            "That is the turn the other way. Clockwise (x, y) → (y, −x); anticlockwise (x, y) → (−y, x): {rt}.",
                            "Ese es el giro en el otro sentido. En el sentido de las agujas del reloj (x, y) → (y, −x); en sentido contrario (x, y) → (−y, x): {rt}.",
                            "Hori beste noranzkoko biraketa da. Erlojuaren orratzen noranzkoan (x, y) → (y, −x); aurkakoan (x, y) → (−y, x): {rt}.",
                            "Aquest és el gir en l’altre sentit. En el sentit de les agulles del rellotge (x, y) → (y, −x); en sentit contrari (x, y) → (−y, x): {rt}.",
                            "Ese é o xiro no outro sentido. No sentido das agullas do reloxo (x, y) → (y, −x); en sentido contrario (x, y) → (−y, x): {rt}.",
                        ),
                    );
                }
                Move::Half => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ans(key: &str, e: &str, p: &str, fig: Option<&Figure>) -> String {
        parse(key, e, p, fig)
            .unwrap_or_else(|| panic!("{key}: {e}"))
            .answer()
            .unwrap_or_else(|| panic!("{key}: no answer {e}"))
            .to_answer_string()
    }

    #[test]
    fn parses_every_documented_shape() {
        let coins = Figure::Coins {
            items: vec![200, 50, 20, 5],
        };
        assert_eq!(ans("money_change", "? €", "", Some(&coins)), "11/4");
        assert_eq!(
            ans("money_change", "1.25 € + 0.80 € = ?", "", None),
            "41/20"
        );
        assert_eq!(
            ans("money_change", "5.00 € − 3.65 € = ?", "", None),
            "27/20"
        );
        assert_eq!(ans("money_change", "1.40 € ÷ 0.20 € = ?", "", None), "7");
        let clock = Figure::Clock {
            hour: 3,
            minute: 40,
        };
        assert_eq!(ans("time_clock", "?", "", Some(&clock)), "3:40");
        assert_eq!(ans("time_clock", "+ 25 min = ?", "", Some(&clock)), "4:05");
        assert_eq!(ans("time_clock", "− 50 min = ?", "", Some(&clock)), "2:50");
        assert_eq!(ans("time_clock", "3:40 + 1 h 35 min = ?", "", None), "5:15");
        assert_eq!(ans("time_clock", "11:40 + 30 min = ?", "", None), "12:10");
        assert_eq!(ans("time_clock", "12:20 − 30 min = ?", "", None), "11:50");
        assert_eq!(ans("time_clock", "2:45 → 4:10 = ? min", "", None), "85");
        assert_eq!(ans("measurement_units", "3.5 m = ? cm", "", None), "350");
        assert_eq!(ans("measurement_units", "90 min = ? h", "", None), "3/2");
        assert_eq!(
            ans("measurement_units", "2 h 15 min = ? min", "", None),
            "135"
        );
        assert_eq!(
            ans("measurement_units", "1.2 kg + 350 g = ? g", "", None),
            "1550"
        );
        assert_eq!(
            ans("measurement_units", "2 m − 35 cm = ? cm", "", None),
            "165"
        );
        assert_eq!(
            ans(
                "measurement_units",
                "1.2 m, 115 cm, 1050 mm, 0.9 m",
                "Which is the longest?",
                None
            ),
            "1.2 m"
        );
        assert_eq!(ans("sequences", "3, 7, 11, 15, ?", "", None), "19");
        assert_eq!(ans("sequences", "8, 5, 2, −1, ?", "", None), "-4");
        assert_eq!(ans("sequences", "2, 6, 18, ?", "", None), "54");
        assert_eq!(ans("sequences", "80, 40, 20, ?", "", None), "10");
        assert_eq!(ans("sequences", "5, ?, 13, 17", "", None), "9");
        assert_eq!(
            ans("sequences", "a(n) = 3n + 2 → a(10) = ?", "", None),
            "32"
        );
        assert_eq!(
            ans("sequences", "a(n) = 3n + 2 = 47 → n = ?", "", None),
            "15"
        );
        assert_eq!(
            ans("sequences", "5, 8, 11, 14 → a(n) = ?", "", None),
            "3n + 2"
        );
        assert_eq!(
            ans("sequences", "18, 16, 14, 12 → a(n) = ?", "", None),
            "−2n + 20"
        );
        assert_eq!(rule("n − 4"), Some((1, -4)));
        assert_eq!(rule("−n + 3"), Some((-1, 3)));
        assert_eq!(rule("3n"), Some((3, 0)));
        let t = |p: &str, e: &str| ans("transformations", e, p, None);
        assert_eq!(
            t(
                "Translate A 4 units right and 1 unit down. What are the coordinates of A′?",
                "A(2, 3) → A′ = ?"
            ),
            "(6, 2)"
        );
        assert_eq!(
            t("Translate A 3 units left. What are …", "A(2, 3) → A′ = ?"),
            "(-1, 3)"
        );
        assert_eq!(t("Reflect A in the x-axis.", "A(2, 3) → A′ = ?"), "(2, -3)");
        assert_eq!(t("Reflect A in the y-axis.", "A(2, 3) → A′ = ?"), "(-2, 3)");
        assert_eq!(
            t("Reflect A in the line x = 2.", "A(5, 3) → A′ = ?"),
            "(-1, 3)"
        );
        assert_eq!(
            t("Reflect A in the line y = −1.", "A(5, 3) → A′ = ?"),
            "(5, -5)"
        );
        assert_eq!(
            t(
                "Rotate A 90° clockwise about the origin.",
                "A(2, 3) → A′ = ?"
            ),
            "(3, -2)"
        );
        assert_eq!(
            t(
                "Rotate A 90° anticlockwise about the origin.",
                "A(2, 3) → A′ = ?"
            ),
            "(-3, 2)"
        );
        assert_eq!(
            t("Rotate A 180° about the origin.", "A(2, −3) → A′ = ?"),
            "(-2, 3)"
        );
        assert_eq!(
            t(
                "Reflect triangle ABC in the y-axis. What are the coordinates of B′?",
                "A(1, 1), B(4, 1), C(1, 3) → B′ = ?"
            ),
            "(-4, 1)"
        );
    }

    #[test]
    fn rejects_garbage() {
        for (k, e) in [
            ("money_change", "? €"),
            ("money_change", "5.00 € − 3.65 €"),
            ("time_clock", "?"),
            ("time_clock", "4:10 → 2:45 = ? min"),
            ("measurement_units", "3 m = ? g"),
            ("measurement_units", "3 m = ? m"),
            ("sequences", "1, ?"),
            ("transformations", "A(2, 3) → A′ = ?"),
        ] {
            assert!(parse(k, e, "", None).is_none(), "{k}: {e}");
        }
        assert!(Extra::Next(vec![1, 2, 4, 7]).answer().is_none());
    }
}
