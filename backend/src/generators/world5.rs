//! World 5 — percentages & ratios.

use super::{
    ca_de, choice_q, decimal_str, frac, gcd, join, numeric, pct, pick_choices, tier, tr, typed,
    wants_choice, Input, Question, MINUS,
};
use crate::l10n::L10n;
use rand::Rng;

fn pick<R: Rng + ?Sized>(rng: &mut R, xs: &[i64]) -> i64 {
    xs[rng.gen_range(0..xs.len())]
}

// ------------------------------------------------------------------ percent_to_fraction_decimal

pub(super) fn percent_to_fraction_decimal<R: Rng + ?Sized>(
    rng: &mut R,
    i: usize,
    n: usize,
) -> Question {
    let t = tier(i, n);
    let p = match t {
        0 => pick(rng, &[50, 25, 75, 10, 20]),
        1 => 5 * rng.gen_range(1..=19),
        _ => loop {
            let p = rng.gen_range(2..=99);
            if p != 11 {
                break p;
            }
        },
    };
    let ps = pct(p);
    let mode = if t == 2 {
        rng.gen_range(0..4)
    } else {
        rng.gen_range(0..2)
    };
    match mode {
        // percentage → fraction in lowest terms
        0 => {
            let g = gcd(p, 100);
            let answer = frac(p / g, 100 / g);
            let simp = if g > 1 {
                tr(
                    format!(", and simplifying (÷ {g}): {answer}"),
                    format!(" y, simplificando (÷ {g}): {answer}"),
                    format!(" eta, sinplifikatuz (÷ {g}): {answer}"),
                    format!(" i, simplificant (÷ {g}): {answer}"),
                    format!(" e, simplificando (÷ {g}): {answer}"),
                )
            } else {
                tr(
                    " (already in lowest terms)",
                    " (ya es irreducible)",
                    " (laburtezina da jada)",
                    " (ja és irreductible)",
                    " (xa é irredutible)",
                )
            };
            let base = tr(
                format!("{} means {p} out of 100: {p}/100", ps.en),
                format!("{} significa {p} de cada 100: {p}/100", ps.es),
                format!("{}: 100etik {p}, hau da, {p}/100", ps.eu),
                format!("{} vol dir {p} de cada 100: {p}/100", ps.ca),
                format!("{} significa {p} de cada 100: {p}/100", ps.gl),
            );
            let prompt = tr(
                "Write the percentage as a fraction in lowest terms",
                "Escribe el porcentaje como fracción irreducible",
                "Idatzi ehunekoa zatiki laburtezin gisa",
                "Escriu el percentatge com a fracció irreductible",
                "Escribe a porcentaxe como fracción irredutible",
            );
            let expr = format!("{p}% = ?");
            let expl = join(&base, "", &simp);
            if wants_choice(i) {
                let (a, b) = (p / g, 100 / g);
                let cands = vec![
                    frac(p, 10),
                    frac(1, p),
                    frac(b, a),
                    frac(a + 1, b),
                    frac(a, b + 1),
                ];
                let choices = pick_choices(rng, answer.clone(), cands);
                return choice_q(prompt, expr, choices, answer, Some(expl));
            }
            typed(Input::Fraction, prompt, expr, answer, Some(expl)).lowest()
        }
        // percentage → decimal
        1 => {
            let dec = decimal_str(p, 100).unwrap_or_default();
            let chain = format!("{p}/100 = {dec}");
            let expl = tr(
                format!("{} = {chain} (divide by 100)", ps.en),
                format!("{} = {chain} (se divide entre 100)", ps.es),
                format!("{} = {chain} (100ez zatitzen da)", ps.eu),
                format!("{} = {chain} (es divideix entre 100)", ps.ca),
                format!("{} = {chain} (divídese entre 100)", ps.gl),
            );
            let prompt = tr(
                "Write the percentage as a decimal",
                "Escribe el porcentaje como número decimal",
                "Idatzi ehunekoa zenbaki hamartar gisa",
                "Escriu el percentatge com a nombre decimal",
                "Escribe a porcentaxe como número decimal",
            );
            let expr = format!("{p}% = ?");
            if wants_choice(i) {
                let cands = vec![
                    decimal_str(p, 10).unwrap_or_default(),
                    decimal_str(p, 1000).unwrap_or_default(),
                    p.to_string(),
                ];
                let choices = pick_choices(rng, dec.clone(), cands);
                return choice_q(prompt, expr, choices, dec, Some(expl));
            }
            typed(Input::Decimal, prompt, expr, dec, Some(expl))
        }
        // decimal → percentage
        2 => {
            let dec = decimal_str(p, 100).unwrap_or_default();
            let tail = |pp: &str| format!("{dec} × 100 = {p} → {pp}");
            let expl = tr(
                format!("Multiply by 100: {}", tail(&ps.en)),
                format!("Se multiplica por 100: {}", tail(&ps.es)),
                format!("100ez biderkatzen da: {}", tail(&ps.eu)),
                format!("Es multiplica per 100: {}", tail(&ps.ca)),
                format!("Multiplícase por 100: {}", tail(&ps.gl)),
            );
            numeric(
                rng,
                wants_choice(i),
                as_percentage(),
                format!("{dec} = ?%"),
                p,
                10,
                Some(expl),
            )
        }
        // fraction → percentage (denominators that divide 100)
        _ => {
            let d = pick(rng, &[2, 4, 5, 10, 20, 25, 50]);
            let a = loop {
                let a = rng.gen_range(1..d);
                if gcd(a, d) == 1 || d == 10 {
                    break a;
                }
            };
            let k = 100 / d;
            let pp = a * k;
            let ps = pct(pp);
            let tail = |s: &str| format!("{a}/{d} = {pp}/100 = {s}");
            let expl = tr(
                format!(
                    "Multiply the numerator and the denominator by {k}: {}",
                    tail(&ps.en)
                ),
                format!(
                    "Multiplica el numerador y el denominador por {k}: {}",
                    tail(&ps.es)
                ),
                format!(
                    "Zenbakitzailea eta izendatzailea zenbaki beraz biderkatzen dira ({k}): {}",
                    tail(&ps.eu)
                ),
                format!(
                    "Multiplica el numerador i el denominador per {k}: {}",
                    tail(&ps.ca)
                ),
                format!(
                    "Multiplica o numerador e o denominador por {k}: {}",
                    tail(&ps.gl)
                ),
            );
            numeric(
                rng,
                wants_choice(i),
                as_percentage(),
                format!("{a}/{d} = ?%"),
                pp,
                10,
                Some(expl),
            )
        }
    }
}

fn as_percentage() -> L10n {
    tr(
        "Write it as a percentage",
        "Escríbelo como porcentaje",
        "Idatzi ehuneko gisa",
        "Escriu-ho com a percentatge",
        "Escríbeo como porcentaxe",
    )
}

// ------------------------------------------------------------------ percent_of_number

/// How to work out p% of `whole` (= `r`), choosing the friendliest method.
pub(super) fn percent_of_expl(p: i64, whole: i64, r: i64) -> L10n {
    let ps = pct(p);
    let simple = |div: i64, en: &str, es: &str, eu: &str, ca: &str, gl: &str| {
        let chain = format!("{whole} ÷ {div} = {r}");
        tr(
            format!("{} is {en}: {chain}", ps.en),
            format!("El {} es {es}: {chain}", ps.es),
            format!("{} {eu} da: {chain}", ps.eu),
            format!("El {} és {ca}: {chain}", ps.ca),
            format!("O {} é {gl}: {chain}", ps.gl),
        )
    };
    match p {
        100 => tr(
            format!("100% is the whole quantity: {whole}"),
            format!("El 100 % es la cantidad entera: {whole}"),
            format!("% 100 kantitate osoa da: {whole}"),
            format!("El 100 % és la quantitat sencera: {whole}"),
            format!("O 100 % é a cantidade enteira: {whole}"),
        ),
        50 => simple(2, "half", "la mitad", "erdia", "la meitat", "a metade"),
        25 => simple(
            4,
            "a quarter",
            "la cuarta parte",
            "laurdena",
            "la quarta part",
            "a cuarta parte",
        ),
        20 => simple(
            5,
            "a fifth",
            "la quinta parte",
            "bostena",
            "la cinquena part",
            "a quinta parte",
        ),
        10 => simple(
            10,
            "a tenth",
            "la décima parte",
            "hamarrena",
            "la desena part",
            "a décima parte",
        ),
        5 => simple(
            20,
            "one twentieth",
            "la vigésima parte",
            "hogeirena",
            "la vintena part",
            "a vixésima parte",
        ),
        _ if p % 10 == 0 && whole % 10 == 0 => {
            let ten = whole / 10;
            let k = p / 10;
            let steps = format!("{k} × {ten} = {r}");
            tr(
                format!(
                    "10% of {whole} is {whole} ÷ 10 = {ten}, so {} is {steps}",
                    ps.en
                ),
                format!(
                    "El 10 % de {whole} es {whole} ÷ 10 = {ten}; por tanto, el {} es {steps}",
                    ps.es
                ),
                format!(
                    "{whole} zenbakiaren % 10 hau da: {whole} ÷ 10 = {ten}; beraz, {} hau da: {steps}",
                    ps.eu
                ),
                format!(
                    "El 10 % {} és {whole} ÷ 10 = {ten}; per tant, el {} és {steps}",
                    ca_de(whole),
                    ps.ca
                ),
                format!(
                    "O 10 % de {whole} é {whole} ÷ 10 = {ten}; polo tanto, o {} é {steps}",
                    ps.gl
                ),
            )
        }
        _ => {
            let chain = format!("{whole} × {p} ÷ 100 = {} ÷ 100 = {r}", whole * p);
            tr(
                format!("To find a percentage: {chain}"),
                format!("Para calcular un porcentaje: {chain}"),
                format!("Ehuneko bat kalkulatzeko: {chain}"),
                format!("Per calcular un percentatge: {chain}"),
                format!("Para calcular unha porcentaxe: {chain}"),
            )
        }
    }
}

pub(super) fn percent_of_number<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let p = match t {
        0 => pick(rng, &[50, 10, 25, 100, 50, 10]),
        1 => pick(rng, &[20, 5, 75, 30, 40, 60]),
        _ => pick(rng, &[15, 35, 45, 12, 80, 90, 70, 65]),
    };
    let (lo, hi) = [(10, 200), (20, 400), (20, 500)][t];
    let whole = loop {
        let w = rng.gen_range(lo..=hi);
        if (w * p) % 100 == 0 && w != 11 {
            break w;
        }
    };
    let r = whole * p / 100;
    let ps = pct(p);
    let prompt = tr(
        format!("What is {} of {whole}?", ps.en),
        format!("¿Cuánto es el {} de {whole}?", ps.es),
        format!("Zenbat da {whole} zenbakiaren {}?", ps.eu),
        format!("Quant és el {} {}?", ps.ca, ca_de(whole)),
        format!("Canto é o {} de {whole}?", ps.gl),
    );
    numeric(
        rng,
        wants_choice(i),
        prompt,
        format!("{p}% × {whole} = ?"),
        r,
        (r / 4).max(3),
        Some(percent_of_expl(p, whole, r)),
    )
}

// ------------------------------------------------------------------ percent_change

/// An item with a price: (en, es, eu, ca, gl) as "A jacket costs", ..., and the eu genitive.
struct Item {
    /// "{x} costs N euros." sentences, `{}` = price.
    costs: [&'static str; 5],
    /// "The price of a book" (subject of a change sentence).
    price_of: [&'static str; 5],
}

const ITEMS: &[Item] = &[
    Item {
        costs: [
            "A jacket costs {} euros.",
            "Una chaqueta cuesta {} euros.",
            "Jaka baten prezioa {} euro da.",
            "Una jaqueta costa {} euros.",
            "Unha chaqueta custa {} euros.",
        ],
        price_of: [
            "The price of a jacket",
            "El precio de una chaqueta",
            "Jaka baten prezioa",
            "El preu d’una jaqueta",
            "O prezo dunha chaqueta",
        ],
    },
    Item {
        costs: [
            "A bicycle costs {} euros.",
            "Una bicicleta cuesta {} euros.",
            "Bizikleta baten prezioa {} euro da.",
            "Una bicicleta costa {} euros.",
            "Unha bicicleta custa {} euros.",
        ],
        price_of: [
            "The price of a bicycle",
            "El precio de una bicicleta",
            "Bizikleta baten prezioa",
            "El preu d’una bicicleta",
            "O prezo dunha bicicleta",
        ],
    },
    Item {
        costs: [
            "A book costs {} euros.",
            "Un libro cuesta {} euros.",
            "Liburu baten prezioa {} euro da.",
            "Un llibre costa {} euros.",
            "Un libro custa {} euros.",
        ],
        price_of: [
            "The price of a book",
            "El precio de un libro",
            "Liburu baten prezioa",
            "El preu d’un llibre",
            "O prezo dun libro",
        ],
    },
    Item {
        costs: [
            "A board game costs {} euros.",
            "Un juego de mesa cuesta {} euros.",
            "Mahai-joko baten prezioa {} euro da.",
            "Un joc de taula costa {} euros.",
            "Un xogo de mesa custa {} euros.",
        ],
        price_of: [
            "The price of a board game",
            "El precio de un juego de mesa",
            "Mahai-joko baten prezioa",
            "El preu d’un joc de taula",
            "O prezo dun xogo de mesa",
        ],
    },
];

fn fill(t: &[&str; 5], v: i64) -> L10n {
    let f = |s: &str| s.replacen("{}", &v.to_string(), 1);
    tr(f(t[0]), f(t[1]), f(t[2]), f(t[3]), f(t[4]))
}

pub(super) fn percent_change<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let item = &ITEMS[rng.gen_range(0..ITEMS.len())];
    let up = rng.gen_bool(0.5);
    if t == 2 && rng.gen_bool(0.5) {
        // Percentage change from a to b.
        let p = pick(rng, &[10, 20, 25, 50]);
        let a = loop {
            let a = 10 * rng.gen_range(2..=20);
            if (a * p) % 100 == 0 {
                break a;
            }
        };
        let c = a * p / 100;
        let b = if up { a + c } else { a - c };
        let po = item.price_of;
        let ps = pct(p);
        let prompt = if up {
            tr(
                format!(
                    "{} goes up from {a} to {b} euros. By what percentage has it gone up?",
                    po[0]
                ),
                format!(
                    "{} sube de {a} a {b} euros. ¿Qué porcentaje ha subido?",
                    po[1]
                ),
                format!(
                    "{} {a} eurotik {b} eurora igo da. Zenbat igo da, ehunekotan?",
                    po[2]
                ),
                format!(
                    "{} puja {} a {b} euros. Quin percentatge ha pujat?",
                    po[3],
                    ca_de(a)
                ),
                format!("{} sobe de {a} a {b} euros. Que porcentaxe subiu?", po[4]),
            )
        } else {
            tr(
                format!(
                    "{} goes down from {a} to {b} euros. By what percentage has it gone down?",
                    po[0]
                ),
                format!(
                    "{} baja de {a} a {b} euros. ¿Qué porcentaje ha bajado?",
                    po[1]
                ),
                format!(
                    "{} {a} eurotik {b} eurora jaitsi da. Zenbat jaitsi da, ehunekotan?",
                    po[2]
                ),
                format!(
                    "{} baixa {} a {b} euros. Quin percentatge ha baixat?",
                    po[3],
                    ca_de(a)
                ),
                format!("{} baixa de {a} a {b} euros. Que porcentaxe baixou?", po[4]),
            )
        };
        let diff = if up {
            format!("{b} {MINUS} {a} = {c}")
        } else {
            format!("{a} {MINUS} {b} = {c}")
        };
        // When a = 100 the fraction already is p/100: don't write "50/100 = 50/100".
        let ratio = if a == 100 {
            format!("{c}/{a}")
        } else {
            format!("{c}/{a} = {p}/100")
        };
        let expl = tr(
            format!("It changed by {diff} euros; {ratio}, so {}", ps.en),
            format!("Ha cambiado {diff} euros; {ratio}, así que es un {}", ps.es),
            format!("{diff} euro aldatu da; {ratio}; beraz, {}", ps.eu),
            format!(
                "Ha canviat {diff} euros; {ratio}; per tant, és un {}",
                ps.ca
            ),
            format!("Cambiou {diff} euros; {ratio}; polo tanto, é un {}", ps.gl),
        );
        return numeric(
            rng,
            wants_choice(i),
            prompt,
            format!("{a} € → {b} €"),
            p,
            10,
            Some(expl),
        );
    }
    // Final price after a discount or an increase.
    let p = match t {
        0 => pick(rng, &[10, 50, 25, 20]),
        1 => pick(rng, &[10, 20, 25, 30, 40, 5]),
        _ => pick(rng, &[15, 35, 12, 60, 75, 30]),
    };
    let price = loop {
        let w = 5 * rng.gen_range(4..=60);
        if (w * p) % 100 == 0 {
            break w;
        }
    };
    let d = price * p / 100;
    let r = if up { price + d } else { price - d };
    let ps = pct(p);
    let costs = fill(&item.costs, price);
    let question = if up {
        tr(
            format!(
                "The price goes up by {}. What is the new price in euros?",
                ps.en
            ),
            format!(
                "El precio sube un {}. ¿Cuál es el precio final en euros?",
                ps.es
            ),
            format!(
                "Prezioa {} igo dute. Zein da azken prezioa, eurotan?",
                ps.eu
            ),
            format!(
                "El preu puja un {}. Quin és el preu final, en euros?",
                ps.ca
            ),
            format!("O prezo sobe un {}. Cal é o prezo final, en euros?", ps.gl),
        )
    } else {
        tr(
            format!(
                "There is a {} discount. What is the final price in euros?",
                ps.en
            ),
            format!(
                "Tiene un descuento del {}. ¿Cuál es el precio final en euros?",
                ps.es
            ),
            format!(
                "Prezioa {} merkatu dute. Zein da azken prezioa, eurotan?",
                ps.eu
            ),
            format!(
                "Té un descompte del {}. Quin és el preu final, en euros?",
                ps.ca
            ),
            format!(
                "Ten un desconto do {}. Cal é o prezo final, en euros?",
                ps.gl
            ),
        )
    };
    let part = format!("{price} × {p} ÷ 100 = {d}");
    let fin = if up {
        format!("{price} + {d} = {r}")
    } else {
        format!("{price} {MINUS} {d} = {r}")
    };
    let expl = if up {
        tr(
            format!(
                "{} of {price} is {part}. With the increase: {fin} euros",
                ps.en
            ),
            format!(
                "El {} de {price} es {part}. Con la subida: {fin} euros",
                ps.es
            ),
            format!(
                "{price} zenbakiaren {}: {part}. Igoerarekin: {fin} euro",
                ps.eu
            ),
            format!(
                "El {} {} és {part}. Amb l’augment: {fin} euros",
                ps.ca,
                ca_de(price)
            ),
            format!("O {} de {price} é {part}. Coa suba: {fin} euros", ps.gl),
        )
    } else {
        tr(
            format!(
                "{} of {price} is {part}. With the discount: {fin} euros",
                ps.en
            ),
            format!(
                "El {} de {price} es {part}. Con el descuento: {fin} euros",
                ps.es
            ),
            format!(
                "{price} zenbakiaren {}: {part}. Deskontuarekin: {fin} euro",
                ps.eu
            ),
            format!(
                "El {} {} és {part}. Amb el descompte: {fin} euros",
                ps.ca,
                ca_de(price)
            ),
            format!("O {} de {price} é {part}. Co desconto: {fin} euros", ps.gl),
        )
    };
    let expr = if up {
        format!("{price} € + {p}% = ?")
    } else {
        format!("{price} € {MINUS} {p}% = ?")
    };
    numeric(
        rng,
        wants_choice(i),
        join(&costs, " ", &question),
        expr,
        r,
        (d / 2).max(3),
        Some(expl),
    )
}

// ------------------------------------------------------------------ ratios

fn ratio_gcd_expl(a: i64, b: i64) -> L10n {
    let g = gcd(a, b);
    let steps = format!(
        "{a} ÷ {g} = {}, {b} ÷ {g} = {} → {}:{}",
        a / g,
        b / g,
        a / g,
        b / g
    );
    tr(
        format!("Divide both terms by their greatest common divisor, {g}: {steps}"),
        format!("Divide los dos términos entre su máximo común divisor, {g}: {steps}"),
        format!("Zatitu bi gaiak beren zatitzaile komunetako handienaz ({g}): {steps}"),
        format!("Divideix els dos termes entre el seu màxim comú divisor, {g}: {steps}"),
        format!("Divide os dous termos entre o seu máximo común divisor, {g}: {steps}"),
    )
}

pub(super) fn ratios<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let (hi, khi) = [(5, 3), (9, 6), (9, 8)][t];
    let (a, b) = loop {
        let a = rng.gen_range(1..=hi);
        let b = rng.gen_range(1..=hi);
        if a != b && gcd(a, b) == 1 {
            break (a, b);
        }
    };
    let k = rng.gen_range(2..=khi);
    let (ka, kb) = (a * k, b * k);
    let answer = format!("{a}:{b}");
    if wants_choice(i) {
        // Equivalent ratio with a missing term.
        let m = rng.gen_range(2..=khi.max(3));
        let (c, d) = (a * m, b * m);
        let tail = format!("{b} × {m} = {d} → {a}:{b} = {c}:{d}");
        let expl = tr(
            format!("{c} ÷ {a} = {m}, so multiply both terms by {m}: {tail}"),
            format!("{c} ÷ {a} = {m}; multiplica los dos términos por {m}: {tail}"),
            format!("{c} ÷ {a} = {m}; bi gaiak zenbaki beraz biderkatzen dira ({m}): {tail}"),
            format!("{c} ÷ {a} = {m}; multiplica els dos termes per {m}: {tail}"),
            format!("{c} ÷ {a} = {m}; multiplica os dous termos por {m}: {tail}"),
        );
        return numeric(
            rng,
            true,
            tr(
                "Find the missing number so that the ratios are equivalent",
                "Encuentra el número que falta para que las razones sean equivalentes",
                "Aurkitu falta den zenbakia, arrazoiak baliokideak izan daitezen",
                "Troba el nombre que falta perquè les raons siguin equivalents",
                "Atopa o número que falta para que as razóns sexan equivalentes",
            ),
            format!("{a}:{b} = {c}:?"),
            d,
            b.max(3),
            Some(expl),
        );
    }
    let prompt = if t == 2 && rng.gen_bool(0.6) {
        tr(
            format!("A box has {ka} red pencils and {kb} blue pencils. Write the ratio of red to blue pencils in lowest terms (a:b)."),
            format!("Una caja tiene {ka} lápices rojos y {kb} lápices azules. Escribe la razón entre lápices rojos y azules simplificada al máximo (a:b)."),
            format!("Kutxa batean {ka} arkatz gorri eta {kb} arkatz urdin daude. Idatzi arkatz gorrien eta urdinen arteko arrazoia, ahalik eta gehien sinplifikatuta (a:b)."),
            format!("Una capsa té {ka} llapis vermells i {kb} llapis blaus. Escriu la raó entre llapis vermells i blaus simplificada al màxim (a:b)."),
            format!("Unha caixa ten {ka} lapis vermellos e {kb} lapis azuis. Escribe a razón entre lapis vermellos e azuis simplificada ao máximo (a:b)."),
        )
    } else {
        tr(
            "Simplify the ratio as much as possible",
            "Simplifica la razón al máximo",
            "Sinplifikatu arrazoia ahalik eta gehien",
            "Simplifica la raó al màxim",
            "Simplifica a razón ao máximo",
        )
    };
    typed(
        Input::Ratio,
        prompt,
        format!("{ka}:{kb} = ?"),
        answer,
        Some(ratio_gcd_expl(ka, kb)),
    )
    .lowest()
}

// ------------------------------------------------------------------ proportions

/// Rule-of-three contexts: `{a}`, `{b}`, `{t}` = known quantity, new quantity, known total.
struct Context {
    text: [&'static str; 5],
    /// Total = m × a' × scale.
    scale: i64,
}

const CONTEXTS: &[Context] = &[
    Context {
        text: [
            "{a} notebooks cost {t} euros. How much do {b} notebooks cost, in euros?",
            "{a} cuadernos cuestan {t} euros. ¿Cuántos euros cuestan {b} cuadernos?",
            "{a} koadernok {t} euro balio dute. Zenbat euro balio dute {b} koadernok?",
            "{a} quaderns costen {t} euros. Quants euros costen {b} quaderns?",
            "{a} cadernos custan {t} euros. Cantos euros custan {b} cadernos?",
        ],
        scale: 1,
    },
    Context {
        text: [
            "A recipe for {a} people uses {t} g of flour. How many grams are needed for {b} people?",
            "Una receta para {a} personas lleva {t} g de harina. ¿Cuántos gramos hacen falta para {b} personas?",
            "{a} pertsonarentzako errezeta batek {t} g irin behar ditu. Zenbat gramo behar dira {b} pertsonarentzat?",
            "Una recepta per a {a} persones porta {t} g de farina. Quants grams en calen per a {b} persones?",
            "Unha receita para {a} persoas leva {t} g de fariña. Cantos gramos fan falta para {b} persoas?",
        ],
        scale: 50,
    },
    Context {
        text: [
            "A train travels {t} km in {a} hours. How many km does it travel in {b} hours at the same speed?",
            "Un tren recorre {t} km en {a} horas. ¿Cuántos km recorre en {b} horas a la misma velocidad?",
            "Tren batek {t} km egiten ditu {a} ordutan. Zenbat km egingo ditu {b} ordutan, abiadura berean?",
            "Un tren recorre {t} km en {a} hores. Quants km recorre en {b} hores a la mateixa velocitat?",
            "Un tren percorre {t} km en {a} horas. Cantos km percorre en {b} horas á mesma velocidade?",
        ],
        scale: 20,
    },
];

pub(super) fn proportions<R: Rng + ?Sized>(rng: &mut R, i: usize, n: usize) -> Question {
    let t = tier(i, n);
    let ctx = &CONTEXTS[rng.gen_range(0..CONTEXTS.len())];
    // a, b ≥ 2 and different; tier 2 uses a value per unit that is not a whole number.
    let (a, b, m) = loop {
        let (a, b) = match t {
            0 => (rng.gen_range(2..=5), rng.gen_range(2..=10)),
            1 => (rng.gen_range(2..=8), rng.gen_range(2..=12)),
            _ => {
                let g = rng.gen_range(2..=4);
                (g * rng.gen_range(1..=3), g * rng.gen_range(1..=4))
            }
        };
        if a < 2 || b < 2 || a == b {
            continue;
        }
        let g = gcd(a, b);
        let m: i64 = rng.gen_range(1..=6);
        // Whole value per unit for tiers 0–1 (m multiple of g), not for tier 2.
        let m = if t < 2 { m * g } else { m };
        let unit_whole = (m * ctx.scale) % g == 0;
        if t == 2 && unit_whole {
            continue;
        }
        break (a, b, m);
    };
    let g = gcd(a, b);
    let total = m * (a / g) * ctx.scale;
    let answer = m * (b / g) * ctx.scale;
    let f = |s: &str| {
        s.replace("{a}", &a.to_string())
            .replace("{b}", &b.to_string())
            .replace("{t}", &total.to_string())
    };
    let tx = ctx.text;
    let prompt = tr(f(tx[0]), f(tx[1]), f(tx[2]), f(tx[3]), f(tx[4]));
    let expl = if total % a == 0 {
        let u = total / a;
        let one = format!("{total} ÷ {a} = {u}");
        let fin = format!("{u} × {b} = {answer}");
        tr(
            format!("Rule of three: first the value for 1: {one}. Then for {b}: {fin}"),
            format!("Regla de tres: primero, el valor para 1: {one}. Después, para {b}: {fin}"),
            format!(
                "Hiruko erregela: lehenik, unitate bakoitzaren balioa kalkulatu: {one}. Gero: {fin}"
            ),
            format!("Regla de tres: primer, el valor per a 1: {one}. Després, per a {b}: {fin}"),
            format!("Regra de tres: primeiro, o valor para 1: {one}. Despois, para {b}: {fin}"),
        )
    } else {
        let chain = format!("{total} × {b} ÷ {a} = {} ÷ {a} = {answer}", total * b);
        tr(
            format!("Rule of three: multiply and then divide: {chain}"),
            format!("Regla de tres: multiplica y después divide: {chain}"),
            format!("Hiruko erregela: biderkatu eta gero zatitu: {chain}"),
            format!("Regla de tres: multiplica i després divideix: {chain}"),
            format!("Regra de tres: multiplica e despois divide: {chain}"),
        )
    };
    numeric(
        rng,
        wants_choice(i),
        prompt,
        format!("{a} → {total}, {b} → ?"),
        answer,
        (answer / 4).max(3),
        Some(expl),
    )
}
