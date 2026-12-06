//! World 2 — addition and subtraction.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ add_within_20
    LessonDef {
        key: "add_within_20",
        intro: [
            "Adding means putting together. A good trick for sums that go past 10 is to make a ten first.",
            "Sumar es juntar. Un buen truco para las sumas que pasan de 10 es completar primero una decena.",
            "Batzea elkartzea da. 10etik gorako batuketetarako trikimailu ona: lehenik, osatu hamarreko bat.",
            "Sumar és ajuntar. Un bon truc per a les sumes que passen de 10 és completar primer una desena.",
            "Sumar é xuntar. Un bo truco para as sumas que pasan de 10 é completar primeiro unha decena.",
        ],
        steps: &[
            [
                "Start from the bigger number.",
                "Empieza por el número mayor.",
                "Hasi zenbaki handienetik.",
                "Comença pel nombre més gran.",
                "Comeza polo número maior.",
            ],
            [
                "Split the other number so that you reach 10 first.",
                "Descompón el otro número para llegar primero a 10.",
                "Deskonposatu beste zenbakia, lehenik 10era iristeko.",
                "Descompon l’altre nombre per arribar primer a 10.",
                "Descompón o outro número para chegar primeiro a 10.",
            ],
            [
                "Add what is left to 10.",
                "Suma a 10 lo que queda.",
                "Batu 10i geratzen dena.",
                "Suma a 10 el que queda.",
                "Súmalle a 10 o que queda.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "8 + 5 = ?",
            steps: &[
                StepDef {
                    text: [
                        "8 needs 2 to reach 10, so split 5 into 2 and 3.",
                        "Al 8 le faltan 2 para llegar a 10, así que descompón el 5 en 2 y 3.",
                        "8ri 2 falta zaizkio 10era iristeko; beraz, deskonposatu 5, 2 eta 3 eginez.",
                        "Al 8 li’n falten 2 per arribar a 10; per tant, descompon el 5 en 2 i 3.",
                        "Ao 8 fáltanlle 2 para chegar a 10; polo tanto, descompón o 5 en 2 e 3.",
                    ],
                    expression: Some("5 = 2 + 3"),
                },
                StepDef {
                    text: [
                        "Make the ten.",
                        "Completa la decena.",
                        "Osatu hamarrekoa.",
                        "Completa la desena.",
                        "Completa a decena.",
                    ],
                    expression: Some("8 + 2 = 10"),
                },
                StepDef {
                    text: [
                        "Add the 3 that are left.",
                        "Suma los 3 que quedan.",
                        "Batu geratzen diren 3ak.",
                        "Suma els 3 que queden.",
                        "Suma os 3 que quedan.",
                    ],
                    expression: Some("10 + 3 = 13"),
                },
                StepDef {
                    text: [
                        "So 8 + 5 = 13.",
                        "Así que 8 + 5 = 13.",
                        "Beraz, 8 + 5 = 13.",
                        "Per tant, 8 + 5 = 13.",
                        "Polo tanto, 8 + 5 = 13.",
                    ],
                    expression: Some("8 + 5 = 13"),
                },
            ],
            answer: "13",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "Learn the pairs that make 10: 1 + 9, 2 + 8, 3 + 7, 4 + 6, 5 + 5.",
                "Apréndete las parejas que suman 10: 1 + 9, 2 + 8, 3 + 7, 4 + 6, 5 + 5.",
                "Ikasi 10 ematen duten bikoteak: 1 + 9, 2 + 8, 3 + 7, 4 + 6, 5 + 5.",
                "Aprèn-te les parelles que sumen 10: 1 + 9, 2 + 8, 3 + 7, 4 + 6, 5 + 5.",
                "Aprende as parellas que suman 10: 1 + 9, 2 + 8, 3 + 7, 4 + 6, 5 + 5.",
            ],
            [
                "The order doesn't matter: 3 + 8 = 8 + 3, so start with the bigger number.",
                "El orden no importa: 3 + 8 = 8 + 3, así que empieza por el mayor.",
                "Ordenak ez du axola: 3 + 8 = 8 + 3; beraz, hasi handienetik.",
                "L’ordre no importa: 3 + 8 = 8 + 3; per tant, comença pel més gran.",
                "A orde non importa: 3 + 8 = 8 + 3; polo tanto, comeza polo maior.",
            ],
        ],
        mistakes: &[[
            "Forgetting the ten: 8 + 5 is not 3. It is 1 ten and 3 ones, 13.",
            "Olvidarse de la decena: 8 + 5 no es 3. Es 1 decena y 3 unidades, 13.",
            "Hamarrekoa ahaztea: 8 + 5 ez da 3. Hamarreko 1 eta 3 unitate dira, 13.",
            "Oblidar-se de la desena: 8 + 5 no és 3. És 1 desena i 3 unitats, 13.",
            "Esquecer a decena: 8 + 5 non é 3. É 1 decena e 3 unidades, 13.",
        ]],
    },
    // ------------------------------------------------------------------ sub_within_20
    LessonDef {
        key: "sub_within_20",
        intro: [
            "Subtracting means taking away. To subtract across 10, go down to 10 first.",
            "Restar es quitar. Para restar pasando por el 10, baja primero hasta 10.",
            "Kentzea zerbait kendu edo gutxitzea da. 10a zeharkatzen duten kenketetan, jaitsi lehenik 10era.",
            "Restar és treure. Per restar passant pel 10, baixa primer fins a 10.",
            "Restar é quitar. Para restar pasando polo 10, baixa primeiro ata 10.",
        ],
        steps: &[
            [
                "Take away just enough to land on 10.",
                "Quita lo justo para quedarte en 10.",
                "Kendu behar adina, 10ean geratzeko.",
                "Treu el just per quedar-te en 10.",
                "Quita o xusto para quedar en 10.",
            ],
            [
                "Then take away what is still left to subtract.",
                "Después quita lo que todavía falta por restar.",
                "Gero, kendu kentzeko geratzen dena.",
                "Després treu el que encara falta per restar.",
                "Despois quita o que aínda falta por restar.",
            ],
            [
                "Check with an addition: the answer + what you took away = the starting number.",
                "Comprueba con una suma: el resultado + lo que has quitado = el número del principio.",
                "Egiaztatu batuketa batekin: emaitza + kendu duzuna = hasierako zenbakia.",
                "Comprova-ho amb una suma: el resultat + el que has tret = el nombre del principi.",
                "Compróbao cunha suma: o resultado + o que quitaches = o número do principio.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "13 − 5 = ?",
            steps: &[
                StepDef {
                    text: [
                        "From 13 to 10 there are 3, so split 5 into 3 and 2.",
                        "De 13 a 10 hay 3, así que descompón el 5 en 3 y 2.",
                        "13tik 10era 3 daude; beraz, deskonposatu 5, 3 eta 2 eginez.",
                        "De 13 a 10 n’hi ha 3; per tant, descompon el 5 en 3 i 2.",
                        "De 13 a 10 hai 3; polo tanto, descompón o 5 en 3 e 2.",
                    ],
                    expression: Some("5 = 3 + 2"),
                },
                StepDef {
                    text: [
                        "First go down to 10.",
                        "Primero baja hasta 10.",
                        "Lehenik, jaitsi 10era.",
                        "Primer baixa fins a 10.",
                        "Primeiro baixa ata 10.",
                    ],
                    expression: Some("13 − 3 = 10"),
                },
                StepDef {
                    text: [
                        "Then take away the 2 that are left.",
                        "Después quita los 2 que quedan.",
                        "Gero, kendu geratzen diren 2ak.",
                        "Després treu els 2 que queden.",
                        "Despois quita os 2 que quedan.",
                    ],
                    expression: Some("10 − 2 = 8"),
                },
                StepDef {
                    text: [
                        "Check: 8 + 5 = 13. So 13 − 5 = 8.",
                        "Comprueba: 8 + 5 = 13. Así que 13 − 5 = 8.",
                        "Egiaztatu: 8 + 5 = 13. Beraz, 13 − 5 = 8.",
                        "Comprova-ho: 8 + 5 = 13. Per tant, 13 − 5 = 8.",
                        "Compróbao: 8 + 5 = 13. Polo tanto, 13 − 5 = 8.",
                    ],
                    expression: Some("8 + 5 = 13; 13 − 5 = 8"),
                },
            ],
            answer: "8",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Subtraction is the opposite of addition: if 8 + 5 = 13, then 13 − 5 = 8 and 13 − 8 = 5.",
            "La resta es lo contrario de la suma: si 8 + 5 = 13, entonces 13 − 5 = 8 y 13 − 8 = 5.",
            "Kenketa batuketaren alderantzizkoa da: 8 + 5 = 13 bada, orduan 13 − 5 = 8 eta 13 − 8 = 5.",
            "La resta és el contrari de la suma: si 8 + 5 = 13, aleshores 13 − 5 = 8 i 13 − 8 = 5.",
            "A resta é o contrario da suma: se 8 + 5 = 13, entón 13 − 5 = 8 e 13 − 8 = 5.",
        ]],
        mistakes: &[[
            "Swapping the ones: in 13 − 5 you can't do 5 − 3. Go down to 10 first.",
            "Darle la vuelta a las unidades: en 13 − 5 no vale hacer 5 − 3. Baja primero hasta 10.",
            "Unitateak trukatzea: 13 − 5 eragiketan ezin da 5 − 3 egin. Jaitsi lehenik 10era.",
            "Girar les unitats: a 13 − 5 no val fer 5 − 3. Baixa primer fins a 10.",
            "Darlle a volta ás unidades: en 13 − 5 non vale facer 5 − 3. Baixa primeiro ata 10.",
        ]],
    },
    // ------------------------------------------------------------------ add_within_100
    LessonDef {
        key: "add_within_100",
        intro: [
            "To add two-digit numbers, add the ones and the tens separately. If the ones make 10 or more, carry a ten.",
            "Para sumar números de dos cifras, suma por separado las unidades y las decenas. Si las unidades llegan a 10 o más, te llevas una decena.",
            "Bi zifrako zenbakiak batzeko, batu bereiz unitateak eta hamarrekoak. Unitateek 10 edo gehiago ematen badute, eraman hamarreko bat.",
            "Per sumar nombres de dues xifres, suma per separat les unitats i les desenes. Si les unitats arriben a 10 o més, te n’emportes una desena.",
            "Para sumar números de dúas cifras, suma por separado as unidades e as decenas. Se as unidades chegan a 10 ou máis, levas unha decena.",
        ],
        steps: &[
            [
                "Line up the numbers: ones under ones, tens under tens.",
                "Coloca los números: unidades debajo de unidades y decenas debajo de decenas.",
                "Kokatu zenbakiak: unitateak unitateen azpian, eta hamarrekoak hamarrekoen azpian.",
                "Col·loca els nombres: unitats sota unitats i desenes sota desenes.",
                "Coloca os números: unidades debaixo de unidades e decenas debaixo de decenas.",
            ],
            [
                "Add the ones. If you get 10 or more, write the ones digit and carry 1 ten.",
                "Suma las unidades. Si te da 10 o más, escribe la cifra de las unidades y llévate 1 decena.",
                "Batu unitateak. 10 edo gehiago ematen badu, idatzi unitateen zifra eta eraman hamarreko 1.",
                "Suma les unitats. Si et dona 10 o més, escriu la xifra de les unitats i emporta’t 1 desena.",
                "Suma as unidades. Se che dá 10 ou máis, escribe a cifra das unidades e leva 1 decena.",
            ],
            [
                "Add the tens, and don't forget the ten you carried.",
                "Suma las decenas sin olvidar la decena que te llevabas.",
                "Batu hamarrekoak, eta ez ahaztu eraman duzun hamarrekoa.",
                "Suma les desenes sense oblidar la desena que t’emportaves.",
                "Suma as decenas sen esquecer a decena que levabas.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "47 + 38 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Add the ones.",
                        "Suma las unidades.",
                        "Batu unitateak.",
                        "Suma les unitats.",
                        "Suma as unidades.",
                    ],
                    expression: Some("7 + 8 = 15"),
                },
                StepDef {
                    text: [
                        "15 is 1 ten and 5 ones: write 5 and carry 1 ten.",
                        "15 es 1 decena y 5 unidades: escribe 5 y te llevas 1 decena.",
                        "15 = hamarreko 1 eta 5 unitate: idatzi 5 eta eraman hamarreko 1.",
                        "15 és 1 desena i 5 unitats: escriu 5 i te n’emportes 1 desena.",
                        "15 é 1 decena e 5 unidades: escribe 5 e levas 1 decena.",
                    ],
                    expression: Some("15 = 10 + 5"),
                },
                StepDef {
                    text: [
                        "Add the tens, with the ten you carried.",
                        "Suma las decenas, con la que te llevabas.",
                        "Batu hamarrekoak, eraman duzunarekin batera.",
                        "Suma les desenes, amb la que t’emportaves.",
                        "Suma as decenas, coa que levabas.",
                    ],
                    expression: Some("4 + 3 + 1 = 8"),
                },
                StepDef {
                    text: [
                        "8 tens and 5 ones: 85.",
                        "8 decenas y 5 unidades: 85.",
                        "8 hamarreko eta 5 unitate: 85.",
                        "8 desenes i 5 unitats: 85.",
                        "8 decenas e 5 unidades: 85.",
                    ],
                    expression: Some("47 + 38 = 85"),
                },
            ],
            answer: "85",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Estimate to check: 47 + 38 is about 50 + 40 = 90, so 85 makes sense.",
            "Haz una estimación para comprobar: 47 + 38 es más o menos 50 + 40 = 90, así que 85 tiene sentido.",
            "Egin estimazio bat egiaztatzeko: 47 + 38 gutxi gorabehera 50 + 40 = 90 da; beraz, 85 zentzuzkoa da.",
            "Fes una estimació per comprovar-ho: 47 + 38 és més o menys 50 + 40 = 90; per tant, 85 té sentit.",
            "Fai unha estimación para comprobalo: 47 + 38 é máis ou menos 50 + 40 = 90; polo tanto, 85 ten sentido.",
        ]],
        mistakes: &[
            [
                "Forgetting the carried ten: 47 + 38 is not 75.",
                "Olvidar la decena que te llevas: 47 + 38 no es 75.",
                "Eraman beharreko hamarrekoa ahaztea: 47 + 38 ez da 75.",
                "Oblidar la desena que t’emportes: 47 + 38 no és 75.",
                "Esquecer a decena que levas: 47 + 38 non é 75.",
            ],
            [
                "Writing the whole 15 in the answer (715). Write only the 5 and carry the 1.",
                "Escribir el 15 entero en el resultado (715). Escribe solo el 5 y llévate el 1.",
                "15 osoa idaztea emaitzan (715). Idatzi 5 bakarrik, eta eraman 1.",
                "Escriure el 15 sencer al resultat (715). Escriu només el 5 i emporta’t l’1.",
                "Escribir o 15 enteiro no resultado (715). Escribe só o 5 e leva o 1.",
            ],
        ],
    },
    // ------------------------------------------------------------------ sub_within_100
    LessonDef {
        key: "sub_within_100",
        intro: [
            "To subtract two-digit numbers, subtract the ones and then the tens. If the top ones digit is smaller, borrow a ten.",
            "Para restar números de dos cifras, resta las unidades y después las decenas. Si la cifra de arriba de las unidades es menor, pide prestada una decena.",
            "Bi zifrako zenbakiak kentzeko, kendu unitateak eta gero hamarrekoak. Goiko unitateen zifra txikiagoa bada, hartu hamarreko bat maileguan.",
            "Per restar nombres de dues xifres, resta les unitats i després les desenes. Si la xifra de dalt de les unitats és més petita, demana una desena.",
            "Para restar números de dúas cifras, resta as unidades e despois as decenas. Se a cifra de arriba das unidades é menor, pide prestada unha decena.",
        ],
        steps: &[
            [
                "Start with the ones: top digit minus bottom digit.",
                "Empieza por las unidades: la cifra de arriba menos la de abajo.",
                "Hasi unitateekin: goiko zifra ken beheko zifra.",
                "Comença per les unitats: la xifra de dalt menys la de baix.",
                "Comeza polas unidades: a cifra de arriba menos a de abaixo.",
            ],
            [
                "If the top digit is smaller, borrow 1 ten: the ones get 10 more and the tens go down by 1.",
                "Si la cifra de arriba es menor, pide 1 decena: las unidades tienen 10 más y las decenas bajan 1.",
                "Goiko zifra txikiagoa bada, hartu hamarreko 1 maileguan: unitateek 10 gehiago dituzte, eta hamarrekoak bat jaisten dira.",
                "Si la xifra de dalt és més petita, demana 1 desena: les unitats tenen 10 més i les desenes baixen 1.",
                "Se a cifra de arriba é menor, pide 1 decena: as unidades teñen 10 máis e as decenas baixan 1.",
            ],
            [
                "Subtract the tens (one less if you borrowed).",
                "Resta las decenas (una menos si has pedido prestado).",
                "Kendu hamarrekoak (bat gutxiago, mailegua hartu baduzu).",
                "Resta les desenes (una menys si n’has demanat).",
                "Resta as decenas (unha menos se pediches prestado).",
            ],
            [
                "Check with an addition.",
                "Comprueba con una suma.",
                "Egiaztatu batuketa batekin.",
                "Comprova-ho amb una suma.",
                "Compróbao cunha suma.",
            ],
        ],
        example: ExampleDef {
            prompt: ["Solve", "Resuelve", "Ebatzi", "Resol", "Resolve"],
            expression: "52 − 27 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Ones: 2 − 7 can't be done, so borrow 1 ten.",
                        "Unidades: 2 − 7 no se puede, así que pide 1 decena.",
                        "Unitateak: 2 − 7 ezin da egin; beraz, hartu hamarreko 1 maileguan.",
                        "Unitats: 2 − 7 no es pot fer; per tant, demana 1 desena.",
                        "Unidades: 2 − 7 non se pode facer; polo tanto, pide 1 decena.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "The 2 ones become 12, and 5 tens become 4 tens.",
                        "Las 2 unidades pasan a ser 12, y las 5 decenas pasan a ser 4.",
                        "2 unitateak 12 bihurtzen dira, eta 5 hamarrekoak, 4.",
                        "Les 2 unitats passen a ser 12, i les 5 desenes passen a ser 4.",
                        "As 2 unidades pasan a ser 12, e as 5 decenas pasan a ser 4.",
                    ],
                    expression: Some("52 = 40 + 12"),
                },
                StepDef {
                    text: [
                        "Subtract the ones.",
                        "Resta las unidades.",
                        "Kendu unitateak.",
                        "Resta les unitats.",
                        "Resta as unidades.",
                    ],
                    expression: Some("12 − 7 = 5"),
                },
                StepDef {
                    text: [
                        "Subtract the tens.",
                        "Resta las decenas.",
                        "Kendu hamarrekoak.",
                        "Resta les desenes.",
                        "Resta as decenas.",
                    ],
                    expression: Some("4 − 2 = 2"),
                },
                StepDef {
                    text: [
                        "So 52 − 27 = 25. Check: 25 + 27 = 52.",
                        "Así que 52 − 27 = 25. Comprueba: 25 + 27 = 52.",
                        "Beraz, 52 − 27 = 25. Egiaztatu: 25 + 27 = 52.",
                        "Per tant, 52 − 27 = 25. Comprova-ho: 25 + 27 = 52.",
                        "Polo tanto, 52 − 27 = 25. Compróbao: 25 + 27 = 52.",
                    ],
                    expression: Some("52 − 27 = 25; 25 + 27 = 52"),
                },
            ],
            answer: "25",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check with an addition: the answer + the number you subtracted = the first number.",
            "Comprueba con una suma: el resultado + el número que restas = el primer número.",
            "Egiaztatu batuketa batekin: emaitza + kendu duzun zenbakia = lehen zenbakia.",
            "Comprova-ho amb una suma: el resultat + el nombre que restes = el primer nombre.",
            "Compróbao cunha suma: o resultado + o número que restas = o primeiro número.",
        ]],
        mistakes: &[
            [
                "Subtracting the smaller digit from the bigger one (7 − 2) instead of borrowing: 52 − 27 is not 35.",
                "Restar la cifra pequeña de la grande (7 − 2) en lugar de pedir prestado: 52 − 27 no es 35.",
                "Zifra txikia handitik kentzea (7 − 2), mailegua hartu beharrean: 52 − 27 ez da 35.",
                "Restar la xifra petita de la gran (7 − 2) en lloc de demanar una desena: 52 − 27 no és 35.",
                "Restar a cifra pequena da grande (7 − 2) en vez de pedir prestado: 52 − 27 non é 35.",
            ],
            [
                "Borrowing for the ones but forgetting to take 1 away from the tens.",
                "Pedir prestado para las unidades pero olvidar quitar 1 a las decenas.",
                "Unitateetarako mailegua hartu, baina hamarrekoei 1 kentzea ahaztea.",
                "Demanar una desena per a les unitats però oblidar treure’n 1 de les desenes.",
                "Pedir prestado para as unidades pero esquecer quitarlles 1 ás decenas.",
            ],
        ],
    },
    // ------------------------------------------------------------------ missing_number
    LessonDef {
        key: "missing_number",
        intro: [
            "In these problems one number is hidden behind a ?. Use the opposite operation to find it.",
            "En estos problemas hay un número escondido detrás de un ?. Usa la operación contraria para encontrarlo.",
            "Ariketa hauetan, zenbaki bat ? baten atzean ezkutatuta dago. Erabili alderantzizko eragiketa hura aurkitzeko.",
            "En aquests problemes hi ha un nombre amagat darrere d’un ?. Fes servir l’operació contrària per trobar-lo.",
            "Nestes problemas hai un número agochado detrás dun ?. Usa a operación contraria para atopalo.",
        ],
        steps: &[
            [
                "If a part of a sum is missing, subtract: total − the part you know.",
                "Si falta una parte de una suma, resta: total − la parte que conoces.",
                "Batuketa baten zati bat falta bada, kendu: guztira − ezagutzen duzun zatia.",
                "Si falta una part d’una suma, resta: total − la part que coneixes.",
                "Se falta unha parte dunha suma, resta: total − a parte que coñeces.",
            ],
            [
                "If the first number of a subtraction is missing (? − 4 = 9), add: 9 + 4.",
                "Si falta el primer número de una resta (? − 4 = 9), suma: 9 + 4.",
                "Kenketa baten lehen zenbakia falta bada (? − 4 = 9), batu: 9 + 4.",
                "Si falta el primer nombre d’una resta (? − 4 = 9), suma: 9 + 4.",
                "Se falta o primeiro número dunha resta (? − 4 = 9), suma: 9 + 4.",
            ],
            [
                "If what you take away is missing (12 − ? = 5), subtract: 12 − 5.",
                "Si falta lo que se quita (12 − ? = 5), resta: 12 − 5.",
                "Kentzen dena falta bada (12 − ? = 5), kendu: 12 − 5.",
                "Si falta el que es treu (12 − ? = 5), resta: 12 − 5.",
                "Se falta o que se quita (12 − ? = 5), resta: 12 − 5.",
            ],
            [
                "Always check by putting the number in place of the ?.",
                "Comprueba siempre poniendo el número en el lugar del ?.",
                "Egiaztatu beti, zenbakia ? ikurraren tokian jarriz.",
                "Comprova sempre posant el nombre al lloc del ?.",
                "Comproba sempre poñendo o número no lugar do ?.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Which number is missing?",
                "¿Qué número falta?",
                "Zein zenbaki falta da?",
                "Quin nombre falta?",
                "Que número falta?",
            ],
            expression: "7 + ? = 15",
            steps: &[
                StepDef {
                    text: [
                        "We need what has to be added to 7 to make 15.",
                        "Buscamos lo que hay que sumar a 7 para llegar a 15.",
                        "15 lortzeko 7ri batu behar zaiona bilatzen ari gara.",
                        "Busquem el que cal sumar a 7 per arribar a 15.",
                        "Buscamos o que hai que sumar a 7 para chegar a 15.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Subtract the part you know from the total.",
                        "Resta al total la parte que conoces.",
                        "Kendu guztirakoari ezagutzen duzun zatia.",
                        "Resta al total la part que coneixes.",
                        "Réstalle ao total a parte que coñeces.",
                    ],
                    expression: Some("15 − 7 = 8"),
                },
                StepDef {
                    text: [
                        "Check: 7 + 8 = 15. The missing number is 8.",
                        "Comprueba: 7 + 8 = 15. El número que falta es 8.",
                        "Egiaztatu: 7 + 8 = 15. Falta den zenbakia 8 da.",
                        "Comprova-ho: 7 + 8 = 15. El nombre que falta és 8.",
                        "Compróbao: 7 + 8 = 15. O número que falta é 8.",
                    ],
                    expression: Some("7 + 8 = 15"),
                },
            ],
            answer: "8",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Think of a number line: how many steps are there from 7 to 15?",
            "Piensa en una recta numérica: ¿cuántos pasos hay de 7 a 15?",
            "Pentsatu zenbaki-zuzen batean: zenbat urrats daude 7tik 15era?",
            "Pensa en una recta numèrica: quants passos hi ha de 7 a 15?",
            "Pensa nunha recta numérica: cantos pasos hai de 7 a 15?",
        ]],
        mistakes: &[[
            "Adding the numbers you can see (7 + 15) instead of finding what is missing.",
            "Sumar los números que ves (7 + 15) en lugar de buscar lo que falta.",
            "Ikusten dituzun zenbakiak batzea (7 + 15), falta dena bilatu beharrean.",
            "Sumar els nombres que veus (7 + 15) en lloc de buscar el que falta.",
            "Sumar os números que ves (7 + 15) en vez de buscar o que falta.",
        ]],
    },
];
