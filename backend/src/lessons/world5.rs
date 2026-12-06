//! World 5 — percentages and ratios.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ percent_to_fraction_decimal
    LessonDef {
        key: "percent_to_fraction_decimal",
        intro: [
            "Per cent means “out of 100”: 35% is 35 out of every 100, that is, 35/100.",
            "Por ciento significa «de cada 100»: el 35 % son 35 de cada 100, es decir, 35/100.",
            "Ehunekoak «100etik» esan nahi du: % 35 esan nahi du 100etik 35, hau da, 35/100.",
            "Per cent vol dir «de cada 100»: el 35 % són 35 de cada 100, és a dir, 35/100.",
            "Por cento significa «de cada 100»: o 35 % son 35 de cada 100, é dicir, 35/100.",
        ],
        steps: &[
            [
                "As a fraction: write the percentage over 100 and simplify (35% = 35/100 = 7/20).",
                "Como fracción: escribe el porcentaje sobre 100 y simplifica (35 % = 35/100 = 7/20).",
                "Zatiki gisa: idatzi ehunekoa 100en gainean eta sinplifikatu (% 35 = 35/100 = 7/20).",
                "Com a fracció: escriu el percentatge sobre 100 i simplifica (35 % = 35/100 = 7/20).",
                "Como fracción: escribe a porcentaxe sobre 100 e simplifica (35 % = 35/100 = 7/20).",
            ],
            [
                "As a decimal: divide by 100, which moves the point two places to the left (35% = 0.35).",
                "Como decimal: divide entre 100, es decir, mueve la coma dos lugares a la izquierda (35 % = 0.35).",
                "Hamartar gisa: zatitu 100ez, hau da, mugitu koma bi toki ezkerrera (% 35 = 0.35).",
                "Com a decimal: divideix entre 100, és a dir, mou la coma dos llocs a l’esquerra (35 % = 0.35).",
                "Como decimal: divide entre 100, é dicir, move a coma dous lugares á esquerda (35 % = 0.35).",
            ],
            [
                "From a decimal or a fraction to a percentage: multiply by 100 (0.4 = 40%, 3/4 = 75/100 = 75%).",
                "De decimal o fracción a porcentaje: multiplica por 100 (0.4 = 40 %, 3/4 = 75/100 = 75 %).",
                "Hamartarretik edo zatikitik ehunekora: biderkatu 100ez (0.4 = % 40, 3/4 = 75/100 = % 75).",
                "De decimal o fracció a percentatge: multiplica per 100 (0.4 = 40 %, 3/4 = 75/100 = 75 %).",
                "De decimal ou fracción a porcentaxe: multiplica por 100 (0.4 = 40 %, 3/4 = 75/100 = 75 %).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Write the percentage as a fraction in lowest terms",
                "Escribe el porcentaje como fracción irreducible",
                "Idatzi ehunekoa zatiki laburtezin gisa",
                "Escriu el percentatge com a fracció irreductible",
                "Escribe a porcentaxe como fracción irredutible",
            ],
            expression: "35% = ?",
            steps: &[
                StepDef {
                    text: [
                        "35% means 35 out of 100.",
                        "El 35 % son 35 de cada 100.",
                        "% 35 esan nahi du 100etik 35.",
                        "El 35 % són 35 de cada 100.",
                        "O 35 % son 35 de cada 100.",
                    ],
                    expression: Some("35% = 35/100"),
                },
                StepDef {
                    text: [
                        "35 and 100 can both be divided by 5.",
                        "35 y 100 se pueden dividir entre 5.",
                        "35 eta 100 5ez zatitu daitezke.",
                        "35 i 100 es poden dividir entre 5.",
                        "35 e 100 pódense dividir entre 5.",
                    ],
                    expression: Some("35 ÷ 5 = 7; 100 ÷ 5 = 20"),
                },
                StepDef {
                    text: [
                        "7 and 20 have no common divisor except 1, so 35% = 7/20.",
                        "7 y 20 no tienen ningún divisor común salvo el 1, así que 35 % = 7/20.",
                        "7k eta 20k ez dute zatitzaile komunik, 1 izan ezik; beraz, % 35 = 7/20.",
                        "7 i 20 no tenen cap divisor comú excepte l’1; per tant, 35 % = 7/20.",
                        "7 e 20 non teñen ningún divisor común agás o 1; polo tanto, 35 % = 7/20.",
                    ],
                    expression: Some("35% = 35/100 = 7/20"),
                },
            ],
            answer: "7/20",
            input: Input::Fraction,
            lowest_terms: true,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Useful ones to remember: 50% = 1/2, 25% = 1/4, 75% = 3/4, 10% = 1/10, 20% = 1/5.",
            "Conviene recordar: 50 % = 1/2, 25 % = 1/4, 75 % = 3/4, 10 % = 1/10, 20 % = 1/5.",
            "Gogoratzea komeni da: % 50 = 1/2, % 25 = 1/4, % 75 = 3/4, % 10 = 1/10, % 20 = 1/5.",
            "Convé recordar: 50 % = 1/2, 25 % = 1/4, 75 % = 3/4, 10 % = 1/10, 20 % = 1/5.",
            "Convén lembrar: 50 % = 1/2, 25 % = 1/4, 75 % = 3/4, 10 % = 1/10, 20 % = 1/5.",
        ]],
        mistakes: &[
            [
                "Using 10 as the denominator: 35% is 35/100, not 35/10.",
                "Usar 10 como denominador: el 35 % es 35/100, no 35/10.",
                "10 izendatzaile gisa erabiltzea: % 35 idazteko, 35/100 erabili behar da, ez 35/10.",
                "Fer servir 10 com a denominador: el 35 % és 35/100, no 35/10.",
                "Usar 10 como denominador: o 35 % é 35/100, non 35/10.",
            ],
            [
                "Forgetting to simplify: 35/100 has the right value, but the answer must be in lowest terms.",
                "Olvidar simplificar: 35/100 vale lo mismo, pero la respuesta tiene que ser irreducible.",
                "Sinplifikatzea ahaztea: 35/100ek balio bera du, baina erantzunak laburtezina izan behar du.",
                "Oblidar simplificar: 35/100 val el mateix, però la resposta ha de ser irreductible.",
                "Esquecer simplificar: 35/100 vale o mesmo, pero a resposta ten que ser irredutible.",
            ],
        ],
    },
    // ------------------------------------------------------------------ percent_of_number
    LessonDef {
        key: "percent_of_number",
        intro: [
            "To find a percentage of a number, start from an easy percentage like 10%, or multiply by the percentage and divide by 100.",
            "Para calcular un porcentaje de un número, parte de un porcentaje fácil como el 10 %, o multiplica por el porcentaje y divide entre 100.",
            "Zenbaki baten ehuneko bat kalkulatzeko, abiatu ehuneko erraz batetik (% 10, adibidez), edo biderkatu ehunekoaz eta zatitu 100ez.",
            "Per calcular un percentatge d’un nombre, parteix d’un percentatge fàcil com el 10 %, o multiplica pel percentatge i divideix entre 100.",
            "Para calcular unha porcentaxe dun número, parte dunha porcentaxe doada como o 10 %, ou multiplica pola porcentaxe e divide entre 100.",
        ],
        steps: &[
            [
                "10% is easy: divide the number by 10.",
                "El 10 % es fácil: divide el número entre 10.",
                "% 10 erraza da: zatitu zenbakia 10ez.",
                "El 10 % és fàcil: divideix el nombre entre 10.",
                "O 10 % é doado: divide o número entre 10.",
            ],
            [
                "Build the percentage you need from it: 30% is 3 times 10%.",
                "A partir de él, construye el que necesitas: el 30 % es 3 veces el 10 %.",
                "Hortik abiatuta, osatu behar duzun ehunekoa: % 30 lortzeko, hartu % 10 hiru aldiz.",
                "A partir d’aquí, construeix el que necessites: el 30 % és 3 vegades el 10 %.",
                "A partir del, constrúe o que precisas: o 30 % é 3 veces o 10 %.",
            ],
            [
                "General method: number × percentage ÷ 100.",
                "Método general: número × porcentaje ÷ 100.",
                "Metodo orokorra: zenbakia × ehunekoa ÷ 100.",
                "Mètode general: nombre × percentatge ÷ 100.",
                "Método xeral: número × porcentaxe ÷ 100.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is 30% of 80?",
                "¿Cuánto es el 30 % de 80?",
                "Zenbat da 80 zenbakiaren % 30?",
                "Quant és el 30 % de 80?",
                "Canto é o 30 % de 80?",
            ],
            expression: "30% × 80 = ?",
            steps: &[
                StepDef {
                    text: [
                        "10% of 80 is 80 ÷ 10.",
                        "El 10 % de 80 es 80 ÷ 10.",
                        "80 zenbakiaren % 10 kalkulatzeko, zatitu 80 10ez.",
                        "El 10 % de 80 és 80 ÷ 10.",
                        "O 10 % de 80 é 80 ÷ 10.",
                    ],
                    expression: Some("80 ÷ 10 = 8"),
                },
                StepDef {
                    text: [
                        "30% is 3 times 10%.",
                        "El 30 % es 3 veces el 10 %.",
                        "% 30 lortzeko, hartu % 10 hiru aldiz.",
                        "El 30 % és 3 vegades el 10 %.",
                        "O 30 % é 3 veces o 10 %.",
                    ],
                    expression: Some("3 × 8 = 24"),
                },
                StepDef {
                    text: [
                        "Check with the general method.",
                        "Compruébalo con el método general.",
                        "Egiaztatu metodo orokorrarekin.",
                        "Comprova-ho amb el mètode general.",
                        "Compróbao co método xeral.",
                    ],
                    expression: Some("80 × 30 ÷ 100 = 2400 ÷ 100 = 24"),
                },
                StepDef {
                    text: [
                        "30% of 80 is 24.",
                        "El 30 % de 80 es 24.",
                        "Beraz, 80 zenbakiaren % 30 = 24.",
                        "El 30 % de 80 és 24.",
                        "O 30 % de 80 é 24.",
                    ],
                    expression: Some("30% × 80 = 24"),
                },
            ],
            answer: "24",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Shortcuts: 50% is half, 25% is a quarter, 10% is a tenth, 5% is half of 10%.",
            "Atajos: el 50 % es la mitad, el 25 % la cuarta parte, el 10 % la décima parte y el 5 % la mitad del 10 %.",
            "Lasterbideak: % 50 erdia da, % 25 laurdena, % 10 hamarrena, eta % 5, berriz, % 10aren erdia.",
            "Dreceres: el 50 % és la meitat, el 25 % la quarta part, el 10 % la desena part i el 5 % la meitat del 10 %.",
            "Atallos: o 50 % é a metade, o 25 % a cuarta parte, o 10 % a décima parte e o 5 % a metade do 10 %.",
        ]],
        mistakes: &[
            [
                "Subtracting the percentage as if it were a number: 30% of 80 is not 80 − 30.",
                "Restar el porcentaje como si fuera un número: el 30 % de 80 no es 80 − 30.",
                "Ehunekoa zenbaki arrunta balitz bezala kentzea: 80 zenbakiaren % 30 ez da 80 − 30.",
                "Restar el percentatge com si fos un nombre: el 30 % de 80 no és 80 − 30.",
                "Restar a porcentaxe coma se fose un número: o 30 % de 80 non é 80 − 30.",
            ],
            [
                "Giving the other part: 80 − 24 = 56 is 70% of 80, not 30%.",
                "Dar la otra parte: 80 − 24 = 56 es el 70 % de 80, no el 30 %.",
                "Beste zatia ematea: 80 − 24 = 56, eta hori 80 zenbakiaren % 70 da, ez % 30.",
                "Donar l’altra part: 80 − 24 = 56 és el 70 % de 80, no el 30 %.",
                "Dar a outra parte: 80 − 24 = 56 é o 70 % de 80, non o 30 %.",
            ],
        ],
    },
    // ------------------------------------------------------------------ percent_change
    LessonDef {
        key: "percent_change",
        intro: [
            "A discount lowers a price by a percentage and an increase raises it. First find the amount in euros, then subtract or add it.",
            "Un descuento baja un precio en un porcentaje, y una subida lo aumenta. Primero calcula la cantidad en euros y después réstala o súmala.",
            "Deskontu batek prezioa ehuneko batean jaisten du, eta igoera batek igo egiten du. Lehenik, kalkulatu zenbat euro diren, eta gero kendu edo batu.",
            "Un descompte abaixa un preu en un percentatge, i un augment l’apuja. Primer calcula la quantitat en euros i després resta-la o suma-la.",
            "Un desconto baixa un prezo nunha porcentaxe, e unha suba auméntao. Primeiro calcula a cantidade en euros e despois réstaa ou súmaa.",
        ],
        steps: &[
            [
                "Work out the percentage of the price: price × percentage ÷ 100.",
                "Calcula el porcentaje del precio: precio × porcentaje ÷ 100.",
                "Kalkulatu prezioaren ehunekoa: prezioa × ehunekoa ÷ 100.",
                "Calcula el percentatge del preu: preu × percentatge ÷ 100.",
                "Calcula a porcentaxe do prezo: prezo × porcentaxe ÷ 100.",
            ],
            [
                "Discount: subtract that amount from the price. Increase: add it.",
                "Descuento: resta esa cantidad al precio. Subida: súmala.",
                "Deskontua: kendu kopuru hori prezioari. Igoera: batu.",
                "Descompte: resta aquesta quantitat al preu. Augment: suma-la.",
                "Desconto: réstalle esa cantidade ao prezo. Suba: súmaa.",
            ],
            [
                "To find the percentage change: change in euros ÷ original price, written out of 100.",
                "Para hallar el porcentaje de cambio: cambio en euros ÷ precio inicial, expresado sobre 100.",
                "Aldaketaren ehunekoa aurkitzeko: aldaketa eurotan ÷ hasierako prezioa, 100en gainean adierazita.",
                "Per trobar el percentatge de canvi: canvi en euros ÷ preu inicial, expressat sobre 100.",
                "Para atopar a porcentaxe de cambio: cambio en euros ÷ prezo inicial, expresado sobre 100.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "A jacket costs 60 euros. There is a 25% discount. What is the final price in euros?",
                "Una chaqueta cuesta 60 euros. Tiene un descuento del 25 %. ¿Cuál es el precio final en euros?",
                "Jaka baten prezioa 60 euro da. Prezioa % 25 merkatu dute. Zein da azken prezioa, eurotan?",
                "Una jaqueta costa 60 euros. Té un descompte del 25 %. Quin és el preu final, en euros?",
                "Unha chaqueta custa 60 euros. Ten un desconto do 25 %. Cal é o prezo final, en euros?",
            ],
            expression: "60 € − 25% = ?",
            steps: &[
                StepDef {
                    text: [
                        "25% is a quarter, so the discount is 60 ÷ 4.",
                        "El 25 % es la cuarta parte, así que el descuento es 60 ÷ 4.",
                        "% 25 laurdena da; beraz, deskontua 60 ÷ 4 da.",
                        "El 25 % és la quarta part; per tant, el descompte és 60 ÷ 4.",
                        "O 25 % é a cuarta parte; polo tanto, o desconto é 60 ÷ 4.",
                    ],
                    expression: Some("60 ÷ 4 = 15"),
                },
                StepDef {
                    text: [
                        "It is a discount, so subtract it from the price.",
                        "Es un descuento, así que se resta al precio.",
                        "Deskontu bat da; beraz, prezioari kendu egiten zaio.",
                        "És un descompte; per tant, es resta del preu.",
                        "É un desconto; polo tanto, réstase do prezo.",
                    ],
                    expression: Some("60 − 15 = 45"),
                },
                StepDef {
                    text: [
                        "The final price is 45 euros.",
                        "El precio final es de 45 euros.",
                        "Azken prezioa 45 euro da.",
                        "El preu final és de 45 euros.",
                        "O prezo final é de 45 euros.",
                    ],
                    expression: Some("60 € − 25% = 45 €"),
                },
            ],
            answer: "45",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Percentage change: from 80 € to 60 € the price changes by 20 €, and 20/80 = 25/100, so it went down by 25%.",
            "Porcentaje de cambio: de 80 € a 60 € el precio cambia 20 €, y 20/80 = 25/100, así que ha bajado un 25 %.",
            "Aldaketaren ehunekoa: 80 €-tik 60 €-ra prezioa 20 € aldatzen da, eta 20/80 = 25/100; beraz, % 25 jaitsi da.",
            "Percentatge de canvi: de 80 € a 60 € el preu canvia 20 €, i 20/80 = 25/100; per tant, ha baixat un 25 %.",
            "Porcentaxe de cambio: de 80 € a 60 € o prezo cambia 20 €, e 20/80 = 25/100; polo tanto, baixou un 25 %.",
        ]],
        mistakes: &[
            [
                "Stopping at the discount: 15 € is what you save, not what you pay.",
                "Quedarse en el descuento: 15 € es lo que te ahorras, no lo que pagas.",
                "Deskontuan gelditzea: 15 € aurrezten duzuna da, ez ordaintzen duzuna.",
                "Quedar-se en el descompte: 15 € és el que t’estalvies, no el que pagues.",
                "Quedar no desconto: 15 € é o que aforras, non o que pagas.",
            ],
            [
                "Subtracting the percentage as euros: 60 − 25 = 35 is wrong.",
                "Restar el porcentaje como si fueran euros: 60 − 25 = 35 está mal.",
                "Ehunekoa euroak balira bezala kentzea: 60 − 25 = 35 gaizki dago.",
                "Restar el percentatge com si fossin euros: 60 − 25 = 35 està malament.",
                "Restar a porcentaxe coma se fosen euros: 60 − 25 = 35 está mal.",
            ],
        ],
    },
    // ------------------------------------------------------------------ ratios
    LessonDef {
        key: "ratios",
        intro: [
            "A ratio compares two quantities: 12:8 is read “12 to 8”. Like fractions, ratios can be simplified.",
            "Una razón compara dos cantidades: 12:8 se lee «12 es a 8». Como las fracciones, las razones se pueden simplificar.",
            "Arrazoi batek bi kantitate alderatzen ditu: 12:8 honela irakurtzen da: «12 da 8ri». Zatikiak bezala, arrazoiak sinplifika daitezke.",
            "Una raó compara dues quantitats: 12:8 es llegeix «12 és a 8». Com les fraccions, les raons es poden simplificar.",
            "Unha razón compara dúas cantidades: 12:8 lese «12 é a 8». Coma as fraccións, as razóns pódense simplificar.",
        ],
        steps: &[
            [
                "Find the greatest common divisor of both terms.",
                "Busca el máximo común divisor de los dos términos.",
                "Bilatu bi gaien zatitzaile komunetako handiena.",
                "Busca el màxim comú divisor dels dos termes.",
                "Busca o máximo común divisor dos dous termos.",
            ],
            [
                "Divide both terms by it, and keep the order: the first term stays first.",
                "Divide los dos términos entre él y mantén el orden: el primer término sigue primero.",
                "Zatitu bi gaiak harekin, eta mantendu ordena: lehen gaia lehena izaten jarraitzen du.",
                "Divideix els dos termes entre aquest nombre i mantén l’ordre: el primer terme continua primer.",
                "Divide os dous termos entre el e mantén a orde: o primeiro termo segue primeiro.",
            ],
            [
                "Equivalent ratios: multiply or divide both terms by the same number (2:3 = 4:6 = 8:12).",
                "Razones equivalentes: multiplica o divide los dos términos por el mismo número (2:3 = 4:6 = 8:12).",
                "Arrazoi baliokideak: biderkatu edo zatitu bi gaiak zenbaki beraz (2:3 = 4:6 = 8:12).",
                "Raons equivalents: multiplica o divideix els dos termes pel mateix nombre (2:3 = 4:6 = 8:12).",
                "Razóns equivalentes: multiplica ou divide os dous termos polo mesmo número (2:3 = 4:6 = 8:12).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Simplify the ratio as much as possible",
                "Simplifica la razón al máximo",
                "Sinplifikatu arrazoia ahalik eta gehien",
                "Simplifica la raó al màxim",
                "Simplifica a razón ao máximo",
            ],
            expression: "12:8 = ?",
            steps: &[
                StepDef {
                    text: [
                        "The greatest common divisor of 12 and 8 is 4.",
                        "El máximo común divisor de 12 y 8 es 4.",
                        "12 eta 8ren zatitzaile komunetako handiena 4 da.",
                        "El màxim comú divisor de 12 i 8 és 4.",
                        "O máximo común divisor de 12 e 8 é 4.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Divide both terms by 4.",
                        "Divide los dos términos entre 4.",
                        "Zatitu bi gaiak 4z.",
                        "Divideix els dos termes entre 4.",
                        "Divide os dous termos entre 4.",
                    ],
                    expression: Some("12 ÷ 4 = 3; 8 ÷ 4 = 2"),
                },
                StepDef {
                    text: [
                        "So 12:8 = 3:2.",
                        "Así que 12:8 = 3:2.",
                        "Beraz, 12:8 = 3:2.",
                        "Per tant, 12:8 = 3:2.",
                        "Polo tanto, 12:8 = 3:2.",
                    ],
                    expression: Some("12:8 = 3:2"),
                },
            ],
            answer: "3:2",
            input: Input::Ratio,
            lowest_terms: true,
            choices: None,
            figure: None,
        },
        tips: &[[
            "If a box has 12 red pencils and 8 blue ones, for every 3 red pencils there are 2 blue ones.",
            "Si una caja tiene 12 lápices rojos y 8 azules, por cada 3 lápices rojos hay 2 azules.",
            "Kutxa batean 12 arkatz gorri eta 8 urdin badaude, 3 arkatz gorri bakoitzeko 2 urdin daude.",
            "Si una capsa té 12 llapis vermells i 8 de blaus, per cada 3 llapis vermells n’hi ha 2 de blaus.",
            "Se unha caixa ten 12 lapis vermellos e 8 azuis, por cada 3 lapis vermellos hai 2 azuis.",
        ]],
        mistakes: &[
            [
                "Swapping the order: 12:8 simplifies to 3:2, not 2:3.",
                "Cambiar el orden: 12:8 se simplifica a 3:2, no a 2:3.",
                "Ordena aldatzea: 12:8 sinplifikatuta 3:2 da, ez 2:3.",
                "Canviar l’ordre: 12:8 se simplifica a 3:2, no a 2:3.",
                "Cambiar a orde: 12:8 simplifícase a 3:2, non a 2:3.",
            ],
            [
                "Stopping at 6:4: it can still be divided by 2.",
                "Pararse en 6:4: todavía se puede dividir entre 2.",
                "6:4an gelditzea: oraindik 2z zatitu daiteke.",
                "Aturar-se a 6:4: encara es pot dividir entre 2.",
                "Pararse en 6:4: aínda se pode dividir entre 2.",
            ],
        ],
    },
    // ------------------------------------------------------------------ proportions
    LessonDef {
        key: "proportions",
        intro: [
            "In a proportion, when one quantity is multiplied, the other is multiplied by the same number. The rule of three solves these problems.",
            "En una proporción, cuando una cantidad se multiplica, la otra se multiplica por el mismo número. La regla de tres resuelve estos problemas.",
            "Proportzio batean, kantitate bat biderkatzen denean, bestea ere zenbaki beraz biderkatzen da. Hiruko erregelak ebazten ditu ariketa hauek.",
            "En una proporció, quan una quantitat es multiplica, l’altra es multiplica pel mateix nombre. La regla de tres resol aquests problemes.",
            "Nunha proporción, cando unha cantidade se multiplica, a outra multiplícase polo mesmo número. A regra de tres resolve estes problemas.",
        ],
        steps: &[
            [
                "First find the value for 1: divide the total by the known quantity.",
                "Primero busca el valor para 1: divide el total entre la cantidad conocida.",
                "Lehenik, bilatu 1en balioa: zatitu guztirakoa ezagutzen duzun kantitateaz.",
                "Primer busca el valor per a 1: divideix el total entre la quantitat coneguda.",
                "Primeiro busca o valor para 1: divide o total entre a cantidade coñecida.",
            ],
            [
                "Then multiply by the new quantity.",
                "Después multiplica por la nueva cantidad.",
                "Gero, biderkatu kantitate berriaz.",
                "Després multiplica per la quantitat nova.",
                "Despois multiplica pola nova cantidade.",
            ],
            [
                "In one go: total × new quantity ÷ known quantity.",
                "De una vez: total × nueva cantidad ÷ cantidad conocida.",
                "Urrats bakarrean: guztira × kantitate berria ÷ kantitate ezaguna.",
                "D’una vegada: total × quantitat nova ÷ quantitat coneguda.",
                "Dunha vez: total × nova cantidade ÷ cantidade coñecida.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "3 notebooks cost 12 euros. How much do 5 notebooks cost, in euros?",
                "3 cuadernos cuestan 12 euros. ¿Cuántos euros cuestan 5 cuadernos?",
                "3 koadernok 12 euro balio dute. Zenbat euro balio dute 5 koadernok?",
                "3 quaderns costen 12 euros. Quants euros costen 5 quaderns?",
                "3 cadernos custan 12 euros. Cantos euros custan 5 cadernos?",
            ],
            expression: "3 → 12, 5 → ?",
            steps: &[
                StepDef {
                    text: [
                        "One notebook costs 12 ÷ 3.",
                        "Un cuaderno cuesta 12 ÷ 3.",
                        "Koaderno batek 12 ÷ 3 balio du.",
                        "Un quadern costa 12 ÷ 3.",
                        "Un caderno custa 12 ÷ 3.",
                    ],
                    expression: Some("12 ÷ 3 = 4"),
                },
                StepDef {
                    text: [
                        "5 notebooks cost 5 times as much.",
                        "5 cuadernos cuestan 5 veces más.",
                        "5 koadernok 5 aldiz gehiago balio dute.",
                        "5 quaderns costen 5 vegades més.",
                        "5 cadernos custan 5 veces máis.",
                    ],
                    expression: Some("4 × 5 = 20"),
                },
                StepDef {
                    text: [
                        "5 notebooks cost 20 euros.",
                        "5 cuadernos cuestan 20 euros.",
                        "5 koadernok 20 euro balio dute.",
                        "5 quaderns costen 20 euros.",
                        "5 cadernos custan 20 euros.",
                    ],
                    expression: Some("12 × 5 ÷ 3 = 20"),
                },
            ],
            answer: "20",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check that it makes sense: more notebooks must cost more, fewer must cost less.",
            "Comprueba que tiene sentido: más cuadernos tienen que costar más, y menos, menos.",
            "Egiaztatu zentzuzkoa dela: koaderno gehiagok gehiago balio behar dute, eta gutxiagok, gutxiago.",
            "Comprova que té sentit: més quaderns han de costar més, i menys, menys.",
            "Comproba que ten sentido: máis cadernos teñen que custar máis, e menos, menos.",
        ]],
        mistakes: &[
            [
                "Adding the difference: 2 more notebooks don't cost 2 more euros (12 + 2 = 14 is wrong).",
                "Sumar la diferencia: 2 cuadernos más no cuestan 2 euros más (12 + 2 = 14 está mal).",
                "Aldea batzea: 2 koaderno gehiagok ez dute 2 euro gehiago balio (12 + 2 = 14 gaizki dago).",
                "Sumar la diferència: 2 quaderns més no costen 2 euros més (12 + 2 = 14 està malament).",
                "Sumar a diferenza: 2 cadernos máis non custan 2 euros máis (12 + 2 = 14 está mal).",
            ],
            [
                "Dividing the wrong way round: 12 × 3 ÷ 5 mixes up the quantities.",
                "Dividir al revés: 12 × 3 ÷ 5 mezcla las cantidades.",
                "Alderantziz zatitzea: 12 × 3 ÷ 5 eginez, kantitateak nahasten dira.",
                "Dividir al revés: 12 × 3 ÷ 5 barreja les quantitats.",
                "Dividir ao revés: 12 × 3 ÷ 5 mestura as cantidades.",
            ],
        ],
    },
];
