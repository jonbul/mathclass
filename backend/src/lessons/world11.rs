//! World 11 — calculus intro.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{Figure, GraphPoint};

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ limits_basic
    LessonDef {
        key: "limits_basic",
        intro: [
            "A limit asks which value f(x) gets close to when x gets close to a number.",
            "Un límite pregunta a qué valor se acerca f(x) cuando x se acerca a un número.",
            "Limite batek galdetzen du zein baliotara hurbiltzen den f(x), x zenbaki batera hurbiltzen denean.",
            "Un límit pregunta a quin valor s’acosta f(x) quan x s’acosta a un nombre.",
            "Un límite pregunta a que valor se achega f(x) cando x se achega a un número.",
        ],
        steps: &[
            [
                "First try putting the number in. If you get an ordinary number, that is the limit.",
                "Primero prueba a sustituir el número. Si sale un número normal, ese es el límite.",
                "Lehenik, saiatu zenbakia ordezten. Zenbaki arrunt bat ateratzen bada, hori da limitea.",
                "Primer prova de substituir el nombre. Si en surt un nombre normal, aquest és el límit.",
                "Primeiro proba a substituír o número. Se sae un número normal, ese é o límite.",
            ],
            [
                "If you get 0/0, factorise the top and the bottom, cancel the common bracket and substitute again.",
                "Si sale 0/0, factoriza el numerador y el denominador, simplifica el paréntesis común y vuelve a sustituir.",
                "0/0 ateratzen bada, faktorizatu zenbakitzailea eta izendatzailea, sinplifikatu parentesi komuna eta ordeztu berriro.",
                "Si surt 0/0, factoritza el numerador i el denominador, simplifica el parèntesi comú i torna a substituir.",
                "Se sae 0/0, factoriza o numerador e o denominador, simplifica a paréntese común e volve substituír.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the limit",
                "Calcula el límite",
                "Kalkulatu limitea",
                "Calcula el límit",
                "Calcula o límite",
            ],
            expression: "lim x→3 (x^2 − 9)/(x − 3) = ?",
            steps: &[
                StepDef {
                    text: [
                        "x = 3 gives 0/0, so factorise the top.",
                        "x = 3 da 0/0, así que factoriza el numerador.",
                        "x = 3 ordeztuz 0/0 ateratzen da; beraz, faktorizatu zenbakitzailea.",
                        "x = 3 dona 0/0, així que factoritza el numerador.",
                        "x = 3 dá 0/0, así que factoriza o numerador.",
                    ],
                    expression: Some("x^2 − 9 = (x − 3)(x + 3)"),
                },
                StepDef {
                    text: [
                        "Cancel (x − 3).",
                        "Simplifica (x − 3).",
                        "Sinplifikatu (x − 3).",
                        "Simplifica (x − 3).",
                        "Simplifica (x − 3).",
                    ],
                    expression: Some("(x − 3)(x + 3) ÷ (x − 3) = x + 3"),
                },
                StepDef {
                    text: [
                        "Now substitute x = 3: the limit is 6.",
                        "Ahora sustituye x = 3: el límite es 6.",
                        "Orain ordeztu x = 3: limitea 6 da.",
                        "Ara substitueix x = 3: el límit és 6.",
                        "Agora substitúe x = 3: o límite é 6.",
                    ],
                    expression: Some("3 + 3 = 6"),
                },
            ],
            answer: "6",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "x^2 − a^2 = (x − a)(x + a) appears very often in limits.",
            "x^2 − a^2 = (x − a)(x + a) aparece muy a menudo en los límites.",
            "x^2 − a^2 = (x − a)(x + a) oso maiz agertzen da limiteetan.",
            "x^2 − a^2 = (x − a)(x + a) apareix molt sovint en els límits.",
            "x^2 − a^2 = (x − a)(x + a) aparece moi a miúdo nos límites.",
        ]],
        mistakes: &[[
            "Answering 0 because the top is 0: 0/0 is not a number, it means you must simplify first.",
            "Responder 0 porque el numerador es 0: 0/0 no es un número, significa que hay que simplificar antes.",
            "0 erantzutea zenbakitzailea 0 delako: 0/0 ez da zenbaki bat, lehenik sinplifikatu behar dela esan nahi du.",
            "Respondre 0 perquè el numerador és 0: 0/0 no és un nombre, vol dir que cal simplificar abans.",
            "Responder 0 porque o numerador é 0: 0/0 non é un número, significa que hai que simplificar antes.",
        ]],
    },
    // ------------------------------------------------------------------ derivative_power_rule
    LessonDef {
        key: "derivative_power_rule",
        intro: [
            "The derivative f′(x) gives the slope of the curve at each x. For powers there is a quick rule.",
            "La derivada f′(x) da la pendiente de la curva en cada x. Para las potencias hay una regla rápida.",
            "f′(x) deribatuak kurbaren malda ematen du x bakoitzean. Berreketentzat erregela azkar bat dago.",
            "La derivada f′(x) dona el pendent de la corba a cada x. Per a les potències hi ha una regla ràpida.",
            "A derivada f′(x) dá a pendente da curva en cada x. Para as potencias hai unha regra rápida.",
        ],
        steps: &[
            [
                "Power rule: a·x^n becomes n·a·x^(n − 1). Multiply by the exponent, then lower the exponent by 1.",
                "Regla de la potencia: a·x^n pasa a n·a·x^(n − 1). Multiplica por el exponente y baja el exponente en 1.",
                "Berreturaren erregela: a·x^n n·a·x^(n − 1) bihurtzen da. Biderkatu berretzaileaz eta jaitsi berretzailea 1.",
                "Regla de la potència: a·x^n passa a n·a·x^(n − 1). Multiplica per l’exponent i abaixa l’exponent 1.",
                "Regra da potencia: a·x^n pasa a n·a·x^(n − 1). Multiplica polo expoñente e baixa o expoñente en 1.",
            ],
            [
                "Do it term by term. 5x becomes 5, and a constant becomes 0.",
                "Hazlo término a término. 5x pasa a 5 y una constante pasa a 0.",
                "Egin gaiz gai. 5x 5 bihurtzen da, eta konstante bat 0.",
                "Fes-ho terme a terme. 5x passa a 5 i una constant passa a 0.",
                "Faino termo a termo. 5x pasa a 5 e unha constante pasa a 0.",
            ],
            [
                "To find f′(a), first differentiate, then substitute x = a.",
                "Para hallar f′(a), primero deriva y después sustituye x = a.",
                "f′(a) aurkitzeko, lehenik deribatu eta gero ordeztu x = a.",
                "Per trobar f′(a), primer deriva i després substitueix x = a.",
                "Para achar f′(a), primeiro deriva e despois substitúe x = a.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Differentiate with the power rule and find the missing number",
                "Deriva con la regla de la potencia y halla el número que falta",
                "Deribatu berreturaren erregelarekin eta aurkitu falta den zenbakia",
                "Deriva amb la regla de la potència i troba el nombre que falta",
                "Deriva coa regra da potencia e acha o número que falta",
            ],
            expression: "f(x) = x^3 − 2x^2 + 5 → f′(2) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Term by term: x^3 → 3x^2, −2x^2 → −4x, 5 → 0.",
                        "Término a término: x^3 → 3x^2, −2x^2 → −4x, 5 → 0.",
                        "Gaiz gai: x^3 → 3x^2, −2x^2 → −4x, 5 → 0.",
                        "Terme a terme: x^3 → 3x^2, −2x^2 → −4x, 5 → 0.",
                        "Termo a termo: x^3 → 3x^2, −2x^2 → −4x, 5 → 0.",
                    ],
                    expression: Some("f′(x) = 3x^2 − 4x"),
                },
                StepDef {
                    text: [
                        "Substitute x = 2: f′(2) = 4.",
                        "Sustituye x = 2: f′(2) = 4.",
                        "Ordeztu x = 2: f′(2) = 4.",
                        "Substitueix x = 2: f′(2) = 4.",
                        "Substitúe x = 2: f′(2) = 4.",
                    ],
                    expression: Some("f′(2) = 3 × 2^2 − 4 × 2 = 12 − 8 = 4"),
                },
            ],
            answer: "4",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check the new exponent: it is always one less than before.",
            "Comprueba el nuevo exponente: siempre es uno menos que antes.",
            "Egiaztatu berretzaile berria: beti da lehen baino bat gutxiago.",
            "Comprova el nou exponent: sempre és un menys que abans.",
            "Comproba o novo expoñente: sempre é un menos ca antes.",
        ]],
        mistakes: &[
            [
                "Keeping the exponent: x^3 becomes 3x^2, not 3x^3.",
                "Mantener el exponente: x^3 pasa a 3x^2, no a 3x^3.",
                "Berretzailea mantentzea: x^3 3x^2 bihurtzen da, ez 3x^3.",
                "Mantenir l’exponent: x^3 passa a 3x^2, no a 3x^3.",
                "Manter o expoñente: x^3 pasa a 3x^2, non a 3x^3.",
            ],
            [
                "Keeping the constant: the derivative of 5 is 0.",
                "Mantener la constante: la derivada de 5 es 0.",
                "Konstantea mantentzea: 5en deribatua 0 da.",
                "Mantenir la constant: la derivada de 5 és 0.",
                "Manter a constante: a derivada de 5 é 0.",
            ],
        ],
    },
    // ------------------------------------------------------------------ tangent_slope
    LessonDef {
        key: "tangent_slope",
        intro: [
            "The tangent is the straight line that just touches the curve at a point. Its slope is the derivative at that point.",
            "La tangente es la recta que toca la curva en un punto. Su pendiente es la derivada en ese punto.",
            "Zuzen ukitzailea kurba puntu batean ukitzen duen zuzena da. Haren malda puntu horretako deribatua da.",
            "La tangent és la recta que toca la corba en un punt. El seu pendent és la derivada en aquest punt.",
            "A tanxente é a recta que toca a curva nun punto. A súa pendente é a derivada nese punto.",
        ],
        steps: &[
            [
                "Slope of the tangent at x = a: m = f′(a).",
                "Pendiente de la tangente en x = a: m = f′(a).",
                "x = a puntuko ukitzailearen malda: m = f′(a).",
                "Pendent de la tangent a x = a: m = f′(a).",
                "Pendente da tanxente en x = a: m = f′(a).",
            ],
            [
                "The tangent line y = mx + b goes through the point (a, f(a)), so b = f(a) − m·a.",
                "La recta tangente y = mx + b pasa por el punto (a, f(a)), así que b = f(a) − m·a.",
                "y = mx + b zuzen ukitzailea (a, f(a)) puntutik igarotzen da; beraz, b = f(a) − m·a.",
                "La recta tangent y = mx + b passa pel punt (a, f(a)), així que b = f(a) − m·a.",
                "A recta tanxente y = mx + b pasa polo punto (a, f(a)), así que b = f(a) − m·a.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the slope m of the tangent to the curve at x = 3?",
                "¿Cuál es la pendiente m de la tangente a la curva en x = 3?",
                "Zein da kurbaren x = 3 puntuko zuzen ukitzailearen malda, m?",
                "Quin és el pendent m de la tangent a la corba a x = 3?",
                "Cal é a pendente m da tanxente á curva en x = 3?",
            ],
            expression: "f(x) = x^2 − 4x + 3, x = 3 → m = ?",
            steps: &[
                StepDef {
                    text: [
                        "Differentiate: x^2 → 2x, −4x → −4, 3 → 0.",
                        "Deriva: x^2 → 2x, −4x → −4, 3 → 0.",
                        "Deribatu: x^2 → 2x, −4x → −4, 3 → 0.",
                        "Deriva: x^2 → 2x, −4x → −4, 3 → 0.",
                        "Deriva: x^2 → 2x, −4x → −4, 3 → 0.",
                    ],
                    expression: Some("f′(x) = 2x − 4"),
                },
                StepDef {
                    text: [
                        "Substitute x = 3: the slope is m = 2.",
                        "Sustituye x = 3: la pendiente es m = 2.",
                        "Ordeztu x = 3: malda m = 2 da.",
                        "Substitueix x = 3: el pendent és m = 2.",
                        "Substitúe x = 3: a pendente é m = 2.",
                    ],
                    expression: Some("m = f′(3) = 2 × 3 − 4 = 2"),
                },
            ],
            answer: "2",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(tangent_figure),
        },
        tips: &[[
            "Look at the graph: a tangent going up has a positive slope, one going down a negative slope.",
            "Mira la gráfica: una tangente que sube tiene pendiente positiva y una que baja, negativa.",
            "Begiratu grafikoari: gora doan ukitzaile batek malda positiboa du, eta behera doanak negatiboa.",
            "Mira la gràfica: una tangent que puja té pendent positiu i una que baixa, negatiu.",
            "Mira a gráfica: unha tanxente que sobe ten pendente positiva e unha que baixa, negativa.",
        ]],
        mistakes: &[[
            "Giving f(3), the height of the point, instead of the slope f′(3).",
            "Dar f(3), la altura del punto, en lugar de la pendiente f′(3).",
            "f(3) ematea, puntuaren altuera, f′(3) maldaren ordez.",
            "Donar f(3), l’altura del punt, en lloc del pendent f′(3).",
            "Dar f(3), a altura do punto, en lugar da pendente f′(3).",
        ]],
    },
    // ------------------------------------------------------------------ stationary_points
    LessonDef {
        key: "stationary_points",
        intro: [
            "At a maximum or minimum the curve is flat for a moment: the slope there is 0.",
            "En un máximo o un mínimo la curva está plana por un momento: allí la pendiente es 0.",
            "Maximo edo minimo batean kurba une batez laua da: han malda 0 da.",
            "En un màxim o un mínim la corba és plana per un moment: allà el pendent és 0.",
            "Nun máximo ou nun mínimo a curva está plana por un momento: alí a pendente é 0.",
        ],
        steps: &[
            [
                "Differentiate and solve f′(x) = 0.",
                "Deriva y resuelve f′(x) = 0.",
                "Deribatu eta ebatzi f′(x) = 0.",
                "Deriva i resol f′(x) = 0.",
                "Deriva e resolve f′(x) = 0.",
            ],
            [
                "Decide which kind: f″(x) > 0 means a minimum, f″(x) < 0 a maximum. A parabola with positive x^2 has a minimum.",
                "Decide de qué tipo es: f″(x) > 0 indica un mínimo y f″(x) < 0 un máximo. Una parábola con x^2 positivo tiene un mínimo.",
                "Erabaki zer motatakoa den: f″(x) > 0 bada minimoa da, eta f″(x) < 0 bada maximoa. x^2 positiboa duen parabola batek minimoa du.",
                "Decideix de quin tipus és: f″(x) > 0 indica un mínim i f″(x) < 0 un màxim. Una paràbola amb x^2 positiu té un mínim.",
                "Decide de que tipo é: f″(x) > 0 indica un mínimo e f″(x) < 0 un máximo. Unha parábola con x^2 positivo ten un mínimo.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the x-coordinate of the minimum point of f",
                "Halla la coordenada x del punto mínimo de f",
                "Aurkitu f-ren puntu minimoaren x koordenatua",
                "Troba la coordenada x del punt mínim de f",
                "Acha a coordenada x do punto mínimo de f",
            ],
            expression: "f(x) = x^2 − 6x + 5 → x = ?",
            steps: &[
                StepDef {
                    text: [
                        "Differentiate.",
                        "Deriva.",
                        "Deribatu.",
                        "Deriva.",
                        "Deriva.",
                    ],
                    expression: Some("f′(x) = 2x − 6"),
                },
                StepDef {
                    text: [
                        "Set the slope to 0 and solve.",
                        "Iguala la pendiente a 0 y resuelve.",
                        "Berdindu malda 0ra eta ebatzi.",
                        "Iguala el pendent a 0 i resol.",
                        "Iguala a pendente a 0 e resolve.",
                    ],
                    expression: Some("2x − 6 = 0; x = 6 ÷ 2 = 3"),
                },
                StepDef {
                    text: [
                        "f″(x) = 2 is positive, so x = 3 is the minimum.",
                        "f″(x) = 2 es positiva, así que x = 3 es el mínimo.",
                        "f″(x) = 2 positiboa da; beraz, x = 3 minimoa da.",
                        "f″(x) = 2 és positiva, així que x = 3 és el mínim.",
                        "f″(x) = 2 é positiva, así que x = 3 é o mínimo.",
                    ],
                    expression: Some("x = 3"),
                },
            ],
            answer: "3",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "A cubic usually has two stationary points: one maximum and one minimum.",
            "Una cúbica suele tener dos puntos estacionarios: un máximo y un mínimo.",
            "Kubiko batek bi puntu geldikor izan ohi ditu: maximo bat eta minimo bat.",
            "Una cúbica sol tenir dos punts estacionaris: un màxim i un mínim.",
            "Unha cúbica adoita ter dous puntos estacionarios: un máximo e un mínimo.",
        ]],
        mistakes: &[[
            "Forgetting the 2 from x^2: the derivative of x^2 − 6x is 2x − 6, not x − 6.",
            "Olvidar el 2 de x^2: la derivada de x^2 − 6x es 2x − 6, no x − 6.",
            "x^2-ren 2a ahaztea: x^2 − 6x-en deribatua 2x − 6 da, ez x − 6.",
            "Oblidar el 2 de x^2: la derivada de x^2 − 6x és 2x − 6, no x − 6.",
            "Esquecer o 2 de x^2: a derivada de x^2 − 6x é 2x − 6, non x − 6.",
        ]],
    },
    // ------------------------------------------------------------------ integral_basic
    LessonDef {
        key: "integral_basic",
        intro: [
            "Integrating is the opposite of differentiating. A definite integral gives one number: the area under the curve between two limits (counted negative below the x axis).",
            "Integrar es lo contrario de derivar. Una integral definida da un número: el área bajo la curva entre dos límites (negativa por debajo del eje x).",
            "Integratzea deribatzearen alderantzizkoa da. Integral mugatu batek zenbaki bat ematen du: kurbaren azpiko azalera bi mugen artean (negatiboa x ardatzaren azpian).",
            "Integrar és el contrari de derivar. Una integral definida dona un nombre: l’àrea sota la corba entre dos límits (negativa per sota de l’eix x).",
            "Integrar é o contrario de derivar. Unha integral definida dá un número: a área baixo a curva entre dous límites (negativa por debaixo do eixe x).",
        ],
        steps: &[
            [
                "Integrate each term: x^n → x^(n + 1) ÷ (n + 1); a number k → kx.",
                "Integra cada término: x^n → x^(n + 1) ÷ (n + 1); un número k → kx.",
                "Integratu gai bakoitza: x^n → x^(n + 1) ÷ (n + 1); k zenbaki bat → kx.",
                "Integra cada terme: x^n → x^(n + 1) ÷ (n + 1); un nombre k → kx.",
                "Integra cada termo: x^n → x^(n + 1) ÷ (n + 1); un número k → kx.",
            ],
            [
                "Call the result F(x). The answer is F(upper limit) − F(lower limit).",
                "Llama F(x) al resultado. La respuesta es F(límite superior) − F(límite inferior).",
                "Deitu emaitzari F(x). Erantzuna F(goiko muga) − F(beheko muga) da.",
                "Anomena F(x) el resultat. La resposta és F(límit superior) − F(límit inferior).",
                "Chama F(x) ao resultado. A resposta é F(límite superior) − F(límite inferior).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the definite integral",
                "Calcula la integral definida",
                "Kalkulatu integral mugatua",
                "Resol la integral definida",
                "Calcula a integral definida",
            ],
            expression: "∫_0^2 (3x^2 + 1) dx = ?",
            steps: &[
                StepDef {
                    text: [
                        "3x^2 → 3x^3 ÷ 3 = x^3 and 1 → x.",
                        "3x^2 → 3x^3 ÷ 3 = x^3 y 1 → x.",
                        "3x^2 → 3x^3 ÷ 3 = x^3 eta 1 → x.",
                        "3x^2 → 3x^3 ÷ 3 = x^3 i 1 → x.",
                        "3x^2 → 3x^3 ÷ 3 = x^3 e 1 → x.",
                    ],
                    expression: Some("F(x) = x^3 + x"),
                },
                StepDef {
                    text: [
                        "Upper limit minus lower limit: the integral is 10.",
                        "Límite superior menos límite inferior: la integral vale 10.",
                        "Goiko muga ken beheko muga: integrala 10 da.",
                        "Límit superior menys límit inferior: la integral val 10.",
                        "Límite superior menos límite inferior: a integral vale 10.",
                    ],
                    expression: Some("F(2) − F(0) = (2^3 + 2) − (0^3 + 0) = 10 − 0 = 10"),
                },
            ],
            answer: "10",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check by differentiating F(x): you must get the function inside the integral back.",
            "Comprueba derivando F(x): debe salir otra vez la función de dentro de la integral.",
            "Egiaztatu F(x) deribatuz: integralaren barruko funtzioak atera behar du berriro.",
            "Comprova-ho derivant F(x): ha de tornar a sortir la funció de dins de la integral.",
            "Compróbao derivando F(x): debe saír outra vez a función de dentro da integral.",
        ]],
        mistakes: &[
            [
                "Forgetting to subtract F at the lower limit.",
                "Olvidar restar F en el límite inferior.",
                "F beheko mugan kentzea ahaztea.",
                "Oblidar restar F al límit inferior.",
                "Esquecer restar F no límite inferior.",
            ],
            [
                "Raising the power without dividing: 3x^2 → x^3, not 3x^3.",
                "Subir la potencia sin dividir: 3x^2 → x^3, no 3x^3.",
                "Berretzailea zatitu gabe igotzea: 3x^2 → x^3, ez 3x^3.",
                "Pujar la potència sense dividir: 3x^2 → x^3, no 3x^3.",
                "Subir a potencia sen dividir: 3x^2 → x^3, non 3x^3.",
            ],
        ],
    },
];

/// y = x^2 − 4x + 3 with the point (3, 0) and its tangent.
fn tangent_figure() -> Figure {
    Figure::Graph {
        x_range: [-1, 5],
        y_range: [-2, 8],
        x_step: 1,
        y_step: 2,
        poly: Some(vec![3.0, -4.0, 1.0]),
        points: vec![GraphPoint {
            x: 3.0,
            y: 0.0,
            label: Some("(3, 0)".into()),
        }],
        tangent_at: Some(3.0),
        lines: vec![],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}
