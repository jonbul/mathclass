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

/// Skills appended to an existing world after players could already have finished it (cycle
/// 26). They unlock in their world like any other skill but do not gate the next world, so
/// adding them never re-locks a world a player had opened (docs/API.md "Unlock rules").
pub const EXTRA_SKILLS: &[&str] = &[
    "money_change",
    "time_clock",
    "measurement_units",
    "sequences",
    "transformations",
];

/// Skills inserted in the middle of a released world (cycle 37), at their natural place in the
/// curriculum order. Like [`EXTRA_SKILLS`] they unlock after the previous skill of their world
/// (≥ 2 stars), and they gate nothing: neither the next skill of their world (it still unlocks
/// from the skill before them) nor the next world. So inserting one never re-locks a skill or
/// a world a player had opened (docs/API.md "Unlock rules").
pub const INSERTED_SKILLS: &[&str] = &["triangle_angle_sum"];

/// Everyday word problems (cycle 45), the last skill of worlds 2, 3, 4, 5, 7 and 8. Extra
/// skills too: they unlock from the last non-extra skill of their world and gate nothing.
pub const STORY_SKILLS: &[&str] = crate::word_problems::KEYS;

/// Linear programming (cycle 49), the last three skills of world 17. Extra skills too: they
/// unlock from `nonlinear_systems` and gate nothing, not even each other.
pub const LINPROG_SKILLS: &[&str] = crate::diagnosis::linprog::KEYS;

/// Whether a skill is an extra skill (appended in cycles 26, 45 and 49 or inserted in cycle 37): it
/// never gates another skill or world.
pub fn is_extra_skill(key: &str) -> bool {
    [EXTRA_SKILLS, INSERTED_SKILLS, STORY_SKILLS, LINPROG_SKILLS]
        .iter()
        .any(|l| l.contains(&key))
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
            // Extra skill (cycle 26): appended at the end, see `EXTRA_SKILLS`.
            SkillDef {
                key: "money_change",
                title: [
                    "Money and change",
                    "Dinero y cambio",
                    "Dirua eta itzulkina",
                    "Diners i canvi",
                    "Diñeiro e cambio",
                ],
                description: [
                    "Count coins, add prices and work out the change in euros.",
                    "Cuenta monedas, suma precios y calcula el cambio en euros.",
                    "Zenbatu txanponak, batu prezioak eta kalkulatu itzulkina eurotan.",
                    "Compta monedes, suma preus i calcula el canvi en euros.",
                    "Conta moedas, suma prezos e calcula o cambio en euros.",
                ],
            },
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_add_sub",
                title: [
                    "Everyday problems: adding and subtracting",
                    "Problemas: sumas y restas",
                    "Buruketak: batuketak eta kenketak",
                    "Problemes: sumes i restes",
                    "Problemas: sumas e restas",
                ],
                description: [
                    "Read a short story and decide whether to add or subtract.",
                    "Lee una historia corta y decide si hay que sumar o restar.",
                    "Irakurri istorio labur bat eta erabaki batu ala kendu egin behar den.",
                    "Llegeix una història curta i decideix si cal sumar o restar.",
                    "Le unha historia curta e decide se hai que sumar ou restar.",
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
            // Extra skill (cycle 26): appended at the end, see `EXTRA_SKILLS`.
            SkillDef {
                key: "time_clock",
                title: [
                    "Telling the time",
                    "Leer la hora",
                    "Ordua irakurri",
                    "Llegir l’hora",
                    "Ler a hora",
                ],
                description: [
                    "Read a clock, work out times before and after, and durations.",
                    "Lee el reloj, calcula horas antes y después, y duraciones.",
                    "Irakurri erlojua, kalkulatu lehenagoko eta geroagoko orduak eta iraupenak.",
                    "Llegeix el rellotge, calcula hores abans i després, i durades.",
                    "Le o reloxo, calcula horas antes e despois, e duracións.",
                ],
            },
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_mul_div",
                title: [
                    "Everyday problems: multiplying and dividing",
                    "Problemas: multiplicar y dividir",
                    "Buruketak: biderketak eta zatiketak",
                    "Problemes: multiplicar i dividir",
                    "Problemas: multiplicar e dividir",
                ],
                description: [
                    "Boxes, teams, tickets and shared costs, in one or two steps.",
                    "Cajas, equipos, entradas y gastos compartidos, en uno o dos pasos.",
                    "Kaxak, taldeak, sarrerak eta partekatutako gastuak, urrats batean edo bitan.",
                    "Capses, equips, entrades i despeses compartides, en un o dos passos.",
                    "Caixas, equipos, entradas e gastos compartidos, nun ou dous pasos.",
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
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_fractions",
                title: [
                    "Everyday problems: fractions",
                    "Problemas: fracciones",
                    "Buruketak: zatikiak",
                    "Problemes: fraccions",
                    "Problemas: fraccións",
                ],
                description: [
                    "Pizzas, recipes, money and walks with fractions.",
                    "Pizzas, recetas, dinero y rutas con fracciones.",
                    "Pizzak, errezetak, dirua eta ibilbideak, zatikiekin.",
                    "Pizzes, receptes, diners i rutes amb fraccions.",
                    "Pizzas, receitas, diñeiro e rutas con fraccións.",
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
            // Extra skill (cycle 26): appended at the end, see `EXTRA_SKILLS`.
            SkillDef {
                key: "measurement_units",
                title: [
                    "Units of measurement",
                    "Unidades de medida",
                    "Neurri-unitateak",
                    "Unitats de mesura",
                    "Unidades de medida",
                ],
                description: [
                    "Convert mm, cm, m and km, g and kg, ml and l, minutes and hours.",
                    "Convierte mm, cm, m y km, g y kg, ml y l, minutos y horas.",
                    "Bihurtu mm, cm, m eta km, g eta kg, ml eta l, minutuak eta orduak.",
                    "Converteix mm, cm, m i km, g i kg, ml i l, minuts i hores.",
                    "Converte mm, cm, m e km, g e kg, ml e l, minutos e horas.",
                ],
            },
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_percent",
                title: [
                    "Everyday problems: percentages and proportions",
                    "Problemas: porcentajes y proporciones",
                    "Buruketak: ehunekoak eta proportzioak",
                    "Problemes: percentatges i proporcions",
                    "Problemas: porcentaxes e proporcións",
                ],
                description: [
                    "Discounts, recipes, mixtures and units in real situations.",
                    "Descuentos, recetas, mezclas y unidades en situaciones reales.",
                    "Beherapenak, errezetak, nahasketak eta unitateak, benetako egoeretan.",
                    "Descomptes, receptes, barreges i unitats en situacions reals.",
                    "Descontos, receitas, mesturas e unidades en situacións reais.",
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
    WorldDef {
        key: "algebra_1",
        title: [
            "Algebra I",
            "Álgebra I",
            "Aljebra I",
            "Àlgebra I",
            "Álxebra I",
        ],
        description: [
            "Letters for numbers: expressions, like terms and equations.",
            "Letras en lugar de números: expresiones, términos semejantes y ecuaciones.",
            "Letrak zenbakien ordez: adierazpenak, antzeko gaiak eta ekuazioak.",
            "Lletres en lloc de nombres: expressions, termes semblants i equacions.",
            "Letras en lugar de números: expresións, termos semellantes e ecuacións.",
        ],
        skills: &[
            SkillDef {
                key: "evaluate_expressions",
                title: [
                    "Evaluate expressions",
                    "Valor de una expresión",
                    "Adierazpenen balioa",
                    "Valor d’una expressió",
                    "Valor dunha expresión",
                ],
                description: [
                    "Replace x with a number and work out the value.",
                    "Sustituye x por un número y calcula el valor.",
                    "Ordeztu x zenbaki batez eta kalkulatu balioa.",
                    "Substitueix x per un nombre i calcula el valor.",
                    "Substitúe x por un número e calcula o valor.",
                ],
            },
            SkillDef {
                key: "simplify_like_terms",
                title: [
                    "Like terms",
                    "Términos semejantes",
                    "Antzeko gaiak",
                    "Termes semblants",
                    "Termos semellantes",
                ],
                description: [
                    "Collect the x terms and the numbers: 3x + 2x − 4 = 5x − 4.",
                    "Agrupa los términos con x y los números: 3x + 2x − 4 = 5x − 4.",
                    "Bildu x duten gaiak eta zenbakiak: 3x + 2x − 4 = 5x − 4.",
                    "Agrupa els termes amb x i els nombres: 3x + 2x − 4 = 5x − 4.",
                    "Agrupa os termos con x e os números: 3x + 2x − 4 = 5x − 4.",
                ],
            },
            SkillDef {
                key: "one_step_equations",
                title: [
                    "One-step equations",
                    "Ecuaciones de un paso",
                    "Urrats bateko ekuazioak",
                    "Equacions d’un pas",
                    "Ecuacións dun paso",
                ],
                description: [
                    "Solve x + 7 = 12, 3x = 21 or x/4 = 5 with one inverse operation.",
                    "Resuelve x + 7 = 12, 3x = 21 o x/4 = 5 con una operación inversa.",
                    "Ebatzi x + 7 = 12, 3x = 21 edo x/4 = 5 alderantzizko eragiketa batekin.",
                    "Resol x + 7 = 12, 3x = 21 o x/4 = 5 amb una operació inversa.",
                    "Resolve x + 7 = 12, 3x = 21 ou x/4 = 5 cunha operación inversa.",
                ],
            },
            SkillDef {
                key: "two_step_equations",
                title: [
                    "Two-step equations",
                    "Ecuaciones de dos pasos",
                    "Bi urratseko ekuazioak",
                    "Equacions de dos passos",
                    "Ecuacións de dous pasos",
                ],
                description: [
                    "Solve equations like 2x + 3 = 11 in two steps.",
                    "Resuelve ecuaciones como 2x + 3 = 11 en dos pasos.",
                    "Ebatzi 2x + 3 = 11 bezalako ekuazioak bi urratsetan.",
                    "Resol equacions com 2x + 3 = 11 en dos passos.",
                    "Resolve ecuacións como 2x + 3 = 11 en dous pasos.",
                ],
            },
            SkillDef {
                key: "equations_negatives_fractions",
                title: [
                    "Negative and fraction solutions",
                    "Soluciones negativas y fraccionarias",
                    "Soluzio negatiboak eta zatikiak",
                    "Solucions negatives i fraccionàries",
                    "Solucións negativas e fraccionarias",
                ],
                description: [
                    "Equations whose solution is negative or a fraction, also with x on both sides.",
                    "Ecuaciones con solución negativa o fraccionaria, también con x a los dos lados.",
                    "Soluzio negatiboa edo zatikia duten ekuazioak, baita x bi aldeetan dagoenean ere.",
                    "Equacions amb solució negativa o fraccionària, també amb x als dos costats.",
                    "Ecuacións con solución negativa ou fraccionaria, tamén con x nos dous lados.",
                ],
            },
            // Extra skill (cycle 26): appended at the end, see `EXTRA_SKILLS`.
            SkillDef {
                key: "sequences",
                title: [
                    "Sequences",
                    "Sucesiones",
                    "Segidak",
                    "Successions",
                    "Sucesións",
                ],
                description: [
                    "Find the next term, a missing term and the n-th term of a sequence.",
                    "Encuentra el término siguiente, un término que falta y el término n-ésimo de una sucesión.",
                    "Aurkitu segida baten hurrengo gaia, falta den gai bat eta n-garren gaia.",
                    "Troba el terme següent, un terme que falta i el terme n-èsim d’una successió.",
                    "Atopa o termo seguinte, un termo que falta e o termo n-ésimo dunha sucesión.",
                ],
            },
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_equations",
                title: [
                    "Everyday problems: find the unknown",
                    "Problemas: encuentra la incógnita",
                    "Buruketak: aurkitu ezezaguna",
                    "Problemes: troba la incògnita",
                    "Problemas: acha a incógnita",
                ],
                description: [
                    "Read the story, call what you don’t know x and find it.",
                    "Lee la historia, llama x a lo que no sabes y encuéntralo.",
                    "Irakurri istorioa, deitu x ez dakizunari eta aurkitu.",
                    "Llegeix la història, anomena x el que no saps i troba-ho.",
                    "Le a historia, chama x ao que non sabes e áchao.",
                ],
            },
        ],
    },
    WorldDef {
        key: "geometry",
        title: [
            "Geometry",
            "Geometría",
            "Geometria",
            "Geometria",
            "Xeometría",
        ],
        description: [
            "Perimeter, area, circles, angles, Pythagoras and volume.",
            "Perímetro, área, círculos, ángulos, Pitágoras y volumen.",
            "Perimetroa, azalera, zirkuluak, angeluak, Pitagoras eta bolumena.",
            "Perímetre, àrea, cercles, angles, Pitàgores i volum.",
            "Perímetro, área, círculos, ángulos, Pitágoras e volume.",
        ],
        skills: &[
            SkillDef {
                key: "perimeter",
                title: [
                    "Perimeter",
                    "Perímetro",
                    "Perimetroa",
                    "Perímetre",
                    "Perímetro",
                ],
                description: [
                    "The length around rectangles, squares, triangles and L-shapes.",
                    "La longitud del contorno de rectángulos, cuadrados, triángulos y figuras en L.",
                    "Laukizuzenen, karratuen, triangeluen eta L itxurako irudien inguruko luzera.",
                    "La longitud del contorn de rectangles, quadrats, triangles i figures en L.",
                    "A lonxitude do contorno de rectángulos, cadrados, triángulos e figuras en L.",
                ],
            },
            SkillDef {
                key: "area_rect_triangle",
                title: [
                    "Area of rectangles and triangles",
                    "Área de rectángulos y triángulos",
                    "Laukizuzenen eta triangeluen azalera",
                    "Àrea de rectangles i triangles",
                    "Área de rectángulos e triángulos",
                ],
                description: [
                    "Length × width, and base × height ÷ 2.",
                    "Largo × ancho, y base × altura ÷ 2.",
                    "Luzera × zabalera, eta oinarria × altuera ÷ 2.",
                    "Llargada × amplada, i base × altura ÷ 2.",
                    "Longo × ancho, e base × altura ÷ 2.",
                ],
            },
            SkillDef {
                key: "area_circle_circumference",
                title: [
                    "Circles",
                    "Círculos",
                    "Zirkuluak",
                    "Cercles",
                    "Círculos",
                ],
                description: [
                    "Circumference and area of a circle with π ≈ 3.14.",
                    "Longitud de la circunferencia y área del círculo con π ≈ 3,14.",
                    "Zirkunferentziaren luzera eta zirkuluaren azalera, π ≈ 3,14 erabiliz.",
                    "Longitud de la circumferència i àrea del cercle amb π ≈ 3,14.",
                    "Lonxitude da circunferencia e área do círculo con π ≈ 3,14.",
                ],
            },
            SkillDef {
                key: "angles",
                title: [
                    "Angles",
                    "Ángulos",
                    "Angeluak",
                    "Angles",
                    "Ángulos",
                ],
                description: [
                    "Angles on a line, around a point, in a triangle and vertically opposite.",
                    "Ángulos sobre una recta, alrededor de un punto, en un triángulo y opuestos por el vértice.",
                    "Zuzen baten gaineko angeluak, puntu baten ingurukoak, triangelu batekoak eta erpinez aurkakoak.",
                    "Angles sobre una recta, al voltant d’un punt, en un triangle i oposats pel vèrtex.",
                    "Ángulos sobre unha recta, arredor dun punto, nun triángulo e opostos polo vértice.",
                ],
            },
            // Inserted skill (cycle 37): right after `angles`, see `INSERTED_SKILLS`.
            SkillDef {
                key: "triangle_angle_sum",
                title: [
                    "Angles of a triangle",
                    "Ángulos de un triángulo",
                    "Triangelu baten angeluak",
                    "Angles d’un triangle",
                    "Ángulos dun triángulo",
                ],
                description: [
                    "The three angles of a triangle add up to 180°: missing angles, special triangles and exterior angles.",
                    "Los tres ángulos de un triángulo suman 180°: ángulos que faltan, triángulos especiales y ángulos exteriores.",
                    "Triangelu baten hiru angeluen batura 180° da: falta diren angeluak, triangelu bereziak eta kanpo-angeluak.",
                    "Els tres angles d’un triangle sumen 180°: angles que falten, triangles especials i angles exteriors.",
                    "Os tres ángulos dun triángulo suman 180°: ángulos que faltan, triángulos especiais e ángulos exteriores.",
                ],
            },
            SkillDef {
                key: "pythagoras",
                title: [
                    "Pythagoras’ theorem",
                    "Teorema de Pitágoras",
                    "Pitagorasen teorema",
                    "Teorema de Pitàgores",
                    "Teorema de Pitágoras",
                ],
                description: [
                    "Find a side of a right triangle: a² + b² = c².",
                    "Halla un lado de un triángulo rectángulo: a² + b² = c².",
                    "Aurkitu triangelu angeluzuzen baten alde bat: a² + b² = c².",
                    "Troba un costat d’un triangle rectangle: a² + b² = c².",
                    "Acha un lado dun triángulo rectángulo: a² + b² = c².",
                ],
            },
            SkillDef {
                key: "volume_cuboid",
                title: [
                    "Volume of cuboids",
                    "Volumen de ortoedros",
                    "Ortoedroen bolumena",
                    "Volum d’ortoedres",
                    "Volume de ortoedros",
                ],
                description: [
                    "Length × width × height, also for cubes.",
                    "Largo × ancho × alto, también para cubos.",
                    "Luzera × zabalera × altuera, baita kuboentzat ere.",
                    "Llargada × amplada × alçada, també per a cubs.",
                    "Longo × ancho × alto, tamén para cubos.",
                ],
            },
            // Extra skill (cycle 26): appended at the end, see `EXTRA_SKILLS`.
            SkillDef {
                key: "transformations",
                title: [
                    "Transformations",
                    "Transformaciones",
                    "Transformazioak",
                    "Transformacions",
                    "Transformacións",
                ],
                description: [
                    "Translate, reflect and rotate points and shapes on a grid.",
                    "Traslada, refleja y gira puntos y figuras en una cuadrícula.",
                    "Lekualdatu, islatu eta biratu puntuak eta irudiak sare batean.",
                    "Trasllada, reflecteix i gira punts i figures en una quadrícula.",
                    "Traslada, reflicte e xira puntos e figuras nunha cuadrícula.",
                ],
            },
            // Everyday word problems (cycle 45): last, an extra skill, see `STORY_SKILLS`.
            SkillDef {
                key: "problems_geometry",
                title: [
                    "Everyday problems: geometry",
                    "Problemas: geometría",
                    "Buruketak: geometria",
                    "Problemes: geometria",
                    "Problemas: xeometría",
                ],
                description: [
                    "Fences, floors, boxes, wheels and shortcuts around you.",
                    "Vallas, suelos, cajas, ruedas y atajos a tu alrededor.",
                    "Hesiak, zoruak, kaxak, gurpilak eta lasterbideak zure inguruan.",
                    "Tanques, terres, capses, rodes i dreceres al teu voltant.",
                    "Valados, chans, caixas, rodas e atallos ao teu arredor.",
                ],
            },
        ],
    },
    WorldDef {
        key: "algebra_2",
        title: [
            "Algebra II & functions",
            "Álgebra II y funciones",
            "Aljebra II eta funtzioak",
            "Àlgebra II i funcions",
            "Álxebra II e funcións",
        ],
        description: [
            "Brackets, quadratic equations, lines and functions.",
            "Paréntesis, ecuaciones de segundo grado, rectas y funciones.",
            "Parentesiak, bigarren mailako ekuazioak, zuzenak eta funtzioak.",
            "Parèntesis, equacions de segon grau, rectes i funcions.",
            "Parénteses, ecuacións de segundo grao, rectas e funcións.",
        ],
        skills: &[
            SkillDef {
                key: "expand_factorise",
                title: [
                    "Expand and factorise",
                    "Desarrollar y factorizar",
                    "Garatu eta faktorizatu",
                    "Desenvolupar i factoritzar",
                    "Desenvolver e factorizar",
                ],
                description: [
                    "Multiply out brackets and write expressions as products.",
                    "Quita paréntesis y escribe expresiones como productos.",
                    "Kendu parentesiak eta idatzi adierazpenak biderkadura gisa.",
                    "Treu parèntesis i escriu expressions com a productes.",
                    "Quita parénteses e escribe expresións como produtos.",
                ],
            },
            SkillDef {
                key: "quadratic_equations",
                title: [
                    "Quadratic equations",
                    "Ecuaciones de segundo grado",
                    "Bigarren mailako ekuazioak",
                    "Equacions de segon grau",
                    "Ecuacións de segundo grao",
                ],
                description: [
                    "Solve x² equations by factorising: two solutions.",
                    "Resuelve ecuaciones con x² factorizando: dos soluciones.",
                    "Ebatzi x²-dun ekuazioak faktorizatuz: bi soluzio.",
                    "Resol equacions amb x² factoritzant: dues solucions.",
                    "Resolve ecuacións con x² factorizando: dúas solucións.",
                ],
            },
            SkillDef {
                key: "linear_functions",
                title: [
                    "Linear functions",
                    "Funciones lineales",
                    "Funtzio linealak",
                    "Funcions lineals",
                    "Funcións lineais",
                ],
                description: [
                    "Slope and intercept of a line from two points or a graph.",
                    "Pendiente y ordenada en el origen de una recta a partir de dos puntos o de una gráfica.",
                    "Zuzen baten malda eta jatorriko ordenatua, bi puntutatik edo grafiko batetik.",
                    "Pendent i ordenada a l’origen d’una recta a partir de dos punts o d’una gràfica.",
                    "Pendente e ordenada na orixe dunha recta a partir de dous puntos ou dunha gráfica.",
                ],
            },
            SkillDef {
                key: "function_values",
                title: [
                    "Function values",
                    "Valores de una función",
                    "Funtzio baten balioak",
                    "Valors d’una funció",
                    "Valores dunha función",
                ],
                description: [
                    "Work out f(x) for a number, also f(g(x)).",
                    "Calcula f(x) para un número, también f(g(x)).",
                    "Kalkulatu f(x) zenbaki baterako, baita f(g(x)) ere.",
                    "Calcula f(x) per a un nombre, també f(g(x)).",
                    "Calcula f(x) para un número, tamén f(g(x)).",
                ],
            },
            SkillDef {
                key: "simultaneous_equations",
                title: [
                    "Simultaneous equations",
                    "Sistemas de ecuaciones",
                    "Ekuazio-sistemak",
                    "Sistemes d’equacions",
                    "Sistemas de ecuacións",
                ],
                description: [
                    "Two equations, two unknowns: find x and y.",
                    "Dos ecuaciones, dos incógnitas: halla x e y.",
                    "Bi ekuazio, bi ezezagun: aurkitu x eta y.",
                    "Dues equacions, dues incògnites: troba x i y.",
                    "Dúas ecuacións, dúas incógnitas: acha x e y.",
                ],
            },
        ],
    },
    WorldDef {
        key: "trigonometry",
        title: [
            "Trigonometry",
            "Trigonometría",
            "Trigonometria",
            "Trigonometria",
            "Trigonometría",
        ],
        description: [
            "Sine, cosine and tangent: sides and angles of triangles.",
            "Seno, coseno y tangente: lados y ángulos de triángulos.",
            "Sinua, kosinua eta tangentea: triangeluen aldeak eta angeluak.",
            "Sinus, cosinus i tangent: costats i angles de triangles.",
            "Seno, coseno e tanxente: lados e ángulos de triángulos.",
        ],
        skills: &[
            SkillDef {
                key: "trig_ratios_right_triangle",
                title: [
                    "Trigonometric ratios",
                    "Razones trigonométricas",
                    "Arrazoi trigonometrikoak",
                    "Raons trigonomètriques",
                    "Razóns trigonométricas",
                ],
                description: [
                    "sin, cos and tan as fractions of the sides of a right triangle.",
                    "sin, cos y tan como fracciones de los lados de un triángulo rectángulo.",
                    "sin, cos eta tan triangelu zuzen baten aldeen zatiki gisa.",
                    "sin, cos i tan com a fraccions dels costats d’un triangle rectangle.",
                    "sin, cos e tan como fraccións dos lados dun triángulo rectángulo.",
                ],
            },
            SkillDef {
                key: "find_side",
                title: [
                    "Find a side",
                    "Hallar un lado",
                    "Alde bat aurkitu",
                    "Trobar un costat",
                    "Achar un lado",
                ],
                description: [
                    "Use an angle and a side to find another side (SOHCAHTOA).",
                    "Usa un ángulo y un lado para hallar otro lado.",
                    "Erabili angelu bat eta alde bat beste alde bat aurkitzeko.",
                    "Fes servir un angle i un costat per trobar-ne un altre.",
                    "Usa un ángulo e un lado para achar outro lado.",
                ],
            },
            SkillDef {
                key: "find_angle",
                title: [
                    "Find an angle",
                    "Hallar un ángulo",
                    "Angelu bat aurkitu",
                    "Trobar un angle",
                    "Achar un ángulo",
                ],
                description: [
                    "Use two sides and sin⁻¹, cos⁻¹ or tan⁻¹ to find an angle.",
                    "Usa dos lados y sin⁻¹, cos⁻¹ o tan⁻¹ para hallar un ángulo.",
                    "Erabili bi alde eta sin⁻¹, cos⁻¹ edo tan⁻¹ angelu bat aurkitzeko.",
                    "Fes servir dos costats i sin⁻¹, cos⁻¹ o tan⁻¹ per trobar un angle.",
                    "Usa dous lados e sin⁻¹, cos⁻¹ ou tan⁻¹ para achar un ángulo.",
                ],
            },
            SkillDef {
                key: "special_angles",
                title: [
                    "Special angles",
                    "Ángulos notables",
                    "Angelu bereziak",
                    "Angles notables",
                    "Ángulos notables",
                ],
                description: [
                    "Exact values of sin, cos and tan at 30°, 45° and 60°.",
                    "Valores exactos de sin, cos y tan en 30°, 45° y 60°.",
                    "sin, cos eta tan-en balio zehatzak 30°, 45° eta 60°-tan.",
                    "Valors exactes de sin, cos i tan a 30°, 45° i 60°.",
                    "Valores exactos de sin, cos e tan en 30°, 45° e 60°.",
                ],
            },
            SkillDef {
                key: "sine_cosine_rule",
                title: [
                    "Sine and cosine rules",
                    "Teoremas del seno y del coseno",
                    "Sinuaren eta kosinuaren teoremak",
                    "Teoremes del sinus i del cosinus",
                    "Teoremas do seno e do coseno",
                ],
                description: [
                    "Sides and angles of triangles without a right angle.",
                    "Lados y ángulos de triángulos sin ángulo recto.",
                    "Angelu zuzenik gabeko triangeluen aldeak eta angeluak.",
                    "Costats i angles de triangles sense angle recte.",
                    "Lados e ángulos de triángulos sen ángulo recto.",
                ],
            },
        ],
    },
    WorldDef {
        key: "calculus",
        title: [
            "Calculus intro",
            "Introducción al cálculo",
            "Kalkuluaren sarrera",
            "Introducció al càlcul",
            "Introdución ao cálculo",
        ],
        description: [
            "Limits, derivatives and integrals of polynomials.",
            "Límites, derivadas e integrales de polinomios.",
            "Polinomioen limiteak, deribatuak eta integralak.",
            "Límits, derivades i integrals de polinomis.",
            "Límites, derivadas e integrais de polinomios.",
        ],
        skills: &[
            SkillDef {
                key: "limits_basic",
                title: [
                    "Limits",
                    "Límites",
                    "Limiteak",
                    "Límits",
                    "Límites",
                ],
                description: [
                    "Limits of polynomials and of fractions that give 0/0.",
                    "Límites de polinomios y de fracciones que dan 0/0.",
                    "Polinomioen eta 0/0 ematen duten zatikien limiteak.",
                    "Límits de polinomis i de fraccions que donen 0/0.",
                    "Límites de polinomios e de fraccións que dan 0/0.",
                ],
            },
            SkillDef {
                key: "derivative_power_rule",
                title: [
                    "Power rule",
                    "Regla de la potencia",
                    "Berreturaren erregela",
                    "Regla de la potència",
                    "Regra da potencia",
                ],
                description: [
                    "Differentiate polynomials and evaluate f′(a).",
                    "Deriva polinomios y calcula f′(a).",
                    "Deribatu polinomioak eta kalkulatu f′(a).",
                    "Deriva polinomis i calcula f′(a).",
                    "Deriva polinomios e calcula f′(a).",
                ],
            },
            SkillDef {
                key: "tangent_slope",
                title: [
                    "Tangent slope",
                    "Pendiente de la tangente",
                    "Ukitzailearen malda",
                    "Pendent de la tangent",
                    "Pendente da tanxente",
                ],
                description: [
                    "The slope and the line of the tangent at a point of a curve.",
                    "La pendiente y la recta tangente en un punto de una curva.",
                    "Kurba baten puntu bateko zuzen ukitzailea eta haren malda.",
                    "El pendent i la recta tangent en un punt d’una corba.",
                    "A pendente e a recta tanxente nun punto dunha curva.",
                ],
            },
            SkillDef {
                key: "stationary_points",
                title: [
                    "Stationary points",
                    "Puntos estacionarios",
                    "Puntu geldikorrak",
                    "Punts estacionaris",
                    "Puntos estacionarios",
                ],
                description: [
                    "Where f′(x) = 0: maximum and minimum points.",
                    "Donde f′(x) = 0: puntos máximos y mínimos.",
                    "f′(x) = 0 den tokian: puntu maximoak eta minimoak.",
                    "On f′(x) = 0: punts màxims i mínims.",
                    "Onde f′(x) = 0: puntos máximos e mínimos.",
                ],
            },
            SkillDef {
                key: "integral_basic",
                title: [
                    "Definite integrals",
                    "Integrales definidas",
                    "Integral mugatuak",
                    "Integrals definides",
                    "Integrais definidas",
                ],
                description: [
                    "Integrate polynomials between two limits.",
                    "Integra polinomios entre dos límites.",
                    "Integratu polinomioak bi mugaren artean.",
                    "Integra polinomis entre dos límits.",
                    "Integra polinomios entre dous límites.",
                ],
            },
        ],
    },
    WorldDef {
        key: "statistics",
        title: [
            "Statistics & probability",
            "Estadística y probabilidad",
            "Estatistika eta probabilitatea",
            "Estadística i probabilitat",
            "Estatística e probabilidade",
        ],
        description: [
            "Read data and charts, and work out how likely things are.",
            "Lee datos y gráficos, y calcula lo probable que es algo.",
            "Irakurri datuak eta grafikoak, eta kalkulatu zerbait zenbateraino den probablea.",
            "Llegeix dades i gràfics, i calcula com de probable és una cosa.",
            "Le datos e gráficos, e calcula o probable que é algo.",
        ],
        skills: &[
            SkillDef {
                key: "mean_median_mode",
                title: [
                    "Mean, median and mode",
                    "Media, mediana y moda",
                    "Batez bestekoa, mediana eta moda",
                    "Mitjana, mediana i moda",
                    "Media, mediana e moda",
                ],
                description: [
                    "The average, the middle value and the most common value of a list.",
                    "La media, el valor central y el valor más frecuente de una lista.",
                    "Zerrenda baten batez bestekoa, erdiko balioa eta balio ohikoena.",
                    "La mitjana, el valor central i el valor més freqüent d’una llista.",
                    "A media, o valor central e o valor máis frecuente dunha lista.",
                ],
            },
            SkillDef {
                key: "range_spread",
                title: [
                    "Range and spread",
                    "Recorrido y dispersión",
                    "Ibiltartea eta sakabanatzea",
                    "Recorregut i dispersió",
                    "Percorrido e dispersión",
                ],
                description: [
                    "How spread out the data is: largest minus smallest.",
                    "Lo dispersos que están los datos: mayor menos menor.",
                    "Datuak zenbateraino dauden sakabanatuta: handiena ken txikiena.",
                    "Com de disperses són les dades: el més gran menys el més petit.",
                    "O dispersos que están os datos: maior menos menor.",
                ],
            },
            SkillDef {
                key: "read_charts",
                title: [
                    "Bar charts and tables",
                    "Gráficos de barras y tablas",
                    "Barra-grafikoak eta taulak",
                    "Gràfics de barres i taules",
                    "Gráficos de barras e táboas",
                ],
                description: [
                    "Read bar charts, pictograms and tables.",
                    "Lee gráficos de barras, pictogramas y tablas.",
                    "Irakurri barra-grafikoak, piktogramak eta taulak.",
                    "Llegeix gràfics de barres, pictogrames i taules.",
                    "Le gráficos de barras, pictogramas e táboas.",
                ],
            },
            SkillDef {
                key: "pie_charts",
                title: [
                    "Pie charts",
                    "Gráficos de sectores",
                    "Sektore-grafikoak",
                    "Gràfics de sectors",
                    "Gráficos de sectores",
                ],
                description: [
                    "Fractions, percentages and amounts from a pie chart.",
                    "Fracciones, porcentajes y cantidades a partir de un gráfico de sectores.",
                    "Zatikiak, ehunekoak eta kopuruak sektore-grafiko batetik.",
                    "Fraccions, percentatges i quantitats a partir d’un gràfic de sectors.",
                    "Fraccións, porcentaxes e cantidades a partir dun gráfico de sectores.",
                ],
            },
            SkillDef {
                key: "probability_basic",
                title: [
                    "Probability",
                    "Probabilidad",
                    "Probabilitatea",
                    "Probabilitat",
                    "Probabilidade",
                ],
                description: [
                    "Dice, coins, spinners and bags: how likely is it?",
                    "Dados, monedas, ruletas y bolsas: ¿qué probabilidad hay?",
                    "Dadoak, txanponak, erruletak eta poltsak: zer probabilitate dago?",
                    "Daus, monedes, ruletes i bosses: quina probabilitat hi ha?",
                    "Dados, moedas, ruletas e bolsas: que probabilidade hai?",
                ],
            },
            SkillDef {
                key: "combined_events",
                title: [
                    "Combined events",
                    "Sucesos compuestos",
                    "Gertaera konposatuak",
                    "Esdeveniments compostos",
                    "Sucesos compostos",
                ],
                description: [
                    "Two things at once: count the outcomes and multiply probabilities.",
                    "Dos cosas a la vez: cuenta los resultados y multiplica probabilidades.",
                    "Bi gauza aldi berean: zenbatu emaitzak eta biderkatu probabilitateak.",
                    "Dues coses alhora: compta els resultats i multiplica probabilitats.",
                    "Dúas cousas á vez: conta os resultados e multiplica probabilidades.",
                ],
            },
        ],
    },
    WorldDef {
        key: "coordinates",
        title: [
            "Coordinate geometry & vectors",
            "Geometría analítica y vectores",
            "Geometria analitikoa eta bektoreak",
            "Geometria analítica i vectors",
            "Xeometría analítica e vectores",
        ],
        description: [
            "Points, lines and circles on a grid, and arrows you can add.",
            "Puntos, rectas y circunferencias en una cuadrícula, y flechas que se pueden sumar.",
            "Puntuak, zuzenak eta zirkunferentziak sare batean, eta batu daitezkeen geziak.",
            "Punts, rectes i circumferències en una quadrícula, i fletxes que es poden sumar.",
            "Puntos, rectas e circunferencias nunha cuadrícula, e frechas que se poden sumar.",
        ],
        skills: &[
            SkillDef {
                key: "distance_midpoint",
                title: [
                    "Distance and midpoint",
                    "Distancia y punto medio",
                    "Distantzia eta erdiko puntua",
                    "Distància i punt mitjà",
                    "Distancia e punto medio",
                ],
                description: [
                    "How far apart two points are, and the point halfway between them.",
                    "A qué distancia están dos puntos y el punto que queda en medio.",
                    "Bi puntu zenbateko distantziara dauden eta erdian dagoen puntua.",
                    "A quina distància són dos punts i el punt que queda al mig.",
                    "A que distancia están dous puntos e o punto que queda no medio.",
                ],
            },
            SkillDef {
                key: "line_equations",
                title: [
                    "Equations of lines",
                    "Ecuaciones de rectas",
                    "Zuzenen ekuazioak",
                    "Equacions de rectes",
                    "Ecuacións de rectas",
                ],
                description: [
                    "Slopes, y = mx + b, and parallel and perpendicular lines.",
                    "Pendientes, y = mx + b, y rectas paralelas y perpendiculares.",
                    "Maldak, y = mx + b, eta zuzen paraleloak eta perpendikularrak.",
                    "Pendents, y = mx + b, i rectes paral·leles i perpendiculars.",
                    "Pendentes, y = mx + b, e rectas paralelas e perpendiculares.",
                ],
            },
            SkillDef {
                key: "circles_plane",
                title: [
                    "Circles on the grid",
                    "Circunferencias en el plano",
                    "Zirkunferentziak planoan",
                    "Circumferències al pla",
                    "Circunferencias no plano",
                ],
                description: [
                    "Centre and radius from the equation, and points inside or outside.",
                    "Centro y radio a partir de la ecuación, y puntos dentro o fuera.",
                    "Zentroa eta erradioa ekuaziotik, eta barruko edo kanpoko puntuak.",
                    "Centre i radi a partir de l’equació, i punts dins o fora.",
                    "Centro e raio a partir da ecuación, e puntos dentro ou fóra.",
                ],
            },
            SkillDef {
                key: "vectors_basic",
                title: [
                    "Vectors",
                    "Vectores",
                    "Bektoreak",
                    "Vectors",
                    "Vectores",
                ],
                description: [
                    "Add, subtract and stretch arrows written as (x, y).",
                    "Suma, resta y alarga flechas escritas como (x, y).",
                    "Batu, kendu eta luzatu (x, y) gisa idatzitako geziak.",
                    "Suma, resta i allarga fletxes escrites com a (x, y).",
                    "Suma, resta e alonga frechas escritas como (x, y).",
                ],
            },
            SkillDef {
                key: "vector_length_dot",
                title: [
                    "Length and dot product",
                    "Módulo y producto escalar",
                    "Modulua eta biderkadura eskalarra",
                    "Mòdul i producte escalar",
                    "Módulo e produto escalar",
                ],
                description: [
                    "How long a vector is, the dot product, and perpendicular vectors.",
                    "Lo que mide un vector, el producto escalar y los vectores perpendiculares.",
                    "Bektore baten luzera, biderkadura eskalarra eta bektore perpendikularrak.",
                    "El que mesura un vector, el producte escalar i els vectors perpendiculars.",
                    "O que mide un vector, o produto escalar e os vectores perpendiculares.",
                ],
            },
        ],
    },
    WorldDef {
        key: "exp_log",
        title: [
            "Exponentials, logarithms & series",
            "Exponenciales, logaritmos y series",
            "Esponentzialak, logaritmoak eta serieak",
            "Exponencials, logaritmes i sèries",
            "Exponenciais, logaritmos e series",
        ],
        description: [
            "Powers that grow fast, the logarithms that undo them, and sums that go on and on.",
            "Potencias que crecen deprisa, los logaritmos que las deshacen y sumas que no se acaban.",
            "Azkar hazten diren berreturak, haiek desegiten dituzten logaritmoak eta amaitzen ez diren baturak.",
            "Potències que creixen de pressa, els logaritmes que les desfan i sumes que no s’acaben.",
            "Potencias que medran axiña, os logaritmos que as desfán e sumas que non rematan.",
        ],
        skills: &[
            SkillDef {
                key: "powers_exponent_rules",
                title: [
                    "Exponent rules",
                    "Reglas de los exponentes",
                    "Berretzaileen arauak",
                    "Regles dels exponents",
                    "Regras dos expoñentes",
                ],
                description: [
                    "Multiply, divide and raise powers; negative and fractional exponents.",
                    "Multiplica, divide y eleva potencias; exponentes negativos y fraccionarios.",
                    "Biderkatu, zatitu eta berretu berreturak; berretzaile negatiboak eta zatikiak.",
                    "Multiplica, divideix i eleva potències; exponents negatius i fraccionaris.",
                    "Multiplica, divide e eleva potencias; expoñentes negativos e fraccionarios.",
                ],
            },
            SkillDef {
                key: "log_basics",
                title: [
                    "Logarithms",
                    "Logaritmos",
                    "Logaritmoak",
                    "Logaritmes",
                    "Logaritmos",
                ],
                description: [
                    "Which power gives the number, and the rules of logarithms.",
                    "Qué potencia da el número, y las reglas de los logaritmos.",
                    "Zein berreturak ematen duen zenbakia, eta logaritmoen arauak.",
                    "Quina potència dona el nombre, i les regles dels logaritmes.",
                    "Que potencia dá o número, e as regras dos logaritmos.",
                ],
            },
            SkillDef {
                key: "exponential_equations",
                title: [
                    "Exponential equations",
                    "Ecuaciones exponenciales",
                    "Ekuazio esponentzialak",
                    "Equacions exponencials",
                    "Ecuacións exponenciais",
                ],
                description: [
                    "Find the unknown exponent, and solve simple logarithm equations.",
                    "Halla el exponente desconocido y resuelve ecuaciones logarítmicas sencillas.",
                    "Aurkitu berretzaile ezezaguna eta ebatzi ekuazio logaritmiko errazak.",
                    "Troba l’exponent desconegut i resol equacions logarítmiques senzilles.",
                    "Acha o expoñente descoñecido e resolve ecuacións logarítmicas sinxelas.",
                ],
            },
            SkillDef {
                key: "growth_decay",
                title: [
                    "Growth and decay",
                    "Crecimiento y decrecimiento",
                    "Hazkundea eta beherakada",
                    "Creixement i decreixement",
                    "Crecemento e decrecemento",
                ],
                description: [
                    "Doubling, halving and compound interest over time.",
                    "Duplicar, reducir a la mitad e interés compuesto con el tiempo.",
                    "Bikoiztu, erdira jaitsi eta interes konposatua denboran zehar.",
                    "Duplicar, reduir a la meitat i interès compost amb el temps.",
                    "Duplicar, reducir á metade e xuro composto co tempo.",
                ],
            },
            SkillDef {
                key: "series_sums",
                title: [
                    "Series",
                    "Series",
                    "Serieak",
                    "Sèries",
                    "Series",
                ],
                description: [
                    "Add up arithmetic and geometric sequences, even forever.",
                    "Suma progresiones aritméticas y geométricas, incluso infinitas.",
                    "Batu segida aritmetikoak eta geometrikoak, baita amaigabeak ere.",
                    "Suma progressions aritmètiques i geomètriques, fins i tot infinites.",
                    "Suma progresións aritméticas e xeométricas, mesmo infinitas.",
                ],
            },
        ],
    },
    WorldDef {
        key: "adv_calculus",
        title: [
            "Advanced calculus",
            "Cálculo avanzado",
            "Kalkulu aurreratua",
            "Càlcul avançat",
            "Cálculo avanzado",
        ],
        description: [
            "Product, quotient and chain rules, the best possible answers, areas under curves and equations of change.",
            "Reglas del producto, del cociente y de la cadena, las mejores soluciones posibles, áreas bajo curvas y ecuaciones del cambio.",
            "Biderkaduraren, zatiduraren eta katearen erregelak, ahalik eta soluziorik onenak, kurben azpiko azalerak eta aldaketaren ekuazioak.",
            "Regles del producte, del quocient i de la cadena, les millors solucions possibles, àrees sota corbes i equacions del canvi.",
            "Regras do produto, do cociente e da cadea, as mellores solucións posibles, áreas baixo curvas e ecuacións do cambio.",
        ],
        skills: &[
            SkillDef {
                key: "product_quotient_rule",
                title: [
                    "Product and quotient rules",
                    "Reglas del producto y del cociente",
                    "Biderkaduraren eta zatiduraren erregelak",
                    "Regles del producte i del quocient",
                    "Regras do produto e do cociente",
                ],
                description: [
                    "Differentiate products and quotients of polynomials.",
                    "Deriva productos y cocientes de polinomios.",
                    "Deribatu polinomioen biderkadurak eta zatidurak.",
                    "Deriva productes i quocients de polinomis.",
                    "Deriva produtos e cocientes de polinomios.",
                ],
            },
            SkillDef {
                key: "chain_rule",
                title: [
                    "Chain rule",
                    "Regla de la cadena",
                    "Katearen erregela",
                    "Derivada de funcions compostes",
                    "Regra da cadea",
                ],
                description: [
                    "Differentiate powers and roots of brackets, one layer at a time.",
                    "Deriva potencias y raíces de paréntesis, capa a capa.",
                    "Deribatu parentesien berreturak eta erroak, geruzaz geruza.",
                    "Deriva potències i arrels de parèntesis, capa a capa.",
                    "Deriva potencias e raíces de parénteses, capa a capa.",
                ],
            },
            SkillDef {
                key: "optimisation",
                title: [
                    "Optimisation",
                    "Optimización",
                    "Optimizazioa",
                    "Optimització",
                    "Optimización",
                ],
                description: [
                    "Find the biggest area or volume and the smallest cost.",
                    "Encuentra el área o el volumen más grande y el coste más pequeño.",
                    "Aurkitu azalera edo bolumen handiena eta kosturik txikiena.",
                    "Troba l’àrea o el volum més gran i el cost més petit.",
                    "Atopa a área ou o volume máis grande e o custo máis pequeno.",
                ],
            },
            SkillDef {
                key: "area_under_curve",
                title: [
                    "Areas under curves",
                    "Áreas bajo curvas",
                    "Kurben azpiko azalerak",
                    "Àrees sota corbes",
                    "Áreas baixo curvas",
                ],
                description: [
                    "Areas between a curve and the x-axis, and between two graphs.",
                    "Áreas entre una curva y el eje x, y entre dos gráficas.",
                    "Kurba baten eta x ardatzaren arteko azalerak, eta bi grafikoren artekoak.",
                    "Àrees entre una corba i l’eix x, i entre dues gràfiques.",
                    "Áreas entre unha curva e o eixe x, e entre dúas gráficas.",
                ],
            },
            SkillDef {
                key: "differential_equations_intro",
                title: [
                    "Differential equations",
                    "Ecuaciones diferenciales",
                    "Ekuazio diferentzialak",
                    "Equacions diferencials",
                    "Ecuacións diferenciais",
                ],
                description: [
                    "Find a function from how fast it changes.",
                    "Encuentra una función a partir de lo rápido que cambia.",
                    "Aurkitu funtzio bat zein azkar aldatzen den jakinda.",
                    "Troba una funció a partir de com de ràpid canvia.",
                    "Atopa unha función a partir de como de rápido cambia.",
                ],
            },
        ],
    },
    WorldDef {
        key: "logic_matrices",
        title: [
            "Logic, sets & matrices",
            "Lógica, conjuntos y matrices",
            "Logika, multzoak eta matrizeak",
            "Lògica, conjunts i matrius",
            "Lóxica, conxuntos e matrices",
        ],
        description: [
            "Sets and Venn diagrams, true or false statements, and tables of numbers that add, multiply and solve systems.",
            "Conjuntos y diagramas de Venn, enunciados verdaderos o falsos, y tablas de números que se suman, se multiplican y resuelven sistemas.",
            "Multzoak eta Venn diagramak, enuntziatu egiazkoak edo faltsuak, eta batu, biderkatu eta sistemak ebazten dituzten zenbaki-taulak.",
            "Conjunts i diagrames de Venn, enunciats vertaders o falsos, i taules de nombres que se sumen, es multipliquen i resolen sistemes.",
            "Conxuntos e diagramas de Venn, enunciados verdadeiros ou falsos, e táboas de números que se suman, se multiplican e resolven sistemas.",
        ],
        skills: &[
            SkillDef {
                key: "sets_venn",
                title: [
                    "Sets and Venn diagrams",
                    "Conjuntos y diagramas de Venn",
                    "Multzoak eta Venn diagramak",
                    "Conjunts i diagrames de Venn",
                    "Conxuntos e diagramas de Venn",
                ],
                description: [
                    "Union, intersection, difference and complement, and counting with Venn diagrams.",
                    "Unión, intersección, diferencia y complementario, y recuentos con diagramas de Venn.",
                    "Bildura, ebakidura, kendura eta osagarria, eta Venn diagramekin zenbatu.",
                    "Unió, intersecció, diferència i complementari, i recomptes amb diagrames de Venn.",
                    "Unión, intersección, diferenza e complementario, e recontos con diagramas de Venn.",
                ],
            },
            SkillDef {
                key: "logic_truth_tables",
                title: [
                    "Logic and truth tables",
                    "Lógica y tablas de verdad",
                    "Logika eta egia-taulak",
                    "Lògica i taules de veritat",
                    "Lóxica e táboas de verdade",
                ],
                description: [
                    "Not, and, or, if… then: decide when a statement is true.",
                    "No, y, o, si… entonces: decide cuándo un enunciado es verdadero.",
                    "Ez, eta, edo, baldin… orduan: erabaki noiz den egiazkoa enuntziatu bat.",
                    "No, i, o, si… aleshores: decideix quan un enunciat és vertader.",
                    "Non, e, ou, se… entón: decide cando un enunciado é verdadeiro.",
                ],
            },
            SkillDef {
                key: "matrix_operations",
                title: [
                    "Matrix operations",
                    "Operaciones con matrices",
                    "Matrizeekin eragiketak",
                    "Operacions amb matrius",
                    "Operacións con matrices",
                ],
                description: [
                    "Add and subtract matrices, multiply them by a number and transpose them.",
                    "Suma y resta matrices, multiplícalas por un número y trasponlas.",
                    "Batu eta kendu matrizeak, biderkatu zenbaki batez eta irauli.",
                    "Suma i resta matrius, multiplica-les per un nombre i transposa-les.",
                    "Suma e resta matrices, multiplícaas por un número e trasponas.",
                ],
            },
            SkillDef {
                key: "matrix_multiplication",
                title: [
                    "Matrix multiplication",
                    "Producto de matrices",
                    "Matrizeen biderkadura",
                    "Producte de matrius",
                    "Produto de matrices",
                ],
                description: [
                    "Multiply rows by columns, and see when a product exists and why AB is not BA.",
                    "Multiplica filas por columnas y descubre cuándo existe un producto y por qué AB no es BA.",
                    "Biderkatu errenkadak zutabeez, eta ikusi noiz dagoen biderkadura bat eta zergatik AB ez den BA.",
                    "Multiplica files per columnes i descobreix quan existeix un producte i per què AB no és BA.",
                    "Multiplica filas por columnas e descobre cando existe un produto e por que AB non é BA.",
                ],
            },
            SkillDef {
                key: "determinants_systems",
                title: [
                    "Determinants and systems",
                    "Determinantes y sistemas",
                    "Determinanteak eta sistemak",
                    "Determinants i sistemes",
                    "Determinantes e sistemas",
                ],
                description: [
                    "Determinants, inverse matrices and systems of equations with Cramer’s rule.",
                    "Determinantes, matrices inversas y sistemas de ecuaciones con la regla de Cramer.",
                    "Determinanteak, alderantzizko matrizeak eta ekuazio-sistemak Cramerren erregelarekin.",
                    "Determinants, matrius inverses i sistemes d’equacions amb la regla de Cramer.",
                    "Determinantes, matrices inversas e sistemas de ecuacións coa regra de Cramer.",
                ],
            },
        ],
    },
    WorldDef {
        key: "algebra_3",
        title: [
            "Algebra III",
            "Álgebra III",
            "Aljebra III",
            "Àlgebra III",
            "Álxebra III",
        ],
        description: [
            "Systems with three unknowns, Ruffini’s rule, and equations of degree 3 and 4, with fractions, with roots and in non-linear systems.",
            "Sistemas con tres incógnitas, la regla de Ruffini y ecuaciones de grado 3 y 4, con fracciones, con raíces y en sistemas no lineales.",
            "Hiru ezezaguneko sistemak, Ruffiniren erregela, eta 3. eta 4. mailako ekuazioak, zatikidunak, errodunak eta sistema ez-linealak.",
            "Sistemes amb tres incògnites, la regla de Ruffini i equacions de grau 3 i 4, amb fraccions, amb arrels i en sistemes no lineals.",
            "Sistemas con tres incógnitas, a regra de Ruffini e ecuacións de grao 3 e 4, con fraccións, con raíces e en sistemas non lineais.",
        ],
        skills: &[
            SkillDef {
                key: "linear_systems_three",
                title: [
                    "Systems with three unknowns",
                    "Sistemas con tres incógnitas",
                    "Hiru ezezaguneko sistemak",
                    "Sistemes amb tres incògnites",
                    "Sistemas con tres incógnitas",
                ],
                description: [
                    "Solve systems of three equations by substitution and elimination.",
                    "Resolver sistemas de tres ecuaciones por sustitución y por eliminación.",
                    "Hiru ekuazioko sistemak ebatzi, ordezkapenez eta ezabapenez.",
                    "Resoldre sistemes de tres equacions per substitució i per eliminació.",
                    "Resolver sistemas de tres ecuacións por substitución e por eliminación.",
                ],
            },
            SkillDef {
                key: "ruffini_division",
                title: [
                    "Ruffini’s rule",
                    "Regla de Ruffini",
                    "Ruffiniren erregela",
                    "La regla de Ruffini",
                    "Regra de Ruffini",
                ],
                description: [
                    "Divide a polynomial by x − a, find the remainder and the roots.",
                    "Dividir un polinomio entre x − a, hallar el resto y las raíces.",
                    "Polinomio bat x − a polinomioaz zatitu, hondarra eta erroak aurkitu.",
                    "Dividir un polinomi entre x − a, trobar el residu i les arrels.",
                    "Dividir un polinomio entre x − a, achar o resto e as raíces.",
                ],
            },
            SkillDef {
                key: "higher_degree_equations",
                title: [
                    "Equations of degree 3 and 4",
                    "Ecuaciones de grado 3 y 4",
                    "3. eta 4. mailako ekuazioak",
                    "Equacions de grau 3 i 4",
                    "Ecuacións de grao 3 e 4",
                ],
                description: [
                    "Solve them with Ruffini or by taking out a common factor.",
                    "Resolverlas con Ruffini o sacando factor común.",
                    "Ruffiniren bidez edo faktore komuna ateraz ebatzi.",
                    "Resoldre-les amb Ruffini o traient factor comú.",
                    "Resolvelas con Ruffini ou sacando factor común.",
                ],
            },
            SkillDef {
                key: "biquadratic_equations",
                title: [
                    "Biquadratic equations",
                    "Ecuaciones bicuadradas",
                    "Ekuazio birkarratuak",
                    "Equacions biquadrades",
                    "Ecuacións bicadradas",
                ],
                description: [
                    "Solve ax^4 + bx^2 + c = 0 with the substitution t = x^2.",
                    "Resolver ax^4 + bx^2 + c = 0 con el cambio t = x^2.",
                    "ax^4 + bx^2 + c = 0 ebatzi, t = x^2 aldagai-aldaketarekin.",
                    "Resoldre ax^4 + bx^2 + c = 0 amb el canvi t = x^2.",
                    "Resolver ax^4 + bx^2 + c = 0 co cambio t = x^2.",
                ],
            },
            SkillDef {
                key: "rational_equations",
                title: [
                    "Rational equations",
                    "Ecuaciones racionales",
                    "Ekuazio arrazionalak",
                    "Equacions racionals",
                    "Ecuacións racionais",
                ],
                description: [
                    "Equations with x in a denominator, and the values x cannot take.",
                    "Ecuaciones con x en el denominador y los valores que x no puede tomar.",
                    "x izendatzailean duten ekuazioak, eta x-k hartu ezin dituen balioak.",
                    "Equacions amb x al denominador i els valors que x no pot prendre.",
                    "Ecuacións con x no denominador e os valores que x non pode tomar.",
                ],
            },
            SkillDef {
                key: "irrational_equations",
                title: [
                    "Irrational equations",
                    "Ecuaciones irracionales",
                    "Ekuazio irrazionalak",
                    "Equacions irracionals",
                    "Ecuacións irracionais",
                ],
                description: [
                    "Equations with x under a square root, checking for false solutions.",
                    "Ecuaciones con x dentro de una raíz cuadrada, comprobando si hay soluciones falsas.",
                    "x erro karratu baten barruan duten ekuazioak, soluzio faltsurik dagoen egiaztatuz.",
                    "Equacions amb x dins d’una arrel quadrada, comprovant si hi ha solucions falses.",
                    "Ecuacións con x dentro dunha raíz cadrada, comprobando se hai solucións falsas.",
                ],
            },
            SkillDef {
                key: "nonlinear_systems",
                title: [
                    "Non-linear systems",
                    "Sistemas no lineales",
                    "Sistema ez-linealak",
                    "Sistemes no lineals",
                    "Sistemas non lineais",
                ],
                description: [
                    "Systems with x^2, y^2 or xy: a line and a parabola, sums, products and squares.",
                    "Sistemas con x^2, y^2 o xy: una recta y una parábola, sumas, productos y cuadrados.",
                    "x^2, y^2 edo xy duten sistemak: zuzen bat eta parabola bat, baturak, biderkadurak eta karratuak.",
                    "Sistemes amb x^2, y^2 o xy: una recta i una paràbola, sumes, productes i quadrats.",
                    "Sistemas con x^2, y^2 ou xy: unha recta e unha parábola, sumas, produtos e cadrados.",
                ],
            },
            // Linear programming (cycle 49): extra skills, see `LINPROG_SKILLS`.
            SkillDef {
                key: "linear_inequalities_plane",
                title: [
                    "Inequalities with two unknowns",
                    "Inecuaciones con dos incógnitas",
                    "Bi ezezaguneko inekuazioak",
                    "Inequacions amb dues incògnites",
                    "Inecuacións con dúas incógnitas",
                ],
                description: [
                    "The solutions of 2x + 3y ≤ 12 fill half of the plane: which half, and whether its border is included.",
                    "Las soluciones de 2x + 3y ≤ 12 llenan medio plano: cuál de los dos y si la frontera está incluida.",
                    "2x + 3y ≤ 12 inekuazioaren soluzioek planoaren erdia betetzen dute: bietako zein, eta muga barne dagoen ala ez.",
                    "Les solucions de 2x + 3y ≤ 12 omplen mig pla: quin dels dos i si la frontera hi està inclosa.",
                    "As solucións de 2x + 3y ≤ 12 enchen medio plano: cal dos dous e se a fronteira está incluída.",
                ],
            },
            SkillDef {
                key: "feasible_region",
                title: [
                    "The feasible region",
                    "La región factible",
                    "Eskualde bideragarria",
                    "La regió factible",
                    "A rexión factible",
                ],
                description: [
                    "The points that meet several inequalities at once: the region they form and its vertices.",
                    "Los puntos que cumplen varias inecuaciones a la vez: la región que forman y sus vértices.",
                    "Hainbat inekuazio aldi berean betetzen dituzten puntuak: osatzen duten eskualdea eta haren erpinak.",
                    "Els punts que compleixen diverses inequacions alhora: la regió que formen i els seus vèrtexs.",
                    "Os puntos que cumpren varias inecuacións á vez: a rexión que forman e os seus vértices.",
                ],
            },
            SkillDef {
                key: "linear_programming",
                title: [
                    "Linear programming",
                    "Programación lineal",
                    "Programazio lineala",
                    "Programació lineal",
                    "Programación lineal",
                ],
                description: [
                    "The greatest profit or the lowest cost: the best value of a function is at a vertex of the region.",
                    "El mayor beneficio o el menor coste: el mejor valor de una función está en un vértice de la región.",
                    "Irabazirik handiena edo kosturik txikiena: funtzio baten baliorik onena eskualdearen erpin batean dago.",
                    "El benefici més gran o el cost més baix: el millor valor d’una funció és en un vèrtex de la regió.",
                    "O maior beneficio ou o menor custo: o mellor valor dunha función está nun vértice da rexión.",
                ],
            },
        ],
    },
    WorldDef {
        key: "function_study",
        title: [
            "The study of functions",
            "Estudio de funciones",
            "Funtzioen azterketa",
            "Estudi de funcions",
            "Estudo de funcións",
        ],
        description: [
            "Domain, limits, asymptotes, maximum and minimum points and curvature: everything needed to draw a complete graph, and the areas between graphs.",
            "Dominio, límites, asíntotas, máximos, mínimos y curvatura: todo lo necesario para dibujar una gráfica completa, y las áreas entre gráficas.",
            "Definizio-eremua, limiteak, asintotak, maximoak, minimoak eta kurbadura: grafiko osoa marrazteko behar den guztia, eta grafikoen arteko azalerak.",
            "Domini, límits, asímptotes, màxims, mínims i curvatura: tot el que cal per dibuixar una gràfica completa, i les àrees entre gràfiques.",
            "Dominio, límites, asíntotas, máximos, mínimos e curvatura: todo o necesario para debuxar unha gráfica completa, e as áreas entre gráficas.",
        ],
        skills: &[
            SkillDef {
                key: "function_domain",
                title: [
                    "Domain of a function",
                    "Dominio de una función",
                    "Funtzio baten definizio-eremua",
                    "Domini d’una funció",
                    "Dominio dunha función",
                ],
                description: [
                    "The values x cannot take, and where the graph cuts the axes.",
                    "Los valores que x no puede tomar y dónde corta la gráfica los ejes.",
                    "x-k hartu ezin dituen balioak, eta grafikoak ardatzak non ebakitzen dituen.",
                    "Els valors que x no pot prendre i on talla la gràfica els eixos.",
                    "Os valores que x non pode tomar e onde corta a gráfica os eixes.",
                ],
            },
            SkillDef {
                key: "limits_infinity",
                title: [
                    "Limits at infinity",
                    "Límites en el infinito",
                    "Limiteak infinituan",
                    "Límits a l’infinit",
                    "Límites no infinito",
                ],
                description: [
                    "What a function does very far away, and just beside a zero of its denominator.",
                    "Qué hace una función muy lejos y justo al lado de un cero del denominador.",
                    "Zer egiten duen funtzio batek oso urrun, eta izendatzailearen zero baten ondo-ondoan.",
                    "Què fa una funció molt lluny i just al costat d’un zero del denominador.",
                    "Que fai unha función moi lonxe e xusto ao lado dun cero do denominador.",
                ],
            },
            SkillDef {
                key: "asymptotes",
                title: [
                    "Asymptotes",
                    "Asíntotas",
                    "Asintotak",
                    "Asímptotes",
                    "Asíntotas",
                ],
                description: [
                    "Vertical, horizontal and oblique asymptotes of a rational function.",
                    "Asíntotas verticales, horizontales y oblicuas de una función racional.",
                    "Funtzio arrazional baten asintota bertikalak, horizontalak eta zeiharrak.",
                    "Asímptotes verticals, horitzontals i obliqües d’una funció racional.",
                    "Asíntotas verticais, horizontais e oblicuas dunha función racional.",
                ],
            },
            SkillDef {
                key: "growth_intervals",
                title: [
                    "Growth, maximum and minimum",
                    "Crecimiento, máximos y mínimos",
                    "Gorakortasuna, maximoak eta minimoak",
                    "Creixement, màxims i mínims",
                    "Crecemento, máximos e mínimos",
                ],
                description: [
                    "Use the sign of f′ to find where a function grows and falls, and its maximum and minimum points.",
                    "Usar el signo de f′ para saber dónde crece y decrece una función, y sus máximos y mínimos.",
                    "f′-ren zeinua erabili funtzio bat non den gorakorra eta non beherakorra jakiteko, eta maximoak eta minimoak aurkitzeko.",
                    "Fer servir el signe de f′ per saber on creix i decreix una funció, i els seus màxims i mínims.",
                    "Usar o signo de f′ para saber onde crece e decrece unha función, e os seus máximos e mínimos.",
                ],
            },
            SkillDef {
                key: "curvature_inflection",
                title: [
                    "Curvature and inflection points",
                    "Curvatura y puntos de inflexión",
                    "Kurbadura eta inflexio-puntuak",
                    "Curvatura i punts d’inflexió",
                    "Curvatura e puntos de inflexión",
                ],
                description: [
                    "Use the sign of f″ to see where the graph opens upwards ∪ or downwards ∩, and where it changes.",
                    "Usar el signo de f″ para ver dónde se abre la gráfica hacia arriba ∪ o hacia abajo ∩, y dónde cambia.",
                    "f″-ren zeinua erabili grafikoa non irekitzen den gorantz ∪ edo beherantz ∩ ikusteko, eta non aldatzen den.",
                    "Fer servir el signe de f″ per veure on s’obre la gràfica cap amunt ∪ o cap avall ∩, i on canvia.",
                    "Usar o signo de f″ para ver onde se abre a gráfica cara arriba ∪ ou cara abaixo ∩, e onde cambia.",
                ],
            },
            SkillDef {
                key: "complete_graph",
                title: [
                    "The complete graph",
                    "La gráfica completa",
                    "Grafiko osoa",
                    "La gràfica completa",
                    "A gráfica completa",
                ],
                description: [
                    "Put it all together: from the function to its graph, and from the graph to the function.",
                    "Juntarlo todo: de la función a su gráfica, y de la gráfica a la función.",
                    "Dena batera: funtziotik grafikora, eta grafikotik funtziora.",
                    "Ajuntar-ho tot: de la funció a la gràfica, i de la gràfica a la funció.",
                    "Xuntalo todo: da función á súa gráfica, e da gráfica á función.",
                ],
            },
            SkillDef {
                key: "area_between_curves",
                title: [
                    "Areas between graphs",
                    "Áreas entre gráficas",
                    "Grafikoen arteko azalerak",
                    "Àrees entre gràfiques",
                    "Áreas entre gráficas",
                ],
                description: [
                    "Find the region that two graphs enclose and work out its area with an integral.",
                    "Encontrar la región que encierran dos gráficas y calcular su área con una integral.",
                    "Bi grafikok mugatzen duten eremua aurkitu eta haren azalera integral batekin kalkulatu.",
                    "Trobar la regió que tanquen dues gràfiques i calcular-ne l’àrea amb una integral.",
                    "Atopar a rexión que encerran dúas gráficas e calcular a súa área cunha integral.",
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
            assert!((4..=10).contains(&w.skills.len()));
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
        assert_eq!(n, 2 * 18 + 2 * 113);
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
                "integers_powers",
                "algebra_1",
                "geometry",
                "algebra_2",
                "trigonometry",
                "calculus",
                "statistics",
                "coordinates",
                "exp_log",
                "adv_calculus",
                "logic_matrices",
                "algebra_3",
                "function_study"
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
        // (cycle 45 adds the word problems to worlds 4 and 5)
        assert_eq!(skill_keys(3).len(), 7);
        assert_eq!(skill_keys(4).len(), 7);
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

    #[test]
    fn worlds_7_and_8_have_the_planned_skills() {
        let keys = |i: usize| WORLDS[i].skills.iter().map(|s| s.key).collect::<Vec<_>>();
        assert_eq!(WORLDS[6].key, "algebra_1");
        assert_eq!(
            keys(6),
            [
                "evaluate_expressions",
                "simplify_like_terms",
                "one_step_equations",
                "two_step_equations",
                "equations_negatives_fractions",
                "sequences",
                "problems_equations"
            ]
        );
        assert_eq!(WORLDS[7].key, "geometry");
        assert_eq!(
            keys(7),
            [
                "perimeter",
                "area_rect_triangle",
                "area_circle_circumference",
                "angles",
                "triangle_angle_sum",
                "pythagoras",
                "volume_cuboid",
                "transformations",
                "problems_geometry"
            ]
        );
        assert_eq!(WORLDS[6].title[3], "Àlgebra I");
        assert_eq!(WORLDS[7].title[4], "Xeometría");
    }

    /// Worlds 6 → 7 → 8 open with the 2-star rule (every skill of the previous world ≥2 stars).
    #[test]
    fn unlock_chain_reaches_worlds_7_and_8() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(6) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first7 = worlds[6].skill_ids[0];
        let first8 = worlds[7].skill_ids[0];
        let last6 = *worlds[5].skill_ids.last().unwrap();
        stars.insert(last6, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first7));
        stars.insert(last6, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first7) && !u.contains(&worlds[6].skill_ids[1]));
        assert!(!u.contains(&first8));
        // All of world 7 but its last skill at 2 stars: world 8 still locked.
        let n7 = worlds[6].skill_ids.len();
        for (k, id) in worlds[6].skill_ids.iter().enumerate() {
            stars.insert(*id, if k + 1 == n7 { 1 } else { 2 });
        }
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(worlds[6].skill_ids.last().unwrap()));
        assert!(!u.contains(&first8));
        stars.insert(*worlds[6].skill_ids.last().unwrap(), 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first8) && !u.contains(&worlds[7].skill_ids[1]));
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
                ..Default::default()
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

    #[test]
    fn worlds_9_to_11_have_the_planned_skills() {
        let keys = |i: usize| WORLDS[i].skills.iter().map(|s| s.key).collect::<Vec<_>>();
        assert_eq!(
            [WORLDS[8].key, WORLDS[9].key, WORLDS[10].key],
            ["algebra_2", "trigonometry", "calculus"]
        );
        assert_eq!(
            keys(8),
            [
                "expand_factorise",
                "quadratic_equations",
                "linear_functions",
                "function_values",
                "simultaneous_equations"
            ]
        );
        assert_eq!(
            keys(9),
            [
                "trig_ratios_right_triangle",
                "find_side",
                "find_angle",
                "special_angles",
                "sine_cosine_rule"
            ]
        );
        assert_eq!(
            keys(10),
            [
                "limits_basic",
                "derivative_power_rule",
                "tangent_slope",
                "stationary_points",
                "integral_basic"
            ]
        );
    }

    /// Worlds 8 → 9 → 10 → 11 open with the 2-star rule.
    #[test]
    fn unlock_chain_reaches_worlds_9_to_11() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(8) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        for wi in 8..11 {
            let first = worlds[wi].skill_ids[0];
            let last_prev = *worlds[wi - 1].skill_ids.last().unwrap();
            stars.insert(last_prev, 1);
            assert!(
                !unlocked_skills(&worlds, &stars, &none).contains(&first),
                "world {}",
                wi + 1
            );
            stars.insert(last_prev, 2);
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(
                u.contains(&first) && !u.contains(&worlds[wi].skill_ids[1]),
                "world {}",
                wi + 1
            );
            for id in &worlds[wi].skill_ids {
                stars.insert(*id, 2);
            }
        }
    }

    /// Cycle 26: five extra skills, each appended at the very end of its world (no existing key
    /// moved), listed in `EXTRA_SKILLS` in curriculum order.
    #[test]
    fn extra_skills_are_appended_at_the_end_of_their_worlds() {
        let placed: Vec<(&str, &str)> = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter().map(move |s| (w.key, s.key)))
            .filter(|(_, s)| EXTRA_SKILLS.contains(s))
            .collect();
        assert_eq!(
            placed,
            [
                ("addition_subtraction", "money_change"),
                ("multiplication_division", "time_clock"),
                ("percent_ratio", "measurement_units"),
                ("algebra_1", "sequences"),
                ("geometry", "transformations"),
            ]
        );
        for w in WORLDS {
            let n = w.skills.len();
            // (since cycle 45 only a word problems skill comes after one)
            for (i, s) in w.skills.iter().enumerate() {
                if EXTRA_SKILLS.contains(&s.key) {
                    assert_eq!(i + 2, n, "{} is misplaced in {}", s.key, w.key);
                    assert!(STORY_SKILLS.contains(&w.skills[i + 1].key));
                }
            }
        }
        // The existing skills before them are untouched.
        let keys = |i: usize| WORLDS[i].skills.iter().map(|s| s.key).collect::<Vec<_>>();
        assert_eq!(
            keys(1),
            [
                "add_within_20",
                "sub_within_20",
                "add_within_100",
                "sub_within_100",
                "missing_number",
                "money_change",
                "problems_add_sub"
            ]
        );
        assert_eq!(
            keys(2),
            [
                "times_tables_2_5_10",
                "times_tables",
                "division_facts",
                "multiply_one_digit",
                "division_remainder",
                "time_clock",
                "problems_mul_div"
            ]
        );
        assert_eq!(
            keys(4),
            [
                "percent_to_fraction_decimal",
                "percent_of_number",
                "percent_change",
                "ratios",
                "proportions",
                "measurement_units",
                "problems_percent"
            ]
        );
        let t = |k: &str| {
            WORLDS
                .iter()
                .flat_map(|w| w.skills.iter())
                .find(|s| s.key == k)
                .unwrap()
                .title
        };
        assert_eq!(t("time_clock")[3], "Llegir l’hora");
        assert_eq!(t("money_change")[4], "Diñeiro e cambio");
        assert_eq!(t("sequences")[3], "Successions");
    }

    /// With the extra skills in place, the 2-star chain still opens every world and an extra
    /// skill never has to be passed to open the next world.
    #[test]
    fn extra_skills_unlock_in_their_world_but_never_gate() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let mut next = 0;
        let worlds: Vec<WorldSkills> = WORLDS
            .iter()
            .map(|w| {
                let mut ws = WorldSkills::default();
                for s in w.skills {
                    next += 1;
                    ws.skill_ids.push(next);
                    if EXTRA_SKILLS.contains(&s.key) || STORY_SKILLS.contains(&s.key) {
                        ws.extra_ids.insert(next);
                    }
                }
                ws
            })
            .collect();
        assert_eq!(worlds.iter().map(|w| w.extra_ids.len()).sum::<usize>(), 11);
        let none = HashSet::new();
        // Every non-extra skill at 2 stars, every extra at 0: the whole map is open.
        let stars: HashMap<i32, i16> = worlds
            .iter()
            .flat_map(|w| w.skill_ids.iter().filter(|id| !w.extra_ids.contains(id)))
            .map(|id| (*id, 2))
            .collect();
        let u = unlocked_skills(&worlds, &stars, &none);
        assert_eq!(u.len(), next as usize, "every skill, extras included");
        // An extra skill waits for the last non-extra skill before it (cycle 45: the word
        // problems too, not for the extra skill in between).
        let w2 = &worlds[1];
        let [.., before, money, stories] = w2.skill_ids[..] else {
            panic!("world 2")
        };
        let mut s = stars.clone();
        s.insert(before, 1);
        let u = unlocked_skills(&worlds, &s, &none);
        assert!(!u.contains(&money) && !u.contains(&stories));
        assert!(
            !u.contains(&worlds[2].skill_ids[0]),
            "world 3 needs missing_number"
        );
    }

    /// Cycle 37: `triangle_angle_sum` is inserted in world 8 right after `angles` (no other key
    /// moved), is the only inserted skill, counts as extra and has its texts in 5 languages.
    #[test]
    fn triangle_angle_sum_is_inserted_after_angles() {
        assert_eq!(INSERTED_SKILLS, ["triangle_angle_sum"]);
        let w = &WORLDS[7];
        assert_eq!(w.key, "geometry");
        assert_eq!(w.skills.len(), 9);
        let i = w
            .skills
            .iter()
            .position(|s| s.key == "triangle_angle_sum")
            .unwrap();
        assert_eq!(w.skills[i - 1].key, "angles");
        assert_eq!(w.skills[i + 1].key, "pythagoras");
        let total: usize = WORLDS.iter().map(|w| w.skills.len()).sum();
        assert_eq!(
            total,
            90 + STORY_SKILLS.len() + WORLDS[16].skills.len() + WORLDS[17].skills.len()
        );
        assert!(is_extra_skill("triangle_angle_sum") && is_extra_skill("transformations"));
        assert!(!is_extra_skill("angles") && !is_extra_skill("pythagoras"));
        for k in INSERTED_SKILLS {
            assert!(!EXTRA_SKILLS.contains(k));
        }
        let s = &w.skills[i];
        assert_eq!(
            s.title,
            [
                "Angles of a triangle",
                "Ángulos de un triángulo",
                "Triangelu baten angeluak",
                "Angles d’un triangle",
                "Ángulos dun triángulo",
            ]
        );
        for t in s.description {
            assert!(t.contains("180°"), "{t}");
        }
    }

    /// Cycle 37 on the real curriculum: with the inserted skill marked extra, the 2-star chain
    /// over every other skill still opens the whole map; `pythagoras` and world 9 never wait for
    /// it, and it waits for `angles`.
    #[test]
    fn inserted_skill_gates_nothing_on_the_real_curriculum() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let mut next = 0;
        let mut ids = HashMap::new();
        let worlds: Vec<WorldSkills> = WORLDS
            .iter()
            .map(|w| {
                let mut ws = WorldSkills::default();
                for s in w.skills {
                    next += 1;
                    ws.skill_ids.push(next);
                    ids.insert(s.key, next);
                    if is_extra_skill(s.key) {
                        ws.extra_ids.insert(next);
                    }
                }
                ws
            })
            .collect();
        assert_eq!(worlds[7].extra_ids.len(), 3);
        let none = HashSet::new();
        let tri = ids["triangle_angle_sum"];
        let stars: HashMap<i32, i16> = ids
            .iter()
            .filter(|(k, _)| !is_extra_skill(k))
            .map(|(_, id)| (*id, 2))
            .collect();
        let u = unlocked_skills(&worlds, &stars, &none);
        assert_eq!(u.len(), next as usize, "every skill, extras included");
        // `angles` at 1 star: neither the inserted skill nor pythagoras.
        let mut s = stars.clone();
        s.insert(ids["angles"], 1);
        let u = unlocked_skills(&worlds, &s, &none);
        assert!(!u.contains(&tri) && !u.contains(&ids["pythagoras"]));
        // `angles` at 2 stars, nothing after it played: both open.
        let upto: HashMap<i32, i16> = stars
            .iter()
            .filter(|(id, _)| **id <= ids["angles"])
            .map(|(id, v)| (*id, *v))
            .collect();
        let u = unlocked_skills(&worlds, &upto, &none);
        assert!(u.contains(&tri) && u.contains(&ids["pythagoras"]));
        assert!(!u.contains(&ids["volume_cuboid"]));
    }

    /// Cycle 45: one everyday word problems skill, the last of worlds 2, 3, 4, 5, 7 and 8, each an
    /// extra skill titled in the player's words.
    #[test]
    fn word_problems_close_their_worlds() {
        let last: Vec<(usize, &str)> = WORLDS
            .iter()
            .enumerate()
            .filter_map(|(i, w)| w.skills.last().map(|s| (i + 1, s.key)))
            .filter(|(_, k)| STORY_SKILLS.contains(k))
            .collect();
        assert_eq!(
            last,
            [
                (2, "problems_add_sub"),
                (3, "problems_mul_div"),
                (4, "problems_fractions"),
                (5, "problems_percent"),
                (7, "problems_equations"),
                (8, "problems_geometry"),
            ]
        );
        let all = WORLDS.iter().flat_map(|w| w.skills);
        let stories: Vec<_> = all.filter(|s| STORY_SKILLS.contains(&s.key)).collect();
        assert_eq!(stories.len(), 6, "nowhere else");
        for s in stories {
            assert!(is_extra_skill(s.key));
            assert!(!EXTRA_SKILLS.contains(&s.key) && !INSERTED_SKILLS.contains(&s.key));
            let starts = [
                "Everyday problems: ",
                "Problemas: ",
                "Buruketak: ",
                "Problemes: ",
                "Problemas: ",
            ];
            for (t, start) in s.title.iter().zip(starts) {
                assert!(t.starts_with(start), "{t}");
            }
        }
    }

    #[test]
    fn world_12_has_the_planned_skills() {
        let w = &WORLDS[11];
        assert_eq!(w.key, "statistics");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "mean_median_mode",
                "range_spread",
                "read_charts",
                "pie_charts",
                "probability_basic",
                "combined_events"
            ]
        );
        assert_eq!(w.title[3], "Estadística i probabilitat");
        assert_eq!(w.title[4], "Estatística e probabilidade");
        assert_eq!(WORLDS.len(), 18);
    }

    /// World 11 → 12 opens with the 2-star rule (every skill of world 11 at ≥2 stars).
    #[test]
    fn unlock_chain_reaches_world_12() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(11) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first12 = worlds[11].skill_ids[0];
        let last11 = *worlds[10].skill_ids.last().unwrap();
        stars.insert(last11, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first12));
        stars.insert(last11, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first12) && !u.contains(&worlds[11].skill_ids[1]));
        // The chain goes on inside world 12.
        for (k, id) in worlds[11].skill_ids.iter().enumerate() {
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(u.contains(id), "skill {k} of world 12");
            stars.insert(*id, 2);
        }
    }

    #[test]
    fn world_13_has_the_planned_skills() {
        let w = &WORLDS[12];
        assert_eq!(w.key, "coordinates");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "distance_midpoint",
                "line_equations",
                "circles_plane",
                "vectors_basic",
                "vector_length_dot"
            ]
        );
        assert_eq!(w.title[0], "Coordinate geometry & vectors");
        for s in w.skills {
            assert!(!s.title[3].contains('\'') && !s.description[3].contains('\''));
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
    }

    /// World 12 → 13 opens with the 2-star rule (every skill of world 12 at ≥2 stars).
    #[test]
    fn unlock_chain_reaches_world_13() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(12) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first13 = worlds[12].skill_ids[0];
        let last12 = *worlds[11].skill_ids.last().unwrap();
        stars.insert(last12, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first13));
        stars.insert(last12, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first13) && !u.contains(&worlds[12].skill_ids[1]));
        for (k, id) in worlds[12].skill_ids.iter().enumerate() {
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(u.contains(id), "skill {k} of world 13");
            stars.insert(*id, 2);
        }
    }
    #[test]
    fn world_14_has_the_planned_skills() {
        let w = &WORLDS[13];
        assert_eq!(w.key, "exp_log");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "powers_exponent_rules",
                "log_basics",
                "exponential_equations",
                "growth_decay",
                "series_sums"
            ]
        );
        assert_eq!(w.title[0], "Exponentials, logarithms & series");
        assert!(!w.description[3].contains('\''));
        for s in w.skills {
            assert!(!s.title[3].contains('\'') && !s.description[3].contains('\''));
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
    }

    /// World 13 → 14 opens with the 2-star rule (every skill of world 13 at ≥2 stars).
    #[test]
    fn unlock_chain_reaches_world_14() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(13) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first14 = worlds[13].skill_ids[0];
        let last13 = *worlds[12].skill_ids.last().unwrap();
        stars.insert(last13, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first14));
        stars.insert(last13, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first14) && !u.contains(&worlds[13].skill_ids[1]));
        for (k, id) in worlds[13].skill_ids.iter().enumerate() {
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(u.contains(id), "skill {k} of world 14");
            stars.insert(*id, 2);
        }
    }

    #[test]
    fn world_15_has_the_planned_skills() {
        let w = &WORLDS[14];
        assert_eq!(w.key, "adv_calculus");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "product_quotient_rule",
                "chain_rule",
                "optimisation",
                "area_under_curve",
                "differential_equations_intro"
            ]
        );
        assert_eq!(w.title[0], "Advanced calculus");
        assert!(!w.description[3].contains('\''));
        for s in w.skills {
            assert!(!s.title[3].contains('\'') && !s.description[3].contains('\''));
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
        // The world 11 calculus skills are not duplicated.
        let all: Vec<&str> = WORLDS
            .iter()
            .flat_map(|w| w.skills)
            .map(|s| s.key)
            .collect();
        let unique: HashSet<&str> = all.iter().copied().collect();
        assert_eq!(all.len(), unique.len());
    }

    #[test]
    fn world_16_has_the_planned_skills() {
        let w = &WORLDS[15];
        assert_eq!(w.key, "logic_matrices");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                "sets_venn",
                "logic_truth_tables",
                "matrix_operations",
                "matrix_multiplication",
                "determinants_systems"
            ]
        );
        assert_eq!(w.title[0], "Logic, sets & matrices");
        for t in [w.title, w.description]
            .into_iter()
            .chain(w.skills.iter().flat_map(|s| [s.title, s.description]))
        {
            assert!(!t[3].contains('\''), "{t:?}");
            assert!(t[1] != t[3] && t[1] != t[4], "{t:?}");
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
    }

    /// World 15 → 16 opens with the 2-star rule (every skill of world 15 at ≥2 stars).
    #[test]
    fn unlock_chain_reaches_world_16() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(15) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first16 = worlds[15].skill_ids[0];
        let last15 = *worlds[14].skill_ids.last().unwrap();
        stars.insert(last15, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first16));
        stars.insert(last15, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first16) && !u.contains(&worlds[15].skill_ids[1]));
        for (k, id) in worlds[15].skill_ids.iter().enumerate() {
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(u.contains(id), "skill {k} of world 16");
            stars.insert(*id, 2);
        }
    }

    #[test]
    fn world_17_has_the_planned_skills() {
        let w = &WORLDS[16];
        assert_eq!(w.key, "algebra_3");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        // (since cycle 49 the linear programming skills come after the first seven)
        assert_eq!(keys[..7], *crate::diagnosis::algebra3::KEYS);
        assert_eq!(keys[7..], *LINPROG_SKILLS);
        assert_eq!(
            w.title,
            [
                "Algebra III",
                "Álgebra III",
                "Aljebra III",
                "Àlgebra III",
                "Álxebra III"
            ]
        );
        for t in w.skills.iter().flat_map(|s| [s.title, s.description]) {
            assert!(t.iter().all(|x| !x.contains('\'')), "{t:?}");
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
    }

    /// Cycle 46: someone who finished the 16 worlds (2 stars on every skill that existed) finds
    /// world 17 open and keeps everything; one missing star keeps it closed; the chain goes on
    /// inside world 17, and its exam opens the rest of it like in the other worlds.
    #[test]
    fn world_17_is_open_for_players_who_finished_16_worlds() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let mut next = 0;
        let mut worlds: Vec<WorldSkills> = WORLDS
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let old: Vec<i32> = worlds[..16]
            .iter()
            .flat_map(|w| w.skill_ids.clone())
            .collect();
        let mut stars: HashMap<i32, i16> = old.iter().map(|id| (*id, 2)).collect();
        let w17 = worlds[16].skill_ids.clone();
        let before = unlocked_skills(&worlds[..16], &stars, &none);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(before.is_subset(&u) && before.len() == old.len());
        assert!(u.contains(&w17[0]) && !u.contains(&w17[1]));
        let last16 = *worlds[15].skill_ids.last().unwrap();
        stars.insert(last16, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&w17[0]));
        stars.insert(last16, 2);
        for id in &w17 {
            assert!(unlocked_skills(&worlds, &stars, &none).contains(id));
            stars.insert(*id, 2);
        }
        // A passed exam of world 17, without a star in it, opens all its skills.
        stars.retain(|id, _| !w17.contains(id));
        worlds[16].exam_unlocked = true;
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(w17.iter().all(|id| u.contains(id)));
    }

    /// Cycle 49: linear programming closes world 17 with three extra skills. They open from
    /// `nonlinear_systems` and gate nothing: world 18 opens as before, whatever their stars.
    #[test]
    fn linear_programming_closes_world_17_and_gates_nothing() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let all: Vec<&str> = WORLDS
            .iter()
            .flat_map(|w| w.skills.iter().map(|s| s.key))
            .collect();
        for k in LINPROG_SKILLS {
            assert_eq!(all.iter().filter(|s| *s == k).count(), 1);
            assert!(is_extra_skill(k));
            for other in [EXTRA_SKILLS, INSERTED_SKILLS, STORY_SKILLS] {
                assert!(!other.contains(k), "{k} is in one list only");
            }
        }
        let worlds: Vec<WorldSkills> = WORLDS[16..]
            .iter()
            .enumerate()
            .map(|(w, def)| {
                let id = |k: usize| (100 * w + k) as i32;
                let extra = |k: &usize| is_extra_skill(def.skills[*k].key);
                WorldSkills {
                    skill_ids: (0..def.skills.len()).map(id).collect(),
                    extra_ids: (0..def.skills.len()).filter(extra).map(id).collect(),
                    ..Default::default()
                }
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = (0..7).map(|k| (k, 2)).collect();
        let open = unlocked_skills(&worlds, &stars, &none);
        assert!(open.contains(&7) && open.contains(&8) && open.contains(&9));
        assert!(open.contains(&100) && !open.contains(&101));
        // One star less in the last old skill closes them, and world 18, as before.
        stars.insert(6, 1);
        let open = unlocked_skills(&worlds, &stars, &none);
        assert!(!open.contains(&7) && !open.contains(&100));
    }

    #[test]
    fn world_18_has_the_planned_skills() {
        let w = &WORLDS[17];
        assert_eq!(w.key, "function_study");
        let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
        assert_eq!(keys, crate::diagnosis::functions::KEYS);
        assert_eq!(w.title[0], "The study of functions");
        for t in w.skills.iter().flat_map(|s| [s.title, s.description]) {
            assert!(t.iter().all(|x| !x.contains('\'')), "{t:?}");
        }
        assert!(w.skills.iter().all(|s| !EXTRA_SKILLS.contains(&s.key)));
    }

    /// Cycle 48: who finished the 17 worlds finds world 18 open and keeps everything; one missing
    /// star keeps it closed; a player still in world 17 loses nothing.
    #[test]
    fn world_18_is_open_for_players_who_finished_17_worlds() {
        use crate::game::{unlocked_skills, WorldSkills};
        use std::collections::HashMap;
        let mut next = 0;
        let mut ids = |n: usize| -> Vec<i32> {
            (0..n)
                .map(|_| {
                    next += 1;
                    next
                })
                .collect()
        };
        let worlds: Vec<WorldSkills> = WORLDS
            .iter()
            .map(|w| WorldSkills {
                skill_ids: ids(w.skills.len()),
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let w18 = worlds[17].skill_ids.clone();
        let old = worlds[..17].iter().flat_map(|w| w.skill_ids.clone());
        let mut stars: HashMap<i32, i16> = old.map(|id| (id, 2)).collect();
        let before = unlocked_skills(&worlds[..17], &stars, &none);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(before.is_subset(&u) && before.len() == stars.len());
        assert!(u.contains(&w18[0]) && !u.contains(&w18[1]));
        // In the middle of world 17: the same skills are open as before, world 18 is not.
        stars.insert(*worlds[16].skill_ids.last().unwrap(), 1);
        let before = unlocked_skills(&worlds[..17], &stars, &none);
        assert_eq!(before, unlocked_skills(&worlds, &stars, &none));
    }

    /// World 14 → 15 opens with the 2-star rule (every skill of world 14 at ≥2 stars).
    #[test]
    fn unlock_chain_reaches_world_15() {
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
                ..Default::default()
            })
            .collect();
        let none = HashSet::new();
        let mut stars: HashMap<i32, i16> = HashMap::new();
        for w in worlds.iter().take(14) {
            for id in &w.skill_ids {
                stars.insert(*id, 2);
            }
        }
        let first15 = worlds[14].skill_ids[0];
        let last14 = *worlds[13].skill_ids.last().unwrap();
        stars.insert(last14, 1);
        assert!(!unlocked_skills(&worlds, &stars, &none).contains(&first15));
        stars.insert(last14, 2);
        let u = unlocked_skills(&worlds, &stars, &none);
        assert!(u.contains(&first15) && !u.contains(&worlds[14].skill_ids[1]));
        for (k, id) in worlds[14].skill_ids.iter().enumerate() {
            let u = unlocked_skills(&worlds, &stars, &none);
            assert!(u.contains(id), "skill {k} of world 15");
            stars.insert(*id, 2);
        }
    }
}
