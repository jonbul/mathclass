//! World 3 — multiplication and division.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ times_tables_2_5_10
    LessonDef {
        key: "times_tables_2_5_10",
        intro: [
            "Multiplying is adding the same number several times: 5 × 6 means 6 groups of 5.",
            "Multiplicar es sumar el mismo número varias veces: 5 × 6 son 6 grupos de 5.",
            "Biderkatzea zenbaki bera hainbat aldiz batzea da: 5 × 6 5eko 6 talde dira.",
            "Multiplicar és sumar el mateix nombre diverses vegades: 5 × 6 són 6 grups de 5.",
            "Multiplicar é sumar o mesmo número varias veces: 5 × 6 son 6 grupos de 5.",
        ],
        steps: &[
            [
                "The 2 times table is doubling: 2 × 7 = 7 + 7 = 14.",
                "La tabla del 2 es el doble: 2 × 7 = 7 + 7 = 14.",
                "2ren taula bikoitza da: 2 × 7 = 7 + 7 = 14.",
                "La taula del 2 és el doble: 2 × 7 = 7 + 7 = 14.",
                "A táboa do 2 é o dobre: 2 × 7 = 7 + 7 = 14.",
            ],
            [
                "The 10 times table: put a 0 at the end: 10 × 4 = 40.",
                "La tabla del 10: añade un 0 al final: 10 × 4 = 40.",
                "10en taula: gehitu 0 bat amaieran: 10 × 4 = 40.",
                "La taula del 10: afegeix un 0 al final: 10 × 4 = 40.",
                "A táboa do 10: engade un 0 ao final: 10 × 4 = 40.",
            ],
            [
                "The 5 times table is half of the 10 times table: 5 × 8 is half of 80, that is 40.",
                "La tabla del 5 es la mitad de la del 10: 5 × 8 es la mitad de 80, es decir, 40.",
                "5en taula 10enaren erdia da: 5 × 8 80ren erdia da, hau da, 40.",
                "La taula del 5 és la meitat de la del 10: 5 × 8 és la meitat de 80, és a dir, 40.",
                "A táboa do 5 é a metade da do 10: 5 × 8 é a metade de 80, é dicir, 40.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "5 × 6 = ?",
            steps: &[
                StepDef {
                    text: [
                        "5 × 6 is 6 groups of 5.",
                        "5 × 6 son 6 grupos de 5.",
                        "5 × 6 5eko 6 talde dira.",
                        "5 × 6 són 6 grups de 5.",
                        "5 × 6 son 6 grupos de 5.",
                    ],
                    expression: Some("5 + 5 + 5 + 5 + 5 + 5 = 30"),
                },
                StepDef {
                    text: [
                        "Quicker: 10 × 6 = 60, and half of 60 is 30.",
                        "Más rápido: 10 × 6 = 60, y la mitad de 60 es 30.",
                        "Azkarrago: 10 × 6 = 60, eta 60ren erdia 30 da.",
                        "Més de pressa: 10 × 6 = 60, i la meitat de 60 és 30.",
                        "Máis rápido: 10 × 6 = 60, e a metade de 60 é 30.",
                    ],
                    expression: Some("10 × 6 = 60; 60 ÷ 2 = 30"),
                },
                StepDef {
                    text: [
                        "So 5 × 6 = 30.",
                        "Así que 5 × 6 = 30.",
                        "Beraz, 5 × 6 = 30.",
                        "Per tant, 5 × 6 = 30.",
                        "Polo tanto, 5 × 6 = 30.",
                    ],
                    expression: Some("5 × 6 = 30"),
                },
            ],
            answer: "30",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "The order doesn't change the result: 5 × 6 = 6 × 5.",
                "El orden no cambia el resultado: 5 × 6 = 6 × 5.",
                "Ordenak ez du emaitza aldatzen: 5 × 6 = 6 × 5.",
                "L’ordre no canvia el resultat: 5 × 6 = 6 × 5.",
                "A orde non cambia o resultado: 5 × 6 = 6 × 5.",
            ],
            [
                "Results of the 5 times table always end in 0 or 5.",
                "Los resultados de la tabla del 5 siempre acaban en 0 o en 5.",
                "5en taulako emaitzak beti 0z edo 5ez amaitzen dira.",
                "Els resultats de la taula del 5 sempre acaben en 0 o en 5.",
                "Os resultados da táboa do 5 sempre acaban en 0 ou en 5.",
            ],
        ],
        mistakes: &[[
            "Adding instead of multiplying: 5 × 6 is not 5 + 6 = 11.",
            "Sumar en lugar de multiplicar: 5 × 6 no es 5 + 6 = 11.",
            "Batzea biderkatu beharrean: 5 × 6 ez da 5 + 6 = 11.",
            "Sumar en lloc de multiplicar: 5 × 6 no és 5 + 6 = 11.",
            "Sumar en vez de multiplicar: 5 × 6 non é 5 + 6 = 11.",
        ]],
    },
    // ------------------------------------------------------------------ times_tables
    LessonDef {
        key: "times_tables",
        intro: [
            "Knowing the times tables by heart makes all maths easier. If you forget one, build it from facts you know.",
            "Saberse las tablas de memoria lo hace todo más fácil. Si se te olvida una, constrúyela con lo que ya sabes.",
            "Biderketa-taulak buruz jakiteak dena errazten du. Bat ahazten bazaizu, eraiki ezagutzen dituzunetatik abiatuta.",
            "Saber-se les taules de memòria ho fa tot més fàcil. Si se te n’oblida una, construeix-la amb el que ja saps.",
            "Saber as táboas de memoria faino todo máis fácil. Se esqueces unha, constrúea co que xa sabes.",
        ],
        steps: &[
            [
                "Start from a fact you know well, such as × 2, × 5 or × 10.",
                "Parte de un resultado que conozcas bien, como × 2, × 5 o × 10.",
                "Abiatu ondo dakizun emaitza batetik, adibidez × 2, × 5 edo × 10.",
                "Parteix d’un resultat que coneguis bé, com × 2, × 5 o × 10.",
                "Parte dun resultado que coñezas ben, como × 2, × 5 ou × 10.",
            ],
            [
                "Double to go further: × 4 is double × 2, and × 8 is double × 4.",
                "Duplica para avanzar: × 4 es el doble de × 2, y × 8 es el doble de × 4.",
                "Bikoiztu aurrera egiteko: × 4 × 2ren bikoitza da, eta × 8, × 4ren bikoitza.",
                "Duplica per avançar: × 4 és el doble de × 2, i × 8 és el doble de × 4.",
                "Duplica para avanzar: × 4 é o dobre de × 2, e × 8 é o dobre de × 4.",
            ],
            [
                "Or add one more group: 6 × 7 = 6 × 6 + 6 = 36 + 6 = 42.",
                "O suma un grupo más: 6 × 7 = 6 × 6 + 6 = 36 + 6 = 42.",
                "Edo batu talde bat gehiago: 6 × 7 = 6 × 6 + 6 = 36 + 6 = 42.",
                "O suma un grup més: 6 × 7 = 6 × 6 + 6 = 36 + 6 = 42.",
                "Ou suma un grupo máis: 6 × 7 = 6 × 6 + 6 = 36 + 6 = 42.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "7 × 8 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Start with something easy: 7 × 2.",
                        "Empieza por algo fácil: 7 × 2.",
                        "Hasi zerbait errazarekin: 7 × 2.",
                        "Comença per una cosa fàcil: 7 × 2.",
                        "Comeza por algo doado: 7 × 2.",
                    ],
                    expression: Some("7 × 2 = 14"),
                },
                StepDef {
                    text: [
                        "Double it to get 7 × 4.",
                        "Duplícalo para obtener 7 × 4.",
                        "Bikoiztu, 7 × 4 lortzeko.",
                        "Duplica-ho per obtenir 7 × 4.",
                        "Duplícao para obter 7 × 4.",
                    ],
                    expression: Some("14 + 14 = 28"),
                },
                StepDef {
                    text: [
                        "Double again to get 7 × 8.",
                        "Duplica otra vez para obtener 7 × 8.",
                        "Bikoiztu berriro, 7 × 8 lortzeko.",
                        "Torna a duplicar per obtenir 7 × 8.",
                        "Duplica outra vez para obter 7 × 8.",
                    ],
                    expression: Some("28 + 28 = 56"),
                },
                StepDef {
                    text: [
                        "So 7 × 8 = 56.",
                        "Así que 7 × 8 = 56.",
                        "Beraz, 7 × 8 = 56.",
                        "Per tant, 7 × 8 = 56.",
                        "Polo tanto, 7 × 8 = 56.",
                    ],
                    expression: Some("7 × 8 = 56"),
                },
            ],
            answer: "56",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Trick for × 9: multiply by 10 and take one group away: 9 × 6 = 60 − 6 = 54.",
            "Truco para × 9: multiplica por 10 y quita un grupo: 9 × 6 = 60 − 6 = 54.",
            "× 9rako trikimailua: biderkatu 10ez eta kendu talde bat: 9 × 6 = 60 − 6 = 54.",
            "Truc per a × 9: multiplica per 10 i treu un grup: 9 × 6 = 60 − 6 = 54.",
            "Truco para × 9: multiplica por 10 e quita un grupo: 9 × 6 = 60 − 6 = 54.",
        ]],
        mistakes: &[[
            "Being one group off: 7 × 8 is not 49 (that is 7 × 7). Count the groups carefully.",
            "Equivocarse en un grupo: 7 × 8 no es 49 (eso es 7 × 7). Cuenta bien los grupos.",
            "Talde batean huts egitea: 7 × 8 ez da 49 (hori 7 × 7 da). Zenbatu ondo taldeak.",
            "Equivocar-se en un grup: 7 × 8 no és 49 (això és 7 × 7). Compta bé els grups.",
            "Equivocarse nun grupo: 7 × 8 non é 49 (iso é 7 × 7). Conta ben os grupos.",
        ]],
    },
    // ------------------------------------------------------------------ division_facts
    LessonDef {
        key: "division_facts",
        intro: [
            "Dividing is sharing out equally. Every division is a multiplication read backwards.",
            "Dividir es repartir en partes iguales. Cada división es una multiplicación al revés.",
            "Zatitzea zati berdinetan banatzea da. Zatiketa bakoitza alderantziz irakurritako biderketa bat da.",
            "Dividir és repartir en parts iguals. Cada divisió és una multiplicació al revés.",
            "Dividir é repartir en partes iguais. Cada división é unha multiplicación ao revés.",
        ],
        steps: &[
            [
                "Read 42 ÷ 6 as: how many groups of 6 make 42?",
                "Lee 42 ÷ 6 así: ¿cuántos grupos de 6 hacen 42?",
                "Irakurri 42 ÷ 6 honela: 6ko zenbat taldek egiten dute 42?",
                "Llegeix 42 ÷ 6 així: quants grups de 6 fan 42?",
                "Le 42 ÷ 6 así: cantos grupos de 6 fan 42?",
            ],
            [
                "Look for the number in the times table of the divisor.",
                "Busca el número en la tabla del divisor.",
                "Bilatu zenbakia zatitzailearen taulan.",
                "Busca el nombre a la taula del divisor.",
                "Busca o número na táboa do divisor.",
            ],
            [
                "Check: quotient × divisor = the number you divided.",
                "Comprueba: cociente × divisor = el número que has dividido.",
                "Egiaztatu: zatidura × zatitzailea = zatitu duzun zenbakia.",
                "Comprova-ho: quocient × divisor = el nombre que has dividit.",
                "Compróbao: cociente × divisor = o número que dividiches.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "42 ÷ 6 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Which number times 6 gives 42? Go through the 6 times table: 6, 12, 18, 24, 30, 36, 42.",
                        "¿Qué número por 6 da 42? Recorre la tabla del 6: 6, 12, 18, 24, 30, 36, 42.",
                        "Zein zenbaki bider 6 da 42? Errepasatu 6ren taula: 6, 12, 18, 24, 30, 36, 42.",
                        "Quin nombre per 6 dona 42? Repassa la taula del 6: 6, 12, 18, 24, 30, 36, 42.",
                        "Que número por 6 dá 42? Repasa a táboa do 6: 6, 12, 18, 24, 30, 36, 42.",
                    ],
                    expression: Some("6 × 7 = 42"),
                },
                StepDef {
                    text: [
                        "42 is 7 groups of 6, so 42 ÷ 6 = 7.",
                        "42 son 7 grupos de 6, así que 42 ÷ 6 = 7.",
                        "42 6ko 7 talde dira; beraz, 42 ÷ 6 = 7.",
                        "42 són 7 grups de 6; per tant, 42 ÷ 6 = 7.",
                        "42 son 7 grupos de 6; polo tanto, 42 ÷ 6 = 7.",
                    ],
                    expression: Some("42 ÷ 6 = 7"),
                },
            ],
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "One fact gives you three more: if 6 × 7 = 42, then 7 × 6 = 42, 42 ÷ 6 = 7 and 42 ÷ 7 = 6.",
            "Un resultado te da tres más: si 6 × 7 = 42, entonces 7 × 6 = 42, 42 ÷ 6 = 7 y 42 ÷ 7 = 6.",
            "Emaitza batek beste hiru ematen dizkizu: 6 × 7 = 42 bada, orduan 7 × 6 = 42, 42 ÷ 6 = 7 eta 42 ÷ 7 = 6.",
            "Un resultat te’n dona tres més: si 6 × 7 = 42, aleshores 7 × 6 = 42, 42 ÷ 6 = 7 i 42 ÷ 7 = 6.",
            "Un resultado dáche outros tres: se 6 × 7 = 42, entón 7 × 6 = 42, 42 ÷ 6 = 7 e 42 ÷ 7 = 6.",
        ]],
        mistakes: &[[
            "Multiplying instead of dividing (42 × 6). The answer of a division is smaller than the number you divide.",
            "Multiplicar en lugar de dividir (42 × 6). El resultado de una división es menor que el número que divides.",
            "Biderkatzea zatitu beharrean (42 × 6). Zatiketa baten emaitza zatitzen duzun zenbakia baino txikiagoa da.",
            "Multiplicar en lloc de dividir (42 × 6). El resultat d’una divisió és més petit que el nombre que divideixes.",
            "Multiplicar en vez de dividir (42 × 6). O resultado dunha división é menor ca o número que divides.",
        ]],
    },
    // ------------------------------------------------------------------ multiply_one_digit
    LessonDef {
        key: "multiply_one_digit",
        intro: [
            "To multiply a big number by a one-digit number, split it by places, multiply each part and add.",
            "Para multiplicar un número grande por uno de una cifra, descomponlo por lugares, multiplica cada parte y suma.",
            "Zenbaki handi bat zifra bakarreko zenbaki batez biderkatzeko, deskonposatu tokika, biderkatu zati bakoitza eta batu.",
            "Per multiplicar un nombre gran per un d’una xifra, descompon-lo per llocs, multiplica cada part i suma.",
            "Para multiplicar un número grande por un dunha cifra, descompono por lugares, multiplica cada parte e suma.",
        ],
        steps: &[
            [
                "Split the big number by places: 47 = 40 + 7.",
                "Descompón el número grande por lugares: 47 = 40 + 7.",
                "Deskonposatu zenbaki handia tokika: 47 = 40 + 7.",
                "Descompon el nombre gran per llocs: 47 = 40 + 7.",
                "Descompón o número grande por lugares: 47 = 40 + 7.",
            ],
            [
                "Multiply each part by the one-digit number.",
                "Multiplica cada parte por el número de una cifra.",
                "Biderkatu zati bakoitza zifra bakarreko zenbakiaz.",
                "Multiplica cada part pel nombre d’una xifra.",
                "Multiplica cada parte polo número dunha cifra.",
            ],
            [
                "Add the results.",
                "Suma los resultados.",
                "Batu emaitzak.",
                "Suma els resultats.",
                "Suma os resultados.",
            ],
            [
                "In columns it is the same: multiply the ones first, and if you get 10 or more, carry the tens to the next column.",
                "En columnas es lo mismo: multiplica primero las unidades y, si te da 10 o más, llévate las decenas a la columna siguiente.",
                "Zutabeetan gauza bera da: biderkatu lehenik unitateak, eta 10 edo gehiago ematen badu, eraman hamarrekoak hurrengo zutabera.",
                "En columnes és el mateix: multiplica primer les unitats i, si et dona 10 o més, emporta’t les desenes a la columna següent.",
                "En columnas é o mesmo: multiplica primeiro as unidades e, se che dá 10 ou máis, leva as decenas á columna seguinte.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "47 × 3 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Split 47 into tens and ones.",
                        "Descompón 47 en decenas y unidades.",
                        "Deskonposatu 47 hamarrekotan eta unitatetan.",
                        "Descompon 47 en desenes i unitats.",
                        "Descompón 47 en decenas e unidades.",
                    ],
                    expression: Some("47 = 40 + 7"),
                },
                StepDef {
                    text: [
                        "Multiply each part by 3.",
                        "Multiplica cada parte por 3.",
                        "Biderkatu zati bakoitza 3z.",
                        "Multiplica cada part per 3.",
                        "Multiplica cada parte por 3.",
                    ],
                    expression: Some("40 × 3 = 120; 7 × 3 = 21"),
                },
                StepDef {
                    text: [
                        "Add the results.",
                        "Suma los resultados.",
                        "Batu emaitzak.",
                        "Suma els resultats.",
                        "Suma os resultados.",
                    ],
                    expression: Some("120 + 21 = 141"),
                },
                StepDef {
                    text: [
                        "So 47 × 3 = 141.",
                        "Así que 47 × 3 = 141.",
                        "Beraz, 47 × 3 = 141.",
                        "Per tant, 47 × 3 = 141.",
                        "Polo tanto, 47 × 3 = 141.",
                    ],
                    expression: Some("47 × 3 = 141"),
                },
            ],
            answer: "141",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Estimate first: 47 × 3 is close to 50 × 3 = 150, so 141 makes sense.",
            "Estima primero: 47 × 3 se parece a 50 × 3 = 150, así que 141 tiene sentido.",
            "Egin estimazio bat lehenik: 47 × 3 50 × 3 = 150etik gertu dago; beraz, 141 zentzuzkoa da.",
            "Primer fes una estimació: 47 × 3 s’assembla a 50 × 3 = 150; per tant, 141 té sentit.",
            "Primeiro fai unha estimación: 47 × 3 parécese a 50 × 3 = 150; polo tanto, 141 ten sentido.",
        ]],
        mistakes: &[
            [
                "Forgetting the carry: 7 × 3 = 21, so write 1 and carry 2 tens to the next column.",
                "Olvidar lo que te llevas: 7 × 3 = 21, así que escribe 1 y llévate 2 decenas a la columna siguiente.",
                "Eraman beharrekoa ahaztea: 7 × 3 = 21; beraz, idatzi 1 eta eraman 2 hamarreko hurrengo zutabera.",
                "Oblidar el que t’emportes: 7 × 3 = 21; per tant, escriu 1 i emporta’t 2 desenes a la columna següent.",
                "Esquecer o que levas: 7 × 3 = 21; polo tanto, escribe 1 e leva 2 decenas á columna seguinte.",
            ],
            [
                "Forgetting that the 4 in 47 means 40: it is 40 × 3 = 120, not 4 × 3 = 12.",
                "Olvidar que el 4 de 47 vale 40: es 40 × 3 = 120, no 4 × 3 = 12.",
                "Ahaztea 47ko 4k 40 balio duela: 40 × 3 = 120 da, ez 4 × 3 = 12.",
                "Oblidar que el 4 de 47 val 40: és 40 × 3 = 120, no 4 × 3 = 12.",
                "Esquecer que o 4 de 47 vale 40: é 40 × 3 = 120, non 4 × 3 = 12.",
            ],
        ],
    },
    // ------------------------------------------------------------------ division_remainder
    LessonDef {
        key: "division_remainder",
        intro: [
            "Sometimes a number can't be shared out exactly. The quotient is how many times the divisor fits, and the remainder is what is left over.",
            "A veces un número no se puede repartir exactamente. El cociente es las veces que cabe el divisor, y el resto, lo que sobra.",
            "Batzuetan, zenbaki bat ezin da zehatz banatu. Zatidura zatitzailea zenbat aldiz sartzen den da, eta hondarra, soberan geratzen dena.",
            "De vegades un nombre no es pot repartir exactament. El quocient és les vegades que hi cap el divisor, i el residu, el que sobra.",
            "Ás veces un número non se pode repartir exactamente. O cociente é as veces que cabe o divisor, e o resto, o que sobra.",
        ],
        steps: &[
            [
                "Find the biggest multiple of the divisor that is not bigger than the number.",
                "Busca el mayor múltiplo del divisor que no sea mayor que el número.",
                "Bilatu zatitzailearen multiplorik handiena, zenbakia baino handiagoa ez dena.",
                "Busca el múltiple més gran del divisor que no sigui més gran que el nombre.",
                "Busca o maior múltiplo do divisor que non sexa maior ca o número.",
            ],
            [
                "The quotient is how many times the divisor fits.",
                "El cociente es las veces que cabe el divisor.",
                "Zatidura zatitzailea zenbat aldiz sartzen den da.",
                "El quocient és les vegades que hi cap el divisor.",
                "O cociente é as veces que cabe o divisor.",
            ],
            [
                "The remainder is the number minus that multiple. It must be smaller than the divisor.",
                "El resto es el número menos ese múltiplo. Tiene que ser menor que el divisor.",
                "Hondarra zenbakia ken multiplo hori da. Zatitzailea baino txikiagoa izan behar du.",
                "El residu és el nombre menys aquest múltiple. Ha de ser més petit que el divisor.",
                "O resto é o número menos ese múltiplo. Ten que ser menor ca o divisor.",
            ],
            [
                "Check: divisor × quotient + remainder = the number.",
                "Comprueba: divisor × cociente + resto = el número.",
                "Egiaztatu: zatitzailea × zatidura + hondarra = zenbakia.",
                "Comprova-ho: divisor × quocient + residu = el nombre.",
                "Compróbao: divisor × cociente + resto = o número.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the remainder?",
                "¿Cuál es el resto?",
                "Zein da hondarra?",
                "Quin és el residu?",
                "Cal é o resto?",
            ],
            expression: "23 ÷ 4",
            steps: &[
                StepDef {
                    text: [
                        "Multiples of 4: 4, 8, 12, 16, 20, 24. 24 is too big, so take 20.",
                        "Múltiplos de 4: 4, 8, 12, 16, 20, 24. 24 se pasa, así que toma 20.",
                        "4ren multiploak: 4, 8, 12, 16, 20, 24. 24 handiegia da; beraz, hartu 20.",
                        "Múltiples de 4: 4, 8, 12, 16, 20, 24. 24 es passa; per tant, agafa 20.",
                        "Múltiplos de 4: 4, 8, 12, 16, 20, 24. 24 pásase; polo tanto, colle 20.",
                    ],
                    expression: Some("4 × 5 = 20"),
                },
                StepDef {
                    text: [
                        "4 fits 5 times: the quotient is 5.",
                        "El 4 cabe 5 veces: el cociente es 5.",
                        "4 5 aldiz sartzen da: zatidura 5 da.",
                        "El 4 hi cap 5 vegades: el quocient és 5.",
                        "O 4 cabe 5 veces: o cociente é 5.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "What is left over is the remainder.",
                        "Lo que sobra es el resto.",
                        "Soberan geratzen dena hondarra da.",
                        "El que sobra és el residu.",
                        "O que sobra é o resto.",
                    ],
                    expression: Some("23 − 20 = 3"),
                },
                StepDef {
                    text: [
                        "Check: 4 × 5 + 3 = 23. The remainder is 3.",
                        "Comprueba: 4 × 5 + 3 = 23. El resto es 3.",
                        "Egiaztatu: 4 × 5 + 3 = 23. Hondarra 3 da.",
                        "Comprova-ho: 4 × 5 + 3 = 23. El residu és 3.",
                        "Compróbao: 4 × 5 + 3 = 23. O resto é 3.",
                    ],
                    expression: Some("4 × 5 + 3 = 23"),
                },
            ],
            answer: "3",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "The remainder is always smaller than the divisor. If it isn't, the divisor fits once more.",
            "El resto siempre es menor que el divisor. Si no lo es, el divisor cabe una vez más.",
            "Hondarra beti da zatitzailea baino txikiagoa. Hala ez bada, zatitzailea beste behin sartzen da.",
            "El residu sempre és més petit que el divisor. Si no ho és, el divisor hi cap una vegada més.",
            "O resto sempre é menor ca o divisor. Se non o é, o divisor cabe unha vez máis.",
        ]],
        mistakes: &[[
            "Giving the quotient (5) when the remainder (3) is asked, or the other way round. Read the question carefully.",
            "Dar el cociente (5) cuando se pide el resto (3), o al revés. Lee bien la pregunta.",
            "Zatidura (5) ematea hondarra (3) eskatzen denean, edo alderantziz. Irakurri ondo galdera.",
            "Donar el quocient (5) quan es demana el residu (3), o al revés. Llegeix bé la pregunta.",
            "Dar o cociente (5) cando se pide o resto (3), ou ao revés. Le ben a pregunta.",
        ]],
    },
];
