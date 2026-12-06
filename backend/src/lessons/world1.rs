//! World 1 — numbers.

use super::{ExampleDef, LessonDef, StepDef, SIGNS};
use crate::answer::Input;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ count_to_20
    LessonDef {
        key: "count_to_20",
        intro: [
            "Counting tells us how many things there are. Each object gets exactly one number.",
            "Contar nos dice cuántas cosas hay. A cada objeto le toca exactamente un número.",
            "Zenbatzeak zenbat gauza dauden esaten digu. Objektu bakoitzari zenbaki bat dagokio, bat bakarrik.",
            "Comptar ens diu quantes coses hi ha. A cada objecte li toca exactament un nombre.",
            "Contar dinos cantas cousas hai. A cada obxecto tócalle exactamente un número.",
        ],
        steps: &[
            [
                "Point to each object once and say one number for each: 1, 2, 3…",
                "Señala cada objeto una sola vez y di un número para cada uno: 1, 2, 3…",
                "Seinalatu objektu bakoitza behin bakarrik, eta esan zenbaki bat bakoitzeko: 1, 2, 3…",
                "Assenyala cada objecte una sola vegada i digues un nombre per a cadascun: 1, 2, 3…",
                "Sinala cada obxecto unha soa vez e di un número para cada un: 1, 2, 3…",
            ],
            [
                "To go faster, count in groups: the stars come in groups of 5. Count the groups (5, 10, 15…) and then the rest one by one.",
                "Para ir más rápido, cuenta por grupos: las estrellas van en grupos de 5. Cuenta los grupos (5, 10, 15…) y después el resto, de una en una.",
                "Azkarrago joateko, zenbatu taldeka: izarrak 5eko taldetan daude. Zenbatu taldeak (5, 10, 15…) eta gero gainerakoak, banan-banan.",
                "Per anar més de pressa, compta per grups: les estrelles van en grups de 5. Compta els grups (5, 10, 15…) i després la resta, d’una en una.",
                "Para ir máis rápido, conta por grupos: as estrelas van en grupos de 5. Conta os grupos (5, 10, 15…) e despois o resto, dunha en unha.",
            ],
            [
                "The last number you say is the total.",
                "El último número que dices es el total.",
                "Esaten duzun azken zenbakia da guztira dagoen kopurua.",
                "L’últim nombre que dius és el total.",
                "O último número que dis é o total.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "How many stars are there?",
                "¿Cuántas estrellas hay?",
                "Zenbat izar daude?",
                "Quantes estrelles hi ha?",
                "Cantas estrelas hai?",
            ],
            expression: "★★★★★ ★★★★★ ★★",
            steps: &[
                StepDef {
                    text: [
                        "There are two full groups of 5: 5, 10.",
                        "Hay dos grupos completos de 5: 5, 10.",
                        "5eko bi talde oso daude: 5, 10.",
                        "Hi ha dos grups complets de 5: 5, 10.",
                        "Hai dous grupos completos de 5: 5, 10.",
                    ],
                    expression: Some("5 + 5 = 10"),
                },
                StepDef {
                    text: [
                        "Then 2 more stars: 11, 12.",
                        "Después, 2 estrellas más: 11, 12.",
                        "Gero, beste 2 izar: 11, 12.",
                        "Després, 2 estrelles més: 11, 12.",
                        "Despois, 2 estrelas máis: 11, 12.",
                    ],
                    expression: Some("10 + 2 = 12"),
                },
                StepDef {
                    text: [
                        "There are 12 stars.",
                        "Hay 12 estrellas.",
                        "12 izar daude.",
                        "Hi ha 12 estrelles.",
                        "Hai 12 estrelas.",
                    ],
                    expression: Some("5 + 5 + 2 = 12"),
                },
            ],
            answer: "12",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Don't skip a star and don't count one twice: go from left to right.",
            "No te saltes ninguna estrella ni cuentes una dos veces: ve de izquierda a derecha.",
            "Ez saltatu izarrik, eta ez zenbatu bat bi aldiz: joan ezkerretik eskuinera.",
            "No et saltis cap estrella ni en comptis cap dues vegades: ves d’esquerra a dreta.",
            "Non saltes ningunha estrela nin contes unha dúas veces: vai de esquerda a dereita.",
        ]],
        mistakes: &[[
            "Counting the same star twice, or forgetting one. Keep an order, from left to right.",
            "Contar dos veces la misma estrella u olvidarse de una. Sigue un orden, de izquierda a derecha.",
            "Izar bera bi aldiz zenbatzea edo bat ahaztea. Jarraitu ordena bat, ezkerretik eskuinera.",
            "Comptar dues vegades la mateixa estrella o oblidar-ne una. Segueix un ordre, d’esquerra a dreta.",
            "Contar dúas veces a mesma estrela ou esquecer unha. Segue unha orde, de esquerda a dereita.",
        ]],
    },
    // ------------------------------------------------------------------ before_after
    LessonDef {
        key: "before_after",
        intro: [
            "Numbers go in order, like the steps of a staircase. The number after is one more; the number before is one less.",
            "Los números van en orden, como los peldaños de una escalera. El número de después es uno más; el de antes, uno menos.",
            "Zenbakiak ordenan doaz, eskailera-mailak bezala. Ondorengo zenbakia bat gehiago da; aurrekoa, bat gutxiago.",
            "Els nombres van en ordre, com els graons d’una escala. El nombre de després és un més; el d’abans, un menys.",
            "Os números van en orde, coma os chanzos dunha escaleira. O número de despois é un máis; o de antes, un menos.",
        ],
        steps: &[
            [
                "The number after (the next one): add 1. After 47 comes 48.",
                "El número de después (el siguiente): suma 1. Después de 47 va el 48.",
                "Ondorengo zenbakia: batu 1. 47ren ondoren 48 dator.",
                "El nombre de després (el següent): suma 1. Després del 47 ve el 48.",
                "O número de despois (o seguinte): suma 1. Despois do 47 vai o 48.",
            ],
            [
                "The number before: subtract 1. Before 47 comes 46.",
                "El número de antes: resta 1. Antes de 47 va el 46.",
                "Aurreko zenbakia: kendu 1. 47ren aurretik 46 dago.",
                "El nombre d’abans: resta 1. Abans del 47 hi ha el 46.",
                "O número de antes: resta 1. Antes do 47 vai o 46.",
            ],
            [
                "The number in between two numbers is the one in the middle: between 46 and 48 is 47.",
                "El número que está en medio de otros dos es el del centro: entre 46 y 48 está el 47.",
                "Beste bi zenbakiren artean dagoena erdikoa da: 46 eta 48 artean, 47 dago.",
                "El nombre que hi ha entre dos nombres és el del mig: entre el 46 i el 48 hi ha el 47.",
                "O número que está no medio doutros dous é o do centro: entre o 46 e o 48 está o 47.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Which number comes next?",
                "¿Qué número va después?",
                "Zein zenbaki dator ondoren?",
                "Quin nombre va després?",
                "Que número vai despois?",
            ],
            expression: "39, ?",
            steps: &[
                StepDef {
                    text: [
                        "The number after is one more, so add 1 to 39.",
                        "El número de después es uno más, así que suma 1 a 39.",
                        "Ondorengo zenbakia bat gehiago da; beraz, batu 1 39ri.",
                        "El nombre de després és un més; per tant, suma 1 a 39.",
                        "O número de despois é un máis; polo tanto, suma 1 a 39.",
                    ],
                    expression: Some("39 + 1"),
                },
                StepDef {
                    text: [
                        "9 ones plus 1 make a new ten: 3 tens become 4 tens.",
                        "9 unidades más 1 forman una decena nueva: 3 decenas pasan a ser 4.",
                        "9 unitate gehi 1 hamarreko berri bat dira: 3 hamarreko 4 hamarreko bihurtzen dira.",
                        "9 unitats més 1 formen una desena nova: 3 desenes passen a ser 4.",
                        "9 unidades máis 1 forman unha decena nova: 3 decenas pasan a ser 4.",
                    ],
                    expression: Some("30 + 9 + 1 = 40"),
                },
                StepDef {
                    text: [
                        "After 39 comes 40.",
                        "Después de 39 va el 40.",
                        "39ren ondoren 40 dator.",
                        "Després del 39 ve el 40.",
                        "Despois do 39 vai o 40.",
                    ],
                    expression: Some("39, 40"),
                },
            ],
            answer: "40",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "When the ones digit is 9, the next number starts a new ten: 29 → 30, 59 → 60.",
            "Cuando las unidades son 9, el siguiente número empieza una decena nueva: 29 → 30, 59 → 60.",
            "Unitateak 9 direnean, hurrengo zenbakiak hamarreko berri bat hasten du: 29 → 30, 59 → 60.",
            "Quan les unitats són 9, el nombre següent comença una desena nova: 29 → 30, 59 → 60.",
            "Cando as unidades son 9, o número seguinte comeza unha decena nova: 29 → 30, 59 → 60.",
        ]],
        mistakes: &[[
            "Mixing up before and after. Before = one less (−1); after = one more (+1).",
            "Confundir antes y después. Antes = uno menos (−1); después = uno más (+1).",
            "Aurretik eta ondoren nahastea. Aurretik = bat gutxiago (−1); ondoren = bat gehiago (+1).",
            "Confondre abans i després. Abans = un menys (−1); després = un més (+1).",
            "Confundir antes e despois. Antes = un menos (−1); despois = un máis (+1).",
        ]],
    },
    // ------------------------------------------------------------------ compare_numbers
    LessonDef {
        key: "compare_numbers",
        intro: [
            "To compare two numbers we use the signs < (is less than), > (is greater than) and = (is equal to).",
            "Para comparar dos números usamos los signos < (es menor que), > (es mayor que) e = (es igual a).",
            "Bi zenbaki alderatzeko, ikur hauek erabiltzen ditugu: < (txikiagoa da), > (handiagoa da) eta = (berdina da).",
            "Per comparar dos nombres fem servir els signes < (és més petit que), > (és més gran que) i = (és igual a).",
            "Para comparar dous números usamos os signos < (é menor ca), > (é maior ca) e = (é igual a).",
        ],
        steps: &[
            [
                "Count the digits: the number with more digits is bigger (102 > 89).",
                "Cuenta las cifras: el número con más cifras es el mayor (102 > 89).",
                "Zenbatu zifrak: zifra gehien dituen zenbakia da handiena (102 > 89).",
                "Compta les xifres: el nombre amb més xifres és el més gran (102 > 89).",
                "Conta as cifras: o número con máis cifras é o maior (102 > 89).",
            ],
            [
                "Same number of digits? Compare from the left: first the hundreds, then the tens, then the ones (45 < 52 because 4 < 5).",
                "¿Tienen las mismas cifras? Compara desde la izquierda: primero las centenas, luego las decenas y después las unidades (45 < 52 porque 4 < 5).",
                "Zifra kopuru bera dute? Alderatu ezkerretik hasita: lehenik ehunekoak, gero hamarrekoak eta azkenik unitateak (45 < 52, 4 < 5 delako).",
                "Tenen les mateixes xifres? Compara des de l’esquerra: primer les centenes, després les desenes i després les unitats (45 < 52 perquè 4 < 5).",
                "Teñen as mesmas cifras? Compara desde a esquerda: primeiro as centenas, logo as decenas e despois as unidades (45 < 52 porque 4 < 5).",
            ],
            [
                "The open side of < or > always faces the bigger number: 3 < 8 and 8 > 3.",
                "La parte abierta de < o > siempre mira al número mayor: 3 < 8 y 8 > 3.",
                "< edo > ikurraren alde irekia beti zenbaki handienari begira dago: 3 < 8 eta 8 > 3.",
                "La part oberta de < o > sempre mira cap al nombre més gran: 3 < 8 i 8 > 3.",
                "A parte aberta de < ou > sempre mira cara ao número maior: 3 < 8 e 8 > 3.",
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
            expression: "89 ? 102",
            steps: &[
                StepDef {
                    text: [
                        "89 has 2 digits and 102 has 3 digits.",
                        "89 tiene 2 cifras y 102 tiene 3 cifras.",
                        "89k 2 zifra ditu, eta 102k, 3 zifra.",
                        "89 té 2 xifres i 102 en té 3.",
                        "89 ten 2 cifras e 102 ten 3 cifras.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "The number with more digits is bigger, so 102 is bigger.",
                        "El número con más cifras es mayor, así que 102 es mayor.",
                        "Zifra gehiago dituen zenbakia handiagoa da; beraz, 102 da handiagoa.",
                        "El nombre amb més xifres és més gran; per tant, 102 és més gran.",
                        "O número con máis cifras é maior; polo tanto, 102 é maior.",
                    ],
                    expression: Some("102 > 89"),
                },
                StepDef {
                    text: [
                        "The open side faces 102: 89 < 102.",
                        "La parte abierta mira a 102: 89 < 102.",
                        "Alde irekia 102ri begira dago: 89 < 102.",
                        "La part oberta mira cap a 102: 89 < 102.",
                        "A parte aberta mira cara a 102: 89 < 102.",
                    ],
                    expression: Some("89 < 102"),
                },
            ],
            answer: "<",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(SIGNS),
            figure: None,
        },
        tips: &[[
            "Think of the sign as a hungry mouth: it always opens towards the bigger number.",
            "Imagina que el signo es una boca con hambre: siempre se abre hacia el número mayor.",
            "Pentsatu ikurra aho gose bat dela: beti zenbaki handienerantz irekitzen da.",
            "Imagina que el signe és una boca amb gana: sempre s’obre cap al nombre més gran.",
            "Imaxina que o signo é unha boca con fame: sempre se abre cara ao número maior.",
        ]],
        mistakes: &[[
            "Looking only at the first digit: 89 is not bigger than 102 just because 8 > 1. Count the digits first.",
            "Mirar solo la primera cifra: 89 no es mayor que 102 solo porque 8 > 1. Cuenta primero las cifras.",
            "Lehen zifrari bakarrik begiratzea: 89 ez da 102 baino handiagoa 8 > 1 delako. Zenbatu lehenik zifrak.",
            "Mirar només la primera xifra: 89 no és més gran que 102 només perquè 8 > 1. Compta primer les xifres.",
            "Mirar só a primeira cifra: 89 non é maior ca 102 só porque 8 > 1. Conta primeiro as cifras.",
        ]],
    },
    // ------------------------------------------------------------------ place_value
    LessonDef {
        key: "place_value",
        intro: [
            "In a number, each digit has a value that depends on its place: ones, tens or hundreds.",
            "En un número, cada cifra tiene un valor que depende de su lugar: unidades, decenas o centenas.",
            "Zenbaki batean, zifra bakoitzak bere tokiaren araberako balioa du: unitateak, hamarrekoak edo ehunekoak.",
            "En un nombre, cada xifra té un valor que depèn del seu lloc: unitats, desenes o centenes.",
            "Nun número, cada cifra ten un valor que depende do seu lugar: unidades, decenas ou centenas.",
        ],
        steps: &[
            [
                "Read the places from the right: the last digit is the ones, the one before it is the tens, and the next one is the hundreds.",
                "Lee los lugares desde la derecha: la última cifra son las unidades, la anterior las decenas y la siguiente las centenas.",
                "Irakurri tokiak eskuinetik: azken zifra unitateak dira, aurrekoa hamarrekoak, eta hurrengoa ehunekoak.",
                "Llegeix els llocs des de la dreta: l’última xifra són les unitats, l’anterior les desenes i la següent les centenes.",
                "Le os lugares desde a dereita: a última cifra son as unidades, a anterior as decenas e a seguinte as centenas.",
            ],
            [
                "Break the number up by places: 352 = 300 + 50 + 2.",
                "Descompón el número por lugares: 352 = 300 + 50 + 2.",
                "Deskonposatu zenbakia tokika: 352 = 300 + 50 + 2.",
                "Descompon el nombre per llocs: 352 = 300 + 50 + 2.",
                "Descompón o número por lugares: 352 = 300 + 50 + 2.",
            ],
            [
                "So 352 has 3 hundreds, 5 tens and 2 ones.",
                "Así, 352 tiene 3 centenas, 5 decenas y 2 unidades.",
                "Horrela, 352k 3 ehuneko, 5 hamarreko eta 2 unitate ditu.",
                "Així, 352 té 3 centenes, 5 desenes i 2 unitats.",
                "Así, 352 ten 3 centenas, 5 decenas e 2 unidades.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "What is the tens digit of 352?",
                "¿Cuál es la cifra de las decenas de 352?",
                "Zein da 352 zenbakiaren hamarrekoen zifra?",
                "Quina és la xifra de les desenes de 352?",
                "Cal é a cifra das decenas de 352?",
            ],
            expression: "352",
            steps: &[
                StepDef {
                    text: [
                        "Find the places from the right: 2 is in the ones, 5 in the tens and 3 in the hundreds.",
                        "Busca los lugares desde la derecha: el 2 está en las unidades, el 5 en las decenas y el 3 en las centenas.",
                        "Bilatu tokiak eskuinetik: 2 unitateetan dago, 5 hamarrekoetan eta 3 ehunekoetan.",
                        "Busca els llocs des de la dreta: el 2 és a les unitats, el 5 a les desenes i el 3 a les centenes.",
                        "Busca os lugares desde a dereita: o 2 está nas unidades, o 5 nas decenas e o 3 nas centenas.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Break it up to check.",
                        "Descompón el número para comprobarlo.",
                        "Deskonposatu zenbakia, egiaztatzeko.",
                        "Descompon el nombre per comprovar-ho.",
                        "Descompón o número para comprobalo.",
                    ],
                    expression: Some("352 = 300 + 50 + 2"),
                },
                StepDef {
                    text: [
                        "50 is 5 tens, so the tens digit is 5.",
                        "50 son 5 decenas, así que la cifra de las decenas es 5.",
                        "50 = 5 hamarreko; beraz, hamarrekoen zifra 5 da.",
                        "50 són 5 desenes; per tant, la xifra de les desenes és 5.",
                        "50 son 5 decenas; polo tanto, a cifra das decenas é 5.",
                    ],
                    expression: Some("50 = 5 × 10"),
                },
            ],
            answer: "5",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "A 0 also keeps a place: 305 has 0 tens, so 305 = 300 + 5.",
            "El 0 también ocupa un lugar: 305 tiene 0 decenas, así que 305 = 300 + 5.",
            "0k ere toki bat betetzen du: 305ek 0 hamarreko ditu; beraz, 305 = 300 + 5.",
            "El 0 també ocupa un lloc: 305 té 0 desenes; per tant, 305 = 300 + 5.",
            "O 0 tamén ocupa un lugar: 305 ten 0 decenas; polo tanto, 305 = 300 + 5.",
        ]],
        mistakes: &[[
            "Mixing up tens and ones. The ones are always the digit on the far right.",
            "Confundir decenas y unidades. Las unidades son siempre la cifra de más a la derecha.",
            "Hamarrekoak eta unitateak nahastea. Unitateak beti eskuinaldeko azken zifra dira.",
            "Confondre desenes i unitats. Les unitats són sempre la xifra de més a la dreta.",
            "Confundir decenas e unidades. As unidades son sempre a cifra máis á dereita.",
        ]],
    },
    // ------------------------------------------------------------------ skip_counting
    LessonDef {
        key: "skip_counting",
        intro: [
            "In a sequence the numbers jump by the same amount each time: by 2, by 5, by 10…",
            "En una serie, los números saltan siempre la misma cantidad: de 2 en 2, de 5 en 5, de 10 en 10…",
            "Segida batean, zenbakiek beti kopuru bera egiten dute jauzi: 2tik 2ra, 5etik 5era, 10etik 10era…",
            "En una sèrie, els nombres salten sempre la mateixa quantitat: de 2 en 2, de 5 en 5, de 10 en 10…",
            "Nunha serie, os números saltan sempre a mesma cantidade: de 2 en 2, de 5 en 5, de 10 en 10…",
        ],
        steps: &[
            [
                "Find the jump: subtract two numbers that are next to each other.",
                "Busca el salto: resta dos números que estén juntos.",
                "Bilatu jauzia: kendu elkarren ondoan dauden bi zenbaki.",
                "Busca el salt: resta dos nombres que estiguin junts.",
                "Busca o salto: resta dous números que estean xuntos.",
            ],
            [
                "Check that the jump is the same all along the sequence.",
                "Comprueba que el salto es el mismo en toda la serie.",
                "Egiaztatu jauzia berdina dela segida osoan.",
                "Comprova que el salt és el mateix en tota la sèrie.",
                "Comproba que o salto é o mesmo en toda a serie.",
            ],
            [
                "To fill the gap, add the jump to the number before it (subtract it if the numbers go down).",
                "Para llenar el hueco, suma el salto al número de antes (réstalo si los números bajan).",
                "Hutsunea betetzeko, batu jauzia aurreko zenbakiari (kendu, zenbakiak behera badoaz).",
                "Per omplir el forat, suma el salt al nombre d’abans (resta’l si els nombres baixen).",
                "Para encher o oco, suma o salto ao número de antes (réstao se os números baixan).",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Complete the sequence",
                "Completa la serie",
                "Osatu segida",
                "Completa la sèrie",
                "Completa a serie",
            ],
            expression: "15, 20, ?, 30, 35",
            steps: &[
                StepDef {
                    text: [
                        "Find the jump between two neighbours.",
                        "Busca el salto entre dos números vecinos.",
                        "Bilatu ondoz ondoko bi zenbakiren arteko jauzia.",
                        "Busca el salt entre dos nombres veïns.",
                        "Busca o salto entre dous números veciños.",
                    ],
                    expression: Some("20 − 15 = 5"),
                },
                StepDef {
                    text: [
                        "Check it with another pair: the jump is always 5.",
                        "Compruébalo con otra pareja: el salto es siempre 5.",
                        "Egiaztatu beste bikote batekin: jauzia beti 5 da.",
                        "Comprova-ho amb una altra parella: el salt és sempre 5.",
                        "Compróbao con outra parella: o salto é sempre 5.",
                    ],
                    expression: Some("35 − 30 = 5"),
                },
                StepDef {
                    text: [
                        "Add the jump to the number before the gap.",
                        "Suma el salto al número que está antes del hueco.",
                        "Batu jauzia hutsunearen aurreko zenbakiari.",
                        "Suma el salt al nombre que hi ha abans del forat.",
                        "Suma o salto ao número que está antes do oco.",
                    ],
                    expression: Some("20 + 5 = 25"),
                },
                StepDef {
                    text: [
                        "The missing number is 25.",
                        "El número que falta es el 25.",
                        "Falta den zenbakia 25 da.",
                        "El nombre que falta és el 25.",
                        "O número que falta é o 25.",
                    ],
                    expression: Some("15, 20, 25, 30, 35"),
                },
            ],
            answer: "25",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "If the numbers get smaller, the jump goes backwards: 30, 25, 20… (−5 each time).",
            "Si los números se hacen más pequeños, el salto va hacia atrás: 30, 25, 20… (−5 cada vez).",
            "Zenbakiak txikiagotzen badira, jauzia atzerantz doa: 30, 25, 20… (−5 aldi bakoitzean).",
            "Si els nombres es fan més petits, el salt va cap enrere: 30, 25, 20… (−5 cada vegada).",
            "Se os números se fan máis pequenos, o salto vai cara atrás: 30, 25, 20… (−5 cada vez).",
        ]],
        mistakes: &[[
            "Counting by 1 instead of using the jump of the sequence.",
            "Contar de 1 en 1 en lugar de usar el salto de la serie.",
            "1etik 1era zenbatzea, segidaren jauzia erabili beharrean.",
            "Comptar d’1 en 1 en lloc de fer servir el salt de la sèrie.",
            "Contar de 1 en 1 en vez de usar o salto da serie.",
        ]],
    },
];
