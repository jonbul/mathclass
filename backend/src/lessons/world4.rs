//! World 4 — fractions and decimals.

use super::{ExampleDef, LessonDef, StepDef, SIGNS};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ fraction_of_shape
    LessonDef {
        key: "fraction_of_shape",
        intro: [
            "A fraction describes part of a whole that is split into equal parts: 3/5 means 3 parts out of 5.",
            "Una fracción indica una parte de un todo dividido en partes iguales: 3/5 son 3 partes de 5.",
            "Zatiki batek zati berdinetan banatutako osoko baten zati bat adierazten du: 3/5 5 zatitatik 3 dira.",
            "Una fracció indica una part d’un tot dividit en parts iguals: 3/5 són 3 parts de 5.",
            "Unha fracción indica unha parte dun todo dividido en partes iguais: 3/5 son 3 partes de 5.",
        ],
        steps: &[
            [
                "Count all the equal parts: that is the denominator (the bottom number).",
                "Cuenta todas las partes iguales: ese es el denominador (el número de abajo).",
                "Zenbatu zati berdin guztiak: hori da izendatzailea (beheko zenbakia).",
                "Compta totes les parts iguals: aquest és el denominador (el nombre de baix).",
                "Conta todas as partes iguais: ese é o denominador (o número de abaixo).",
            ],
            [
                "Count the parts the question asks about (shaded or not shaded): that is the numerator (the top number).",
                "Cuenta las partes por las que se pregunta (coloreadas o no): ese es el numerador (el número de arriba).",
                "Zenbatu galderak eskatzen dituen zatiak (koloreztatuak edo ez): hori da zenbakitzailea (goiko zenbakia).",
                "Compta les parts per les quals es pregunta (pintades o no): aquest és el numerador (el nombre de dalt).",
                "Conta as partes polas que se pregunta (coloreadas ou non): ese é o numerador (o número de arriba).",
            ],
            [
                "Write numerator / denominator.",
                "Escribe numerador / denominador.",
                "Idatzi zenbakitzailea / izendatzailea.",
                "Escriu numerador / denominador.",
                "Escribe numerador / denominador.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What fraction of the bar is shaded?",
                "¿Qué fracción de la barra está coloreada?",
                "Barraren zer zatiki dago koloreztatuta?",
                "Quina fracció de la barra està pintada?",
                "Que fracción da barra está coloreada?",
            ],
            expression: "■■■□□",
            steps: &[
                StepDef {
                    text: [
                        "The bar has 5 equal parts: the denominator is 5.",
                        "La barra tiene 5 partes iguales: el denominador es 5.",
                        "Barrak 5 zati berdin ditu: izendatzailea 5 da.",
                        "La barra té 5 parts iguals: el denominador és 5.",
                        "A barra ten 5 partes iguais: o denominador é 5.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "3 parts are shaded: the numerator is 3.",
                        "Hay 3 partes coloreadas: el numerador es 3.",
                        "3 zati daude koloreztatuta: zenbakitzailea 3 da.",
                        "Hi ha 3 parts pintades: el numerador és 3.",
                        "Hai 3 partes coloreadas: o numerador é 3.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "The shaded part is 3/5.",
                        "La parte coloreada es 3/5.",
                        "Koloreztatutako zatia 3/5 da.",
                        "La part pintada és 3/5.",
                        "A parte coloreada é 3/5.",
                    ],
                    expression: Some("3/5"),
                },
            ],
            answer: "3/5",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Shaded + not shaded = the whole bar: 3/5 + 2/5 = 5/5 = 1.",
            "Coloreado + sin colorear = la barra entera: 3/5 + 2/5 = 5/5 = 1.",
            "Koloreztatua + koloreztatu gabea = barra osoa: 3/5 + 2/5 = 5/5 = 1.",
            "Pintat + sense pintar = la barra sencera: 3/5 + 2/5 = 5/5 = 1.",
            "Coloreado + sen colorear = a barra enteira: 3/5 + 2/5 = 5/5 = 1.",
        ]],
        mistakes: &[
            [
                "Swapping the numbers (5/3): the total number of parts always goes at the bottom.",
                "Cambiar los números de sitio (5/3): el total de partes siempre va abajo.",
                "Zenbakiak trukatzea (5/3): zati guztien kopurua beti behean doa.",
                "Canviar els nombres de lloc (5/3): el total de parts sempre va a baix.",
                "Cambiar os números de sitio (5/3): o total de partes sempre vai abaixo.",
            ],
            [
                "Putting only the white parts at the bottom (3/2): the bottom number counts all the parts.",
                "Poner abajo solo las partes blancas (3/2): el número de abajo cuenta todas las partes.",
                "Behean zati zuriak bakarrik jartzea (3/2): beheko zenbakiak zati guztiak zenbatzen ditu.",
                "Posar a baix només les parts blanques (3/2): el nombre de baix compta totes les parts.",
                "Poñer abaixo só as partes brancas (3/2): o número de abaixo conta todas as partes.",
            ],
        ],
    },
    // ------------------------------------------------------------------ equivalent_fractions
    LessonDef {
        key: "equivalent_fractions",
        intro: [
            "Equivalent fractions have the same value even though they look different: 1/2 = 2/4 = 3/6.",
            "Las fracciones equivalentes valen lo mismo aunque parezcan distintas: 1/2 = 2/4 = 3/6.",
            "Zatiki baliokideek balio bera dute, desberdinak diruditen arren: 1/2 = 2/4 = 3/6.",
            "Les fraccions equivalents valen el mateix encara que semblin diferents: 1/2 = 2/4 = 3/6.",
            "As fraccións equivalentes valen o mesmo aínda que parezan distintas: 1/2 = 2/4 = 3/6.",
        ],
        steps: &[
            [
                "Find the number that turns the known term into the new one (for example 12 ÷ 3 = 4).",
                "Busca el número que convierte el término conocido en el nuevo (por ejemplo, 12 ÷ 3 = 4).",
                "Bilatu ezagutzen duzun gaia berri bihurtzen duen zenbakia (adibidez, 12 ÷ 3 = 4).",
                "Busca el nombre que converteix el terme conegut en el nou (per exemple, 12 ÷ 3 = 4).",
                "Busca o número que converte o termo coñecido no novo (por exemplo, 12 ÷ 3 = 4).",
            ],
            [
                "Multiply (or divide) the other term by the same number.",
                "Multiplica (o divide) el otro término por el mismo número.",
                "Biderkatu (edo zatitu) beste gaia zenbaki beraz.",
                "Multiplica (o divideix) l’altre terme pel mateix nombre.",
                "Multiplica (ou divide) o outro termo polo mesmo número.",
            ],
            [
                "Golden rule: whatever you do to the bottom, do to the top.",
                "Regla de oro: lo que hagas abajo, hazlo también arriba.",
                "Urrezko araua: behean egiten duzuna, egin goian ere.",
                "Regla d’or: el que facis a baix, fes-ho també a dalt.",
                "Regra de ouro: o que fagas abaixo, faino tamén arriba.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the missing numerator",
                "Encuentra el numerador que falta",
                "Aurkitu falta den zenbakitzailea",
                "Troba el numerador que falta",
                "Atopa o numerador que falta",
            ],
            expression: "2/3 = ?/12",
            steps: &[
                StepDef {
                    text: [
                        "From 3 to 12 you multiply by 4.",
                        "De 3 a 12 se multiplica por 4.",
                        "3tik 12ra 4z biderkatzen da.",
                        "De 3 a 12 es multiplica per 4.",
                        "De 3 a 12 multiplícase por 4.",
                    ],
                    expression: Some("12 ÷ 3 = 4"),
                },
                StepDef {
                    text: [
                        "Multiply the numerator by 4 as well.",
                        "Multiplica también el numerador por 4.",
                        "Biderkatu zenbakitzailea ere 4z.",
                        "Multiplica també el numerador per 4.",
                        "Multiplica tamén o numerador por 4.",
                    ],
                    expression: Some("2 × 4 = 8"),
                },
                StepDef {
                    text: [
                        "So 2/3 = 8/12. The missing numerator is 8.",
                        "Así que 2/3 = 8/12. El numerador que falta es 8.",
                        "Beraz, 2/3 = 8/12. Falta den zenbakitzailea 8 da.",
                        "Per tant, 2/3 = 8/12. El numerador que falta és 8.",
                        "Polo tanto, 2/3 = 8/12. O numerador que falta é 8.",
                    ],
                    expression: Some("2/3 = 8/12"),
                },
            ],
            answer: "8",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Picture a cake: 2 of 3 big slices are as much cake as 8 of 12 small slices.",
            "Imagina una tarta: 2 de 3 trozos grandes son tanta tarta como 8 de 12 trozos pequeños.",
            "Imajinatu tarta bat: 3 zati handitatik 2 hartzea eta 12 zati txikitatik 8 hartzea gauza bera da.",
            "Imagina un pastís: 2 de 3 trossos grans són tant pastís com 8 de 12 trossos petits.",
            "Imaxina unha torta: 2 de 3 anacos grandes son tanta torta coma 8 de 12 anacos pequenos.",
        ]],
        mistakes: &[[
            "Adding instead of multiplying: from 3 to 12 is +9, but 2 + 9 = 11 is wrong. Use × 4 on both terms.",
            "Sumar en lugar de multiplicar: de 3 a 12 hay +9, pero 2 + 9 = 11 está mal. Usa × 4 en los dos términos.",
            "Batzea biderkatu beharrean: 3tik 12ra +9 dago, baina 2 + 9 = 11 gaizki dago. Erabili × 4 bi gaietan.",
            "Sumar en lloc de multiplicar: de 3 a 12 hi ha +9, però 2 + 9 = 11 està malament. Fes servir × 4 en els dos termes.",
            "Sumar en vez de multiplicar: de 3 a 12 hai +9, pero 2 + 9 = 11 está mal. Usa × 4 nos dous termos.",
        ]],
    },
    // ------------------------------------------------------------------ simplify_fractions
    LessonDef {
        key: "simplify_fractions",
        intro: [
            "To simplify a fraction, divide the numerator and the denominator by the same number until you can't any more. The result is in lowest terms.",
            "Para simplificar una fracción, divide el numerador y el denominador entre el mismo número hasta que ya no se pueda. El resultado es una fracción irreducible.",
            "Zatiki bat sinplifikatzeko, zatitu zenbakitzailea eta izendatzailea zenbaki beraz, gehiago ezin den arte. Emaitza zatiki laburtezina da.",
            "Per simplificar una fracció, divideix el numerador i el denominador entre el mateix nombre fins que ja no es pugui. El resultat és una fracció irreductible.",
            "Para simplificar unha fracción, divide o numerador e o denominador entre o mesmo número ata que xa non se poida. O resultado é unha fracción irredutible.",
        ],
        steps: &[
            [
                "Find a number that divides both the numerator and the denominator (2, 3, 5…).",
                "Busca un número que divida al numerador y al denominador (2, 3, 5…).",
                "Bilatu zenbakitzailea eta izendatzailea zatitzen dituen zenbaki bat (2, 3, 5…).",
                "Busca un nombre que divideixi el numerador i el denominador (2, 3, 5…).",
                "Busca un número que divida o numerador e o denominador (2, 3, 5…).",
            ],
            [
                "Divide both by that number.",
                "Divide los dos entre ese número.",
                "Zatitu biak zenbaki horrekin.",
                "Divideix-los tots dos entre aquest nombre.",
                "Divide os dous entre ese número.",
            ],
            [
                "Repeat until no number except 1 divides both. Quickest: divide by the greatest common divisor.",
                "Repite hasta que ningún número salvo el 1 divida a los dos. Lo más rápido: divide entre el máximo común divisor.",
                "Errepikatu, 1 ez beste zenbakirik biak zatitzen ez dituen arte. Azkarrena: zatitu zatitzaile komunetako handienaz.",
                "Repeteix fins que cap nombre excepte l’1 no els divideixi tots dos. El més ràpid: divideix entre el màxim comú divisor.",
                "Repite ata que ningún número agás o 1 divida os dous. O máis rápido: divide entre o máximo común divisor.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Simplify the fraction to lowest terms",
                "Simplifica la fracción hasta que sea irreducible",
                "Sinplifikatu zatikia, zatiki laburtezina lortu arte",
                "Simplifica la fracció fins que sigui irreductible",
                "Simplifica a fracción ata que sexa irredutible",
            ],
            expression: "12/18 = ?",
            steps: &[
                StepDef {
                    text: [
                        "12 and 18 are both even: divide by 2.",
                        "12 y 18 son pares: divide entre 2.",
                        "12 eta 18 bikoitiak dira: zatitu 2z.",
                        "12 i 18 són parells: divideix entre 2.",
                        "12 e 18 son pares: divide entre 2.",
                    ],
                    expression: Some("12 ÷ 2 = 6; 18 ÷ 2 = 9"),
                },
                StepDef {
                    text: [
                        "6 and 9 can both be divided by 3.",
                        "6 y 9 se pueden dividir entre 3.",
                        "6 eta 9 3z zatitu daitezke.",
                        "6 i 9 es poden dividir entre 3.",
                        "6 e 9 pódense dividir entre 3.",
                    ],
                    expression: Some("6 ÷ 3 = 2; 9 ÷ 3 = 3"),
                },
                StepDef {
                    text: [
                        "2 and 3 have no common divisor except 1, so we are done: 2/3.",
                        "2 y 3 no tienen ningún divisor común salvo el 1, así que hemos terminado: 2/3.",
                        "2k eta 3k ez dute zatitzaile komunik, 1 izan ezik; beraz, amaitu dugu: 2/3.",
                        "2 i 3 no tenen cap divisor comú excepte l’1; per tant, hem acabat: 2/3.",
                        "2 e 3 non teñen ningún divisor común agás o 1; polo tanto, rematamos: 2/3.",
                    ],
                    expression: Some("12/18 = 6/9 = 2/3"),
                },
            ],
            answer: "2/3",
            input: Input::Fraction,
            lowest_terms: true,
            choices: None,
            figure: None,
        },
        tips: &[[
            "In one step: the greatest common divisor of 12 and 18 is 6, and 12 ÷ 6 = 2, 18 ÷ 6 = 3.",
            "En un solo paso: el máximo común divisor de 12 y 18 es 6, y 12 ÷ 6 = 2, 18 ÷ 6 = 3.",
            "Urrats bakarrean: 12 eta 18ren zatitzaile komunetako handiena 6 da, eta 12 ÷ 6 = 2, 18 ÷ 6 = 3.",
            "En un sol pas: el màxim comú divisor de 12 i 18 és 6, i 12 ÷ 6 = 2, 18 ÷ 6 = 3.",
            "Nun só paso: o máximo común divisor de 12 e 18 é 6, e 12 ÷ 6 = 2, 18 ÷ 6 = 3.",
        ]],
        mistakes: &[
            [
                "Stopping too early: 6/9 has the same value, but it can still be simplified.",
                "Pararse demasiado pronto: 6/9 vale lo mismo, pero todavía se puede simplificar.",
                "Goizegi gelditzea: 6/9k balio bera du, baina oraindik sinplifika daiteke.",
                "Aturar-se massa aviat: 6/9 val el mateix, però encara es pot simplificar.",
                "Pararse demasiado cedo: 6/9 vale o mesmo, pero aínda se pode simplificar.",
            ],
            [
                "Dividing only the numerator or only the denominator: that changes the value.",
                "Dividir solo el numerador o solo el denominador: eso cambia el valor.",
                "Zenbakitzailea bakarrik edo izendatzailea bakarrik zatitzea: horrek balioa aldatzen du.",
                "Dividir només el numerador o només el denominador: això en canvia el valor.",
                "Dividir só o numerador ou só o denominador: iso cambia o valor.",
            ],
        ],
    },
    // ------------------------------------------------------------------ compare_fractions
    LessonDef {
        key: "compare_fractions",
        intro: [
            "To compare fractions, make them easy to compare: give them the same denominator or the same numerator.",
            "Para comparar fracciones, hazlas fáciles de comparar: que tengan el mismo denominador o el mismo numerador.",
            "Zatikiak alderatzeko, egin erraz alderatzeko moduko: izendatzaile bera edo zenbakitzaile bera izan dezatela.",
            "Per comparar fraccions, fes-les fàcils de comparar: que tinguin el mateix denominador o el mateix numerador.",
            "Para comparar fraccións, faias fáciles de comparar: que teñan o mesmo denominador ou o mesmo numerador.",
        ],
        steps: &[
            [
                "Same denominator: the bigger numerator is the bigger fraction (3/7 > 2/7).",
                "Mismo denominador: la de mayor numerador es la mayor (3/7 > 2/7).",
                "Izendatzaile bera: zenbakitzaile handiena duena da handiena (3/7 > 2/7).",
                "Mateix denominador: la de numerador més gran és la més gran (3/7 > 2/7).",
                "Mesmo denominador: a de maior numerador é a maior (3/7 > 2/7).",
            ],
            [
                "Same numerator: the bigger the denominator, the smaller the parts (1/3 > 1/5).",
                "Mismo numerador: cuanto mayor es el denominador, más pequeñas son las partes (1/3 > 1/5).",
                "Zenbakitzaile bera: zenbat eta izendatzaile handiagoa, orduan eta zati txikiagoak (1/3 > 1/5).",
                "Mateix numerador: com més gran és el denominador, més petites són les parts (1/3 > 1/5).",
                "Mesmo numerador: canto maior é o denominador, máis pequenas son as partes (1/3 > 1/5).",
            ],
            [
                "Both different: write both fractions with a common denominator, then compare the numerators.",
                "Los dos distintos: escribe las dos fracciones con un denominador común y compara los numeradores.",
                "Biak desberdinak: idatzi bi zatikiak izendatzaile komun batekin, eta alderatu zenbakitzaileak.",
                "Tots dos diferents: escriu les dues fraccions amb un denominador comú i compara els numeradors.",
                "Os dous distintos: escribe as dúas fraccións cun denominador común e compara os numeradores.",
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
            expression: "2/3 ? 3/4",
            steps: &[
                StepDef {
                    text: [
                        "Numerators and denominators are different. A common denominator of 3 and 4 is 12.",
                        "Numeradores y denominadores son distintos. Un denominador común de 3 y 4 es 12.",
                        "Zenbakitzaileak eta izendatzaileak desberdinak dira. 3ren eta 4ren izendatzaile komun bat 12 da.",
                        "Numeradors i denominadors són diferents. Un denominador comú de 3 i 4 és 12.",
                        "Numeradores e denominadores son distintos. Un denominador común de 3 e 4 é 12.",
                    ],
                    expression: Some("3 × 4 = 12"),
                },
                StepDef {
                    text: [
                        "Convert both fractions.",
                        "Convierte las dos fracciones.",
                        "Bihurtu bi zatikiak.",
                        "Converteix les dues fraccions.",
                        "Converte as dúas fraccións.",
                    ],
                    expression: Some("2/3 = 8/12; 3/4 = 9/12"),
                },
                StepDef {
                    text: [
                        "Compare the numerators: 8 < 9.",
                        "Compara los numeradores: 8 < 9.",
                        "Alderatu zenbakitzaileak: 8 < 9.",
                        "Compara els numeradors: 8 < 9.",
                        "Compara os numeradores: 8 < 9.",
                    ],
                    expression: Some("8/12 < 9/12"),
                },
                StepDef {
                    text: [
                        "So 2/3 < 3/4.",
                        "Así que 2/3 < 3/4.",
                        "Beraz, 2/3 < 3/4.",
                        "Per tant, 2/3 < 3/4.",
                        "Polo tanto, 2/3 < 3/4.",
                    ],
                    expression: Some("2/3 < 3/4"),
                },
            ],
            answer: "<",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(SIGNS),
            figure: None,
        },
        tips: &[[
            "Quick check by cross-multiplying: 2 × 4 = 8 and 3 × 3 = 9; 8 < 9, so 2/3 < 3/4.",
            "Comprobación rápida multiplicando en cruz: 2 × 4 = 8 y 3 × 3 = 9; 8 < 9, así que 2/3 < 3/4.",
            "Egiaztapen azkarra, gurutzean biderkatuz: 2 × 4 = 8 eta 3 × 3 = 9; 8 < 9; beraz, 2/3 < 3/4.",
            "Comprovació ràpida multiplicant en creu: 2 × 4 = 8 i 3 × 3 = 9; 8 < 9; per tant, 2/3 < 3/4.",
            "Comprobación rápida multiplicando en cruz: 2 × 4 = 8 e 3 × 3 = 9; 8 < 9; polo tanto, 2/3 < 3/4.",
        ]],
        mistakes: &[
            [
                "Comparing only the numerators when the denominators are different.",
                "Comparar solo los numeradores cuando los denominadores son distintos.",
                "Zenbakitzaileak bakarrik alderatzea, izendatzaileak desberdinak direnean.",
                "Comparar només els numeradors quan els denominadors són diferents.",
                "Comparar só os numeradores cando os denominadores son distintos.",
            ],
            [
                "Thinking 1/5 > 1/3 because 5 > 3: more parts means smaller parts.",
                "Pensar que 1/5 > 1/3 porque 5 > 3: más partes significa partes más pequeñas.",
                "1/5 > 1/3 dela pentsatzea, 5 > 3 delako: zati gehiagok zati txikiagoak esan nahi du.",
                "Pensar que 1/5 > 1/3 perquè 5 > 3: més parts vol dir parts més petites.",
                "Pensar que 1/5 > 1/3 porque 5 > 3: máis partes significa partes máis pequenas.",
            ],
        ],
    },
    // ------------------------------------------------------------------ add_sub_fractions
    LessonDef {
        key: "add_sub_fractions",
        intro: [
            "You can only add or subtract fractions when the parts are the same size, that is, when they have the same denominator.",
            "Solo se pueden sumar o restar fracciones cuando las partes son del mismo tamaño, es decir, cuando tienen el mismo denominador.",
            "Zatikiak zati berdinak direnean bakarrik batu edo ken daitezke, hau da, izendatzaile bera dutenean.",
            "Només es poden sumar o restar fraccions quan les parts són de la mateixa mida, és a dir, quan tenen el mateix denominador.",
            "Só se poden sumar ou restar fraccións cando as partes son do mesmo tamaño, é dicir, cando teñen o mesmo denominador.",
        ],
        steps: &[
            [
                "Same denominator: add (or subtract) the numerators and keep the denominator.",
                "Mismo denominador: suma (o resta) los numeradores y mantén el denominador.",
                "Izendatzaile bera: batu (edo kendu) zenbakitzaileak eta mantendu izendatzailea.",
                "Mateix denominador: suma (o resta) els numeradors i mantén el denominador.",
                "Mesmo denominador: suma (ou resta) os numeradores e mantén o denominador.",
            ],
            [
                "Different denominators: find a common denominator (a multiple of both) and convert each fraction.",
                "Denominadores distintos: busca un denominador común (un múltiplo de los dos) y convierte cada fracción.",
                "Izendatzaile desberdinak: bilatu izendatzaile komun bat (bien multiplo bat), eta bihurtu zatiki bakoitza.",
                "Denominadors diferents: busca un denominador comú (un múltiple de tots dos) i converteix cada fracció.",
                "Denominadores distintos: busca un denominador común (un múltiplo dos dous) e converte cada fracción.",
            ],
            [
                "Then add or subtract the numerators.",
                "Después suma o resta los numeradores.",
                "Gero, batu edo kendu zenbakitzaileak.",
                "Després suma o resta els numeradors.",
                "Despois suma ou resta os numeradores.",
            ],
            [
                "Simplify the result if you can.",
                "Simplifica el resultado si se puede.",
                "Sinplifikatu emaitza, ahal bada.",
                "Simplifica el resultat si es pot.",
                "Simplifica o resultado se se pode.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "1/2 + 1/3 = ?",
            steps: &[
                StepDef {
                    text: [
                        "The denominators are different. A common denominator of 2 and 3 is 6.",
                        "Los denominadores son distintos. Un denominador común de 2 y 3 es 6.",
                        "Izendatzaileak desberdinak dira. 2ren eta 3ren izendatzaile komun bat 6 da.",
                        "Els denominadors són diferents. Un denominador comú de 2 i 3 és 6.",
                        "Os denominadores son distintos. Un denominador común de 2 e 3 é 6.",
                    ],
                    expression: Some("2 × 3 = 6"),
                },
                StepDef {
                    text: [
                        "Convert each fraction.",
                        "Convierte cada fracción.",
                        "Bihurtu zatiki bakoitza.",
                        "Converteix cada fracció.",
                        "Converte cada fracción.",
                    ],
                    expression: Some("1/2 = 3/6; 1/3 = 2/6"),
                },
                StepDef {
                    text: [
                        "Add the numerators and keep the 6.",
                        "Suma los numeradores y mantén el 6.",
                        "Batu zenbakitzaileak eta mantendu 6a.",
                        "Suma els numeradors i mantén el 6.",
                        "Suma os numeradores e mantén o 6.",
                    ],
                    expression: Some("3/6 + 2/6 = 5/6"),
                },
                StepDef {
                    text: [
                        "5/6 can't be simplified, so 1/2 + 1/3 = 5/6.",
                        "5/6 no se puede simplificar, así que 1/2 + 1/3 = 5/6.",
                        "5/6 ezin da sinplifikatu; beraz, 1/2 + 1/3 = 5/6.",
                        "5/6 no es pot simplificar; per tant, 1/2 + 1/3 = 5/6.",
                        "5/6 non se pode simplificar; polo tanto, 1/2 + 1/3 = 5/6.",
                    ],
                    expression: Some("1/2 + 1/3 = 5/6"),
                },
            ],
            answer: "5/6",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Multiplying the two denominators always gives a common denominator (2 × 3 = 6).",
            "Multiplicar los dos denominadores siempre da un denominador común (2 × 3 = 6).",
            "Bi izendatzaileak biderkatuz, beti lortzen da izendatzaile komun bat (2 × 3 = 6).",
            "Multiplicar els dos denominadors sempre dona un denominador comú (2 × 3 = 6).",
            "Multiplicar os dous denominadores sempre dá un denominador común (2 × 3 = 6).",
        ]],
        mistakes: &[
            [
                "Adding the denominators too: 1/2 + 1/3 is not 2/5.",
                "Sumar también los denominadores: 1/2 + 1/3 no es 2/5.",
                "Izendatzaileak ere batzea: 1/2 + 1/3 ez da 2/5.",
                "Sumar també els denominadors: 1/2 + 1/3 no és 2/5.",
                "Sumar tamén os denominadores: 1/2 + 1/3 non é 2/5.",
            ],
            [
                "Adding the numerators before the denominators are the same.",
                "Sumar los numeradores antes de igualar los denominadores.",
                "Zenbakitzaileak batzea izendatzaileak berdindu baino lehen.",
                "Sumar els numeradors abans d’igualar els denominadors.",
                "Sumar os numeradores antes de igualar os denominadores.",
            ],
        ],
    },
    // ------------------------------------------------------------------ decimals_fractions
    LessonDef {
        key: "decimals_fractions",
        intro: [
            "Decimals and fractions are two ways of writing the same number: 0.5 = 1/2 and 0.75 = 3/4.",
            "Los decimales y las fracciones son dos formas de escribir el mismo número: 0,5 = 1/2 y 0,75 = 3/4.",
            "Hamartarrak eta zatikiak zenbaki bera idazteko bi modu dira: 0,5 = 1/2 eta 0,75 = 3/4.",
            "Els decimals i les fraccions són dues maneres d’escriure el mateix nombre: 0,5 = 1/2 i 0,75 = 3/4.",
            "Os decimais e as fraccións son dúas formas de escribir o mesmo número: 0,5 = 1/2 e 0,75 = 3/4.",
        ],
        steps: &[
            [
                "Fraction → decimal: find an equivalent fraction with denominator 10, 100 or 1000.",
                "Fracción → decimal: busca una fracción equivalente con denominador 10, 100 o 1000.",
                "Zatikia → hamartarra: bilatu 10, 100 edo 1000 izendatzailea duen zatiki baliokide bat.",
                "Fracció → decimal: busca una fracció equivalent amb denominador 10, 100 o 1000.",
                "Fracción → decimal: busca unha fracción equivalente con denominador 10, 100 ou 1000.",
            ],
            [
                "Then write it as a decimal: hundredths have 2 decimal places (75/100 = 0.75).",
                "Después escríbela como decimal: las centésimas tienen 2 decimales (75/100 = 0,75).",
                "Gero, idatzi hamartar gisa: ehunenek 2 hamartar dituzte (75/100 = 0,75).",
                "Després escriu-la com a decimal: les centèsimes tenen 2 decimals (75/100 = 0,75).",
                "Despois escríbea como decimal: as centésimas teñen 2 decimais (75/100 = 0,75).",
            ],
            [
                "Decimal → fraction: the number of decimal places gives the denominator (0.35 = 35/100), then simplify.",
                "Decimal → fracción: el número de decimales indica el denominador (0,35 = 35/100); después, simplifica.",
                "Hamartarra → zatikia: hamartar kopuruak adierazten du izendatzailea (0,35 = 35/100); gero, sinplifikatu.",
                "Decimal → fracció: el nombre de decimals indica el denominador (0,35 = 35/100); després, simplifica.",
                "Decimal → fracción: o número de decimais indica o denominador (0,35 = 35/100); despois, simplifica.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Write the fraction as a decimal",
                "Escribe la fracción como número decimal",
                "Idatzi zatikia zenbaki hamartar gisa",
                "Escriu la fracció com a nombre decimal",
                "Escribe a fracción como número decimal",
            ],
            expression: "3/4 = ?",
            steps: &[
                StepDef {
                    text: [
                        "4 × 25 = 100, so multiply the numerator and the denominator by 25.",
                        "4 × 25 = 100, así que multiplica el numerador y el denominador por 25.",
                        "4 × 25 = 100; beraz, biderkatu zenbakitzailea eta izendatzailea 25ez.",
                        "4 × 25 = 100; per tant, multiplica el numerador i el denominador per 25.",
                        "4 × 25 = 100; polo tanto, multiplica o numerador e o denominador por 25.",
                    ],
                    expression: Some("4 × 25 = 100"),
                },
                StepDef {
                    text: [
                        "Convert the fraction.",
                        "Convierte la fracción.",
                        "Bihurtu zatikia.",
                        "Converteix la fracció.",
                        "Converte a fracción.",
                    ],
                    expression: Some("3/4 = 75/100"),
                },
                StepDef {
                    text: [
                        "75 hundredths are written 0.75.",
                        "75 centésimas se escriben 0,75.",
                        "75 ehunen honela idazten dira: 0,75.",
                        "75 centèsimes s’escriuen 0,75.",
                        "75 centésimas escríbense 0,75.",
                    ],
                    expression: Some("3/4 = 75/100 = 0.75"),
                },
            ],
            answer: "0.75",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Learn the most common ones: 1/2 = 0.5, 1/4 = 0.25, 3/4 = 0.75, 1/5 = 0.2, 1/10 = 0.1.",
            "Apréndete las más comunes: 1/2 = 0,5; 1/4 = 0,25; 3/4 = 0,75; 1/5 = 0,2; 1/10 = 0,1.",
            "Ikasi ohikoenak: 1/2 = 0,5; 1/4 = 0,25; 3/4 = 0,75; 1/5 = 0,2; 1/10 = 0,1.",
            "Aprèn-te les més habituals: 1/2 = 0,5; 1/4 = 0,25; 3/4 = 0,75; 1/5 = 0,2; 1/10 = 0,1.",
            "Aprende as máis habituais: 1/2 = 0,5; 1/4 = 0,25; 3/4 = 0,75; 1/5 = 0,2; 1/10 = 0,1.",
        ]],
        mistakes: &[
            [
                "Writing 3/4 as 3.4: the fraction bar is not a decimal point.",
                "Escribir 3/4 como 3,4: la barra de fracción no es una coma decimal.",
                "3/4 honela idaztea: 3,4. Zatiki-marra ez da koma hamartarra.",
                "Escriure 3/4 com a 3,4: la ratlla de fracció no és una coma decimal.",
                "Escribir 3/4 como 3,4: a barra de fracción non é unha coma decimal.",
            ],
            [
                "Putting the point in the wrong place: 75/100 is 0.75, not 7.5.",
                "Poner la coma en otro lugar: 75/100 es 0,75, no 7,5.",
                "Koma beste toki batean jartzea: 75/100 0,75 da, ez 7,5.",
                "Posar la coma en un altre lloc: 75/100 és 0,75, no 7,5.",
                "Poñer a coma noutro lugar: 75/100 é 0,75, non 7,5.",
            ],
        ],
    },
];
