//! Curriculum content (worlds → skills) and idempotent seeding.
//!
//! Worlds and skills are upserted by `key`, so later cycles can append worlds or edit texts
//! without touching ids (and therefore without breaking existing user progress).

use crate::l10n::L10n;
use sqlx::PgPool;

pub struct SkillDef {
    pub key: &'static str,
    pub title: [&'static str; 5],
    pub description: [&'static str; 5],
}

pub struct WorldDef {
    pub key: &'static str,
    pub title: [&'static str; 5],
    pub description: [&'static str; 5],
    pub skills: &'static [SkillDef],
}

fn l(t: &[&str; 5]) -> L10n {
    L10n::new(t[0], t[1], t[2], t[3], t[4])
}

/// All worlds in order. Text arrays are `[en, es, eu, ca, gl]`.
pub const WORLDS: &[WorldDef] = &[
    WorldDef {
        key: "numbers",
        title: ["Numbers", "Números", "Zenbakiak", "Nombres", "Números"],
        description: [
            "Count, compare and understand numbers.",
            "Cuenta, compara y entiende los números.",
            "Zenbatu, alderatu eta ulertu zenbakiak.",
            "Compta, compara i entén els nombres.",
            "Conta, compara e entende os números.",
        ],
        skills: &[
            SkillDef {
                key: "count_to_20",
                title: [
                    "Count to 20",
                    "Contar hasta 20",
                    "Zenbatu 20 arte",
                    "Comptar fins a 20",
                    "Contar ata 20",
                ],
                description: [
                    "Count objects up to 20.",
                    "Cuenta objetos hasta 20.",
                    "Zenbatu objektuak 20 arte.",
                    "Compta objectes fins a 20.",
                    "Conta obxectos ata 20.",
                ],
            },
            SkillDef {
                key: "before_after",
                title: [
                    "Before and after",
                    "Antes y después",
                    "Aurretik eta ondoren",
                    "Abans i després",
                    "Antes e despois",
                ],
                description: [
                    "Find the number that comes before, after or in between.",
                    "Encuentra el número anterior, el siguiente o el de en medio.",
                    "Aurkitu aurreko zenbakia, hurrengoa edo tartekoa.",
                    "Troba el nombre anterior, el següent o el del mig.",
                    "Atopa o número anterior, o seguinte ou o do medio.",
                ],
            },
            SkillDef {
                key: "compare_numbers",
                title: [
                    "Compare numbers",
                    "Comparar números",
                    "Zenbakiak alderatu",
                    "Comparar nombres",
                    "Comparar números",
                ],
                description: [
                    "Use <, > and = and find the biggest or smallest number.",
                    "Usa <, > e = y encuentra el número mayor o el menor.",
                    "Erabili <, > eta = eta aurkitu zenbakirik handiena edo txikiena.",
                    "Fes servir <, > i = i troba el nombre més gran o el més petit.",
                    "Usa <, > e = e atopa o número maior ou o menor.",
                ],
            },
            SkillDef {
                key: "place_value",
                title: [
                    "Tens and ones",
                    "Decenas y unidades",
                    "Hamarrekoak eta unitateak",
                    "Desenes i unitats",
                    "Decenas e unidades",
                ],
                description: [
                    "Understand what each digit is worth.",
                    "Entiende cuánto vale cada cifra.",
                    "Ulertu zifra bakoitzak zenbat balio duen.",
                    "Entén quant val cada xifra.",
                    "Entende canto vale cada cifra.",
                ],
            },
            SkillDef {
                key: "skip_counting",
                title: [
                    "Number patterns",
                    "Series numéricas",
                    "Zenbaki-segidak",
                    "Sèries numèriques",
                    "Series numéricas",
                ],
                description: [
                    "Count in 2s, 3s, 5s and 10s.",
                    "Cuenta de 2 en 2, de 3 en 3, de 5 en 5 y de 10 en 10.",
                    "Zenbatu binaka, hirunaka, bosnaka eta hamarnaka.",
                    "Compta de 2 en 2, de 3 en 3, de 5 en 5 i de 10 en 10.",
                    "Conta de 2 en 2, de 3 en 3, de 5 en 5 e de 10 en 10.",
                ],
            },
        ],
    },
    WorldDef {
        key: "addition_subtraction",
        title: [
            "Addition & subtraction",
            "Suma y resta",
            "Batuketa eta kenketa",
            "Suma i resta",
            "Suma e resta",
        ],
        description: [
            "Add and take away, from small numbers up to 100.",
            "Suma y resta, desde números pequeños hasta 100.",
            "Batu eta kendu, zenbaki txikietatik 100 arte.",
            "Suma i resta, des dels nombres petits fins a 100.",
            "Suma e resta, desde os números pequenos ata o 100.",
        ],
        skills: &[
            SkillDef {
                key: "add_within_20",
                title: [
                    "Addition to 20",
                    "Sumas hasta 20",
                    "Batuketak 20 arte",
                    "Sumes fins a 20",
                    "Sumas ata 20",
                ],
                description: [
                    "Add numbers with a total up to 20.",
                    "Suma números con un total de hasta 20.",
                    "Batu zenbakiak, guztira 20 arte.",
                    "Suma nombres amb un total de 20 com a màxim.",
                    "Suma números cun total de 20 como máximo.",
                ],
            },
            SkillDef {
                key: "sub_within_20",
                title: [
                    "Subtraction to 20",
                    "Restas hasta 20",
                    "Kenketak 20 arte",
                    "Restes fins a 20",
                    "Restas ata 20",
                ],
                description: [
                    "Take away numbers within 20.",
                    "Resta números hasta 20.",
                    "Kendu zenbakiak 20 arte.",
                    "Resta nombres fins a 20.",
                    "Resta números ata 20.",
                ],
            },
            SkillDef {
                key: "add_within_100",
                title: [
                    "Addition to 100",
                    "Sumas hasta 100",
                    "Batuketak 100 arte",
                    "Sumes fins a 100",
                    "Sumas ata 100",
                ],
                description: [
                    "Add two-digit numbers, with and without carrying.",
                    "Suma números de dos cifras, con y sin llevadas.",
                    "Batu bi zifrako zenbakiak, eramanekin eta eramanik gabe.",
                    "Suma nombres de dues xifres, portant-ne i sense portar-ne.",
                    "Suma números de dúas cifras, levando e sen levar.",
                ],
            },
            SkillDef {
                key: "sub_within_100",
                title: [
                    "Subtraction to 100",
                    "Restas hasta 100",
                    "Kenketak 100 arte",
                    "Restes fins a 100",
                    "Restas ata 100",
                ],
                description: [
                    "Subtract two-digit numbers, with and without borrowing.",
                    "Resta números de dos cifras, con y sin llevadas.",
                    "Egin kenketak bi zifrako zenbakiekin, eramanekin eta eramanik gabe.",
                    "Resta nombres de dues xifres, portant-ne i sense portar-ne.",
                    "Resta números de dúas cifras, levando e sen levar.",
                ],
            },
            SkillDef {
                key: "missing_number",
                title: [
                    "Missing number",
                    "El número que falta",
                    "Falta den zenbakia",
                    "El nombre que falta",
                    "O número que falta",
                ],
                description: [
                    "Find the missing number in additions and subtractions.",
                    "Encuentra el número que falta en sumas y restas.",
                    "Aurkitu batuketetan eta kenketetan falta den zenbakia.",
                    "Troba el nombre que falta en sumes i restes.",
                    "Atopa o número que falta en sumas e restas.",
                ],
            },
        ],
    },
    WorldDef {
        key: "multiplication_division",
        title: [
            "Multiplication & division",
            "Multiplicación y división",
            "Biderketa eta zatiketa",
            "Multiplicació i divisió",
            "Multiplicación e división",
        ],
        description: [
            "Times tables, multiplying and sharing.",
            "Tablas de multiplicar, multiplicar y repartir.",
            "Biderketa-taulak, biderkatu eta banatu.",
            "Taules de multiplicar, multiplicar i repartir.",
            "Táboas de multiplicar, multiplicar e repartir.",
        ],
        skills: &[
            SkillDef {
                key: "times_tables_2_5_10",
                title: [
                    "Times tables: 2, 5 and 10",
                    "Tablas del 2, 5 y 10",
                    "Biderketa-taulak: 2, 5 eta 10",
                    "Taules del 2, del 5 i del 10",
                    "Táboas do 2, do 5 e do 10",
                ],
                description: [
                    "Learn the easiest times tables.",
                    "Aprende las tablas más fáciles.",
                    "Ikasi biderketa-taula errazenak.",
                    "Aprèn les taules més fàcils.",
                    "Aprende as táboas máis doadas.",
                ],
            },
            SkillDef {
                key: "times_tables",
                title: [
                    "All times tables",
                    "Todas las tablas",
                    "Biderketa-taula guztiak",
                    "Totes les taules",
                    "Todas as táboas",
                ],
                description: [
                    "Practise the times tables from 1 to 10.",
                    "Practica las tablas del 1 al 10.",
                    "Landu biderketa-taulak 1etik 10era.",
                    "Practica les taules de l’1 al 10.",
                    "Practica as táboas do 1 ao 10.",
                ],
            },
            SkillDef {
                key: "division_facts",
                title: [
                    "Division facts",
                    "Divisiones exactas",
                    "Zatiketa zehatzak",
                    "Divisions exactes",
                    "Divisións exactas",
                ],
                description: [
                    "Divide using the times tables you know.",
                    "Divide usando las tablas que ya sabes.",
                    "Zatitu dakizkizun biderketa-taulak erabiliz.",
                    "Divideix fent servir les taules que ja saps.",
                    "Divide usando as táboas que xa sabes.",
                ],
            },
            SkillDef {
                key: "multiply_one_digit",
                title: [
                    "Multiply by one digit",
                    "Multiplicar por una cifra",
                    "Zifra bateko biderketak",
                    "Multiplicar per una xifra",
                    "Multiplicar por unha cifra",
                ],
                description: [
                    "Multiply bigger numbers by a one-digit number.",
                    "Multiplica números grandes por un número de una cifra.",
                    "Biderkatu zenbaki handiagoak zifra bateko zenbaki batez.",
                    "Multiplica nombres més grans per un nombre d’una xifra.",
                    "Multiplica números máis grandes por un número dunha cifra.",
                ],
            },
            SkillDef {
                key: "division_remainder",
                title: [
                    "Division with remainder",
                    "División con resto",
                    "Hondarra duten zatiketak",
                    "Divisió amb residu",
                    "División con resto",
                ],
                description: [
                    "Divide and find the quotient and the remainder.",
                    "Divide y encuentra el cociente y el resto.",
                    "Zatitu eta aurkitu zatidura eta hondarra.",
                    "Divideix i troba el quocient i el residu.",
                    "Divide e atopa o cociente e o resto.",
                ],
            },
        ],
    },
    WorldDef {
        key: "fractions_decimals",
        title: [
            "Fractions & decimals",
            "Fracciones y decimales",
            "Zatikiak eta hamartarrak",
            "Fraccions i decimals",
            "Fraccións e decimais",
        ],
        description: [
            "Understand, compare and calculate with fractions and decimals.",
            "Entiende, compara y calcula con fracciones y decimales.",
            "Ulertu eta alderatu zatikiak eta zenbaki hamartarrak, eta egin kalkuluak haiekin.",
            "Entén, compara i calcula amb fraccions i decimals.",
            "Entende, compara e calcula con fraccións e decimais.",
        ],
        skills: &[
            SkillDef {
                key: "fraction_of_shape",
                title: [
                    "What fraction is it?",
                    "¿Qué fracción es?",
                    "Zer zatiki da?",
                    "Quina fracció és?",
                    "Que fracción é?",
                ],
                description: [
                    "Name the fraction of a shape that is shaded.",
                    "Di qué fracción de una figura está coloreada.",
                    "Esan irudi baten zer zatiki dagoen koloreztatuta.",
                    "Digues quina fracció d’una figura està pintada.",
                    "Di que fracción dunha figura está coloreada.",
                ],
            },
            SkillDef {
                key: "equivalent_fractions",
                title: [
                    "Equivalent fractions",
                    "Fracciones equivalentes",
                    "Zatiki baliokideak",
                    "Fraccions equivalents",
                    "Fraccións equivalentes",
                ],
                description: [
                    "Find the missing numerator or denominator.",
                    "Encuentra el numerador o el denominador que falta.",
                    "Aurkitu falta den zenbakitzailea edo izendatzailea.",
                    "Troba el numerador o el denominador que falta.",
                    "Atopa o numerador ou o denominador que falta.",
                ],
            },
            SkillDef {
                key: "simplify_fractions",
                title: [
                    "Simplify fractions",
                    "Simplificar fracciones",
                    "Zatikiak sinplifikatu",
                    "Simplificar fraccions",
                    "Simplificar fraccións",
                ],
                description: [
                    "Simplify fractions to lowest terms.",
                    "Simplifica fracciones hasta llegar a la fracción irreducible.",
                    "Sinplifikatu zatikiak, zatiki laburtezina lortu arte.",
                    "Simplifica fraccions fins a arribar a la fracció irreductible.",
                    "Simplifica fraccións ata chegar á fracción irredutible.",
                ],
            },
            SkillDef {
                key: "compare_fractions",
                title: [
                    "Compare fractions",
                    "Comparar fracciones",
                    "Zatikiak alderatu",
                    "Comparar fraccions",
                    "Comparar fraccións",
                ],
                description: [
                    "Use <, > and = with fractions.",
                    "Usa <, > e = con fracciones.",
                    "Erabili <, > eta = zatikiekin.",
                    "Fes servir <, > i = amb fraccions.",
                    "Usa <, > e = con fraccións.",
                ],
            },
            SkillDef {
                key: "add_sub_fractions",
                title: [
                    "Add and subtract fractions",
                    "Sumar y restar fracciones",
                    "Zatikiak batu eta kendu",
                    "Sumar i restar fraccions",
                    "Sumar e restar fraccións",
                ],
                description: [
                    "With the same denominator and with different denominators.",
                    "Con el mismo denominador y con denominadores distintos.",
                    "Izendatzaile berarekin eta izendatzaile desberdinekin.",
                    "Amb el mateix denominador i amb denominadors diferents.",
                    "Co mesmo denominador e con denominadores distintos.",
                ],
            },
            SkillDef {
                key: "decimals_fractions",
                title: [
                    "Decimals and fractions",
                    "Decimales y fracciones",
                    "Hamartarrak eta zatikiak",
                    "Decimals i fraccions",
                    "Decimais e fraccións",
                ],
                description: [
                    "Convert decimals to fractions and fractions to decimals.",
                    "Convierte decimales en fracciones y fracciones en decimales.",
                    "Bihurtu zenbaki hamartarrak zatiki eta zatikiak zenbaki hamartar.",
                    "Converteix decimals en fraccions i fraccions en decimals.",
                    "Converte decimais en fraccións e fraccións en decimais.",
                ],
            },
        ],
    },
    WorldDef {
        key: "percent_ratio",
        title: [
            "Percentages & ratios",
            "Porcentajes y razones",
            "Ehunekoak eta arrazoiak",
            "Percentatges i raons",
            "Porcentaxes e razóns",
        ],
        description: [
            "Percentages, discounts, ratios and the rule of three.",
            "Porcentajes, descuentos, razones y regla de tres.",
            "Ehunekoak, deskontuak, arrazoiak eta hiruko erregela.",
            "Percentatges, descomptes, raons i regla de tres.",
            "Porcentaxes, descontos, razóns e regra de tres.",
        ],
        skills: &[
            SkillDef {
                key: "percent_to_fraction_decimal",
                title: [
                    "Percentages, fractions and decimals",
                    "Porcentajes, fracciones y decimales",
                    "Ehunekoak, zatikiak eta hamartarrak",
                    "Percentatges, fraccions i decimals",
                    "Porcentaxes, fraccións e decimais",
                ],
                description: [
                    "Write a percentage as a fraction or a decimal, and the other way round.",
                    "Escribe un porcentaje como fracción o como decimal, y al revés.",
                    "Idatzi ehuneko bat zatiki edo zenbaki hamartar gisa, eta alderantziz.",
                    "Escriu un percentatge com a fracció o com a decimal, i a l’inrevés.",
                    "Escribe unha porcentaxe como fracción ou como decimal, e á inversa.",
                ],
            },
            SkillDef {
                key: "percent_of_number",
                title: [
                    "Percentage of a number",
                    "Porcentaje de un número",
                    "Zenbaki baten ehunekoa",
                    "Percentatge d’un nombre",
                    "Porcentaxe dun número",
                ],
                description: [
                    "Work out 10%, 25%, 50% and more of a quantity.",
                    "Calcula el 10 %, el 25 %, el 50 % y más de una cantidad.",
                    "Kalkulatu kantitate baten % 10, % 25, % 50 eta gehiago.",
                    "Calcula el 10 %, el 25 %, el 50 % i més d’una quantitat.",
                    "Calcula o 10 %, o 25 %, o 50 % e máis dunha cantidade.",
                ],
            },
            SkillDef {
                key: "percent_change",
                title: [
                    "Percentage increase and decrease",
                    "Aumentos y descuentos porcentuales",
                    "Ehuneko igoerak eta jaitsierak",
                    "Augments i descomptes percentuals",
                    "Aumentos e descontos porcentuais",
                ],
                description: [
                    "Find the final price after a percentage increase or discount.",
                    "Calcula el precio final tras un aumento o un descuento.",
                    "Kalkulatu azken prezioa, ehuneko igoera edo deskontu baten ondoren.",
                    "Calcula el preu final després d’un augment o d’un descompte.",
                    "Calcula o prezo final despois dun aumento ou dun desconto.",
                ],
            },
            SkillDef {
                key: "ratios",
                title: [
                    "Ratios",
                    "Razones",
                    "Arrazoiak",
                    "Raons",
                    "Razóns",
                ],
                description: [
                    "Simplify ratios and find equivalent ratios.",
                    "Simplifica razones y encuentra razones equivalentes.",
                    "Sinplifikatu arrazoiak eta aurkitu arrazoi baliokideak.",
                    "Simplifica raons i troba raons equivalents.",
                    "Simplifica razóns e atopa razóns equivalentes.",
                ],
            },
            SkillDef {
                key: "proportions",
                title: [
                    "Proportions",
                    "Proporciones",
                    "Proportzioak",
                    "Proporcions",
                    "Proporcións",
                ],
                description: [
                    "Solve problems with the rule of three.",
                    "Resuelve problemas con la regla de tres.",
                    "Ebatzi problemak hiruko erregelarekin.",
                    "Resol problemes amb la regla de tres.",
                    "Resolve problemas coa regra de tres.",
                ],
            },
        ],
    },
    WorldDef {
        key: "integers_powers",
        title: [
            "Integers & powers",
            "Números enteros y potencias",
            "Zenbaki osoak eta berreketak",
            "Nombres enters i potències",
            "Números enteiros e potencias",
        ],
        description: [
            "Negative numbers, order of operations, powers and square roots.",
            "Números negativos, jerarquía de las operaciones, potencias y raíces cuadradas.",
            "Zenbaki negatiboak, eragiketen hierarkia, berreketak eta erro karratuak.",
            "Nombres negatius, jerarquia de les operacions, potències i arrels quadrades.",
            "Números negativos, xerarquía das operacións, potencias e raíces cadradas.",
        ],
        skills: &[
            SkillDef {
                key: "compare_integers",
                title: [
                    "Compare integers",
                    "Comparar números enteros",
                    "Zenbaki osoak alderatu",
                    "Comparar nombres enters",
                    "Comparar números enteiros",
                ],
                description: [
                    "Compare and order positive and negative numbers.",
                    "Compara y ordena números positivos y negativos.",
                    "Alderatu eta ordenatu zenbaki positiboak eta negatiboak.",
                    "Compara i ordena nombres positius i negatius.",
                    "Compara e ordena números positivos e negativos.",
                ],
            },
            SkillDef {
                key: "add_sub_integers",
                title: [
                    "Add and subtract integers",
                    "Sumar y restar enteros",
                    "Zenbaki osoak batu eta kendu",
                    "Sumar i restar enters",
                    "Sumar e restar enteiros",
                ],
                description: [
                    "Add and subtract with negative numbers.",
                    "Suma y resta con números negativos.",
                    "Batu eta kendu zenbaki negatiboekin.",
                    "Suma i resta amb nombres negatius.",
                    "Suma e resta con números negativos.",
                ],
            },
            SkillDef {
                key: "mul_div_integers",
                title: [
                    "Multiply and divide integers",
                    "Multiplicar y dividir enteros",
                    "Zenbaki osoak biderkatu eta zatitu",
                    "Multiplicar i dividir enters",
                    "Multiplicar e dividir enteiros",
                ],
                description: [
                    "Use the rule of signs.",
                    "Aplica la regla de los signos.",
                    "Aplikatu zeinuen araua.",
                    "Aplica la regla dels signes.",
                    "Aplica a regra dos signos.",
                ],
            },
            SkillDef {
                key: "order_of_operations",
                title: [
                    "Order of operations",
                    "Jerarquía de las operaciones",
                    "Eragiketen hierarkia",
                    "Jerarquia de les operacions",
                    "Xerarquía das operacións",
                ],
                description: [
                    "Brackets first, then powers, then × and ÷, then + and −.",
                    "Primero los paréntesis, luego las potencias, después × y ÷, y al final + y −.",
                    "Lehenik parentesiak, gero berreketak, ondoren × eta ÷, eta azkenik + eta −.",
                    "Primer els parèntesis, després les potències, llavors × i ÷ i, al final, + i −.",
                    "Primeiro as parénteses, despois as potencias, logo × e ÷ e, ao final, + e −.",
                ],
            },
            SkillDef {
                key: "powers",
                title: [
                    "Powers",
                    "Potencias",
                    "Berreketak",
                    "Potències",
                    "Potencias",
                ],
                description: [
                    "Powers, including exponents 0 and 1 and powers of 10.",
                    "Potencias, también con exponente 0 y 1, y potencias de 10.",
                    "Berreketak, 0 eta 1 berretzaileak eta 10en berreketak barne.",
                    "Potències, també amb exponent 0 i 1, i potències de 10.",
                    "Potencias, tamén con expoñente 0 e 1, e potencias de 10.",
                ],
            },
            SkillDef {
                key: "square_roots",
                title: [
                    "Square roots",
                    "Raíces cuadradas",
                    "Erro karratuak",
                    "Arrels quadrades",
                    "Raíces cadradas",
                ],
                description: [
                    "Square roots of perfect squares, and estimates for the rest.",
                    "Raíces cuadradas de cuadrados perfectos y estimaciones para el resto.",
                    "Karratu perfektuen erro karratuak, eta besteen hurbilketak.",
                    "Arrels quadrades de quadrats perfectes i estimacions per a la resta.",
                    "Raíces cadradas de cadrados perfectos e estimacións para o resto.",
                ],
            },
        ],
    },
];

/// Upsert all worlds and skills by key. Safe to run on every startup.
pub async fn seed(pool: &PgPool) -> anyhow::Result<()> {
    let mut tx = pool.begin().await?;
    for (wi, w) in WORLDS.iter().enumerate() {
        let world_id: i32 = sqlx::query_scalar(
            "INSERT INTO worlds (key, ord, title, description) VALUES ($1, $2, $3, $4)
             ON CONFLICT (key) DO UPDATE
               SET ord = EXCLUDED.ord, title = EXCLUDED.title, description = EXCLUDED.description
             RETURNING id",
        )
        .bind(w.key)
        .bind(wi as i32 + 1)
        .bind(sqlx::types::Json(l(&w.title)))
        .bind(sqlx::types::Json(l(&w.description)))
        .fetch_one(&mut *tx)
        .await?;

        for (si, s) in w.skills.iter().enumerate() {
            sqlx::query(
                "INSERT INTO skills (key, world_id, ord, title, description) VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (key) DO UPDATE
                   SET world_id = EXCLUDED.world_id, ord = EXCLUDED.ord,
                       title = EXCLUDED.title, description = EXCLUDED.description",
            )
            .bind(s.key)
            .bind(world_id)
            .bind(si as i32 + 1)
            .bind(sqlx::types::Json(l(&s.title)))
            .bind(sqlx::types::Json(l(&s.description)))
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    tracing::info!(worlds = WORLDS.len(), "curriculum seeded");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn keys_unique_and_texts_present() {
        let mut keys = HashSet::new();
        for w in WORLDS {
            assert!(keys.insert(w.key), "duplicate world key {}", w.key);
            assert!((4..=6).contains(&w.skills.len()));
            for t in w.title.iter().chain(w.description.iter()) {
                assert!(!t.is_empty());
            }
        }
        let mut skeys = HashSet::new();
        for s in WORLDS.iter().flat_map(|w| w.skills.iter()) {
            assert!(skeys.insert(s.key), "duplicate skill key {}", s.key);
            for t in s.title.iter().chain(s.description.iter()) {
                assert!(!t.is_empty());
            }
        }
    }

    #[test]
    fn every_text_has_five_languages() {
        let all = WORLDS
            .iter()
            .flat_map(|w| [l(&w.title), l(&w.description)])
            .chain(
                WORLDS
                    .iter()
                    .flat_map(|w| w.skills.iter())
                    .flat_map(|s| [l(&s.title), l(&s.description)]),
            );
        let mut n = 0;
        for t in all {
            for s in t.all() {
                assert!(!s.trim().is_empty(), "{t:?}");
            }
            // Catalan is never a copy of the Spanish text.
            assert_ne!(t.ca, t.es, "{t:?}");
            let v = serde_json::to_value(&t).unwrap();
            assert_eq!(v.as_object().unwrap().len(), 5);
            n += 1;
        }
        assert_eq!(n, 2 * 6 + 2 * 32);
    }

    #[test]
    fn catalan_and_galician_maths_vocabulary() {
        let pv = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter())
            .find(|s| s.key == "place_value")
            .unwrap();
        assert_eq!(pv.title[3], "Desenes i unitats");
        assert_eq!(pv.title[4], "Decenas e unidades");
        let dr = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter())
            .find(|s| s.key == "division_remainder")
            .unwrap();
        assert!(dr.description[3].contains("quocient") && dr.description[3].contains("residu"));
        assert!(dr.description[4].contains("cociente") && dr.description[4].contains("resto"));
        assert_eq!(WORLDS[2].title[3], "Multiplicació i divisió");
        assert_eq!(WORLDS[2].title[4], "Multiplicación e división");
    }

    #[test]
    fn cycle3_text_fixes_and_catalan_apostrophe() {
        let t = &WORLDS[2].skills[0].title;
        assert_eq!(t[3], "Taules del 2, del 5 i del 10");
        assert_eq!(t[4], "Táboas do 2, do 5 e do 10");
        for w in WORLDS {
            let texts = [w.title[3], w.description[3]]
                .into_iter()
                .chain(w.skills.iter().flat_map(|s| [s.title[3], s.description[3]]));
            for t in texts {
                assert!(!t.contains('\''), "ca text uses ASCII apostrophe: {t}");
            }
        }
    }

    #[test]
    fn worlds_4_to_6_appended_without_touching_old_keys() {
        let keys: Vec<&str> = WORLDS.iter().map(|w| w.key).collect();
        assert_eq!(
            keys,
            [
                "numbers",
                "addition_subtraction",
                "multiplication_division",
                "fractions_decimals",
                "percent_ratio",
                "integers_powers"
            ]
        );
        let skill_keys = |i: usize| WORLDS[i].skills.iter().map(|s| s.key).collect::<Vec<_>>();
        assert_eq!(
            skill_keys(0),
            [
                "count_to_20",
                "before_after",
                "compare_numbers",
                "place_value",
                "skip_counting"
            ]
        );
        assert_eq!(skill_keys(3).len(), 6);
        assert_eq!(skill_keys(4).len(), 5);
        assert_eq!(skill_keys(5).len(), 6);
        assert_eq!(WORLDS[5].skills[5].title[2], "Erro karratuak");
        assert_eq!(
            WORLDS[5].skills[4].title,
            [
                "Powers",
                "Potencias",
                "Berreketak",
                "Potències",
                "Potencias"
            ]
        );
    }

    /// Unlock chain over the real curriculum (ids assigned in order): world 3 → 4 → 5 → 6.
    #[test]
    fn unlock_chain_reaches_worlds_4_to_6() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let mut next = 0;
        let worlds: Vec<WorldSkills> = WORLDS
            .iter()
            .map(|w| WorldSkills {
                skill_ids: w
                    .skills
                    .iter()
                    .map(|_| {
                        next += 1;
                        next
                    })
                    .collect(),
            })
            .collect();
        let first_of = |wi: usize| worlds[wi].skill_ids[0];
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(3) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        // Everything up to world 3 with 2 stars except its last skill (1 star): world 4 locked.
        let last3 = *worlds[2].skill_ids.last().unwrap();
        stars.insert(last3, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first_of(3)));
        stars.insert(last3, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first_of(3)));
        assert!(!u.contains(&worlds[3].skill_ids[1]));
        assert!(!u.contains(&first_of(4)));
        for wi in 3..5 {
            for id in &worlds[wi].skill_ids {
                stars.insert(*id, 2);
            }
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(
                u.contains(&first_of(wi + 1)),
                "world {} should open",
                wi + 2
            );
        }
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&worlds[5].skill_ids[1]));
    }
}
