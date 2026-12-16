//! World 16 lessons (cycle 30): logic, sets & matrices.

use super::{ExampleDef, LessonDef, StepDef};
use crate::answer::Input;
use crate::figure::{labels, Figure};

/// The Venn diagram of the `sets_venn` example: n(A) = 13, the region only in A asked.
fn venn_example() -> Figure {
    Figure::Venn {
        sets: vec!["A".into(), "B".into()],
        regions: labels([
            ("A", "?".into()),
            ("AB", "3".into()),
            ("B", "4".into()),
            ("", "5".into()),
        ]),
        shaded: vec![],
    }
}

pub(super) const LESSONS: &[LessonDef] = &[
    LessonDef {
        key: "sets_venn",
        intro: [
            "A set is a collection of elements, like A = {1, 2, 5, 8}. A Venn diagram draws each set as a circle inside a box, the universal set U.",
            "Un conjunto es una colección de elementos, como A = {1, 2, 5, 8}. Un diagrama de Venn dibuja cada conjunto como un círculo dentro de un rectángulo, el conjunto universal U.",
            "Multzo bat elementu-bilduma bat da, A = {1, 2, 5, 8} adibidez. Venn diagrama batek multzo bakoitza zirkulu gisa marrazten du laukizuzen baten barruan, U multzo unibertsalean.",
            "Un conjunt és una col·lecció d’elements, com A = {1, 2, 5, 8}. Un diagrama de Venn dibuixa cada conjunt com un cercle dins d’un rectangle, el conjunt universal U.",
            "Un conxunto é unha colección de elementos, como A = {1, 2, 5, 8}. Un diagrama de Venn debuxa cada conxunto como un círculo dentro dun rectángulo, o conxunto universal U.",
        ],
        steps: &[
            [
                "A ∪ B (union): the elements in A or in B. A ∩ B (intersection): the elements in both. A ∖ B: the elements of A that are not in B. A′ (complement): everything in U that is not in A.",
                "A ∪ B (unión): los elementos que están en A o en B. A ∩ B (intersección): los que están en los dos. A ∖ B: los elementos de A que no están en B. A′ (complementario): todo lo de U que no está en A.",
                "A ∪ B (bildura): A-n edo B-n dauden elementuak. A ∩ B (ebakidura): bietan daudenak. A ∖ B: B-n ez dauden A-ren elementuak. A′ (osagarria): U-n dagoen eta A-n ez dagoen guztia.",
                "A ∪ B (unió): els elements que són a A o a B. A ∩ B (intersecció): els que són als dos. A ∖ B: els elements d’A que no són a B. A′ (complementari): tot el que és a U i no és a A.",
                "A ∪ B (unión): os elementos que están en A ou en B. A ∩ B (intersección): os que están nos dous. A ∖ B: os elementos de A que non están en B. A′ (complementario): todo o de U que non está en A.",
            ],
            [
                "n(A) is the number of elements of A. To count A ∪ B, the overlap must not be counted twice: n(A ∪ B) = n(A) + n(B) − n(A ∩ B).",
                "n(A) es el número de elementos de A. Para contar A ∪ B, la intersección no se debe contar dos veces: n(A ∪ B) = n(A) + n(B) − n(A ∩ B).",
                "n(A) A-ren elementu kopurua da. A ∪ B zenbatzeko, ebakidura ez da bi aldiz zenbatu behar: n(A ∪ B) = n(A) + n(B) − n(A ∩ B).",
                "n(A) és el nombre d’elements d’A. Per comptar A ∪ B, la intersecció no s’ha de comptar dues vegades: n(A ∪ B) = n(A) + n(B) − n(A ∩ B).",
                "n(A) é o número de elementos de A. Para contar A ∪ B, a intersección non se debe contar dúas veces: n(A ∪ B) = n(A) + n(B) − n(A ∩ B).",
            ],
            [
                "In a Venn diagram with counts, the number for a whole set is the sum of all the regions inside its circle.",
                "En un diagrama de Venn con números, el total de un conjunto es la suma de todas las regiones de dentro de su círculo.",
                "Zenbakidun Venn diagrama batean, multzo baten guztizkoa bere zirkuluaren barruko eskualde guztien batura da.",
                "En un diagrama de Venn amb nombres, el total d’un conjunt és la suma de totes les regions de dins del seu cercle.",
                "Nun diagrama de Venn con números, o total dun conxunto é a suma de todas as rexións de dentro do seu círculo.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "The diagram shows how many elements are in each region. How many are in the region marked “?”?",
                "El diagrama muestra cuántos elementos hay en cada región. ¿Cuántos hay en la región marcada con “?”?",
                "Diagramak eskualde bakoitzean zenbat elementu dauden erakusten du. Zenbat daude “?” duen eskualdean?",
                "El diagrama mostra quants elements hi ha a cada regió. Quants n’hi ha a la regió marcada amb “?”?",
                "O diagrama mostra cantos elementos hai en cada rexión. Cantos hai na rexión marcada con “?”?",
            ],
            expression: "n(A) = 13 → n(A ∖ B) = ?",
            steps: &[
                StepDef {
                    text: [
                        "The circle of A has two regions: only A (the “?”) and A ∩ B (3).",
                        "El círculo de A tiene dos regiones: solo A (la “?”) y A ∩ B (3).",
                        "A-ren zirkuluak bi eskualde ditu: A bakarrik (“?”) eta A ∩ B (3).",
                        "El cercle d’A té dues regions: només A (la “?”) i A ∩ B (3).",
                        "O círculo de A ten dúas rexións: só A (a “?”) e A ∩ B (3).",
                    ],
                    expression: Some("n(A) = n(A ∖ B) + n(A ∩ B)"),
                },
                StepDef {
                    text: [
                        "Take the overlap away from the total of A.",
                        "Quita la intersección del total de A.",
                        "Kendu ebakidura A-ren guztizkotik.",
                        "Treu la intersecció del total d’A.",
                        "Quita a intersección do total de A.",
                    ],
                    expression: Some("n(A ∖ B) = 13 − 3 = 10"),
                },
            ],
            answer: "10",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: Some(venn_example),
        },
        tips: &[[
            "Check: 10 + 3 = 13, the number given for A.",
            "Comprueba: 10 + 3 = 13, el número dado para A.",
            "Egiaztatu: 10 + 3 = 13, A-rako emandako zenbakia.",
            "Comprova-ho: 10 + 3 = 13, el nombre donat per a A.",
            "Comproba: 10 + 3 = 13, o número dado para A.",
        ]],
        mistakes: &[
            [
                "Swapping ∪ and ∩: union keeps everything, intersection only what is shared.",
                "Confundir ∪ y ∩: la unión lo reúne todo, la intersección solo lo común.",
                "∪ eta ∩ nahastea: bildurak dena biltzen du, ebakidurak komuna dena bakarrik.",
                "Confondre ∪ i ∩: la unió ho reuneix tot, la intersecció només el que és comú.",
                "Confundir ∪ e ∩: a unión reúne todo, a intersección só o común.",
            ],
            [
                "Adding n(A) + n(B) for A ∪ B without taking off n(A ∩ B).",
                "Sumar n(A) + n(B) para A ∪ B sin restar n(A ∩ B).",
                "A ∪ B kalkulatzeko n(A) + n(B) batzea n(A ∩ B) kendu gabe.",
                "Sumar n(A) + n(B) per a A ∪ B sense restar n(A ∩ B).",
                "Sumar n(A) + n(B) para A ∪ B sen restar n(A ∩ B).",
            ],
        ],
    },
    LessonDef {
        key: "logic_truth_tables",
        intro: [
            "A statement is true (T) or false (F). Statements p, q are joined with connectives: ¬p (not p), p ∧ q (p and q), p ∨ q (p or q), p → q (if p then q), p ↔ q (p if and only if q).",
            "Un enunciado es verdadero (V) o falso (F). Los enunciados p, q se unen con conectivas: ¬p (no p), p ∧ q (p y q), p ∨ q (p o q), p → q (si p entonces q), p ↔ q (p si y solo si q).",
            "Enuntziatu bat egia (E) edo faltsua (F) da. p, q enuntziatuak lokailuekin lotzen dira: ¬p (ez p), p ∧ q (p eta q), p ∨ q (p edo q), p → q (p bada, orduan q), p ↔ q (p baldin eta soilik baldin q).",
            "Un enunciat és vertader (V) o fals (F). Els enunciats p, q s’uneixen amb connectives: ¬p (no p), p ∧ q (p i q), p ∨ q (p o q), p → q (si p aleshores q), p ↔ q (p si i només si q).",
            "Un enunciado é verdadeiro (V) ou falso (F). Os enunciados p, q únense con conectivas: ¬p (non p), p ∧ q (p e q), p ∨ q (p ou q), p → q (se p entón q), p ↔ q (p se e só se q).",
        ],
        steps: &[
            [
                "p ∧ q is T only when both are T. p ∨ q is T when at least one is T (also both). ¬ turns T into F and F into T.",
                "p ∧ q es V solo si los dos son V. p ∨ q es V si al menos uno es V (también los dos). ¬ cambia V por F y F por V.",
                "p ∧ q E da biak E direnean bakarrik. p ∨ q E da gutxienez bat E denean (baita biak ere). ¬ ikurrak E F bihurtzen du eta F E.",
                "p ∧ q és V només si tots dos són V. p ∨ q és V si almenys un és V (també tots dos). ¬ canvia V per F i F per V.",
                "p ∧ q é V só se os dous son V. p ∨ q é V se polo menos un é V (tamén os dous). ¬ cambia V por F e F por V.",
            ],
            [
                "p → q is F only when p is T and q is F. p ↔ q is T when p and q have the same value.",
                "p → q es F solo cuando p es V y q es F. p ↔ q es V cuando p y q tienen el mismo valor.",
                "p → q F da p E eta q F direnean bakarrik. p ↔ q E da p-k eta q-k balio bera dutenean.",
                "p → q és F només quan p és V i q és F. p ↔ q és V quan p i q tenen el mateix valor.",
                "p → q é F só cando p é V e q é F. p ↔ q é V cando p e q teñen o mesmo valor.",
            ],
            [
                "A truth table tries every combination: 4 rows for p, q and 8 rows for p, q, r. Two statements are equivalent (≡) when their columns are the same.",
                "Una tabla de verdad prueba todas las combinaciones: 4 filas para p, q y 8 filas para p, q, r. Dos enunciados son equivalentes (≡) si sus columnas son iguales.",
                "Egia-taula batek konbinazio guztiak probatzen ditu: 4 errenkada p, q-rako eta 8 errenkada p, q, r-rako. Bi enuntziatu baliokideak (≡) dira zutabeak berdinak badituzte.",
                "Una taula de veritat prova totes les combinacions: 4 files per a p, q i 8 files per a p, q, r. Dos enunciats són equivalents (≡) si les seves columnes són iguals.",
                "Unha táboa de verdade proba todas as combinacións: 4 filas para p, q e 8 filas para p, q, r. Dous enunciados son equivalentes (≡) se as súas columnas son iguais.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Is the statement true or false for these values?",
                "¿El enunciado es verdadero o falso con estos valores?",
                "Enuntziatua egia ala faltsua da balio hauekin?",
                "L’enunciat és vertader o fals amb aquests valors?",
                "O enunciado é verdadeiro ou falso con estes valores?",
            ],
            expression: "p = T, q = F: (p ∧ ¬q) → q",
            steps: &[
                StepDef {
                    text: [
                        "Work from the inside out: first ¬q, then the bracket.",
                        "Trabaja de dentro hacia fuera: primero ¬q y después el paréntesis.",
                        "Egin barrutik kanpora: lehenik ¬q, eta gero parentesia.",
                        "Treballa de dins cap a fora: primer ¬q i després el parèntesi.",
                        "Traballa de dentro cara a fóra: primeiro ¬q e despois a paréntese.",
                    ],
                    expression: Some("¬q = T; p ∧ ¬q = T"),
                },
                StepDef {
                    text: [
                        "Now the implication: true → false is the only false case.",
                        "Ahora la implicación: verdadero → falso es el único caso falso.",
                        "Orain inplikazioa: egia → faltsua da kasu faltsu bakarra.",
                        "Ara la implicació: vertader → fals és l’únic cas fals.",
                        "Agora a implicación: verdadeiro → falso é o único caso falso.",
                    ],
                    expression: Some("(p ∧ ¬q) → q = T → F = F"),
                },
            ],
            answer: "F",
            input: Input::Choice,
            lowest_terms: false,
            choices: Some(&["T", "F"]),
            figure: None,
        },
        tips: &[[
            "¬(p ∧ q) ≡ ¬p ∨ ¬q and ¬(p ∨ q) ≡ ¬p ∧ ¬q (De Morgan’s laws); p → q ≡ ¬q → ¬p (contrapositive).",
            "¬(p ∧ q) ≡ ¬p ∨ ¬q y ¬(p ∨ q) ≡ ¬p ∧ ¬q (leyes de De Morgan); p → q ≡ ¬q → ¬p (contrarrecíproco).",
            "¬(p ∧ q) ≡ ¬p ∨ ¬q eta ¬(p ∨ q) ≡ ¬p ∧ ¬q (De Morganen legeak); p → q ≡ ¬q → ¬p (kontrako elkarrekikoa).",
            "¬(p ∧ q) ≡ ¬p ∨ ¬q i ¬(p ∨ q) ≡ ¬p ∧ ¬q (lleis de De Morgan); p → q ≡ ¬q → ¬p (contrarecíproc).",
            "¬(p ∧ q) ≡ ¬p ∨ ¬q e ¬(p ∨ q) ≡ ¬p ∧ ¬q (leis de De Morgan); p → q ≡ ¬q → ¬p (contrarrecíproco).",
        ]],
        mistakes: &[
            [
                "Thinking p → q is false when p is false: with a false p the implication is always true.",
                "Pensar que p → q es falso cuando p es falso: con p falso la implicación siempre es verdadera.",
                "p faltsua denean p → q faltsua dela pentsatzea: p faltsua bada, inplikazioa beti da egia.",
                "Pensar que p → q és fals quan p és fals: amb p fals la implicació sempre és vertadera.",
                "Pensar que p → q é falso cando p é falso: con p falso a implicación sempre é verdadeira.",
            ],
            [
                "Confusing p → q with its converse q → p: they are not equivalent.",
                "Confundir p → q con su recíproco q → p: no son equivalentes.",
                "p → q eta bere elkarrekikoa q → p nahastea: ez dira baliokideak.",
                "Confondre p → q amb el seu recíproc q → p: no són equivalents.",
                "Confundir p → q co seu recíproco q → p: non son equivalentes.",
            ],
        ],
    },
    LessonDef {
        key: "matrix_operations",
        intro: [
            "A matrix is a table of numbers in rows and columns, like A = [[2, −1], [3, 4]] (2 rows, 2 columns: a 2 × 2 matrix).",
            "Una matriz es una tabla de números en filas y columnas, como A = [[2, −1], [3, 4]] (2 filas y 2 columnas: una matriz 2 × 2).",
            "Matrize bat errenkada eta zutabetan antolatutako zenbaki-taula bat da, A = [[2, −1], [3, 4]] adibidez (2 errenkada eta 2 zutabe: 2 × 2 matrize bat).",
            "Una matriu és una taula de nombres en files i columnes, com A = [[2, −1], [3, 4]] (2 files i 2 columnes: una matriu 2 × 2).",
            "Unha matriz é unha táboa de números en filas e columnas, como A = [[2, −1], [3, 4]] (2 filas e 2 columnas: unha matriz 2 × 2).",
        ],
        steps: &[
            [
                "The entry in row i, column j is written with subscripts, row first: A₂₁ is in row 2, column 1.",
                "La entrada de la fila i, columna j se escribe con subíndices, primero la fila: A₂₁ está en la fila 2, columna 1.",
                "i errenkadako eta j zutabeko elementua azpiindizeekin idazten da, lehenik errenkada: A₂₁ 2. errenkadan eta 1. zutabean dago.",
                "L’element de la fila i, columna j s’escriu amb subíndexs, primer la fila: A₂₁ és a la fila 2, columna 1.",
                "O elemento da fila i, columna j escríbese con subíndices, primeiro a fila: A₂₁ está na fila 2, columna 1.",
            ],
            [
                "A + B and A − B work entry by entry (same size only). 3A multiplies every entry by 3. Aᵀ (transpose) turns the rows into columns.",
                "A + B y A − B se hacen entrada a entrada (solo con el mismo tamaño). 3A multiplica cada entrada por 3. Aᵀ (traspuesta) convierte las filas en columnas.",
                "A + B eta A − B elementuz elementu egiten dira (neurri bereko matrizeekin bakarrik). 3A eragiketak elementu bakoitza 3z biderkatzen du. Aᵀ (iraulia) eragiketak errenkadak zutabe bihurtzen ditu.",
                "A + B i A − B es fan element a element (només amb la mateixa mida). 3A multiplica cada element per 3. Aᵀ (transposada) converteix les files en columnes.",
                "A + B e A − B fanse elemento a elemento (só co mesmo tamaño). 3A multiplica cada elemento por 3. Aᵀ (trasposta) converte as filas en columnas.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the matrix.",
                "Calcula la matriz.",
                "Kalkulatu matrizea.",
                "Calcula la matriu.",
                "Calcula a matriz.",
            ],
            expression: "A = [[2, −1], [3, 4]], B = [[1, 5], [−2, 3]] → A + B = ?",
            steps: &[
                StepDef {
                    text: [
                        "Add the entries in the same position.",
                        "Suma las entradas que están en la misma posición.",
                        "Batu posizio berean dauden elementuak.",
                        "Suma els elements que són a la mateixa posició.",
                        "Suma os elementos que están na mesma posición.",
                    ],
                    expression: Some("(A + B)₁₁ = 2 + 1 = 3; (A + B)₁₂ = −1 + 5 = 4; (A + B)₂₁ = 3 + (−2) = 1; (A + B)₂₂ = 4 + 3 = 7"),
                },
                StepDef {
                    text: [
                        "Write the four results in their places.",
                        "Escribe los cuatro resultados en su sitio.",
                        "Idatzi lau emaitzak bere tokian.",
                        "Escriu els quatre resultats al seu lloc.",
                        "Escribe os catro resultados no seu sitio.",
                    ],
                    expression: Some("A + B = [[3, 4], [1, 7]]"),
                },
            ],
            answer: "[[3, 4], [1, 7]]",
            input: Input::Matrix,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Type a matrix row by row: [[3, 4], [1, 7]].",
            "Escribe una matriz fila a fila: [[3, 4], [1, 7]].",
            "Idatzi matrize bat errenkadaz errenkada: [[3, 4], [1, 7]].",
            "Escriu una matriu fila a fila: [[3, 4], [1, 7]].",
            "Escribe unha matriz fila a fila: [[3, 4], [1, 7]].",
        ]],
        mistakes: &[
            [
                "Reading A₂₁ as row 1, column 2: the row always comes first.",
                "Leer A₂₁ como fila 1, columna 2: la fila siempre va primero.",
                "A₂₁ 1. errenkada eta 2. zutabe gisa irakurtzea: errenkada beti doa lehenik.",
                "Llegir A₂₁ com a fila 1, columna 2: la fila sempre va primer.",
                "Ler A₂₁ como fila 1, columna 2: a fila sempre vai primeiro.",
            ],
            [
                "Adding 3 to every entry for 3A instead of multiplying by 3.",
                "Sumar 3 a cada entrada para 3A en vez de multiplicar por 3.",
                "3A kalkulatzeko elementu bakoitzari 3 batzea, 3z biderkatu beharrean.",
                "Sumar 3 a cada element per a 3A en lloc de multiplicar per 3.",
                "Sumar 3 a cada elemento para 3A en vez de multiplicar por 3.",
            ],
        ],
    },
    LessonDef {
        key: "matrix_multiplication",
        intro: [
            "To multiply matrices, each entry of AB is a row of A times a column of B: multiply in pairs and add.",
            "Para multiplicar matrices, cada entrada de AB es una fila de A por una columna de B: multiplica por parejas y suma.",
            "Matrizeak biderkatzeko, AB-ren elementu bakoitza A-ren errenkada bat bider B-ren zutabe bat da: biderkatu binaka eta batu.",
            "Per multiplicar matrius, cada element d’AB és una fila d’A per una columna de B: multiplica per parelles i suma.",
            "Para multiplicar matrices, cada elemento de AB é unha fila de A por unha columna de B: multiplica por parellas e suma.",
        ],
        steps: &[
            [
                "AB exists only when A has as many columns as B has rows. A 2 × 3 matrix times a 3 × 4 matrix gives a 2 × 4 matrix.",
                "AB solo existe si A tiene tantas columnas como filas tiene B. Una matriz 2 × 3 por una 3 × 4 da una matriz 2 × 4.",
                "AB A-k B-k errenkadak adina zutabe dituenean bakarrik dago. 2 × 3 matrize bat bider 3 × 4 matrize bat 2 × 4 matrize bat da.",
                "AB només existeix si A té tantes columnes com files té B. Una matriu 2 × 3 per una 3 × 4 dona una matriu 2 × 4.",
                "AB só existe se A ten tantas columnas como filas ten B. Unha matriz 2 × 3 por unha 3 × 4 dá unha matriz 2 × 4.",
            ],
            [
                "The order matters: in general AB and BA are different.",
                "El orden importa: en general AB y BA son distintas.",
                "Ordenak garrantzia du: oro har, AB eta BA desberdinak dira.",
                "L’ordre importa: en general AB i BA són diferents.",
                "A orde importa: en xeral AB e BA son distintas.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the matrix.",
                "Calcula la matriz.",
                "Kalkulatu matrizea.",
                "Calcula la matriu.",
                "Calcula a matriz.",
            ],
            expression: "A = [[1, 2], [3, −1]], B = [[2, 1], [−1, 4]] → AB = ?",
            steps: &[
                StepDef {
                    text: [
                        "Row 1 of A times each column of B.",
                        "La fila 1 de A por cada columna de B.",
                        "A-ren 1. errenkada bider B-ren zutabe bakoitza.",
                        "La fila 1 d’A per cada columna de B.",
                        "A fila 1 de A por cada columna de B.",
                    ],
                    expression: Some("(AB)₁₁ = 1 × 2 + 2 × (−1) = 0; (AB)₁₂ = 1 × 1 + 2 × 4 = 9"),
                },
                StepDef {
                    text: [
                        "Row 2 of A times each column of B.",
                        "La fila 2 de A por cada columna de B.",
                        "A-ren 2. errenkada bider B-ren zutabe bakoitza.",
                        "La fila 2 d’A per cada columna de B.",
                        "A fila 2 de A por cada columna de B.",
                    ],
                    expression: Some("(AB)₂₁ = 3 × 2 + (−1) × (−1) = 7; (AB)₂₂ = 3 × 1 + (−1) × 4 = −1"),
                },
                StepDef {
                    text: [
                        "Put the four entries together.",
                        "Junta las cuatro entradas.",
                        "Elkartu lau elementuak.",
                        "Ajunta els quatre elements.",
                        "Xunta os catro elementos.",
                    ],
                    expression: Some("AB = [[0, 9], [7, −1]]"),
                },
            ],
            answer: "[[0, 9], [7, -1]]",
            input: Input::Matrix,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "Size check first: (2 × 2)(2 × 2) gives 2 × 2; the inner numbers must match.",
            "Primero comprueba los tamaños: (2 × 2)(2 × 2) da 2 × 2; los números de dentro tienen que coincidir.",
            "Lehenik egiaztatu neurriak: (2 × 2)(2 × 2) eginda 2 × 2; barruko zenbakiek bat etorri behar dute.",
            "Primer comprova les mides: (2 × 2)(2 × 2) dona 2 × 2; els nombres de dins han de coincidir.",
            "Primeiro comproba os tamaños: (2 × 2)(2 × 2) dá 2 × 2; os números de dentro teñen que coincidir.",
        ]],
        mistakes: &[
            [
                "Multiplying entry by entry (1 × 2, 2 × 1, …): that is not the matrix product.",
                "Multiplicar entrada a entrada (1 × 2, 2 × 1, …): eso no es el producto de matrices.",
                "Elementuz elementu biderkatzea (1 × 2, 2 × 1, …): hori ez da matrizeen biderkadura.",
                "Multiplicar element a element (1 × 2, 2 × 1, …): això no és el producte de matrius.",
                "Multiplicar elemento a elemento (1 × 2, 2 × 1, …): iso non é o produto de matrices.",
            ],
            [
                "Working out BA when AB is asked.",
                "Calcular BA cuando se pide AB.",
                "AB eskatzen denean BA kalkulatzea.",
                "Calcular BA quan es demana AB.",
                "Calcular BA cando se pide AB.",
            ],
        ],
    },
    LessonDef {
        key: "determinants_systems",
        intro: [
            "The determinant of a square matrix is one number: det [[a, b], [c, d]] = a × d − b × c. A is invertible (has A⁻¹) exactly when det(A) is not 0.",
            "El determinante de una matriz cuadrada es un número: det [[a, b], [c, d]] = a × d − b × c. A es invertible (tiene A⁻¹) justo cuando det(A) no es 0.",
            "Matrize karratu baten determinantea zenbaki bat da: det [[a, b], [c, d]] = a × d − b × c. A alderanzgarria da (A⁻¹ du) det(A) 0 ez denean, hain zuzen.",
            "El determinant d’una matriu quadrada és un nombre: det [[a, b], [c, d]] = a × d − b × c. A és invertible (té A⁻¹) justament quan det(A) no és 0.",
            "O determinante dunha matriz cadrada é un número: det [[a, b], [c, d]] = a × d − b × c. A é invertible (ten A⁻¹) xusto cando det(A) non é 0.",
        ],
        steps: &[
            [
                "Inverse of a 2 × 2 matrix: swap a and d, change the signs of b and c, divide by det(A): A⁻¹ = 1/det(A) × [[d, −b], [−c, a]].",
                "Inversa de una matriz 2 × 2: intercambia a y d, cambia el signo de b y c y divide entre det(A): A⁻¹ = 1/det(A) × [[d, −b], [−c, a]].",
                "2 × 2 matrize baten alderantzizkoa: trukatu a eta d, aldatu b eta c-ren zeinua eta zatitu det(A)-z: A⁻¹ = 1/det(A) × [[d, −b], [−c, a]].",
                "Inversa d’una matriu 2 × 2: intercanvia a i d, canvia el signe de b i c i divideix per det(A): A⁻¹ = 1/det(A) × [[d, −b], [−c, a]].",
                "Inversa dunha matriz 2 × 2: intercambia a e d, cambia o signo de b e c e divide entre det(A): A⁻¹ = 1/det(A) × [[d, −b], [−c, a]].",
            ],
            [
                "Cramer’s rule for ax + by = e, cx + dy = f: D = a × d − b × c, x = Dx ÷ D and y = Dy ÷ D, where Dx and Dy replace the column of x or y with e, f.",
                "Regla de Cramer para ax + by = e, cx + dy = f: D = a × d − b × c, x = Dx ÷ D e y = Dy ÷ D, donde Dx y Dy cambian la columna de x o de y por e, f.",
                "Cramerren erregela ax + by = e, cx + dy = f sistemarako: D = a × d − b × c, x = Dx ÷ D eta y = Dy ÷ D; Dx eta Dy-n x-ren edo y-ren zutabea e, f zenbakiekin ordezten da.",
                "Regla de Cramer per a ax + by = e, cx + dy = f: D = a × d − b × c, x = Dx ÷ D i y = Dy ÷ D, on Dx i Dy canvien la columna de x o de y per e, f.",
                "Regra de Cramer para ax + by = e, cx + dy = f: D = a × d − b × c, x = Dx ÷ D e y = Dy ÷ D, onde Dx e Dy cambian a columna de x ou de y por e, f.",
            ],
        ],
        example: ExampleDef {
            prompt: [
                "Work out the determinant.",
                "Calcula el determinante.",
                "Kalkulatu determinantea.",
                "Calcula el determinant.",
                "Calcula o determinante.",
            ],
            expression: "A = [[3, 1], [2, 4]] → det(A) = ?",
            steps: &[
                StepDef {
                    text: [
                        "Main diagonal product minus the other diagonal product.",
                        "Producto de la diagonal principal menos el producto de la otra diagonal.",
                        "Diagonal nagusiaren biderkadura ken beste diagonalaren biderkadura.",
                        "Producte de la diagonal principal menys el producte de l’altra diagonal.",
                        "Produto da diagonal principal menos o produto da outra diagonal.",
                    ],
                    expression: Some("det(A) = 3 × 4 − 1 × 2"),
                },
                StepDef {
                    text: [
                        "Work it out.",
                        "Calcúlalo.",
                        "Kalkulatu.",
                        "Calcula-ho.",
                        "Calcúlao.",
                    ],
                    expression: Some("det(A) = 12 − 2 = 10"),
                },
            ],
            answer: "10",
            input: Input::Integer,
            lowest_terms: false,
            choices: None,
            figure: None,
        },
        tips: &[[
            "det(A) = 10 is not 0, so this A has an inverse.",
            "det(A) = 10 no es 0, así que esta A tiene inversa.",
            "det(A) = 10 ez da 0; beraz, A honek alderantzizkoa du.",
            "det(A) = 10 no és 0, així que aquesta A té inversa.",
            "det(A) = 10 non é 0, así que esta A ten inversa.",
        ]],
        mistakes: &[
            [
                "Adding the two diagonal products (3 × 4 + 1 × 2 = 14) instead of subtracting them.",
                "Sumar los productos de las dos diagonales (3 × 4 + 1 × 2 = 14) en vez de restarlos.",
                "Bi diagonalen biderkadurak batzea (3 × 4 + 1 × 2 = 14), kendu beharrean.",
                "Sumar els productes de les dues diagonals (3 × 4 + 1 × 2 = 14) en lloc de restar-los.",
                "Sumar os produtos das dúas diagonais (3 × 4 + 1 × 2 = 14) en vez de restalos.",
            ],
            [
                "In the inverse, forgetting to divide by det(A) or to change the signs of b and c.",
                "En la inversa, olvidar dividir entre det(A) o cambiar el signo de b y c.",
                "Alderantzizkoan, det(A)-z zatitzea edo b eta c-ren zeinua aldatzea ahaztea.",
                "A la inversa, oblidar dividir per det(A) o canviar el signe de b i c.",
                "Na inversa, esquecer dividir entre det(A) ou cambiar o signo de b e c.",
            ],
        ],
    },
];
