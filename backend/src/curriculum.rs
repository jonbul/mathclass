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
                    "Taules del 2, el 5 i el 10",
                    "Táboas do 2, o 5 e o 10",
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
                    "Practica les taules de l'1 al 10.",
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
                    "Multiplica nombres més grans per un nombre d'una xifra.",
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
            assert!((4..=5).contains(&w.skills.len()));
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
        assert_eq!(n, 2 * 3 + 2 * 15);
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
}
