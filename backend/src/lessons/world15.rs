//! World 15 lessons (cycle 29): advanced calculus.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::Figure;

fn area_example() -> Figure {
    crate::generators::world15::lesson_area_graph()
}

pub(super) const LESSONS: &[LessonDef] = &[
    LessonDef {
        key: "product_quotient_rule",
        intro: [
            "To differentiate a product of two functions u·v, or a quotient u/v, you do not have to multiply out first: there is a rule for each.",
            "Para derivar un producto de dos funciones u·v, o un cociente u/v, no hace falta desarrollar antes: hay una regla para cada caso.",
            "Bi funtzioren u·v biderkadura bat edo u/v zatidura bat deribatzeko, ez da lehenik garatu behar: kasu bakoitzerako erregela bat dago.",
            "Per derivar un producte de dues funcions u·v, o un quocient u/v, no cal desenvolupar abans: hi ha una regla per a cada cas.",
            "Para derivar un produto de dúas funcións u·v, ou un cociente u/v, non fai falta desenvolver antes: hai unha regra para cada caso.",
        ],
        steps: &[
            [
                "Product rule: f′ = u′·v + u·v′ (derivative of the first times the second, plus the first times the derivative of the second).",
                "Regla del producto: f′ = u′·v + u·v′ (derivada de la primera por la segunda, más la primera por la derivada de la segunda).",
                "Biderkaduraren erregela: f′ = u′·v + u·v′ (lehenengoaren deribatua bider bigarrena, gehi lehenengoa bider bigarrenaren deribatua).",
                "Regla del producte: f′ = u′·v + u·v′ (derivada de la primera per la segona, més la primera per la derivada de la segona).",
                "Regra do produto: f′ = u′·v + u·v′ (derivada da primeira pola segunda, máis a primeira pola derivada da segunda).",
            ],
            [
                "Quotient rule: f′ = (u′·v − u·v′) ÷ v^2. The order on top matters, and the bottom is squared.",
                "Regla del cociente: f′ = (u′·v − u·v′) ÷ v^2. El orden del numerador importa y el denominador va al cuadrado.",
                "Zatiduraren erregela: f′ = (u′·v − u·v′) ÷ v^2. Zenbakitzailearen ordenak garrantzia du, eta izendatzailea karratura berretzen da.",
                "Regla del quocient: f′ = (u′·v − u·v′) ÷ v^2. L’ordre del numerador importa i el denominador va al quadrat.",
                "Regra do cociente: f′ = (u′·v − u·v′) ÷ v^2. A orde do numerador importa e o denominador vai ao cadrado.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Use the product rule: work out the value of the derivative.",
                "Usa la regla del producto: calcula el valor de la derivada.",
                "Erabili biderkaduraren erregela: kalkulatu deribatuaren balioa.",
                "Fes servir la regla del producte: calcula el valor de la derivada.",
                "Usa a regra do produto: calcula o valor da derivada.",
            ],
            expression: "f(x) = (2x + 1)(x − 3) → f′(2) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Name the two factors and differentiate each one.",
                        "Nombra los dos factores y deriva cada uno.",
                        "Izendatu bi biderkagaiak eta deribatu bakoitza.",
                        "Anomena els dos factors i deriva’n cadascun.",
                        "Nomea os dous factores e deriva cada un.",
                    ],
                    expression: Some("u = 2x + 1, v = x − 3; u′ = 2, v′ = 1"),
                },
                StepDef {
                    text: [
                        "Apply f′ = u′·v + u·v′.",
                        "Aplica f′ = u′·v + u·v′.",
                        "Aplikatu f′ = u′·v + u·v′.",
                        "Aplica f′ = u′·v + u·v′.",
                        "Aplica f′ = u′·v + u·v′.",
                    ],
                    expression: Some("f′(x) = 2(x − 3) + (2x + 1) × 1 = 4x − 5"),
                },
                StepDef {
                    text: [
                        "Put in x = 2.",
                        "Sustituye x = 2.",
                        "Ordeztu x = 2.",
                        "Substitueix x = 2.",
                        "Substitúe x = 2.",
                    ],
                    expression: Some("f′(2) = 2 × (−1) + 5 × 1 = 3"),
                },
            ],
            answer: "3",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check by multiplying out: (2x + 1)(x − 3) = 2x^2 − 5x − 3, whose derivative is 4x − 5 too.",
            "Comprueba desarrollando: (2x + 1)(x − 3) = 2x^2 − 5x − 3, cuya derivada también es 4x − 5.",
            "Egiaztatu garatuz: (2x + 1)(x − 3) = 2x^2 − 5x − 3, eta haren deribatua ere 4x − 5 da.",
            "Comprova-ho desenvolupant: (2x + 1)(x − 3) = 2x^2 − 5x − 3, la derivada del qual també és 4x − 5.",
            "Comproba desenvolvendo: (2x + 1)(x − 3) = 2x^2 − 5x − 3, cuxa derivada tamén é 4x − 5.",
        ]],
        mistakes: &[
            [
                "Multiplying the derivatives (u′·v′ = 2 × 1 = 2): the derivative of a product needs both terms.",
                "Multiplicar las derivadas (u′·v′ = 2 × 1 = 2): la derivada de un producto necesita los dos términos.",
                "Deribatuak biderkatzea (u′·v′ = 2 × 1 = 2): biderkadura baten deribatuak bi gaiak behar ditu.",
                "Multiplicar les derivades (u′·v′ = 2 × 1 = 2): la derivada d’un producte necessita els dos termes.",
                "Multiplicar as derivadas (u′·v′ = 2 × 1 = 2): a derivada dun produto precisa os dous termos.",
            ],
            [
                "Dividing by v instead of v^2 in the quotient rule.",
                "Dividir entre v en vez de entre v^2 en la regla del cociente.",
                "Zatiduraren erregelan v-z zatitzea v^2-z zatitu beharrean.",
                "Dividir entre v en lloc de v^2 a la regla del quocient.",
                "Dividir entre v en vez de entre v^2 na regra do cociente.",
            ],
        ],
    },
    LessonDef {
        key: "chain_rule",
        intro: [
            "A function inside another, like (3x + 1)^4 or √(2x + 1), is differentiated with the chain rule: outside first, then times the derivative of the inside.",
            "Una función dentro de otra, como (3x + 1)^4 o √(2x + 1), se deriva con la regla de la cadena: primero lo de fuera y después por la derivada de lo de dentro.",
            "Beste baten barruko funtzio bat, (3x + 1)^4 edo √(2x + 1) adibidez, katearen erregelarekin deribatzen da: lehenik kanpokoa, eta gero barrukoaren deribatuaz biderkatu.",
            "Una funció dins d’una altra, com (3x + 1)^4 o √(2x + 1), es deriva amb la regla de la cadena: primer el de fora i després per la derivada del de dins.",
            "Unha función dentro doutra, como (3x + 1)^4 ou √(2x + 1), dérivase coa regra da cadea: primeiro o de fóra e despois pola derivada do de dentro.",
        ],
        steps: &[
            [
                "A power of a bracket: (u)^n → n·(u)^(n − 1) × u′.",
                "Potencia de un paréntesis: (u)^n → n·(u)^(n − 1) × u′.",
                "Parentesi baten berretura: (u)^n → n·(u)^(n − 1) × u′.",
                "Potència d’un parèntesi: (u)^n → n·(u)^(n − 1) × u′.",
                "Potencia dunha paréntese: (u)^n → n·(u)^(n − 1) × u′.",
            ],
            [
                "A root: √u = u^(1/2), so its derivative is u′ ÷ (2√u). And e^u → e^u × u′, ln u → u′ ÷ u.",
                "Una raíz: √u = u^(1/2), así que su derivada es u′ ÷ (2√u). Y e^u → e^u × u′, ln u → u′ ÷ u.",
                "Erro bat: √u = u^(1/2); beraz, haren deribatua u′ ÷ (2√u) da. Eta e^u → e^u × u′, ln u → u′ ÷ u.",
                "Una arrel: √u = u^(1/2), així que la seva derivada és u′ ÷ (2√u). I e^u → e^u × u′, ln u → u′ ÷ u.",
                "Unha raíz: √u = u^(1/2), así que a súa derivada é u′ ÷ (2√u). E e^u → e^u × u′, ln u → u′ ÷ u.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Use the chain rule: work out the value of the derivative.",
                "Usa la regla de la cadena: calcula el valor de la derivada.",
                "Erabili katearen erregela: kalkulatu deribatuaren balioa.",
                "Fes servir la regla de la cadena: calcula el valor de la derivada.",
                "Usa a regra da cadea: calcula o valor da derivada.",
            ],
            expression: "f(x) = (3x + 1)^4 → f′(0) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Bring the 4 down, lower the power to 3 and multiply by the derivative of 3x + 1, which is 3.",
                        "Baja el 4, deja la potencia en 3 y multiplica por la derivada de 3x + 1, que es 3.",
                        "Jaitsi 4a, utzi berretura 3an eta biderkatu 3x + 1-en deribatuaz, hau da, 3az.",
                        "Baixa el 4, deixa la potència en 3 i multiplica per la derivada de 3x + 1, que és 3.",
                        "Baixa o 4, deixa a potencia en 3 e multiplica pola derivada de 3x + 1, que é 3.",
                    ],
                    expression: Some("f′(x) = 4(3x + 1)^3 × 3 = 12(3x + 1)^3"),
                },
                StepDef {
                    text: [
                        "Put in x = 0.",
                        "Sustituye x = 0.",
                        "Ordeztu x = 0.",
                        "Substitueix x = 0.",
                        "Substitúe x = 0.",
                    ],
                    expression: Some("f′(0) = 12 × 1^3 = 12"),
                },
            ],
            answer: "12",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "√(2x + 1) at x = 4: f′(4) = 2 ÷ (2 × √9) = 1/3.",
            "√(2x + 1) en x = 4: f′(4) = 2 ÷ (2 × √9) = 1/3.",
            "√(2x + 1) x = 4 puntuan: f′(4) = 2 ÷ (2 × √9) = 1/3.",
            "√(2x + 1) a x = 4: f′(4) = 2 ÷ (2 × √9) = 1/3.",
            "√(2x + 1) en x = 4: f′(4) = 2 ÷ (2 × √9) = 1/3.",
        ]],
        mistakes: &[
            [
                "Forgetting the derivative of the inside: 4(3x + 1)^3 is missing the × 3.",
                "Olvidar la derivada de lo de dentro: a 4(3x + 1)^3 le falta el × 3.",
                "Barrukoaren deribatua ahaztea: 4(3x + 1)^3 adierazpenari × 3 falta zaio.",
                "Oblidar la derivada del de dins: a 4(3x + 1)^3 li falta el × 3.",
                "Esquecer a derivada do de dentro: a 4(3x + 1)^3 fáltalle o × 3.",
            ],
            [
                "Differentiating e^(3x) like a power, 3e^(3x − 1): the exponent of e does not go down.",
                "Derivar e^(3x) como una potencia, 3e^(3x − 1): el exponente de e no baja.",
                "e^(3x) berretura bat bezala deribatzea, 3e^(3x − 1): e-ren berretzailea ez da jaisten.",
                "Derivar e^(3x) com una potència, 3e^(3x − 1): l’exponent de e no baixa.",
                "Derivar e^(3x) como unha potencia, 3e^(3x − 1): o expoñente de e non baixa.",
            ],
        ],
    },
    LessonDef {
        key: "optimisation",
        intro: [
            "Optimising means finding the largest or smallest value of a quantity. At a maximum or minimum the graph is flat, so the derivative is 0 there.",
            "Optimizar es hallar el valor más grande o más pequeño de una cantidad. En un máximo o un mínimo la gráfica es plana, así que allí la derivada vale 0.",
            "Optimizatzea kantitate baten baliorik handiena edo txikiena aurkitzea da. Maximo edo minimo batean grafikoa laua da; beraz, han deribatua 0 da.",
            "Optimitzar és trobar el valor més gran o més petit d’una quantitat. En un màxim o un mínim la gràfica és plana, així que allà la derivada val 0.",
            "Optimizar é achar o valor máis grande ou máis pequeno dunha cantidade. Nun máximo ou nun mínimo a gráfica é plana, así que alí a derivada vale 0.",
        ],
        steps: &[
            [
                "Write the quantity as a function of x and solve f′(x) = 0.",
                "Escribe la cantidad como función de x y resuelve f′(x) = 0.",
                "Idatzi kantitatea x-ren funtzio gisa eta ebatzi f′(x) = 0.",
                "Escriu la quantitat com a funció de x i resol f′(x) = 0.",
                "Escribe a cantidade como función de x e resolve f′(x) = 0.",
            ],
            [
                "Keep only solutions inside the domain. f″ < 0 means a maximum, f″ > 0 a minimum.",
                "Quédate solo con las soluciones dentro del dominio. f″ < 0 indica un máximo; f″ > 0, un mínimo.",
                "Gorde eremuaren barruko soluzioak bakarrik. f″ < 0 bada, maximoa da; f″ > 0 bada, minimoa.",
                "Queda’t només amb les solucions dins del domini. f″ < 0 indica un màxim; f″ > 0, un mínim.",
                "Quédate só coas solucións dentro do dominio. f″ < 0 indica un máximo; f″ > 0, un mínimo.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "A farmer fences a rectangular field against a long wall with 60 m of fence. The two sides at right angles to the wall are x m long. Which value of x gives the largest area?",
                "Un granjero cerca un campo rectangular junto a un muro largo con 60 m de valla. Los dos lados perpendiculares al muro miden x m. ¿Qué valor de x da el área más grande?",
                "Nekazari batek horma luze baten ondoko landa angeluzuzen bat itxi du 60 m-ko hesiarekin. Hormarekiko perpendikularrak diren bi aldeek x m dituzte. Zein x baliok ematen du azalerarik handiena?",
                "Un pagès tanca un camp rectangular al costat d’un mur llarg amb 60 m de tanca. Els dos costats perpendiculars al mur fan x m. Quin valor de x dona l’àrea més gran?",
                "Un labrego pecha un campo rectangular xunto a un muro longo con 60 m de valado. Os dous lados perpendiculares ao muro miden x m. Que valor de x dá a área máis grande?",
            ],
            expression: "A(x) = x(60 − 2x), 0 < x < 30 → x = ?",
            steps: &[
                StepDef {
                    text: [
                        "Multiply out and differentiate.",
                        "Desarrolla y deriva.",
                        "Garatu eta deribatu.",
                        "Desenvolupa i deriva.",
                        "Desenvolve e deriva.",
                    ],
                    expression: Some("A(x) = 60x − 2x^2; A′(x) = 60 − 4x"),
                },
                StepDef {
                    text: [
                        "The derivative is 0 at x = 15, inside the domain, and A″ is negative: a maximum.",
                        "La derivada vale 0 en x = 15, dentro del dominio, y A″ es negativa: un máximo.",
                        "Deribatua 0 da x = 15 puntuan, eremuaren barruan, eta A″ negatiboa da: maximoa.",
                        "La derivada val 0 a x = 15, dins del domini, i A″ és negativa: un màxim.",
                        "A derivada vale 0 en x = 15, dentro do dominio, e A″ é negativa: un máximo.",
                    ],
                    expression: Some("60 − 4x = 0 → x = 15; A″(x) = −4"),
                },
                StepDef {
                    text: [
                        "The largest area is A(15) = 450 m², with x = 15.",
                        "El área más grande es A(15) = 450 m², con x = 15.",
                        "Azalerarik handiena A(15) = 450 m² da, x = 15 denean.",
                        "L’àrea més gran és A(15) = 450 m², amb x = 15.",
                        "A área máis grande é A(15) = 450 m², con x = 15.",
                    ],
                    expression: Some("15 × (60 − 2 × 15) = 450 → x = 15"),
                },
            ],
            answer: "15",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "For an open box, one solution of V′(x) = 0 makes the sides zero or negative: it is outside the domain.",
            "En una caja sin tapa, una solución de V′(x) = 0 deja los lados en cero o negativos: está fuera del dominio.",
            "Estalkirik gabeko kutxa batean, V′(x) = 0 ekuazioaren soluzio batek aldeak zero edo negatibo uzten ditu: eremutik kanpo dago.",
            "En una capsa sense tapa, una solució de V′(x) = 0 deixa els costats a zero o negatius: és fora del domini.",
            "Nunha caixa sen tapa, unha solución de V′(x) = 0 deixa os lados en cero ou negativos: está fóra do dominio.",
        ]],
        mistakes: &[[
            "Giving x when the question asks for the largest area (or the other way round).",
            "Dar x cuando la pregunta pide el área más grande (o al revés).",
            "x ematea galderak azalerarik handiena eskatzen duenean (edo alderantziz).",
            "Donar x quan la pregunta demana l’àrea més gran (o al revés).",
            "Dar x cando a pregunta pide a área máis grande (ou ao revés).",
        ]],
    },
    LessonDef {
        key: "area_under_curve",
        intro: [
            "The definite integral gives the area between a curve and the x-axis, but parts below the axis come out negative.",
            "La integral definida da el área entre una curva y el eje x, pero las partes por debajo del eje salen negativas.",
            "Integral mugatuak kurbaren eta x ardatzaren arteko azalera ematen du, baina ardatzaren azpiko zatiak negatibo ateratzen dira.",
            "La integral definida dona l’àrea entre una corba i l’eix x, però les parts per sota de l’eix surten negatives.",
            "A integral definida dá a área entre unha curva e o eixe x, pero as partes por debaixo do eixe saen negativas.",
        ],
        steps: &[
            [
                "Find where the curve crosses the x-axis and split the interval there.",
                "Busca dónde corta la curva el eje x y divide el intervalo ahí.",
                "Bilatu non mozten duen kurbak x ardatza eta zatitu tartea han.",
                "Busca on talla la corba l’eix x i divideix l’interval allà.",
                "Busca onde corta a curva o eixe x e divide o intervalo aí.",
            ],
            [
                "Integrate each part and add their sizes (a negative part counts as positive). Between two graphs, integrate (upper − lower).",
                "Integra cada parte y suma sus valores absolutos (una parte negativa cuenta como positiva). Entre dos gráficas, integra (arriba − abajo).",
                "Integratu zati bakoitza eta batu haien balio absolutuak (zati negatibo bat positibo gisa zenbatzen da). Bi grafikoren artean, integratu (goikoa − behekoa).",
                "Integra cada part i suma’n els valors absoluts (una part negativa compta com a positiva). Entre dues gràfiques, integra (dalt − baix).",
                "Integra cada parte e suma os seus valores absolutos (unha parte negativa conta como positiva). Entre dúas gráficas, integra (arriba − abaixo).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the area between the curve and the x-axis.",
                "Halla el área entre la curva y el eje x.",
                "Aurkitu kurbaren eta x ardatzaren arteko azalera.",
                "Troba l’àrea entre la corba i l’eix x.",
                "Acha a área entre a curva e o eixe x.",
            ],
            expression: "y = x^2 − 4, 0 ≤ x ≤ 3 → A = ?",
            steps: &[
                StepDef {
                    text: [
                        "The curve crosses the axis at x = 2: below it from 0 to 2, above it from 2 to 3.",
                        "La curva corta el eje en x = 2: está por debajo de 0 a 2 y por encima de 2 a 3.",
                        "Kurbak ardatza x = 2 puntuan mozten du: azpitik dago 0tik 2ra, eta gainetik 2tik 3ra.",
                        "La corba talla l’eix a x = 2: és per sota de 0 a 2 i per sobre de 2 a 3.",
                        "A curva corta o eixe en x = 2: está por debaixo de 0 a 2 e por riba de 2 a 3.",
                    ],
                    expression: Some("F(x) = x^3/3 − 4x"),
                },
                StepDef {
                    text: [
                        "Integrate each part.",
                        "Integra cada parte.",
                        "Integratu zati bakoitza.",
                        "Integra cada part.",
                        "Integra cada parte.",
                    ],
                    expression: Some(
                        "∫_0^2 (x^2 − 4) dx = 8/3 − 8 = −16/3; ∫_2^3 (x^2 − 4) dx = (9 − 12) − (8/3 − 8) = 7/3",
                    ),
                },
                StepDef {
                    text: [
                        "Add the sizes of both parts.",
                        "Suma los valores absolutos de las dos partes.",
                        "Batu bi zatien balio absolutuak.",
                        "Suma els valors absoluts de les dues parts.",
                        "Suma os valores absolutos das dúas partes.",
                    ],
                    expression: Some("A = 16/3 + 7/3 = 23/3"),
                },
            ],
            answer: "23/3",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: Some(area_example),
        },
        tips: &[[
            "One integral from 0 to 3 gives −3: the parts above and below cancel, which is why you split.",
            "Una sola integral de 0 a 3 da −3: las partes de arriba y de abajo se anulan, por eso se divide.",
            "0tik 3rako integral bakar batek −3 ematen du: goiko eta beheko zatiak elkarren artean anulatzen dira; horregatik zatitzen da.",
            "Una sola integral de 0 a 3 dona −3: les parts de dalt i de baix s’anul·len, per això es divideix.",
            "Unha soa integral de 0 a 3 dá −3: as partes de arriba e de abaixo anúlanse, por iso se divide.",
        ]],
        mistakes: &[[
            "Giving a negative area: an area is always positive.",
            "Dar un área negativa: un área siempre es positiva.",
            "Azalera negatibo bat ematea: azalera beti da positiboa.",
            "Donar una àrea negativa: una àrea sempre és positiva.",
            "Dar unha área negativa: unha área sempre é positiva.",
        ]],
    },
    LessonDef {
        key: "differential_equations_intro",
        intro: [
            "A differential equation tells you the derivative, dy/dx, and asks for the function y. Integrating gives y up to a constant C.",
            "Una ecuación diferencial te da la derivada, dy/dx, y pide la función y. Al integrar se obtiene y salvo una constante C.",
            "Ekuazio diferentzial batek deribatua ematen dizu, dy/dx, eta y funtzioa eskatzen du. Integratzean y lortzen da, C konstante bat izan ezik.",
            "Una equació diferencial et dona la derivada, dy/dx, i demana la funció y. En integrar s’obté y llevat d’una constant C.",
            "Unha ecuación diferencial dáche a derivada, dy/dx, e pide a función y. Ao integrar obtense y salvo unha constante C.",
        ],
        steps: &[
            [
                "Integrate the right-hand side and add + C.",
                "Integra el lado derecho y suma + C.",
                "Integratu eskuineko aldea eta gehitu + C.",
                "Integra el costat dret i afegeix + C.",
                "Integra o lado dereito e engade + C.",
            ],
            [
                "Use the starting value y(x₀) = y₀ to find C. If dy/dx = ky, the change is exponential: y = y(0)·e^(kx).",
                "Usa el valor inicial y(x₀) = y₀ para hallar C. Si dy/dx = ky, el cambio es exponencial: y = y(0)·e^(kx).",
                "Erabili hasierako balioa y(x₀) = y₀ C aurkitzeko. dy/dx = ky bada, aldaketa esponentziala da: y = y(0)·e^(kx).",
                "Fes servir el valor inicial y(x₀) = y₀ per trobar C. Si dy/dx = ky, el canvi és exponencial: y = y(0)·e^(kx).",
                "Usa o valor inicial y(x₀) = y₀ para achar C. Se dy/dx = ky, o cambio é exponencial: y = y(0)·e^(kx).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Integrate to find y, use the starting value to find C, then work out the value.",
                "Integra para hallar y, usa el valor inicial para hallar C y después calcula el valor.",
                "Integratu y aurkitzeko, erabili hasierako balioa C aurkitzeko, eta kalkulatu gero balioa.",
                "Integra per trobar y, fes servir el valor inicial per trobar C i després calcula el valor.",
                "Integra para achar y, usa o valor inicial para achar C e despois calcula o valor.",
            ],
            expression: "dy/dx = 6x^2, y(0) = 5 → y(2) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Integrate: 6x^2 becomes 6x^3 ÷ 3 = 2x^3.",
                        "Integra: 6x^2 pasa a 6x^3 ÷ 3 = 2x^3.",
                        "Integratu: 6x^2 6x^3 ÷ 3 = 2x^3 bihurtzen da.",
                        "Integra: 6x^2 passa a 6x^3 ÷ 3 = 2x^3.",
                        "Integra: 6x^2 pasa a 6x^3 ÷ 3 = 2x^3.",
                    ],
                    expression: Some("y = 2x^3 + C"),
                },
                StepDef {
                    text: [
                        "At x = 0, y = 5, so C = 5.",
                        "En x = 0, y = 5, así que C = 5.",
                        "x = 0 denean, y = 5; beraz, C = 5.",
                        "A x = 0, y = 5, així que C = 5.",
                        "En x = 0, y = 5, así que C = 5.",
                    ],
                    expression: Some("y(0) = 0 + C = 5 → C = 5"),
                },
                StepDef {
                    text: [
                        "Work out y at x = 2.",
                        "Calcula y en x = 2.",
                        "Kalkulatu y x = 2 denean.",
                        "Calcula y a x = 2.",
                        "Calcula y en x = 2.",
                    ],
                    expression: Some("y(2) = 2 × 8 + 5 = 21"),
                },
            ],
            answer: "21",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check your y: differentiate 2x^3 + 5 and you get 6x^2 back.",
            "Comprueba tu y: deriva 2x^3 + 5 y vuelves a obtener 6x^2.",
            "Egiaztatu zure y: deribatu 2x^3 + 5, eta berriro 6x^2 lortuko duzu.",
            "Comprova la teva y: deriva 2x^3 + 5 i tornes a obtenir 6x^2.",
            "Comproba a túa y: deriva 2x^3 + 5 e volves obter 6x^2.",
        ]],
        mistakes: &[[
            "Leaving out + C (y(2) = 16): the starting value is there to find it.",
            "Olvidar el + C (y(2) = 16): el valor inicial sirve para hallarlo.",
            "+ C ahaztea (y(2) = 16): hasierako balioa hura aurkitzeko dago.",
            "Oblidar el + C (y(2) = 16): el valor inicial serveix per trobar-lo.",
            "Esquecer o + C (y(2) = 16): o valor inicial serve para achalo.",
        ]],
    },
];
