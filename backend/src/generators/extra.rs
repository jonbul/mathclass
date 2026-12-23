//! Cycle 26 — five skills appended to existing worlds (docs/API.md "Cycle 26 skills notation"):
//! `money_change` (world 2), `time_clock` (world 3), `measurement_units` (world 5), `sequences`
//! (world 7) and `transformations` (world 8). Exact answers: euros and measurements as decimals,
//! clock times `h:mm` (12-hour face), points `(x, y)`.

use super::{
    choice_q, decimal_str, int, ranked_choices, tier, tr, typed, wants_choice, Input, Question,
    MINUS,
};
use crate::answer::{point_str, time_str};
use crate::figure::{Figure, GraphLine, GraphPoint, GraphPolygon, LineKind};
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;

// ------------------------------------------------------------------ shared helpers

/// An amount in cents as written in answers: `3.65`.
pub(crate) fn amount(c: i64) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}

/// An amount in cents in the practice notation: `3.65 €`.
pub(crate) fn eur(c: i64) -> String {
    format!("{} €", amount(c))
}

/// A text from five already formatted strings.
fn l5(en: String, es: String, eu: String, ca: String, gl: String) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

// ------------------------------------------------------------------ money_change

/// The coins/notes figure of a total (largest first).
fn coins_for<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Vec<i64> {
    let pool: &[i64] = match t {
        0 => &[10, 20, 50, 100, 200],
        1 => &[5, 10, 20, 50, 100, 200, 500],
        _ => &[1, 2, 5, 10, 20, 50, 100, 200, 500, 1000],
    };
    let n = rng.gen_range(3..=[4, 5, 6][t]);
    let mut items: Vec<i64> = (0..n).map(|_| *pool.choose(rng).unwrap()).collect();
    items.sort_unstable_by(|a, b| b.cmp(a));
    items
}

fn money_prompt_count() -> L10n {
    tr(
        "How much money is there? Write it in euros.",
        "¿Cuánto dinero hay? Escríbelo en euros.",
        "Zenbat diru dago? Idatzi eurotan.",
        "Quants diners hi ha? Escriu-ho en euros.",
        "Canto diñeiro hai? Escríbeo en euros.",
    )
}

/// `money_change`: count coins, add prices, change from a note, how many coins.
pub(super) fn money_change<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => rng.gen_range(0..3),
        _ => rng.gen_range(1..4),
    };
    match form {
        0 => money_coins(rng, t, choice),
        1 => money_total(rng, t, choice),
        2 => money_changeq(rng, t, choice),
        _ => money_how_many(rng, choice),
    }
}

/// A money question: typed decimal or choice among amounts.
fn money_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expression: String,
    ans: i64,
    cands: Vec<i64>,
    expl: L10n,
) -> Question {
    if choice {
        let mut cs: Vec<String> = cands
            .into_iter()
            .filter(|c| *c > 0 && *c != ans)
            .map(amount)
            .collect();
        for d in [10, 100, 5, 50, 1, 200] {
            cs.push(amount(ans + d));
            if ans > d {
                cs.push(amount(ans - d));
            }
        }
        let choices = ranked_choices(rng, &amount(ans), cs);
        choice_q(prompt, expression, choices, amount(ans), Some(expl))
    } else {
        typed(Input::Decimal, prompt, expression, amount(ans), Some(expl))
    }
}

fn money_coins<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let items = coins_for(rng, t);
    let total: i64 = items.iter().sum();
    let sum = items
        .iter()
        .map(|c| eur(*c))
        .collect::<Vec<_>>()
        .join(" + ");
    let line = format!("{sum} = {}", eur(total));
    let expl = l5(
        format!("Add the values of the coins and notes: {line}."),
        format!("Suma los valores de las monedas y los billetes: {line}."),
        format!("Batu txanponen eta billeteen balioak: {line}."),
        format!("Suma els valors de les monedes i els bitllets: {line}."),
        format!("Suma os valores das moedas e dos billetes: {line}."),
    );
    // Typical mistakes: the number of coins, cents read as euros, one coin forgotten.
    let k = items.len() as i64;
    let mut cands = vec![k * 100, total * 10, total + items[items.len() - 1]];
    cands.push(total - items[items.len() - 1]);
    money_q(
        rng,
        choice,
        money_prompt_count(),
        "? €".into(),
        total,
        cands,
        expl,
    )
    .with_figure(Figure::Coins { items })
}

/// A price in cents for tier `t` (multiples of 10 c, then 5 c, then any).
fn price<R: Rng + ?Sized>(rng: &mut R, t: usize, lo: i64, hi: i64) -> i64 {
    let step = [10, 5, 1][t];
    loop {
        let p = rng.gen_range(lo..=hi) / step * step;
        if p >= lo && p % 100 != 0 {
            return p;
        }
    }
}

fn money_total<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let k = if t == 2 { 3 } else { 2 };
    let hi = [300, 500, 800][t];
    let ps: Vec<i64> = (0..k).map(|_| price(rng, t, 30, hi)).collect();
    let total: i64 = ps.iter().sum();
    let list: Vec<String> = ps.iter().map(|p| eur(*p)).collect();
    let expr = format!("{} = ?", list.join(" + "));
    let (a, b) = (list[..k - 1].join(", "), &list[k - 1]);
    let prompt = if k == 2 {
        l5(
            format!("You buy two things that cost {a} and {b}. How much do you pay altogether?"),
            format!("Compras dos cosas que cuestan {a} y {b}. ¿Cuánto pagas en total?"),
            format!(
                "{a} eta {b} balio duten bi gauza erosten dituzu. Zenbat ordaintzen duzu guztira?"
            ),
            format!("Compres dues coses que costen {a} i {b}. Quant pagues en total?"),
            format!("Compras dúas cousas que custan {a} e {b}. Canto pagas en total?"),
        )
    } else {
        l5(
            format!("You buy three things that cost {a} and {b}. How much do you pay altogether?"),
            format!("Compras tres cosas que cuestan {a} y {b}. ¿Cuánto pagas en total?"),
            format!("{a} eta {b} balio duten hiru gauza erosten dituzu. Zenbat ordaintzen duzu guztira?"),
            format!("Compres tres coses que costen {a} i {b}. Quant pagues en total?"),
            format!("Compras tres cousas que custan {a} e {b}. Canto pagas en total?"),
        )
    };
    let cents: i64 = ps.iter().map(|p| p % 100).sum();
    let line = format!("{} = {}", list.join(" + "), eur(total));
    let expl = if cents >= 100 {
        let cs = ps
            .iter()
            .map(|p| (p % 100).to_string())
            .collect::<Vec<_>>()
            .join(" + ");
        l5(
            format!("{line}. The cents make {cs} = {cents} cents, that is {} €: carry it to the euros.", amount(cents)),
            format!("{line}. Los céntimos suman {cs} = {cents} céntimos, es decir, {} €: llévalo a los euros.", amount(cents)),
            format!("{line}. Zentimoak: {cs} = {cents} zentimo, hau da, {} €: eraman euroetara.", amount(cents)),
            format!("{line}. Els cèntims sumen {cs} = {cents} cèntims, és a dir, {} €: porta’ls als euros.", amount(cents)),
            format!("{line}. Os céntimos suman {cs} = {cents} céntimos, é dicir, {} €: lévao aos euros.", amount(cents)),
        )
    } else {
        l5(
            format!("Add the euros and the cents: {line}."),
            format!("Suma los euros y los céntimos: {line}."),
            format!("Batu euroak eta zentimoak: {line}."),
            format!("Suma els euros i els cèntims: {line}."),
            format!("Suma os euros e os céntimos: {line}."),
        )
    };
    let mut cands = vec![total - 100];
    if k == 2 {
        cands.push((ps[0] - ps[1]).abs());
    }
    money_q(rng, choice, prompt, expr, total, cands, expl)
}

fn money_changeq<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let note = [
        500,
        *[500, 1000].choose(rng).unwrap(),
        *[1000, 2000, 5000].choose(rng).unwrap(),
    ][t];
    let p = price(rng, t, note / 5, note - 15);
    let change = note - p;
    let expr = format!("{} − {} = ?", eur(note), eur(p));
    let (nt, pt) = (eur(note), eur(p));
    let nn = format!("{} €", note / 100);
    let prompt = l5(
        format!("You pay with a {nn} note for something that costs {pt}. How much change do you get?"),
        format!("Pagas con un billete de {nn} algo que cuesta {pt}. ¿Cuánto te devuelven?"),
        format!("{pt} balio duen zerbait {nn}-ko billete batekin ordaintzen duzu. Zenbat itzuliko dizute?"),
        format!("Pagues amb un bitllet de {nn} una cosa que costa {pt}. Quant et tornen?"),
        format!("Pagas cun billete de {nn} algo que custa {pt}. Canto che devolven?"),
    );
    // Count on to the next euro, then to the note.
    let up = (100 - p % 100) % 100;
    let next = p + up;
    let line = if up > 0 && next < note {
        format!(
            "{pt} + {} = {}; {} + {} = {nt}; {} + {} = {}",
            eur(up),
            eur(next),
            eur(next),
            eur(note - next),
            eur(up),
            eur(note - next),
            eur(change)
        )
    } else {
        format!("{nt} − {pt} = {}", eur(change))
    };
    let expl = l5(
        format!("Count on from the price to the note: {line}."),
        format!("Cuenta desde el precio hasta el billete: {line}."),
        format!("Zenbatu preziotik billetera: {line}."),
        format!("Compta des del preu fins al bitllet: {line}."),
        format!("Conta desde o prezo ata o billete: {line}."),
    );
    // Forgot to take the borrowed euro: 5.00 − 3.65 → 2.35.
    let no_borrow = (note / 100 - p / 100) * 100 + (100 - p % 100) % 100;
    let cands = vec![no_borrow, note + p, change + 100, change - 10];
    money_q(rng, choice, prompt, expr, change, cands, expl)
}

fn money_how_many<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let coin = *[10, 20, 50, 200].choose(rng).unwrap();
    let k = rng.gen_range(3..=if coin == 200 { 9 } else { 12 });
    let total = coin * k;
    let expr = format!("{} ÷ {} = ?", eur(total), eur(coin));
    let tt = eur(total);
    let prompt = if coin >= 100 {
        let e = coin / 100;
        l5(
            format!("How many {e}-euro coins make {tt}?"),
            format!("¿Cuántas monedas de {e} euros hacen {tt}?"),
            format!("Zenbat {e} euroko txanpon behar dira {tt} egiteko?"),
            format!("Quantes monedes de {e} euros fan {tt}?"),
            format!("Cantas moedas de {e} euros fan {tt}?"),
        )
    } else {
        l5(
            format!("How many {coin}-cent coins make {tt}?"),
            format!("¿Cuántas monedas de {coin} céntimos hacen {tt}?"),
            format!("Zenbat {coin} zentimoko txanpon behar dira {tt} egiteko?"),
            format!("Quantes monedes de {coin} cèntims fan {tt}?"),
            format!("Cantas moedas de {coin} céntimos fan {tt}?"),
        )
    };
    let line = format!("{tt} = {total} c; {total} ÷ {coin} = {k}");
    let expl = l5(
        format!("Work in cents: {line} coins."),
        format!("Trabaja en céntimos: {line} monedas."),
        format!("Egin lan zentimotan: {line} txanpon."),
        format!("Treballa en cèntims: {line} monedes."),
        format!("Traballa en céntimos: {line} moedas."),
    );
    if choice {
        let cands: Vec<String> = [k + 1, k - 1, k * 10, k + 2, k * 2]
            .iter()
            .filter(|v| **v > 0)
            .map(|v| v.to_string())
            .collect();
        let choices = ranked_choices(rng, &k.to_string(), cands);
        choice_q(prompt, expr, choices, k.to_string(), Some(expl))
    } else {
        typed(Input::Integer, prompt, expr, k.to_string(), Some(expl))
    }
}

// ------------------------------------------------------------------ time_clock

/// Minutes past 12 o'clock (0..720) as `h:mm`.
fn hm(m: i64) -> String {
    time_str(m)
}

/// A duration as written in expressions: `25 min`, `1 h`, `1 h 35 min`.
pub(crate) fn dur(m: i64) -> String {
    match (m / 60, m % 60) {
        (0, mm) => format!("{mm} min"),
        (h, 0) => format!("{h} h"),
        (h, mm) => format!("{h} h {mm} min"),
    }
}

/// A duration in words, per language.
fn dur_words(m: i64) -> L10n {
    let (h, mm) = (m / 60, m % 60);
    let hours = |h: i64| {
        if h == 1 {
            tr("1 hour", "1 hora", "ordu 1", "1 hora", "1 hora")
        } else {
            tr(
                format!("{h} hours"),
                format!("{h} horas"),
                format!("{h} ordu"),
                format!("{h} hores"),
                format!("{h} horas"),
            )
        }
    };
    let mins = |m: i64| {
        tr(
            format!("{m} minutes"),
            format!("{m} minutos"),
            format!("{m} minutu"),
            format!("{m} minuts"),
            format!("{m} minutos"),
        )
    };
    match (h, mm) {
        (0, m) => mins(m),
        (h, 0) => hours(h),
        (h, m) => {
            let (a, b) = (hours(h), mins(m));
            l5(
                format!("{} and {}", a.en, b.en),
                format!("{} y {}", a.es, b.es),
                format!("{} eta {}", a.eu, b.eu),
                format!("{} i {}", a.ca, b.ca),
                format!("{} e {}", a.gl, b.gl),
            )
        }
    }
}

/// The clock of `m` minutes past 12.
pub(crate) fn clock(m: i64) -> Figure {
    let m = m.rem_euclid(720);
    let h = m / 60;
    Figure::Clock {
        hour: if h == 0 { 12 } else { h },
        minute: m % 60,
    }
}

fn read_prompt() -> L10n {
    tr(
        "What time does the clock show?",
        "¿Qué hora marca el reloj?",
        "Zer ordu adierazten du erlojuak?",
        "Quina hora marca el rellotge?",
        "Que hora marca o reloxo?",
    )
}

/// First letter upper case.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// "son las 3:40" / "es la 1:40" (es), "són les" / "és la" (ca), "son as" / "é a" (gl).
fn son(hour: i64, t: &str) -> [String; 3] {
    if hour == 1 {
        [
            format!("es la {t}"),
            format!("és la {t}"),
            format!("é a {t}"),
        ]
    } else {
        [
            format!("son las {t}"),
            format!("són les {t}"),
            format!("son as {t}"),
        ]
    }
}

/// How to read the hands of `m` minutes past 12.
fn read_expl(m: i64) -> L10n {
    let (h, mm) = (m / 60, m % 60);
    let hour = if h == 0 { 12 } else { h };
    let next = hour % 12 + 1;
    let at = mm / 5;
    let marks = mm % 5;
    let mark_num = if at == 0 { 12 } else { at };
    let t = hm(m);
    let [es_t, ca_t, gl_t] = son(hour, &t);
    let short = if mm == 0 {
        l5(
            format!("The short hand points at {hour}"),
            format!("La aguja corta señala el {hour}"),
            format!("Orratz laburrak {hour}a seinalatzen du"),
            format!("L’agulla curta assenyala el {hour}"),
            format!("A agulla curta sinala o {hour}"),
        )
    } else {
        l5(
            format!("The short hand is between {hour} and {next}"),
            format!("La aguja corta está entre el {hour} y el {next}"),
            format!("Orratz laburra {hour}aren eta {next}aren artean dago"),
            format!("L’agulla curta és entre el {hour} i el {next}"),
            format!("A agulla curta está entre o {hour} e o {next}"),
        )
    };
    let long = match (mm, marks) {
        (0, _) => l5(
            format!("the long hand points at 12: it is {t} ({hour} o’clock)"),
            format!("la aguja larga señala el 12: {es_t} en punto"),
            format!("orratz luzeak 12a seinalatzen du: {t} dira, puntuan"),
            format!("l’agulla llarga assenyala el 12: {ca_t} en punt"),
            format!("a agulla longa sinala o 12: {gl_t} en punto"),
        ),
        (_, 0) => l5(
            format!("the long hand points at {at}: {at} × 5 = {mm} minutes. It is {t}"),
            format!("la aguja larga señala el {at}: {at} × 5 = {mm} minutos. {}", cap(&es_t)),
            format!("orratz luzeak {at}a seinalatzen du: {at} × 5 = {mm} minutu. {t} dira"),
            format!("l’agulla llarga assenyala el {at}: {at} × 5 = {mm} minuts. {}", cap(&ca_t)),
            format!("a agulla longa sinala o {at}: {at} × 5 = {mm} minutos. {}", cap(&gl_t)),
        ),
        (_, k) if at == 0 => l5(
            format!("the long hand is {k} small marks after 12: {mm} minutes. It is {t}"),
            format!("la aguja larga está {k} marcas después del 12: {mm} minutos. {}", cap(&es_t)),
            format!("orratz luzea 12aren ondoren {k} markatara dago: {mm} minutu. {t} dira"),
            format!("l’agulla llarga és {k} marques després del 12: {mm} minuts. {}", cap(&ca_t)),
            format!("a agulla longa está {k} marcas despois do 12: {mm} minutos. {}", cap(&gl_t)),
        ),
        (_, k) => l5(
            format!("the long hand is {k} small marks after {mark_num}: {at} × 5 + {k} = {mm} minutes. It is {t}"),
            format!("la aguja larga está {k} marcas después del {mark_num}: {at} × 5 + {k} = {mm} minutos. {}", cap(&es_t)),
            format!("orratz luzea {mark_num}aren ondoren {k} markatara dago: {at} × 5 + {k} = {mm} minutu. {t} dira"),
            format!("l’agulla llarga és {k} marques després del {mark_num}: {at} × 5 + {k} = {mm} minuts. {}", cap(&ca_t)),
            format!("a agulla longa está {k} marcas despois do {mark_num}: {at} × 5 + {k} = {mm} minutos. {}", cap(&gl_t)),
        ),
    };
    l5(
        format!("{}; {}.", short.en, long.en),
        format!("{}; {}.", short.es, long.es),
        format!("{}; {}.", short.eu, long.eu),
        format!("{}; {}.", short.ca, long.ca),
        format!("{}; {}.", short.gl, long.gl),
    )
}

/// Wrong readings of the clock at `m`: (hands swapped, hour rounded up, minutes read as the
/// number the long hand points at).
pub(crate) fn wrong_readings(m: i64) -> Vec<i64> {
    let (h, mm) = (m / 60, m % 60);
    let mut out = Vec::new();
    // Hands swapped: the hour from the long hand, the minutes from the short hand's number.
    if mm % 5 == 0 {
        let hh = if mm == 0 { 12 } else { mm / 5 };
        let hour = if h == 0 { 12 } else { h };
        out.push((hh % 12) * 60 + (hour * 5) % 60);
    }
    // The hour of the number the short hand is nearest to (past half past).
    if mm >= 30 {
        out.push(((h + 1) % 12) * 60 + mm);
    }
    // The long hand's number read as minutes (3:40 → 3:08).
    if mm % 5 == 0 && mm >= 10 {
        out.push(h * 60 + mm / 5);
    }
    out.push(h * 60 + (60 - mm) % 60);
    out.push(((h + 11) % 12) * 60 + mm);
    // Fallbacks (o’clock times give few of the above): an hour later, half an hour off.
    out.push(((h + 1) % 12) * 60 + mm);
    out.push(h * 60 + (mm + 30) % 60);
    out
}

/// `time_clock`: read the clock, times later/earlier, durations.
pub(super) fn time_clock<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let form = match t {
        0 => [0, 0, 1].choose(rng).copied().unwrap(),
        1 => rng.gen_range(0..3),
        _ => rng.gen_range(0..4),
    };
    match form {
        0 => time_read(rng, t, choice),
        1 => time_shift(rng, t, true),
        2 => time_shift(rng, t, false),
        _ => time_duration(rng),
    }
}

fn time_read<R: Rng + ?Sized>(rng: &mut R, t: usize, choice: bool) -> Question {
    let step = if t == 2 { 1 } else { 5 };
    let m = loop {
        let m = rng.gen_range(0..720) / step * step;
        // Tier 0: whole, half and quarter hours first, then any 5 minutes.
        if t == 0 && m % 15 != 0 && rng.gen_bool(0.5) {
            continue;
        }
        if t == 2 && m % 5 == 0 {
            continue;
        }
        break m;
    };
    let ans = hm(m);
    let expl = read_expl(m);
    if choice {
        let cands: Vec<String> = wrong_readings(m).into_iter().map(hm).collect();
        let choices = ranked_choices(rng, &ans, cands);
        choice_q(read_prompt(), "?".into(), choices, ans, Some(expl))
    } else {
        typed(Input::Time, read_prompt(), "?".into(), ans, Some(expl))
    }
    .with_figure(clock(m))
}

/// Explanation steps for `start ± d` (bridging through the whole hour).
fn shift_line(start: i64, d: i64, later: bool) -> String {
    let mut parts = Vec::new();
    let mut cur = start;
    let (h, mm) = (d / 60, d % 60);
    let sign = if later { "+" } else { MINUS };
    if h > 0 {
        let next = if later { cur + h * 60 } else { cur - h * 60 };
        parts.push(format!("{} {sign} {h} h = {}", hm(cur), hm(next)));
        cur = next;
    }
    if mm > 0 {
        let to_hour = if later {
            (60 - cur.rem_euclid(60)) % 60
        } else {
            cur.rem_euclid(60)
        };
        if to_hour > 0 && to_hour < mm {
            let mid = if later { cur + to_hour } else { cur - to_hour };
            parts.push(format!("{} {sign} {to_hour} min = {}", hm(cur), hm(mid)));
            let rest = mm - to_hour;
            let end = if later { mid + rest } else { mid - rest };
            parts.push(format!("{} {sign} {rest} min = {}", hm(mid), hm(end)));
        } else {
            let end = if later { cur + mm } else { cur - mm };
            parts.push(format!("{} {sign} {mm} min = {}", hm(cur), hm(end)));
        }
    }
    parts.join("; ")
}

fn time_shift<R: Rng + ?Sized>(rng: &mut R, t: usize, later: bool) -> Question {
    let start = rng.gen_range(0..144) * 5;
    let d = match t {
        0 => *[15, 30, 45, 60].choose(rng).unwrap(),
        1 => rng.gen_range(2..12) * 5,
        _ => rng.gen_range(13..36) * 5,
    };
    let end = if later { start + d } else { start - d };
    let ans = hm(end);
    let line = shift_line(start, d, later);
    let expl = l5(
        format!("Go to the whole hour first: {line}."),
        format!("Ve primero a la hora en punto: {line}."),
        format!("Joan lehenik ordu puntura: {line}."),
        format!("Ves primer a l’hora en punt: {line}."),
        format!("Vai primeiro á hora en punto: {line}."),
    );
    let dw = dur_words(d);
    let sign = if later { "+" } else { MINUS };
    // With the clock (tiers 1–2, minutes only) or written out.
    let with_clock = t >= 1 && d < 60 && rng.gen_bool(0.5);
    if with_clock {
        let prompt = if later {
            l5(
                format!(
                    "The clock shows the time now. What time will it be in {}?",
                    dw.en
                ),
                format!(
                    "El reloj marca la hora actual. ¿Qué hora será dentro de {}?",
                    dw.es
                ),
                format!(
                    "Erlojuak oraingo ordua adierazten du. Zer ordu izango da {} barru?",
                    dw.eu
                ),
                format!(
                    "El rellotge marca l’hora actual. Quina hora serà d’aquí a {}?",
                    dw.ca
                ),
                format!(
                    "O reloxo marca a hora actual. Que hora será dentro de {}?",
                    dw.gl
                ),
            )
        } else {
            l5(
                format!(
                    "The clock shows the time now. What time was it {} ago?",
                    dw.en
                ),
                format!(
                    "El reloj marca la hora actual. ¿Qué hora era hace {}?",
                    dw.es
                ),
                format!(
                    "Erlojuak oraingo ordua adierazten du. Zer ordu zen duela {}?",
                    dw.eu
                ),
                format!(
                    "El rellotge marca l’hora actual. Quina hora era fa {}?",
                    dw.ca
                ),
                format!("O reloxo marca a hora actual. Que hora era hai {}?", dw.gl),
            )
        };
        let expr = format!("{sign} {} = ?", dur(d));
        return typed(Input::Time, prompt, expr, ans, Some(expl)).with_figure(clock(start));
    }
    let s = hm(start);
    let prompt = if later {
        l5(
            format!("Now: {s}. What time will it be in {}?", dw.en),
            format!("Ahora: {s}. ¿Qué hora será dentro de {}?", dw.es),
            format!("Orain: {s}. Zer ordu izango da {} barru?", dw.eu),
            format!("Ara: {s}. Quina hora serà d’aquí a {}?", dw.ca),
            format!("Agora: {s}. Que hora será dentro de {}?", dw.gl),
        )
    } else {
        l5(
            format!("Now: {s}. What time was it {} ago?", dw.en),
            format!("Ahora: {s}. ¿Qué hora era hace {}?", dw.es),
            format!("Orain: {s}. Zer ordu zen duela {}?", dw.eu),
            format!("Ara: {s}. Quina hora era fa {}?", dw.ca),
            format!("Agora: {s}. Que hora era hai {}?", dw.gl),
        )
    };
    let expr = format!("{s} {sign} {} = ?", dur(d));
    typed(Input::Time, prompt, expr, ans, Some(expl))
}

fn time_duration<R: Rng + ?Sized>(rng: &mut R) -> Question {
    // Never past 12 o'clock: start and end within 1:00–11:55.
    let (a, b) = loop {
        let a = rng.gen_range(12..130) * 5;
        let d = rng.gen_range(5..40) * 5;
        if a + d < 720 && a % 60 != 0 && d % 60 != 0 {
            break (a, a + d);
        }
    };
    let d = b - a;
    let (sa, sb) = (hm(a), hm(b));
    let prompt = l5(
        format!("How many minutes are there between {sa} and {sb}?"),
        format!("¿Cuántos minutos hay entre {sa} y {sb}?"),
        format!("Zenbat minutu daude {sa} eta {sb} artean?"),
        format!("Quants minuts hi ha entre {sa} i {sb}?"),
        format!("Cantos minutos hai entre {sa} e {sb}?"),
    );
    // Bridge through the whole hours: to the next hour, whole hours, the rest.
    let first = (60 - a % 60) % 60;
    let line = if a / 60 == b / 60 {
        format!("{sb} {MINUS} {sa}: {} {MINUS} {} = {d}", b % 60, a % 60)
    } else {
        let mut parts = vec![format!("{sa} → {}: {first} min", hm(a + first))];
        let whole = (b / 60 - (a + first) / 60) * 60;
        if whole > 0 {
            parts.push(format!(
                "{} → {}: {whole} min",
                hm(a + first),
                hm(a + first + whole)
            ));
        }
        let rest = b % 60;
        if rest > 0 {
            parts.push(format!("{} → {sb}: {rest} min", hm(b - rest)));
        }
        let nums: Vec<String> = [first, whole, rest]
            .iter()
            .filter(|v| **v > 0)
            .map(|v| v.to_string())
            .collect();
        format!("{}; {} = {d}", parts.join("; "), nums.join(" + "))
    };
    let expl = l5(
        format!("Count on through the whole hours: {line} minutes."),
        format!("Cuenta pasando por las horas en punto: {line} minutos."),
        format!("Zenbatu ordu puntuetatik pasatuz: {line} minutu."),
        format!("Compta passant per les hores en punt: {line} minuts."),
        format!("Conta pasando polas horas en punto: {line} minutos."),
    );
    let expr = format!("{sa} → {sb} = ? min");
    typed(Input::Integer, prompt, expr, d.to_string(), Some(expl))
}

// ------------------------------------------------------------------ measurement_units

/// A unit: its symbol, its quantity (0 length, 1 mass, 2 volume, 3 time) and its size in the
/// quantity's base unit (mm, g, ml, min).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Unit {
    pub sym: &'static str,
    pub q: u8,
    pub base: i64,
}

pub(crate) const UNITS: [Unit; 10] = [
    Unit {
        sym: "mm",
        q: 0,
        base: 1,
    },
    Unit {
        sym: "cm",
        q: 0,
        base: 10,
    },
    Unit {
        sym: "m",
        q: 0,
        base: 1000,
    },
    Unit {
        sym: "km",
        q: 0,
        base: 1_000_000,
    },
    Unit {
        sym: "g",
        q: 1,
        base: 1,
    },
    Unit {
        sym: "kg",
        q: 1,
        base: 1000,
    },
    Unit {
        sym: "ml",
        q: 2,
        base: 1,
    },
    Unit {
        sym: "l",
        q: 2,
        base: 1000,
    },
    Unit {
        sym: "min",
        q: 3,
        base: 1,
    },
    Unit {
        sym: "h",
        q: 3,
        base: 60,
    },
];

pub(crate) fn unit(sym: &str) -> Unit {
    *UNITS.iter().find(|u| u.sym == sym).unwrap()
}

/// `v` base units written in unit `u` (exact decimal; callers pick values that terminate).
pub(crate) fn in_unit(v: i64, u: Unit) -> String {
    decimal_str(v, u.base).unwrap_or_else(|| format!("{v}/{}", u.base))
}

/// `v` base units as an amount `3.5 m`.
pub(crate) fn qty(v: i64, u: Unit) -> String {
    format!("{} {}", in_unit(v, u), u.sym)
}

/// The conversion pairs (big, small) taught here.
const PAIRS: [(&str, &str); 7] = [
    ("cm", "mm"),
    ("m", "cm"),
    ("km", "m"),
    ("m", "mm"),
    ("kg", "g"),
    ("l", "ml"),
    ("h", "min"),
];

fn convert_prompt() -> L10n {
    tr(
        "Convert the measurement.",
        "Convierte la medida.",
        "Bihurtu neurria.",
        "Converteix la mesura.",
        "Converte a medida.",
    )
}

/// "1 m = 100 cm, so …" line.
fn factor_line(big: Unit, small: Unit) -> String {
    format!("1 {} = {} {}", big.sym, big.base / small.base, small.sym)
}

/// A conversion of `v` base units from `from` to `to`.
fn conversion_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    v: i64,
    from: Unit,
    to: Unit,
) -> Question {
    let expr = format!("{} = ? {}", qty(v, from), to.sym);
    let ans = in_unit(v, to);
    let (big, small) = if from.base > to.base {
        (from, to)
    } else {
        (to, from)
    };
    let f = big.base / small.base;
    let fl = factor_line(big, small);
    let calc = if from.base > to.base {
        format!("{} × {f} = {ans}", in_unit(v, from))
    } else {
        format!("{} ÷ {f} = {ans}", in_unit(v, from))
    };
    let expl = l5(
        format!("{fl}, so {calc} {}.", to.sym),
        format!("{fl}, así que {calc} {}.", to.sym),
        format!("{fl}; beraz, {calc} {}.", to.sym),
        format!("{fl}, així que {calc} {}.", to.sym),
        format!("{fl}, así que {calc} {}.", to.sym),
    );
    if choice {
        // The wrong factor (10, 100, 1000 or 100 for hours) and the wrong way.
        let x = |num: i64, den: i64| decimal_str(num, den);
        let mut cands = Vec::new();
        let val_from = (v, from.base); // value in `from` = v / from.base
                                       // wrong way: value_from ÷ f (when × was needed) or × f.
        if from.base > to.base {
            cands.push(x(val_from.0, val_from.1 * f));
        } else {
            cands.push(x(val_from.0 * f, val_from.1));
        }
        for g in [10, 100, 1000] {
            if g != f {
                if from.base > to.base {
                    cands.push(x(val_from.0 * g, val_from.1));
                } else {
                    cands.push(x(val_from.0, val_from.1 * g));
                }
            }
        }
        cands.push(x(v * 10, to.base));
        cands.push(x(v, to.base * 10));
        let cands: Vec<String> = cands.into_iter().flatten().collect();
        let choices = ranked_choices(rng, &ans, cands);
        choice_q(convert_prompt(), expr, choices, ans, Some(expl))
    } else {
        typed(Input::Decimal, convert_prompt(), expr, ans, Some(expl))
    }
}

/// `measurement_units`: conversions, mixed units, which is the biggest.
pub(super) fn measurement_units<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let (bs, ss) = *PAIRS.choose(rng).unwrap();
    let (big, small) = (unit(bs), unit(ss));
    let f = big.base / small.base;
    match t {
        0 => {
            // A whole number of the big unit into the small one.
            let k = rng.gen_range(2..=9);
            conversion_q(rng, choice, k * big.base, big, small)
        }
        1 => {
            if rng.gen_bool(0.5) {
                // Small → big with a decimal answer (hours: quarter and half hours, tenths).
                let v = if big.sym == "h" {
                    *[30, 45, 90, 150, 75, 15, 36, 48, 105].choose(rng).unwrap()
                } else {
                    let k = rng.gen_range(1..=49) * f / 10;
                    let k = if k % f == 0 { k + f / 2 } else { k };
                    k * small.base
                };
                conversion_q(rng, choice, v, small, big)
            } else {
                // A decimal of the big unit into the small one.
                let v = if big.sym == "h" {
                    *[90, 150, 30, 45, 210].choose(rng).unwrap()
                } else {
                    let tenths = loop {
                        let k = rng.gen_range(11..=95);
                        if k % 10 != 0 {
                            break k;
                        }
                    };
                    tenths * big.base / 10
                };
                conversion_q(rng, choice, v, big, small)
            }
        }
        _ => match rng.gen_range(0..4) {
            0 if choice => biggest_q(rng),
            0 | 1 => mixed_q(rng),
            _ => {
                // Two-step factors (mm ↔ m) and 2–3 decimal places.
                let (big, small) = *[("m", "mm"), ("kg", "g"), ("l", "ml"), ("km", "m")]
                    .choose(rng)
                    .unwrap();
                let (big, small) = (unit(big), unit(small));
                let v = rng.gen_range(1..=999) * big.base / 100;
                let v = if v % big.base == 0 {
                    v + big.base / 4
                } else {
                    v
                };
                if rng.gen_bool(0.5) {
                    conversion_q(rng, choice, v, small, big)
                } else {
                    conversion_q(rng, choice, v, big, small)
                }
            }
        },
    }
}

/// `2 h 15 min = ? min`, `1.2 kg + 350 g = ? g`, `2 m − 35 cm = ? cm`.
fn mixed_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    match rng.gen_range(0..3) {
        0 => {
            let (h, m) = (rng.gen_range(1..=4), rng.gen_range(1..=11) * 5);
            let total = h * 60 + m;
            let line = format!("{h} h = {} min; {} + {m} = {total}", h * 60, h * 60);
            let expl = l5(
                format!("1 h = 60 min, so {line} min."),
                format!("1 h = 60 min, así que {line} min."),
                format!("1 h = 60 min; beraz, {line} min."),
                format!("1 h = 60 min, així que {line} min."),
                format!("1 h = 60 min, así que {line} min."),
            );
            typed(
                Input::Decimal,
                convert_prompt(),
                format!("{h} h {m} min = ? min"),
                total.to_string(),
                Some(expl),
            )
        }
        k => {
            let add = k == 1;
            let (big, small) = *[("kg", "g"), ("m", "cm"), ("l", "ml"), ("km", "m")]
                .choose(rng)
                .unwrap();
            let (big, small) = (unit(big), unit(small));
            let f = big.base / small.base;
            // a in the big unit (tenths), b in the small unit (less than one big unit).
            let a = rng.gen_range(11..=49) * big.base / 10;
            let b = rng.gen_range(1..=f / 5 - 1) * 5 * small.base;
            let b = if b % (big.base / 10) == 0 {
                b + 5 * small.base
            } else {
                b
            };
            let res = if add { a + b } else { a - b };
            let (sa, sb) = (in_unit(a, small), in_unit(b, small));
            let sign = if add { "+" } else { MINUS };
            let expr = format!("{} {sign} {} = ? {}", qty(a, big), qty(b, small), small.sym);
            let fl = factor_line(big, small);
            let line = format!(
                "{} = {sa} {}; {sa} {sign} {sb} = {}",
                qty(a, big),
                small.sym,
                in_unit(res, small)
            );
            let s = small.sym;
            let expl = l5(
                format!("Write both in {s} first ({fl}): {line} {s}."),
                format!("Escribe las dos en {s} primero ({fl}): {line} {s}."),
                format!("Idatzi biak {s}-tan lehenik ({fl}): {line} {s}."),
                format!("Escriu-les totes dues en {s} primer ({fl}): {line} {s}."),
                format!("Escribe as dúas en {s} primeiro ({fl}): {line} {s}."),
            );
            let prompt = if add {
                l5(
                    format!("Add the two amounts. Write the answer in {s}."),
                    format!("Suma las dos cantidades. Escribe el resultado en {s}."),
                    format!("Batu bi kantitateak. Idatzi emaitza {s}-tan."),
                    format!("Suma les dues quantitats. Escriu el resultat en {s}."),
                    format!("Suma as dúas cantidades. Escribe o resultado en {s}."),
                )
            } else {
                l5(
                    format!("Subtract. Write the answer in {s}."),
                    format!("Resta. Escribe el resultado en {s}."),
                    format!("Kendu. Idatzi emaitza {s}-tan."),
                    format!("Resta. Escriu el resultat en {s}."),
                    format!("Resta. Escribe o resultado en {s}."),
                )
            };
            typed(
                Input::Decimal,
                prompt,
                expr,
                in_unit(res, small),
                Some(expl),
            )
        }
    }
}

/// "Which is the longest / shortest / heaviest / lightest?" with mixed units.
fn biggest_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let mass = rng.gen_bool(0.4);
    let most = rng.gen_bool(0.5);
    let units: &[&str] = if mass {
        &["g", "kg"]
    } else {
        &["mm", "cm", "m"]
    };
    // Values close together (within a factor of 2), all different, in base units.
    let centre: i64 = if mass {
        rng.gen_range(8..=30) * 100
    } else {
        rng.gen_range(6..=25) * 100
    };
    let mut vals: Vec<(i64, Unit)> = Vec::new();
    let mut tries = 0;
    while vals.len() < 4 && tries < 1000 {
        tries += 1;
        let u = unit(units.choose(rng).unwrap());
        let v = rng.gen_range(centre / 2..=centre * 3 / 2);
        // Readable: at most 2 decimals in the unit, whole in mm/g.
        let step = (u.base / 100)
            .max(1)
            .max(if u.sym == "cm" { 10 } else { 1 });
        let v = v / step * step;
        if v <= 0 || vals.iter().any(|(w, _)| (*w - v).abs() < centre / 20) {
            continue;
        }
        if decimal_str(v, u.base).is_none_or(|s| s.split('.').nth(1).is_some_and(|d| d.len() > 2)) {
            continue;
        }
        vals.push((v, u));
    }
    // At least two different units.
    if vals.iter().all(|(_, u)| *u == vals[0].1) {
        let (v, _) = vals[0];
        let other = unit(units.iter().find(|s| unit(s) != vals[0].1).unwrap());
        let step = (other.base / 100).max(1);
        vals[0] = (v / step * step, other);
    }
    let texts: Vec<String> = vals.iter().map(|(v, u)| qty(*v, *u)).collect();
    let best = if most {
        vals.iter().enumerate().max_by_key(|(_, (v, _))| *v)
    } else {
        vals.iter().enumerate().min_by_key(|(_, (v, _))| *v)
    }
    .map(|(k, _)| k)
    .unwrap();
    let ans = texts[best].clone();
    let b = units[0];
    let lines: Vec<String> = vals
        .iter()
        .map(|(v, u)| format!("{} = {} {b}", qty(*v, *u), in_unit(*v, unit(b))))
        .collect();
    let lines = lines.join("; ");
    let prompt = match (mass, most) {
        (false, true) => tr(
            "Which is the longest?",
            "¿Cuál es la longitud mayor?",
            "Zein da luzerarik handiena?",
            "Quina és la longitud més gran?",
            "Cal é a lonxitude maior?",
        ),
        (false, false) => tr(
            "Which is the shortest?",
            "¿Cuál es la longitud menor?",
            "Zein da luzerarik txikiena?",
            "Quina és la longitud més petita?",
            "Cal é a lonxitude menor?",
        ),
        (true, true) => tr(
            "Which is the heaviest?",
            "¿Cuál pesa más?",
            "Zeinek pisatzen du gehien?",
            "Quina pesa més?",
            "Cal pesa máis?",
        ),
        (true, false) => tr(
            "Which is the lightest?",
            "¿Cuál pesa menos?",
            "Zeinek pisatzen du gutxien?",
            "Quina pesa menys?",
            "Cal pesa menos?",
        ),
    };
    let expl = l5(
        format!("Write them all in {b}: {lines}. The answer is {ans}."),
        format!("Escríbelas todas en {b}: {lines}. La respuesta es {ans}."),
        format!("Idatzi denak {b}-tan: {lines}. Erantzuna {ans} da."),
        format!("Escriu-les totes en {b}: {lines}. La resposta és {ans}."),
        format!("Escríbeas todas en {b}: {lines}. A resposta é {ans}."),
    );
    let mut choices = texts.clone();
    choices.shuffle(rng);
    choice_q(prompt, texts.join(", "), choices, ans, Some(expl))
}

// ------------------------------------------------------------------ sequences

/// `a(n) = dn + c` as written: `3n + 2`, `n − 4`, `−2n + 20`, `3n`.
pub(crate) fn rule(d: i64, c: i64) -> String {
    let lead = match d {
        1 => "n".to_string(),
        -1 => format!("{MINUS}n"),
        _ => format!("{}n", int(d)),
    };
    match c {
        0 => lead,
        c if c > 0 => format!("{lead} + {c}"),
        c => format!("{lead} {MINUS} {}", -c),
    }
}

fn terms(v: &[i64]) -> String {
    v.iter().map(|x| int(*x)).collect::<Vec<_>>().join(", ")
}

fn next_prompt() -> L10n {
    tr(
        "What is the next term of the sequence?",
        "¿Cuál es el siguiente término de la sucesión?",
        "Zein da segidaren hurrengo gaia?",
        "Quin és el terme següent de la successió?",
        "Cal é o seguinte termo da sucesión?",
    )
}

fn int_q<R: Rng + ?Sized>(
    rng: &mut R,
    choice: bool,
    prompt: L10n,
    expr: String,
    ans: i64,
    cands: Vec<i64>,
    expl: L10n,
) -> Question {
    if choice {
        let mut cs: Vec<String> = cands.iter().map(|c| int(*c)).collect();
        cs.extend([ans + 1, ans - 1, ans + 2, ans - 2].iter().map(|c| int(*c)));
        let choices = ranked_choices(rng, &ans.to_string(), cs);
        let a = ans.to_string().replace('-', MINUS);
        choice_q(prompt, expr, choices, a, Some(expl))
    } else {
        typed(Input::Integer, prompt, expr, ans.to_string(), Some(expl))
    }
}

/// "The difference is +4 (7 − 3)" in every language.
fn diff_text(a: i64, b: i64) -> L10n {
    let d = b - a;
    let ds = if d > 0 { format!("+{d}") } else { int(d) };
    let calc = format!(
        "{} {MINUS} {} = {}",
        int(b),
        crate::generators::par(a),
        int(d)
    );
    l5(
        format!("The terms go up by the same amount each time: {calc}, so the difference is {ds}"),
        format!("Los términos cambian siempre lo mismo: {calc}, así que la diferencia es {ds}"),
        format!("Gaiak beti kantitate berean aldatzen dira: {calc}; beraz, diferentzia {ds} da"),
        format!("Els termes canvien sempre el mateix: {calc}, així que la diferència és {ds}"),
        format!("Os termos cambian sempre o mesmo: {calc}, así que a diferenza é {ds}"),
    )
}

/// `sequences`: next/missing term, geometric next term, n-th term, which term, the rule.
pub(super) fn sequences<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let form = match t {
        0 => rng.gen_range(0..2),
        1 => [0, 1, 2, 3, 3, 5].choose(rng).copied().unwrap(),
        _ => [0, 2, 3, 4, 5, 5].choose(rng).copied().unwrap(),
    };
    match form {
        0 | 1 => {
            // Arithmetic: next (form 0) or missing (form 1) term.
            let (start, d) = match t {
                0 => (rng.gen_range(1..=20), rng.gen_range(2..=9)),
                1 => {
                    let d = *[-9, -7, -5, -4, -3, 3, 4, 6, 7, 8, 11].choose(rng).unwrap();
                    (
                        if d < 0 {
                            rng.gen_range(40..=90)
                        } else {
                            rng.gen_range(1..=30)
                        },
                        d,
                    )
                }
                _ => (
                    rng.gen_range(-10..=15),
                    *[-6, -5, -4, -3, -2, 3, 5, 12, 15].choose(rng).unwrap(),
                ),
            };
            let v: Vec<i64> = (0..5).map(|k| start + d * k).collect();
            if form == 0 {
                let ans = start + d * 5;
                let shown = terms(&v);
                let dt = diff_text(v[0], v[1]);
                let last = int(v[4]);
                let step = if d > 0 {
                    format!("+ {d}")
                } else {
                    format!("{MINUS} {}", -d)
                };
                let line = format!("{last} {step} = {}", int(ans));
                let expl = l5(
                    format!("{}; {line}.", dt.en),
                    format!("{}; {line}.", dt.es),
                    format!("{}; {line}.", dt.eu),
                    format!("{}; {line}.", dt.ca),
                    format!("{}; {line}.", dt.gl),
                );
                let cands = vec![v[4] + 1, v[4] - d, ans + d, v[4] + (v[4] - v[0])];
                int_q(
                    rng,
                    choice,
                    next_prompt(),
                    format!("{shown}, ?"),
                    ans,
                    cands,
                    expl,
                )
            } else {
                let hole = rng.gen_range(1..=3);
                let ans = v[hole];
                let mut parts: Vec<String> = v.iter().map(|x| int(*x)).collect();
                parts[hole] = "?".into();
                let dt = diff_text(
                    v[if hole == 1 { 2 } else { 0 }],
                    v[if hole == 1 { 3 } else { 1 }],
                );
                let prev = int(v[hole - 1]);
                let step = if d > 0 {
                    format!("+ {d}")
                } else {
                    format!("{MINUS} {}", -d)
                };
                let line = format!("{prev} {step} = {}", int(ans));
                let expl = l5(
                    format!("{}; {line}.", dt.en),
                    format!("{}; {line}.", dt.es),
                    format!("{}; {line}.", dt.eu),
                    format!("{}; {line}.", dt.ca),
                    format!("{}; {line}.", dt.gl),
                );
                let prompt = tr(
                    "Which term is missing?",
                    "¿Qué término falta?",
                    "Zein gai falta da?",
                    "Quin terme falta?",
                    "Que termo falta?",
                );
                let cands = vec![v[hole - 1] + 1, v[hole - 1] - d, ans + d];
                int_q(rng, choice, prompt, parts.join(", "), ans, cands, expl)
            }
        }
        2 => {
            // Geometric: × r, or ÷ r with whole terms.
            let r: i64 = *[2, 3, 2, 4, 5, 10].choose(rng).unwrap();
            let up = t == 1 || rng.gen_bool(0.5);
            let k = if up { 4 } else { 3 };
            let v: Vec<i64> = if up {
                let a = rng.gen_range(1..=if r >= 4 { 3 } else { 6 });
                (0..k).map(|j| a * r.pow(j as u32)).collect()
            } else {
                let a = rng.gen_range(1..=if r >= 4 { 3 } else { 9 });
                (0..k).rev().map(|j| a * r.pow(j as u32 + 1)).collect()
            };
            let last = v[k - 1];
            let ans = if up { last * r } else { last / r };
            let op = if up { "×" } else { "÷" };
            let (a, b) = (v[0], v[1]);
            let check = if up {
                format!("{b} = {a} × {r}")
            } else {
                format!("{b} = {a} ÷ {r}")
            };
            let line = format!("{last} {op} {r} = {ans}");
            let expl = if up {
                l5(
                    format!("Each term is multiplied by {r} ({check}); {line}."),
                    format!("Cada término se multiplica por {r} ({check}); {line}."),
                    format!("Gai bakoitza {r}z biderkatzen da ({check}); {line}."),
                    format!("Cada terme es multiplica per {r} ({check}); {line}."),
                    format!("Cada termo multiplícase por {r} ({check}); {line}."),
                )
            } else {
                l5(
                    format!("Each term is divided by {r} ({check}); {line}."),
                    format!("Cada término se divide entre {r} ({check}); {line}."),
                    format!("Gai bakoitza {r}z zatitzen da ({check}); {line}."),
                    format!("Cada terme es divideix entre {r} ({check}); {line}."),
                    format!("Cada termo divídese entre {r} ({check}); {line}."),
                )
            };
            // Adding the first difference instead of multiplying.
            let cands = vec![
                last + (b - a),
                if up { last * (r + 1) } else { last - (a - b) },
                last * r * r,
            ];
            let cands = cands.into_iter().filter(|c| *c > 0).collect();
            int_q(
                rng,
                choice,
                next_prompt(),
                format!("{}, ?", terms(&v)),
                ans,
                cands,
                expl,
            )
        }
        3 => {
            // n-th term value.
            let d = if t == 2 {
                *[-3, -2, 2, 3, 4, 5, 6].choose(rng).unwrap()
            } else {
                rng.gen_range(2..=9)
            };
            let c = rng.gen_range(-5..=12);
            let nn = *[10, 12, 15, 20, 25, 30, 50, 100].choose(rng).unwrap();
            let ans = d * nn + c;
            let r = rule(d, c);
            let prompt = l5(
                format!("The n-th term of a sequence is a(n) = {r}. What is a({nn})?"),
                format!("El término n-ésimo de una sucesión es a(n) = {r}. ¿Cuánto vale a({nn})?"),
                format!("Segida baten n-garren gaia a(n) = {r} da. Zenbat da a({nn})?"),
                format!("El terme n-èsim d’una successió és a(n) = {r}. Quant val a({nn})?"),
                format!("O termo n-ésimo dunha sucesión é a(n) = {r}. Canto vale a({nn})?"),
            );
            let calc = rule_at(d, c, nn);
            let expl = l5(
                format!("Put n = {nn} in the formula: a({nn}) = {calc}."),
                format!("Sustituye n = {nn} en la fórmula: a({nn}) = {calc}."),
                format!("Ordeztu n = {nn} formulan: a({nn}) = {calc}."),
                format!("Substitueix n = {nn} a la fórmula: a({nn}) = {calc}."),
                format!("Substitúe n = {nn} na fórmula: a({nn}) = {calc}."),
            );
            let digits = 10i64.pow(nn.to_string().len() as u32);
            let mut cands = vec![d * (nn - 1) + c, d * (nn + 1) + c];
            if d > 0 {
                cands.push(d * digits + nn + c);
            }
            int_q(
                rng,
                choice,
                prompt,
                format!("a(n) = {r} → a({nn}) = ?"),
                ans,
                cands,
                expl,
            )
        }
        4 => {
            // Which term equals a value.
            let d = rng.gen_range(2..=9);
            let c = rng.gen_range(-6..=10);
            let nn = rng.gen_range(6..=30);
            let val = d * nn + c;
            let r = rule(d, c);
            let prompt = l5(
                format!("For which position n is a(n) = {r} equal to {val}?"),
                format!("¿Para qué posición n es a(n) = {r} igual a {val}?"),
                format!("Zein posiziotarako n da a(n) = {r} berdin {val}?"),
                format!("Per a quina posició n és a(n) = {r} igual a {val}?"),
                format!("Para que posición n é a(n) = {r} igual a {val}?"),
            );
            let lhs = rule(d, 0);
            let mid = if c == 0 {
                String::new()
            } else {
                format!("{lhs} = {} → ", int(val - c))
            };
            let line = format!("{r} = {val} → {mid}n = {} ÷ {d} = {nn}", int(val - c));
            let expl = l5(
                format!("Solve the equation: {line}."),
                format!("Resuelve la ecuación: {line}."),
                format!("Ebatzi ekuazioa: {line}."),
                format!("Resol l’equació: {line}."),
                format!("Resolve a ecuación: {line}."),
            );
            let cands = vec![nn + 1, nn - 1, val / d, (val + c) / d];
            let cands = cands.into_iter().filter(|x| *x > 0).collect();
            int_q(
                rng,
                choice,
                prompt,
                format!("a(n) = {r} = {val} → n = ?"),
                nn,
                cands,
                expl,
            )
        }
        _ => {
            // The rule (always a choice).
            let d = if t == 2 {
                *[-4, -3, -2, 2, 3, 4, 5, 6, 7].choose(rng).unwrap()
            } else {
                rng.gen_range(2..=9)
            };
            let c = if d < 0 {
                rng.gen_range(15..=30)
            } else {
                rng.gen_range(-5..=9)
            };
            let v: Vec<i64> = (1..=4).map(|k| d * k + c).collect();
            let ans = rule(d, c);
            let a1 = v[0];
            let cands = vec![
                rule(a1, d),
                rule(d, a1),
                rule(d, c + d),
                rule(d + 1, c - 1),
                rule(-d, c),
                rule(d, -c),
            ];
            let cands: Vec<String> = cands.into_iter().filter(|s| *s != ans).collect();
            let mut choices = ranked_choices(rng, &ans, cands);
            // ranked_choices writes the answer with U+2212 already; keep the others as built.
            choices.iter_mut().for_each(|c| *c = c.replace('-', MINUS));
            let prompt = tr(
                "Which formula gives the n-th term of the sequence?",
                "¿Qué fórmula da el término n-ésimo de la sucesión?",
                "Zein formulak ematen du segidaren n-garren gaia?",
                "Quina fórmula dona el terme n-èsim de la successió?",
                "Que fórmula dá o termo n-ésimo da sucesión?",
            );
            let dt = diff_text(v[0], v[1]);
            let first = rule_at(d, c, 1);
            let expl = l5(
                format!(
                    "{}, so a(n) = {}n + …; for n = 1: {first}, so a(n) = {ans}.",
                    dt.en,
                    int(d)
                ),
                format!(
                    "{}, así que a(n) = {}n + …; para n = 1: {first}, así que a(n) = {ans}.",
                    dt.es,
                    int(d)
                ),
                format!(
                    "{}; beraz, a(n) = {}n + …; n = 1 denean: {first}; beraz, a(n) = {ans}.",
                    dt.eu,
                    int(d)
                ),
                format!(
                    "{}, així que a(n) = {}n + …; per a n = 1: {first}, així que a(n) = {ans}.",
                    dt.ca,
                    int(d)
                ),
                format!(
                    "{}, así que a(n) = {}n + …; para n = 1: {first}, así que a(n) = {ans}.",
                    dt.gl,
                    int(d)
                ),
            );
            choice_q(
                prompt,
                format!("{} → a(n) = ?", terms(&v)),
                choices,
                ans,
                Some(expl),
            )
        }
    }
}

/// `3 × 10 + 2 = 32` (the rule at n).
fn rule_at(d: i64, c: i64, n: i64) -> String {
    let v = d * n + c;
    let prod = if d == 1 {
        n.to_string()
    } else {
        format!("{} × {n}", int(d))
    };
    match c {
        0 => format!("{prod} = {}", int(v)),
        c if c > 0 => format!("{prod} + {c} = {}", int(v)),
        c => format!("{prod} {MINUS} {} = {}", -c, int(v)),
    }
}

// ------------------------------------------------------------------ transformations

/// A transformation of the plane (docs/API.md "Cycle 26 skills notation").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tf {
    Translate(i64, i64),
    ReflectX,
    ReflectY,
    /// The vertical line x = k.
    LineX(i64),
    /// The horizontal line y = k.
    LineY(i64),
    Rot90Cw,
    Rot90Acw,
    Rot180,
}

impl Tf {
    pub(crate) fn apply(self, (x, y): (i64, i64)) -> (i64, i64) {
        match self {
            Tf::Translate(a, b) => (x + a, y + b),
            Tf::ReflectX => (x, -y),
            Tf::ReflectY => (-x, y),
            Tf::LineX(k) => (2 * k - x, y),
            Tf::LineY(k) => (x, 2 * k - y),
            Tf::Rot90Cw => (y, -x),
            Tf::Rot90Acw => (-y, x),
            Tf::Rot180 => (-x, -y),
        }
    }

    /// The sentence of the prompt (English forms in docs/API.md) for the object `what`
    /// (`A`, `triangle ABC`), per language.
    pub(crate) fn sentence(self, what: &L10n) -> L10n {
        let w = what;
        match self {
            Tf::Translate(a, b) => {
                let units = |n: i64, en: &str| {
                    let n = n.abs();
                    if n == 1 {
                        format!("1 unit {en}")
                    } else {
                        format!("{n} units {en}")
                    }
                };
                let words = |n: i64, pos: [&str; 5], neg: [&str; 5], k: usize| -> String {
                    let m = n.abs();
                    let dir = if n > 0 { pos[k] } else { neg[k] };
                    match k {
                        0 => units(n, dir),
                        1 => format!("{m} {} {dir}", if m == 1 { "unidad" } else { "unidades" }),
                        2 => format!("{m} unitate {dir}"),
                        3 => format!("{m} {} {dir}", if m == 1 { "unitat" } else { "unitats" }),
                        _ => format!("{m} {} {dir}", if m == 1 { "unidade" } else { "unidades" }),
                    }
                };
                let rl = (
                    ["right", "a la derecha", "eskuinera", "a la dreta", "á dereita"],
                    ["left", "a la izquierda", "ezkerrera", "a l’esquerra", "á esquerda"],
                );
                let ud = (
                    ["up", "hacia arriba", "gora", "amunt", "cara arriba"],
                    ["down", "hacia abajo", "behera", "avall", "cara abaixo"],
                );
                let and = ["and", "y", "eta", "i", "e"];
                let part = |k: usize| -> String {
                    let mut v = Vec::new();
                    if a != 0 {
                        v.push(words(a, rl.0, rl.1, k));
                    }
                    if b != 0 {
                        v.push(words(b, ud.0, ud.1, k));
                    }
                    v.join(&format!(" {} ", and[k]))
                };
                l5(
                    format!("Translate {} {}.", w.en, part(0)),
                    format!("Traslada {} {}.", w.es, part(1)),
                    format!("Lekualdatu {} {}.", w.eu, part(2)),
                    format!("Trasllada {} {}.", w.ca, part(3)),
                    format!("Traslada {} {}.", w.gl, part(4)),
                )
            }
            Tf::ReflectX => l5(
                format!("Reflect {} in the x-axis.", w.en),
                format!("Refleja {} respecto del eje x.", w.es),
                format!("Islatu {} x ardatzarekiko.", w.eu),
                format!("Reflecteix {} respecte de l’eix x.", w.ca),
                format!("Reflicte {} respecto do eixe x.", w.gl),
            ),
            Tf::ReflectY => l5(
                format!("Reflect {} in the y-axis.", w.en),
                format!("Refleja {} respecto del eje y.", w.es),
                format!("Islatu {} y ardatzarekiko.", w.eu),
                format!("Reflecteix {} respecte de l’eix y.", w.ca),
                format!("Reflicte {} respecto do eixe y.", w.gl),
            ),
            Tf::LineX(k) | Tf::LineY(k) => {
                let l = format!("{} = {}", if matches!(self, Tf::LineX(_)) { "x" } else { "y" }, int(k));
                l5(
                    format!("Reflect {} in the line {l}.", w.en),
                    format!("Refleja {} respecto de la recta {l}.", w.es),
                    format!("Islatu {} {l} zuzenarekiko.", w.eu),
                    format!("Reflecteix {} respecte de la recta {l}.", w.ca),
                    format!("Reflicte {} respecto da recta {l}.", w.gl),
                )
            }
            Tf::Rot90Cw => l5(
                format!("Rotate {} 90° clockwise about the origin.", w.en),
                format!("Gira {} 90° en el sentido de las agujas del reloj alrededor del origen.", w.es),
                format!("Biratu {} 90° erlojuaren orratzen noranzkoan jatorriaren inguruan.", w.eu),
                format!("Gira {} 90° en el sentit de les agulles del rellotge al voltant de l’origen.", w.ca),
                format!("Xira {} 90° no sentido das agullas do reloxo arredor da orixe.", w.gl),
            ),
            Tf::Rot90Acw => l5(
                format!("Rotate {} 90° anticlockwise about the origin.", w.en),
                format!("Gira {} 90° en sentido contrario a las agujas del reloj alrededor del origen.", w.es),
                format!("Biratu {} 90° erlojuaren orratzen aurkako noranzkoan jatorriaren inguruan.", w.eu),
                format!("Gira {} 90° en sentit contrari a les agulles del rellotge al voltant de l’origen.", w.ca),
                format!("Xira {} 90° en sentido contrario ás agullas do reloxo arredor da orixe.", w.gl),
            ),
            Tf::Rot180 => l5(
                format!("Rotate {} 180° about the origin.", w.en),
                format!("Gira {} 180° alrededor del origen.", w.es),
                format!("Biratu {} 180° jatorriaren inguruan.", w.eu),
                format!("Gira {} 180° al voltant de l’origen.", w.ca),
                format!("Xira {} 180° arredor da orixe.", w.gl),
            ),
        }
    }

    /// The rule as a line of maths for the explanation.
    fn rule_line(self, p: (i64, i64), name: &str) -> L10n {
        let (x, y) = p;
        let (x2, y2) = self.apply(p);
        let img = format!("{name}′({}, {})", int(x2), int(y2));
        let add = |a: i64, b: i64| {
            if b >= 0 {
                format!("{} + {b} = {}", int(a), int(a + b))
            } else {
                format!("{} {MINUS} {} = {}", int(a), -b, int(a + b))
            }
        };
        match self {
            Tf::Translate(a, b) => {
                let xs = if a == 0 {
                    None
                } else {
                    Some(format!("x: {}", add(x, a)))
                };
                let ys = if b == 0 {
                    None
                } else {
                    Some(format!("y: {}", add(y, b)))
                };
                let line = [xs, ys]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join("; ");
                l5(
                    format!("Right/left changes x, up/down changes y: {line}, so {img}."),
                    format!(
                        "Derecha/izquierda cambia la x; arriba/abajo, la y: {line}, así que {img}."
                    ),
                    format!(
                        "Eskuinak/ezkerrak x aldatzen du; goik/behek, y: {line}; beraz, {img}."
                    ),
                    format!(
                        "Dreta/esquerra canvia la x; amunt/avall, la y: {line}, així que {img}."
                    ),
                    format!(
                        "Dereita/esquerda cambia a x; arriba/abaixo, a y: {line}, así que {img}."
                    ),
                )
            }
            Tf::ReflectX => l5(
                format!("In the x-axis, x stays the same and y changes sign: {img}."),
                format!("Respecto del eje x, la x no cambia y la y cambia de signo: {img}."),
                format!("x ardatzarekiko, x ez da aldatzen eta y-k zeinua aldatzen du: {img}."),
                format!("Respecte de l’eix x, la x no canvia i la y canvia de signe: {img}."),
                format!("Respecto do eixe x, a x non cambia e a y cambia de signo: {img}."),
            ),
            Tf::ReflectY => l5(
                format!("In the y-axis, y stays the same and x changes sign: {img}."),
                format!("Respecto del eje y, la y no cambia y la x cambia de signo: {img}."),
                format!("y ardatzarekiko, y ez da aldatzen eta x-k zeinua aldatzen du: {img}."),
                format!("Respecte de l’eix y, la y no canvia i la x canvia de signe: {img}."),
                format!("Respecto do eixe y, a y non cambia e a x cambia de signo: {img}."),
            ),
            Tf::LineX(k) => {
                let calc = format!(
                    "x = 2 × {} {MINUS} {} = {}",
                    crate::generators::par(k),
                    crate::generators::par(x),
                    int(x2)
                );
                l5(
                    format!("The image is as far from the line as the point, on the other side: {calc}; y stays {}. {img}.", int(y)),
                    format!("La imagen está a la misma distancia de la recta, al otro lado: {calc}; la y sigue siendo {}. {img}.", int(y)),
                    format!("Irudia zuzenetik distantzia berera dago, beste aldean: {calc}; y {} da oraindik. {img}.", int(y)),
                    format!("La imatge és a la mateixa distància de la recta, a l’altre costat: {calc}; la y continua sent {}. {img}.", int(y)),
                    format!("A imaxe está á mesma distancia da recta, ao outro lado: {calc}; a y segue a ser {}. {img}.", int(y)),
                )
            }
            Tf::LineY(k) => {
                let calc = format!(
                    "y = 2 × {} {MINUS} {} = {}",
                    crate::generators::par(k),
                    crate::generators::par(y),
                    int(y2)
                );
                l5(
                    format!("The image is as far from the line as the point, on the other side: {calc}; x stays {}. {img}.", int(x)),
                    format!("La imagen está a la misma distancia de la recta, al otro lado: {calc}; la x sigue siendo {}. {img}.", int(x)),
                    format!("Irudia zuzenetik distantzia berera dago, beste aldean: {calc}; x {} da oraindik. {img}.", int(x)),
                    format!("La imatge és a la mateixa distància de la recta, a l’altre costat: {calc}; la x continua sent {}. {img}.", int(x)),
                    format!("A imaxe está á mesma distancia da recta, ao outro lado: {calc}; a x segue a ser {}. {img}.", int(x)),
                )
            }
            Tf::Rot90Cw | Tf::Rot90Acw | Tf::Rot180 => {
                let r = match self {
                    Tf::Rot90Cw => format!("(x, y) → (y, {MINUS}x)"),
                    Tf::Rot90Acw => format!("(x, y) → ({MINUS}y, x)"),
                    _ => format!("(x, y) → ({MINUS}x, {MINUS}y)"),
                };
                l5(
                    format!("The rule is {r}: {img}."),
                    format!("La regla es {r}: {img}."),
                    format!("Araua {r} da: {img}."),
                    format!("La regla és {r}: {img}."),
                    format!("A regra é {r}: {img}."),
                )
            }
        }
    }
}

/// `(3, −2)` as shown in choices and explanations.
pub(crate) fn pt(p: (i64, i64)) -> String {
    format!("({}, {})", int(p.0), int(p.1))
}

/// Wrong images of `p` under `tf` (typical mistakes).
pub(crate) fn wrong_images(tf: Tf, p: (i64, i64)) -> Vec<(i64, i64)> {
    let (x, y) = p;
    let right = tf.apply(p);
    let mut v = vec![(right.1, right.0)];
    match tf {
        Tf::Translate(a, b) => {
            v.push((x - a, y - b));
            v.push((x + b, y + a));
            v.push((x - a, y + b));
            v.push((x + a, y - b));
        }
        Tf::ReflectX => v.push((-x, y)),
        Tf::ReflectY => v.push((x, -y)),
        Tf::LineX(k) => {
            v.push((x, 2 * k - y));
            v.push((-x, y));
        }
        Tf::LineY(k) => {
            v.push((2 * k - x, y));
            v.push((x, -y));
        }
        Tf::Rot90Cw => v.push(Tf::Rot90Acw.apply(p)),
        Tf::Rot90Acw => v.push(Tf::Rot90Cw.apply(p)),
        Tf::Rot180 => {
            v.push((-x, y));
            v.push((x, -y));
        }
    }
    v.push((-right.0, -right.1));
    v
}

/// The grid window of every transformation figure.
pub(crate) const WINDOW: i64 = 6;

fn in_window(p: (i64, i64)) -> bool {
    p.0.abs() < WINDOW && p.1.abs() < WINDOW
}

fn random_tf<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Tf {
    match t {
        0 => match rng.gen_range(0..4) {
            0 | 1 => {
                let a = rng.gen_range(-4..=4);
                let b = rng.gen_range(-4..=4);
                if a == 0 && b == 0 {
                    Tf::Translate(3, 0)
                } else {
                    Tf::Translate(a, b)
                }
            }
            2 => Tf::ReflectX,
            _ => Tf::ReflectY,
        },
        1 => {
            let k = *[-3, -2, -1, 1, 2, 3].choose(rng).unwrap();
            match rng.gen_range(0..4) {
                0 => Tf::LineX(k),
                1 => Tf::LineY(k),
                2 => Tf::Rot180,
                _ => Tf::Translate(
                    *[-5, -3, -2, 2, 4, 5].choose(rng).unwrap(),
                    *[-4, -3, -1, 1, 3, 4].choose(rng).unwrap(),
                ),
            }
        }
        _ => match rng.gen_range(0..5) {
            0 | 1 => Tf::Rot90Cw,
            2 | 3 => Tf::Rot90Acw,
            _ => {
                let k = *[-2, -1, 1, 2].choose(rng).unwrap();
                if rng.gen_bool(0.5) {
                    Tf::LineX(k)
                } else {
                    Tf::LineY(k)
                }
            }
        },
    }
}

/// The figure: grid, the object (point or triangle) and the mirror line if any.
pub(crate) fn tf_figure(tf: Tf, pts: &[(i64, i64)], names: &[&str]) -> Figure {
    let gp = |p: &(i64, i64), l: &str| GraphPoint {
        x: p.0 as f64,
        y: p.1 as f64,
        label: Some(l.to_string()),
    };
    let lines = match tf {
        Tf::LineX(k) => vec![GraphLine {
            kind: LineKind::Vertical,
            at: k,
            label: format!("x = {}", int(k)),
            slope: None,
        }],
        Tf::LineY(k) => vec![GraphLine {
            kind: LineKind::Horizontal,
            at: k,
            label: format!("y = {}", int(k)),
            slope: None,
        }],
        _ => vec![],
    };
    let (points, polygons) = if pts.len() == 1 {
        (vec![gp(&pts[0], names[0])], vec![])
    } else {
        (
            vec![],
            vec![GraphPolygon {
                points: pts.iter().zip(names).map(|(p, n)| gp(p, n)).collect(),
            }],
        )
    };
    Figure::Graph {
        x_range: [-WINDOW, WINDOW],
        y_range: [-WINDOW, WINDOW],
        x_step: 1,
        y_step: 1,
        poly: None,
        points,
        tangent_at: None,
        lines,
        polygons,
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

/// `transformations`: the image of a point (or a triangle's vertex).
pub(super) fn transformations<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let choice = wants_choice(i);
    let triangle = t == 2 && rng.gen_bool(0.4);
    let (tf, pts) = loop {
        let tf = random_tf(rng, t);
        let k = if triangle { 3 } else { 1 };
        let pts: Vec<(i64, i64)> = (0..k)
            .map(|_| (rng.gen_range(-5..=5), rng.gen_range(-5..=5)))
            .collect();
        let ok = pts.iter().all(|p| in_window(*p) && in_window(tf.apply(*p)))
            && pts
                .iter()
                .all(|p| tf.apply(*p) != *p && p.0 != 0 && p.1 != 0);
        // A real triangle: distinct, not on one line.
        let tri_ok = !triangle || {
            let (a, b, c) = (pts[0], pts[1], pts[2]);
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) != 0
        };
        if ok && tri_ok {
            break (tf, pts);
        }
    };
    let names = ["A", "B", "C"];
    let ask = if triangle { rng.gen_range(0..3) } else { 0 };
    let p = pts[ask];
    let name = names[ask];
    let img = tf.apply(p);
    let what = if triangle {
        tr(
            "triangle ABC",
            "el triángulo ABC",
            "ABC triangelua",
            "el triangle ABC",
            "o triángulo ABC",
        )
    } else {
        L10n::same("A")
    };
    let s = tf.sentence(&what);
    let prompt = l5(
        format!("{} What are the coordinates of {name}′?", s.en),
        format!("{} ¿Cuáles son las coordenadas de {name}′?", s.es),
        format!("{} Zein dira {name}′ puntuaren koordenatuak?", s.eu),
        format!("{} Quines són les coordenades de {name}′?", s.ca),
        format!("{} Cales son as coordenadas de {name}′?", s.gl),
    );
    let given: Vec<String> = pts
        .iter()
        .zip(names)
        .map(|(p, nm)| format!("{nm}{}", pt(*p)))
        .collect();
    let expr = format!("{} → {name}′ = ?", given.join(", "));
    let expl = tf.rule_line(p, name);
    let fig = tf_figure(tf, &pts, &names[..pts.len()]);
    if choice {
        let ans = pt(img);
        let cands: Vec<String> = wrong_images(tf, p)
            .into_iter()
            .filter(|w| *w != img)
            .map(pt)
            .collect();
        let mut cands = cands;
        cands.extend(
            [
                (img.0 + 1, img.1),
                (img.0, img.1 - 1),
                (img.0 - 1, img.1 + 1),
            ]
            .map(pt),
        );
        let choices = ranked_choices(rng, &ans, cands);
        choice_q(prompt, expr, choices, ans, Some(expl)).with_figure(fig)
    } else {
        typed(
            Input::Point,
            prompt,
            expr,
            point_str(img.0, img.1),
            Some(expl),
        )
        .with_figure(fig)
    }
}
