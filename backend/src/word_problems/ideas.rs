//! The short reasons that introduce each step of an explanation, `[en, es, eu, ca, gl]`.

use super::T;

/// World 7: name the unknown, write the equation, solve it.
pub const EQUATION: T = [
    "Call the number you are looking for x: {eq}. Work it out step by step: {steps}. So x = {x}.",
    "Llama x al número que buscas: {eq}. Calcula paso a paso: {steps}. Así que x = {x}.",
    "Deitu x bilatzen ari zaren zenbakiari: {eq}. Kalkulatu urratsez urrats: {steps}. Beraz, x = {x}.",
    "Anomena x el nombre que busques: {eq}. Calcula pas a pas: {steps}. Per tant, x = {x}.",
    "Chama x ao número que buscas: {eq}. Calcula paso a paso: {steps}. Polo tanto, x = {x}.",
];

pub const TOTAL: T = ["In total", "En total", "Guztira", "En total", "En total"];
pub const ADD: T = ["Add", "Suma", "Batu", "Suma", "Suma"];
pub const LEFT: T = [
    "What is left",
    "Lo que queda",
    "Geratzen dena",
    "El que queda",
    "O que queda",
];
pub const MISSING: T = [
    "What is missing",
    "Lo que falta",
    "Falta dena",
    "El que falta",
    "O que falta",
];
pub const DIFFERENCE: T = [
    "The difference",
    "La diferencia",
    "Aldea",
    "La diferència",
    "A diferenza",
];
pub const BEFORE: T = [
    "What there was before",
    "Lo que había antes",
    "Lehen zegoena",
    "El que hi havia abans",
    "O que había antes",
];
pub const GROUPS: T = [
    "Equal groups",
    "Grupos iguales",
    "Talde berdinak",
    "Grups iguals",
    "Grupos iguais",
];
pub const SHARE: T = [
    "Share equally",
    "Reparte a partes iguales",
    "Banatu zati berdinetan",
    "Reparteix a parts iguals",
    "Reparte a partes iguais",
];
pub const HOW_MANY: T = [
    "How many groups",
    "Cuántos grupos salen",
    "Zenbat talde ateratzen diren",
    "Quants grups surten",
    "Cantos grupos saen",
];
pub const ONE_MORE: T = [
    "One more for the rest",
    "Uno más para el resto",
    "Bat gehiago gainerakoentzat",
    "Un més per a la resta",
    "Un máis para o resto",
];
pub const LEFT_OVER: T = [
    "What is left over",
    "Lo que sobra",
    "Soberan geratzen dena",
    "El que sobra",
    "O que sobra",
];
pub const COST: T = [
    "The cost",
    "Lo que cuesta",
    "Kostua",
    "El que costa",
    "O que custa",
];
pub const CHANGE: T = [
    "The change",
    "Lo que te devuelven",
    "Itzulkina",
    "El canvi",
    "O que che devolven",
];
pub const ONE_PART: T = [
    "One part",
    "Una parte",
    "Zati bat",
    "Una part",
    "Unha parte",
];
pub const THOSE_PARTS: T = [
    "The parts you need",
    "Las partes que necesitas",
    "Behar dituzun zatiak",
    "Les parts que necessites",
    "As partes que necesitas",
];
pub const THE_PART: T = [
    "That part",
    "Esa parte",
    "Zati hori",
    "Aquesta part",
    "Esa parte",
];
pub const ALL_PARTS: T = [
    "All the parts",
    "Todas las partes",
    "Zati guztiak",
    "Totes les parts",
    "Todas as partes",
];
pub const AS_FRACTION: T = [
    "As a fraction",
    "Como fracción",
    "Zatiki gisa",
    "Com a fracció",
    "Como fracción",
];
pub const PERCENTAGE: T = [
    "The percentage",
    "El porcentaje",
    "Ehunekoa",
    "El percentatge",
    "A porcentaxe",
];
pub const DISCOUNT: T = [
    "The discount",
    "El descuento",
    "Beherapena",
    "El descompte",
    "O desconto",
];
pub const TO_PAY: T = [
    "What you pay",
    "Lo que pagas",
    "Ordaintzen duzuna",
    "El que pagues",
    "O que pagas",
];
pub const TIMES: T = [
    "How many times",
    "Cuántas veces",
    "Zenbat aldiz",
    "Quantes vegades",
    "Cantas veces",
];
pub const SAME_UNIT: T = [
    "In the same unit",
    "En la misma unidad",
    "Unitate berean",
    "En la mateixa unitat",
    "Na mesma unidade",
];
pub const LONG_AND_WIDE: T = [
    "Length plus width",
    "Largo más ancho",
    "Luzera gehi zabalera",
    "Llargada més amplada",
    "Longo máis ancho",
];
pub const PERIMETER: T = [
    "The perimeter",
    "El perímetro",
    "Perimetroa",
    "El perímetre",
    "O perímetro",
];
pub const AREA: T = ["The area", "El área", "Azalera", "L’àrea", "A área"];
pub const VOLUME: T = [
    "The volume",
    "El volumen",
    "Bolumena",
    "El volum",
    "O volume",
];
pub const FULL_TURN: T = [
    "A full turn is 360°",
    "Una vuelta completa son 360°",
    "Bira oso bat 360° da",
    "Una volta completa són 360°",
    "Unha volta completa son 360°",
];
pub const PYTHAGORAS: T = [
    "Pythagoras",
    "Pitágoras",
    "Pitagoras",
    "Pitàgores",
    "Pitágoras",
];
pub const ROOT: T = [
    "The square root",
    "La raíz cuadrada",
    "Erro karratua",
    "L’arrel quadrada",
    "A raíz cadrada",
];
pub const CIRCUMFERENCE: T = [
    "The circumference",
    "La longitud de la circunferencia",
    "Zirkunferentziaren luzera",
    "La longitud de la circumferència",
    "A lonxitude da circunferencia",
];
pub const TWO_ANGLES: T = [
    "The two equal angles together",
    "Los dos ángulos iguales juntos",
    "Bi angelu berdinak batera",
    "Els dos angles iguals junts",
    "Os dous ángulos iguais xuntos",
];
pub const PIECES: T = [
    "How many pieces",
    "Cuántos trozos salen",
    "Zenbat zati ateratzen diren",
    "Quants trossos surten",
    "Cantos anacos saen",
];
pub const POOL: T = [
    "The pool",
    "La piscina",
    "Igerilekua",
    "La piscina",
    "A piscina",
];
