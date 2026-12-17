//! World 10 — trigonometry. Examples carry a triangle with angle labels (except special
//! angles).

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{labels, Figure};

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ trig_ratios_right_triangle
    LessonDef {
        key: "trig_ratios_right_triangle",
        intro: [
            "In a right triangle each acute angle has three ratios of sides: sine, cosine and tangent.",
            "En un triángulo rectángulo cada ángulo agudo tiene tres razones entre lados: seno, coseno y tangente.",
            "Triangelu zuzen batean, angelu zorrotz bakoitzak hiru arrazoi ditu aldeen artean: sinua, kosinua eta tangentea.",
            "En un triangle rectangle cada angle agut té tres raons entre costats: sinus, cosinus i tangent.",
            "Nun triángulo rectángulo cada ángulo agudo ten tres razóns entre lados: seno, coseno e tanxente.",
        ],
        steps: &[
            [
                "Name the sides from the angle θ: the hypotenuse is opposite the right angle, the opposite side faces θ, the adjacent side touches θ.",
                "Nombra los lados desde el ángulo θ: la hipotenusa está frente al ángulo recto, el lado opuesto está frente a θ y el contiguo toca θ.",
                "Izendatu aldeak θ angelutik: hipotenusa angelu zuzenaren aurrean dago, aurkako aldea θ-ren aurrean, eta ondoko aldeak θ ukitzen du.",
                "Anomena els costats des de l’angle θ: la hipotenusa és davant de l’angle recte, el costat oposat és davant de θ i l’adjacent toca θ.",
                "Nomea os lados desde o ángulo θ: a hipotenusa está fronte ao ángulo recto, o lado oposto está fronte a θ e o contiguo toca θ.",
            ],
            [
                "SOHCAHTOA: sin = opposite ÷ hypotenuse, cos = adjacent ÷ hypotenuse, tan = opposite ÷ adjacent.",
                "SOHCAHTOA: sin = opuesto ÷ hipotenusa, cos = contiguo ÷ hipotenusa, tan = opuesto ÷ contiguo.",
                "SOHCAHTOA: sin = aurkakoa ÷ hipotenusa, cos = ondokoa ÷ hipotenusa, tan = aurkakoa ÷ ondokoa.",
                "SOHCAHTOA: sin = oposat ÷ hipotenusa, cos = adjacent ÷ hipotenusa, tan = oposat ÷ adjacent.",
                "SOHCAHTOA: sin = oposto ÷ hipotenusa, cos = contiguo ÷ hipotenusa, tan = oposto ÷ contiguo.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Use the right triangle. Write the ratio as a fraction",
                "Usa el triángulo rectángulo. Escribe la razón como fracción",
                "Erabili triangelu zuzena. Idatzi arrazoia zatiki gisa",
                "Fes servir el triangle rectangle. Escriu la raó com a fracció",
                "Usa o triángulo rectángulo. Escribe a razón como fracción",
            ],
            expression: "sin θ = ?",
            steps: &[
                StepDef {
                    text: [
                        "The side opposite θ is 3 cm; the hypotenuse is 5 cm.",
                        "El lado opuesto a θ mide 3 cm; la hipotenusa, 5 cm.",
                        "θ-ren aurkako aldeak 3 cm ditu; hipotenusak, 5 cm.",
                        "El costat oposat a θ fa 3 cm; la hipotenusa, 5 cm.",
                        "O lado oposto a θ mide 3 cm; a hipotenusa, 5 cm.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "sin θ = opposite ÷ hypotenuse = 3/5.",
                        "sin θ = opuesto ÷ hipotenusa = 3/5.",
                        "sin θ = aurkakoa ÷ hipotenusa = 3/5.",
                        "sin θ = oposat ÷ hipotenusa = 3/5.",
                        "sin θ = oposto ÷ hipotenusa = 3/5.",
                    ],
                    expression: Some("sin θ = 3/5"),
                },
            ],
            answer: "3/5",
            input: Input::Fraction,
            lowest_terms: false,
            choices: None,
            figure: Some(ratio_figure),
        },
        tips: &[[
            "Find the hypotenuse first: it is always the longest side, opposite the right angle.",
            "Busca primero la hipotenusa: siempre es el lado más largo, frente al ángulo recto.",
            "Bilatu lehenik hipotenusa: beti da alderik luzeena, angelu zuzenaren aurrean.",
            "Busca primer la hipotenusa: sempre és el costat més llarg, davant de l’angle recte.",
            "Busca primeiro a hipotenusa: sempre é o lado máis longo, fronte ao ángulo recto.",
        ]],
        mistakes: &[[
            "Mixing up sin and cos: sin uses the opposite side, cos the adjacent one.",
            "Confundir sin y cos: el seno usa el lado opuesto, el coseno el contiguo.",
            "sin eta cos nahastea: sinuak aurkako aldea erabiltzen du, kosinuak ondokoa.",
            "Confondre sin i cos: el sinus fa servir el costat oposat, el cosinus l’adjacent.",
            "Confundir sin e cos: o seno usa o lado oposto, o coseno o contiguo.",
        ]],
    },
    // ------------------------------------------------------------------ find_side
    LessonDef {
        key: "find_side",
        intro: [
            "With one angle and one side of a right triangle you can find any other side.",
            "Con un ángulo y un lado de un triángulo rectángulo puedes hallar cualquier otro lado.",
            "Triangelu zuzen baten angelu bat eta alde bat jakinda, beste edozein alde aurki dezakezu.",
            "Amb un angle i un costat d’un triangle rectangle pots trobar qualsevol altre costat.",
            "Cun ángulo e un lado dun triángulo rectángulo podes achar calquera outro lado.",
        ],
        steps: &[
            [
                "Label the sides from the given angle and choose the ratio that uses the known side and x.",
                "Nombra los lados desde el ángulo dado y elige la razón que usa el lado conocido y x.",
                "Izendatu aldeak emandako angelutik eta aukeratu alde ezaguna eta x erabiltzen dituen arrazoia.",
                "Anomena els costats des de l’angle donat i tria la raó que fa servir el costat conegut i x.",
                "Nomea os lados desde o ángulo dado e escolle a razón que usa o lado coñecido e x.",
            ],
            [
                "If x is on top of the ratio, multiply: x = side × ratio. If x is below, divide: x = side ÷ ratio.",
                "Si x está arriba en la razón, multiplica: x = lado × razón. Si está abajo, divide: x = lado ÷ razón.",
                "x arrazoiaren goiko aldean badago, biderkatu: x = aldea × arrazoia. Behean badago, zatitu: x = aldea ÷ arrazoia.",
                "Si x és a dalt de la raó, multiplica: x = costat × raó. Si és a baix, divideix: x = costat ÷ raó.",
                "Se x está arriba na razón, multiplica: x = lado × razón. Se está abaixo, divide: x = lado ÷ razón.",
            ],
            [
                "Use the calculator in degrees and round to 1 decimal place at the end.",
                "Usa la calculadora en grados y redondea a 1 decimal al final.",
                "Erabili kalkulagailua gradutan eta biribildu hamartar batera amaieran.",
                "Fes servir la calculadora en graus i arrodoneix a 1 decimal al final.",
                "Usa a calculadora en graos e arredonda a 1 decimal ao final.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the side x (in cm). Round to 1 decimal place",
                "Halla el lado x (en cm). Redondea a 1 decimal",
                "Aurkitu x aldea (cm-tan). Biribildu hamartar batera",
                "Troba el costat x (en cm). Arrodoneix a 1 decimal",
                "Acha o lado x (en cm). Arredonda a 1 decimal",
            ],
            expression: "x = ?",
            steps: &[
                StepDef {
                    text: [
                        "x is opposite the 35° angle and 10 cm is the hypotenuse: use sin.",
                        "x está frente al ángulo de 35° y 10 cm es la hipotenusa: usa el seno.",
                        "x 35°-ko angeluaren aurrean dago, eta 10 cm hipotenusa da: erabili sinua.",
                        "x és davant de l’angle de 35° i 10 cm és la hipotenusa: fes servir el sinus.",
                        "x está fronte ao ángulo de 35° e 10 cm é a hipotenusa: usa o seno.",
                    ],
                    expression: Some("sin 35° ≈ 0.5736"),
                },
                StepDef {
                    text: [
                        "x is on top, so multiply: x ≈ 5.7 cm.",
                        "x está arriba, así que multiplica: x ≈ 5,7 cm.",
                        "x goian dago; beraz, biderkatu: x ≈ 5,7 cm.",
                        "x és a dalt, així que multiplica: x ≈ 5,7 cm.",
                        "x está arriba, así que multiplica: x ≈ 5,7 cm.",
                    ],
                    expression: Some("10 × sin 35° ≈ 10 × 0.5736 ≈ 5.7"),
                },
            ],
            answer: "5.7",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: Some(side_figure),
        },
        tips: &[[
            "Check that the answer makes sense: a leg is always shorter than the hypotenuse.",
            "Comprueba que la respuesta tiene sentido: un cateto siempre es más corto que la hipotenusa.",
            "Egiaztatu erantzunak zentzua duela: katetoa beti da hipotenusa baino laburragoa.",
            "Comprova que la resposta té sentit: un catet sempre és més curt que la hipotenusa.",
            "Comproba que a resposta ten sentido: un cateto sempre é máis curto ca a hipotenusa.",
        ]],
        mistakes: &[
            [
                "Calculator in radians: sin 35 then gives a completely different number. Use degrees (DEG).",
                "Calculadora en radianes: sin 35 da entonces un número muy distinto. Usa grados (DEG).",
                "Kalkulagailua radianetan: orduan sin 35-ek oso zenbaki desberdina ematen du. Erabili graduak (DEG).",
                "Calculadora en radians: sin 35 dona llavors un nombre molt diferent. Fes servir graus (DEG).",
                "Calculadora en radiáns: sin 35 dá entón un número moi distinto. Usa graos (DEG).",
            ],
            [
                "Multiplying when x is below the ratio: then you must divide.",
                "Multiplicar cuando x está abajo en la razón: entonces hay que dividir.",
                "x arrazoiaren behealdean dagoenean biderkatzea: orduan zatitu egin behar da.",
                "Multiplicar quan x és a baix de la raó: llavors cal dividir.",
                "Multiplicar cando x está abaixo na razón: entón hai que dividir.",
            ],
        ],
    },
    // ------------------------------------------------------------------ find_angle
    LessonDef {
        key: "find_angle",
        intro: [
            "With two sides of a right triangle you can find an angle using the inverse keys sin⁻¹, cos⁻¹ or tan⁻¹.",
            "Con dos lados de un triángulo rectángulo puedes hallar un ángulo con las teclas inversas sin⁻¹, cos⁻¹ o tan⁻¹.",
            "Triangelu zuzen baten bi alde jakinda, angelu bat aurki dezakezu sin⁻¹, cos⁻¹ edo tan⁻¹ alderantzizko teklekin.",
            "Amb dos costats d’un triangle rectangle pots trobar un angle amb les tecles inverses sin⁻¹, cos⁻¹ o tan⁻¹.",
            "Con dous lados dun triángulo rectángulo podes achar un ángulo coas teclas inversas sin⁻¹, cos⁻¹ ou tan⁻¹.",
        ],
        steps: &[
            [
                "Name the two known sides from the angle x and pick the ratio that uses them.",
                "Nombra los dos lados conocidos desde el ángulo x y elige la razón que los usa.",
                "Izendatu bi alde ezagunak x angelutik eta aukeratu haiek erabiltzen dituen arrazoia.",
                "Anomena els dos costats coneguts des de l’angle x i tria la raó que els fa servir.",
                "Nomea os dous lados coñecidos desde o ángulo x e escolle a razón que os usa.",
            ],
            [
                "Work out the ratio as a fraction, then use the inverse key: x = tan⁻¹(opposite ÷ adjacent), and so on.",
                "Calcula la razón como fracción y usa la tecla inversa: x = tan⁻¹(opuesto ÷ contiguo), etc.",
                "Kalkulatu arrazoia zatiki gisa, eta erabili alderantzizko tekla: x = tan⁻¹(aurkakoa ÷ ondokoa), etab.",
                "Calcula la raó com a fracció i fes servir la tecla inversa: x = tan⁻¹(oposat ÷ adjacent), etc.",
                "Calcula a razón como fracción e usa a tecla inversa: x = tan⁻¹(oposto ÷ contiguo), etc.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the angle x (in degrees). Round to 1 decimal place",
                "Halla el ángulo x (en grados). Redondea a 1 decimal",
                "Aurkitu x angelua (gradutan). Biribildu hamartar batera",
                "Troba l’angle x (en graus). Arrodoneix a 1 decimal",
                "Acha o ángulo x (en graos). Arredonda a 1 decimal",
            ],
            expression: "x = ?",
            steps: &[
                StepDef {
                    text: [
                        "From x: the opposite side is 5 cm and the adjacent side is 7 cm, so use tan.",
                        "Desde x: el lado opuesto mide 5 cm y el contiguo 7 cm, así que usa la tangente.",
                        "x-tik: aurkako aldeak 5 cm ditu eta ondokoak 7 cm; beraz, erabili tangentea.",
                        "Des de x: el costat oposat fa 5 cm i l’adjacent 7 cm, així que fes servir la tangent.",
                        "Desde x: o lado oposto mide 5 cm e o contiguo 7 cm, así que usa a tanxente.",
                    ],
                    expression: Some("tan x = 5/7"),
                },
                StepDef {
                    text: [
                        "Inverse key, in degrees: x ≈ 35.5°.",
                        "Tecla inversa, en grados: x ≈ 35,5°.",
                        "Alderantzizko tekla, gradutan: x ≈ 35,5°.",
                        "Tecla inversa, en graus: x ≈ 35,5°.",
                        "Tecla inversa, en graos: x ≈ 35,5°.",
                    ],
                    expression: Some("tan⁻¹(5/7) ≈ 35.5"),
                },
            ],
            answer: "35.5",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: Some(angle_figure),
        },
        // Cycle 37: the reminder links to the `triangle_angle_sum` lesson (`super::related`).
        tips: &[[
            "The angles of a triangle add up to 180°, so in a right triangle the two acute angles add up to 90°: use that to check.",
            "Los ángulos de un triángulo suman 180°, así que en un triángulo rectángulo los dos ángulos agudos suman 90°: úsalo para comprobar.",
            "Triangelu baten angeluen batura 180° da; beraz, triangelu zuzen batean bi angelu zorrotzen batura 90° da: erabili egiaztatzeko.",
            "Els angles d’un triangle sumen 180°, així que en un triangle rectangle els dos angles aguts sumen 90°: fes-ho servir per comprovar.",
            "Os ángulos dun triángulo suman 180°, así que nun triángulo rectángulo os dous ángulos agudos suman 90°: úsao para comprobar.",
        ]],
        mistakes: &[[
            "Mixing up the opposite and adjacent sides gives the other acute angle, 90° − x.",
            "Confundir el lado opuesto con el contiguo da el otro ángulo agudo, 90° − x.",
            "Aurkako aldea eta ondokoa nahasteak beste angelu zorrotza ematen du, 90° − x.",
            "Confondre el costat oposat amb l’adjacent dona l’altre angle agut, 90° − x.",
            "Confundir o lado oposto co contiguo dá o outro ángulo agudo, 90° − x.",
        ]],
    },
    // ------------------------------------------------------------------ special_angles
    LessonDef {
        key: "special_angles",
        intro: [
            "At 30°, 45° and 60° the ratios have exact values with square roots: learn them by heart.",
            "En 30°, 45° y 60° las razones tienen valores exactos con raíces cuadradas: apréndelos de memoria.",
            "30°, 45° eta 60°-tan arrazoiek erro karratuak dituzten balio zehatzak dituzte: ikasi buruz.",
            "A 30°, 45° i 60° les raons tenen valors exactes amb arrels quadrades: aprèn-te’ls de memòria.",
            "En 30°, 45° e 60° as razóns teñen valores exactos con raíces cadradas: apréndeos de memoria.",
        ],
        steps: &[
            [
                "sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2 (the tops go √1, √2, √3).",
                "sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2 (arriba van √1, √2, √3).",
                "sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2 (goian √1, √2, √3 doaz).",
                "sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2 (a dalt van √1, √2, √3).",
                "sin 30° = 1/2, sin 45° = √2/2, sin 60° = √3/2 (arriba van √1, √2, √3).",
            ],
            [
                "Cosine is the same list backwards: cos 30° = √3/2, cos 45° = √2/2, cos 60° = 1/2.",
                "El coseno es la misma lista al revés: cos 30° = √3/2, cos 45° = √2/2, cos 60° = 1/2.",
                "Kosinua zerrenda bera da, alderantziz: cos 30° = √3/2, cos 45° = √2/2, cos 60° = 1/2.",
                "El cosinus és la mateixa llista al revés: cos 30° = √3/2, cos 45° = √2/2, cos 60° = 1/2.",
                "O coseno é a mesma lista ao revés: cos 30° = √3/2, cos 45° = √2/2, cos 60° = 1/2.",
            ],
            [
                "The tangent is sin ÷ cos: tan 30° = √3/3, tan 45° = 1, tan 60° = √3.",
                "La tangente es sin ÷ cos: tan 30° = √3/3, tan 45° = 1, tan 60° = √3.",
                "Tangentea sin ÷ cos da: tan 30° = √3/3, tan 45° = 1, tan 60° = √3.",
                "La tangent és sin ÷ cos: tan 30° = √3/3, tan 45° = 1, tan 60° = √3.",
                "A tanxente é sin ÷ cos: tan 30° = √3/3, tan 45° = 1, tan 60° = √3.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Choose the exact value",
                "Elige el valor exacto",
                "Aukeratu balio zehatza",
                "Tria el valor exacte",
                "Escolle o valor exacto",
            ],
            expression: "sin 60° = ?",
            steps: &[
                StepDef {
                    text: [
                        "In the list √1/2, √2/2, √3/2 for 30°, 45°, 60°, the third one belongs to 60°.",
                        "En la lista √1/2, √2/2, √3/2 para 30°, 45°, 60°, el tercero es el de 60°.",
                        "30°, 45°, 60° angeluen √1/2, √2/2, √3/2 zerrendan, hirugarrena 60°-rena da.",
                        "A la llista √1/2, √2/2, √3/2 per a 30°, 45°, 60°, el tercer és el de 60°.",
                        "Na lista √1/2, √2/2, √3/2 para 30°, 45°, 60°, o terceiro é o de 60°.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "So sin 60° = √3/2 (about 0.866).",
                        "Así que sin 60° = √3/2 (unos 0,866).",
                        "Beraz, sin 60° = √3/2 (0,866 inguru).",
                        "Així que sin 60° = √3/2 (uns 0,866).",
                        "Así que sin 60° = √3/2 (uns 0,866).",
                    ],
                    expression: Some("sin 60° = √3/2 ≈ 0.866"),
                },
            ],
            answer: "√3/2",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(&["√3/2", "1/2", "√2/2", "√3"]),
            figure: None,
        },
        tips: &[[
            "Draw half a square (45°) or half an equilateral triangle (30° and 60°) to rebuild the values.",
            "Dibuja medio cuadrado (45°) o medio triángulo equilátero (30° y 60°) para reconstruir los valores.",
            "Marraztu karratu erdi bat (45°) edo triangelu aldeberdin erdi bat (30° eta 60°) balioak berreraikitzeko.",
            "Dibuixa mig quadrat (45°) o mig triangle equilàter (30° i 60°) per reconstruir els valors.",
            "Debuxa medio cadrado (45°) ou medio triángulo equilátero (30° e 60°) para reconstruír os valores.",
        ]],
        mistakes: &[[
            "Swapping sin and cos: sin 60° = √3/2 but cos 60° = 1/2.",
            "Intercambiar sin y cos: sin 60° = √3/2, pero cos 60° = 1/2.",
            "sin eta cos trukatzea: sin 60° = √3/2 da, baina cos 60° = 1/2.",
            "Intercanviar sin i cos: sin 60° = √3/2, però cos 60° = 1/2.",
            "Intercambiar sin e cos: sin 60° = √3/2, pero cos 60° = 1/2.",
        ]],
    },
    // ------------------------------------------------------------------ sine_cosine_rule
    LessonDef {
        key: "sine_cosine_rule",
        intro: [
            "In any triangle (not only right ones) the sine rule and the cosine rule link sides and angles. Side a is opposite angle A.",
            "En cualquier triángulo (no solo rectángulo) los teoremas del seno y del coseno relacionan lados y ángulos. El lado a está frente al ángulo A.",
            "Edozein triangelutan (ez bakarrik zuzenetan) sinuaren eta kosinuaren teoremek aldeak eta angeluak lotzen dituzte. a aldea A angeluaren aurrean dago.",
            "En qualsevol triangle (no només rectangle) els teoremes del sinus i del cosinus relacionen costats i angles. El costat a és davant de l’angle A.",
            "En calquera triángulo (non só rectángulo) os teoremas do seno e do coseno relacionan lados e ángulos. O lado a está fronte ao ángulo A.",
        ],
        steps: &[
            [
                "Sine rule, when you know an angle and its opposite side: a ÷ sin A = b ÷ sin B = c ÷ sin C.",
                "Teorema del seno, si conoces un ángulo y su lado opuesto: a ÷ sin A = b ÷ sin B = c ÷ sin C.",
                "Sinuaren teorema, angelu bat eta haren aurkako aldea ezagutzen badituzu: a ÷ sin A = b ÷ sin B = c ÷ sin C.",
                "Teorema del sinus, si coneixes un angle i el costat oposat: a ÷ sin A = b ÷ sin B = c ÷ sin C.",
                "Teorema do seno, se coñeces un ángulo e o seu lado oposto: a ÷ sin A = b ÷ sin B = c ÷ sin C.",
            ],
            [
                "Cosine rule, with two sides and the angle between them (or three sides): a^2 = b^2 + c^2 − 2bc·cos A.",
                "Teorema del coseno, con dos lados y el ángulo que forman (o con tres lados): a^2 = b^2 + c^2 − 2bc·cos A.",
                "Kosinuaren teorema, bi alde eta haien arteko angelua (edo hiru alde) ezagututa: a^2 = b^2 + c^2 − 2bc·cos A.",
                "Teorema del cosinus, amb dos costats i l’angle que formen (o amb tres costats): a^2 = b^2 + c^2 − 2bc·cos A.",
                "Teorema do coseno, con dous lados e o ángulo que forman (ou con tres lados): a^2 = b^2 + c^2 − 2bc·cos A.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the side x (in cm). Round to 1 decimal place",
                "Halla el lado x (en cm). Redondea a 1 decimal",
                "Aurkitu x aldea (cm-tan). Biribildu hamartar batera",
                "Troba el costat x (en cm). Arrodoneix a 1 decimal",
                "Acha o lado x (en cm). Arredonda a 1 decimal",
            ],
            expression: "x = ?",
            steps: &[
                StepDef {
                    text: [
                        "Two sides, 5 cm and 7 cm, and the 60° angle between them: use the cosine rule.",
                        "Dos lados, 5 cm y 7 cm, y el ángulo de 60° que forman: usa el teorema del coseno.",
                        "Bi alde, 5 cm eta 7 cm, eta haien arteko 60°-ko angelua: erabili kosinuaren teorema.",
                        "Dos costats, 5 cm i 7 cm, i l’angle de 60° que formen: fes servir el teorema del cosinus.",
                        "Dous lados, 5 cm e 7 cm, e o ángulo de 60° que forman: usa o teorema do coseno.",
                    ],
                    expression: Some("5^2 + 7^2 − 2 × 5 × 7 × cos 60° = 25 + 49 − 35 = 39"),
                },
                StepDef {
                    text: [
                        "Take the square root: x ≈ 6.2 cm.",
                        "Haz la raíz cuadrada: x ≈ 6,2 cm.",
                        "Atera erro karratua: x ≈ 6,2 cm.",
                        "Fes l’arrel quadrada: x ≈ 6,2 cm.",
                        "Fai a raíz cadrada: x ≈ 6,2 cm.",
                    ],
                    expression: Some("√39 ≈ 6.2"),
                },
            ],
            answer: "6.2",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: Some(cosine_figure),
        },
        tips: &[[
            "Pick the rule by what you know: a matching pair (angle + opposite side) → sine rule; otherwise → cosine rule.",
            "Elige el teorema según los datos: una pareja (ángulo + lado opuesto) → seno; si no → coseno.",
            "Aukeratu teorema datuen arabera: bikote bat (angelua + aurkako aldea) → sinua; bestela → kosinua.",
            "Tria el teorema segons les dades: una parella (angle + costat oposat) → sinus; si no → cosinus.",
            "Escolle o teorema segundo os datos: unha parella (ángulo + lado oposto) → seno; se non → coseno.",
        ]],
        mistakes: &[
            [
                "Writing + 2bc·cos A: the cosine rule has a minus.",
                "Escribir + 2bc·cos A: el teorema del coseno lleva un menos.",
                "+ 2bc·cos A idaztea: kosinuaren teoremak minus bat du.",
                "Escriure + 2bc·cos A: el teorema del cosinus porta un menys.",
                "Escribir + 2bc·cos A: o teorema do coseno leva un menos.",
            ],
            [
                "Stopping at x^2 = 39: take the square root at the end.",
                "Quedarse en x^2 = 39: al final hay que hacer la raíz cuadrada.",
                "x^2 = 39 urratsean gelditzea: amaieran erro karratua atera behar da.",
                "Quedar-se a x^2 = 39: al final cal fer l’arrel quadrada.",
                "Quedar en x^2 = 39: ao final hai que facer a raíz cadrada.",
            ],
        ],
    },
];

/// 3-4-5 triangle, right angle at B, θ at A.
fn ratio_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0]],
        right_angle: Some("B".into()),
        height: false,
        highlight: None,
        labels: labels([
            ("AB", "4 cm".into()),
            ("BC", "3 cm".into()),
            ("CA", "5 cm".into()),
        ]),
        angles: labels([("A", "θ".into())]),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

/// Hypotenuse 10 cm, 35° at A, x opposite.
fn side_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [8.19, 0.0], [8.19, 5.74]],
        right_angle: Some("B".into()),
        height: false,
        highlight: None,
        labels: labels([("CA", "10 cm".into()), ("BC", "x".into())]),
        angles: labels([("A", "35°".into())]),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

/// Opposite 5 cm, adjacent 7 cm, angle x at A.
fn angle_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [7.0, 0.0], [7.0, 5.0]],
        right_angle: Some("B".into()),
        height: false,
        highlight: None,
        labels: labels([("AB", "7 cm".into()), ("BC", "5 cm".into())]),
        angles: labels([("A", "x".into())]),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

/// b = 5, c = 7, A = 60°: a = √39.
fn cosine_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [7.0, 0.0], [2.5, 4.33]],
        right_angle: None,
        height: false,
        highlight: None,
        labels: labels([
            ("CA", "5 cm".into()),
            ("AB", "7 cm".into()),
            ("BC", "x".into()),
        ]),
        angles: labels([("A", "60°".into())]),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}
