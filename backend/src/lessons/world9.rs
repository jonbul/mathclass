//! World 9 — algebra II & functions.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{Figure, GraphPoint};

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ expand_factorise
    LessonDef {
        key: "expand_factorise",
        intro: [
            "Expanding removes brackets by multiplying; factorising does the opposite and writes an expression as a product.",
            "Desarrollar quita los paréntesis multiplicando; factorizar hace lo contrario y escribe la expresión como un producto.",
            "Garatzeak parentesiak kentzen ditu biderkatuz; faktorizatzeak alderantzizkoa egiten du eta adierazpena biderkadura gisa idazten du.",
            "Desenvolupar treu els parèntesis multiplicant; factoritzar fa el contrari i escriu l’expressió com un producte.",
            "Desenvolver quita as parénteses multiplicando; factorizar fai o contrario e escribe a expresión como un produto.",
        ],
        steps: &[
            [
                "Expand two brackets: multiply every term of the first by every term of the second, then collect like terms.",
                "Para desarrollar dos paréntesis, multiplica cada término del primero por cada término del segundo y agrupa los términos semejantes.",
                "Bi parentesi garatzeko, biderkatu lehenengoaren gai bakoitza bigarrenaren gai bakoitzaz, eta bildu antzeko gaiak.",
                "Per desenvolupar dos parèntesis, multiplica cada terme del primer per cada terme del segon i agrupa els termes semblants.",
                "Para desenvolver dúas parénteses, multiplica cada termo da primeira por cada termo da segunda e agrupa os termos semellantes.",
            ],
            [
                "In (x + a)(x + b) the x-term is (a + b)x and the number term is a × b.",
                "En (x + a)(x + b) el término en x es (a + b)x y el término independiente es a × b.",
                "(x + a)(x + b) adierazpenean x-ren gaia (a + b)x da, eta gai askea a × b.",
                "A (x + a)(x + b) el terme en x és (a + b)x i el terme independent és a × b.",
                "En (x + a)(x + b) o termo en x é (a + b)x e o termo independente é a × b.",
            ],
            [
                "To factorise x^2 + px + q, look for two numbers whose product is q and whose sum is p. A common factor comes out first: 6x + 15 = 3(2x + 5).",
                "Para factorizar x^2 + px + q, busca dos números cuyo producto sea q y cuya suma sea p. El factor común sale primero: 6x + 15 = 3(2x + 5).",
                "x^2 + px + q faktorizatzeko, bilatu biderkadura q eta batura p duten bi zenbaki. Faktore komuna lehenik ateratzen da: 6x + 15 = 3(2x + 5).",
                "Per factoritzar x^2 + px + q, busca dos nombres el producte dels quals sigui q i la suma p. El factor comú surt primer: 6x + 15 = 3(2x + 5).",
                "Para factorizar x^2 + px + q, busca dous números cuxo produto sexa q e cuxa suma sexa p. O factor común sae primeiro: 6x + 15 = 3(2x + 5).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the missing number so that both sides are equal",
                "Halla el número que falta para que los dos lados sean iguales",
                "Aurkitu falta den zenbakia, bi aldeak berdinak izan daitezen",
                "Troba el nombre que falta perquè els dos costats siguin iguals",
                "Acha o número que falta para que os dous lados sexan iguais",
            ],
            expression: "(x + 3)(x − 5) = x^2 + ?x − 15",
            steps: &[
                StepDef {
                    text: [
                        "Multiply every term by every term: x × x, x × (−5), 3 × x and 3 × (−5).",
                        "Multiplica cada término por cada término: x × x, x × (−5), 3 × x y 3 × (−5).",
                        "Biderkatu gai bakoitza gai bakoitzaz: x × x, x × (−5), 3 × x eta 3 × (−5).",
                        "Multiplica cada terme per cada terme: x × x, x × (−5), 3 × x i 3 × (−5).",
                        "Multiplica cada termo por cada termo: x × x, x × (−5), 3 × x e 3 × (−5).",
                    ],
                    expression: Some("(x + 3)(x − 5) = x^2 − 5x + 3x − 15"),
                },
                StepDef {
                    text: [
                        "Collect the x-terms: −5x + 3x = −2x.",
                        "Agrupa los términos en x: −5x + 3x = −2x.",
                        "Bildu x-ren gaiak: −5x + 3x = −2x.",
                        "Agrupa els termes en x: −5x + 3x = −2x.",
                        "Agrupa os termos en x: −5x + 3x = −2x.",
                    ],
                    expression: Some("x^2 − 5x + 3x − 15 = x^2 − 2x − 15"),
                },
                StepDef {
                    text: [
                        "The missing number is −2 (with its minus sign).",
                        "El número que falta es −2 (con su signo menos).",
                        "Falta den zenbakia −2 da (minus zeinuarekin).",
                        "El nombre que falta és −2 (amb el signe menys).",
                        "O número que falta é −2 (co seu signo menos).",
                    ],
                    expression: None,
                },
            ],
            answer: "-2",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check by putting a number in for x, e.g. x = 1: (1 + 3)(1 − 5) = −16 and 1 − 2 − 15 = −16.",
            "Comprueba con un número en lugar de x, por ejemplo x = 1: (1 + 3)(1 − 5) = −16 y 1 − 2 − 15 = −16.",
            "Egiaztatu x-ren ordez zenbaki bat jarrita, adibidez x = 1: (1 + 3)(1 − 5) = −16 eta 1 − 2 − 15 = −16.",
            "Comprova-ho amb un nombre en lloc de x, per exemple x = 1: (1 + 3)(1 − 5) = −16 i 1 − 2 − 15 = −16.",
            "Compróbao cun número no lugar de x, por exemplo x = 1: (1 + 3)(1 − 5) = −16 e 1 − 2 − 15 = −16.",
        ]],
        mistakes: &[
            [
                "Mixing up sum and product: the x-term uses a + b, the number term a × b.",
                "Confundir suma y producto: el término en x usa a + b, y el independiente a × b.",
                "Batura eta biderkadura nahastea: x-ren gaiak a + b erabiltzen du, eta gai askeak a × b.",
                "Confondre suma i producte: el terme en x fa servir a + b, i l’independent a × b.",
                "Confundir suma e produto: o termo en x usa a + b, e o independente a × b.",
            ],
            [
                "Writing (x + 4)^2 as x^2 + 16: the middle term 8x is missing.",
                "Escribir (x + 4)^2 como x^2 + 16: falta el término central 8x.",
                "(x + 4)^2 x^2 + 16 bezala idaztea: erdiko gaia, 8x, falta da.",
                "Escriure (x + 4)^2 com x^2 + 16: hi falta el terme central 8x.",
                "Escribir (x + 4)^2 como x^2 + 16: falta o termo central 8x.",
            ],
        ],
    },
    // ------------------------------------------------------------------ quadratic_equations
    LessonDef {
        key: "quadratic_equations",
        intro: [
            "An equation with x^2 usually has two solutions. Make one side 0, factorise, and use the rule: a product is 0 only when one of its factors is 0.",
            "Una ecuación con x^2 suele tener dos soluciones. Deja un lado en 0, factoriza y usa la regla: un producto es 0 solo si uno de sus factores es 0.",
            "x^2 duen ekuazio batek bi soluzio izan ohi ditu. Utzi alde bat 0an, faktorizatu eta erabili araua: biderkadura bat 0 da bere faktoreetako bat 0 denean bakarrik.",
            "Una equació amb x^2 sol tenir dues solucions. Deixa un costat a 0, factoritza i fes servir la regla: un producte és 0 només si un dels factors és 0.",
            "Unha ecuación con x^2 adoita ter dúas solucións. Deixa un lado en 0, factoriza e usa a regra: un produto é 0 só se un dos seus factores é 0.",
        ],
        steps: &[
            [
                "Move everything to one side so the other side is 0.",
                "Pasa todo a un lado para que el otro quede en 0.",
                "Eraman dena alde batera, bestea 0an gera dadin.",
                "Passa-ho tot a un costat perquè l’altre quedi a 0.",
                "Pasa todo a un lado para que o outro quede en 0.",
            ],
            [
                "Factorise, then set each bracket equal to 0: (x − 2)(x − 3) = 0 gives x = 2 or x = 3.",
                "Factoriza y luego iguala cada paréntesis a 0: (x − 2)(x − 3) = 0 da x = 2 o x = 3.",
                "Faktorizatu, eta gero berdindu parentesi bakoitza 0ra: (x − 2)(x − 3) = 0 eginda, x = 2 edo x = 3.",
                "Factoritza i després iguala cada parèntesi a 0: (x − 2)(x − 3) = 0 dona x = 2 o x = 3.",
                "Factoriza e despois iguala cada paréntese a 0: (x − 2)(x − 3) = 0 dá x = 2 ou x = 3.",
            ],
            [
                "x^2 = 49 has two solutions: 7 and −7.",
                "x^2 = 49 tiene dos soluciones: 7 y −7.",
                "x^2 = 49 ekuazioak bi soluzio ditu: 7 eta −7.",
                "x^2 = 49 té dues solucions: 7 i −7.",
                "x^2 = 49 ten dúas solucións: 7 e −7.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the equation. Give the larger solution",
                "Resuelve la ecuación. Escribe la solución mayor",
                "Ebatzi ekuazioa. Idatzi soluzio handiena",
                "Resol l’equació. Escriu la solució més gran",
                "Resolve a ecuación. Escribe a solución maior",
            ],
            expression: "x^2 − 5x + 6 = 0",
            steps: &[
                StepDef {
                    text: [
                        "Two numbers with product 6 and sum −5: −2 and −3.",
                        "Dos números con producto 6 y suma −5: −2 y −3.",
                        "Biderkadura 6 eta batura −5 duten bi zenbaki: −2 eta −3.",
                        "Dos nombres amb producte 6 i suma −5: −2 i −3.",
                        "Dous números con produto 6 e suma −5: −2 e −3.",
                    ],
                    expression: Some("x^2 − 5x + 6 = (x − 2)(x − 3)"),
                },
                StepDef {
                    text: [
                        "Each bracket can be 0: x = 2 or x = 3. Check both.",
                        "Cada paréntesis puede ser 0: x = 2 o x = 3. Comprueba las dos.",
                        "Parentesi bakoitza 0 izan daiteke: x = 2 edo x = 3. Egiaztatu biak.",
                        "Cada parèntesi pot ser 0: x = 2 o x = 3. Comprova-les totes dues.",
                        "Cada paréntese pode ser 0: x = 2 ou x = 3. Comproba as dúas.",
                    ],
                    expression: Some("(2 − 2)(2 − 3) = 0; (3 − 2)(3 − 3) = 0"),
                },
                StepDef {
                    text: [
                        "The larger solution is 3.",
                        "La solución mayor es 3.",
                        "Soluzio handiena 3 da.",
                        "La solució més gran és 3.",
                        "A solución maior é 3.",
                    ],
                    expression: Some("x = 3"),
                },
            ],
            answer: "3",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Put each solution back into the equation: both must give 0.",
            "Sustituye cada solución en la ecuación: las dos deben dar 0.",
            "Ordeztu soluzio bakoitza ekuazioan: biek 0 eman behar dute.",
            "Substitueix cada solució a l’equació: totes dues han de donar 0.",
            "Substitúe cada solución na ecuación: as dúas deben dar 0.",
        ]],
        mistakes: &[
            [
                "Forgetting the negative root: x^2 = 49 also has x = −7.",
                "Olvidar la raíz negativa: x^2 = 49 también tiene x = −7.",
                "Erro negatiboa ahaztea: x^2 = 49 ekuazioak x = −7 ere badu.",
                "Oblidar l’arrel negativa: x^2 = 49 també té x = −7.",
                "Esquecer a raíz negativa: x^2 = 49 tamén ten x = −7.",
            ],
            [
                "Reading the sign wrongly: (x + 5) = 0 gives x = −5, not 5.",
                "Leer mal el signo: (x + 5) = 0 da x = −5, no 5.",
                "Zeinua gaizki irakurtzea: (x + 5) = 0 eginda x = −5 da, ez 5.",
                "Llegir malament el signe: (x + 5) = 0 dona x = −5, no 5.",
                "Ler mal o signo: (x + 5) = 0 dá x = −5, non 5.",
            ],
        ],
    },
    // ------------------------------------------------------------------ linear_functions
    LessonDef {
        key: "linear_functions",
        intro: [
            "A line is y = mx + b: m is the slope (how much y changes when x goes up by 1) and b is where the line crosses the y axis.",
            "Una recta es y = mx + b: m es la pendiente (cuánto cambia y cuando x aumenta 1) y b es donde la recta corta el eje y.",
            "Zuzen bat y = mx + b da: m malda da (x 1 handitzean y zenbat aldatzen den) eta b zuzenak y ardatza ebakitzen duen tokia.",
            "Una recta és y = mx + b: m és el pendent (quant canvia y quan x augmenta 1) i b és on la recta talla l’eix y.",
            "Unha recta é y = mx + b: m é a pendente (canto cambia y cando x aumenta 1) e b é onde a recta corta o eixe y.",
        ],
        steps: &[
            [
                "Slope from two points: m = (y₂ − y₁) ÷ (x₂ − x₁), change in y over change in x.",
                "Pendiente a partir de dos puntos: m = (y₂ − y₁) ÷ (x₂ − x₁), cambio en y entre cambio en x.",
                "Malda bi puntutatik: m = (y₂ − y₁) ÷ (x₂ − x₁), y-ren aldaketa zati x-ren aldaketa.",
                "Pendent a partir de dos punts: m = (y₂ − y₁) ÷ (x₂ − x₁), canvi en y entre canvi en x.",
                "Pendente a partir de dous puntos: m = (y₂ − y₁) ÷ (x₂ − x₁), cambio en y entre cambio en x.",
            ],
            [
                "Intercept: put one point into y = mx + b and solve, b = y − mx.",
                "Ordenada en el origen: sustituye un punto en y = mx + b y despeja, b = y − mx.",
                "Jatorriko ordenatua: ordeztu puntu bat y = mx + b ekuazioan eta askatu, b = y − mx.",
                "Ordenada a l’origen: substitueix un punt a y = mx + b i aïlla, b = y − mx.",
                "Ordenada na orixe: substitúe un punto en y = mx + b e despexa, b = y − mx.",
            ],
            [
                "A line going down from left to right has a negative slope.",
                "Una recta que baja de izquierda a derecha tiene pendiente negativa.",
                "Ezkerretik eskuinera jaisten den zuzen batek malda negatiboa du.",
                "Una recta que baixa d’esquerra a dreta té pendent negatiu.",
                "Unha recta que baixa de esquerda a dereita ten pendente negativa.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Look at the graph of the line y = mx + b. What is its slope m?",
                "Mira la gráfica de la recta y = mx + b. ¿Cuál es su pendiente m?",
                "Begiratu y = mx + b zuzenaren grafikoari. Zein da bere malda, m?",
                "Mira la gràfica de la recta y = mx + b. Quin és el seu pendent m?",
                "Mira a gráfica da recta y = mx + b. Cal é a súa pendente m?",
            ],
            expression: "m = ?",
            steps: &[
                StepDef {
                    text: [
                        "The line goes through (1, 3) and (3, 7). From one point to the other y goes up by 4 and x by 2.",
                        "La recta pasa por (1, 3) y (3, 7). De un punto al otro, y sube 4 y x avanza 2.",
                        "Zuzena (1, 3) eta (3, 7) puntuetatik igarotzen da. Puntu batetik bestera y 4 igotzen da eta x 2.",
                        "La recta passa per (1, 3) i (3, 7). D’un punt a l’altre, y puja 4 i x avança 2.",
                        "A recta pasa por (1, 3) e (3, 7). Dun punto ao outro, y sobe 4 e x avanza 2.",
                    ],
                    expression: Some("m = (7 − 3) ÷ (3 − 1) = 4 ÷ 2 = 2"),
                },
                StepDef {
                    text: [
                        "Check with b: the line crosses the y axis at 1, so y = 2x + 1 and the point (3, 7) fits.",
                        "Comprueba con b: la recta corta el eje y en 1, así que y = 2x + 1 y el punto (3, 7) cumple.",
                        "Egiaztatu b-rekin: zuzenak y ardatza 1ean ebakitzen du; beraz, y = 2x + 1 da, eta (3, 7) puntuak betetzen du.",
                        "Comprova-ho amb b: la recta talla l’eix y a 1, així que y = 2x + 1 i el punt (3, 7) hi encaixa.",
                        "Compróbao con b: a recta corta o eixe y en 1, así que y = 2x + 1 e o punto (3, 7) cumpre.",
                    ],
                    expression: Some("b = 3 − 2 × 1 = 1; 2 × 3 + 1 = 7"),
                },
                StepDef {
                    text: [
                        "The slope is m = 2.",
                        "La pendiente es m = 2.",
                        "Malda m = 2 da.",
                        "El pendent és m = 2.",
                        "A pendente é m = 2.",
                    ],
                    expression: None,
                },
            ],
            answer: "2",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: Some(line_figure),
        },
        tips: &[[
            "Subtract in the same order on top and below: the second point minus the first, both times.",
            "Resta en el mismo orden arriba y abajo: el segundo punto menos el primero, las dos veces.",
            "Kendu ordena berean goian eta behean: bigarren puntua ken lehena, bi aldiz.",
            "Resta en el mateix ordre a dalt i a baix: el segon punt menys el primer, les dues vegades.",
            "Resta na mesma orde arriba e abaixo: o segundo punto menos o primeiro, as dúas veces.",
        ]],
        mistakes: &[
            [
                "Dividing the change in x by the change in y: the slope is rise over run.",
                "Dividir el cambio en x entre el cambio en y: la pendiente es el cambio en y entre el cambio en x.",
                "x-ren aldaketa y-ren aldaketaz zatitzea: malda y-ren aldaketa zati x-ren aldaketa da.",
                "Dividir el canvi en x entre el canvi en y: el pendent és el canvi en y entre el canvi en x.",
                "Dividir o cambio en x entre o cambio en y: a pendente é o cambio en y entre o cambio en x.",
            ],
            [
                "Adding instead of subtracting when finding b: b = y − mx.",
                "Sumar en lugar de restar al hallar b: b = y − mx.",
                "b aurkitzean kendu ordez batzea: b = y − mx.",
                "Sumar en lloc de restar en trobar b: b = y − mx.",
                "Sumar en lugar de restar ao achar b: b = y − mx.",
            ],
        ],
    },
    // ------------------------------------------------------------------ function_values
    LessonDef {
        key: "function_values",
        intro: [
            "A function is a rule: f(x) = 2x + 1 says “double the number and add 1”. f(3) means: use the rule with x = 3.",
            "Una función es una regla: f(x) = 2x + 1 dice «duplica el número y suma 1». f(3) significa: aplica la regla con x = 3.",
            "Funtzio bat arau bat da: f(x) = 2x + 1 arauak «bikoiztu zenbakia eta gehitu 1» esaten du. f(3): aplikatu araua x = 3 denean.",
            "Una funció és una regla: f(x) = 2x + 1 diu «duplica el nombre i suma-hi 1». f(3) vol dir: aplica la regla amb x = 3.",
            "Unha función é unha regra: f(x) = 2x + 1 di «duplica o número e suma 1». f(3) significa: aplica a regra con x = 3.",
        ],
        steps: &[
            [
                "Replace every x in the rule with the number (negative numbers in brackets) and calculate.",
                "Sustituye cada x de la regla por el número (los negativos entre paréntesis) y calcula.",
                "Ordeztu arauko x bakoitza zenbakiaz (negatiboak parentesi artean) eta kalkulatu.",
                "Substitueix cada x de la regla pel nombre (els negatius entre parèntesis) i calcula.",
                "Substitúe cada x da regra polo número (os negativos entre parénteses) e calcula.",
            ],
            [
                "f(g(2)) works from the inside out: first g(2), then f of that result.",
                "f(g(2)) se calcula de dentro hacia fuera: primero g(2) y después f de ese resultado.",
                "f(g(2)) barrutik kanpora kalkulatzen da: lehenik g(2), eta gero emaitza horren f.",
                "f(g(2)) es calcula de dins cap a fora: primer g(2) i després f d’aquest resultat.",
                "f(g(2)) calcúlase de dentro cara a fóra: primeiro g(2) e despois f dese resultado.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the value of the function",
                "Calcula el valor de la función",
                "Kalkulatu funtzioaren balioa",
                "Calcula el valor de la funció",
                "Calcula o valor da función",
            ],
            expression: "f(x) = 2x + 1, g(x) = x^2 − 3 → f(g(2)) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Inside first: g(2).",
                        "Primero lo de dentro: g(2).",
                        "Lehenik barrukoa: g(2).",
                        "Primer el de dins: g(2).",
                        "Primeiro o de dentro: g(2).",
                    ],
                    expression: Some("g(2) = 2^2 − 3 = 1"),
                },
                StepDef {
                    text: [
                        "Now f of that result: f(1) = 3.",
                        "Ahora f de ese resultado: f(1) = 3.",
                        "Orain emaitza horren f: f(1) = 3.",
                        "Ara f d’aquest resultat: f(1) = 3.",
                        "Agora f dese resultado: f(1) = 3.",
                    ],
                    expression: Some("f(1) = 2 × 1 + 1 = 3"),
                },
            ],
            answer: "3",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Write the brackets when you substitute: f(−2) with x^2 is (−2)^2 = 4.",
            "Escribe los paréntesis al sustituir: f(−2) con x^2 es (−2)^2 = 4.",
            "Idatzi parentesiak ordeztean: f(−2) eta x^2 badago, (−2)^2 = 4.",
            "Escriu els parèntesis en substituir: f(−2) amb x^2 és (−2)^2 = 4.",
            "Escribe as parénteses ao substituír: f(−2) con x^2 é (−2)^2 = 4.",
        ]],
        mistakes: &[
            [
                "Doing f(g(2)) in the wrong order: g(f(2)) is usually a different number.",
                "Hacer f(g(2)) en el orden equivocado: g(f(2)) suele ser otro número.",
                "f(g(2)) ordena okerrean egitea: g(f(2)) beste zenbaki bat izan ohi da.",
                "Fer f(g(2)) en l’ordre equivocat: g(f(2)) sol ser un altre nombre.",
                "Facer f(g(2)) na orde equivocada: g(f(2)) adoita ser outro número.",
            ],
            [
                "Squaring a negative number and keeping the minus: (−3)^2 = 9, not −9.",
                "Elevar al cuadrado un número negativo y dejar el menos: (−3)^2 = 9, no −9.",
                "Zenbaki negatibo bat karratura jasotzean minusa uztea: (−3)^2 = 9 da, ez −9.",
                "Elevar al quadrat un nombre negatiu i deixar-hi el menys: (−3)^2 = 9, no −9.",
                "Elevar ao cadrado un número negativo e deixar o menos: (−3)^2 = 9, non −9.",
            ],
        ],
    },
    // ------------------------------------------------------------------ simultaneous_equations
    LessonDef {
        key: "simultaneous_equations",
        intro: [
            "Two equations with two unknowns: find the pair x, y that makes both true at the same time.",
            "Dos ecuaciones con dos incógnitas: busca el par x, y que cumple las dos a la vez.",
            "Bi ekuazio bi ezezagunekin: aurkitu biak aldi berean betetzen dituen x, y bikotea.",
            "Dues equacions amb dues incògnites: busca el parell x, y que compleix totes dues alhora.",
            "Dúas ecuacións con dúas incógnitas: busca o par x, y que cumpre as dúas á vez.",
        ],
        steps: &[
            [
                "Elimination: add or subtract the equations so that one unknown disappears (multiply an equation first if the numbers do not match).",
                "Reducción: suma o resta las ecuaciones para que desaparezca una incógnita (multiplica antes una ecuación si los números no coinciden).",
                "Laburketa: batu edo kendu ekuazioak ezezagun bat desager dadin (lehenik biderkatu ekuazio bat zenbakiak bat ez badatoz).",
                "Reducció: suma o resta les equacions perquè desaparegui una incògnita (multiplica abans una equació si els nombres no coincideixen).",
                "Redución: suma ou resta as ecuacións para que desapareza unha incógnita (multiplica antes unha ecuación se os números non coinciden).",
            ],
            [
                "Solve for the unknown that is left, then put it back into one equation to find the other.",
                "Resuelve la incógnita que queda y sustitúyela en una ecuación para hallar la otra.",
                "Ebatzi geratzen den ezezaguna, eta ordeztu ekuazio batean bestea aurkitzeko.",
                "Resol la incògnita que queda i substitueix-la en una equació per trobar l’altra.",
                "Resolve a incógnita que queda e substitúea nunha ecuación para achar a outra.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the simultaneous equations",
                "Resuelve el sistema de ecuaciones",
                "Ebatzi ekuazio-sistema",
                "Resol el sistema d’equacions",
                "Resolve o sistema de ecuacións",
            ],
            expression: "x + y = 10, x − y = 4 → x = ?",
            steps: &[
                StepDef {
                    text: [
                        "Add the two equations: +y and −y cancel out.",
                        "Suma las dos ecuaciones: +y y −y se anulan.",
                        "Batu bi ekuazioak: +y eta −y deuseztatu egiten dira.",
                        "Suma les dues equacions: +y i −y s’anul·len.",
                        "Suma as dúas ecuacións: +y e −y anúlanse.",
                    ],
                    expression: Some("2x = 10 + 4 = 14"),
                },
                StepDef {
                    text: [
                        "Divide by 2.",
                        "Divide entre 2.",
                        "Zatitu 2z.",
                        "Divideix entre 2.",
                        "Divide entre 2.",
                    ],
                    expression: Some("x = 14 ÷ 2 = 7"),
                },
                StepDef {
                    text: [
                        "Check: y = 10 − 7 = 3, and 7 − 3 = 4. So x = 7.",
                        "Comprueba: y = 10 − 7 = 3, y 7 − 3 = 4. Así que x = 7.",
                        "Egiaztatu: y = 10 − 7 = 3, eta 7 − 3 = 4. Beraz, x = 7.",
                        "Comprova-ho: y = 10 − 7 = 3, i 7 − 3 = 4. Així que x = 7.",
                        "Compróbao: y = 10 − 7 = 3, e 7 − 3 = 4. Así que x = 7.",
                    ],
                    expression: Some("y = 10 − 7 = 3; 7 − 3 = 4"),
                },
            ],
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Always check the pair in both equations.",
            "Comprueba siempre el par en las dos ecuaciones.",
            "Egiaztatu beti bikotea bi ekuazioetan.",
            "Comprova sempre el parell a les dues equacions.",
            "Comproba sempre o par nas dúas ecuacións.",
        ]],
        mistakes: &[[
            "Giving y when the question asks for x (or the other way round).",
            "Dar y cuando se pide x (o al revés).",
            "x eskatzen denean y ematea (edo alderantziz).",
            "Donar y quan es demana x (o al revés).",
            "Dar y cando se pide x (ou ao revés).",
        ]],
    },
];

/// The line y = 2x + 1 through (1, 3) and (3, 7).
fn line_figure() -> Figure {
    Figure::Graph {
        x_range: [-1, 4],
        y_range: [-1, 8],
        x_step: 1,
        y_step: 1,
        poly: Some(vec![1.0, 2.0]),
        points: vec![
            GraphPoint {
                x: 1.0,
                y: 3.0,
                label: Some("(1, 3)".into()),
            },
            GraphPoint {
                x: 3.0,
                y: 7.0,
                label: Some("(3, 7)".into()),
            },
        ],
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}
