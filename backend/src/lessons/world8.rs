//! World 8 — geometry. Every example has a figure.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{labels, AngleKind, Figure, Highlight};

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ perimeter
    LessonDef {
        key: "perimeter",
        intro: [
            "The perimeter is the total length around a shape: go all the way round and add every side.",
            "El perímetro es la longitud total del contorno de una figura: recórrela entera y suma todos los lados.",
            "Perimetroa irudi baten inguru osoaren luzera da: egin bira osoa eta batu alde guztiak.",
            "El perímetre és la longitud total del contorn d’una figura: recorre-la sencera i suma tots els costats.",
            "O perímetro é a lonxitude total do contorno dunha figura: percórrea enteira e suma todos os lados.",
        ],
        steps: &[
            [
                "Rectangle: two lengths and two widths, P = 2 × (length + width). Square: P = 4 × side.",
                "Rectángulo: dos largos y dos anchos, P = 2 × (largo + ancho). Cuadrado: P = 4 × lado.",
                "Laukizuzena: bi luzera eta bi zabalera, P = 2 × (luzera + zabalera). Karratua: P = 4 × aldea.",
                "Rectangle: dues llargades i dues amplades, P = 2 × (llargada + amplada). Quadrat: P = 4 × costat.",
                "Rectángulo: dous longos e dous anchos, P = 2 × (longo + ancho). Cadrado: P = 4 × lado.",
            ],
            [
                "Triangle or any other shape: add every side.",
                "Triángulo o cualquier otra figura: suma todos los lados.",
                "Triangelua edo beste edozein irudi: batu alde guztiak.",
                "Triangle o qualsevol altra figura: suma tots els costats.",
                "Triángulo ou calquera outra figura: suma todos os lados.",
            ],
            [
                "L-shapes: first find the sides without a number (big side minus small side), then add all six.",
                "Figuras en L: halla primero los lados sin número (lado grande menos lado pequeño) y luego suma los seis.",
                "L itxurako irudiak: aurkitu lehenik zenbakirik gabeko aldeak (alde handia ken alde txikia), eta gero batu seiak.",
                "Figures en L: troba primer els costats sense nombre (costat gran menys costat petit) i després suma’ls tots sis.",
                "Figuras en L: acha primeiro os lados sen número (lado grande menos lado pequeno) e despois suma os seis.",
            ],
            [
                "All sides must be in the same unit: 1 m = 100 cm.",
                "Todos los lados deben estar en la misma unidad: 1 m = 100 cm.",
                "Alde guztiek unitate berean egon behar dute: 1 m = 100 cm.",
                "Tots els costats han d’estar en la mateixa unitat: 1 m = 100 cm.",
                "Todos os lados deben estar na mesma unidade: 1 m = 100 cm.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the perimeter of the rectangle? (in cm)",
                "¿Cuál es el perímetro del rectángulo? (en cm)",
                "Zein da laukizuzenaren perimetroa? (cm-tan)",
                "Quin és el perímetre del rectangle? (en cm)",
                "Cal é o perímetro do rectángulo? (en cm)",
            ],
            expression: "P = ?",
            steps: &[
                StepDef {
                    text: [
                        "The rectangle has two sides of 8 cm and two sides of 5 cm.",
                        "El rectángulo tiene dos lados de 8 cm y dos lados de 5 cm.",
                        "Laukizuzenak 8 cm-ko bi alde eta 5 cm-ko beste bi ditu.",
                        "El rectangle té dos costats de 8 cm i dos costats de 5 cm.",
                        "O rectángulo ten dous lados de 8 cm e dous lados de 5 cm.",
                    ],
                    expression: Some("8 + 5 + 8 + 5"),
                },
                StepDef {
                    text: [
                        "Add them, or use P = 2 × (8 + 5).",
                        "Súmalos o usa P = 2 × (8 + 5).",
                        "Batu, edo erabili P = 2 × (8 + 5).",
                        "Suma’ls o fes servir P = 2 × (8 + 5).",
                        "Súmaos ou usa P = 2 × (8 + 5).",
                    ],
                    expression: Some("P = 2 × (8 + 5) = 2 × 13 = 26"),
                },
                StepDef {
                    text: [
                        "The perimeter is 26 cm.",
                        "El perímetro mide 26 cm.",
                        "Perimetroak 26 cm neurtzen ditu.",
                        "El perímetre fa 26 cm.",
                        "O perímetro mide 26 cm.",
                    ],
                    expression: None,
                },
            ],
            answer: "26",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(perimeter_figure),
        },
        tips: &[
            [
                "Mark a corner and go round the shape once, ticking off each side as you add it.",
                "Marca una esquina y da una vuelta a la figura tachando cada lado al sumarlo.",
                "Markatu izkina bat eta egin bira bat irudiari, alde bakoitza batzean markatuz.",
                "Marca una cantonada i fes una volta a la figura marcant cada costat quan el sumes.",
                "Marca unha esquina e dálle unha volta á figura marcando cada lado ao sumalo.",
            ],
        ],
        mistakes: &[
            [
                "Multiplying length × width: that is the area, not the perimeter.",
                "Multiplicar largo × ancho: eso es el área, no el perímetro.",
                "Luzera × zabalera biderkatzea: hori azalera da, ez perimetroa.",
                "Multiplicar llargada × amplada: això és l’àrea, no el perímetre.",
                "Multiplicar longo × ancho: iso é a área, non o perímetro.",
            ],
            [
                "Adding only the two numbers you see: a rectangle has four sides.",
                "Sumar solo los dos números que ves: un rectángulo tiene cuatro lados.",
                "Ikusten dituzun bi zenbakiak bakarrik batzea: laukizuzenak lau alde ditu.",
                "Sumar només els dos nombres que veus: un rectangle té quatre costats.",
                "Sumar só os dous números que ves: un rectángulo ten catro lados.",
            ],
        ],
    },
    // ------------------------------------------------------------------ area_rect_triangle
    LessonDef {
        key: "area_rect_triangle",
        intro: [
            "Area measures the inside of a shape, in square units (cm²).",
            "El área mide el interior de una figura, en unidades cuadradas (cm²).",
            "Azalerak irudi baten barrualdea neurtzen du, unitate karratutan (cm²).",
            "L’àrea mesura l’interior d’una figura, en unitats quadrades (cm²).",
            "A área mide o interior dunha figura, en unidades cadradas (cm²).",
        ],
        steps: &[
            [
                "Rectangle: A = length × width. Square: A = side × side.",
                "Rectángulo: A = largo × ancho. Cuadrado: A = lado × lado.",
                "Laukizuzena: A = luzera × zabalera. Karratua: A = aldea × aldea.",
                "Rectangle: A = llargada × amplada. Quadrat: A = costat × costat.",
                "Rectángulo: A = longo × ancho. Cadrado: A = lado × lado.",
            ],
            [
                "Triangle: A = base × height ÷ 2. The height meets the base at a right angle.",
                "Triángulo: A = base × altura ÷ 2. La altura forma un ángulo recto con la base.",
                "Triangelua: A = oinarria × altuera ÷ 2. Altuerak angelu zuzena osatzen du oinarriarekin.",
                "Triangle: A = base × altura ÷ 2. L’altura forma un angle recte amb la base.",
                "Triángulo: A = base × altura ÷ 2. A altura forma un ángulo recto coa base.",
            ],
            [
                "L-shape: the big rectangle minus the missing corner.",
                "Figura en L: el rectángulo grande menos la esquina que falta.",
                "L itxurako irudia: laukizuzen handia ken falta den izkina.",
                "Figura en L: el rectangle gran menys la cantonada que falta.",
                "Figura en L: o rectángulo grande menos a esquina que falta.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the area of the triangle? (in cm²)",
                "¿Cuál es el área del triángulo? (en cm²)",
                "Zein da triangeluaren azalera? (cm²-tan)",
                "Quina és l’àrea del triangle? (en cm²)",
                "Cal é a área do triángulo? (en cm²)",
            ],
            expression: "A = ?",
            steps: &[
                StepDef {
                    text: [
                        "The base is 12 cm and the height (the dashed line) is 6 cm. The 10 cm side is slanted: it is not the height.",
                        "La base mide 12 cm y la altura (la línea discontinua), 6 cm. El lado de 10 cm está inclinado: no es la altura.",
                        "Oinarriak 12 cm neurtzen ditu, eta altuerak (marra etenak) 6 cm. 10 cm-ko aldea etzana da: ez da altuera.",
                        "La base fa 12 cm i l’altura (la línia discontínua), 6 cm. El costat de 10 cm és inclinat: no és l’altura.",
                        "A base mide 12 cm e a altura (a liña descontinua), 6 cm. O lado de 10 cm está inclinado: non é a altura.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Multiply base × height.",
                        "Multiplica la base por la altura.",
                        "Biderkatu oinarria eta altuera.",
                        "Fes base per altura.",
                        "Multiplica a base pola altura.",
                    ],
                    expression: Some("12 × 6 = 72"),
                },
                StepDef {
                    text: [
                        "Halve it: the triangle is half of the rectangle.",
                        "Divídelo entre 2: el triángulo es la mitad del rectángulo.",
                        "Zatitu 2z: triangelua laukizuzenaren erdia da.",
                        "Divideix-ho entre 2: el triangle és la meitat del rectangle.",
                        "Divídeo entre 2: o triángulo é a metade do rectángulo.",
                    ],
                    expression: Some("A = 72 ÷ 2 = 36"),
                },
            ],
            answer: "36",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(area_figure),
        },
        tips: &[
            [
                "Area units are squared: cm × cm = cm².",
                "Las unidades de área van al cuadrado: cm × cm = cm².",
                "Azalera-unitateak karratuan daude: cm × cm = cm².",
                "Les unitats d’àrea van al quadrat: cm × cm = cm².",
                "As unidades de área van ao cadrado: cm × cm = cm².",
            ],
        ],
        mistakes: &[
            [
                "Forgetting to divide by 2 for a triangle.",
                "Olvidar dividir entre 2 en un triángulo.",
                "Triangelu batean 2z zatitzea ahaztea.",
                "Oblidar dividir entre 2 en un triangle.",
                "Esquecer dividir entre 2 nun triángulo.",
            ],
            [
                "Using the slanted side instead of the height.",
                "Usar el lado inclinado en lugar de la altura.",
                "Altueraren ordez alde etzana erabiltzea.",
                "Fer servir el costat inclinat en lloc de l’altura.",
                "Usar o lado inclinado no lugar da altura.",
            ],
        ],
    },
    // ------------------------------------------------------------------ area_circle_circumference
    LessonDef {
        key: "area_circle_circumference",
        intro: [
            "Every circle has a centre, a radius r (centre to edge) and a diameter d = 2 × r (edge to edge through the centre). The number π ≈ 3.14 links them to the length around and to the area.",
            "Todo círculo tiene un centro, un radio r (del centro al borde) y un diámetro d = 2 × r (de borde a borde pasando por el centro). El número π ≈ 3,14 los relaciona con la longitud y con el área.",
            "Zirkulu orok zentro bat, erradio bat r (zentrotik ertzera) eta diametro bat d = 2 × r (ertzetik ertzera, zentrotik igarota) ditu. π ≈ 3,14 zenbakiak luzerarekin eta azalerarekin lotzen ditu.",
            "Tot cercle té un centre, un radi r (del centre a la vora) i un diàmetre d = 2 × r (de vora a vora passant pel centre). El nombre π ≈ 3,14 els relaciona amb la longitud i amb l’àrea.",
            "Todo círculo ten un centro, un raio r (do centro ao bordo) e un diámetro d = 2 × r (de bordo a bordo pasando polo centro). O número π ≈ 3,14 relaciónaos coa lonxitude e coa área.",
        ],
        steps: &[
            [
                "Circumference (the length around): C = 2 × π × r = π × d.",
                "Longitud de la circunferencia: C = 2 × π × r = π × d.",
                "Zirkunferentziaren luzera: C = 2 × π × r = π × d.",
                "Longitud de la circumferència: C = 2 × π × r = π × d.",
                "Lonxitude da circunferencia: C = 2 × π × r = π × d.",
            ],
            [
                "Area (the inside): A = π × r × r = π × r^2.",
                "Área (el interior): A = π × r × r = π × r^2.",
                "Azalera (barrualdea): A = π × r × r = π × r^2.",
                "Àrea (l’interior): A = π × r × r = π × r^2.",
                "Área (o interior): A = π × r × r = π × r^2.",
            ],
            [
                "If you are given the diameter, halve it first to get the radius.",
                "Si te dan el diámetro, divídelo entre 2 para obtener el radio.",
                "Diametroa ematen badizute, zatitu 2z erradioa lortzeko.",
                "Si et donen el diàmetre, divideix-lo entre 2 per obtenir el radi.",
                "Se che dan o diámetro, divídeo entre 2 para obter o raio.",
            ],
            [
                "Use π ≈ 3.14 and round to 1 decimal place: 50.24 → 50.2.",
                "Usa π ≈ 3,14 y redondea a 1 decimal: 50,24 → 50,2.",
                "Erabili π ≈ 3,14 eta biribildu hamartar batera: 50,24 → 50,2.",
                "Fes servir π ≈ 3,14 i arrodoneix a 1 decimal: 50,24 → 50,2.",
                "Usa π ≈ 3,14 e arredonda a 1 decimal: 50,24 → 50,2.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the area of the circle. Use π ≈ 3.14 and round to 1 decimal place. (in cm²)",
                "Halla el área del círculo. Usa π ≈ 3,14 y redondea a 1 decimal. (en cm²)",
                "Kalkulatu zirkuluaren azalera. Erabili π ≈ 3,14 eta biribildu hamartar batera. (cm²-tan)",
                "Calcula l’àrea del cercle. Fes servir π ≈ 3,14 i arrodoneix a 1 decimal. (en cm²)",
                "Calcula a área do círculo. Usa π ≈ 3,14 e arredonda a 1 decimal. (en cm²)",
            ],
            expression: "A = ?",
            steps: &[
                StepDef {
                    text: [
                        "The radius is 4 cm. Square it: r × r.",
                        "El radio mide 4 cm. Elévalo al cuadrado: r × r.",
                        "Erradioak 4 cm neurtzen ditu. Egin haren karratua: r × r.",
                        "El radi fa 4 cm. Eleva’l al quadrat: r × r.",
                        "O raio mide 4 cm. Elévao ao cadrado: r × r.",
                    ],
                    expression: Some("4^2 = 4 × 4 = 16"),
                },
                StepDef {
                    text: [
                        "Multiply by π ≈ 3.14.",
                        "Multiplica por π ≈ 3,14.",
                        "Biderkatu π ≈ 3,14 zenbakiaz.",
                        "Multiplica per π ≈ 3,14.",
                        "Multiplica por π ≈ 3,14.",
                    ],
                    expression: Some("A ≈ 3.14 × 16 = 50.24"),
                },
                StepDef {
                    text: [
                        "Round to 1 decimal place: the area is about 50.2 cm².",
                        "Redondea a 1 decimal: el área mide unos 50,2 cm².",
                        "Biribildu hamartar batera: azalera 50,2 cm² ingurukoa da.",
                        "Arrodoneix a 1 decimal: l’àrea fa uns 50,2 cm².",
                        "Arredonda a 1 decimal: a área mide uns 50,2 cm².",
                    ],
                    expression: Some("50.24 ≈ 50.2"),
                },
            ],
            answer: "50.2",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: Some(circle_figure),
        },
        tips: &[
            [
                "“In terms of π” means keeping π as a symbol: A = 16π.",
                "«En función de π» significa dejar π como símbolo: A = 16π.",
                "«π-ren bidez adierazita» esan nahi du π ikur gisa uztea: A = 16π.",
                "«En funció de π» vol dir deixar π com a símbol: A = 16π.",
                "«En función de π» significa deixar π como símbolo: A = 16π.",
            ],
        ],
        mistakes: &[
            [
                "Using the diameter as if it were the radius: the area comes out 4 times too big.",
                "Usar el diámetro como si fuera el radio: el área sale 4 veces mayor.",
                "Diametroa erradioa balitz bezala erabiltzea: azalera 4 aldiz handiagoa ateratzen da.",
                "Fer servir el diàmetre com si fos el radi: l’àrea surt 4 vegades més gran.",
                "Usar o diámetro coma se fose o raio: a área sae 4 veces maior.",
            ],
            [
                "Mixing up the formulas: 2 × π × r is the length around, π × r^2 is the area.",
                "Confundir las fórmulas: 2 × π × r es la longitud, π × r^2 es el área.",
                "Formulak nahastea: 2 × π × r luzera da, eta π × r^2 azalera.",
                "Confondre les fórmules: 2 × π × r és la longitud, π × r^2 és l’àrea.",
                "Confundir as fórmulas: 2 × π × r é a lonxitude, π × r^2 é a área.",
            ],
        ],
    },
    // ------------------------------------------------------------------ angles
    LessonDef {
        key: "angles",
        intro: [
            "Some angle totals never change: 180° on a straight line, 360° around a point and 180° inside a triangle.",
            "Algunas sumas de ángulos nunca cambian: 180° sobre una recta, 360° alrededor de un punto y 180° dentro de un triángulo.",
            "Angelu-batura batzuk ez dira inoiz aldatzen: 180° zuzen batean, 360° puntu baten inguruan eta 180° triangelu batean.",
            "Algunes sumes d’angles no canvien mai: 180° sobre una recta, 360° al voltant d’un punt i 180° dins d’un triangle.",
            "Algunhas sumas de ángulos nunca cambian: 180° sobre unha recta, 360° arredor dun punto e 180° dentro dun triángulo.",
        ],
        steps: &[
            [
                "Decide which rule fits the picture: straight line, point, triangle or crossing lines.",
                "Decide qué regla encaja con el dibujo: recta, punto, triángulo o rectas que se cortan.",
                "Erabaki zein arau datorren bat irudiarekin: zuzena, puntua, triangelua edo ebakitzen diren zuzenak.",
                "Decideix quina regla encaixa amb el dibuix: recta, punt, triangle o rectes que es tallen.",
                "Decide que regra encaixa co debuxo: recta, punto, triángulo ou rectas que se cortan.",
            ],
            [
                "Subtract the known angles from the total: x = total − known angles.",
                "Resta los ángulos conocidos del total: x = total − ángulos conocidos.",
                "Kendu angelu ezagunak guztizkotik: x = guztizkoa − angelu ezagunak.",
                "Resta els angles coneguts del total: x = total − angles coneguts.",
                "Resta os ángulos coñecidos do total: x = total − ángulos coñecidos.",
            ],
            [
                "Crossing lines: vertically opposite angles are equal; neighbouring angles add up to 180°.",
                "Rectas que se cortan: los ángulos opuestos por el vértice son iguales y los contiguos suman 180°.",
                "Ebakitzen diren zuzenak: erpinez aurkako angeluak berdinak dira, eta auzokideek 180° batzen dute.",
                "Rectes que es tallen: els angles oposats pel vèrtex són iguals i els contigus sumen 180°.",
                "Rectas que se cortan: os ángulos opostos polo vértice son iguais e os contiguos suman 180°.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the size of angle x? (in degrees)",
                "¿Cuánto mide el ángulo x? (en grados)",
                "Zenbat neurtzen du x angeluak? (gradutan)",
                "Quant mesura l’angle x? (en graus)",
                "Canto mide o ángulo x? (en graos)",
            ],
            expression: "x = ?",
            steps: &[
                StepDef {
                    text: [
                        "x and 130° sit side by side on a straight line, so together they make 180°.",
                        "x y 130° están uno junto al otro sobre una recta, así que juntos suman 180°.",
                        "x eta 130° elkarren ondoan daude zuzen batean; beraz, biek batera 180° egiten dute.",
                        "x i 130° són l’un al costat de l’altre sobre una recta; per tant, junts sumen 180°.",
                        "x e 130° están un xunto ao outro sobre unha recta; polo tanto, xuntos suman 180°.",
                    ],
                    expression: Some("x + 130 = 180"),
                },
                StepDef {
                    text: [
                        "Subtract: x = 180° − 130° = 50°.",
                        "Resta: x = 180° − 130° = 50°.",
                        "Kendu: x = 180° − 130° = 50°.",
                        "Resta: x = 180° − 130° = 50°.",
                        "Resta: x = 180° − 130° = 50°.",
                    ],
                    expression: Some("x = 180 − 130 = 50"),
                },
            ],
            answer: "50",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(angles_figure),
        },
        tips: &[
            [
                "Check: all the angles together must make the total (50° + 130° = 180°).",
                "Comprueba: todos los ángulos juntos deben dar el total (50° + 130° = 180°).",
                "Egiaztatu: angelu guztiek batera guztizkoa eman behar dute (50° + 130° = 180°).",
                "Comprova: tots els angles junts han de donar el total (50° + 130° = 180°).",
                "Comproba: todos os ángulos xuntos deben dar o total (50° + 130° = 180°).",
            ],
        ],
        mistakes: &[
            [
                "Using 360° for a straight line or a triangle: those make 180°.",
                "Usar 360° en una recta o en un triángulo: ahí la suma es 180°.",
                "Zuzen batean edo triangelu batean 360° erabiltzea: horietan batura 180° da.",
                "Fer servir 360° en una recta o en un triangle: allà la suma és 180°.",
                "Usar 360° nunha recta ou nun triángulo: aí a suma é 180°.",
            ],
            [
                "Mixing up opposite and neighbouring angles where two lines cross.",
                "Confundir ángulos opuestos y contiguos cuando dos rectas se cortan.",
                "Bi zuzen ebakitzen direnean, aurkako angeluak eta auzokideak nahastea.",
                "Confondre angles oposats i contigus quan dues rectes es tallen.",
                "Confundir ángulos opostos e contiguos cando dúas rectas se cortan.",
            ],
        ],
    },
    // ------------------------------------------------------------------ triangle_angle_sum
    // Cycle 37 (suggestion #12): inserted right after `angles`.
    LessonDef {
        key: "triangle_angle_sum",
        intro: [
            "The three angles of every triangle add up to 180°, whatever its shape or size.",
            "Los tres ángulos de cualquier triángulo suman 180°, sea cual sea su forma o su tamaño.",
            "Edozein triangeluren hiru angeluen batura 180° da, edozein dela haren forma edo tamaina.",
            "Els tres angles de qualsevol triangle sumen 180°, sigui quina sigui la seva forma o mida.",
            "Os tres ángulos de calquera triángulo suman 180°, sexa cal sexa a súa forma ou o seu tamaño.",
        ],
        steps: &[
            [
                "Why 180°? Tear off the three corners of a paper triangle and put them side by side: together they make a straight line, and a straight line is 180°.",
                "¿Por qué 180°? Corta las tres esquinas de un triángulo de papel y ponlas una junto a otra: juntas forman una línea recta, y una recta mide 180°.",
                "Zergatik 180°? Moztu paperezko triangelu baten hiru izkinak eta jarri elkarren ondoan: batera lerro zuzen bat osatzen dute, eta zuzen batek 180° neurtzen du.",
                "Per què 180°? Retalla les tres puntes d’un triangle de paper i posa-les l’una al costat de l’altra: juntes formen una línia recta, i una recta fa 180°.",
                "Por que 180°? Corta as tres esquinas dun triángulo de papel e ponas unha xunto á outra: xuntas forman unha liña recta, e unha recta mide 180°.",
            ],
            [
                "A missing angle: add the two known angles and subtract the result from 180°.",
                "Un ángulo que falta: suma los dos ángulos conocidos y resta el resultado de 180°.",
                "Falta den angelua: batu ezagutzen diren bi angeluak eta kendu emaitza 180°-ri.",
                "Un angle que falta: suma els dos angles coneguts i resta el resultat de 180°.",
                "Un ángulo que falta: suma os dous ángulos coñecidos e resta o resultado de 180°.",
            ],
            [
                "Special triangles: in an equilateral triangle each angle is 180° ÷ 3 = 60°; in an isosceles triangle the two base angles (at the ends of the unequal side) are equal; in a right triangle the right angle takes 90°, so the other two add up to 90°.",
                "Triángulos especiales: en un triángulo equilátero cada ángulo mide 180° ÷ 3 = 60°; en uno isósceles los dos ángulos de la base (en los extremos del lado desigual) son iguales; en uno rectángulo el ángulo recto ocupa 90°, así que los otros dos suman 90°.",
                "Triangelu bereziak: triangelu aldeberdin batean angelu bakoitzak 180° ÷ 3 = 60° neurtzen du; isoszele batean oinarriko bi angeluak (alde desberdinaren muturretan) berdinak dira; zuzen batean angelu zuzenak 90° hartzen ditu, eta beste bien batura 90° da.",
                "Triangles especials: en un triangle equilàter cada angle fa 180° ÷ 3 = 60°; en un d’isòsceles els dos angles de la base (als extrems del costat desigual) són iguals; en un de rectangle l’angle recte ocupa 90°, així que els altres dos sumen 90°.",
                "Triángulos especiais: nun triángulo equilátero cada ángulo mide 180° ÷ 3 = 60°; nun isóscele os dous ángulos da base (nos extremos do lado desigual) son iguais; nun rectángulo o ángulo recto ocupa 90°, así que os outros dous suman 90°.",
            ],
            [
                "Exterior angle: extend one side past a corner. The angle outside equals the sum of the two opposite inside angles, because both it and those two angles make 180° with the same inside angle.",
                "Ángulo exterior: prolonga un lado más allá de un vértice. El ángulo de fuera es igual a la suma de los dos ángulos interiores opuestos, porque él y esos dos forman 180° con el mismo ángulo interior.",
                "Kanpo-angelua: luzatu alde bat erpin batetik haratago. Kanpoko angelua aurkako bi barne-angeluen baturaren berdina da, biek barne-angelu berarekin 180° osatzen baitute.",
                "Angle exterior: allarga un costat més enllà d’un vèrtex. L’angle de fora és igual a la suma dels dos angles interiors oposats, perquè ell i aquests dos formen 180° amb el mateix angle interior.",
                "Ángulo exterior: prolonga un lado máis alá dun vértice. O ángulo de fóra é igual á suma dos dous ángulos interiores opostos, porque el e eses dous forman 180° co mesmo ángulo interior.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the angle marked ? (in degrees).",
                "Halla el ángulo marcado con ? (en grados).",
                "Aurkitu ? ikurrarekin markatutako angelua (gradutan).",
                "Troba l’angle marcat amb ? (en graus).",
                "Acha o ángulo marcado con ? (en graos).",
            ],
            expression: "∠A = 45°, ∠B = 65°, ∠C = ?",
            steps: &[
                StepDef {
                    text: [
                        "Add the two angles you know.",
                        "Suma los dos ángulos que conoces.",
                        "Batu ezagutzen dituzun bi angeluak.",
                        "Suma els dos angles que coneixes.",
                        "Suma os dous ángulos que coñeces.",
                    ],
                    expression: Some("45 + 65 = 110"),
                },
                StepDef {
                    text: [
                        "The three angles make 180°, so subtract: ∠C = 180° − 110° = 70°.",
                        "Los tres ángulos suman 180°, así que resta: ∠C = 180° − 110° = 70°.",
                        "Hiru angeluen batura 180° da; beraz, kendu: ∠C = 180° − 110° = 70°.",
                        "Els tres angles sumen 180°, així que resta: ∠C = 180° − 110° = 70°.",
                        "Os tres ángulos suman 180°, así que resta: ∠C = 180° − 110° = 70°.",
                    ],
                    expression: Some("180 − 110 = 70"),
                },
                StepDef {
                    text: [
                        "Check: the three angles together make exactly 180°. So ∠C = 70°.",
                        "Comprueba: los tres ángulos juntos dan exactamente 180°. Así que ∠C = 70°.",
                        "Egiaztatu: hiru angeluek batera 180° zehazki ematen dute. Beraz, ∠C = 70°.",
                        "Comprova: els tres angles junts donen exactament 180°. Així que ∠C = 70°.",
                        "Comproba: os tres ángulos xuntos dan exactamente 180°. Así que ∠C = 70°.",
                    ],
                    expression: Some("45 + 65 + 70 = 180"),
                },
            ],
            answer: "70",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(triangle_angles_figure),
        },
        tips: &[
            [
                "Always check: the three angles must add up to exactly 180°. Two right angles or two obtuse angles can never be in the same triangle.",
                "Comprueba siempre: los tres ángulos deben sumar exactamente 180°. Dos ángulos rectos u obtusos nunca pueden estar en el mismo triángulo.",
                "Egiaztatu beti: hiru angeluen baturak 180° zehazki eman behar du. Bi angelu zuzen edo kamuts ezin dira inoiz triangelu berean egon.",
                "Comprova sempre: els tres angles han de sumar exactament 180°. Dos angles rectes o obtusos no poden estar mai en el mateix triangle.",
                "Comproba sempre: os tres ángulos deben sumar exactamente 180°. Dous ángulos rectos ou obtusos nunca poden estar no mesmo triángulo.",
            ],
            [
                "Angles written with x (x, 2x, 3x): add them, set the sum equal to 180 and solve. Here x + 2x + 3x = 6x = 180, so x = 30.",
                "Ángulos escritos con x (x, 2x, 3x): súmalos, iguala la suma a 180 y resuelve. Aquí x + 2x + 3x = 6x = 180, así que x = 30.",
                "x-rekin idatzitako angeluak (x, 2x, 3x): batu itzazu, berdindu batura 180rekin eta ebatzi. Hemen x + 2x + 3x = 6x = 180; beraz, x = 30.",
                "Angles escrits amb x (x, 2x, 3x): suma’ls, iguala la suma a 180 i resol. Aquí x + 2x + 3x = 6x = 180, així que x = 30.",
                "Ángulos escritos con x (x, 2x, 3x): súmaos, iguala a suma a 180 e resolve. Aquí x + 2x + 3x = 6x = 180, así que x = 30.",
            ],
        ],
        mistakes: &[
            [
                "Subtracting only one of the known angles from 180°: subtract both.",
                "Restar a 180° solo uno de los ángulos conocidos: hay que restar los dos.",
                "180°-ri angelu ezagunetako bat bakarrik kentzea: biak kendu behar dira.",
                "Restar a 180° només un dels angles coneguts: cal restar-los tots dos.",
                "Restar a 180° só un dos ángulos coñecidos: hai que restar os dous.",
            ],
            [
                "Using 360°: that is the total around a point, not inside a triangle.",
                "Usar 360°: esa es la suma alrededor de un punto, no dentro de un triángulo.",
                "360° erabiltzea: hori puntu baten inguruko batura da, ez triangelu baten barrukoa.",
                "Fer servir 360°: aquesta és la suma al voltant d’un punt, no dins d’un triangle.",
                "Usar 360°: esa é a suma arredor dun punto, non dentro dun triángulo.",
            ],
            [
                "In an isosceles triangle, taking the angle between the equal sides as a base angle.",
                "En un triángulo isósceles, tomar el ángulo entre los lados iguales por un ángulo de la base.",
                "Triangelu isoszele batean, alde berdinen arteko angelua oinarriko angelutzat hartzea.",
                "En un triangle isòsceles, prendre l’angle entre els costats iguals per un angle de la base.",
                "Nun triángulo isóscele, tomar o ángulo entre os lados iguais por un ángulo da base.",
            ],
        ],
    },
    // ------------------------------------------------------------------ pythagoras
    LessonDef {
        key: "pythagoras",
        intro: [
            "In a right triangle, the longest side (the hypotenuse, opposite the right angle) follows Pythagoras’ rule: a^2 + b^2 = c^2.",
            "En un triángulo rectángulo, el lado más largo (la hipotenusa, enfrente del ángulo recto) cumple la regla de Pitágoras: a^2 + b^2 = c^2.",
            "Triangelu angeluzuzen batean, alderik luzeenak (hipotenusak, angelu zuzenaren aurrean dagoenak) Pitagorasen araua betetzen du: a^2 + b^2 = c^2.",
            "En un triangle rectangle, el costat més llarg (la hipotenusa, davant de l’angle recte) compleix la regla de Pitàgores: a^2 + b^2 = c^2.",
            "Nun triángulo rectángulo, o lado máis longo (a hipotenusa, enfronte do ángulo recto) cumpre a regra de Pitágoras: a^2 + b^2 = c^2.",
        ],
        steps: &[
            [
                "Find the hypotenuse: the side opposite the little square.",
                "Localiza la hipotenusa: el lado que está enfrente del cuadradito.",
                "Aurkitu hipotenusa: karratu txikiaren aurrean dagoen aldea.",
                "Localitza la hipotenusa: el costat que hi ha davant del quadradet.",
                "Localiza a hipotenusa: o lado que está enfronte do cadradiño.",
            ],
            [
                "Hypotenuse: square the other two sides, add them, then take the square root.",
                "Para la hipotenusa: eleva al cuadrado los otros dos lados, súmalos y haz la raíz cuadrada.",
                "Hipotenusa aurkitzeko: egin beste bi aldeen karratuak, batu, eta atera erro karratua.",
                "Per a la hipotenusa: eleva al quadrat els altres dos costats, suma’ls i fes l’arrel quadrada.",
                "Para a hipotenusa: eleva ao cadrado os outros dous lados, súmaos e fai a raíz cadrada.",
            ],
            [
                "A shorter side: the hypotenuse squared minus the other side squared, then the square root.",
                "Para un lado corto: la hipotenusa al cuadrado menos el otro lado al cuadrado, y luego la raíz cuadrada.",
                "Alde labur baterako: hipotenusaren karratua ken beste aldearen karratua, eta gero erro karratua.",
                "Per a un costat curt: la hipotenusa al quadrat menys l’altre costat al quadrat i, després, l’arrel quadrada.",
                "Para un lado curto: a hipotenusa ao cadrado menos o outro lado ao cadrado e, despois, a raíz cadrada.",
            ],
            [
                "If the root is not exact, round to 1 decimal place: √52 ≈ 7.2.",
                "Si la raíz no es exacta, redondea a 1 decimal: √52 ≈ 7,2.",
                "Erroa zehatza ez bada, biribildu hamartar batera: √52 ≈ 7,2.",
                "Si l’arrel no és exacta, arrodoneix a 1 decimal: √52 ≈ 7,2.",
                "Se a raíz non é exacta, arredonda a 1 decimal: √52 ≈ 7,2.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "The triangle has a right angle. How long is side x? (in cm)",
                "El triángulo tiene un ángulo recto. ¿Cuánto mide el lado x? (en cm)",
                "Triangeluak angelu zuzen bat du. Zenbat neurtzen du x aldeak? (cm-tan)",
                "El triangle té un angle recte. Quant fa el costat x? (en cm)",
                "O triángulo ten un ángulo recto. Canto mide o lado x? (en cm)",
            ],
            expression: "x = ?",
            steps: &[
                StepDef {
                    text: [
                        "x is the hypotenuse: it is opposite the right angle.",
                        "x es la hipotenusa: está enfrente del ángulo recto.",
                        "x hipotenusa da: angelu zuzenaren aurrean dago.",
                        "x és la hipotenusa: és davant de l’angle recte.",
                        "x é a hipotenusa: está enfronte do ángulo recto.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Square the other two sides and add them.",
                        "Eleva al cuadrado los otros dos lados y súmalos.",
                        "Egin beste bi aldeen karratuak eta batu.",
                        "Eleva al quadrat els altres dos costats i suma’ls.",
                        "Eleva ao cadrado os outros dous lados e súmaos.",
                    ],
                    expression: Some("6^2 + 8^2 = 36 + 64 = 100"),
                },
                StepDef {
                    text: [
                        "Take the square root: x = 10 cm.",
                        "Haz la raíz cuadrada: x = 10 cm.",
                        "Atera erro karratua: x = 10 cm.",
                        "Fes l’arrel quadrada: x = 10 cm.",
                        "Fai a raíz cadrada: x = 10 cm.",
                    ],
                    expression: Some("x = √100 = 10"),
                },
            ],
            answer: "10",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(pythagoras_figure),
        },
        tips: &[
            [
                "Check: the hypotenuse is always the longest side (10 > 8).",
                "Comprueba: la hipotenusa siempre es el lado más largo (10 > 8).",
                "Egiaztatu: hipotenusa beti da alderik luzeena (10 > 8).",
                "Comprova: la hipotenusa sempre és el costat més llarg (10 > 8).",
                "Comproba: a hipotenusa sempre é o lado máis longo (10 > 8).",
            ],
        ],
        mistakes: &[
            [
                "Adding the sides: 6 + 8 = 14 is not the hypotenuse.",
                "Sumar los lados: 6 + 8 = 14 no es la hipotenusa.",
                "Aldeak batzea: 6 + 8 = 14 ez da hipotenusa.",
                "Sumar els costats: 6 + 8 = 14 no és la hipotenusa.",
                "Sumar os lados: 6 + 8 = 14 non é a hipotenusa.",
            ],
            [
                "Forgetting the square root: 100 is x^2, so x = 10.",
                "Olvidar la raíz cuadrada: 100 es x^2, así que x = 10.",
                "Erro karratua ahaztea: 100 x^2 da; beraz, x = 10.",
                "Oblidar l’arrel quadrada: 100 és x^2; per tant, x = 10.",
                "Esquecer a raíz cadrada: 100 é x^2; polo tanto, x = 10.",
            ],
        ],
    },
    // ------------------------------------------------------------------ volume_cuboid
    LessonDef {
        key: "volume_cuboid",
        intro: [
            "Volume measures how much space a solid takes up, in cubic units (cm³): how many 1 cm cubes fit inside.",
            "El volumen mide cuánto espacio ocupa un cuerpo, en unidades cúbicas (cm³): cuántos cubitos de 1 cm caben dentro.",
            "Bolumenak gorputz batek zenbat leku hartzen duen neurtzen du, unitate kubikotan (cm³): 1 cm-ko zenbat kubo sartzen diren barruan.",
            "El volum mesura quant espai ocupa un cos, en unitats cúbiques (cm³): quants cubets d’1 cm hi caben dins.",
            "O volume mide canto espazo ocupa un corpo, en unidades cúbicas (cm³): cantos cubiños de 1 cm caben dentro.",
        ],
        steps: &[
            [
                "Cuboid: V = length × width × height.",
                "Ortoedro: V = largo × ancho × alto.",
                "Ortoedroa: V = luzera × zabalera × altuera.",
                "Ortoedre: V = llargada × amplada × alçada.",
                "Ortoedro: V = longo × ancho × alto.",
            ],
            [
                "Cube: all edges are equal, V = side × side × side = side³.",
                "Cubo: todas las aristas son iguales, V = lado × lado × lado = lado³.",
                "Kuboa: ertz guztiak berdinak dira, V = aldea × aldea × aldea = aldea³.",
                "Cub: totes les arestes són iguals, V = costat × costat × costat = costat³.",
                "Cubo: todas as arestas son iguais, V = lado × lado × lado = lado³.",
            ],
            [
                "A missing edge: divide the volume by the product of the other two edges.",
                "Arista desconocida: divide el volumen entre el producto de las otras dos aristas.",
                "Ertz ezezaguna: zatitu bolumena beste bi ertzen biderkaduraz.",
                "Aresta desconeguda: divideix el volum entre el producte de les altres dues arestes.",
                "Aresta descoñecida: divide o volume entre o produto das outras dúas arestas.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the volume of the cuboid? (in cm³)",
                "¿Cuál es el volumen del ortoedro? (en cm³)",
                "Zein da ortoedroaren bolumena? (cm³-tan)",
                "Quin és el volum de l’ortoedre? (en cm³)",
                "Cal é o volume do ortoedro? (en cm³)",
            ],
            expression: "V = ?",
            steps: &[
                StepDef {
                    text: [
                        "The edges are 6 cm, 4 cm and 3 cm.",
                        "Las aristas miden 6 cm, 4 cm y 3 cm.",
                        "Ertzek 6 cm, 4 cm eta 3 cm neurtzen dituzte.",
                        "Les arestes fan 6 cm, 4 cm i 3 cm.",
                        "As arestas miden 6 cm, 4 cm e 3 cm.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "One layer on the bottom: 6 × 4 = 24 cubes.",
                        "Una capa en el fondo: 6 × 4 = 24 cubitos.",
                        "Behealdeko geruza bat: 6 × 4 = 24 kubo.",
                        "Una capa al fons: 6 × 4 = 24 cubets.",
                        "Unha capa no fondo: 6 × 4 = 24 cubiños.",
                    ],
                    expression: Some("6 × 4 = 24"),
                },
                StepDef {
                    text: [
                        "There are 3 layers: V = 24 × 3 = 72 cm³.",
                        "Hay 3 capas: V = 24 × 3 = 72 cm³.",
                        "3 geruza daude: V = 24 × 3 = 72 cm³.",
                        "Hi ha 3 capes: V = 24 × 3 = 72 cm³.",
                        "Hai 3 capas: V = 24 × 3 = 72 cm³.",
                    ],
                    expression: Some("V = 6 × 4 × 3 = 72"),
                },
            ],
            answer: "72",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(volume_figure),
        },
        tips: &[
            [
                "Volume units are cubed: cm × cm × cm = cm³.",
                "Las unidades de volumen van al cubo: cm × cm × cm = cm³.",
                "Bolumen-unitateak kubora daude: cm × cm × cm = cm³.",
                "Les unitats de volum van al cub: cm × cm × cm = cm³.",
                "As unidades de volume van ao cubo: cm × cm × cm = cm³.",
            ],
        ],
        mistakes: &[
            [
                "Multiplying only two edges: that is just one face, not the volume.",
                "Multiplicar solo dos aristas: eso es solo una cara, no el volumen.",
                "Bi ertz bakarrik biderkatzea: hori aurpegi bat baino ez da, ez bolumena.",
                "Multiplicar només dues arestes: això és només una cara, no el volum.",
                "Multiplicar só dúas arestas: iso é só unha cara, non o volume.",
            ],
            [
                "For a cube, side × 3 instead of side × side × side.",
                "En un cubo, lado × 3 en vez de lado × lado × lado.",
                "Kubo batean, aldea × 3, aldea × aldea × aldea egin beharrean.",
                "En un cub, costat × 3 en lloc de costat × costat × costat.",
                "Nun cubo, lado × 3 en vez de lado × lado × lado.",
            ],
        ],
    },
];

fn perimeter_figure() -> Figure {
    Figure::Rect {
        w: 8,
        h: 5,
        equal_sides: false,
        highlight: Some(Highlight::Perimeter),
        labels: labels([("w", "8 cm".into()), ("h", "5 cm".into())]),
        wall: None,
    }
}

fn area_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [12.0, 0.0], [8.0, 6.0]],
        right_angle: None,
        height: true,
        highlight: Some(Highlight::Area),
        labels: labels([
            ("AB", "12 cm".into()),
            ("h", "6 cm".into()),
            ("CA", "10 cm".into()),
        ]),
        angles: Default::default(),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

fn circle_figure() -> Figure {
    Figure::Circle {
        r: 4,
        highlight: Some(Highlight::Area),
        labels: labels([("r", "4 cm".into())]),
    }
}

fn angles_figure() -> Figure {
    Figure::Angles {
        kind: AngleKind::Straight,
        known: vec![130],
        unknown: "x".into(),
        position: None,
    }
}

/// A = 45°, B = 65°, C = ? (cycle 37), drawn to scale like the practice figures.
fn triangle_angles_figure() -> Figure {
    Figure::Triangle {
        points: crate::generators::triangles::triangle_points(45, 65),
        right_angle: None,
        height: false,
        highlight: None,
        labels: Default::default(),
        angles: labels([("A", "45°".into()), ("B", "65°".into()), ("C", "?".into())]),
        names: true,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

fn pythagoras_figure() -> Figure {
    Figure::Triangle {
        points: [[0.0, 0.0], [8.0, 0.0], [0.0, 6.0]],
        right_angle: Some("A".into()),
        height: false,
        highlight: None,
        labels: labels([
            ("AB", "8 cm".into()),
            ("CA", "6 cm".into()),
            ("BC", "x".into()),
        ]),
        angles: Default::default(),
        names: false,
        equal_sides: Vec::new(),
        exterior: None,
    }
}

fn volume_figure() -> Figure {
    Figure::Cuboid {
        l: 6,
        w: 4,
        h: 3,
        labels: labels([
            ("l", "6 cm".into()),
            ("w", "4 cm".into()),
            ("h", "3 cm".into()),
        ]),
    }
}
