//! World 13 lessons (cycle 27): coordinate geometry & vectors.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{Figure, GraphCircle, GraphPoint, GraphPolygon, GraphVector};

fn grid(
    x: [i64; 2],
    y: [i64; 2],
    points: Vec<GraphPoint>,
    poly: Option<Vec<f64>>,
    circles: Vec<GraphCircle>,
    vectors: Vec<GraphVector>,
) -> Figure {
    Figure::Graph {
        x_range: x,
        y_range: y,
        x_step: 1,
        y_step: 1,
        poly,
        points,
        tangent_at: None,
        lines: vec![],
        polygons: vec![],
        circles,
        vectors,
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

fn p(x: f64, y: f64, l: &str) -> GraphPoint {
    GraphPoint {
        x,
        y,
        label: Some(l.into()),
    }
}

fn arrow(to: [f64; 2], l: &str) -> GraphVector {
    GraphVector {
        from: [0.0, 0.0],
        to,
        label: Some(l.into()),
    }
}

fn distance_example() -> Figure {
    grid(
        [-1, 6],
        [-1, 7],
        vec![p(1.0, 2.0, "A"), p(4.0, 6.0, "B")],
        None,
        vec![],
        vec![],
    )
}

fn line_example() -> Figure {
    grid(
        [-1, 5],
        [-1, 10],
        vec![p(1.0, 5.0, "A"), p(3.0, 9.0, "B")],
        Some(vec![3.0, 2.0]),
        vec![],
        vec![],
    )
}

/// The circle with the right triangle from its centre to the point P: legs 3 and 4, hypotenuse 5
/// (suggestion 21: the equation is Pythagoras).
fn circle_example() -> Figure {
    let mut f = grid(
        [-4, 8],
        [-9, 3],
        vec![p(2.0, -3.0, "C"), p(5.0, 1.0, "P")],
        None,
        vec![GraphCircle {
            cx: 2.0,
            cy: -3.0,
            r: 5.0,
        }],
        vec![],
    );
    if let Figure::Graph { polygons, .. } = &mut f {
        let corner = |x, y| GraphPoint { x, y, label: None };
        polygons.push(GraphPolygon {
            points: vec![corner(2.0, -3.0), corner(5.0, -3.0), corner(5.0, 1.0)],
        });
    }
    f
}

fn vectors_example() -> Figure {
    grid(
        [-1, 4],
        [-2, 5],
        vec![],
        None,
        vec![],
        vec![arrow([3.0, -1.0], "u"), arrow([2.0, 4.0], "v")],
    )
}

fn dot_example() -> Figure {
    grid(
        [-1, 5],
        [-2, 4],
        vec![],
        None,
        vec![],
        vec![arrow([2.0, 3.0], "u"), arrow([4.0, -1.0], "v")],
    )
}

pub(super) const LESSONS: &[LessonDef] = &[
    LessonDef {
        key: "distance_midpoint",
        intro: [
            "On a grid, the distance between two points is the long side of a right triangle, and the midpoint is the point exactly halfway.",
            "En una cuadrícula, la distancia entre dos puntos es el lado largo de un triángulo rectángulo, y el punto medio es el punto que queda justo a mitad de camino.",
            "Sare batean, bi punturen arteko distantzia triangelu angeluzuzen baten alde luzea da, eta erdiko puntua bidearen erdi-erdian dagoen puntua da.",
            "En una quadrícula, la distància entre dos punts és el costat llarg d’un triangle rectangle, i el punt mitjà és el punt que queda just a mig camí.",
            "Nunha cuadrícula, a distancia entre dous puntos é o lado longo dun triángulo rectángulo, e o punto medio é o punto que queda xusto a metade de camiño.",
        ],
        steps: &[
            [
                "Find the steps across and up: subtract the x-coordinates and the y-coordinates.",
                "Calcula los pasos en horizontal y en vertical: resta las coordenadas x y las coordenadas y.",
                "Kalkulatu urrats horizontalak eta bertikalak: kendu x koordenatuak eta y koordenatuak.",
                "Calcula els passos en horitzontal i en vertical: resta les coordenades x i les coordenades y.",
                "Calcula os pasos en horizontal e en vertical: resta as coordenadas x e as coordenadas y.",
            ],
            [
                "Distance: square both steps, add them and take the square root (Pythagoras).",
                "Distancia: eleva al cuadrado los dos pasos, súmalos y haz la raíz cuadrada (Pitágoras).",
                "Distantzia: egin bi urratsen karratuak, batu eta atera erro karratua (Pitagoras).",
                "Distància: eleva al quadrat els dos passos, suma’ls i fes l’arrel quadrada (Pitàgores).",
                "Distancia: eleva ao cadrado os dous pasos, súmaos e fai a raíz cadrada (Pitágoras).",
            ],
            [
                "Midpoint: add the two x-coordinates and halve, then do the same with the y-coordinates.",
                "Punto medio: suma las dos coordenadas x y divide entre 2; luego haz lo mismo con las coordenadas y.",
                "Erdiko puntua: batu bi x koordenatuak eta zatitu 2z; gero egin gauza bera y koordenatuekin.",
                "Punt mitjà: suma les dues coordenades x i divideix entre 2; després fes el mateix amb les coordenades y.",
                "Punto medio: suma as dúas coordenadas x e divide entre 2; despois fai o mesmo coas coordenadas y.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the length of AB.",
                "Halla la longitud de AB.",
                "Aurkitu AB-ren luzera.",
                "Troba la longitud d’AB.",
                "Acha a lonxitude de AB.",
            ],
            expression: "A(1, 2), B(4, 6) → AB = ?",
            steps: &[
                StepDef {
                    text: [
                        "The steps: 3 across and 4 up.",
                        "Los pasos: 3 en horizontal y 4 en vertical.",
                        "Urratsak: 3 horizontalean eta 4 bertikalean.",
                        "Els passos: 3 en horitzontal i 4 en vertical.",
                        "Os pasos: 3 en horizontal e 4 en vertical.",
                    ],
                    expression: Some("4 − 1 = 3; 6 − 2 = 4"),
                },
                StepDef {
                    text: [
                        "Square the steps and add them.",
                        "Eleva los pasos al cuadrado y súmalos.",
                        "Egin urratsen karratuak eta batu.",
                        "Eleva els passos al quadrat i suma’ls.",
                        "Eleva os pasos ao cadrado e súmaos.",
                    ],
                    expression: Some("3^2 + 4^2 = 9 + 16 = 25"),
                },
                StepDef {
                    text: [
                        "Take the square root: AB is 5.",
                        "Haz la raíz cuadrada: AB mide 5.",
                        "Atera erro karratua: AB 5 da.",
                        "Fes l’arrel quadrada: AB fa 5.",
                        "Fai a raíz cadrada: AB mide 5.",
                    ],
                    expression: Some("√25 = 5"),
                },
            ],
            answer: "5",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(distance_example),
        },
        tips: &[[
            "The midpoint of A(1, 2) and B(5, 8) is ((1 + 5) ÷ 2, (2 + 8) ÷ 2) = (3, 5).",
            "El punto medio de A(1, 2) y B(5, 8) es ((1 + 5) ÷ 2, (2 + 8) ÷ 2) = (3, 5).",
            "A(1, 2) eta B(5, 8) puntuen erdiko puntua ((1 + 5) ÷ 2, (2 + 8) ÷ 2) = (3, 5) da.",
            "El punt mitjà d’A(1, 2) i B(5, 8) és ((1 + 5) ÷ 2, (2 + 8) ÷ 2) = (3, 5).",
            "O punto medio de A(1, 2) e B(5, 8) é ((1 + 5) ÷ 2, (2 + 8) ÷ 2) = (3, 5).",
        ]],
        mistakes: &[[
            "Adding the steps (3 + 4 = 7) instead of using Pythagoras: the distance is 5.",
            "Sumar los pasos (3 + 4 = 7) en lugar de usar Pitágoras: la distancia es 5.",
            "Urratsak batzea (3 + 4 = 7) Pitagoras erabili beharrean: distantzia 5 da.",
            "Sumar els passos (3 + 4 = 7) en lloc de fer servir Pitàgores: la distància és 5.",
            "Sumar os pasos (3 + 4 = 7) en lugar de usar Pitágoras: a distancia é 5.",
        ]],
    },
    LessonDef {
        key: "line_equations",
        intro: [
            "A straight line is y = mx + b: m is the slope (how much y goes up for each step right) and b is where the line crosses the y-axis.",
            "Una recta es y = mx + b: m es la pendiente (cuánto sube y por cada paso a la derecha) y b es donde la recta corta el eje y.",
            "Zuzen bat y = mx + b da: m malda da (eskuinera urrats bakoitzeko y zenbat igotzen den) eta b zuzenak y ardatza ebakitzen duen tokia.",
            "Una recta és y = mx + b: m és el pendent (quant puja y per cada pas a la dreta) i b és on la recta talla l’eix y.",
            "Unha recta é y = mx + b: m é a pendente (canto sobe y por cada paso á dereita) e b é onde a recta corta o eixe y.",
        ],
        steps: &[
            [
                "Slope through two points: m = (change in y) ÷ (change in x).",
                "Pendiente por dos puntos: m = (cambio en y) ÷ (cambio en x).",
                "Bi puntutatik igarotzen den malda: m = (y-ren aldaketa) ÷ (x-ren aldaketa).",
                "Pendent per dos punts: m = (canvi en y) ÷ (canvi en x).",
                "Pendente por dous puntos: m = (cambio en y) ÷ (cambio en x).",
            ],
            [
                "Then b = y − m·x with the coordinates of one of the points.",
                "Después b = y − m·x con las coordenadas de uno de los puntos.",
                "Gero b = y − m·x, puntuetako baten koordenatuekin.",
                "Després b = y − m·x amb les coordenades d’un dels punts.",
                "Despois b = y − m·x coas coordenadas dun dos puntos.",
            ],
            [
                "Parallel lines have the same slope; perpendicular slopes multiply to −1 (m⊥ = −1 ÷ m).",
                "Las rectas paralelas tienen la misma pendiente; las pendientes perpendiculares multiplicadas dan −1 (m⊥ = −1 ÷ m).",
                "Zuzen paraleloek malda bera dute; malda perpendikularren biderkadura −1 da (m⊥ = −1 ÷ m).",
                "Les rectes paral·leles tenen el mateix pendent; els pendents perpendiculars multiplicats donen −1 (m⊥ = −1 ÷ m).",
                "As rectas paralelas teñen a mesma pendente; as pendentes perpendiculares multiplicadas dan −1 (m⊥ = −1 ÷ m).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "The line through A and B is y = mx + b. Find b.",
                "La recta que pasa por A y B es y = mx + b. Halla b.",
                "A eta B puntuetatik igarotzen den zuzena y = mx + b da. Aurkitu b.",
                "La recta que passa per A i B és y = mx + b. Troba b.",
                "A recta que pasa por A e B é y = mx + b. Acha b.",
            ],
            expression: "A(1, 5), B(3, 9) → b = ?",
            steps: &[
                StepDef {
                    text: [
                        "The slope: y goes up 4 while x goes 2 to the right.",
                        "La pendiente: y sube 4 mientras x avanza 2 a la derecha.",
                        "Malda: y 4 igotzen da x 2 eskuinera doan bitartean.",
                        "El pendent: y puja 4 mentre x avança 2 a la dreta.",
                        "A pendente: y sobe 4 mentres x avanza 2 á dereita.",
                    ],
                    expression: Some("(9 − 5) ÷ (3 − 1) = 4 ÷ 2 = 2"),
                },
                StepDef {
                    text: [
                        "Use A(1, 5): b = y − m·x.",
                        "Usa A(1, 5): b = y − m·x.",
                        "Erabili A(1, 5): b = y − m·x.",
                        "Fes servir A(1, 5): b = y − m·x.",
                        "Usa A(1, 5): b = y − m·x.",
                    ],
                    expression: Some("5 − 2 × 1 = 3"),
                },
                StepDef {
                    text: [
                        "So b = 3 and the line is y = 2x + 3.",
                        "Así que b = 3 y la recta es y = 2x + 3.",
                        "Beraz, b = 3 da eta zuzena y = 2x + 3.",
                        "Així doncs, b = 3 i la recta és y = 2x + 3.",
                        "Así que b = 3 e a recta é y = 2x + 3.",
                    ],
                    expression: Some("b = 3"),
                },
            ],
            answer: "3",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(line_example),
        },
        tips: &[[
            "Check with the other point: B(3, 9) gives 2 × 3 + 3 = 9, so the line is right.",
            "Comprueba con el otro punto: B(3, 9) da 2 × 3 + 3 = 9, así que la recta es correcta.",
            "Egiaztatu beste puntuarekin: B(3, 9) puntuak 2 × 3 + 3 = 9 ematen du; beraz, zuzena ondo dago.",
            "Comprova-ho amb l’altre punt: B(3, 9) dona 2 × 3 + 3 = 9, així que la recta és correcta.",
            "Comproba co outro punto: B(3, 9) dá 2 × 3 + 3 = 9, así que a recta é correcta.",
        ]],
        mistakes: &[[
            "Dividing the change in x by the change in y: the slope is up ÷ across, not across ÷ up.",
            "Dividir el cambio en x entre el cambio en y: la pendiente es subida ÷ avance, no al revés.",
            "x-ren aldaketa y-ren aldaketaz zatitzea: malda igoera ÷ aurrerapena da, ez alderantziz.",
            "Dividir el canvi en x entre el canvi en y: el pendent és pujada ÷ avanç, no al revés.",
            "Dividir o cambio en x entre o cambio en y: a pendente é subida ÷ avance, non ao revés.",
        ]],
    },
    LessonDef {
        key: "circles_plane",
        intro: [
            "You already know Pythagoras: a^2 + b^2 = c^2. A circle is the same idea: all its points are at the same distance r from the centre, and that distance is the hypotenuse of a right triangle.",
            "Ya conoces Pitágoras: a^2 + b^2 = c^2. La circunferencia es la misma idea: todos sus puntos están a la misma distancia r del centro, y esa distancia es la hipotenusa de un triángulo rectángulo.",
            "Pitagoras ezagutzen duzu jada: a^2 + b^2 = c^2. Zirkunferentzia ideia bera da: puntu guztiak zentrotik r distantzia berera daude, eta distantzia hori triangelu angeluzuzen baten hipotenusa da.",
            "Ja coneixes Pitàgores: a^2 + b^2 = c^2. La circumferència és la mateixa idea: tots els seus punts són a la mateixa distància r del centre, i aquesta distància és la hipotenusa d’un triangle rectangle.",
            "Xa coñeces Pitágoras: a^2 + b^2 = c^2. A circunferencia é a mesma idea: todos os seus puntos están á mesma distancia r do centro, e esa distancia é a hipotenusa dun triángulo rectángulo.",
        ],
        steps: &[
            [
                "From the centre (a, b) to a point (x, y), one leg is x − a and the other is y − b. By Pythagoras: (x − a)^2 + (y − b)^2 = r^2. That is the equation of the circle.",
                "Del centro (a, b) a un punto (x, y), un cateto es x − a y el otro es y − b. Por Pitágoras: (x − a)^2 + (y − b)^2 = r^2. Esa es la ecuación de la circunferencia.",
                "(a, b) zentrotik (x, y) puntura, kateto bat x − a da eta bestea y − b. Pitagorasen arabera: (x − a)^2 + (y − b)^2 = r^2. Hori da zirkunferentziaren ekuazioa.",
                "Del centre (a, b) a un punt (x, y), un catet és x − a i l’altre és y − b. Per Pitàgores: (x − a)^2 + (y − b)^2 = r^2. Aquesta és l’equació de la circumferència.",
                "Do centro (a, b) a un punto (x, y), un cateto é x − a e o outro é y − b. Por Pitágoras: (x − a)^2 + (y − b)^2 = r^2. Esa é a ecuación da circunferencia.",
            ],
            [
                "The centre has the opposite signs of the numbers in the brackets: (x − 2) means a = 2, (y + 3) means b = −3.",
                "El centro tiene los signos contrarios a los números de los paréntesis: (x − 2) significa a = 2, (y + 3) significa b = −3.",
                "Zentroak parentesietako zenbakien aurkako zeinuak ditu: (x − 2) a = 2 da, (y + 3) b = −3 da.",
                "El centre té els signes contraris als nombres dels parèntesis: (x − 2) vol dir a = 2, (y + 3) vol dir b = −3.",
                "O centro ten os signos contrarios aos números das parénteses: (x − 2) significa a = 2, (y + 3) significa b = −3.",
            ],
            [
                "The number on the right is r^2: the radius is its square root.",
                "El número de la derecha es r^2: el radio es su raíz cuadrada.",
                "Eskuineko zenbakia r^2 da: erradioa haren erro karratua da.",
                "El nombre de la dreta és r^2: el radi és la seva arrel quadrada.",
                "O número da dereita é r^2: o raio é a súa raíz cadrada.",
            ],
            [
                "A point is inside, on or outside: compare (x − a)^2 + (y − b)^2 at the point with r^2 (smaller, equal or bigger).",
                "Un punto está dentro, sobre o fuera: compara (x − a)^2 + (y − b)^2 en el punto con r^2 (menor, igual o mayor).",
                "Puntu bat barruan, gainean ala kanpoan dago: konparatu puntuko (x − a)^2 + (y − b)^2 eta r^2 (txikiagoa, berdina edo handiagoa).",
                "Un punt és dins, sobre o fora: compara (x − a)^2 + (y − b)^2 al punt amb r^2 (més petit, igual o més gran).",
                "Un punto está dentro, sobre ou fóra: compara (x − a)^2 + (y − b)^2 no punto con r^2 (menor, igual ou maior).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What are the coordinates of the centre C of this circle?",
                "¿Cuáles son las coordenadas del centro C de esta circunferencia?",
                "Zein dira zirkunferentzia honen C zentroaren koordenatuak?",
                "Quines són les coordenades del centre C d’aquesta circumferència?",
                "Cales son as coordenadas do centro C desta circunferencia?",
            ],
            expression: "(x − 2)^2 + (y + 3)^2 = 25 → C = ?",
            steps: &[
                StepDef {
                    text: [
                        "(x − 2): the x-coordinate of the centre is 2.",
                        "(x − 2): la coordenada x del centro es 2.",
                        "(x − 2): zentroaren x koordenatua 2 da.",
                        "(x − 2): la coordenada x del centre és 2.",
                        "(x − 2): a coordenada x do centro é 2.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "(y + 3) is (y − (−3)): the y-coordinate is −3.",
                        "(y + 3) es (y − (−3)): la coordenada y es −3.",
                        "(y + 3) (y − (−3)) da: y koordenatua −3 da.",
                        "(y + 3) és (y − (−3)): la coordenada y és −3.",
                        "(y + 3) é (y − (−3)): a coordenada y é −3.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Look at the triangle in the drawing: from C to P(5, 1) the legs are 3 and 4. By Pythagoras, r^2 is 25.",
                        "Mira el triángulo del dibujo: de C a P(5, 1) los catetos son 3 y 4. Por Pitágoras, r^2 es 25.",
                        "Begiratu irudiko triangeluari: C-tik P(5, 1) puntura katetoak 3 eta 4 dira. Pitagorasen arabera, r^2 25 da.",
                        "Mira el triangle del dibuix: de C a P(5, 1) els catets són 3 i 4. Per Pitàgores, r^2 és 25.",
                        "Mira o triángulo do debuxo: de C a P(5, 1) os catetos son 3 e 4. Por Pitágoras, r^2 é 25.",
                    ],
                    expression: Some("3^2 + 4^2 = 9 + 16 = 25"),
                },
                StepDef {
                    text: [
                        "The centre is C(2, −3), and the radius is √25 = 5.",
                        "El centro es C(2, −3) y el radio es √25 = 5.",
                        "Zentroa C(2, −3) da, eta erradioa √25 = 5.",
                        "El centre és C(2, −3) i el radi és √25 = 5.",
                        "O centro é C(2, −3) e o raio é √25 = 5.",
                    ],
                    expression: Some("C = (2, −3); r = √25 = 5"),
                },
            ],
            answer: "(2, -3)",
            input: Input::Point,
            lowest_terms: false,
            choices: None,
            figure: Some(circle_example),
        },
        tips: &[[
            "x^2 + y^2 = 9 is the circle with centre (0, 0) and radius 3.",
            "x^2 + y^2 = 9 es la circunferencia de centro (0, 0) y radio 3.",
            "x^2 + y^2 = 9 (0, 0) zentroa eta 3 erradioa dituen zirkunferentzia da.",
            "x^2 + y^2 = 9 és la circumferència de centre (0, 0) i radi 3.",
            "x^2 + y^2 = 9 é a circunferencia de centro (0, 0) e raio 3.",
        ]],
        mistakes: &[
            [
                "Reading the centre with the signs of the brackets: (x − 2)^2 + (y + 3)^2 = 25 has its centre at (2, −3), not (−2, 3).",
                "Leer el centro con los signos de los paréntesis: (x − 2)^2 + (y + 3)^2 = 25 tiene el centro en (2, −3), no en (−2, 3).",
                "Zentroa parentesietako zeinuekin irakurtzea: (x − 2)^2 + (y + 3)^2 = 25 zirkunferentziaren zentroa (2, −3) da, ez (−2, 3).",
                "Llegir el centre amb els signes dels parèntesis: (x − 2)^2 + (y + 3)^2 = 25 té el centre a (2, −3), no a (−2, 3).",
                "Ler o centro cos signos das parénteses: (x − 2)^2 + (y + 3)^2 = 25 ten o centro en (2, −3), non en (−2, 3).",
            ],
            [
                "Giving 25 as the radius: 25 is r^2, so r = 5.",
                "Dar 25 como radio: 25 es r^2, así que r = 5.",
                "25 erradio gisa ematea: 25 r^2 da; beraz, r = 5.",
                "Donar 25 com a radi: 25 és r^2, així que r = 5.",
                "Dar 25 como raio: 25 é r^2, así que r = 5.",
            ],
        ],
    },
    LessonDef {
        key: "vectors_basic",
        intro: [
            "A vector is an arrow written as (x, y): x steps across and y steps up. Vectors are added, subtracted and multiplied by a number coordinate by coordinate.",
            "Un vector es una flecha escrita como (x, y): x pasos en horizontal e y pasos en vertical. Los vectores se suman, se restan y se multiplican por un número coordenada a coordenada.",
            "Bektore bat (x, y) gisa idatzitako gezi bat da: x urrats horizontalean eta y urrats bertikalean. Bektoreak koordenatuz koordenatu batu, kendu eta zenbaki batez biderkatzen dira.",
            "Un vector és una fletxa escrita com a (x, y): x passos en horitzontal i y passos en vertical. Els vectors se sumen, es resten i es multipliquen per un nombre coordenada a coordenada.",
            "Un vector é unha frecha escrita como (x, y): x pasos en horizontal e y pasos en vertical. Os vectores súmanse, réstanse e multiplícanse por un número coordenada a coordenada.",
        ],
        steps: &[
            [
                "u + v: add the x-coordinates, then add the y-coordinates.",
                "u + v: suma las coordenadas x y luego las coordenadas y.",
                "u + v: batu x koordenatuak eta gero y koordenatuak.",
                "u + v: suma les coordenades x i després les coordenades y.",
                "u + v: suma as coordenadas x e despois as coordenadas y.",
            ],
            [
                "3u: multiply both coordinates by 3. 2u − v: first 2u, then subtract v.",
                "3u: multiplica las dos coordenadas por 3. 2u − v: primero 2u y luego resta v.",
                "3u: biderkatu bi koordenatuak 3z. 2u − v: lehenengo 2u, eta gero kendu v.",
                "3u: multiplica les dues coordenades per 3. 2u − v: primer 2u i després resta v.",
                "3u: multiplica as dúas coordenadas por 3. 2u − v: primeiro 2u e despois resta v.",
            ],
            [
                "The vector from A to B is AB = B − A (end minus start).",
                "El vector de A a B es AB = B − A (final menos inicio).",
                "A-tik B-rako bektorea AB = B − A da (amaiera ken hasiera).",
                "El vector d’A a B és AB = B − A (final menys inici).",
                "O vector de A a B é AB = B − A (final menos inicio).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the vector u + v.",
                "Calcula el vector u + v.",
                "Kalkulatu u + v bektorea.",
                "Troba el vector u + v.",
                "Calcula o vector u + v.",
            ],
            expression: "u = (3, −1), v = (2, 4) → u + v = ?",
            steps: &[
                StepDef {
                    text: [
                        "Add the x-coordinates.",
                        "Suma las coordenadas x.",
                        "Batu x koordenatuak.",
                        "Suma les coordenades x.",
                        "Suma as coordenadas x.",
                    ],
                    expression: Some("3 + 2 = 5"),
                },
                StepDef {
                    text: [
                        "Add the y-coordinates.",
                        "Suma las coordenadas y.",
                        "Batu y koordenatuak.",
                        "Suma les coordenades y.",
                        "Suma as coordenadas y.",
                    ],
                    expression: Some("−1 + 4 = 3"),
                },
                StepDef {
                    text: [
                        "So u + v = (5, 3).",
                        "Así que u + v = (5, 3).",
                        "Beraz, u + v = (5, 3).",
                        "Així doncs, u + v = (5, 3).",
                        "Así que u + v = (5, 3).",
                    ],
                    expression: Some("u + v = (5, 3)"),
                },
            ],
            answer: "(5, 3)",
            input: Input::Point,
            lowest_terms: false,
            choices: None,
            figure: Some(vectors_example),
        },
        tips: &[[
            "Draw it: put v at the tip of u; u + v goes from the start of u to the tip of v.",
            "Dibújalo: pon v en la punta de u; u + v va del inicio de u a la punta de v.",
            "Marraztu: jarri v u-ren puntan; u + v u-ren hasieratik v-ren puntaraino doa.",
            "Dibuixa-ho: posa v a la punta d’u; u + v va de l’inici d’u a la punta de v.",
            "Debúxao: pon v na punta de u; u + v vai do inicio de u á punta de v.",
        ]],
        mistakes: &[[
            "Working out AB as A − B: every sign comes out the wrong way. It is B − A.",
            "Calcular AB como A − B: todos los signos salen al revés. Es B − A.",
            "AB A − B gisa kalkulatzea: zeinu guztiak alderantziz ateratzen dira. B − A da.",
            "Calcular AB com A − B: tots els signes surten al revés. És B − A.",
            "Calcular AB como A − B: todos os signos saen ao revés. É B − A.",
        ]],
    },
    LessonDef {
        key: "vector_length_dot",
        intro: [
            "The length (magnitude) of u = (x, y) is |u| = √(x^2 + y^2). The dot product of two vectors is u · v = x₁·x₂ + y₁·y₂.",
            "El módulo (la longitud) de u = (x, y) es |u| = √(x^2 + y^2). El producto escalar de dos vectores es u · v = x₁·x₂ + y₁·y₂.",
            "u = (x, y) bektorearen modulua (luzera) |u| = √(x^2 + y^2) da. Bi bektoreren biderkadura eskalarra u · v = x₁·x₂ + y₁·y₂ da.",
            "El mòdul (la longitud) d’u = (x, y) és |u| = √(x^2 + y^2). El producte escalar de dos vectors és u · v = x₁·x₂ + y₁·y₂.",
            "O módulo (a lonxitude) de u = (x, y) é |u| = √(x^2 + y^2). O produto escalar de dous vectores é u · v = x₁·x₂ + y₁·y₂.",
        ],
        steps: &[
            [
                "Length: square both coordinates, add and take the square root.",
                "Módulo: eleva las dos coordenadas al cuadrado, súmalas y haz la raíz cuadrada.",
                "Modulua: egin bi koordenatuen karratuak, batu eta atera erro karratua.",
                "Mòdul: eleva les dues coordenades al quadrat, suma-les i fes l’arrel quadrada.",
                "Módulo: eleva as dúas coordenadas ao cadrado, súmaas e fai a raíz cadrada.",
            ],
            [
                "Dot product: multiply x by x and y by y, then add the two results.",
                "Producto escalar: multiplica x por x e y por y, y suma los dos resultados.",
                "Biderkadura eskalarra: biderkatu x bider x eta y bider y, eta batu bi emaitzak.",
                "Producte escalar: multiplica x per x i y per y, i suma els dos resultats.",
                "Produto escalar: multiplica x por x e y por y, e suma os dous resultados.",
            ],
            [
                "Two vectors are perpendicular exactly when their dot product is 0.",
                "Dos vectores son perpendiculares justo cuando su producto escalar es 0.",
                "Bi bektore perpendikularrak dira beren biderkadura eskalarra 0 denean, eta orduan bakarrik.",
                "Dos vectors són perpendiculars just quan el seu producte escalar és 0.",
                "Dous vectores son perpendiculares xusto cando o seu produto escalar é 0.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the dot product u · v.",
                "Calcula el producto escalar u · v.",
                "Kalkulatu u · v biderkadura eskalarra.",
                "Calcula el producte escalar u · v.",
                "Calcula o produto escalar u · v.",
            ],
            expression: "u = (2, 3), v = (4, −1) → u · v = ?",
            steps: &[
                StepDef {
                    text: [
                        "Multiply the x-coordinates.",
                        "Multiplica las coordenadas x.",
                        "Biderkatu x koordenatuak.",
                        "Multiplica les coordenades x.",
                        "Multiplica as coordenadas x.",
                    ],
                    expression: Some("2 × 4 = 8"),
                },
                StepDef {
                    text: [
                        "Multiply the y-coordinates.",
                        "Multiplica las coordenadas y.",
                        "Biderkatu y koordenatuak.",
                        "Multiplica les coordenades y.",
                        "Multiplica as coordenadas y.",
                    ],
                    expression: Some("3 × (−1) = −3"),
                },
                StepDef {
                    text: [
                        "Add the two results: u · v = 5.",
                        "Suma los dos resultados: u · v = 5.",
                        "Batu bi emaitzak: u · v = 5.",
                        "Suma els dos resultats: u · v = 5.",
                        "Suma os dous resultados: u · v = 5.",
                    ],
                    expression: Some("8 + (−3) = 5"),
                },
            ],
            answer: "5",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(dot_example),
        },
        tips: &[[
            "u = (3, 4) has length √(9 + 16) = √25 = 5.",
            "u = (3, 4) tiene módulo √(9 + 16) = √25 = 5.",
            "u = (3, 4) bektorearen modulua √(9 + 16) = √25 = 5 da.",
            "u = (3, 4) té mòdul √(9 + 16) = √25 = 5.",
            "u = (3, 4) ten módulo √(9 + 16) = √25 = 5.",
        ]],
        mistakes: &[[
            "Multiplying crosswise (x by y): the dot product pairs x with x and y with y.",
            "Multiplicar en cruz (x por y): el producto escalar empareja x con x e y con y.",
            "Gurutzean biderkatzea (x bider y): biderkadura eskalarrak x x-rekin eta y y-rekin lotzen ditu.",
            "Multiplicar en creu (x per y): el producte escalar aparella x amb x i y amb y.",
            "Multiplicar en cruz (x por y): o produto escalar emparella x con x e y con y.",
        ]],
    },
];
