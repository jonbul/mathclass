//! Curriculum content (worlds → skills) and idempotent seeding.
//!
//! Worlds and skills are upserted by `key`, so later cycles can append worlds or edit texts
//! without touching ids (and therefore without breaking existing user progress).

use crate::l10n::L10n;
use sqlx::PgPool;

pub struct SkillDef {
    pub key: &'static str,
    pub title: [&'static str; 3],
    pub description: [&'static str; 3],
}

pub struct WorldDef {
    pub key: &'static str,
    pub title: [&'static str; 3],
    pub description: [&'static str; 3],
    pub skills: &'static [SkillDef],
}

fn l(t: &[&str; 3]) -> L10n {
    L10n::new(t[0], t[1], t[2])
}

/// All worlds in order. Text arrays are `[en, es, eu]`.
pub const WORLDS: &[WorldDef] = &[
    WorldDef {
        key: "numbers",
        title: ["Numbers", "Números", "Zenbakiak"],
        description: [
            "Count, compare and understand numbers.",
            "Cuenta, compara y entiende los números.",
            "Zenbatu, alderatu eta ulertu zenbakiak.",
        ],
        skills: &[
            SkillDef {
                key: "count_to_20",
                title: ["Count to 20", "Contar hasta 20", "Zenbatu 20 arte"],
                description: [
                    "Count objects up to 20.",
                    "Cuenta objetos hasta 20.",
                    "Zenbatu objektuak 20 arte.",
                ],
            },
            SkillDef {
                key: "before_after",
                title: [
                    "Before and after",
                    "Antes y después",
                    "Aurretik eta ondoren",
                ],
                description: [
                    "Find the number that comes before, after or in between.",
                    "Encuentra el número anterior, el siguiente o el de en medio.",
                    "Aurkitu aurreko zenbakia, hurrengoa edo tartekoa.",
                ],
            },
            SkillDef {
                key: "compare_numbers",
                title: ["Compare numbers", "Comparar números", "Zenbakiak alderatu"],
                description: [
                    "Use <, > and = and find the biggest or smallest number.",
                    "Usa <, > e = y encuentra el número mayor o el menor.",
                    "Erabili <, > eta = eta aurkitu zenbakirik handiena edo txikiena.",
                ],
            },
            SkillDef {
                key: "place_value",
                title: [
                    "Tens and ones",
                    "Decenas y unidades",
                    "Hamarrekoak eta unitateak",
                ],
                description: [
                    "Understand what each digit is worth.",
                    "Entiende cuánto vale cada cifra.",
                    "Ulertu zifra bakoitzak zenbat balio duen.",
                ],
            },
            SkillDef {
                key: "skip_counting",
                title: ["Number patterns", "Series numéricas", "Zenbaki-segidak"],
                description: [
                    "Count in 2s, 3s, 5s and 10s.",
                    "Cuenta de 2 en 2, de 3 en 3, de 5 en 5 y de 10 en 10.",
                    "Zenbatu binaka, hirunaka, bosnaka eta hamarnaka.",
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
        ],
        description: [
            "Add and take away, from small numbers up to 100.",
            "Suma y resta, desde números pequeños hasta 100.",
            "Batu eta kendu, zenbaki txikietatik 100 arte.",
        ],
        skills: &[
            SkillDef {
                key: "add_within_20",
                title: ["Addition to 20", "Sumas hasta 20", "Batuketak 20 arte"],
                description: [
                    "Add numbers with a total up to 20.",
                    "Suma números con un total de hasta 20.",
                    "Batu zenbakiak, guztira 20 arte.",
                ],
            },
            SkillDef {
                key: "sub_within_20",
                title: ["Subtraction to 20", "Restas hasta 20", "Kenketak 20 arte"],
                description: [
                    "Take away numbers within 20.",
                    "Resta números hasta 20.",
                    "Kendu zenbakiak 20 arte.",
                ],
            },
            SkillDef {
                key: "add_within_100",
                title: ["Addition to 100", "Sumas hasta 100", "Batuketak 100 arte"],
                description: [
                    "Add two-digit numbers, with and without carrying.",
                    "Suma números de dos cifras, con y sin llevadas.",
                    "Batu bi zifrako zenbakiak, eramanekin eta eramanik gabe.",
                ],
            },
            SkillDef {
                key: "sub_within_100",
                title: [
                    "Subtraction to 100",
                    "Restas hasta 100",
                    "Kenketak 100 arte",
                ],
                description: [
                    "Subtract two-digit numbers, with and without borrowing.",
                    "Resta números de dos cifras, con y sin llevadas.",
                    "Egin kenketak bi zifrako zenbakiekin, eramanekin eta eramanik gabe.",
                ],
            },
            SkillDef {
                key: "missing_number",
                title: [
                    "Missing number",
                    "El número que falta",
                    "Falta den zenbakia",
                ],
                description: [
                    "Find the missing number in additions and subtractions.",
                    "Encuentra el número que falta en sumas y restas.",
                    "Aurkitu batuketetan eta kenketetan falta den zenbakia.",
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
        ],
        description: [
            "Times tables, multiplying and sharing.",
            "Tablas de multiplicar, multiplicar y repartir.",
            "Biderketa-taulak, biderkatu eta banatu.",
        ],
        skills: &[
            SkillDef {
                key: "times_tables_2_5_10",
                title: [
                    "Times tables: 2, 5 and 10",
                    "Tablas del 2, 5 y 10",
                    "Biderketa-taulak: 2, 5 eta 10",
                ],
                description: [
                    "Learn the easiest times tables.",
                    "Aprende las tablas más fáciles.",
                    "Ikasi biderketa-taula errazenak.",
                ],
            },
            SkillDef {
                key: "times_tables",
                title: [
                    "All times tables",
                    "Todas las tablas",
                    "Biderketa-taula guztiak",
                ],
                description: [
                    "Practise the times tables from 1 to 10.",
                    "Practica las tablas del 1 al 10.",
                    "Landu biderketa-taulak 1etik 10era.",
                ],
            },
            SkillDef {
                key: "division_facts",
                title: ["Division facts", "Divisiones exactas", "Zatiketa zehatzak"],
                description: [
                    "Divide using the times tables you know.",
                    "Divide usando las tablas que ya sabes.",
                    "Zatitu dakizkizun biderketa-taulak erabiliz.",
                ],
            },
            SkillDef {
                key: "multiply_one_digit",
                title: [
                    "Multiply by one digit",
                    "Multiplicar por una cifra",
                    "Zifra bateko biderketak",
                ],
                description: [
                    "Multiply bigger numbers by a one-digit number.",
                    "Multiplica números grandes por un número de una cifra.",
                    "Biderkatu zenbaki handiagoak zifra bateko zenbaki batez.",
                ],
            },
            SkillDef {
                key: "division_remainder",
                title: [
                    "Division with remainder",
                    "División con resto",
                    "Hondarra duten zatiketak",
                ],
                description: [
                    "Divide and find the quotient and the remainder.",
                    "Divide y encuentra el cociente y el resto.",
                    "Zatitu eta aurkitu zatidura eta hondarra.",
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
}
