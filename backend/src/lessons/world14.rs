//! World 14 lessons (cycle 28): exponentials, logarithms & series.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::Figure;

fn growth_example() -> Figure {
    crate::generators::world14::curve_graph(300, (2, 1), 4)
}

pub(super) const LESSONS: &[LessonDef] = &[
    LessonDef {
        key: "powers_exponent_rules",
        intro: [
            "A power like 2^3 means 2 × 2 × 2. Powers of the same base follow simple rules, and the exponent can also be negative or a fraction.",
            "Una potencia como 2^3 significa 2 × 2 × 2. Las potencias de la misma base siguen reglas sencillas, y el exponente también puede ser negativo o una fracción.",
            "2^3 bezalako berretura batek 2 × 2 × 2 esan nahi du. Oinarri bereko berreturek arau errazak dituzte, eta berretzailea negatiboa edo zatikia ere izan daiteke.",
            "Una potència com 2^3 vol dir 2 × 2 × 2. Les potències de la mateixa base segueixen regles senzilles, i l’exponent també pot ser negatiu o una fracció.",
            "Unha potencia como 2^3 significa 2 × 2 × 2. As potencias da mesma base seguen regras sinxelas, e o expoñente tamén pode ser negativo ou unha fracción.",
        ],
        steps: &[
            [
                "Multiplying powers of the same base: add the exponents. Dividing: subtract them.",
                "Al multiplicar potencias de la misma base, suma los exponentes. Al dividir, réstalos.",
                "Oinarri bereko berreturak biderkatzean, batu berretzaileak. Zatitzean, kendu.",
                "En multiplicar potències de la mateixa base, suma els exponents. En dividir, resta’ls.",
                "Ao multiplicar potencias da mesma base, suma os expoñentes. Ao dividir, réstaos.",
            ],
            [
                "A power of a power: multiply the exponents, (3^2)^3 = 3^6.",
                "Potencia de una potencia: multiplica los exponentes, (3^2)^3 = 3^6.",
                "Berretura baten berretura: biderkatu berretzaileak, (3^2)^3 = 3^6.",
                "Potència d’una potència: multiplica els exponents, (3^2)^3 = 3^6.",
                "Potencia dunha potencia: multiplica os expoñentes, (3^2)^3 = 3^6.",
            ],
            [
                "A negative exponent turns the number over: 2^(−3) = 1 ÷ 2^3 = 1/8. The exponent 1/n is the n-th root: 27^(1/3) = 3.",
                "Un exponente negativo da la vuelta al número: 2^(−3) = 1 ÷ 2^3 = 1/8. El exponente 1/n es la raíz n-ésima: 27^(1/3) = 3.",
                "Berretzaile negatiboak zenbakia irauli egiten du: 2^(−3) = 1 ÷ 2^3 = 1/8. 1/n berretzailea n-garren erroa da: 27^(1/3) = 3.",
                "Un exponent negatiu gira el nombre: 2^(−3) = 1 ÷ 2^3 = 1/8. L’exponent 1/n és l’arrel n-èsima: 27^(1/3) = 3.",
                "Un expoñente negativo dálle a volta ao número: 2^(−3) = 1 ÷ 2^3 = 1/8. O expoñente 1/n é a raíz n-ésima: 27^(1/3) = 3.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Write the result as a single power: what is the missing exponent?",
                "Escribe el resultado como una sola potencia: ¿cuál es el exponente que falta?",
                "Idatzi emaitza berretura bakar gisa: zein da falta den berretzailea?",
                "Escriu el resultat com una sola potència: quin és l’exponent que falta?",
                "Escribe o resultado como unha soa potencia: cal é o expoñente que falta?",
            ],
            expression: "2^3 × 2^4 = 2^?",
            steps: &[
                StepDef {
                    text: [
                        "Same base 2: add the exponents.",
                        "Misma base 2: suma los exponentes.",
                        "Oinarri bera, 2: batu berretzaileak.",
                        "Mateixa base 2: suma els exponents.",
                        "Mesma base 2: suma os expoñentes.",
                    ],
                    expression: Some("2^3 × 2^4 = 2^(3 + 4) = 2^7 = 128"),
                },
                StepDef {
                    text: [
                        "The missing exponent is 7.",
                        "El exponente que falta es 7.",
                        "Falta den berretzailea 7 da.",
                        "L’exponent que falta és 7.",
                        "O expoñente que falta é 7.",
                    ],
                    expression: Some("2^3 × 2^4 = 2^7"),
                },
            ],
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Any number (except 0) to the power of 0 is 1: 5^0 = 1.",
            "Cualquier número (menos el 0) elevado a 0 es 1: 5^0 = 1.",
            "Edozein zenbaki (0 izan ezik) 0ra berretuta 1 da: 5^0 = 1.",
            "Qualsevol nombre (excepte el 0) elevat a 0 és 1: 5^0 = 1.",
            "Calquera número (agás o 0) elevado a 0 é 1: 5^0 = 1.",
        ]],
        mistakes: &[
            [
                "Multiplying the exponents in 2^3 × 2^4 (2^12): they are added (2^7).",
                "Multiplicar los exponentes en 2^3 × 2^4 (2^12): se suman (2^7).",
                "2^3 × 2^4 kalkuluan berretzaileak biderkatzea (2^12): batu egiten dira (2^7).",
                "Multiplicar els exponents a 2^3 × 2^4 (2^12): se sumen (2^7).",
                "Multiplicar os expoñentes en 2^3 × 2^4 (2^12): súmanse (2^7).",
            ],
            [
                "Reading 2^(−3) as −8: a negative exponent gives 1/8, a positive number.",
                "Leer 2^(−3) como −8: un exponente negativo da 1/8, un número positivo.",
                "2^(−3) −8 bezala irakurtzea: berretzaile negatiboak 1/8 ematen du, zenbaki positibo bat.",
                "Llegir 2^(−3) com a −8: un exponent negatiu dona 1/8, un nombre positiu.",
                "Ler 2^(−3) como −8: un expoñente negativo dá 1/8, un número positivo.",
            ],
        ],
    },
    LessonDef {
        key: "log_basics",
        intro: [
            "The logarithm log₂ 8 asks: to which power must I raise 2 to get 8? Since 2^3 = 8, log₂ 8 = 3.",
            "El logaritmo log₂ 8 pregunta: ¿a qué potencia hay que elevar 2 para obtener 8? Como 2^3 = 8, log₂ 8 = 3.",
            "log₂ 8 logaritmoak galdetzen du: zein berretzaile jarri behar zaio 2ri 8 lortzeko? 2^3 = 8 denez, log₂ 8 = 3.",
            "El logaritme log₂ 8 pregunta: a quina potència cal elevar 2 per obtenir 8? Com que 2^3 = 8, log₂ 8 = 3.",
            "O logaritmo log₂ 8 pregunta: a que potencia hai que elevar 2 para obter 8? Como 2^3 = 8, log₂ 8 = 3.",
        ],
        steps: &[
            [
                "Write the number as a power of the base: the exponent is the logarithm.",
                "Escribe el número como potencia de la base: el exponente es el logaritmo.",
                "Idatzi zenbakia oinarriaren berretura gisa: berretzailea da logaritmoa.",
                "Escriu el nombre com a potència de la base: l’exponent és el logaritme.",
                "Escribe o número como potencia da base: o expoñente é o logaritmo.",
            ],
            [
                "Rules: log₂ 4 + log₂ 8 = log₂ 32 (multiply), log₂ 40 − log₂ 5 = log₂ 8 (divide), log₃ (9^4) = 4 × log₃ 9.",
                "Reglas: log₂ 4 + log₂ 8 = log₂ 32 (multiplica), log₂ 40 − log₂ 5 = log₂ 8 (divide), log₃ (9^4) = 4 × log₃ 9.",
                "Arauak: log₂ 4 + log₂ 8 = log₂ 32 (biderkatu), log₂ 40 − log₂ 5 = log₂ 8 (zatitu), log₃ (9^4) = 4 × log₃ 9.",
                "Regles: log₂ 4 + log₂ 8 = log₂ 32 (multiplica), log₂ 40 − log₂ 5 = log₂ 8 (divideix), log₃ (9^4) = 4 × log₃ 9.",
                "Regras: log₂ 4 + log₂ 8 = log₂ 32 (multiplica), log₂ 40 − log₂ 5 = log₂ 8 (divide), log₃ (9^4) = 4 × log₃ 9.",
            ],
            [
                "Change of base: log₂ 7 = ln 7 ÷ ln 2 (the logarithm of the number over the logarithm of the base).",
                "Cambio de base: log₂ 7 = ln 7 ÷ ln 2 (el logaritmo del número entre el logaritmo de la base).",
                "Oinarri-aldaketa: log₂ 7 = ln 7 ÷ ln 2 (zenbakiaren logaritmoa zati oinarriaren logaritmoa).",
                "Canvi de base: log₂ 7 = ln 7 ÷ ln 2 (el logaritme del nombre entre el logaritme de la base).",
                "Cambio de base: log₂ 7 = ln 7 ÷ ln 2 (o logaritmo do número entre o logaritmo da base).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the logarithm.",
                "Calcula el logaritmo.",
                "Kalkulatu logaritmoa.",
                "Calcula el logaritme.",
                "Calcula o logaritmo.",
            ],
            expression: "log₂ 8 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Powers of 2 until we reach 8.",
                        "Potencias de 2 hasta llegar a 8.",
                        "2ren berreturak, 8ra iritsi arte.",
                        "Potències de 2 fins a arribar a 8.",
                        "Potencias de 2 ata chegar a 8.",
                    ],
                    expression: Some("2^1 = 2; 2^2 = 4; 2^3 = 8"),
                },
                StepDef {
                    text: [
                        "The exponent is 3.",
                        "El exponente es 3.",
                        "Berretzailea 3 da.",
                        "L’exponent és 3.",
                        "O expoñente é 3.",
                    ],
                    expression: Some("log₂ 8 = 3"),
                },
            ],
            answer: "3",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "log₂ 1 = 0 (because 2^0 = 1) and log₂ 2 = 1; the logarithm of a number between 0 and 1 is negative: log₂ (1/8) = −3.",
            "log₂ 1 = 0 (porque 2^0 = 1) y log₂ 2 = 1; el logaritmo de un número entre 0 y 1 es negativo: log₂ (1/8) = −3.",
            "log₂ 1 = 0 (2^0 = 1 delako) eta log₂ 2 = 1; 0 eta 1 arteko zenbaki baten logaritmoa negatiboa da: log₂ (1/8) = −3.",
            "log₂ 1 = 0 (perquè 2^0 = 1) i log₂ 2 = 1; el logaritme d’un nombre entre 0 i 1 és negatiu: log₂ (1/8) = −3.",
            "log₂ 1 = 0 (porque 2^0 = 1) e log₂ 2 = 1; o logaritmo dun número entre 0 e 1 é negativo: log₂ (1/8) = −3.",
        ]],
        mistakes: &[[
            "Dividing (8 ÷ 2 = 4): log₂ 8 is the exponent, 3.",
            "Dividir (8 ÷ 2 = 4): log₂ 8 es el exponente, 3.",
            "Zatitzea (8 ÷ 2 = 4): log₂ 8 berretzailea da, 3.",
            "Dividir (8 ÷ 2 = 4): log₂ 8 és l’exponent, 3.",
            "Dividir (8 ÷ 2 = 4): log₂ 8 é o expoñente, 3.",
        ]],
    },
    LessonDef {
        key: "exponential_equations",
        intro: [
            "In an exponential equation the unknown is in the exponent, as in 4^x = 8. Write both sides as powers of the same base and compare the exponents.",
            "En una ecuación exponencial la incógnita está en el exponente, como en 4^x = 8. Escribe los dos lados como potencias de la misma base y compara los exponentes.",
            "Ekuazio esponentzial batean ezezaguna berretzailean dago, 4^x = 8 ekuazioan bezala. Idatzi bi aldeak oinarri bereko berretura gisa eta alderatu berretzaileak.",
            "En una equació exponencial la incògnita és a l’exponent, com a 4^x = 8. Escriu els dos costats com a potències de la mateixa base i compara els exponents.",
            "Nunha ecuación exponencial a incógnita está no expoñente, como en 4^x = 8. Escribe os dous lados como potencias da mesma base e compara os expoñentes.",
        ],
        steps: &[
            [
                "Find a common base: 4 = 2^2 and 8 = 2^3.",
                "Busca una base común: 4 = 2^2 y 8 = 2^3.",
                "Bilatu oinarri komun bat: 4 = 2^2 eta 8 = 2^3.",
                "Busca una base comuna: 4 = 2^2 i 8 = 2^3.",
                "Busca unha base común: 4 = 2^2 e 8 = 2^3.",
            ],
            [
                "Equal powers of the same base have equal exponents: solve the equation of the exponents.",
                "Potencias iguales de la misma base tienen exponentes iguales: resuelve la ecuación de los exponentes.",
                "Oinarri bereko berretura berdinek berretzaile berdinak dituzte: ebatzi berretzaileen ekuazioa.",
                "Potències iguals de la mateixa base tenen exponents iguals: resol l’equació dels exponents.",
                "Potencias iguais da mesma base teñen expoñentes iguais: resolve a ecuación dos expoñentes.",
            ],
            [
                "A logarithm equation log₂ x = 5 becomes a power: x = 2^5 = 32.",
                "Una ecuación con logaritmos log₂ x = 5 se convierte en una potencia: x = 2^5 = 32.",
                "log₂ x = 5 ekuazio logaritmikoa berretura bihurtzen da: x = 2^5 = 32.",
                "Una equació amb logaritmes log₂ x = 5 es converteix en una potència: x = 2^5 = 32.",
                "Unha ecuación con logaritmos log₂ x = 5 convértese nunha potencia: x = 2^5 = 32.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the equation for x.",
                "Resuelve la ecuación y halla x.",
                "Ebatzi ekuazioa eta aurkitu x.",
                "Resol l’equació i troba x.",
                "Resolve a ecuación e acha x.",
            ],
            expression: "4^x = 8 → x = ?",
            steps: &[
                StepDef {
                    text: [
                        "Both are powers of 2.",
                        "Los dos son potencias de 2.",
                        "Biak dira 2ren berreturak.",
                        "Tots dos són potències de 2.",
                        "Os dous son potencias de 2.",
                    ],
                    expression: Some("4 = 2^2; 8 = 2^3"),
                },
                StepDef {
                    text: [
                        "Rewrite the equation with base 2.",
                        "Reescribe la ecuación con base 2.",
                        "Berridatzi ekuazioa 2 oinarriarekin.",
                        "Reescriu l’equació amb base 2.",
                        "Reescribe a ecuación con base 2.",
                    ],
                    expression: Some("2^(2x) = 2^3"),
                },
                StepDef {
                    text: [
                        "Compare the exponents: x is 3/2.",
                        "Compara los exponentes: x vale 3/2.",
                        "Alderatu berretzaileak: x 3/2 da.",
                        "Compara els exponents: x val 3/2.",
                        "Compara os expoñentes: x vale 3/2.",
                    ],
                    expression: Some("2x = 3 → x = 3/2"),
                },
            ],
            answer: "3/2",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "When the number is not a power of the base, the exact answer is a logarithm: 3^x = 7 → x = log₃ 7.",
            "Cuando el número no es una potencia de la base, la respuesta exacta es un logaritmo: 3^x = 7 → x = log₃ 7.",
            "Zenbakia oinarriaren berretura ez denean, erantzun zehatza logaritmo bat da: 3^x = 7 → x = log₃ 7.",
            "Quan el nombre no és una potència de la base, la resposta exacta és un logaritme: 3^x = 7 → x = log₃ 7.",
            "Cando o número non é unha potencia da base, a resposta exacta é un logaritmo: 3^x = 7 → x = log₃ 7.",
        ]],
        mistakes: &[[
            "Dividing the numbers (2^x = 32 → x = 16): x is the exponent, 5.",
            "Dividir los números (2^x = 32 → x = 16): x es el exponente, 5.",
            "Zenbakiak zatitzea (2^x = 32 → x = 16): x berretzailea da, 5.",
            "Dividir els nombres (2^x = 32 → x = 16): x és l’exponent, 5.",
            "Dividir os números (2^x = 32 → x = 16): x é o expoñente, 5.",
        ]],
    },
    LessonDef {
        key: "growth_decay",
        intro: [
            "When something is multiplied by the same factor every period, it grows (factor above 1) or decays (factor below 1) exponentially: A = a × f^t, with a the start amount and f the factor.",
            "Cuando algo se multiplica por el mismo factor en cada periodo, crece (factor mayor que 1) o decrece (factor menor que 1) de forma exponencial: A = a × f^t, con a la cantidad inicial y f el factor.",
            "Zerbait aldi bakoitzean faktore beraz biderkatzen denean, esponentzialki hazten da (1 baino faktore handiagoa) edo txikitzen da (1 baino txikiagoa): A = a × f^t, a hasierako kopurua eta f faktorea izanik.",
            "Quan una cosa es multiplica pel mateix factor a cada període, creix (factor més gran que 1) o decreix (factor més petit que 1) de manera exponencial: A = a × f^t, amb a la quantitat inicial i f el factor.",
            "Cando algo se multiplica polo mesmo factor en cada período, medra (factor maior ca 1) ou decrece (factor menor ca 1) de forma exponencial: A = a × f^t, con a a cantidade inicial e f o factor.",
        ],
        steps: &[
            [
                "Find the factor: doubling is 2, halving is 1/2, growing by 10% is 1.1, going down by 10% is 0.9.",
                "Halla el factor: duplicar es 2, reducir a la mitad es 1/2, crecer un 10 % es 1,1, bajar un 10 % es 0,9.",
                "Aurkitu faktorea: bikoiztea 2 da, erdira jaistea 1/2, % 10 haztea 1,1, % 10 jaistea 0,9.",
                "Troba el factor: duplicar és 2, reduir a la meitat és 1/2, créixer un 10 % és 1,1, baixar un 10 % és 0,9.",
                "Acha o factor: duplicar é 2, reducir á metade é 1/2, medrar un 10 % é 1,1, baixar un 10 % é 0,9.",
            ],
            [
                "Raise the factor to the number of periods, then multiply by the start amount.",
                "Eleva el factor al número de periodos y multiplica por la cantidad inicial.",
                "Berretu faktorea aldi kopurura, eta biderkatu hasierako kopuruaz.",
                "Eleva el factor al nombre de períodes i multiplica per la quantitat inicial.",
                "Eleva o factor ao número de períodos e multiplica pola cantidade inicial.",
            ],
            [
                "The percentage per period is the distance of the factor from 1: 1.08 means +8%, 0.85 means −15%.",
                "El porcentaje por periodo es la distancia del factor a 1: 1,08 significa +8 %, 0,85 significa −15 %.",
                "Aldi bakoitzeko ehunekoa faktoretik 1erako distantzia da: 1,08 +% 8 da, 0,85 −% 15.",
                "El percentatge per període és la distància del factor fins a 1: 1,08 vol dir +8 %, 0,85 vol dir −15 %.",
                "A porcentaxe por período é a distancia do factor ata 1: 1,08 significa +8 %, 0,85 significa −15 %.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "A colony of 300 bacteria doubles every hour. N(t) is the number of bacteria after t hours. Find N(4).",
                "Una colonia de 300 bacterias se duplica cada hora. N(t) es el número de bacterias al cabo de t horas. Halla N(4).",
                "300 bakterioko kolonia bat ordu bakoitzean bikoizten da. N(t) t ordu igaro ondorengo bakterio kopurua da. Aurkitu N(4).",
                "Una colònia de 300 bacteris es duplica cada hora. N(t) és el nombre de bacteris al cap de t hores. Troba N(4).",
                "Unha colonia de 300 bacterias duplícase cada hora. N(t) é o número de bacterias ao cabo de t horas. Acha N(4).",
            ],
            expression: "N(t) = 300 × 2^t → N(4) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Four doublings: the factor is 2^4.",
                        "Cuatro duplicaciones: el factor es 2^4.",
                        "Lau bikoizketa: faktorea 2^4 da.",
                        "Quatre duplicacions: el factor és 2^4.",
                        "Catro duplicacións: o factor é 2^4.",
                    ],
                    expression: Some("2^4 = 2 × 2 × 2 × 2 = 16"),
                },
                StepDef {
                    text: [
                        "Multiply by the start amount: 4800 bacteria.",
                        "Multiplica por la cantidad inicial: 4800 bacterias.",
                        "Biderkatu hasierako kopuruaz: 4800 bakterio.",
                        "Multiplica per la quantitat inicial: 4800 bacteris.",
                        "Multiplica pola cantidade inicial: 4800 bacterias.",
                    ],
                    expression: Some("N(4) = 300 × 2^4 = 300 × 16 = 4800"),
                },
            ],
            answer: "4800",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(growth_example),
        },
        tips: &[[
            "Compound interest is growth too: 2000 € at 10% a year for 2 years is 2000 × 1.1^2 = 2420 €.",
            "El interés compuesto también es crecimiento: 2000 € al 10 % anual durante 2 años son 2000 × 1,1^2 = 2420 €.",
            "Interes konposatua ere hazkundea da: 2000 € urteko % 10ean 2 urtez, 2000 × 1,1^2 = 2420 €.",
            "L’interès compost també és creixement: 2000 € al 10 % anual durant 2 anys són 2000 × 1,1^2 = 2420 €.",
            "O xuro composto tamén é crecemento: 2000 € ao 10 % anual durante 2 anos son 2000 × 1,1^2 = 2420 €.",
        ]],
        mistakes: &[[
            "Multiplying by the factor and by t (300 × 2 × 4 = 2400): the factor is applied once every hour, 2^4.",
            "Multiplicar por el factor y por t (300 × 2 × 4 = 2400): el factor se aplica una vez cada hora, 2^4.",
            "Faktoreaz eta t-z biderkatzea (300 × 2 × 4 = 2400): faktorea ordu bakoitzean behin aplikatzen da, 2^4.",
            "Multiplicar pel factor i per t (300 × 2 × 4 = 2400): el factor s’aplica una vegada cada hora, 2^4.",
            "Multiplicar polo factor e por t (300 × 2 × 4 = 2400): o factor aplícase unha vez cada hora, 2^4.",
        ]],
    },
    LessonDef {
        key: "series_sums",
        intro: [
            "A series is the sum of the terms of a sequence. S(n) is the sum of the first n terms; some geometric series even have a sum to infinity.",
            "Una serie es la suma de los términos de una sucesión. S(n) es la suma de los n primeros términos; algunas series geométricas tienen incluso suma infinita.",
            "Serie bat segida baten gaien batura da. S(n) lehen n gaien batura da; serie geometriko batzuek batura infinitua ere badute.",
            "Una sèrie és la suma dels termes d’una successió. S(n) és la suma dels n primers termes; algunes sèries geomètriques tenen fins i tot suma infinita.",
            "Unha serie é a suma dos termos dunha sucesión. S(n) é a suma dos n primeiros termos; algunhas series xeométricas teñen mesmo suma infinita.",
        ],
        steps: &[
            [
                "Arithmetic (add d each time): S(n) = n × (first + last) ÷ 2.",
                "Aritmética (se suma d cada vez): S(n) = n × (primero + último) ÷ 2.",
                "Aritmetikoa (aldi bakoitzean d batzen da): S(n) = n × (lehena + azkena) ÷ 2.",
                "Aritmètica (se suma d cada vegada): S(n) = n × (primer + últim) ÷ 2.",
                "Aritmética (súmase d cada vez): S(n) = n × (primeiro + último) ÷ 2.",
            ],
            [
                "Geometric (multiply by r each time): S(n) = a × (r^n − 1) ÷ (r − 1).",
                "Geométrica (se multiplica por r cada vez): S(n) = a × (r^n − 1) ÷ (r − 1).",
                "Geometrikoa (aldi bakoitzean r-z biderkatzen da): S(n) = a × (r^n − 1) ÷ (r − 1).",
                "Geomètrica (es multiplica per r cada vegada): S(n) = a × (r^n − 1) ÷ (r − 1).",
                "Xeométrica (multiplícase por r cada vez): S(n) = a × (r^n − 1) ÷ (r − 1).",
            ],
            [
                "If r is between −1 and 1, the sum to infinity is a ÷ (1 − r).",
                "Si r está entre −1 y 1, la suma infinita es a ÷ (1 − r).",
                "r −1 eta 1 artean badago, batura infinitua a ÷ (1 − r) da.",
                "Si r és entre −1 i 1, la suma infinita és a ÷ (1 − r).",
                "Se r está entre −1 e 1, a suma infinita é a ÷ (1 − r).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the sum of the first 10 terms.",
                "Halla la suma de los 10 primeros términos.",
                "Aurkitu lehen 10 gaien batura.",
                "Troba la suma dels 10 primers termes.",
                "Acha a suma dos 10 primeiros termos.",
            ],
            expression: "3, 7, 11, … → S(10) = ?",
            steps: &[
                StepDef {
                    text: [
                        "It adds 4 each time. The 10th term:",
                        "Se suma 4 cada vez. El término 10:",
                        "Aldi bakoitzean 4 batzen da. 10. gaia:",
                        "Se suma 4 cada vegada. El terme 10:",
                        "Súmase 4 cada vez. O termo 10:",
                    ],
                    expression: Some("3 + 9 × 4 = 39"),
                },
                StepDef {
                    text: [
                        "First plus last, times the number of terms, halved: 210.",
                        "Primero más último, por el número de términos, entre 2: 210.",
                        "Lehena gehi azkena, bider gai kopurua, zati 2: 210.",
                        "Primer més últim, pel nombre de termes, entre 2: 210.",
                        "Primeiro máis último, polo número de termos, entre 2: 210.",
                    ],
                    expression: Some("10 × (3 + 39) ÷ 2 = 210"),
                },
            ],
            answer: "210",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "8 + 4 + 2 + 1 + … never passes 16: 8 ÷ (1 − 1/2) = 16.",
            "8 + 4 + 2 + 1 + … nunca pasa de 16: 8 ÷ (1 − 1/2) = 16.",
            "8 + 4 + 2 + 1 + … ez da inoiz 16tik pasatzen: 8 ÷ (1 − 1/2) = 16.",
            "8 + 4 + 2 + 1 + … mai no passa de 16: 8 ÷ (1 − 1/2) = 16.",
            "8 + 4 + 2 + 1 + … nunca pasa de 16: 8 ÷ (1 − 1/2) = 16.",
        ]],
        mistakes: &[[
            "Forgetting to halve (10 × 42 = 420): the sum is 210.",
            "Olvidar dividir entre 2 (10 × 42 = 420): la suma es 210.",
            "2z zatitzea ahaztea (10 × 42 = 420): batura 210 da.",
            "Oblidar dividir entre 2 (10 × 42 = 420): la suma és 210.",
            "Esquecer dividir entre 2 (10 × 42 = 420): a suma é 210.",
        ]],
    },
];
