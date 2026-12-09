//! World 12 — statistics & probability.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{Figure, Sector};
use crate::generators::world12::name_of;
use crate::l10n::L10n;

pub(super) const LESSONS: &[LessonDef] = &[
    // ------------------------------------------------------------------ mean_median_mode
    LessonDef {
        key: "mean_median_mode",
        intro: [
            "Three ways to describe a list of data with one number: the mean, the median and the mode.",
            "Tres maneras de describir una lista de datos con un solo número: la media, la mediana y la moda.",
            "Datu-zerrenda bat zenbaki bakar batekin deskribatzeko hiru modu: batez bestekoa, mediana eta moda.",
            "Tres maneres de descriure una llista de dades amb un sol nombre: la mitjana, la mediana i la moda.",
            "Tres xeitos de describir unha lista de datos cun só número: a media, a mediana e a moda.",
        ],
        steps: &[
            [
                "Mean: add all the values and divide by how many values there are.",
                "Media: suma todos los valores y divide entre el número de valores.",
                "Batez bestekoa: batu balio guztiak eta zatitu balio kopuruaz.",
                "Mitjana: suma tots els valors i divideix entre el nombre de valors.",
                "Media: suma todos os valores e divide entre o número de valores.",
            ],
            [
                "Median: sort the values; the one in the middle is the median. With an even number of values, take the mean of the two middle ones.",
                "Mediana: ordena los valores; el del centro es la mediana. Si hay un número par de valores, calcula la media de los dos centrales.",
                "Mediana: ordenatu balioak; erdikoa da mediana. Balio kopurua bikoitia bada, kalkulatu erdiko bien batez bestekoa.",
                "Mediana: ordena els valors; el del centre és la mediana. Si hi ha un nombre parell de valors, calcula la mitjana dels dos centrals.",
                "Mediana: ordena os valores; o do centro é a mediana. Se hai un número par de valores, calcula a media dos dous centrais.",
            ],
            [
                "Mode: the value that appears most often.",
                "Moda: el valor que más se repite.",
                "Moda: gehien errepikatzen den balioa.",
                "Moda: el valor que més es repeteix.",
                "Moda: o valor que máis se repite.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the median of the data.",
                "Calcula la mediana de los datos.",
                "Kalkulatu datuen mediana.",
                "Calcula la mediana de les dades.",
                "Calcula a mediana dos datos.",
            ],
            expression: "7, 3, 9, 4, 6, 9",
            steps: &[
                StepDef {
                    text: [
                        "Sort the values from smallest to largest.",
                        "Ordena los valores de menor a mayor.",
                        "Ordenatu balioak txikienetik handienera.",
                        "Ordena els valors de més petit a més gran.",
                        "Ordena os valores de menor a maior.",
                    ],
                    expression: Some("3, 4, 6, 7, 9, 9"),
                },
                StepDef {
                    text: [
                        "There are 6 values, so there are two middle values: 6 and 7.",
                        "Hay 6 valores, así que hay dos valores centrales: 6 y 7.",
                        "6 balio daude; beraz, erdiko bi balio daude: 6 eta 7.",
                        "Hi ha 6 valors, així que hi ha dos valors centrals: 6 i 7.",
                        "Hai 6 valores, así que hai dous valores centrais: 6 e 7.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "The median is the mean of those two values.",
                        "La mediana es la media de esos dos valores.",
                        "Mediana bi balio horien batez bestekoa da.",
                        "La mediana és la mitjana d’aquests dos valors.",
                        "A mediana é a media deses dous valores.",
                    ],
                    expression: Some("(6 + 7) ÷ 2 = 6.5"),
                },
            ],
            answer: "6.5",
            input: Input::Decimal,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[
            [
                "The mean is always between the smallest and the largest value: use it to check your answer.",
                "La media siempre está entre el valor menor y el mayor: úsalo para comprobar tu respuesta.",
                "Batez bestekoa beti dago balio txikienaren eta handienaren artean: erabili hori erantzuna egiaztatzeko.",
                "La mitjana sempre és entre el valor més petit i el més gran: fes-ho servir per comprovar la resposta.",
                "A media sempre está entre o valor menor e o maior: úsao para comprobar a túa resposta.",
            ],
        ],
        mistakes: &[
            [
                "Taking the middle value of the list as it is written, without sorting it first.",
                "Tomar el valor central de la lista tal como está escrita, sin ordenarla antes.",
                "Zerrendaren erdiko balioa idatzita dagoen bezala hartzea, lehenik ordenatu gabe.",
                "Agafar el valor central de la llista tal com està escrita, sense ordenar-la abans.",
                "Coller o valor central da lista tal como está escrita, sen ordenala antes.",
            ],
            [
                "Dividing the total by the wrong number of values when working out the mean.",
                "Dividir el total entre un número de valores equivocado al calcular la media.",
                "Batez bestekoa kalkulatzean, guztizkoa balio kopuru okerraz zatitzea.",
                "Dividir el total entre un nombre de valors equivocat en calcular la mitjana.",
                "Dividir o total entre un número de valores equivocado ao calcular a media.",
            ],
        ],
    },
    // ------------------------------------------------------------------ range_spread
    LessonDef {
        key: "range_spread",
        intro: [
            "The range shows how spread out the data is: the largest value minus the smallest.",
            "El recorrido muestra lo dispersos que están los datos: el valor mayor menos el menor.",
            "Ibiltarteak erakusten du datuak zenbateraino dauden sakabanatuta: balio handiena ken txikiena.",
            "El recorregut mostra com de disperses són les dades: el valor més gran menys el més petit.",
            "O percorrido mostra o dispersos que están os datos: o valor maior menos o menor.",
        ],
        steps: &[
            [
                "Find the largest and the smallest value of the list.",
                "Busca el valor mayor y el menor de la lista.",
                "Bilatu zerrendako balio handiena eta txikiena.",
                "Busca el valor més gran i el més petit de la llista.",
                "Busca o valor maior e o menor da lista.",
            ],
            [
                "Subtract: range = largest − smallest.",
                "Resta: recorrido = mayor − menor.",
                "Kendu: ibiltartea = handiena − txikiena.",
                "Resta: recorregut = el més gran − el més petit.",
                "Resta: percorrido = maior − menor.",
            ],
            [
                "The bigger the range, the more spread out the data.",
                "Cuanto mayor es el recorrido, más dispersos están los datos.",
                "Zenbat eta ibiltarte handiagoa, orduan eta sakabanatuago daude datuak.",
                "Com més gran és el recorregut, més disperses són les dades.",
                "Canto maior é o percorrido, máis dispersos están os datos.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Find the range of the data.",
                "Calcula el recorrido de los datos.",
                "Kalkulatu datuen ibiltartea.",
                "Calcula el recorregut de les dades.",
                "Calcula o percorrido dos datos.",
            ],
            expression: "4, −2, 7, 1, −5",
            steps: &[
                StepDef {
                    text: [
                        "The largest value is 7 and the smallest is −5.",
                        "El valor mayor es 7 y el menor, −5.",
                        "Balio handiena 7 da, eta txikiena, −5.",
                        "El valor més gran és 7 i el més petit, −5.",
                        "O valor maior é 7 e o menor, −5.",
                    ],
                    expression: None,
                },
                StepDef {
                    text: [
                        "Subtract the smallest from the largest. Subtracting −5 is adding 5.",
                        "Resta el menor al mayor. Restar −5 es sumar 5.",
                        "Kendu txikiena handienari. −5 kentzea 5 batzea da.",
                        "Resta el més petit al més gran. Restar −5 és sumar 5.",
                        "Resta o menor ao maior. Restar −5 é sumar 5.",
                    ],
                    expression: Some("7 − (−5) = 7 + 5 = 12"),
                },
            ],
            answer: "12",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "The range only uses two values: the largest and the smallest. The order of the list does not matter.",
            "El recorrido solo usa dos valores: el mayor y el menor. El orden de la lista no importa.",
            "Ibiltarteak bi balio baino ez ditu erabiltzen: handiena eta txikiena. Zerrendaren ordenak ez du axola.",
            "El recorregut només fa servir dos valors: el més gran i el més petit. L’ordre de la llista no importa.",
            "O percorrido só usa dous valores: o maior e o menor. A orde da lista non importa.",
        ]],
        mistakes: &[
            [
                "Giving the largest value as the range, without subtracting the smallest.",
                "Dar el valor mayor como recorrido, sin restar el menor.",
                "Balio handiena ibiltarte gisa ematea, txikiena kendu gabe.",
                "Donar el valor més gran com a recorregut, sense restar-hi el més petit.",
                "Dar o valor maior como percorrido, sen restar o menor.",
            ],
            [
                "Subtracting the first and the last numbers of the list instead of the largest and the smallest.",
                "Restar el primer y el último número de la lista en vez del mayor y el menor.",
                "Zerrendako lehen eta azken zenbakiak kentzea, handiena eta txikiena kendu beharrean.",
                "Restar el primer i l’últim nombre de la llista en lloc del més gran i el més petit.",
                "Restar o primeiro e o último número da lista en vez do maior e o menor.",
            ],
        ],
    },
    // ------------------------------------------------------------------ read_charts
    LessonDef {
        key: "read_charts",
        intro: [
            "Bar charts, pictograms and tables show how many there are of each thing.",
            "Los gráficos de barras, los pictogramas y las tablas muestran cuántos hay de cada cosa.",
            "Barra-grafikoek, piktogramek eta taulek gauza bakoitzetik zenbat dauden erakusten dute.",
            "Els gràfics de barres, els pictogrames i les taules mostren quants n’hi ha de cada cosa.",
            "Os gráficos de barras, os pictogramas e as táboas mostran cantos hai de cada cousa.",
        ],
        steps: &[
            [
                "Bar chart: follow the top of the bar across to the axis and read the number. Halfway between two lines is halfway between their numbers.",
                "Gráfico de barras: sigue el extremo de la barra hasta el eje y lee el número. A medio camino entre dos líneas está el número intermedio.",
                "Barra-grafikoa: jarraitu barraren muturra ardatzeraino eta irakurri zenbakia. Bi lerroren erdian, haien arteko erdiko zenbakia dago.",
                "Gràfic de barres: segueix l’extrem de la barra fins a l’eix i llegeix el nombre. A mig camí entre dues línies hi ha el nombre del mig.",
                "Gráfico de barras: segue o extremo da barra ata o eixe e le o número. A medio camiño entre dúas liñas está o número intermedio.",
            ],
            [
                "Pictogram: count the pictures and multiply by what one picture is worth (half a picture is worth half).",
                "Pictograma: cuenta los dibujos y multiplica por lo que vale uno (medio dibujo vale la mitad).",
                "Piktograma: zenbatu irudiak eta biderkatu batek balio duenaz (irudi erdiak erdia balio du).",
                "Pictograma: compta els dibuixos i multiplica per allò que val un (mig dibuix val la meitat).",
                "Pictograma: conta os debuxos e multiplica polo que vale un (medio debuxo vale a metade).",
            ],
            [
                "Then do the sum the question asks: subtract for “how many more”, add for a total.",
                "Después haz la operación que pide la pregunta: resta para «cuántos más», suma para un total.",
                "Gero egin galderak eskatzen duen eragiketa: kendu «zenbat gehiago» galdetzen bada, batu guztizko baterako.",
                "Després fes l’operació que demana la pregunta: resta per a «quants més», suma per a un total.",
                "Despois fai a operación que pide a pregunta: resta para «cantos máis», suma para un total.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "The bar chart shows the votes of a class for their favourite fruit. How many more votes did 🍎 get than 🍌?",
                "El gráfico de barras muestra los votos de una clase sobre su fruta favorita. ¿Cuántos votos más ha recibido 🍎 que 🍌?",
                "Barra-grafikoak klase baten botoak erakusten ditu (fruta gogokoena). Zenbat boto gehiago jaso ditu 🍎 aukerak 🍌 aukerak baino?",
                "El gràfic de barres mostra els vots d’una classe sobre la seva fruita preferida. Quants vots més ha rebut 🍎 que 🍌?",
                "O gráfico de barras mostra os votos dunha clase sobre a súa froita favorita. Cantos votos máis recibiu 🍎 ca 🍌?",
            ],
            expression: "🍎 − 🍌 = ?",
            steps: &[
                StepDef {
                    text: [
                        "Each line of the axis is worth 2. The 🍎 bar reaches 12; the 🍌 bar stops halfway between 6 and 8, at 7.",
                        "Cada línea del eje vale 2. La barra de 🍎 llega a 12; la de 🍌 se queda a medio camino entre 6 y 8, en 7.",
                        "Ardatzeko lerro bakoitzak 2 balio du. 🍎 barra 12raino iristen da; 🍌 barra 6aren eta 8aren erdian gelditzen da, 7an.",
                        "Cada línia de l’eix val 2. La barra de 🍎 arriba a 12; la de 🍌 es queda a mig camí entre 6 i 8, a 7.",
                        "Cada liña do eixe vale 2. A barra de 🍎 chega a 12; a de 🍌 queda a medio camiño entre 6 e 8, en 7.",
                    ],
                    expression: Some("🍎 = 12; 🍌 = 7"),
                },
                StepDef {
                    text: [
                        "“How many more” is a difference: subtract.",
                        "«¿Cuántos más?» es una diferencia: resta.",
                        "«Zenbat gehiago?» kendura bat da: kendu.",
                        "«Quants més?» és una diferència: resta.",
                        "«Cantos máis?» é unha diferenza: resta.",
                    ],
                    expression: Some("12 − 7 = 5"),
                },
            ],
            answer: "5",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(fruit_chart),
        },
        tips: &[[
            "Always check the scale of the axis first: each line may be worth 1, 2, 5 or 10.",
            "Mira siempre primero la escala del eje: cada línea puede valer 1, 2, 5 o 10.",
            "Begiratu beti lehenik ardatzaren eskala: lerro bakoitzak 1, 2, 5 edo 10 balio dezake.",
            "Mira sempre primer l’escala de l’eix: cada línia pot valer 1, 2, 5 o 10.",
            "Mira sempre primeiro a escala do eixe: cada liña pode valer 1, 2, 5 ou 10.",
        ]],
        mistakes: &[[
            "Adding the two values when the question asks “how many more”.",
            "Sumar los dos valores cuando la pregunta es «cuántos más».",
            "Bi balioak batzea galdera «zenbat gehiago» denean.",
            "Sumar els dos valors quan la pregunta és «quants més».",
            "Sumar os dous valores cando a pregunta é «cantos máis».",
        ]],
    },
    // ------------------------------------------------------------------ pie_charts
    LessonDef {
        key: "pie_charts",
        intro: [
            "A pie chart shows the parts of a whole: the whole circle (360°) is everybody.",
            "Un gráfico de sectores muestra las partes de un todo: el círculo entero (360°) es el total.",
            "Sektore-grafiko batek osoko baten zatiak erakusten ditu: zirkulu osoa (360°) guztizkoa da.",
            "Un gràfic de sectors mostra les parts d’un tot: el cercle sencer (360°) és el total.",
            "Un gráfico de sectores mostra as partes dun todo: o círculo enteiro (360°) é o total.",
        ],
        steps: &[
            [
                "The share of a sector is its angle out of 360°: angle/360, in lowest terms.",
                "La parte de un sector es su ángulo entre 360°: ángulo/360, simplificado.",
                "Sektore baten zatia bere angelua zati 360° da: angelua/360, sinplifikatuta.",
                "La part d’un sector és el seu angle entre 360°: angle/360, simplificat.",
                "A parte dun sector é o seu ángulo entre 360°: ángulo/360, simplificado.",
            ],
            [
                "If the asked sector has no angle written, subtract the other angles from 360°.",
                "Si el sector que te piden no tiene el ángulo escrito, resta los otros ángulos de 360°.",
                "Eskatutako sektoreak angelua idatzita ez badu, kendu beste angeluak 360°-ri.",
                "Si el sector que et demanen no té l’angle escrit, resta els altres angles de 360°.",
                "Se o sector que che piden non ten o ángulo escrito, resta os outros ángulos de 360°.",
            ],
            [
                "Percentage: share × 100. How many people: share × the total number of people.",
                "Porcentaje: parte × 100. Cuántas personas: parte × el número total de personas.",
                "Ehunekoa: zatia × 100. Zenbat pertsona: zatia × pertsona kopuru osoa.",
                "Percentatge: part × 100. Quantes persones: part × el nombre total de persones.",
                "Porcentaxe: parte × 100. Cantas persoas: parte × o número total de persoas.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "The pie chart shows the votes of a class for their favourite pet. 40 pupils voted. How many votes did 🐱 get?",
                "El gráfico de sectores muestra los votos de una clase sobre su mascota favorita. Votaron 40 alumnos. ¿Cuántos votos ha recibido 🐱?",
                "Sektore-grafikoak klase baten botoak erakusten ditu (maskota gogokoena). 40 ikaslek bozkatu zuten. Zenbat boto jaso ditu 🐱 aukerak?",
                "El gràfic de sectors mostra els vots d’una classe sobre la seva mascota preferida. Van votar 40 alumnes. Quants vots ha rebut 🐱?",
                "O gráfico de sectores mostra os votos dunha clase sobre a súa mascota favorita. Votaron 40 alumnos. Cantos votos recibiu 🐱?",
            ],
            expression: "n = 40 → 🐱 = ?",
            steps: &[
                StepDef {
                    text: [
                        "The other angles are 180° and 90°, so 🐱 has the rest of the circle.",
                        "Los otros ángulos son 180° y 90°, así que 🐱 tiene el resto del círculo.",
                        "Beste angeluak 180° eta 90° dira; beraz, 🐱 aukerak zirkuluaren gainerakoa du.",
                        "Els altres angles són 180° i 90°, així que 🐱 té la resta del cercle.",
                        "Os outros ángulos son 180° e 90°, así que 🐱 ten o resto do círculo.",
                    ],
                    expression: Some("360 − 180 − 90 = 90"),
                },
                StepDef {
                    text: [
                        "Its share of the circle:",
                        "Su parte del círculo:",
                        "Zirkuluaren zer zati den:",
                        "La seva part del cercle:",
                        "A súa parte do círculo:",
                    ],
                    expression: Some("90/360 = 1/4"),
                },
                StepDef {
                    text: [
                        "A quarter of the 40 pupils voted for 🐱: 10 votes.",
                        "Un cuarto de los 40 alumnos votó a 🐱: 10 votos.",
                        "40 ikasleetatik laurden batek bozkatu zuen 🐱: 10 boto.",
                        "Una quarta part dels 40 alumnes va votar 🐱: 10 vots.",
                        "Un cuarto dos 40 alumnos votou 🐱: 10 votos.",
                    ],
                    expression: Some("1/4 × 40 = 10"),
                },
            ],
            answer: "10",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(pet_pie),
        },
        tips: &[[
            "Half the circle is 180° (50%), a quarter is 90° (25%), an eighth is 45°.",
            "Medio círculo son 180° (50 %), un cuarto son 90° (25 %) y un octavo, 45°.",
            "Zirkulu erdia 180° da (% 50), laurdena 90° (% 25) eta zortzirena 45°.",
            "Mig cercle són 180° (50 %), un quart són 90° (25 %) i un vuitè, 45°.",
            "Medio círculo son 180° (50 %), un cuarto son 90° (25 %) e un oitavo, 45°.",
        ]],
        mistakes: &[[
            "Giving the angle (90) as the answer instead of the number of people.",
            "Dar el ángulo (90) como respuesta en vez del número de personas.",
            "Angelua (90) erantzun gisa ematea, pertsona kopurua eman beharrean.",
            "Donar l’angle (90) com a resposta en lloc del nombre de persones.",
            "Dar o ángulo (90) como resposta en vez do número de persoas.",
        ]],
    },
    // ------------------------------------------------------------------ probability_basic
    LessonDef {
        key: "probability_basic",
        intro: [
            "Probability says how likely something is, from 0 (impossible) to 1 (certain).",
            "La probabilidad dice lo probable que es algo, de 0 (imposible) a 1 (seguro).",
            "Probabilitateak zerbait zenbateraino den probablea esaten du, 0tik (ezinezkoa) 1era (ziurra).",
            "La probabilitat diu com de probable és una cosa, de 0 (impossible) a 1 (segur).",
            "A probabilidade di o probable que é algo, de 0 (imposible) a 1 (seguro).",
        ],
        steps: &[
            [
                "Count all the equally likely outcomes (all the counters, the 6 faces of a die).",
                "Cuenta todos los resultados igual de probables (todas las fichas, las 6 caras de un dado).",
                "Zenbatu aukera berdineko emaitza guztiak (fitxa guztiak, dado baten 6 aldeak).",
                "Compta tots els resultats igual de probables (totes les fitxes, les 6 cares d’un dau).",
                "Conta todos os resultados igual de probables (todas as fichas, as 6 caras dun dado).",
            ],
            [
                "Count the favourable outcomes: the ones you want.",
                "Cuenta los resultados favorables: los que quieres.",
                "Zenbatu aldeko emaitzak: nahi dituzunak.",
                "Compta els resultats favorables: els que vols.",
                "Conta os resultados favorables: os que queres.",
            ],
            [
                "Probability = favourable ÷ all, as a fraction in lowest terms.",
                "Probabilidad = favorables ÷ todos, como fracción irreducible.",
                "Probabilitatea = aldekoak ÷ guztiak, zatiki laburtezin gisa.",
                "Probabilitat = favorables ÷ tots, com a fracció irreductible.",
                "Probabilidade = favorables ÷ todos, como fracción irredutible.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "A bag has these counters. You take one without looking. What is the probability that it is 🟦? Write it as a fraction in lowest terms.",
                "Una bolsa tiene estas fichas. Sacas una sin mirar. ¿Cuál es la probabilidad de que sea 🟦? Escríbela como fracción irreducible.",
                "Poltsa batean fitxa hauek daude. Bat ateratzen duzu begiratu gabe. Zein da 🟦 izateko probabilitatea? Idatzi zatiki laburtezin gisa.",
                "Una bossa té aquestes fitxes. En treus una sense mirar. Quina és la probabilitat que sigui 🟦? Escriu-la com a fracció irreductible.",
                "Unha bolsa ten estas fichas. Sacas unha sen mirar. Cal é a probabilidade de que sexa 🟦? Escríbea como fracción irredutible.",
            ],
            expression: "3 🔴, 5 🟦, 2 ⭐ → P(🟦) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Count all the counters.",
                        "Cuenta todas las fichas.",
                        "Zenbatu fitxa guztiak.",
                        "Compta totes les fitxes.",
                        "Conta todas as fichas.",
                    ],
                    expression: Some("3 + 5 + 2 = 10"),
                },
                StepDef {
                    text: [
                        "5 of them are 🟦. Divide and simplify.",
                        "5 son 🟦. Divide y simplifica.",
                        "Horietatik 5 dira 🟦. Zatitu eta sinplifikatu.",
                        "5 són 🟦. Divideix i simplifica.",
                        "5 son 🟦. Divide e simplifica.",
                    ],
                    expression: Some("P(🟦) = 5/10 = 1/2"),
                },
            ],
            answer: "1/2",
            input: Input::Fraction,
            lowest_terms: true,
            choices: None,
            figure: None,
        },
        tips: &[[
            "1/2 is an even chance: it is as likely to happen as not to happen.",
            "1/2 es tan probable como no: puede pasar igual que puede no pasar.",
            "1/2 aukera berdinak dira: gertatzeko eta ez gertatzeko aukera bera dago.",
            "1/2 és tan probable com no: pot passar igual que pot no passar.",
            "1/2 é tan probable coma non: pode pasar igual que pode non pasar.",
        ]],
        mistakes: &[
            [
                "Giving the number of favourable outcomes (5) instead of the fraction 5/10.",
                "Dar el número de resultados favorables (5) en vez de la fracción 5/10.",
                "Aldeko emaitzen kopurua (5) ematea, 5/10 zatikia eman beharrean.",
                "Donar el nombre de resultats favorables (5) en lloc de la fracció 5/10.",
                "Dar o número de resultados favorables (5) en vez da fracción 5/10.",
            ],
            [
                "Not simplifying: 5/10 must be written as 1/2.",
                "No simplificar: 5/10 se escribe 1/2.",
                "Ez sinplifikatzea: 5/10 1/2 gisa idatzi behar da.",
                "No simplificar: 5/10 s’escriu 1/2.",
                "Non simplificar: 5/10 escríbese 1/2.",
            ],
        ],
    },
    // ------------------------------------------------------------------ combined_events
    LessonDef {
        key: "combined_events",
        intro: [
            "When two independent things happen together, like tossing a coin and rolling a die, you multiply.",
            "Cuando pasan dos cosas independientes a la vez, como lanzar una moneda y un dado, se multiplica.",
            "Bi gauza independente batera gertatzen direnean, txanpon bat eta dado bat botatzean bezala, biderkatu egiten da.",
            "Quan passen dues coses independents alhora, com llançar una moneda i un dau, es multiplica.",
            "Cando pasan dúas cousas independentes á vez, como lanzar unha moeda e un dado, multiplícase.",
        ],
        steps: &[
            [
                "Number of outcomes: multiply the outcomes of each part (a coin has 2, a die has 6).",
                "Número de resultados: multiplica los resultados de cada parte (una moneda tiene 2, un dado 6).",
                "Emaitza kopurua: biderkatu zati bakoitzaren emaitzak (txanpon batek 2 ditu, dado batek 6).",
                "Nombre de resultats: multiplica els resultats de cada part (una moneda en té 2, un dau 6).",
                "Número de resultados: multiplica os resultados de cada parte (unha moeda ten 2, un dado 6).",
            ],
            [
                "Probability that both happen: multiply the two probabilities.",
                "Probabilidad de que pasen las dos: multiplica las dos probabilidades.",
                "Biak gertatzeko probabilitatea: biderkatu bi probabilitateak.",
                "Probabilitat que passin totes dues: multiplica les dues probabilitats.",
                "Probabilidade de que pasen as dúas: multiplica as dúas probabilidades.",
            ],
            [
                "One counter that is A or B (it cannot be both): add the probabilities. Without putting a counter back, the second draw has one counter less.",
                "Una ficha que es A o B (no puede ser las dos): suma las probabilidades. Si no devuelves la ficha, en la segunda extracción hay una ficha menos.",
                "A edo B den fitxa bat (ezin da biak izan): batu probabilitateak. Fitxa itzultzen ez baduzu, bigarren ateraldian fitxa bat gutxiago dago.",
                "Una fitxa que és A o B (no pot ser les dues coses): suma les probabilitats. Si no tornes la fitxa, a la segona extracció hi ha una fitxa menys.",
                "Unha ficha que é A ou B (non pode ser as dúas cousas): suma as probabilidades. Se non devolves a ficha, na segunda extracción hai unha ficha menos.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "You toss a coin and roll a die. What is the probability of getting heads and an even number? Write it as a fraction in lowest terms.",
                "Lanzas una moneda y un dado. ¿Cuál es la probabilidad de sacar cara y un número par? Escríbela como fracción irreducible.",
                "Txanpon bat eta dado bat botatzen dituzu. Zein da aurkia eta zenbaki bikoiti bat ateratzeko probabilitatea? Idatzi zatiki laburtezin gisa.",
                "Llances una moneda i un dau. Quina és la probabilitat de treure cara i un nombre parell? Escriu-la com a fracció irreductible.",
                "Lanzas unha moeda e un dado. Cal é a probabilidade de sacar cara e un número par? Escríbea como fracción irredutible.",
            ],
            expression: "🪙 🎲 → P = ?",
            steps: &[
                StepDef {
                    text: [
                        "P(heads) = 1/2. The die has 3 even faces out of 6:",
                        "P(cara) = 1/2. El dado tiene 3 caras pares de 6:",
                        "P(aurkia) = 1/2. Dadoak 6 aldetatik 3 bikoiti ditu:",
                        "P(cara) = 1/2. El dau té 3 cares parells de 6:",
                        "P(cara) = 1/2. O dado ten 3 caras pares de 6:",
                    ],
                    expression: Some("3/6 = 1/2"),
                },
                StepDef {
                    text: [
                        "The coin and the die are independent: multiply.",
                        "La moneda y el dado son independientes: multiplica.",
                        "Txanpona eta dadoa independenteak dira: biderkatu.",
                        "La moneda i el dau són independents: multiplica.",
                        "A moeda e o dado son independentes: multiplica.",
                    ],
                    expression: Some("1/2 × 1/2 = 1/4"),
                },
            ],
            answer: "1/4",
            input: Input::Fraction,
            lowest_terms: true,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Check by listing: there are 2 × 6 = 12 outcomes, and 3 of them are heads with an even number: 3/12 = 1/4.",
            "Compruébalo con una lista: hay 2 × 6 = 12 resultados y 3 son cara con un número par: 3/12 = 1/4.",
            "Egiaztatu zerrenda batekin: 2 × 6 = 12 emaitza daude, eta horietatik 3 dira aurkia zenbaki bikoiti batekin: 3/12 = 1/4.",
            "Comprova-ho amb una llista: hi ha 2 × 6 = 12 resultats i 3 són cara amb un nombre parell: 3/12 = 1/4.",
            "Compróbao cunha lista: hai 2 × 6 = 12 resultados e 3 son cara cun número par: 3/12 = 1/4.",
        ]],
        mistakes: &[
            [
                "Adding the probabilities of independent events (1/2 + 1/2 = 1) instead of multiplying them.",
                "Sumar las probabilidades de sucesos independientes (1/2 + 1/2 = 1) en vez de multiplicarlas.",
                "Gertaera independenteen probabilitateak batzea (1/2 + 1/2 = 1), biderkatu beharrean.",
                "Sumar les probabilitats d’esdeveniments independents (1/2 + 1/2 = 1) en lloc de multiplicar-les.",
                "Sumar as probabilidades de sucesos independentes (1/2 + 1/2 = 1) en vez de multiplicalas.",
            ],
            [
                "Taking two counters without putting the first one back, but still using the same total for the second one.",
                "Sacar dos fichas sin devolver la primera, pero usar el mismo total para la segunda.",
                "Bi fitxa ateratzea lehenengoa itzuli gabe, baina bigarrenerako guztizko bera erabiltzea.",
                "Treure dues fitxes sense tornar la primera, però fer servir el mateix total per a la segona.",
                "Sacar dúas fichas sen devolver a primeira, pero usar o mesmo total para a segunda.",
            ],
        ],
    },
];

/// 🍎 12, 🍌 7, 🍇 9 on a 0–14 axis in steps of 2.
fn fruit_chart() -> Figure {
    Figure::BarChart {
        categories: vec!["🍎".into(), "🍌".into(), "🍇".into()],
        values: vec![12, 7, 9],
        axis_max: 14,
        axis_step: 2,
        glyph: None,
        glyph_value: None,
        category_names: names(&["🍎", "🍌", "🍇"]),
    }
}

/// The localized names of some category emoji.
fn names(cats: &[&str]) -> Vec<L10n> {
    cats.iter().filter_map(|c| name_of(c)).collect()
}

/// 🐱 90° (asked, no text), 🐶 180°, 🐰 90°.
fn pet_pie() -> Figure {
    Figure::PieChart {
        sectors: vec![
            Sector {
                label: "🐱".into(),
                angle: 90,
                text: None,
                name: name_of("🐱"),
            },
            Sector {
                label: "🐶".into(),
                angle: 180,
                text: Some("180°".into()),
                name: name_of("🐶"),
            },
            Sector {
                label: "🐰".into(),
                angle: 90,
                text: Some("90°".into()),
                name: name_of("🐰"),
            },
        ],
        spinner: false,
    }
}
