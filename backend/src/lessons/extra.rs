//! Lessons of the cycle 26 extra skills, each served after the last lesson of its world
//! (`money_change` world 2, `time_clock` world 3, `measurement_units` world 5, `sequences`
//! world 7, `transformations` world 8).

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{Figure, GraphLine, GraphPoint, LineKind};

fn coins_example() -> Figure {
    Figure::Coins { items: vec![500] }
}

fn clock_example() -> Figure {
    Figure::Clock {
        hour: 3,
        minute: 40,
    }
}

fn grid_example() -> Figure {
    let p = |x: f64, y: f64, l: &str| GraphPoint {
        x,
        y,
        label: Some(l.into()),
    };
    Figure::Graph {
        x_range: [-6, 6],
        y_range: [-6, 6],
        x_step: 1,
        y_step: 1,
        poly: None,
        points: vec![p(4.0, 2.0, "A"), p(-2.0, 2.0, "A′")],
        tangent_at: None,
        lines: vec![GraphLine {
            kind: LineKind::Vertical,
            at: 1,
            label: "x = 1".into(),
            slope: None,
        }],
        polygons: vec![],
        circles: vec![],
        vectors: vec![],
        curves: vec![],
        areas: vec![],
        borders: vec![],
    }
}

pub(super) const WORLD2: &[LessonDef] = &[LessonDef {
    key: "money_change",
    intro: [
        "A euro has 100 cents. To add prices or work out the change, think about the euros and the cents.",
        "Un euro tiene 100 céntimos. Para sumar precios o calcular el cambio, piensa en los euros y en los céntimos.",
        "Euro batek 100 zentimo ditu. Prezioak batzeko edo itzulkina kalkulatzeko, pentsatu euroetan eta zentimoetan.",
        "Un euro té 100 cèntims. Per sumar preus o calcular el canvi, pensa en els euros i en els cèntims.",
        "Un euro ten 100 céntimos. Para sumar prezos ou calcular o cambio, pensa nos euros e nos céntimos.",
    ],
    steps: &[
        [
            "1 euro = 100 cents: 0.50 € is 50 cents and 2.05 € is 2 euros and 5 cents.",
            "1 euro = 100 céntimos: 0,50 € son 50 céntimos y 2,05 € son 2 euros y 5 céntimos.",
            "1 euro = 100 zentimo: 0,50 € 50 zentimo dira, eta 2,05 €, 2 euro eta 5 zentimo.",
            "1 euro = 100 cèntims: 0,50 € són 50 cèntims i 2,05 € són 2 euros i 5 cèntims.",
            "1 euro = 100 céntimos: 0,50 € son 50 céntimos e 2,05 € son 2 euros e 5 céntimos.",
        ],
        [
            "To add prices, add the cents; if they make 100 or more, carry 1 euro to the euros.",
            "Para sumar precios, suma los céntimos; si llegan a 100 o más, lleva 1 euro a los euros.",
            "Prezioak batzeko, batu zentimoak; 100 edo gehiago badira, eraman euro 1 euroetara.",
            "Per sumar preus, suma els cèntims; si arriben a 100 o més, porta 1 euro als euros.",
            "Para sumar prezos, suma os céntimos; se chegan a 100 ou máis, leva 1 euro aos euros.",
        ],
        [
            "Change = the money you pay − the price. Count on from the price to the next whole euro, then to the money you paid.",
            "Cambio = el dinero que pagas − el precio. Cuenta desde el precio hasta el siguiente euro entero y luego hasta lo que pagaste.",
            "Itzulkina = ordaintzen duzun dirua − prezioa. Zenbatu preziotik hurrengo euro osora, eta gero ordaindu duzunera.",
            "Canvi = els diners que pagues − el preu. Compta des del preu fins al següent euro sencer i després fins al que has pagat.",
            "Cambio = o diñeiro que pagas − o prezo. Conta desde o prezo ata o seguinte euro enteiro e despois ata o que pagaches.",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "You pay with a 5 € note for something that costs 3.65 €. How much change do you get?",
            "Pagas con un billete de 5 € algo que cuesta 3,65 €. ¿Cuánto te devuelven?",
            "3,65 € balio duen zerbait 5 €-ko billete batekin ordaintzen duzu. Zenbat itzuliko dizute?",
            "Pagues amb un bitllet de 5 € una cosa que costa 3,65 €. Quant et tornen?",
            "Pagas cun billete de 5 € algo que custa 3,65 €. Canto che devolven?",
        ],
        expression: "5.00 € − 3.65 € = ?",
        steps: &[
            StepDef {
                text: [
                    "Count on from 3.65 € to the next whole euro, 4 €: that is 35 cents.",
                    "Cuenta desde 3,65 € hasta el siguiente euro entero, 4 €: son 35 céntimos.",
                    "Zenbatu 3,65 €-tik hurrengo euro osora, 4 €-ra: 35 zentimo dira.",
                    "Compta des de 3,65 € fins al següent euro sencer, 4 €: són 35 cèntims.",
                    "Conta desde 3,65 € ata o seguinte euro enteiro, 4 €: son 35 céntimos.",
                ],
                expression: Some("3.65 € + 0.35 € = 4.00 €"),
            },
            StepDef {
                text: [
                    "From 4 € to the 5 € you paid there is 1 €.",
                    "De 4 € a los 5 € que pagaste hay 1 €.",
                    "4 €-tik ordaindu dituzun 5 €-ra euro 1 dago.",
                    "De 4 € als 5 € que has pagat hi ha 1 €.",
                    "De 4 € aos 5 € que pagaches hai 1 €.",
                ],
                expression: Some("4.00 € + 1.00 € = 5.00 €"),
            },
            StepDef {
                text: [
                    "Add what you counted on: the change is 1.35 €.",
                    "Suma lo que has contado: el cambio es 1,35 €.",
                    "Batu zenbatu duzuna: itzulkina 1,35 € da.",
                    "Suma el que has comptat: el canvi és 1,35 €.",
                    "Suma o que contaches: o cambio é 1,35 €.",
                ],
                expression: Some("0.35 € + 1.00 € = 1.35 €"),
            },
        ],
        answer: "1.35",
        input: Input::Decimal,
        lowest_terms: false,
        choices: None,
        figure: Some(coins_example),
    },
    tips: &[[
        "Check your change: price + change = what you paid (3.65 € + 1.35 € = 5 €).",
        "Comprueba el cambio: precio + cambio = lo que pagaste (3,65 € + 1,35 € = 5 €).",
        "Egiaztatu itzulkina: prezioa + itzulkina = ordaindu duzuna (3,65 € + 1,35 € = 5 €).",
        "Comprova el canvi: preu + canvi = el que has pagat (3,65 € + 1,35 € = 5 €).",
        "Comproba o cambio: prezo + cambio = o que pagaches (3,65 € + 1,35 € = 5 €).",
    ]],
    mistakes: &[[
        "Forgetting the euro you used for the cents: 5 € − 3.65 € is 1.35 €, not 2.35 €.",
        "Olvidar el euro que usaste para los céntimos: 5 € − 3,65 € son 1,35 €, no 2,35 €.",
        "Zentimoetarako erabili duzun euroa ahaztea: 5 € − 3,65 € = 1,35 €, ez 2,35 €.",
        "Oblidar l’euro que has fet servir per als cèntims: 5 € − 3,65 € són 1,35 €, no 2,35 €.",
        "Esquecer o euro que usaches para os céntimos: 5 € − 3,65 € son 1,35 €, non 2,35 €.",
    ]],
}];

pub(super) const WORLD3: &[LessonDef] = &[LessonDef {
    key: "time_clock",
    intro: [
        "A clock has a short hand for the hours and a long hand for the minutes. For the long hand, each number on the face is 5 minutes.",
        "Un reloj tiene una aguja corta para las horas y una larga para los minutos. Para la aguja larga, cada número de la esfera son 5 minutos.",
        "Erloju batek orratz labur bat du orduetarako eta luze bat minutuetarako. Orratz luzearentzat, esferako zenbaki bakoitza 5 minutu da.",
        "Un rellotge té una agulla curta per a les hores i una de llarga per als minuts. Per a l’agulla llarga, cada nombre de l’esfera són 5 minuts.",
        "Un reloxo ten unha agulla curta para as horas e unha longa para os minutos. Para a agulla longa, cada número da esfera son 5 minutos.",
    ],
    steps: &[
        [
            "The hour: look at the short hand. Between two numbers, the hour is the one it has already passed.",
            "La hora: mira la aguja corta. Si está entre dos números, la hora es la del número que ya ha pasado.",
            "Ordua: begiratu orratz laburrari. Bi zenbakiren artean badago, ordua jada gainditu duen zenbakiarena da.",
            "L’hora: mira l’agulla curta. Si és entre dos nombres, l’hora és la del nombre que ja ha passat.",
            "A hora: mira a agulla curta. Se está entre dous números, a hora é a do número que xa pasou.",
        ],
        [
            "The minutes: count in fives from 12 to the number the long hand points at, then add the small marks.",
            "Los minutos: cuenta de 5 en 5 desde el 12 hasta el número que señala la aguja larga y suma las marcas pequeñas.",
            "Minutuak: zenbatu bosnaka 12tik orratz luzeak seinalatzen duen zenbakira, eta batu marka txikiak.",
            "Els minuts: compta de 5 en 5 des del 12 fins al nombre que assenyala l’agulla llarga i suma les marques petites.",
            "Os minutos: conta de 5 en 5 desde o 12 ata o número que sinala a agulla longa e suma as marcas pequenas.",
        ],
        [
            "To add minutes, go to the whole hour first and then add the rest (1 hour = 60 minutes).",
            "Para sumar minutos, ve primero a la hora en punto y después suma el resto (1 hora = 60 minutos).",
            "Minutuak batzeko, joan lehenik ordu puntura, eta gero batu gainerakoa (ordu 1 = 60 minutu).",
            "Per sumar minuts, ves primer a l’hora en punt i després suma la resta (1 hora = 60 minuts).",
            "Para sumar minutos, vai primeiro á hora en punto e despois suma o resto (1 hora = 60 minutos).",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "The clock shows the time now. What time will it be in 25 minutes?",
            "El reloj marca la hora actual. ¿Qué hora será dentro de 25 minutos?",
            "Erlojuak oraingo ordua adierazten du. Zer ordu izango da 25 minutu barru?",
            "El rellotge marca l’hora actual. Quina hora serà d’aquí a 25 minuts?",
            "O reloxo marca a hora actual. Que hora será dentro de 25 minutos?",
        ],
        expression: "+ 25 min = ?",
        steps: &[
            StepDef {
                text: [
                    "The short hand is between 3 and 4 and the long hand points at 8: it is 3:40.",
                    "La aguja corta está entre el 3 y el 4 y la larga señala el 8: son las 3:40.",
                    "Orratz laburra 3aren eta 4aren artean dago, eta luzeak 8a seinalatzen du: 3:40 dira.",
                    "L’agulla curta és entre el 3 i el 4 i la llarga assenyala el 8: són les 3:40.",
                    "A agulla curta está entre o 3 e o 4 e a longa sinala o 8: son as 3:40.",
                ],
                expression: Some("8 × 5 = 40"),
            },
            StepDef {
                text: [
                    "20 minutes take you to the whole hour.",
                    "Con 20 minutos llegas a la hora en punto.",
                    "20 minuturekin ordu puntura iristen zara.",
                    "Amb 20 minuts arribes a l’hora en punt.",
                    "Con 20 minutos chegas á hora en punto.",
                ],
                expression: Some("3:40 + 20 min = 4:00"),
            },
            StepDef {
                text: [
                    "Add the 5 minutes that are left: it will be 4:05.",
                    "Suma los 5 minutos que quedan: serán las 4:05.",
                    "Batu geratzen diren 5 minutuak: 4:05 izango dira.",
                    "Suma els 5 minuts que queden: seran les 4:05.",
                    "Suma os 5 minutos que quedan: serán as 4:05.",
                ],
                expression: Some("4:00 + 5 min = 4:05"),
            },
        ],
        answer: "4:05",
        input: Input::Time,
        lowest_terms: false,
        choices: None,
        figure: Some(clock_example),
    },
    tips: &[[
        "Half past = 30 minutes, quarter past = 15 minutes, quarter to = 45 minutes.",
        "Y media = 30 minutos, y cuarto = 15 minutos, menos cuarto = 45 minutos.",
        "Eta erdiak = 30 minutu, eta laurden = 15 minutu, laurden gutxi = 45 minutu.",
        "I mitja = 30 minuts, i quart = 15 minuts, menys quart = 45 minuts.",
        "E media = 30 minutos, e cuarto = 15 minutos, menos cuarto = 45 minutos.",
    ]],
    mistakes: &[[
        "Taking the hour from the number the short hand is nearest to: at 3:50 it is almost at 4, but the hour is still 3.",
        "Leer la hora del número al que está más cerca la aguja corta: a las 3:50 casi señala el 4, pero la hora sigue siendo las 3.",
        "Ordua orratz laburra gertuen dagoen zenbakitik irakurtzea: 3:50ean ia 4a seinalatzen du, baina ordua 3 da oraindik.",
        "Llegir l’hora del nombre més proper a l’agulla curta: a les 3:50 gairebé assenyala el 4, però l’hora continua sent les 3.",
        "Ler a hora do número máis próximo á agulla curta: ás 3:50 case sinala o 4, pero a hora segue a ser as 3.",
    ]],
}];

pub(super) const WORLD5: &[LessonDef] = &[LessonDef {
    key: "measurement_units",
    intro: [
        "Units of the same kind can be converted: 10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 g = 1 kg, 1000 ml = 1 l and 60 min = 1 h.",
        "Las unidades del mismo tipo se pueden convertir: 10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 g = 1 kg, 1000 ml = 1 l y 60 min = 1 h.",
        "Mota bereko unitateak bihur daitezke: 10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 g = 1 kg, 1000 ml = 1 l eta 60 min = 1 h.",
        "Les unitats del mateix tipus es poden convertir: 10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 g = 1 kg, 1000 ml = 1 l i 60 min = 1 h.",
        "As unidades do mesmo tipo pódense converter: 10 mm = 1 cm, 100 cm = 1 m, 1000 m = 1 km, 1000 g = 1 kg, 1000 ml = 1 l e 60 min = 1 h.",
    ],
    steps: &[
        [
            "From a big unit to a small one, multiply by the factor: there are more of the small units.",
            "De una unidad grande a una pequeña, multiplica por el factor: hay más unidades pequeñas.",
            "Unitate handi batetik txiki batera, biderkatu faktoreaz: unitate txiki gehiago daude.",
            "D’una unitat gran a una de petita, multiplica pel factor: hi ha més unitats petites.",
            "Dunha unidade grande a unha pequena, multiplica polo factor: hai máis unidades pequenas.",
        ],
        [
            "From a small unit to a big one, divide by the factor: 1500 g = 1500 ÷ 1000 kg.",
            "De una unidad pequeña a una grande, divide entre el factor: 1500 g = 1500 ÷ 1000 kg.",
            "Unitate txiki batetik handi batera, zatitu faktoreaz: 1500 g = 1500 ÷ 1000 kg.",
            "D’una unitat petita a una de gran, divideix entre el factor: 1500 g = 1500 ÷ 1000 kg.",
            "Dunha unidade pequena a unha grande, divide entre o factor: 1500 g = 1500 ÷ 1000 kg.",
        ],
        [
            "To add or subtract amounts in different units, write them in the same unit first.",
            "Para sumar o restar cantidades en unidades distintas, escríbelas primero en la misma unidad.",
            "Unitate desberdinetako kantitateak batu edo kentzeko, idatzi lehenik unitate berean.",
            "Per sumar o restar quantitats en unitats diferents, escriu-les primer en la mateixa unitat.",
            "Para sumar ou restar cantidades en unidades distintas, escríbeas primeiro na mesma unidade.",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "Convert the measurement.",
            "Convierte la medida.",
            "Bihurtu neurria.",
            "Converteix la mesura.",
            "Converte a medida.",
        ],
        expression: "3.5 m = ? cm",
        steps: &[
            StepDef {
                text: [
                    "1 m = 100 cm. A centimetre is smaller than a metre, so multiply.",
                    "1 m = 100 cm. El centímetro es más pequeño que el metro, así que multiplica.",
                    "1 m = 100 cm. Zentimetroa metroa baino txikiagoa da; beraz, biderkatu.",
                    "1 m = 100 cm. El centímetre és més petit que el metre, així que multiplica.",
                    "1 m = 100 cm. O centímetro é máis pequeno ca o metro, así que multiplica.",
                ],
                expression: Some("1 m = 100 cm"),
            },
            StepDef {
                text: [
                    "Multiply by 100: the digits move two places to the left.",
                    "Multiplica por 100: las cifras se mueven dos lugares a la izquierda.",
                    "Biderkatu 100ez: zifrak bi leku mugitzen dira ezkerrera.",
                    "Multiplica per 100: les xifres es mouen dos llocs a l’esquerra.",
                    "Multiplica por 100: as cifras móvense dous lugares á esquerda.",
                ],
                expression: Some("3.5 × 100 = 350"),
            },
            StepDef {
                text: [
                    "So 3.5 m = 350 cm.",
                    "Así que 3,5 m = 350 cm.",
                    "Beraz, 3,5 m = 350 cm.",
                    "Per tant, 3,5 m = 350 cm.",
                    "Polo tanto, 3,5 m = 350 cm.",
                ],
                expression: Some("3.5 m = 350 cm"),
            },
        ],
        answer: "350",
        input: Input::Decimal,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[[
        "Multiplying by 10, 100 or 1000 moves the digits 1, 2 or 3 places to the left; dividing moves them to the right.",
        "Multiplicar por 10, 100 o 1000 mueve las cifras 1, 2 o 3 lugares a la izquierda; dividir las mueve a la derecha.",
        "10ez, 100ez edo 1000z biderkatzean zifrak 1, 2 edo 3 leku mugitzen dira ezkerrera; zatitzean, eskuinera.",
        "Multiplicar per 10, 100 o 1000 mou les xifres 1, 2 o 3 llocs a l’esquerra; dividir les mou a la dreta.",
        "Multiplicar por 10, 100 ou 1000 move as cifras 1, 2 ou 3 lugares á esquerda; dividir móveas á dereita.",
    ]],
    mistakes: &[
        [
            "Dividing when you should multiply: 3.5 m is 350 cm, not 0.035 cm.",
            "Dividir cuando hay que multiplicar: 3,5 m son 350 cm, no 0,035 cm.",
            "Biderkatu beharrean zatitzea: 3,5 m = 350 cm, ez 0,035 cm.",
            "Dividir quan cal multiplicar: 3,5 m són 350 cm, no 0,035 cm.",
            "Dividir cando hai que multiplicar: 3,5 m son 350 cm, non 0,035 cm.",
        ],
        [
            "Thinking an hour has 100 minutes: 1.5 h is 90 min, not 150 min.",
            "Pensar que una hora tiene 100 minutos: 1,5 h son 90 min, no 150 min.",
            "Ordu batek 100 minutu dituela pentsatzea: 1,5 h = 90 min, ez 150 min.",
            "Pensar que una hora té 100 minuts: 1,5 h són 90 min, no 150 min.",
            "Pensar que unha hora ten 100 minutos: 1,5 h son 90 min, non 150 min.",
        ],
    ],
}];

pub(super) const WORLD7: &[LessonDef] = &[LessonDef {
    key: "sequences",
    intro: [
        "In an arithmetic sequence you add (or subtract) the same number each time: the difference. Its n-th term is a(n) = difference × n + a number.",
        "En una sucesión aritmética se suma (o se resta) siempre el mismo número: la diferencia. Su término n-ésimo es a(n) = diferencia × n + un número.",
        "Segida aritmetiko batean beti zenbaki bera batzen (edo kentzen) da: diferentzia. Bere n-garren gaia a(n) = diferentzia × n + zenbaki bat da.",
        "En una successió aritmètica sempre se suma (o es resta) el mateix nombre: la diferència. El seu terme n-èsim és a(n) = diferència × n + un nombre.",
        "Nunha sucesión aritmética súmase (ou réstase) sempre o mesmo número: a diferenza. O seu termo n-ésimo é a(n) = diferenza × n + un número.",
    ],
    steps: &[
        [
            "Find the difference: subtract a term from the next one.",
            "Calcula la diferencia: resta un término del siguiente.",
            "Kalkulatu diferentzia: kendu gai bat hurrengoari.",
            "Calcula la diferència: resta un terme del següent.",
            "Calcula a diferenza: resta un termo do seguinte.",
        ],
        [
            "The next term is the last term + the difference.",
            "El siguiente término es el último + la diferencia.",
            "Hurrengo gaia azkena + diferentzia da.",
            "El terme següent és l’últim + la diferència.",
            "O seguinte termo é o último + a diferenza.",
        ],
        [
            "The n-th term is a(n) = dn + c: d is the difference and c = the first term − d.",
            "El término n-ésimo es a(n) = dn + c: d es la diferencia y c = el primer término − d.",
            "n-garren gaia a(n) = dn + c da: d diferentzia da, eta c = lehen gaia − d.",
            "El terme n-èsim és a(n) = dn + c: d és la diferència i c = el primer terme − d.",
            "O termo n-ésimo é a(n) = dn + c: d é a diferenza e c = o primeiro termo − d.",
        ],
        [
            "In a geometric sequence each term is the one before multiplied by the same number (2, 6, 18: × 3).",
            "En una sucesión geométrica cada término es el anterior multiplicado por el mismo número (2, 6, 18: × 3).",
            "Segida geometriko batean gai bakoitza aurrekoa zenbaki berberaz biderkatuta da (2, 6, 18: × 3).",
            "En una successió geomètrica cada terme és l’anterior multiplicat pel mateix nombre (2, 6, 18: × 3).",
            "Nunha sucesión xeométrica cada termo é o anterior multiplicado polo mesmo número (2, 6, 18: × 3).",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "Which formula gives the n-th term of the sequence?",
            "¿Qué fórmula da el término n-ésimo de la sucesión?",
            "Zein formulak ematen du segidaren n-garren gaia?",
            "Quina fórmula dona el terme n-èsim de la successió?",
            "Que fórmula dá o termo n-ésimo da sucesión?",
        ],
        expression: "5, 8, 11, 14 → a(n) = ?",
        steps: &[
            StepDef {
                text: [
                    "The difference is 3.",
                    "La diferencia es 3.",
                    "Diferentzia 3 da.",
                    "La diferència és 3.",
                    "A diferenza é 3.",
                ],
                expression: Some("8 − 5 = 3"),
            },
            StepDef {
                text: [
                    "So a(n) = 3n + c. For n = 1, 3 × 1 = 3, but the first term is 5.",
                    "Así que a(n) = 3n + c. Para n = 1, 3 × 1 = 3, pero el primer término es 5.",
                    "Beraz, a(n) = 3n + c. n = 1 denean, 3 × 1 = 3, baina lehen gaia 5 da.",
                    "Així que a(n) = 3n + c. Per a n = 1, 3 × 1 = 3, però el primer terme és 5.",
                    "Así que a(n) = 3n + c. Para n = 1, 3 × 1 = 3, pero o primeiro termo é 5.",
                ],
                expression: Some("3 × 1 = 3"),
            },
            StepDef {
                text: [
                    "The number to add is c = 5 − 3 = 2.",
                    "El número que hay que sumar es c = 5 − 3 = 2.",
                    "Batu beharreko zenbakia c = 5 − 3 = 2 da.",
                    "El nombre que cal sumar és c = 5 − 3 = 2.",
                    "O número que hai que sumar é c = 5 − 3 = 2.",
                ],
                expression: Some("5 − 3 = 2"),
            },
            StepDef {
                text: [
                    "So a(n) = 3n + 2. Check: a(4) = 3 × 4 + 2 = 14.",
                    "Así que a(n) = 3n + 2. Comprueba: a(4) = 3 × 4 + 2 = 14.",
                    "Beraz, a(n) = 3n + 2. Egiaztatu: a(4) = 3 × 4 + 2 = 14.",
                    "Per tant, a(n) = 3n + 2. Comprova: a(4) = 3 × 4 + 2 = 14.",
                    "Polo tanto, a(n) = 3n + 2. Comproba: a(4) = 3 × 4 + 2 = 14.",
                ],
                expression: Some("a(n) = 3n + 2"),
            },
        ],
        answer: "3n + 2",
        input: Input::Choice,
        lowest_terms: false,
        choices: Some(&["3n + 2", "5n + 3", "3n + 5", "2n + 3"]),
        figure: None,
    },
    tips: &[[
        "Check your formula with a term you know: put n = 1, 2, 3 and compare.",
        "Comprueba la fórmula con un término que conozcas: pon n = 1, 2, 3 y compara.",
        "Egiaztatu formula ezagutzen duzun gai batekin: jarri n = 1, 2, 3 eta alderatu.",
        "Comprova la fórmula amb un terme que coneguis: posa n = 1, 2, 3 i compara.",
        "Comproba a fórmula cun termo que coñezas: pon n = 1, 2, 3 e compara.",
    ]],
    mistakes: &[[
        "Putting the first term before n: for 5, 8, 11 the formula is 3n + 2, not 5n + 3.",
        "Poner el primer término delante de n: para 5, 8, 11 la fórmula es 3n + 2, no 5n + 3.",
        "Lehen gaia n-ren aurrean jartzea: 5, 8, 11 segidarako formula 3n + 2 da, ez 5n + 3.",
        "Posar el primer terme davant de n: per a 5, 8, 11 la fórmula és 3n + 2, no 5n + 3.",
        "Poñer o primeiro termo diante de n: para 5, 8, 11 a fórmula é 3n + 2, non 5n + 3.",
    ]],
}];

pub(super) const WORLD8: &[LessonDef] = &[LessonDef {
    key: "transformations",
    intro: [
        "A transformation moves a point or a shape on the grid. The image gets a prime: A goes to A′.",
        "Una transformación mueve un punto o una figura en la cuadrícula. La imagen lleva una prima: A va a A′.",
        "Transformazio batek puntu bat edo irudi bat mugitzen du sarean. Irudiak koma bat darama: A puntua A′ puntura doa.",
        "Una transformació mou un punt o una figura a la quadrícula. La imatge porta una prima: A va a A′.",
        "Unha transformación move un punto ou unha figura na cuadrícula. A imaxe leva unha prima: A vai a A′.",
    ],
    steps: &[
        [
            "Translation: right or left changes x, up or down changes y.",
            "Traslación: a la derecha o a la izquierda cambia la x; hacia arriba o hacia abajo, la y.",
            "Lekualdaketa: eskuinera edo ezkerrera x aldatzen da; gora edo behera, y.",
            "Translació: a la dreta o a l’esquerra canvia la x; amunt o avall, la y.",
            "Translación: á dereita ou á esquerda cambia a x; cara arriba ou cara abaixo, a y.",
        ],
        [
            "Reflection: the image is as far from the mirror line as the point, on the other side. In the x-axis (x, y) → (x, −y); in the y-axis (x, y) → (−x, y).",
            "Reflexión: la imagen está a la misma distancia de la recta, al otro lado. Respecto del eje x, (x, y) → (x, −y); respecto del eje y, (x, y) → (−x, y).",
            "Islapena: irudia zuzenetik distantzia berera dago, beste aldean. x ardatzarekiko, (x, y) → (x, −y); y ardatzarekiko, (x, y) → (−x, y).",
            "Reflexió: la imatge és a la mateixa distància de la recta, a l’altre costat. Respecte de l’eix x, (x, y) → (x, −y); respecte de l’eix y, (x, y) → (−x, y).",
            "Reflexión: a imaxe está á mesma distancia da recta, ao outro lado. Respecto do eixe x, (x, y) → (x, −y); respecto do eixe y, (x, y) → (−x, y).",
        ],
        [
            "Rotation about the origin: 90° clockwise (x, y) → (y, −x); 90° anticlockwise (x, y) → (−y, x); 180° (x, y) → (−x, −y).",
            "Giro alrededor del origen: 90° en el sentido de las agujas del reloj (x, y) → (y, −x); 90° en sentido contrario (x, y) → (−y, x); 180° (x, y) → (−x, −y).",
            "Biraketa jatorriaren inguruan: 90° erlojuaren orratzen noranzkoan (x, y) → (y, −x); 90° aurkako noranzkoan (x, y) → (−y, x); 180° (x, y) → (−x, −y).",
            "Gir al voltant de l’origen: 90° en el sentit de les agulles del rellotge (x, y) → (y, −x); 90° en sentit contrari (x, y) → (−y, x); 180° (x, y) → (−x, −y).",
            "Xiro arredor da orixe: 90° no sentido das agullas do reloxo (x, y) → (y, −x); 90° en sentido contrario (x, y) → (−y, x); 180° (x, y) → (−x, −y).",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "Reflect A in the line x = 1. What are the coordinates of A′?",
            "Refleja A respecto de la recta x = 1. ¿Cuáles son las coordenadas de A′?",
            "Islatu A x = 1 zuzenarekiko. Zein dira A′ puntuaren koordenatuak?",
            "Reflecteix A respecte de la recta x = 1. Quines són les coordenades de A′?",
            "Reflicte A respecto da recta x = 1. Cales son as coordenadas de A′?",
        ],
        expression: "A(4, 2) → A′ = ?",
        steps: &[
            StepDef {
                text: [
                    "A is 3 squares to the right of the line x = 1.",
                    "A está 3 cuadros a la derecha de la recta x = 1.",
                    "A puntua x = 1 zuzenaren eskuinera dago, 3 laukitara.",
                    "A és 3 quadres a la dreta de la recta x = 1.",
                    "A está 3 cadros á dereita da recta x = 1.",
                ],
                expression: Some("4 − 1 = 3"),
            },
            StepDef {
                text: [
                    "A′ is 3 squares to the left of the line.",
                    "A′ está 3 cuadros a la izquierda de la recta.",
                    "A′ puntua zuzenaren ezkerrera dago, 3 laukitara.",
                    "A′ és 3 quadres a l’esquerra de la recta.",
                    "A′ está 3 cadros á esquerda da recta.",
                ],
                expression: Some("1 − 3 = −2"),
            },
            StepDef {
                text: [
                    "y does not change: A′(−2, 2).",
                    "La y no cambia: A′(−2, 2).",
                    "y ez da aldatzen: A′(−2, 2).",
                    "La y no canvia: A′(−2, 2).",
                    "A y non cambia: A′(−2, 2).",
                ],
                expression: Some("A(4, 2) → A′(−2, 2)"),
            },
        ],
        answer: "(-2, 2)",
        input: Input::Point,
        lowest_terms: false,
        choices: None,
        figure: Some(grid_example),
    },
    tips: &[[
        "Count the squares on the grid to check your answer.",
        "Cuenta los cuadros de la cuadrícula para comprobar tu respuesta.",
        "Zenbatu sareko laukiak zure erantzuna egiaztatzeko.",
        "Compta els quadres de la quadrícula per comprovar la teva resposta.",
        "Conta os cadros da cuadrícula para comprobar a túa resposta.",
    ]],
    mistakes: &[[
        "Reflecting in the wrong line: in a vertical line only x changes, in a horizontal line only y.",
        "Reflejar respecto de la recta equivocada: respecto de una recta vertical solo cambia la x; de una horizontal, solo la y.",
        "Zuzen okerrarekiko islatzea: zuzen bertikal batekiko x bakarrik aldatzen da; horizontal batekiko, y bakarrik.",
        "Reflectir respecte de la recta equivocada: respecte d’una recta vertical només canvia la x; d’una d’horitzontal, només la y.",
        "Reflectir respecto da recta equivocada: respecto dunha recta vertical só cambia a x; dunha horizontal, só a y.",
    ]],
}];
