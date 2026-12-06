//! World 7 — algebra I.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ evaluate_expressions
    LessonDef {
        key: "evaluate_expressions",
        intro: [
            "An expression with x is like a recipe: when you know x, replace it with its number and calculate.",
            "Una expresión con x es como una receta: cuando sabes cuánto vale x, la sustituyes por su número y calculas.",
            "x duen adierazpen bat errezeta bat bezalakoa da: x-ren balioa dakizunean, ordeztu zenbaki horrekin eta kalkulatu.",
            "Una expressió amb x és com una recepta: quan saps quant val x, la substitueixes pel seu nombre i calcules.",
            "Unha expresión con x é como unha receita: cando sabes canto vale x, substitúela polo seu número e calcula.",
        ],
        steps: &[
            [
                "Write the expression again with the number in place of x. A number stuck to x means multiply: 2x = 2 × x.",
                "Vuelve a escribir la expresión con el número en lugar de x. Un número pegado a la x significa multiplicar: 2x = 2 × x.",
                "Idatzi berriro adierazpena, x-ren ordez zenbakia jarrita. x-ri itsatsitako zenbaki batek biderketa esan nahi du: 2x = 2 × x.",
                "Torna a escriure l’expressió amb el nombre en lloc de x. Un nombre enganxat a la x vol dir multiplicar: 2x = 2 × x.",
                "Volve escribir a expresión co número no lugar de x. Un número pegado á x significa multiplicar: 2x = 2 × x.",
            ],
            [
                "If x is negative, put it in brackets: x = −3 gives 2 × (−3).",
                "Si x es negativo, ponlo entre paréntesis: x = −3 da 2 × (−3).",
                "x negatiboa bada, jarri parentesi artean: x = −3 bada, 2 × (−3).",
                "Si x és negatiu, posa’l entre parèntesis: x = −3 dona 2 × (−3).",
                "Se x é negativo, ponno entre parénteses: x = −3 dá 2 × (−3).",
            ],
            [
                "Calculate in the usual order: brackets and powers, then × and ÷, then + and −.",
                "Calcula en el orden de siempre: paréntesis y potencias, luego × y ÷, y al final + y −.",
                "Kalkulatu ohiko ordenan: parentesiak eta berreketak, gero × eta ÷, eta azkenik + eta −.",
                "Calcula en l’ordre de sempre: parèntesis i potències, després × i ÷ i, al final, + i −.",
                "Calcula na orde de sempre: parénteses e potencias, logo × e ÷ e, ao final, + e −.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the value of the expression",
                "Calcula el valor de la expresión",
                "Kalkulatu adierazpenaren balioa",
                "Calcula el valor de l’expressió",
                "Calcula o valor da expresión",
            ],
            expression: "x = 3 → 4x − 5 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Replace x with 3: 4x becomes 4 × 3.",
                        "Sustituye x por 3: 4x se convierte en 4 × 3.",
                        "Ordeztu x 3 zenbakiaz: 4x 4 × 3 bihurtzen da.",
                        "Substitueix x per 3: 4x es converteix en 4 × 3.",
                        "Substitúe x por 3: 4x convértese en 4 × 3.",
                    ],
                    expression: Some("4 × 3 − 5"),
                },
                StepDef {
                    text: [
                        "Multiply first.",
                        "Primero, la multiplicación.",
                        "Lehenik, biderketa.",
                        "Primer, la multiplicació.",
                        "Primeiro, a multiplicación.",
                    ],
                    expression: Some("4 × 3 − 5 = 12 − 5"),
                },
                StepDef {
                    text: [
                        "Then subtract: the value is 7.",
                        "Después resta: el valor es 7.",
                        "Gero, kendu: balioa 7 da.",
                        "Després resta: el valor és 7.",
                        "Despois resta: o valor é 7.",
                    ],
                    expression: Some("12 − 5 = 7"),
                },
            ],
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "Check the sign of x before you start: a negative x always goes in brackets.",
                "Mira el signo de x antes de empezar: si es negativa, siempre va entre paréntesis.",
                "Begiratu x-ren zeinua hasi aurretik: negatiboa bada, beti parentesi artean doa.",
                "Mira el signe de x abans de començar: si és negativa, sempre va entre parèntesis.",
                "Mira o signo de x antes de comezar: se é negativa, sempre vai entre parénteses.",
            ],
        ],
        mistakes: &[
            [
                "Reading 4x with x = 3 as 43: it means 4 × 3 = 12.",
                "Leer 4x con x = 3 como 43: significa 4 × 3 = 12.",
                "x = 3 denean, 4x 43 bezala irakurtzea: 4 × 3 = 12 esan nahi du.",
                "Llegir 4x amb x = 3 com a 43: vol dir 4 × 3 = 12.",
                "Ler 4x con x = 3 como 43: significa 4 × 3 = 12.",
            ],
            [
                "x^2 is x × x, not 2 × x: with x = 3, x^2 = 9.",
                "x^2 es x × x, no 2 × x: con x = 3, x^2 = 9.",
                "x^2 x × x da, ez 2 × x: x = 3 bada, x^2 = 9.",
                "x^2 és x × x, no 2 × x: amb x = 3, x^2 = 9.",
                "x^2 é x × x, non 2 × x: con x = 3, x^2 = 9.",
            ],
        ],
    },
    // ------------------------------------------------------------------ simplify_like_terms
    LessonDef {
        key: "simplify_like_terms",
        intro: [
            "Like terms have the same letter part: 3x and 5x are like terms; 3x and 5 are not. Only like terms can be added together.",
            "Los términos semejantes tienen la misma parte con letra: 3x y 5x son semejantes; 3x y 5 no lo son. Solo se pueden sumar los términos semejantes.",
            "Antzeko gaiek letra-zati bera dute: 3x eta 5x antzekoak dira; 3x eta 5, ez. Antzeko gaiak bakarrik batu daitezke.",
            "Els termes semblants tenen la mateixa part amb lletra: 3x i 5x són semblants; 3x i 5, no. Només es poden sumar els termes semblants.",
            "Os termos semellantes teñen a mesma parte con letra: 3x e 5x son semellantes; 3x e 5, non. Só se poden sumar os termos semellantes.",
        ],
        steps: &[
            [
                "Find the x terms, each with the sign in front of it.",
                "Busca los términos con x, cada uno con el signo que tiene delante.",
                "Bilatu x duten gaiak, bakoitza aurrean duen zeinuarekin.",
                "Busca els termes amb x, cadascun amb el signe que té al davant.",
                "Busca os termos con x, cada un co signo que ten diante.",
            ],
            [
                "Add their numbers (the coefficients): 4x − 6x = (4 − 6)x = −2x.",
                "Suma sus números (los coeficientes): 4x − 6x = (4 − 6)x = −2x.",
                "Batu haien zenbakiak (koefizienteak): 4x − 6x = (4 − 6)x = −2x.",
                "Suma’n els nombres (els coeficients): 4x − 6x = (4 − 6)x = −2x.",
                "Suma os seus números (os coeficientes): 4x − 6x = (4 − 6)x = −2x.",
            ],
            [
                "Add the plain numbers separately, and write the x term first.",
                "Suma aparte los números sin x y escribe primero el término con x.",
                "Batu bestalde x gabeko zenbakiak, eta idatzi lehenik x duen gaia.",
                "Suma a part els nombres sense x i escriu primer el terme amb x.",
                "Suma á parte os números sen x e escribe primeiro o termo con x.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Collect like terms and find the missing number",
                "Agrupa los términos semejantes y halla el número que falta",
                "Bildu antzeko gaiak eta aurkitu falta den zenbakia",
                "Agrupa els termes semblants i troba el nombre que falta",
                "Agrupa os termos semellantes e acha o número que falta",
            ],
            expression: "5x + 3 + 2x − 7 = 7x + ?",
            steps: &[
                StepDef {
                    text: [
                        "The x terms: 5x + 2x = 7x (that part is already written).",
                        "Los términos con x: 5x + 2x = 7x (esa parte ya está escrita).",
                        "x duten gaiak: 5x + 2x = 7x (zati hori idatzita dago jada).",
                        "Els termes amb x: 5x + 2x = 7x (aquesta part ja és escrita).",
                        "Os termos con x: 5x + 2x = 7x (esa parte xa está escrita).",
                    ],
                    expression: Some("5 + 2 = 7"),
                },
                StepDef {
                    text: [
                        "The numbers, each with its sign: +3 and −7.",
                        "Los números, cada uno con su signo: +3 y −7.",
                        "Zenbakiak, bakoitza bere zeinuarekin: +3 eta −7.",
                        "Els nombres, cadascun amb el seu signe: +3 i −7.",
                        "Os números, cada un co seu signo: +3 e −7.",
                    ],
                    expression: Some("3 − 7 = −4"),
                },
                StepDef {
                    text: [
                        "So 5x + 3 + 2x − 7 = 7x − 4, and the missing number is −4.",
                        "Así que 5x + 3 + 2x − 7 = 7x − 4, y el número que falta es −4.",
                        "Beraz, 5x + 3 + 2x − 7 = 7x − 4, eta falta den zenbakia −4 da.",
                        "Per tant, 5x + 3 + 2x − 7 = 7x − 4, i el nombre que falta és −4.",
                        "Polo tanto, 5x + 3 + 2x − 7 = 7x − 4, e o número que falta é −4.",
                    ],
                    expression: Some("5x + 3 + 2x − 7 = 7x − 4"),
                },
            ],
            answer: "-4",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "Underline the x terms in one colour and the numbers in another before you add.",
                "Subraya los términos con x de un color y los números de otro antes de sumar.",
                "Batu aurretik, azpimarratu x duten gaiak kolore batez eta zenbakiak beste batez.",
                "Subratlla els termes amb x d’un color i els nombres d’un altre abans de sumar.",
                "Subliña os termos con x dunha cor e os números doutra antes de sumar.",
            ],
        ],
        mistakes: &[
            [
                "Adding x terms and numbers together: 3x + 4 is not 7x.",
                "Sumar términos con x y números: 3x + 4 no es 7x.",
                "x duten gaiak eta zenbakiak batzea: 3x + 4 ez da 7x.",
                "Sumar termes amb x i nombres: 3x + 4 no és 7x.",
                "Sumar termos con x e números: 3x + 4 non é 7x.",
            ],
            [
                "Losing a minus sign: in 4x − 6x the 6x is subtracted, so the result is −2x.",
                "Perder un signo menos: en 4x − 6x, el 6x se resta, así que el resultado es −2x.",
                "Minus zeinu bat galtzea: 4x − 6x adierazpenean, 6x kendu egiten da; beraz, emaitza −2x da.",
                "Perdre un signe menys: a 4x − 6x, el 6x es resta; per tant, el resultat és −2x.",
                "Perder un signo menos: en 4x − 6x, o 6x réstase; polo tanto, o resultado é −2x.",
            ],
        ],
    },
    // ------------------------------------------------------------------ one_step_equations
    LessonDef {
        key: "one_step_equations",
        intro: [
            "An equation is like a balance: both sides are equal. To find x, do the opposite operation on both sides, so the balance stays level.",
            "Una ecuación es como una balanza: los dos lados son iguales. Para hallar x, haz la operación contraria en los dos lados y la balanza seguirá equilibrada.",
            "Ekuazio bat balantza bat bezalakoa da: bi aldeak berdinak dira. x aurkitzeko, egin aurkako eragiketa bi aldeetan, eta balantza orekatuta egongo da.",
            "Una equació és com una balança: els dos costats són iguals. Per trobar x, fes l’operació contrària als dos costats i la balança continuarà equilibrada.",
            "Unha ecuación é como unha balanza: os dous lados son iguais. Para achar x, fai a operación contraria nos dous lados e a balanza seguirá equilibrada.",
        ],
        steps: &[
            [
                "Look at what is done to x: + 7, − 4, × 3 or ÷ 4.",
                "Mira qué se le hace a x: + 7, − 4, × 3 o ÷ 4.",
                "Begiratu zer egiten zaion x-ri: + 7, − 4, × 3 edo ÷ 4.",
                "Mira què se li fa a x: + 7, − 4, × 3 o ÷ 4.",
                "Mira que se lle fai a x: + 7, − 4, × 3 ou ÷ 4.",
            ],
            [
                "Undo it with the opposite operation on both sides: + ↔ −, × ↔ ÷.",
                "Deshazlo con la operación contraria en los dos lados: + ↔ −, × ↔ ÷.",
                "Desegin aurkako eragiketarekin bi aldeetan: + ↔ −, × ↔ ÷.",
                "Desfés-ho amb l’operació contrària als dos costats: + ↔ −, × ↔ ÷.",
                "Desfaino coa operación contraria nos dous lados: + ↔ −, × ↔ ÷.",
            ],
            [
                "Check: put your answer in place of x; both sides must give the same number.",
                "Comprueba: pon tu respuesta en lugar de x; los dos lados deben dar el mismo número.",
                "Egiaztatu: jarri zure erantzuna x-ren ordez; bi aldeek zenbaki bera eman behar dute.",
                "Comprova: posa la teva resposta en lloc de x; els dos costats han de donar el mateix nombre.",
                "Comproba: pon a túa resposta no lugar de x; os dous lados deben dar o mesmo número.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the equation: what is x?",
                "Resuelve la ecuación: ¿cuánto vale x?",
                "Ebatzi ekuazioa: zenbat da x?",
                "Resol l’equació: quant val x?",
                "Resolve a ecuación: canto vale x?",
            ],
            expression: "3x = 21",
            steps: &[
                StepDef {
                    text: [
                        "x is multiplied by 3, so divide both sides by 3.",
                        "x está multiplicada por 3, así que divide los dos lados entre 3.",
                        "x 3z biderkatuta dago; beraz, zatitu bi aldeak 3z.",
                        "x està multiplicada per 3; per tant, divideix els dos costats entre 3.",
                        "x está multiplicada por 3; polo tanto, divide os dous lados entre 3.",
                    ],
                    expression: Some("3x ÷ 3 = 21 ÷ 3"),
                },
                StepDef {
                    text: [
                        "21 ÷ 3 = 7, so x = 7.",
                        "21 ÷ 3 = 7, así que x = 7.",
                        "21 ÷ 3 = 7; beraz, x = 7.",
                        "21 ÷ 3 = 7; per tant, x = 7.",
                        "21 ÷ 3 = 7; polo tanto, x = 7.",
                    ],
                    expression: Some("x = 7"),
                },
                StepDef {
                    text: [
                        "Check: 3 × 7 = 21.",
                        "Comprobación: 3 × 7 = 21.",
                        "Egiaztapena: 3 × 7 = 21.",
                        "Comprovació: 3 × 7 = 21.",
                        "Comprobación: 3 × 7 = 21.",
                    ],
                    expression: Some("3 × 7 = 21"),
                },
            ],
            answer: "7",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "Whatever you do to one side, do exactly the same to the other.",
                "Lo que hagas en un lado, hazlo exactamente igual en el otro.",
                "Alde batean egiten duzuna, egin zehazki berdin beste aldean.",
                "El que facis a un costat, fes-ho exactament igual a l’altre.",
                "O que fagas nun lado, faino exactamente igual no outro.",
            ],
        ],
        mistakes: &[
            [
                "Keeping the sign when moving a number: x + 7 = 12 gives x = 12 − 7 = 5, not 19.",
                "Mantener el signo al pasar un número: x + 7 = 12 da x = 12 − 7 = 5, no 19.",
                "Zenbaki bat pasatzean zeinua mantentzea: x + 7 = 12 bada, x = 12 − 7 = 5, ez 19.",
                "Mantenir el signe en passar un nombre: x + 7 = 12 dona x = 12 − 7 = 5, no 19.",
                "Manter o signo ao pasar un número: x + 7 = 12 dá x = 12 − 7 = 5, non 19.",
            ],
            [
                "Subtracting instead of dividing: 3x = 21 is not x = 21 − 3.",
                "Restar en vez de dividir: 3x = 21 no es x = 21 − 3.",
                "Zatitu beharrean kentzea: 3x = 21 ez da x = 21 − 3.",
                "Restar en lloc de dividir: 3x = 21 no és x = 21 − 3.",
                "Restar en vez de dividir: 3x = 21 non é x = 21 − 3.",
            ],
        ],
    },
    // ------------------------------------------------------------------ two_step_equations
    LessonDef {
        key: "two_step_equations",
        intro: [
            "In 2x + 3 = 11, two things happen to x: × 2 and then + 3. Undo them in reverse order: first the + 3, then the × 2.",
            "En 2x + 3 = 11 a x le pasan dos cosas: × 2 y luego + 3. Deshazlas en orden inverso: primero el + 3 y después el × 2.",
            "2x + 3 = 11 ekuazioan, bi gauza gertatzen zaizkio x-ri: × 2 eta gero + 3. Desegin alderantzizko ordenan: lehenik + 3, eta gero × 2.",
            "A 2x + 3 = 11 a la x li passen dues coses: × 2 i després + 3. Desfés-les en ordre invers: primer el + 3 i després el × 2.",
            "En 2x + 3 = 11 á x pásanlle dúas cousas: × 2 e despois + 3. Desfaias en orde inversa: primeiro o + 3 e despois o × 2.",
        ],
        steps: &[
            [
                "Remove the number term: subtract it from (or add it to) both sides.",
                "Quita el término numérico: réstalo (o súmalo) en los dos lados.",
                "Kendu zenbaki-gaia: kendu (edo batu) bi aldeetan.",
                "Treu el terme numèric: resta’l (o suma’l) als dos costats.",
                "Quita o termo numérico: réstao (ou súmao) nos dous lados.",
            ],
            [
                "Divide both sides by the number in front of x (or multiply, for x/4).",
                "Divide los dos lados entre el número que acompaña a x (o multiplica, si es x/4).",
                "Zatitu bi aldeak x-ren aurreko zenbakiaz (edo biderkatu, x/4 bada).",
                "Divideix els dos costats entre el nombre que acompanya la x (o multiplica, si és x/4).",
                "Divide os dous lados entre o número que acompaña a x (ou multiplica, se é x/4).",
            ],
            [
                "With brackets, expand them first: 3(x − 2) = 3x − 6.",
                "Si hay paréntesis, quítalos primero: 3(x − 2) = 3x − 6.",
                "Parentesiak badaude, kendu lehenik: 3(x − 2) = 3x − 6.",
                "Si hi ha parèntesis, treu-los primer: 3(x − 2) = 3x − 6.",
                "Se hai parénteses, quítaas primeiro: 3(x − 2) = 3x − 6.",
            ],
            [
                "Check your answer in the original equation.",
                "Comprueba la respuesta en la ecuación original.",
                "Egiaztatu erantzuna jatorrizko ekuazioan.",
                "Comprova la resposta a l’equació original.",
                "Comproba a resposta na ecuación orixinal.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the equation: what is x?",
                "Resuelve la ecuación: ¿cuánto vale x?",
                "Ebatzi ekuazioa: zenbat da x?",
                "Resol l’equació: quant val x?",
                "Resolve a ecuación: canto vale x?",
            ],
            expression: "2x + 3 = 11",
            steps: &[
                StepDef {
                    text: [
                        "Subtract 3 from both sides.",
                        "Resta 3 en los dos lados.",
                        "Kendu 3 bi aldeetan.",
                        "Resta 3 als dos costats.",
                        "Resta 3 nos dous lados.",
                    ],
                    expression: Some("2x + 3 − 3 = 11 − 3"),
                },
                StepDef {
                    text: [
                        "That leaves 2x = 8.",
                        "Queda 2x = 8.",
                        "2x = 8 geratzen da.",
                        "Queda 2x = 8.",
                        "Queda 2x = 8.",
                    ],
                    expression: Some("2x = 8"),
                },
                StepDef {
                    text: [
                        "Divide both sides by 2.",
                        "Divide los dos lados entre 2.",
                        "Zatitu bi aldeak 2z.",
                        "Divideix els dos costats entre 2.",
                        "Divide os dous lados entre 2.",
                    ],
                    expression: Some("x = 8 ÷ 2 = 4"),
                },
                StepDef {
                    text: [
                        "Check: 2 × 4 + 3 = 11, so x = 4.",
                        "Comprobación: 2 × 4 + 3 = 11, así que x = 4.",
                        "Egiaztapena: 2 × 4 + 3 = 11; beraz, x = 4.",
                        "Comprovació: 2 × 4 + 3 = 11; per tant, x = 4.",
                        "Comprobación: 2 × 4 + 3 = 11; polo tanto, x = 4.",
                    ],
                    expression: Some("2 × 4 + 3 = 11"),
                },
            ],
            answer: "4",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "Reverse order, like taking off shoes and socks: what was done last is undone first.",
                "Orden inverso, como quitarse los zapatos y los calcetines: lo último que se hizo se deshace primero.",
                "Alderantzizko ordena, oinetakoak eta galtzerdiak kentzean bezala: azkena egin zena lehenik desegiten da.",
                "Ordre invers, com quan et treus les sabates i els mitjons: el que s’ha fet l’últim es desfà primer.",
                "Orde inversa, como cando quitas os zapatos e os calcetíns: o último que se fixo desfaise primeiro.",
            ],
        ],
        mistakes: &[
            [
                "Dividing only one side: from 2x = 8, x is 8 ÷ 2 = 4, not 8.",
                "Dividir solo un lado: de 2x = 8 sale x = 8 ÷ 2 = 4, no 8.",
                "Alde bat bakarrik zatitzea: 2x = 8 bada, x = 8 ÷ 2 = 4, ez 8.",
                "Dividir només un costat: de 2x = 8 surt x = 8 ÷ 2 = 4, no 8.",
                "Dividir só un lado: de 2x = 8 sae x = 8 ÷ 2 = 4, non 8.",
            ],
            [
                "Moving + 3 without changing it: 2x = 11 − 3, not 11 + 3.",
                "Pasar + 3 sin cambiarlo: 2x = 11 − 3, no 11 + 3.",
                "+ 3 aldatu gabe pasatzea: 2x = 11 − 3, ez 11 + 3.",
                "Passar + 3 sense canviar-lo: 2x = 11 − 3, no 11 + 3.",
                "Pasar + 3 sen cambialo: 2x = 11 − 3, non 11 + 3.",
            ],
        ],
    },
    // ------------------------------------------------------------------ equations_negatives_fractions
    LessonDef {
        key: "equations_negatives_fractions",
        intro: [
            "The method is the same, but the solution may be negative (x = −3) or a fraction (x = 3/2). Both are normal solutions.",
            "El método es el mismo, pero la solución puede ser negativa (x = −3) o una fracción (x = 3/2). Las dos son soluciones normales.",
            "Metodoa bera da, baina soluzioa negatiboa (x = −3) edo zatiki bat (x = 3/2) izan daiteke. Biak soluzio arruntak dira.",
            "El mètode és el mateix, però la solució pot ser negativa (x = −3) o una fracció (x = 3/2). Totes dues són solucions normals.",
            "O método é o mesmo, pero a solución pode ser negativa (x = −3) ou unha fracción (x = 3/2). As dúas son solucións normais.",
        ],
        steps: &[
            [
                "If x is on both sides, first subtract the smaller x term from both sides.",
                "Si hay x en los dos lados, resta primero el término con x más pequeño en los dos lados.",
                "x bi aldeetan badago, kendu lehenik x duen gai txikiena bi aldeetan.",
                "Si hi ha x als dos costats, resta primer el terme amb x més petit als dos costats.",
                "Se hai x nos dous lados, resta primeiro o termo con x máis pequeno nos dous lados.",
            ],
            [
                "Move the numbers to the other side, changing + to − and − to +.",
                "Pasa los números al otro lado cambiando + por − y − por +.",
                "Pasatu zenbakiak beste aldera, + − bihurtuz eta − +.",
                "Passa els nombres a l’altre costat canviant + per − i − per +.",
                "Pasa os números ao outro lado cambiando + por − e − por +.",
            ],
            [
                "Divide by the number in front of x. If it does not divide exactly, leave a fraction: 6 ÷ 4 = 6/4 = 3/2.",
                "Divide entre el número que acompaña a x. Si no es exacto, deja una fracción: 6 ÷ 4 = 6/4 = 3/2.",
                "Zatitu x-ren aurreko zenbakiaz. Zehatza ez bada, utzi zatiki bat: 6 ÷ 4 = 6/4 = 3/2.",
                "Divideix entre el nombre que acompanya la x. Si no és exacte, deixa una fracció: 6 ÷ 4 = 6/4 = 3/2.",
                "Divide entre o número que acompaña a x. Se non é exacto, deixa unha fracción: 6 ÷ 4 = 6/4 = 3/2.",
            ],
            [
                "Use the sign rules: a negative divided by a positive is negative.",
                "Aplica la regla de los signos: un negativo entre un positivo da negativo.",
                "Aplikatu zeinuen araua: negatibo bat positibo batez zatituta negatiboa da.",
                "Aplica la regla dels signes: un negatiu entre un positiu dona negatiu.",
                "Aplica a regra dos signos: un negativo entre un positivo dá negativo.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Solve the equation: what is x? (It can be negative or a fraction.)",
                "Resuelve la ecuación: ¿cuánto vale x? (Puede ser negativo o una fracción.)",
                "Ebatzi ekuazioa: zenbat da x? (Negatiboa edo zatiki bat izan daiteke.)",
                "Resol l’equació: quant val x? (Pot ser negatiu o una fracció.)",
                "Resolve a ecuación: canto vale x? (Pode ser negativo ou unha fracción.)",
            ],
            expression: "5x + 2 = 2x − 7",
            steps: &[
                StepDef {
                    text: [
                        "Subtract 2x from both sides.",
                        "Resta 2x en los dos lados.",
                        "Kendu 2x bi aldeetan.",
                        "Resta 2x als dos costats.",
                        "Resta 2x nos dous lados.",
                    ],
                    expression: Some("5x + 2 − 2x = 2x − 7 − 2x"),
                },
                StepDef {
                    text: [
                        "That leaves 3x + 2 = −7. Subtract 2 from both sides.",
                        "Queda 3x + 2 = −7. Resta 2 en los dos lados.",
                        "3x + 2 = −7 geratzen da. Kendu 2 bi aldeetan.",
                        "Queda 3x + 2 = −7. Resta 2 als dos costats.",
                        "Queda 3x + 2 = −7. Resta 2 nos dous lados.",
                    ],
                    expression: Some("3x = −7 − 2 = −9"),
                },
                StepDef {
                    text: [
                        "Divide both sides by 3: a negative divided by a positive is negative.",
                        "Divide los dos lados entre 3: negativo entre positivo da negativo.",
                        "Zatitu bi aldeak 3z: negatiboa positiboz zatituta negatiboa da.",
                        "Divideix els dos costats entre 3: negatiu entre positiu dona negatiu.",
                        "Divide os dous lados entre 3: negativo entre positivo dá negativo.",
                    ],
                    expression: Some("x = −9 ÷ 3 = −3"),
                },
                StepDef {
                    text: [
                        "Check: both sides give −13.",
                        "Comprobación: los dos lados dan −13.",
                        "Egiaztapena: bi aldeek −13 ematen dute.",
                        "Comprovació: els dos costats donen −13.",
                        "Comprobación: os dous lados dan −13.",
                    ],
                    expression: Some("5 × (−3) + 2 = −13; 2 × (−3) − 7 = −13"),
                },
            ],
            answer: "-3",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "A fraction is a fine answer: you can type 3/2 or 1.5.",
                "Una fracción es una respuesta válida: puedes escribir 3/2 o 1,5.",
                "Zatiki bat erantzun egokia da: 3/2 edo 1,5 idatz dezakezu.",
                "Una fracció és una resposta vàlida: pots escriure 3/2 o 1,5.",
                "Unha fracción é unha resposta válida: podes escribir 3/2 ou 1,5.",
            ],
        ],
        mistakes: &[
            [
                "Dropping the minus: x = −3 is not the same as x = 3. Check by substituting.",
                "Perder el signo menos: x = −3 no es lo mismo que x = 3. Compruébalo sustituyendo.",
                "Minus zeinua galtzea: x = −3 ez da x = 3 bera. Egiaztatu ordeztuz.",
                "Perdre el signe menys: x = −3 no és el mateix que x = 3. Comprova-ho substituint.",
                "Perder o signo menos: x = −3 non é o mesmo que x = 3. Compróbao substituíndo.",
            ],
            [
                "Dividing the wrong way: 4x = 6 gives x = 6/4 = 3/2, not 4/6.",
                "Dividir al revés: 4x = 6 da x = 6/4 = 3/2, no 4/6.",
                "Alderantziz zatitzea: 4x = 6 bada, x = 6/4 = 3/2, ez 4/6.",
                "Dividir al revés: 4x = 6 dona x = 6/4 = 3/2, no 4/6.",
                "Dividir ao revés: 4x = 6 dá x = 6/4 = 3/2, non 4/6.",
            ],
        ],
    },
];
