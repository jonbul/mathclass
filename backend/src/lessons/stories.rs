//! Cycle 45 — everyday word problems, the last lesson of worlds 2, 3, 4, 5, 7 and 8. The method
//! is the same everywhere (read, find the data, choose, calculate, check); what changes is how
//! to choose. Each worked example is one of the skill's own situations (tests check it), so its
//! `expression` is empty: the story is the question.

use super::{ExampleDef, LessonDef, StepDef, T};
use crate::answer::Input;

const READ: T = [
    "Read the whole story slowly. What is happening? What do you have to find out?",
    "Lee la historia entera, despacio. ¿Qué pasa? ¿Qué te preguntan?",
    "Irakurri istorio osoa, lasai. Zer gertatzen da? Zer galdetzen dizute?",
    "Llegeix tota la història, a poc a poc. Què hi passa? Què et pregunten?",
    "Le a historia enteira, amodo. Que pasa? Que che preguntan?",
];
const DATA: T = [
    "Write down the numbers you need and what each one means. Careful: sometimes there is a number you don’t need.",
    "Apunta los números que necesitas y qué significa cada uno. Ojo: a veces hay un número que no hace falta.",
    "Idatzi behar dituzun zenbakiak eta bakoitzak zer esan nahi duen. Kontuz: batzuetan, behar ez den zenbakiren bat egoten da.",
    "Apunta els nombres que necessites i què vol dir cadascun. Compte: de vegades hi ha un nombre que no cal.",
    "Apunta os números que necesitas e que significa cada un. Ollo: ás veces hai un número que non fai falta.",
];
const CALCULATE: T = [
    "Calculate. If there are two steps, do them in order and don’t stop at the first one.",
    "Calcula. Si hay dos pasos, hazlos en orden y no te pares en el primero.",
    "Kalkulatu. Bi urrats badaude, egin ordenan, eta ez gelditu lehenengoan.",
    "Calcula. Si hi ha dos passos, fes-los en ordre i no t’aturis al primer.",
    "Calcula. Se hai dous pasos, faos en orde e non pares no primeiro.",
];
const CHECK: T = [
    "Check that the answer makes sense in the story: could it really be that big or that small?",
    "Comprueba que la respuesta tiene sentido en la historia: ¿puede ser de verdad tan grande o tan pequeña?",
    "Egiaztatu erantzunak zentzua duela istorioan: benetan izan daiteke hain handia edo hain txikia?",
    "Comprova que la resposta té sentit dins la història: de debò pot ser tan gran o tan petita?",
    "Comproba que a resposta ten sentido na historia: pode ser de verdade tan grande ou tan pequena?",
];
const DRAW: T = [
    "A quick drawing or a small table helps you see what is going on.",
    "Un dibujo rápido o una tabla pequeña te ayudan a ver lo que pasa.",
    "Marrazki azkar batek edo taula txiki batek gertatzen dena ikusten laguntzen dizu.",
    "Un dibuix ràpid o una taula petita t’ajuden a veure què passa.",
    "Un debuxo rápido ou unha táboa pequena axúdanche a ver o que pasa.",
];
const STOPPED: T = [
    "Stopping after the first step: read the question again before you answer.",
    "Pararse en el primer paso: vuelve a leer la pregunta antes de responder.",
    "Lehen urratsean gelditzea: irakurri berriro galdera erantzun aurretik.",
    "Aturar-se al primer pas: torna a llegir la pregunta abans de respondre.",
    "Parar no primeiro paso: volve ler a pregunta antes de responder.",
];
const ALL_NUMBERS: T = [
    "Using every number in the story just because it is there.",
    "Usar todos los números de la historia solo porque están ahí.",
    "Istorioko zenbaki guztiak erabiltzea, hor daudelako besterik gabe.",
    "Fer servir tots els nombres de la història només perquè hi són.",
    "Usar todos os números da historia só porque están aí.",
];

pub(super) const WORLD2: &[LessonDef] = &[LessonDef {
    key: "problems_add_sub",
    intro: [
        "Numbers are everywhere: on the bus, at the shop, in your sticker album. A word problem tells you what happens, and you choose the operation.",
        "Los números están en todas partes: en el autobús, en la tienda, en tu álbum de cromos. Un problema te cuenta lo que pasa y tú eliges la operación.",
        "Zenbakiak edonon daude: autobusean, dendan, zure kromo-albumean. Buruketa batek zer gertatzen den kontatzen dizu, eta zuk aukeratzen duzu eragiketa.",
        "Els nombres són pertot arreu: a l’autobús, a la botiga, al teu àlbum de cromos. Un problema t’explica què passa i tu tries l’operació.",
        "Os números están en todas partes: no autobús, na tenda, no teu álbum de cromos. Un problema cóntache o que pasa e ti escolles a operación.",
    ],
    steps: &[
        READ,
        DATA,
        [
            "Choose the operation. More arrive or you put things together: add. Some leave, some are missing, or you compare two amounts: subtract.",
            "Elige la operación. Llegan más o juntas cosas: suma. Se van, faltan o comparas dos cantidades: resta.",
            "Aukeratu eragiketa. Gehiago iristen badira edo gauzak elkartzen badituzu, batu. Joaten badira, falta badira edo bi kopuru alderatzen badituzu, kendu.",
            "Tria l’operació. N’arriben més o ajuntes coses: suma. Se’n van, en falten o compares dues quantitats: resta.",
            "Escolle a operación. Chegan máis ou xuntas cousas: suma. Vanse, faltan ou comparas dúas cantidades: resta.",
        ],
        CALCULATE,
        CHECK,
    ],
    example: ExampleDef {
        prompt: [
            "There are 45 people in a train carriage. At the station, 18 get off and 12 get on. How many people are in the carriage now?",
            "En un vagón de tren van 45 personas. En una estación bajan 18 y suben 12. ¿Cuántas personas van ahora en el vagón?",
            "Tren-bagoi batean 45 pertsona doaz. Geltoki batean 18 jaitsi eta 12 igo dira. Zenbat pertsona doaz orain bagoian?",
            "En un vagó de tren hi van 45 persones. En una estació en baixen 18 i en pugen 12. Quantes persones hi ha ara al vagó?",
            "Nun vagón de tren van 45 persoas. Nunha estación baixan 18 e soben 12. Cantas persoas van agora no vagón?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "18 people get off, so there are fewer: subtract.",
                    "Bajan 18 personas, así que hay menos: resta.",
                    "18 pertsona jaitsi dira; beraz, gutxiago daude: kendu.",
                    "En baixen 18 persones, així que n’hi ha menys: resta.",
                    "Baixan 18 persoas, así que hai menos: resta.",
                ],
                expression: Some("45 − 18 = 27"),
            },
            StepDef {
                text: [
                    "Then 12 get on, so there are more: add.",
                    "Después suben 12, así que hay más: suma.",
                    "Gero 12 igo dira; beraz, gehiago daude: batu.",
                    "Després en pugen 12, així que n’hi ha més: suma.",
                    "Despois soben 12, así que hai máis: suma.",
                ],
                expression: Some("27 + 12 = 39"),
            },
            StepDef {
                text: [
                    "Does it make sense? More people got off than on, so there must be fewer than 45. There are 39 people.",
                    "¿Tiene sentido? Han bajado más de los que han subido, así que tiene que haber menos de 45. Hay 39 personas.",
                    "Zentzua du? Igo direnak baino gehiago jaitsi dira; beraz, 45 baino gutxiago egon behar dute. 39 pertsona daude.",
                    "Té sentit? N’han baixat més dels que han pujat, així que n’hi ha d’haver menys de 45. Hi ha 39 persones.",
                    "Ten sentido? Baixaron máis dos que subiron, así que ten que haber menos de 45. Hai 39 persoas.",
                ],
                expression: None,
            },
        ],
        answer: "39",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        DRAW,
        [
            "Beware of single words: “Ana has 5 more than Leo” does not always mean you add. Think about what is happening.",
            "No te fíes de una sola palabra: «Ana tiene 5 más que Leo» no siempre quiere decir sumar. Piensa en lo que pasa.",
            "Ez fidatu hitz bakar batekin: «Anak Leok baino 5 gehiago ditu» esateak ez du beti batu behar denik esan nahi. Pentsatu zer gertatzen den.",
            "No et refiïs d’una sola paraula: «l’Anna en té 5 més que en Leo» no sempre vol dir sumar. Pensa en el que passa.",
            "Non te fíes dunha soa palabra: «Ana ten 5 máis ca Leo» non sempre quere dicir sumar. Pensa no que pasa.",
        ],
    ],
    mistakes: &[
        [
            "Adding when something is taken away or compared.",
            "Sumar cuando algo se quita o se compara.",
            "Batzea, zerbait kentzen edo alderatzen denean.",
            "Sumar quan es treu o es compara alguna cosa.",
            "Sumar cando algo se quita ou se compara.",
        ],
        STOPPED,
        ALL_NUMBERS,
    ],
}];

pub(super) const WORLD3: &[LessonDef] = &[LessonDef {
    key: "problems_mul_div",
    intro: [
        "Boxes, teams, tickets, costs shared among friends… Many everyday situations are solved by multiplying or dividing, and some need two steps.",
        "Cajas, equipos, entradas, gastos entre amigos… Muchas situaciones del día a día se resuelven multiplicando o dividiendo, y algunas necesitan dos pasos.",
        "Kaxak, taldeak, sarrerak, lagunen arteko gastuak… Eguneroko egoera asko biderkatuz edo zatituz ebazten dira, eta batzuek bi urrats behar dituzte.",
        "Capses, equips, entrades, despeses entre amics… Moltes situacions del dia a dia es resolen multiplicant o dividint, i algunes necessiten dos passos.",
        "Caixas, equipos, entradas, gastos entre amigos… Moitas situacións do día a día resólvense multiplicando ou dividindo, e algunhas necesitan dous pasos.",
    ],
    steps: &[
        READ,
        DATA,
        [
            "Choose the operation. Several equal groups: multiply. Sharing equally, or finding how many groups there are: divide. If some don’t fill a group, look at the remainder.",
            "Elige la operación. Varios grupos iguales: multiplica. Repartir por igual o saber cuántos grupos salen: divide. Si algunos no completan un grupo, fíjate en el resto.",
            "Aukeratu eragiketa. Hainbat talde berdin badaude, biderkatu. Zati berdinetan banatzeko edo zenbat talde ateratzen diren jakiteko, zatitu. Batzuek talderik osatzen ez badute, begiratu hondarrari.",
            "Tria l’operació. Diversos grups iguals: multiplica. Repartir a parts iguals o saber quants grups surten: divideix. Si alguns no completen un grup, fixa’t en el residu.",
            "Escolle a operación. Varios grupos iguais: multiplica. Repartir por igual ou saber cantos grupos saen: divide. Se algúns non completan un grupo, fíxate no resto.",
        ],
        CALCULATE,
        CHECK,
    ],
    example: ExampleDef {
        prompt: [
            "A farm picks 6 crates of oranges with 12 kilos in each crate, and sells 20 kilos. How many kilos are left?",
            "En una huerta recogen 6 cajas de naranjas con 12 kilos en cada caja y venden 20 kilos. ¿Cuántos kilos quedan?",
            "Baserri batean 6 kaxa laranja bildu dituzte, 12 kilokoak, eta 20 kilo saldu dituzte. Zenbat kilo geratzen dira?",
            "En un hort cullen 6 caixes de taronges amb 12 quilos a cada caixa i en venen 20 quilos. Quants quilos queden?",
            "Nunha horta recollen 6 caixas de laranxas con 12 quilos en cada caixa e venden 20 quilos. Cantos quilos quedan?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "There are 6 equal crates: multiply to know how many kilos there are in total.",
                    "Hay 6 cajas iguales: multiplica para saber cuántos kilos hay en total.",
                    "6 kaxa berdin daude: biderkatu, guztira zenbat kilo dauden jakiteko.",
                    "Hi ha 6 caixes iguals: multiplica per saber quants quilos hi ha en total.",
                    "Hai 6 caixas iguais: multiplica para saber cantos quilos hai en total.",
                ],
                expression: Some("6 × 12 = 72"),
            },
            StepDef {
                text: [
                    "They sell 20 kilos: take them away.",
                    "Venden 20 kilos: réstalos.",
                    "20 kilo saldu dituzte: kendu.",
                    "En venen 20 quilos: resta’ls.",
                    "Venden 20 quilos: réstaos.",
                ],
                expression: Some("72 − 20 = 52"),
            },
            StepDef {
                text: [
                    "It makes sense: 52 is less than the 72 kilos they picked. There are 52 kilos left.",
                    "Tiene sentido: 52 es menos que los 72 kilos que recogieron. Quedan 52 kilos.",
                    "Zentzua du: 52 kilo bildutako 72 kiloak baino gutxiago da. 52 kilo geratzen dira.",
                    "Té sentit: 52 és menys que els 72 quilos que han collit. Queden 52 quilos.",
                    "Ten sentido: 52 é menos que os 72 quilos que recolleron. Quedan 52 quilos.",
                ],
                expression: None,
            },
        ],
        answer: "52",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        DRAW,
        [
            "In a division with a remainder, ask yourself what happens to the ones left over. If 13 people travel in cars of 5, two cars are full and the other 3 people need one more.",
            "En una división con resto, pregúntate qué pasa con los que sobran. Si 13 personas viajan en coches de 5, llenan dos coches y las otras 3 necesitan uno más.",
            "Hondarra duen zatiketa batean, galdetu zeure buruari zer gertatzen den soberan daudenekin. 13 pertsona 5 lekuko autoetan badoaz, bi auto betetzen dituzte, eta beste 3 pertsonek beste bat behar dute.",
            "En una divisió amb residu, pregunta’t què passa amb els que sobren. Si 13 persones viatgen en cotxes de 5, omplen dos cotxes i les altres 3 en necessiten un més.",
            "Nunha división con resto, pregúntate que pasa cos que sobran. Se 13 persoas viaxan en coches de 5, enchen dous coches e as outras 3 necesitan un máis.",
        ],
    ],
    mistakes: &[
        [
            "Adding instead of multiplying: 6 crates of 12 kilos are 6 × 12, not 6 + 12.",
            "Sumar en vez de multiplicar: 6 cajas de 12 kilos son 6 × 12, no 6 + 12.",
            "Biderkatu beharrean batzea: 12 kiloko 6 kaxa 6 × 12 dira, ez 6 + 12.",
            "Sumar en comptes de multiplicar: 6 caixes de 12 quilos són 6 × 12, no 6 + 12.",
            "Sumar en vez de multiplicar: 6 caixas de 12 quilos son 6 × 12, non 6 + 12.",
        ],
        STOPPED,
        ALL_NUMBERS,
    ],
}];

pub(super) const WORLD4: &[LessonDef] = &[LessonDef {
    key: "problems_fractions",
    intro: [
        "Half an hour, three quarters of a class, a third of your money: we use fractions all the time without noticing.",
        "Media hora, tres cuartos de la clase, un tercio de tu dinero: usamos fracciones todo el rato sin darnos cuenta.",
        "Ordu erdia, gelako hiru laurdenak, zure diruaren herena: uneoro erabiltzen ditugu zatikiak, konturatu gabe.",
        "Mitja hora, tres quarts de la classe, un terç dels teus diners: fem servir fraccions contínuament sense adonar-nos-en.",
        "Media hora, tres cuartos da clase, un terzo do teu diñeiro: usamos fraccións todo o tempo sen decatarnos.",
    ],
    steps: &[
        READ,
        DATA,
        [
            "Choose what to do. A fraction of an amount: divide by the bottom number and multiply by the top one. Putting parts together or taking them away: add or subtract fractions with the same denominator.",
            "Elige qué hacer. Una fracción de una cantidad: divide entre el número de abajo y multiplica por el de arriba. Juntar o quitar partes: suma o resta fracciones con el mismo denominador.",
            "Aukeratu zer egin. Kopuru baten zatikia kalkulatzeko: zatitu beheko zenbakiaz eta biderkatu goikoaz. Zatiak elkartzeko edo kentzeko: batu edo kendu izendatzaile bereko zatikiak.",
            "Tria què cal fer. Una fracció d’una quantitat: divideix pel nombre de baix i multiplica pel de dalt. Ajuntar o treure parts: suma o resta fraccions amb el mateix denominador.",
            "Escolle que facer. Unha fracción dunha cantidade: divide entre o número de abaixo e multiplica polo de arriba. Xuntar ou quitar partes: suma ou resta fraccións co mesmo denominador.",
        ],
        CALCULATE,
        CHECK,
    ],
    example: ExampleDef {
        prompt: [
            "You have 24 euros and spend 3/4 of your money on a book. How many euros do you have left?",
            "Tienes 24 euros y te gastas 3/4 de tu dinero en un libro. ¿Cuántos euros te quedan?",
            "24 euro dituzu, eta zure diruaren 3/4 gastatu duzu liburu batean. Zenbat euro geratzen zaizkizu?",
            "Tens 24 euros i et gastes 3/4 dels teus diners en un llibre. Quants euros et queden?",
            "Tes 24 euros e gastas 3/4 do teu diñeiro nun libro. Cantos euros che quedan?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "Split the money into 4 equal parts.",
                    "Reparte el dinero en 4 partes iguales.",
                    "Banatu dirua 4 zati berdinetan.",
                    "Reparteix els diners en 4 parts iguals.",
                    "Reparte o diñeiro en 4 partes iguais.",
                ],
                expression: Some("24 ÷ 4 = 6"),
            },
            StepDef {
                text: [
                    "The book costs 3 of those parts.",
                    "El libro cuesta 3 de esas partes.",
                    "Liburuak zati horietako 3 balio ditu.",
                    "El llibre costa 3 d’aquestes parts.",
                    "O libro custa 3 desas partes.",
                ],
                expression: Some("6 × 3 = 18"),
            },
            StepDef {
                text: [
                    "The question is what is left, so subtract.",
                    "Te preguntan lo que queda, así que resta.",
                    "Geratzen dena galdetzen dizute; beraz, kendu.",
                    "Et pregunten què queda, així que resta.",
                    "Pregúntanche o que queda, así que resta.",
                ],
                expression: Some("24 − 18 = 6"),
            },
            StepDef {
                text: [
                    "It makes sense: you spent 3 of the 4 parts, so one part is left, 6 euros.",
                    "Tiene sentido: has gastado 3 de las 4 partes, así que queda una parte, 6 euros.",
                    "Zentzua du: 4 zatietatik 3 gastatu dituzu; beraz, zati bat geratzen da, 6 euro.",
                    "Té sentit: has gastat 3 de les 4 parts, així que en queda una, 6 euros.",
                    "Ten sentido: gastaches 3 das 4 partes, así que queda unha parte, 6 euros.",
                ],
                expression: None,
            },
        ],
        answer: "6",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        [
            "Draw a bar and split it into as many equal pieces as the bottom number says.",
            "Dibuja una barra y divídela en tantos trozos iguales como diga el número de abajo.",
            "Marraztu barra bat eta banatu beheko zenbakiak adina zati berdinetan.",
            "Dibuixa una barra i divideix-la en tants trossos iguals com digui el nombre de baix.",
            "Debuxa unha barra e divídea en tantos anacos iguais como diga o número de abaixo.",
        ],
        [
            "The whole is always 1: if 3/8 is gone, 1 − 3/8 = 5/8 is left.",
            "El total siempre es 1: si falta 3/8, queda 1 − 3/8 = 5/8.",
            "Osoa beti 1 da: 3/8 falta bada, 1 − 3/8 = 5/8 geratzen da.",
            "El total sempre és 1: si en falta 3/8, en queda 1 − 3/8 = 5/8.",
            "O total sempre é 1: se falta 3/8, queda 1 − 3/8 = 5/8.",
        ],
    ],
    mistakes: &[
        [
            "Answering with the part that was used when the question is about what is left (or the other way round).",
            "Responder con la parte usada cuando preguntan por lo que queda (o al revés).",
            "Erabilitako zatiarekin erantzutea, geratzen denaz galdetzen dutenean (edo alderantziz).",
            "Respondre amb la part usada quan pregunten pel que queda (o al revés).",
            "Responder coa parte usada cando preguntan polo que queda (ou ao revés).",
        ],
        [
            "Adding the denominators too: 1/5 + 2/5 is 3/5, not 3/10.",
            "Sumar también los denominadores: 1/5 + 2/5 es 3/5, no 3/10.",
            "Izendatzaileak ere batzea: 1/5 + 2/5 egitean 3/5 ateratzen da, ez 3/10.",
            "Sumar també els denominadors: 1/5 + 2/5 és 3/5, no 3/10.",
            "Sumar tamén os denominadores: 1/5 + 2/5 é 3/5, non 3/10.",
        ],
        STOPPED,
    ],
}];

pub(super) const WORLD5: &[LessonDef] = &[LessonDef {
    key: "problems_percent",
    intro: [
        "Discounts, recipes for more people, mixtures of paint: percentages and proportions help you decide in real life.",
        "Descuentos, recetas para más gente, mezclas de pintura: los porcentajes y las proporciones te ayudan a decidir en la vida real.",
        "Beherapenak, jende gehiagorentzako errezetak, pintura-nahasketak: ehunekoek eta proportzioek bizitza errealean erabakitzen laguntzen dizute.",
        "Descomptes, receptes per a més gent, barreges de pintura: els percentatges i les proporcions t’ajuden a decidir a la vida real.",
        "Descontos, receitas para máis xente, mesturas de pintura: as porcentaxes e as proporcións axúdanche a decidir na vida real.",
    ],
    steps: &[
        READ,
        DATA,
        [
            "Choose what to do. A percentage of an amount: multiply by the percentage and divide by 100. Amounts that grow together: see how many times bigger one is. Different units: write them in the same one.",
            "Elige qué hacer. Un porcentaje de una cantidad: multiplica por el porcentaje y divide entre 100. Cantidades que crecen a la vez: mira cuántas veces mayor es una. Unidades distintas: pásalas a la misma.",
            "Aukeratu zer egin. Kopuru baten ehunekoa kalkulatzeko: biderkatu ehunekoaz eta zatitu 100ez. Batera hazten diren kopuruetan: begiratu zenbat aldiz handiagoa den bat. Unitate desberdinak badaude, idatzi unitate berean.",
            "Tria què cal fer. Un percentatge d’una quantitat: multiplica pel percentatge i divideix per 100. Quantitats que creixen alhora: mira quantes vegades és més gran una. Unitats diferents: passa-les a la mateixa.",
            "Escolle que facer. Unha porcentaxe dunha cantidade: multiplica pola porcentaxe e divide entre 100. Cantidades que medran á vez: mira cantas veces maior é unha. Unidades distintas: pásaas á mesma.",
        ],
        CALCULATE,
        CHECK,
    ],
    example: ExampleDef {
        prompt: [
            "A pair of trainers costs 80 euros and today they are 25% off. How many euros do you pay?",
            "Unas zapatillas cuestan 80 euros y hoy tienen un 25 % de descuento. ¿Cuántos euros pagas?",
            "Zapatila batzuek 80 euro balio dute, eta gaur % 25eko beherapena dute. Zenbat euro ordainduko dituzu?",
            "Unes sabatilles esportives costen 80 euros i avui tenen un 25 % de descompte. Quants euros pagues?",
            "Unhas zapatillas custan 80 euros e hoxe teñen un 25 % de desconto. Cantos euros pagas?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "First work out the discount.",
                    "Calcula primero el descuento.",
                    "Lehenik, kalkulatu beherapena.",
                    "Calcula primer el descompte.",
                    "Calcula primeiro o desconto.",
                ],
                expression: Some("80 × 25 ÷ 100 = 20"),
            },
            StepDef {
                text: [
                    "The discount is taken off the price.",
                    "El descuento se resta del precio.",
                    "Beherapena prezioari kentzen zaio.",
                    "El descompte es resta del preu.",
                    "O desconto réstase do prezo.",
                ],
                expression: Some("80 − 20 = 60"),
            },
            StepDef {
                text: [
                    "It makes sense: with a discount you pay less than 80. You pay 60 euros.",
                    "Tiene sentido: con descuento pagas menos de 80. Pagas 60 euros.",
                    "Zentzua du: beherapenarekin 80 baino gutxiago ordaintzen duzu. 60 euro ordainduko dituzu.",
                    "Té sentit: amb descompte pagues menys de 80. Pagues 60 euros.",
                    "Ten sentido: con desconto pagas menos de 80. Pagas 60 euros.",
                ],
                expression: None,
            },
        ],
        answer: "60",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        [
            "10% is easy: divide by 10. With it you can find 20%, 30% or 5% in your head.",
            "El 10 % es fácil: divide entre 10. Con él puedes sacar el 20 %, el 30 % o el 5 % de cabeza.",
            "% 10 erraza da: zatitu 10ez. Horrekin % 20, % 30 edo % 5 buruz kalkula ditzakezu.",
            "El 10 % és fàcil: divideix per 10. Amb això pots trobar el 20 %, el 30 % o el 5 % de cap.",
            "O 10 % é doado: divide entre 10. Con el podes sacar o 20 %, o 30 % ou o 5 % de cabeza.",
        ],
        [
            "Before you calculate, think whether the answer must be bigger or smaller than the starting number.",
            "Antes de calcular, piensa si la respuesta tiene que ser mayor o menor que el número del principio.",
            "Kalkulatu aurretik, pentsatu erantzunak hasierako zenbakia baino handiagoa ala txikiagoa izan behar duen.",
            "Abans de calcular, pensa si la resposta ha de ser més gran o més petita que el nombre del principi.",
            "Antes de calcular, pensa se a resposta ten que ser maior ou menor ca o número do principio.",
        ],
    ],
    mistakes: &[
        [
            "Subtracting the percentage as if it were euros: 25% off 80 euros is not 80 − 25.",
            "Restar el porcentaje como si fueran euros: un 25 % de descuento sobre 80 euros no es 80 − 25.",
            "Ehunekoa eurotan balego bezala kentzea: 80 euroko prezioan % 25eko beherapena ez da 80 − 25.",
            "Restar el percentatge com si fossin euros: un 25 % de descompte sobre 80 euros no és 80 − 25.",
            "Restar a porcentaxe coma se fosen euros: un 25 % de desconto sobre 80 euros non é 80 − 25.",
        ],
        [
            "Answering with the discount when the question is what you pay.",
            "Responder con el descuento cuando preguntan lo que pagas.",
            "Beherapenarekin erantzutea, zenbat ordaintzen duzun galdetzen dutenean.",
            "Respondre amb el descompte quan pregunten el que pagues.",
            "Responder co desconto cando preguntan o que pagas.",
        ],
        ALL_NUMBERS,
    ],
}];

pub(super) const WORLD7: &[LessonDef] = &[LessonDef {
    key: "problems_equations",
    intro: [
        "In these stories something is hidden: a price, an age, a number of kilometres. Call it x, write what the story says and find it.",
        "En estas historias hay algo escondido: un precio, una edad, unos kilómetros. Llámalo x, escribe lo que cuenta la historia y encuéntralo.",
        "Istorio hauetan zerbait ezkutatuta dago: prezio bat, adin bat, kilometro kopuru bat. Deitu x, idatzi istorioak kontatzen duena eta aurkitu.",
        "En aquestes històries hi ha alguna cosa amagada: un preu, una edat, uns quilòmetres. Anomena-la x, escriu el que explica la història i troba-la.",
        "Nestas historias hai algo agochado: un prezo, unha idade, uns quilómetros. Chámalle x, escribe o que conta a historia e atópao.",
    ],
    steps: &[
        READ,
        [
            "Decide what x is: it is what the question asks for. Write it down, for example “x = kilometres of the ride”.",
            "Decide qué es x: lo que te preguntan. Escríbelo, por ejemplo «x = kilómetros del viaje».",
            "Erabaki zer den x: galdetzen dizutena. Idatzi, adibidez, «x = bidaiaren kilometroak».",
            "Decideix què és x: el que et pregunten. Escriu-ho, per exemple «x = quilòmetres del viatge».",
            "Decide que é x: o que che preguntan. Escríbeo, por exemplo «x = quilómetros da viaxe».",
        ],
        [
            "Turn the story into an equation: “2 euros for each kilometre” is 2x, “plus 4 euros” is + 4, “costs 22 euros” is = 22.",
            "Convierte la historia en una ecuación: «2 euros por cada kilómetro» es 2x, «más 4 euros» es + 4, «cuesta 22 euros» es = 22.",
            "Bihurtu istorioa ekuazio: «2 euro kilometro bakoitzeko» 2x da, «gehi 4 euro» + 4 da, eta «22 euro balio du» = 22 da.",
            "Converteix la història en una equació: «2 euros per cada quilòmetre» és 2x, «més 4 euros» és + 4, «costa 22 euros» és = 22.",
            "Converte a historia nunha ecuación: «2 euros por cada quilómetro» é 2x, «máis 4 euros» é + 4, «custa 22 euros» é = 22.",
        ],
        [
            "Solve it by undoing the operations, the last one first.",
            "Resuélvela deshaciendo las operaciones, empezando por la última.",
            "Ebatzi eragiketak desegin ahala, azkenekotik hasita.",
            "Resol-la desfent les operacions, començant per l’última.",
            "Resólvea desfacendo as operacións, comezando pola última.",
        ],
        [
            "Put your answer back into the story and check that everything fits.",
            "Pon tu respuesta en la historia y comprueba que todo encaja.",
            "Jarri zure erantzuna istorioan eta egiaztatu dena bat datorrela.",
            "Posa la teva resposta a la història i comprova que tot encaixa.",
            "Pon a túa resposta na historia e comproba que todo encaixa.",
        ],
    ],
    example: ExampleDef {
        prompt: [
            "A taxi charges 4 euros to start and 2 euros for each kilometre. A ride costs 22 euros. How many kilometres long is the ride?",
            "Un taxi cobra 4 euros al empezar y 2 euros por cada kilómetro. Un viaje cuesta 22 euros. ¿De cuántos kilómetros es el viaje?",
            "Taxi batek 4 euro kobratzen ditu hasieran, eta 2 euro kilometro bakoitzeko. Bidaia batek 22 euro balio du. Zenbat kilometrokoa da bidaia?",
            "Un taxi cobra 4 euros en començar i 2 euros per cada quilòmetre. Un viatge costa 22 euros. De quants quilòmetres és el viatge?",
            "Un taxi cobra 4 euros ao empezar e 2 euros por cada quilómetro. Unha viaxe custa 22 euros. De cantos quilómetros é a viaxe?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "x is the number of kilometres. Each one costs 2 euros, and there are 4 euros more.",
                    "x son los kilómetros. Cada uno cuesta 2 euros, y hay 4 euros más.",
                    "x kilometro kopurua da. Kilometro bakoitzak 2 euro balio du, eta beste 4 euro daude.",
                    "x són els quilòmetres. Cadascun costa 2 euros, i hi ha 4 euros més.",
                    "x son os quilómetros. Cada un custa 2 euros, e hai 4 euros máis.",
                ],
                expression: Some("2x + 4 = 22"),
            },
            StepDef {
                text: [
                    "Take away the 4 euros charged at the start.",
                    "Quita los 4 euros del principio.",
                    "Kendu hasierako 4 euroak.",
                    "Treu els 4 euros del començament.",
                    "Quita os 4 euros do principio.",
                ],
                expression: Some("22 − 4 = 18"),
            },
            StepDef {
                text: [
                    "Each kilometre costs 2 euros: divide.",
                    "Cada kilómetro cuesta 2 euros: divide.",
                    "Kilometro bakoitzak 2 euro balio du: zatitu.",
                    "Cada quilòmetre costa 2 euros: divideix.",
                    "Cada quilómetro custa 2 euros: divide.",
                ],
                expression: Some("18 ÷ 2 = 9"),
            },
            StepDef {
                text: [
                    "Check: 9 kilometres at 2 euros are 18, plus 4 make 22. The ride is 9 kilometres long.",
                    "Comprueba: 9 kilómetros a 2 euros son 18, más 4 son 22. El viaje es de 9 kilómetros.",
                    "Egiaztatu: 9 kilometro, bakoitza 2 euroan, 18 euro dira; gehi 4, 22. Bidaia 9 kilometrokoa da.",
                    "Comprova: 9 quilòmetres a 2 euros són 18, més 4 fan 22. El viatge és de 9 quilòmetres.",
                    "Comproba: 9 quilómetros a 2 euros son 18, máis 4 son 22. A viaxe é de 9 quilómetros.",
                ],
                expression: Some("2 × 9 + 4 = 22"),
            },
        ],
        answer: "9",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        [
            "If you get stuck, try a number: what would 5 kilometres cost? You will see which operations the story uses.",
            "Si te atascas, prueba con un número: ¿cuánto costarían 5 kilómetros? Así verás qué operaciones usa la historia.",
            "Trabatzen bazara, probatu zenbaki batekin: zenbat balioko lukete 5 kilometrok? Horrela ikusiko duzu zer eragiketa erabiltzen dituen istorioak.",
            "Si t’encalles, prova amb un nombre: quant costarien 5 quilòmetres? Així veuràs quines operacions fa servir la història.",
            "Se te atascas, proba cun número: canto custarían 5 quilómetros? Así verás que operacións usa a historia.",
        ],
        [
            "“3 times as old” is 3x; “3 years older” is x + 3. They are very different!",
            "«El triple de edad» es 3x; «3 años más» es x + 3. ¡No es lo mismo!",
            "«Adina halako hiru» 3x da; «3 urte gehiago», berriz, x + 3. Ez da gauza bera!",
            "«El triple d’edat» és 3x; «3 anys més» és x + 3. No és el mateix!",
            "«O triplo de idade» é 3x; «3 anos máis» é x + 3. Non é o mesmo!",
        ],
    ],
    mistakes: &[
        [
            "Doing the operations of the story instead of undoing them: if something was added, subtract it.",
            "Hacer las operaciones de la historia en vez de deshacerlas: si algo se sumó, réstalo.",
            "Istorioko eragiketak egitea, desegin beharrean: zerbait batu bada, kendu.",
            "Fer les operacions de la història en comptes de desfer-les: si alguna cosa s’ha sumat, resta-la.",
            "Facer as operacións da historia en vez de desfacelas: se algo se sumou, réstao.",
        ],
        STOPPED,
        ALL_NUMBERS,
    ],
}];

pub(super) const WORLD8: &[LessonDef] = &[LessonDef {
    key: "problems_geometry",
    intro: [
        "Fencing a garden, painting a wall, filling a fish tank or taking a shortcut: geometry is all around you.",
        "Vallar un jardín, pintar una pared, llenar un acuario o tomar un atajo: la geometría está a tu alrededor.",
        "Lorategi bat hesitzea, horma bat margotzea, arrainontzi bat betetzea edo lasterbide bat hartzea: geometria zure inguruan dago.",
        "Tancar un jardí, pintar una paret, omplir un aquari o agafar una drecera: la geometria és al teu voltant.",
        "Valar un xardín, pintar unha parede, encher un acuario ou coller un atallo: a xeometría está ao teu arredor.",
    ],
    steps: &[
        READ,
        [
            "Make a sketch and write the measurements on it. Check that they are all in the same unit.",
            "Haz un dibujo y escribe en él las medidas. Mira que estén todas en la misma unidad.",
            "Egin marrazki bat eta idatzi neurriak bertan. Begiratu guztiak unitate berean dauden.",
            "Fes un dibuix i escriu-hi les mides. Mira que estiguin totes en la mateixa unitat.",
            "Fai un debuxo e escribe nel as medidas. Mira que estean todas na mesma unidade.",
        ],
        [
            "Choose. Going round something: perimeter. Covering a surface: area. Filling something: volume. A straight shortcut in a right angle: Pythagoras.",
            "Elige. Rodear algo: perímetro. Cubrir una superficie: área. Llenar algo: volumen. Un atajo recto en una esquina de 90°: Pitágoras.",
            "Aukeratu. Zerbait inguratzeko, perimetroa. Gainazal bat estaltzeko, azalera. Zerbait betetzeko, bolumena. 90°-ko izkina batean lerro zuzenean joateko, Pitagoras.",
            "Tria. Envoltar una cosa: perímetre. Cobrir una superfície: àrea. Omplir una cosa: volum. Una drecera recta en una cantonada de 90°: Pitàgores.",
            "Escolle. Rodear algo: perímetro. Cubrir unha superficie: área. Encher algo: volume. Un atallo recto nunha esquina de 90°: Pitágoras.",
        ],
        CALCULATE,
        CHECK,
    ],
    example: ExampleDef {
        prompt: [
            "A rectangular garden is 15 m long and 10 m wide. It has a square pool with sides of 4 m, and the rest is grass. How many square metres of grass are there?",
            "Un jardín rectangular mide 15 m de largo y 10 m de ancho. Tiene una piscina cuadrada de 4 m de lado y el resto es césped. ¿Cuántos metros cuadrados de césped hay?",
            "Lorategi laukizuzen batek 15 m-ko luzera eta 10 m-ko zabalera ditu. 4 m-ko aldeko igerileku karratu bat dago bertan, eta gainerakoa belarra da. Zenbat metro koadro belar daude?",
            "Un jardí rectangular fa 15 m de llarg i 10 m d’ample. Té una piscina quadrada de 4 m de costat i la resta és gespa. Quants metres quadrats de gespa hi ha?",
            "Un xardín rectangular mide 15 m de longo e 10 m de ancho. Ten unha piscina cadrada de 4 m de lado e o resto é céspede. Cantos metros cadrados de céspede hai?",
        ],
        expression: "",
        steps: &[
            StepDef {
                text: [
                    "Grass covers a surface: we need areas. First, the whole garden.",
                    "El césped cubre una superficie: necesitamos áreas. Primero, el jardín entero.",
                    "Belarrak gainazal bat estaltzen du: azalerak behar ditugu. Lehenik, lorategi osoa.",
                    "La gespa cobreix una superfície: necessitem àrees. Primer, el jardí sencer.",
                    "O céspede cobre unha superficie: necesitamos áreas. Primeiro, o xardín enteiro.",
                ],
                expression: Some("15 × 10 = 150"),
            },
            StepDef {
                text: [
                    "Then the square pool.",
                    "Después, la piscina cuadrada.",
                    "Gero, igerileku karratua.",
                    "Després, la piscina quadrada.",
                    "Despois, a piscina cadrada.",
                ],
                expression: Some("4 × 4 = 16"),
            },
            StepDef {
                text: [
                    "The grass is the garden without the pool.",
                    "El césped es el jardín sin la piscina.",
                    "Belarra igerilekurik gabeko lorategia da.",
                    "La gespa és el jardí sense la piscina.",
                    "O céspede é o xardín sen a piscina.",
                ],
                expression: Some("150 − 16 = 134"),
            },
            StepDef {
                text: [
                    "It makes sense: a little less than the whole garden. There are 134 square metres of grass.",
                    "Tiene sentido: un poco menos que el jardín entero. Hay 134 metros cuadrados de césped.",
                    "Zentzua du: lorategi osoa baino pixka bat gutxiago. 134 metro koadro belar daude.",
                    "Té sentit: una mica menys que el jardí sencer. Hi ha 134 metres quadrats de gespa.",
                    "Ten sentido: un pouco menos ca o xardín enteiro. Hai 134 metros cadrados de céspede.",
                ],
                expression: None,
            },
        ],
        answer: "134",
        input: Input::Integer,
        lowest_terms: false,
        choices: None,
        figure: None,
    },
    tips: &[
        [
            "Look at the unit the question asks for: metres are for lengths, square metres for areas, litres and cubic units for volumes.",
            "Fíjate en la unidad de la pregunta: los metros son para longitudes; los metros cuadrados, para áreas; los litros y las unidades cúbicas, para volúmenes.",
            "Begiratu galderaren unitateari: metroak luzeretarako dira; metro koadroak, azaleretarako; litroak eta unitate kubikoak, bolumenetarako.",
            "Fixa’t en la unitat de la pregunta: els metres són per a longituds; els metres quadrats, per a àrees; els litres i les unitats cúbiques, per a volums.",
            "Fíxate na unidade da pregunta: os metros son para lonxitudes; os metros cadrados, para áreas; os litros e as unidades cúbicas, para volumes.",
        ],
        [
            "The shortcut is always shorter than walking along the two sides, but longer than either of them.",
            "El atajo siempre es más corto que ir por los dos lados, pero más largo que cada uno de ellos.",
            "Lasterbidea beti da bi aldeetatik joatea baino laburragoa, baina alde bakoitza baino luzeagoa.",
            "La drecera sempre és més curta que anar pels dos costats, però més llarga que cadascun d’ells.",
            "O atallo sempre é máis curto ca ir polos dous lados, pero máis longo ca cada un deles.",
        ],
    ],
    mistakes: &[
        [
            "Mixing up perimeter and area: a fence goes round (perimeter), a carpet covers (area).",
            "Confundir perímetro y área: una valla rodea (perímetro), una moqueta cubre (área).",
            "Perimetroa eta azalera nahastea: hesi batek inguratu egiten du (perimetroa); moketa batek, estali (azalera).",
            "Confondre perímetre i àrea: una tanca envolta (perímetre), una moqueta cobreix (àrea).",
            "Confundir perímetro e área: un valado rodea (perímetro), unha moqueta cobre (área).",
        ],
        STOPPED,
        ALL_NUMBERS,
    ],
}];
