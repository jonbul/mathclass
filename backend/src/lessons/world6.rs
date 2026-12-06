//! World 6 — integers and powers.

use super::{ExampleDef, LessonDef, StepDef, SIGNS};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ compare_integers
    LessonDef {
        key: "compare_integers",
        intro: [
            "Negative numbers are smaller than 0. On the number line, numbers get bigger to the right and smaller to the left.",
            "Los números negativos son menores que 0. En la recta numérica, los números crecen hacia la derecha y disminuyen hacia la izquierda.",
            "Zenbaki negatiboak 0 baino txikiagoak dira. Zenbaki-zuzenean, zenbakiak handitu egiten dira eskuinerantz, eta txikitu ezkerrerantz.",
            "Els nombres negatius són més petits que 0. A la recta numèrica, els nombres creixen cap a la dreta i disminueixen cap a l’esquerra.",
            "Os números negativos son menores ca 0. Na recta numérica, os números crecen cara á dereita e diminúen cara á esquerda.",
        ],
        steps: &[
            [
                "Picture the number line: the number further to the left is the smaller one.",
                "Imagina la recta numérica: el número que está más a la izquierda es el menor.",
                "Irudikatu zenbaki-zuzena: ezkerrerago dagoen zenbakia da txikiena.",
                "Imagina la recta numèrica: el nombre que és més a l’esquerra és el més petit.",
                "Imaxina a recta numérica: o número que está máis á esquerda é o menor.",
            ],
            [
                "Every negative number is smaller than 0 and than every positive number.",
                "Todo número negativo es menor que 0 y que cualquier número positivo.",
                "Zenbaki negatibo oro 0 baino eta edozein zenbaki positibo baino txikiagoa da.",
                "Tot nombre negatiu és més petit que 0 i que qualsevol nombre positiu.",
                "Todo número negativo é menor ca 0 e ca calquera número positivo.",
            ],
            [
                "Between two negative numbers, the one further from 0 is smaller: −8 < −3.",
                "Entre dos números negativos, el que está más lejos del 0 es menor: −8 < −3.",
                "Bi zenbaki negatiboren artean, 0tik urrunen dagoena da txikiena: −8 < −3.",
                "Entre dos nombres negatius, el que és més lluny del 0 és més petit: −8 < −3.",
                "Entre dous números negativos, o que está máis lonxe do 0 é menor: −8 < −3.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Choose the correct sign: <, > or =",
                "Elige el signo correcto: <, > o =",
                "Aukeratu ikur zuzena: <, > edo =",
                "Tria el signe correcte: <, > o =",
                "Escolle o signo correcto: <, > ou =",
            ],
            expression: "−5 ? −2",
            steps: &[
                StepDef {
                    text: [
                        "Both are negative. On the number line, −5 is further to the left than −2.",
                        "Los dos son negativos. En la recta numérica, −5 está más a la izquierda que −2.",
                        "Biak negatiboak dira. Zenbaki-zuzenean, −5 −2 baino ezkerrerago dago.",
                        "Tots dos són negatius. A la recta numèrica, −5 és més a l’esquerra que −2.",
                        "Os dous son negativos. Na recta numérica, −5 está máis á esquerda ca −2.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "−5 is further from 0, so it is the smaller number.",
                        "−5 está más lejos del 0, así que es el menor.",
                        "−5 0tik urrunago dago; beraz, txikiagoa da.",
                        "−5 és més lluny del 0; per tant, és el més petit.",
                        "−5 está máis lonxe do 0; polo tanto, é o menor.",
                    ],
                    expression: Some("−2 > −5"),
                },
                StepDef {
                    text: [
                        "So −5 < −2.",
                        "Así que −5 < −2.",
                        "Beraz, −5 < −2.",
                        "Per tant, −5 < −2.",
                        "Polo tanto, −5 < −2.",
                    ],
                    expression: Some("−5 < −2"),
                },
            ],
            answer: "<",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(SIGNS),
            figure: None,
        },
        tips: &[[
            "Think of temperatures: −5 degrees is colder than −2 degrees.",
            "Piensa en temperaturas: −5 grados es más frío que −2 grados.",
            "Pentsatu tenperaturetan: −5 gradu −2 gradu baino hotzagoa da.",
            "Pensa en temperatures: −5 graus és més fred que −2 graus.",
            "Pensa en temperaturas: −5 graos é máis frío ca −2 graos.",
        ]],
        mistakes: &[[
            "Ignoring the sign: −5 is not bigger than −2 just because 5 > 2.",
            "Olvidar el signo: −5 no es mayor que −2 solo porque 5 > 2.",
            "Zeinua ahaztea: −5 ez da −2 baino handiagoa 5 > 2 delako.",
            "Oblidar el signe: −5 no és més gran que −2 només perquè 5 > 2.",
            "Esquecer o signo: −5 non é maior ca −2 só porque 5 > 2.",
        ]],
    },
    // ------------------------------------------------------------------ add_sub_integers
    LessonDef {
        key: "add_sub_integers",
        intro: [
            "To add and subtract integers, use the sign rules or move along the number line.",
            "Para sumar y restar números enteros, usa las reglas de los signos o muévete por la recta numérica.",
            "Zenbaki osoak batu eta kentzeko, erabili zeinuen arauak edo mugitu zenbaki-zuzenean.",
            "Per sumar i restar nombres enters, fes servir les regles dels signes o mou-te per la recta numèrica.",
            "Para sumar e restar números enteiros, usa as regras dos signos ou móvete pola recta numérica.",
        ],
        steps: &[
            [
                "Subtracting is adding the opposite: 5 − (−2) = 5 + 2 and 5 − 2 = 5 + (−2).",
                "Restar es sumar el opuesto: 5 − (−2) = 5 + 2 y 5 − 2 = 5 + (−2).",
                "Kentzea aurkakoa batzea da: 5 − (−2) = 5 + 2 eta 5 − 2 = 5 + (−2).",
                "Restar és sumar l’oposat: 5 − (−2) = 5 + 2 i 5 − 2 = 5 + (−2).",
                "Restar é sumar o oposto: 5 − (−2) = 5 + 2 e 5 − 2 = 5 + (−2).",
            ],
            [
                "Same signs: add the sizes and keep the sign (−4 + (−3) = −7).",
                "Mismo signo: suma los valores y mantén el signo (−4 + (−3) = −7).",
                "Zeinu bera: batu balioak eta mantendu zeinua (−4 + (−3) = −7).",
                "Mateix signe: suma els valors i mantén el signe (−4 + (−3) = −7).",
                "Mesmo signo: suma os valores e mantén o signo (−4 + (−3) = −7).",
            ],
            [
                "Different signs: subtract the sizes and take the sign of the number further from 0 (−7 + 3 = −4).",
                "Signos distintos: resta los valores y pon el signo del número más lejano al 0 (−7 + 3 = −4).",
                "Zeinu desberdinak: kendu balioak, eta jarri 0tik urrunen dagoen zenbakiaren zeinua (−7 + 3 = −4).",
                "Signes diferents: resta els valors i posa el signe del nombre més allunyat del 0 (−7 + 3 = −4).",
                "Signos distintos: resta os valores e pon o signo do número máis afastado do 0 (−7 + 3 = −4).",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "−3 − (−8) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Subtracting −8 is the same as adding 8.",
                        "Restar −8 es lo mismo que sumar 8.",
                        "−8 kentzea 8 batzea bezala da.",
                        "Restar −8 és el mateix que sumar 8.",
                        "Restar −8 é o mesmo que sumar 8.",
                    ],
                    expression: Some("−3 − (−8) = −3 + 8"),
                },
                StepDef {
                    text: [
                        "Different signs: 8 − 3 = 5, and 8 is further from 0, so the result is positive.",
                        "Signos distintos: 8 − 3 = 5, y el 8 está más lejos del 0, así que el resultado es positivo.",
                        "Zeinu desberdinak: 8 − 3 = 5, eta 8 0tik urrunago dago; beraz, emaitza positiboa da.",
                        "Signes diferents: 8 − 3 = 5, i el 8 és més lluny del 0; per tant, el resultat és positiu.",
                        "Signos distintos: 8 − 3 = 5, e o 8 está máis lonxe do 0; polo tanto, o resultado é positivo.",
                    ],
                    expression: Some("8 − 3 = 5"),
                },
                StepDef {
                    text: [
                        "So −3 − (−8) = 5.",
                        "Así que −3 − (−8) = 5.",
                        "Beraz, −3 − (−8) = 5.",
                        "Per tant, −3 − (−8) = 5.",
                        "Polo tanto, −3 − (−8) = 5.",
                    ],
                    expression: Some("−3 − (−8) = 5"),
                },
            ],
            answer: "5",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "On the number line: adding a positive number moves you right; adding a negative number moves you left.",
            "En la recta numérica: sumar un número positivo te mueve a la derecha; sumar uno negativo, a la izquierda.",
            "Zenbaki-zuzenean: zenbaki positibo bat batzean eskuinera mugitzen zara; negatibo bat batzean, ezkerrera.",
            "A la recta numèrica: sumar un nombre positiu et mou cap a la dreta; sumar-ne un de negatiu, cap a l’esquerra.",
            "Na recta numérica: sumar un número positivo móvete cara á dereita; sumar un negativo, cara á esquerda.",
        ]],
        mistakes: &[
            [
                "Treating − (−8) as − 8: two minus signs together make a plus.",
                "Tratar − (−8) como − 8: dos signos menos seguidos son un más.",
                "− (−8) − 8 balitz bezala hartzea: bi ken zeinu jarraian gehi bat dira.",
                "Tractar − (−8) com si fos − 8: dos signes menys seguits fan un més.",
                "Tratar − (−8) coma se fose − 8: dous signos menos seguidos son un máis.",
            ],
            [
                "Keeping the wrong sign: −7 + 3 is −4, not 4.",
                "Poner el signo equivocado: −7 + 3 es −4, no 4.",
                "Zeinu okerra jartzea: −7 + 3 −4 da, ez 4.",
                "Posar el signe equivocat: −7 + 3 és −4, no 4.",
                "Poñer o signo equivocado: −7 + 3 é −4, non 4.",
            ],
        ],
    },
    // ------------------------------------------------------------------ mul_div_integers
    LessonDef {
        key: "mul_div_integers",
        intro: [
            "Multiply or divide the numbers without their signs, then decide the sign with the rule of signs.",
            "Multiplica o divide los números sin sus signos y después decide el signo con la regla de los signos.",
            "Biderkatu edo zatitu zenbakiak zeinurik gabe, eta gero erabaki zeinua zeinuen arauarekin.",
            "Multiplica o divideix els nombres sense els signes i després decideix el signe amb la regla dels signes.",
            "Multiplica ou divide os números sen os seus signos e despois decide o signo coa regra dos signos.",
        ],
        steps: &[
            [
                "Multiply or divide the sizes, without the signs.",
                "Multiplica o divide los valores, sin los signos.",
                "Biderkatu edo zatitu balioak, zeinurik gabe.",
                "Multiplica o divideix els valors, sense els signes.",
                "Multiplica ou divide os valores, sen os signos.",
            ],
            [
                "Same signs give +: (+) × (+) = (+) and (−) × (−) = (+).",
                "Signos iguales dan +: (+) × (+) = (+) y (−) × (−) = (+).",
                "Zeinu berdinek + ematen dute: (+) × (+) = (+) eta (−) × (−) = (+).",
                "Signes iguals donen +: (+) × (+) = (+) i (−) × (−) = (+).",
                "Signos iguais dan +: (+) × (+) = (+) e (−) × (−) = (+).",
            ],
            [
                "Different signs give −: (+) × (−) = (−). The same rule works for ÷.",
                "Signos distintos dan −: (+) × (−) = (−). La misma regla sirve para ÷.",
                "Zeinu desberdinek − ematen dute: (+) × (−) = (−). Arau bera balio du ÷ ikurrerako.",
                "Signes diferents donen −: (+) × (−) = (−). La mateixa regla serveix per a ÷.",
                "Signos distintos dan −: (+) × (−) = (−). A mesma regra serve para ÷.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "−6 × 4 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Multiply without the signs.",
                        "Multiplica sin los signos.",
                        "Biderkatu zeinurik gabe.",
                        "Multiplica sense els signes.",
                        "Multiplica sen os signos.",
                    ],
                    expression: Some("6 × 4 = 24"),
                },
                StepDef {
                    text: [
                        "Signs: (−) × (+) = (−), different signs give a negative result.",
                        "Signos: (−) × (+) = (−); signos distintos dan un resultado negativo.",
                        "Zeinuak: (−) × (+) = (−); zeinu desberdinek emaitza negatiboa ematen dute.",
                        "Signes: (−) × (+) = (−); signes diferents donen un resultat negatiu.",
                        "Signos: (−) × (+) = (−); signos distintos dan un resultado negativo.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "So −6 × 4 = −24.",
                        "Así que −6 × 4 = −24.",
                        "Beraz, −6 × 4 = −24.",
                        "Per tant, −6 × 4 = −24.",
                        "Polo tanto, −6 × 4 = −24.",
                    ],
                    expression: Some("−6 × 4 = −24"),
                },
            ],
            answer: "-24",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Count the minus signs: an even number of them gives +, an odd number gives −.",
            "Cuenta los signos menos: si hay un número par, da +; si es impar, da −.",
            "Zenbatu ken zeinuak: kopuru bikoitia badago, + ematen du; bakoitia bada, −.",
            "Compta els signes menys: si n’hi ha un nombre parell, dona +; si és senar, dona −.",
            "Conta os signos menos: se hai un número par, dá +; se é impar, dá −.",
        ]],
        mistakes: &[[
            "Using the addition rule: when multiplying, two negatives give a positive: −2 × (−3) = 6, not −6.",
            "Usar la regla de la suma: al multiplicar, dos negativos dan positivo: −2 × (−3) = 6, no −6.",
            "Batuketaren araua erabiltzea: biderkatzean, bi negatibok positiboa ematen dute: −2 × (−3) = 6, ez −6.",
            "Fer servir la regla de la suma: en multiplicar, dos negatius donen positiu: −2 × (−3) = 6, no −6.",
            "Usar a regra da suma: ao multiplicar, dous negativos dan positivo: −2 × (−3) = 6, non −6.",
        ]],
    },
    // ------------------------------------------------------------------ order_of_operations
    LessonDef {
        key: "order_of_operations",
        intro: [
            "When there are several operations, follow a fixed order so that everybody gets the same answer.",
            "Cuando hay varias operaciones, se sigue un orden fijo para que todo el mundo obtenga el mismo resultado.",
            "Hainbat eragiketa daudenean, ordena finko bat jarraitzen da, denok emaitza bera lor dezagun.",
            "Quan hi ha diverses operacions, se segueix un ordre fix perquè tothom obtingui el mateix resultat.",
            "Cando hai varias operacións, séguese unha orde fixa para que todo o mundo obteña o mesmo resultado.",
        ],
        steps: &[
            [
                "1. Brackets first.",
                "1. Primero, los paréntesis.",
                "1. Lehenik, parentesiak.",
                "1. Primer, els parèntesis.",
                "1. Primeiro, as parénteses.",
            ],
            [
                "2. Then powers.",
                "2. Después, las potencias.",
                "2. Gero, berreketak.",
                "2. Després, les potències.",
                "2. Despois, as potencias.",
            ],
            [
                "3. Then × and ÷, from left to right.",
                "3. Luego, × y ÷, de izquierda a derecha.",
                "3. Ondoren, × eta ÷, ezkerretik eskuinera.",
                "3. Llavors, × i ÷, d’esquerra a dreta.",
                "3. Logo, × e ÷, de esquerda a dereita.",
            ],
            [
                "4. Finally + and −, from left to right.",
                "4. Al final, + y −, de izquierda a derecha.",
                "4. Azkenik, + eta −, ezkerretik eskuinera.",
                "4. Al final, + i −, d’esquerra a dreta.",
                "4. Ao final, + e −, de esquerda a dereita.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Calculate (mind the order of operations)",
                "Calcula (respeta la jerarquía de las operaciones)",
                "Kalkulatu (kontuan hartu eragiketen hierarkia)",
                "Calcula (respecta la jerarquia de les operacions)",
                "Calcula (respecta a xerarquía das operacións)",
            ],
            expression: "3 + 4 × (6 − 1) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Brackets first.",
                        "Primero, el paréntesis.",
                        "Lehenik, parentesia.",
                        "Primer, el parèntesi.",
                        "Primeiro, a paréntese.",
                    ],
                    expression: Some("6 − 1 = 5"),
                },
                StepDef {
                    text: [
                        "Now we have 3 + 4 × 5: the multiplication goes before the addition.",
                        "Ahora queda 3 + 4 × 5: la multiplicación va antes que la suma.",
                        "Orain 3 + 4 × 5 geratzen da: biderketa batuketa baino lehen doa.",
                        "Ara queda 3 + 4 × 5: la multiplicació va abans que la suma.",
                        "Agora queda 3 + 4 × 5: a multiplicación vai antes ca a suma.",
                    ],
                    expression: Some("4 × 5 = 20"),
                },
                StepDef {
                    text: [
                        "Finally the addition.",
                        "Por último, la suma.",
                        "Azkenik, batuketa.",
                        "Finalment, la suma.",
                        "Por último, a suma.",
                    ],
                    expression: Some("3 + 20 = 23"),
                },
                StepDef {
                    text: [
                        "So the result is 23.",
                        "Así que el resultado es 23.",
                        "Beraz, emaitza 23 da.",
                        "Per tant, el resultat és 23.",
                        "Polo tanto, o resultado é 23.",
                    ],
                    expression: Some("3 + 4 × (6 − 1) = 3 + 4 × 5 = 3 + 20 = 23"),
                },
            ],
            answer: "23",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Rewrite the whole expression after each step and do only one operation at a time.",
            "Vuelve a escribir la expresión entera después de cada paso y haz una sola operación cada vez.",
            "Idatzi berriro adierazpen osoa urrats bakoitzaren ondoren, eta egin eragiketa bakarra aldi bakoitzean.",
            "Torna a escriure l’expressió sencera després de cada pas i fes una sola operació cada vegada.",
            "Volve escribir a expresión enteira despois de cada paso e fai unha soa operación cada vez.",
        ]],
        mistakes: &[[
            "Working from left to right: doing 3 + 4 = 7 first gives 35, which is wrong.",
            "Calcular de izquierda a derecha: hacer primero 3 + 4 = 7 da 35, y está mal.",
            "Ezkerretik eskuinera kalkulatzea: lehenik 3 + 4 = 7 eginez, 35 lortzen da, eta gaizki dago.",
            "Calcular d’esquerra a dreta: fer primer 3 + 4 = 7 dona 35, i està malament.",
            "Calcular de esquerda a dereita: facer primeiro 3 + 4 = 7 dá 35, e está mal.",
        ]],
    },
    // ------------------------------------------------------------------ powers
    LessonDef {
        key: "powers",
        intro: [
            "A power is a short way of writing a repeated multiplication: 2^5 means 2 multiplied by itself 5 times.",
            "Una potencia es una forma corta de escribir una multiplicación repetida: 2^5 es el 2 multiplicado por sí mismo 5 veces.",
            "Berreketa bat biderketa errepikatu bat idazteko modu laburra da: 2^5 2 bere buruarekin 5 aldiz biderkatuta da.",
            "Una potència és una manera curta d’escriure una multiplicació repetida: 2^5 és el 2 multiplicat per ell mateix 5 vegades.",
            "Unha potencia é unha forma curta de escribir unha multiplicación repetida: 2^5 é o 2 multiplicado por si mesmo 5 veces.",
        ],
        steps: &[
            [
                "The base (the big number) is the number that is multiplied.",
                "La base (el número grande) es el número que se multiplica.",
                "Oinarria (zenbaki handia) biderkatzen den zenbakia da.",
                "La base (el nombre gran) és el nombre que es multiplica.",
                "A base (o número grande) é o número que se multiplica.",
            ],
            [
                "The exponent (the small number) says how many times it appears in the multiplication.",
                "El exponente (el número pequeño) indica cuántas veces aparece en la multiplicación.",
                "Berretzaileak (zenbaki txikia) adierazten du biderketan zenbat aldiz agertzen den.",
                "L’exponent (el nombre petit) indica quantes vegades apareix a la multiplicació.",
                "O expoñente (o número pequeno) indica cantas veces aparece na multiplicación.",
            ],
            [
                "Special cases: n^1 = n, and n^0 = 1 (if n is not 0). Powers of 10 are a 1 followed by as many zeros as the exponent: 10^3 = 1000.",
                "Casos especiales: n^1 = n, y n^0 = 1 (si n no es 0). Las potencias de 10 son un 1 seguido de tantos ceros como indica el exponente: 10^3 = 1000.",
                "Kasu bereziak: n^1 = n, eta n^0 = 1 (n 0 ez bada). 10en berreketak 1 bat dira, eta atzetik berretzaileak adina zero: 10^3 = 1000.",
                "Casos especials: n^1 = n, i n^0 = 1 (si n no és 0). Les potències de 10 són un 1 seguit de tants zeros com indica l’exponent: 10^3 = 1000.",
                "Casos especiais: n^1 = n, e n^0 = 1 (se n non é 0). As potencias de 10 son un 1 seguido de tantos ceros como indica o expoñente: 10^3 = 1000.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Calculate the power",
                "Calcula la potencia",
                "Kalkulatu berreketa",
                "Calcula la potència",
                "Calcula a potencia",
            ],
            expression: "2^5 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Write it as a multiplication: five 2s.",
                        "Escríbela como multiplicación: cinco veces el 2.",
                        "Idatzi biderketa gisa: 2 bost aldiz.",
                        "Escriu-la com a multiplicació: cinc vegades el 2.",
                        "Escríbea como multiplicación: cinco veces o 2.",
                    ],
                    expression: Some("2^5 = 2 × 2 × 2 × 2 × 2"),
                },
                StepDef {
                    text: [
                        "Multiply step by step: 2, 4, 8, 16, 32.",
                        "Multiplica paso a paso: 2, 4, 8, 16, 32.",
                        "Biderkatu urratsez urrats: 2, 4, 8, 16, 32.",
                        "Multiplica pas a pas: 2, 4, 8, 16, 32.",
                        "Multiplica paso a paso: 2, 4, 8, 16, 32.",
                    ],
                    expression: Some("2 × 2 = 4; 4 × 2 = 8; 8 × 2 = 16; 16 × 2 = 32"),
                },
                StepDef {
                    text: [
                        "So 2^5 = 32.",
                        "Así que 2^5 = 32.",
                        "Beraz, 2^5 = 32.",
                        "Per tant, 2^5 = 32.",
                        "Polo tanto, 2^5 = 32.",
                    ],
                    expression: Some("2^5 = 32"),
                },
            ],
            answer: "32",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Squares (exponent 2) and cubes (exponent 3) are the most common: 5^2 = 25 and 2^3 = 8.",
            "Los cuadrados (exponente 2) y los cubos (exponente 3) son los más comunes: 5^2 = 25 y 2^3 = 8.",
            "Karratuak (2 berretzailea) eta kuboak (3 berretzailea) dira ohikoenak: 5^2 = 25 eta 2^3 = 8.",
            "Els quadrats (exponent 2) i els cubs (exponent 3) són els més habituals: 5^2 = 25 i 2^3 = 8.",
            "Os cadrados (expoñente 2) e os cubos (expoñente 3) son os máis habituais: 5^2 = 25 e 2^3 = 8.",
        ]],
        mistakes: &[
            [
                "Multiplying the base by the exponent: 2^5 is not 2 × 5 = 10.",
                "Multiplicar la base por el exponente: 2^5 no es 2 × 5 = 10.",
                "Oinarria berretzaileaz biderkatzea: 2^5 ez da 2 × 5 = 10.",
                "Multiplicar la base per l’exponent: 2^5 no és 2 × 5 = 10.",
                "Multiplicar a base polo expoñente: 2^5 non é 2 × 5 = 10.",
            ],
            [
                "Thinking that 7^0 = 0: any number (except 0) to the power of 0 is 1.",
                "Pensar que 7^0 = 0: todo número (excepto el 0) elevado a 0 es 1.",
                "7^0 = 0 dela pentsatzea: edozein zenbaki (0 izan ezik) 0ra berretuta, 1 da.",
                "Pensar que 7^0 = 0: qualsevol nombre (excepte el 0) elevat a 0 és 1.",
                "Pensar que 7^0 = 0: calquera número (agás o 0) elevado a 0 é 1.",
            ],
        ],
    },
    // ------------------------------------------------------------------ square_roots
    LessonDef {
        key: "square_roots",
        intro: [
            "The square root of a number is the number that, multiplied by itself, gives it: √64 = 8 because 8 × 8 = 64.",
            "La raíz cuadrada de un número es el número que, multiplicado por sí mismo, lo da: √64 = 8 porque 8 × 8 = 64.",
            "Zenbaki baten erro karratua, bere buruarekin biderkatuta, zenbaki hori ematen duen zenbakia da: √64 = 8, 8 × 8 = 64 delako.",
            "L’arrel quadrada d’un nombre és el nombre que, multiplicat per ell mateix, el dona: √64 = 8 perquè 8 × 8 = 64.",
            "A raíz cadrada dun número é o número que, multiplicado por si mesmo, o dá: √64 = 8 porque 8 × 8 = 64.",
        ],
        steps: &[
            [
                "Ask yourself: which number times itself gives this one?",
                "Pregúntate: ¿qué número multiplicado por sí mismo da este?",
                "Galdetu zeure buruari: zein zenbakik, bere buruarekin biderkatuta, ematen du hau?",
                "Pregunta’t: quin nombre multiplicat per ell mateix dona aquest?",
                "Pregúntate: que número multiplicado por si mesmo dá este?",
            ],
            [
                "Use the squares you know: 1, 4, 9, 16, 25, 36, 49, 64, 81, 100…",
                "Usa los cuadrados que conoces: 1, 4, 9, 16, 25, 36, 49, 64, 81, 100…",
                "Erabili ezagutzen dituzun karratuak: 1, 4, 9, 16, 25, 36, 49, 64, 81, 100…",
                "Fes servir els quadrats que coneixes: 1, 4, 9, 16, 25, 36, 49, 64, 81, 100…",
                "Usa os cadrados que coñeces: 1, 4, 9, 16, 25, 36, 49, 64, 81, 100…",
            ],
            [
                "If the number is not a perfect square, its root lies between two whole numbers: 16 < 20 < 25, so 4 < √20 < 5.",
                "Si el número no es un cuadrado perfecto, su raíz está entre dos números enteros: 16 < 20 < 25, así que 4 < √20 < 5.",
                "Zenbakia karratu perfektua ez bada, haren erroa bi zenbaki osoren artean dago: 16 < 20 < 25; beraz, 4 < √20 < 5.",
                "Si el nombre no és un quadrat perfecte, la seva arrel és entre dos nombres enters: 16 < 20 < 25; per tant, 4 < √20 < 5.",
                "Se o número non é un cadrado perfecto, a súa raíz está entre dous números enteiros: 16 < 20 < 25; polo tanto, 4 < √20 < 5.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Calculate the square root",
                "Calcula la raíz cuadrada",
                "Kalkulatu erro karratua",
                "Calcula l’arrel quadrada",
                "Calcula a raíz cadrada",
            ],
            expression: "√64 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Look for a number that multiplied by itself gives 64. Try 7.",
                        "Busca un número que multiplicado por sí mismo dé 64. Prueba con 7.",
                        "Bilatu bere buruarekin biderkatuta 64 ematen duen zenbaki bat. Probatu 7rekin.",
                        "Busca un nombre que multiplicat per ell mateix doni 64. Prova amb el 7.",
                        "Busca un número que multiplicado por si mesmo dea 64. Proba co 7.",
                    ],
                    expression: Some("7 × 7 = 49"),
                },
                StepDef {
                    text: [
                        "49 is too small. Try 8.",
                        "49 se queda corto. Prueba con 8.",
                        "49 txikiegia da. Probatu 8rekin.",
                        "49 es queda curt. Prova amb el 8.",
                        "49 queda curto. Proba co 8.",
                    ],
                    expression: Some("8 × 8 = 64"),
                },
                StepDef {
                    text: [
                        "That's it! So √64 = 8.",
                        "¡Eso es! Así que √64 = 8.",
                        "Hori da! Beraz, √64 = 8.",
                        "Això mateix! Per tant, √64 = 8.",
                        "Iso é! Polo tanto, √64 = 8.",
                    ],
                    expression: Some("√64 = 8"),
                },
            ],
            answer: "8",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Squaring and taking the square root undo each other: 8^2 = 64 and √64 = 8.",
            "Elevar al cuadrado y hacer la raíz cuadrada se deshacen la una a la otra: 8^2 = 64 y √64 = 8.",
            "Karratura berretzea eta erro karratua ateratzea elkarren aurkakoak dira: 8^2 = 64 eta √64 = 8.",
            "Elevar al quadrat i fer l’arrel quadrada es desfan l’una a l’altra: 8^2 = 64 i √64 = 8.",
            "Elevar ao cadrado e facer a raíz cadrada desfanse a unha á outra: 8^2 = 64 e √64 = 8.",
        ]],
        mistakes: &[[
            "Halving instead of finding the root: √64 is not 32, because 32 × 32 = 1024.",
            "Hacer la mitad en lugar de la raíz: √64 no es 32, porque 32 × 32 = 1024.",
            "Erdia kalkulatzea erroa atera beharrean: √64 ez da 32, 32 × 32 = 1024 delako.",
            "Fer la meitat en lloc de l’arrel: √64 no és 32, perquè 32 × 32 = 1024.",
            "Facer a metade en vez da raíz: √64 non é 32, porque 32 × 32 = 1024.",
        ]],
    },
];
