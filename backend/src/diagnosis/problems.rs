//! Cycle 45, everyday word problems: the numbers are read back from the English story
//! ([`crate::word_problems::read`]) and each situation's typical mistakes give the candidates.

use super::problem::Ans;
use super::{eval, l5, Cand, Given, Val};
use crate::l10n::L10n;
use crate::word_problems::{self, Ask, Situation, Slots, Solved};

/// Skill keys handled here.
pub const KEYS: &[&str] = word_problems::KEYS;

/// A story read back: its situation and numbers.
#[derive(Clone)]
pub struct Story {
    situation: &'static Situation,
    slots: Slots,
}

impl PartialEq for Story {
    fn eq(&self, o: &Self) -> bool {
        self.situation.id == o.situation.id && self.slots == o.slots
    }
}
impl Eq for Story {}
impl std::fmt::Debug for Story {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Story({}, {:?})", self.situation.id, self.slots)
    }
}

pub fn parse(key: &str, prompt_en: &str) -> Option<Story> {
    let (situation, slots) = word_problems::read(key, prompt_en)?;
    Some(Story { situation, slots })
}

impl Story {
    fn solved(&self) -> Option<Solved> {
        self.situation.solve(&self.slots)
    }

    pub fn answer(&self) -> Option<Ans> {
        let sol = self.solved()?;
        Some(match self.situation.ask {
            Ask::Plan(..) => Ans::Text(sol.answer),
            _ => Ans::Num(sol.value()),
        })
    }
}

/// `{v} …: {chain}.` for each mistake; `chain` is the right calculation.
fn message(code: &str, v: &str, chain: &str) -> L10n {
    match code {
        "stopped_early" => l5!(
            "{v} is only part of the way there: the question asks for something more. {chain}.",
            "{v} es solo una parte del camino: la pregunta pide algo más. {chain}.",
            "{v} bidearen zati bat baino ez da: galderak zerbait gehiago eskatzen du. {chain}.",
            "{v} és només una part del camí: la pregunta demana una cosa més. {chain}.",
            "{v} é só unha parte do camiño: a pregunta pide algo máis. {chain}.",
        ),
        "extra_number_used" => l5!(
            "One of the numbers in the story is not needed to answer this question. Use only the ones that matter: {chain}.",
            "Uno de los números del texto no hace falta para responder. Usa solo los que importan: {chain}.",
            "Testuko zenbakietako bat ez da behar erantzuteko. Erabili behar direnak bakarrik: {chain}.",
            "Un dels nombres del text no cal per respondre. Fes servir només els que importen: {chain}.",
            "Un dos números do texto non fai falta para responder. Usa só os que importan: {chain}.",
        ),
        "other_part" => l5!(
            "{v} is the other part, not the one the question asks about. {chain}.",
            "{v} es la otra parte, no la que pide la pregunta. {chain}.",
            "{v} beste zatia da, ez galderak eskatzen duena. {chain}.",
            "{v} és l’altra part, no la que demana la pregunta. {chain}.",
            "{v} é a outra parte, non a que pide a pregunta. {chain}.",
        ),
        "percent_as_number" => l5!(
            "The percentage is not an amount you can add or subtract directly: first work out how much it is. {chain}.",
            "El porcentaje no es una cantidad que se pueda sumar o restar directamente: primero calcula cuánto es. {chain}.",
            "Ehunekoa ez da zuzenean batu edo kendu daitekeen kopuru bat: lehenik kalkulatu zenbat den. {chain}.",
            "El percentatge no és una quantitat que es pugui sumar o restar directament: primer calcula quant és. {chain}.",
            "A porcentaxe non é unha cantidade que se poida sumar ou restar directamente: primeiro calcula canto é. {chain}.",
        ),
        "wrong_base" => l5!(
            "Compare the change with the price at the start, not with the new one. {chain}.",
            "Compara la diferencia con el precio del principio, no con el nuevo. {chain}.",
            "Alderatu aldea hasierako prezioarekin, ez prezio berriarekin. {chain}.",
            "Compara la diferència amb el preu del principi, no amb el nou. {chain}.",
            "Compara a diferenza co prezo do principio, non co novo. {chain}.",
        ),
        "added_instead_of_multiplying" => l5!(
            "Both amounts grow in the same proportion: see how many times bigger one is and multiply the other by that. {chain}.",
            "Las dos cantidades crecen en la misma proporción: mira cuántas veces mayor es una y multiplica la otra por eso. {chain}.",
            "Bi kopuruak proportzio berean hazten dira: begiratu zenbat aldiz handiagoa den bata, eta biderkatu bestea horrekin. {chain}.",
            "Les dues quantitats creixen en la mateixa proporció: mira quantes vegades és més gran una i multiplica l’altra per això. {chain}.",
            "As dúas cantidades medran na mesma proporción: mira cantas veces maior é unha e multiplica a outra por iso. {chain}.",
        ),
        "added_numerators_and_denominators" => l5!(
            "Don’t add the denominators: write both fractions with the same denominator and add only the numerators. {chain}.",
            "No sumes los denominadores: escribe las dos fracciones con el mismo denominador y suma solo los numeradores. {chain}.",
            "Ez batu izendatzaileak: idatzi bi zatikiak izendatzaile berarekin, eta batu zenbakitzaileak bakarrik. {chain}.",
            "No sumis els denominadors: escriu les dues fraccions amb el mateix denominador i suma només els numeradors. {chain}.",
            "Non sumes os denominadores: escribe as dúas fraccións co mesmo denominador e suma só os numeradores. {chain}.",
        ),
        "unit_confusion" => l5!(
            "Write both lengths in the same unit first: 1 metre is 100 centimetres. {chain}.",
            "Escribe primero las dos longitudes en la misma unidad: 1 metro son 100 centímetros. {chain}.",
            "Lehenik, idatzi bi luzerak unitate berean: metro 1 100 zentimetro da. {chain}.",
            "Escriu primer les dues longituds en la mateixa unitat: 1 metre són 100 centímetres. {chain}.",
            "Escribe primeiro as dúas lonxitudes na mesma unidade: 1 metro son 100 centímetros. {chain}.",
        ),
        "perimeter_area_confused" => l5!(
            "Going round the edge is the perimeter; covering the inside is the area. Think which one the story needs. {chain}.",
            "Rodear el borde es el perímetro; cubrir el interior es el área. Piensa cuál hace falta aquí. {chain}.",
            "Ertza inguratzea perimetroa da; barrualdea estaltzea, azalera. Pentsatu zein behar den hemen. {chain}.",
            "Resseguir la vora és el perímetre; cobrir l’interior és l’àrea. Pensa quin cal aquí. {chain}.",
            "Rodear o bordo é o perímetro; cubrir o interior é a área. Pensa cal fai falta aquí. {chain}.",
        ),
        "forgot_dimension" => l5!(
            "The inside of a box has three measurements: length, width and height. Multiply all three. {chain}.",
            "El interior de una caja tiene tres medidas: largo, ancho y alto. Multiplica las tres. {chain}.",
            "Kaxa baten barrualdeak hiru neurri ditu: luzera, zabalera eta altuera. Biderkatu hirurak. {chain}.",
            "L’interior d’una capsa té tres mesures: llargada, amplada i alçada. Multiplica-les totes tres. {chain}.",
            "O interior dunha caixa ten tres medidas: longo, ancho e alto. Multiplica as tres. {chain}.",
        ),
        "wrong_angle_total" => l5!(
            "Check the total: a full turn is 360°, and the angles of a triangle add up to 180°. {chain}.",
            "Revisa el total: una vuelta completa son 360°, y los ángulos de un triángulo suman 180°. {chain}.",
            "Begiratu guztizkoa: bira oso bat 360° da, eta triangelu baten angeluen batura 180° da. {chain}.",
            "Revisa el total: una volta completa són 360°, i els angles d’un triangle sumen 180°. {chain}.",
            "Revisa o total: unha volta completa son 360°, e os ángulos dun triángulo suman 180°. {chain}.",
        ),
        "added_legs" => l5!(
            "That is the way along the two sides. The straight line across is shorter: use Pythagoras. {chain}.",
            "Eso es ir por los dos lados. En línea recta es más corto: usa Pitágoras. {chain}.",
            "Hori bi aldeetatik joatea da. Lerro zuzenean laburragoa da: erabili Pitagoras. {chain}.",
            "Això és anar pels dos costats. En línia recta és més curt: fes servir Pitàgores. {chain}.",
            "Iso é ir polos dous lados. En liña recta é máis curto: usa Pitágoras. {chain}.",
        ),
        "radius_for_diameter" => l5!(
            "The circumference is π times the diameter, and the diameter is twice the radius. {chain}.",
            "La longitud de la circunferencia es π por el diámetro, y el diámetro es el doble del radio. {chain}.",
            "Zirkunferentziaren luzera π bider diametroa da, eta diametroa erradioaren bikoitza da. {chain}.",
            "La longitud de la circumferència és π pel diàmetre, i el diàmetre és el doble del radi. {chain}.",
            "A lonxitude da circunferencia é π polo diámetro, e o diámetro é o dobre do raio. {chain}.",
        ),
        "area_circumference_confused" => l5!(
            "That is the area of the circle. In one turn the wheel moves forward the length of its edge. {chain}.",
            "Esa es el área del círculo. En una vuelta, la rueda avanza lo que mide su borde. {chain}.",
            "Hori zirkuluaren azalera da. Bira batean, gurpilak bere ertzaren luzera egiten du aurrera. {chain}.",
            "Aquesta és l’àrea del cercle. En una volta, la roda avança el que fa la seva vora. {chain}.",
            "Esa é a área do círculo. Nunha volta, a roda avanza o que mide o seu bordo. {chain}.",
        ),
        "forgot_pi" => l5!(
            "Twice the radius is the diameter. To go round the wheel, multiply it by π. {chain}.",
            "El doble del radio es el diámetro. Para dar la vuelta a la rueda, multiplícalo por π. {chain}.",
            "Erradioaren bikoitza diametroa da. Gurpilaren itzulia kalkulatzeko, biderkatu π-rekin. {chain}.",
            "El doble del radi és el diàmetre. Per fer la volta a la roda, multiplica’l per π. {chain}.",
            "O dobre do raio é o diámetro. Para dar a volta á roda, multiplícao por π. {chain}.",
        ),
        _ => l5!(
            "That calculation does not fit the story. Read it again and picture what happens: {chain}.",
            "Ese cálculo no encaja con la historia. Vuelve a leerla e imagina lo que pasa: {chain}.",
            "Kalkulu hori ez dator bat istorioarekin. Irakurri berriro eta irudikatu zer gertatzen den: {chain}.",
            "Aquest càlcul no encaixa amb la història. Torna-la a llegir i imagina què passa: {chain}.",
            "Ese cálculo non encaixa coa historia. Volve lela e imaxina o que pasa: {chain}.",
        ),
    }
}

pub(super) fn candidates(p: &super::Problem, given: &Given, out: &mut Vec<Cand>) {
    let super::Problem::Story(s) = p else {
        return;
    };
    let Some(sol) = s.solved() else { return };
    if matches!(s.situation.ask, Ask::Plan(..)) {
        for (code, wrong) in &sol.wrong {
            out.push(Cand::text(
                code,
                wrong.clone(),
                message(code, wrong, &sol.answer),
            ));
        }
        return;
    }
    // Every step, in each language (only a remainder is written in words).
    let chain = |l: usize| {
        sol.lines
            .iter()
            .map(|x| x.all()[l].to_string())
            .collect::<Vec<_>>()
            .join("; ")
    };
    // The given answer as typed, for "3/8 is the other part".
    let v = given.raw.replace('-', "\u{2212}");
    let msg = |code: &str| {
        let m: Vec<L10n> = (0..5).map(|l| message(code, &v, &chain(l))).collect();
        L10n::new(
            m[0].en.clone(),
            m[1].es.clone(),
            m[2].eu.clone(),
            m[3].ca.clone(),
            m[4].gl.clone(),
        )
    };
    for (code, calc) in s.situation.slips {
        if let Some(r) = s.situation.slip_value(calc, &s.slots) {
            out.push(Cand::num(code, r, msg(code)));
        }
    }
    for r in &sol.values[..sol.values.len() - 1] {
        out.push(Cand::num("stopped_early", *r, msg("stopped_early")));
    }
    // A slip in the arithmetic of the right plan (whole answers).
    let ans = sol.value();
    if ans.den == 1 {
        let ans = ans.num as i64;
        for (code, d) in [("off_by_one", 1), ("off_by_one", -1)] {
            let l = |i| super::off_by_one(&chain(i));
            out.push(Cand {
                code,
                val: Val::Num(eval::int(ans + d)),
                msg: L10n::new(l(0).en, l(1).es, l(2).eu, l(3).ca, l(4).gl),
            });
        }
        if ans >= 20 {
            for d in [10, -10] {
                let l = |i| super::off_by_ten(&super::n(ans + d), &chain(i));
                out.push(Cand {
                    code: "off_by_ten",
                    val: Val::Num(eval::int(ans + d)),
                    msg: L10n::new(l(0).en, l(1).es, l(2).eu, l(3).ca, l(4).gl),
                });
            }
        }
    }
}
