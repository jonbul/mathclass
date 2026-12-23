//! Content updates (cycle 24): the fixed list of "New in MathClass" notices, their release
//! times (first server run with the entry), per-user seen notices and opened worlds/skills, and
//! the `is_new` rule of the curriculum (docs/API.md "Content updates").

use crate::curriculum::WORLDS;
use crate::l10n::L10n;
use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashSet;

/// One notice. Later cycles only append entries; ids never change.
pub struct UpdateDef {
    pub id: &'static str,
    pub date: &'static str,
    /// `world` (a whole new world) or `skills` (skills added to existing worlds; `world_key` is
    /// the world of the first skill, since cycle 26 a `skills` entry may span several worlds).
    pub kind: &'static str,
    pub world_key: &'static str,
    pub skill_keys: &'static [&'static str],
    pub title: [&'static str; 5],
    pub body: [&'static str; 5],
}

pub const UPDATES: &[UpdateDef] = &[
    UpdateDef {
    id: "2026-12-world-12",
    date: "2026-12-09",
    kind: "world",
    world_key: "statistics",
    skill_keys: &[
        "mean_median_mode",
        "range_spread",
        "read_charts",
        "pie_charts",
        "probability_basic",
        "combined_events",
    ],
    title: [
        "New in MathClass: World 12 — Statistics & probability",
        "Novedad en MathClass: Mundo 12 — Estadística y probabilidad",
        "Berria MathClassen: 12. mundua — Estatistika eta probabilitatea",
        "Novetat a MathClass: Món 12 — Estadística i probabilitat",
        "Novidade en MathClass: Mundo 12 — Estatística e probabilidade",
    ],
    body: [
        "Mean, median and mode, charts, pie charts and probability with dice, coins and bags of counters: six new skills are waiting for you.",
        "Media, mediana y moda, gráficos, gráficos de sectores y probabilidad con dados, monedas y bolsas de fichas: te esperan seis habilidades nuevas.",
        "Batez bestekoa, mediana eta moda, grafikoak, sektore-grafikoak eta probabilitatea dadoekin, txanponekin eta fitxa-poltsekin: sei trebetasun berri zure zain.",
        "Mitjana, mediana i moda, gràfics, gràfics de sectors i probabilitat amb daus, monedes i bosses de fitxes: t’esperen sis habilitats noves.",
        "Media, mediana e moda, gráficos, gráficos de sectores e probabilidade con dados, moedas e bolsas de fichas: agárdante seis habilidades novas.",
    ],
    },
    UpdateDef {
        id: "2026-12-extra-skills",
        date: "2026-12-09",
        kind: "skills",
        world_key: "addition_subtraction",
        skill_keys: &[
            "money_change",
            "time_clock",
            "measurement_units",
            "sequences",
            "transformations",
        ],
        title: [
            "New in MathClass: 5 new skills",
            "Novedad en MathClass: 5 habilidades nuevas",
            "Berria MathClassen: 5 trebetasun berri",
            "Novetat a MathClass: 5 habilitats noves",
            "Novidade en MathClass: 5 habilidades novas",
        ],
        body: [
            "Money and change (World 2), Telling the time (World 3), Units of measurement (World 5), Sequences (World 7) and Transformations (World 8) are now at the end of their worlds.",
            "Dinero y cambio (Mundo 2), Leer la hora (Mundo 3), Unidades de medida (Mundo 5), Sucesiones (Mundo 7) y Transformaciones (Mundo 8) ya están al final de sus mundos.",
            "Dirua eta itzulkina (2. mundua), Ordua irakurri (3. mundua), Neurri-unitateak (5. mundua), Segidak (7. mundua) eta Transformazioak (8. mundua) beren munduen amaieran daude orain.",
            "Diners i canvi (Món 2), Llegir l’hora (Món 3), Unitats de mesura (Món 5), Successions (Món 7) i Transformacions (Món 8) ja són al final dels seus mons.",
            "Diñeiro e cambio (Mundo 2), Ler a hora (Mundo 3), Unidades de medida (Mundo 5), Sucesións (Mundo 7) e Transformacións (Mundo 8) xa están ao final dos seus mundos.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-13",
        date: "2026-12-10",
        kind: "world",
        world_key: "coordinates",
        skill_keys: &[
            "distance_midpoint",
            "line_equations",
            "circles_plane",
            "vectors_basic",
            "vector_length_dot",
        ],
        title: [
            "New in MathClass: World 13 — Coordinate geometry & vectors",
            "Novedad en MathClass: Mundo 13 — Geometría analítica y vectores",
            "Berria MathClassen: 13. mundua — Geometria analitikoa eta bektoreak",
            "Novetat a MathClass: Món 13 — Geometria analítica i vectors",
            "Novidade en MathClass: Mundo 13 — Xeometría analítica e vectores",
        ],
        body: [
            "Distances and midpoints, equations of lines, circles on the grid, vectors and the dot product: five new skills are waiting for you after World 12.",
            "Distancias y puntos medios, ecuaciones de rectas, circunferencias en el plano, vectores y el producto escalar: te esperan cinco habilidades nuevas después del Mundo 12.",
            "Distantziak eta erdiko puntuak, zuzenen ekuazioak, zirkunferentziak planoan, bektoreak eta biderkadura eskalarra: bost trebetasun berri zure zain 12. munduaren ondoren.",
            "Distàncies i punts mitjans, equacions de rectes, circumferències al pla, vectors i el producte escalar: t’esperen cinc habilitats noves després del Món 12.",
            "Distancias e puntos medios, ecuacións de rectas, circunferencias no plano, vectores e o produto escalar: agárdante cinco habilidades novas despois do Mundo 12.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-14",
        date: "2026-12-10",
        kind: "world",
        world_key: "exp_log",
        skill_keys: &[
            "powers_exponent_rules",
            "log_basics",
            "exponential_equations",
            "growth_decay",
            "series_sums",
        ],
        title: [
            "New in MathClass: World 14 — Exponentials, logarithms & series",
            "Novedad en MathClass: Mundo 14 — Exponenciales, logaritmos y series",
            "Berria MathClassen: 14. mundua — Esponentzialak, logaritmoak eta serieak",
            "Novetat a MathClass: Món 14 — Exponencials, logaritmes i sèries",
            "Novidade en MathClass: Mundo 14 — Exponenciais, logaritmos e series",
        ],
        body: [
            "Exponent rules, logarithms, exponential equations, growth and decay, and series: five new skills are waiting for you after World 13.",
            "Reglas de los exponentes, logaritmos, ecuaciones exponenciales, crecimiento y decrecimiento, y series: te esperan cinco habilidades nuevas después del Mundo 13.",
            "Berretzaileen arauak, logaritmoak, ekuazio esponentzialak, hazkundea eta beherakada, eta serieak: bost trebetasun berri zure zain 13. munduaren ondoren.",
            "Regles dels exponents, logaritmes, equacions exponencials, creixement i decreixement, i sèries: t’esperen cinc habilitats noves després del Món 13.",
            "Regras dos expoñentes, logaritmos, ecuacións exponenciais, crecemento e decrecemento, e series: agárdante cinco habilidades novas despois do Mundo 13.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-15",
        date: "2026-12-10",
        kind: "world",
        world_key: "adv_calculus",
        skill_keys: &[
            "product_quotient_rule",
            "chain_rule",
            "optimisation",
            "area_under_curve",
            "differential_equations_intro",
        ],
        title: [
            "New in MathClass: World 15 — Advanced calculus",
            "Novedad en MathClass: Mundo 15 — Cálculo avanzado",
            "Berria MathClassen: 15. mundua — Kalkulu aurreratua",
            "Novetat a MathClass: Món 15 — Càlcul avançat",
            "Novidade en MathClass: Mundo 15 — Cálculo avanzado",
        ],
        body: [
            "Product and quotient rules, the chain rule, optimisation, areas under curves and differential equations: five new skills are waiting for you after World 14.",
            "Reglas del producto y del cociente, regla de la cadena, optimización, áreas bajo curvas y ecuaciones diferenciales: te esperan cinco habilidades nuevas después del Mundo 14.",
            "Biderkaduraren eta zatiduraren erregelak, katearen erregela, optimizazioa, kurben azpiko azalerak eta ekuazio diferentzialak: bost trebetasun berri zure zain 14. munduaren ondoren.",
            "Regles del producte i del quocient, regla de la cadena, optimització, àrees sota corbes i equacions diferencials: t’esperen cinc habilitats noves després del Món 14.",
            "Regras do produto e do cociente, regra da cadea, optimización, áreas baixo curvas e ecuacións diferenciais: agárdante cinco habilidades novas despois do Mundo 14.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-16",
        date: "2026-12-11",
        kind: "world",
        world_key: "logic_matrices",
        skill_keys: &[
            "sets_venn",
            "logic_truth_tables",
            "matrix_operations",
            "matrix_multiplication",
            "determinants_systems",
        ],
        title: [
            "New in MathClass: World 16 — Logic, sets & matrices",
            "Novedad en MathClass: Mundo 16 — Lógica, conjuntos y matrices",
            "Berria MathClassen: 16. mundua — Logika, multzoak eta matrizeak",
            "Novetat a MathClass: Món 16 — Lògica, conjunts i matrius",
            "Novidade en MathClass: Mundo 16 — Lóxica, conxuntos e matrices",
        ],
        body: [
            "Sets and Venn diagrams, truth tables, matrix operations, matrix multiplication, and determinants with systems of equations: five new skills are waiting for you after World 15.",
            "Conjuntos y diagramas de Venn, tablas de verdad, operaciones con matrices, producto de matrices, y determinantes con sistemas de ecuaciones: te esperan cinco habilidades nuevas después del Mundo 15.",
            "Multzoak eta Venn diagramak, egia-taulak, matrizeekin eragiketak, matrizeen biderkadura, eta determinanteak ekuazio-sistemekin: bost trebetasun berri zure zain 15. munduaren ondoren.",
            "Conjunts i diagrames de Venn, taules de veritat, operacions amb matrius, producte de matrius, i determinants amb sistemes d’equacions: t’esperen cinc habilitats noves després del Món 15.",
            "Conxuntos e diagramas de Venn, táboas de verdade, operacións con matrices, produto de matrices, e determinantes con sistemas de ecuacións: agárdante cinco habilidades novas despois do Mundo 15.",
        ],
    },
    // Cycle 37 (suggestion #12): one skill inserted in World 8.
    UpdateDef {
        id: "2026-12-triangle-angles",
        date: "2026-12-17",
        kind: "skills",
        world_key: "geometry",
        skill_keys: &["triangle_angle_sum"],
        title: [
            "New in MathClass: Angles of a triangle",
            "Novedad en MathClass: Ángulos de un triángulo",
            "Berria MathClassen: Triangelu baten angeluak",
            "Novetat a MathClass: Angles d’un triangle",
            "Novidade en MathClass: Ángulos dun triángulo",
        ],
        body: [
            "A new skill in World 8, right after Angles: the three angles of a triangle add up to 180°. Missing angles, isosceles and right triangles, angles with x and exterior angles.",
            "Una habilidad nueva en el Mundo 8, justo después de Ángulos: los tres ángulos de un triángulo suman 180°. Ángulos que faltan, triángulos isósceles y rectángulos, ángulos con x y ángulos exteriores.",
            "Trebetasun berri bat 8. munduan, Angeluak-en ondoren: triangelu baten hiru angeluen batura 180° da. Falta diren angeluak, triangelu isoszeleak eta zuzenak, x duten angeluak eta kanpo-angeluak.",
            "Una habilitat nova al Món 8, just després d’Angles: els tres angles d’un triangle sumen 180°. Angles que falten, triangles isòsceles i rectangles, angles amb x i angles exteriors.",
            "Unha habilidade nova no Mundo 8, xusto despois de Ángulos: os tres ángulos dun triángulo suman 180°. Ángulos que faltan, triángulos isósceles e rectángulos, ángulos con x e ángulos exteriores.",
        ],
    },
    // Cycle 45 (suggestion 20): everyday word problems, one skill in each of six worlds.
    UpdateDef {
        id: "2026-12-word-problems",
        date: "2026-12-23",
        kind: "skills",
        world_key: "addition_subtraction",
        skill_keys: crate::word_problems::KEYS,
        title: [
            "New in MathClass: Everyday problems",
            "Novedad en MathClass: Problemas de la vida diaria",
            "Berria MathClassen: Eguneroko buruketak",
            "Novetat a MathClass: Problemes de la vida diària",
            "Novidade en MathClass: Problemas da vida diaria",
        ],
        body: [
            "Read a short story and work out the answer: buses, shopping, recipes, trips… There is a new problems skill at the end of Worlds 2, 3, 4, 5, 7 and 8.",
            "Lee una historia corta y encuentra la respuesta: autobuses, compras, recetas, excursiones… Hay una habilidad nueva de problemas al final de los Mundos 2, 3, 4, 5, 7 y 8.",
            "Irakurri istorio labur bat eta aurkitu erantzuna: autobusak, erosketak, errezetak, txangoak… Buruketen trebetasun berri bat dago 2., 3., 4., 5., 7. eta 8. munduen amaieran.",
            "Llegeix una història curta i troba la resposta: autobusos, compres, receptes, excursions… Hi ha una habilitat nova de problemes al final dels Mons 2, 3, 4, 5, 7 i 8.",
            "Le unha historia curta e atopa a resposta: autobuses, compras, receitas, excursións… Hai unha habilidade nova de problemas ao final dos Mundos 2, 3, 4, 5, 7 e 8.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-17",
        date: "2026-12-23",
        kind: "world",
        world_key: "algebra_3",
        skill_keys: &[
            "linear_systems_three",
            "ruffini_division",
            "higher_degree_equations",
            "biquadratic_equations",
            "rational_equations",
            "irrational_equations",
            "nonlinear_systems",
        ],
        title: [
            "New in MathClass: World 17 — Algebra III",
            "Novedad en MathClass: Mundo 17 — Álgebra III",
            "Berria MathClassen: 17. mundua — Aljebra III",
            "Novetat a MathClass: Món 17 — Àlgebra III",
            "Novidade en MathClass: Mundo 17 — Álxebra III",
        ],
        body: [
            "Systems with three unknowns, Ruffini’s rule, equations of degree 3 and 4, biquadratic, rational and irrational equations and non-linear systems: seven new skills are waiting for you after World 16.",
            "Sistemas con tres incógnitas, la regla de Ruffini, ecuaciones de grado 3 y 4, bicuadradas, racionales e irracionales, y sistemas no lineales: te esperan siete habilidades nuevas después del Mundo 16.",
            "Hiru ezezaguneko sistemak, Ruffiniren erregela, 3. eta 4. mailako ekuazioak, ekuazio birkarratuak, arrazionalak eta irrazionalak, eta sistema ez-linealak: zazpi trebetasun berri zure zain 16. munduaren ondoren.",
            "Sistemes amb tres incògnites, la regla de Ruffini, equacions de grau 3 i 4, biquadrades, racionals i irracionals, i sistemes no lineals: t’esperen set habilitats noves després del Món 16.",
            "Sistemas con tres incógnitas, a regra de Ruffini, ecuacións de grao 3 e 4, bicadradas, racionais e irracionais, e sistemas non lineais: agárdante sete habilidades novas despois do Mundo 16.",
        ],
    },
    UpdateDef {
        id: "2026-12-world-18",
        date: "2026-12-23",
        kind: "world",
        world_key: "function_study",
        skill_keys: &[
            "function_domain",
            "limits_infinity",
            "asymptotes",
            "growth_intervals",
            "curvature_inflection",
            "complete_graph",
            "area_between_curves",
        ],
        title: [
            "New in MathClass: World 18 — The study of functions",
            "Novedad en MathClass: Mundo 18 — Estudio de funciones",
            "Berria MathClassen: 18. mundua — Funtzioen azterketa",
            "Novetat a MathClass: Món 18 — Estudi de funcions",
            "Novidade en MathClass: Mundo 18 — Estudo de funcións",
        ],
        body: [
            "Domain, limits at infinity, asymptotes, where a function grows and falls, complete graphs and areas between graphs: seven new skills are waiting for you after World 17. A player asked for them: thank you!",
            "Dominio, límites en el infinito, asíntotas, dónde crece y decrece una función, gráficas completas y áreas entre gráficas: te esperan siete habilidades nuevas después del Mundo 17. Las pidió un jugador: ¡gracias!",
            "Definizio-eremua, limiteak infinituan, asintotak, funtzio bat non den gorakorra eta non beherakorra, grafiko osoak eta grafikoen arteko azalerak: zazpi trebetasun berri zure zain 17. munduaren ondoren. Jokalari batek eskatu zituen: eskerrik asko!",
            "Domini, límits a l’infinit, asímptotes, on creix i decreix una funció, gràfiques completes i àrees entre gràfiques: t’esperen set habilitats noves després del Món 17. Les va demanar un jugador: gràcies!",
            "Dominio, límites no infinito, asíntotas, onde crece e decrece unha función, gráficas completas e áreas entre gráficas: agárdante sete habilidades novas despois do Mundo 17. Pediunas un xogador: grazas!",
        ],
    },
    // Cycle 49 (suggestion 19): three skills at the end of World 17.
    UpdateDef {
        id: "2026-12-linear-programming",
        date: "2026-12-23",
        kind: "skills",
        world_key: "algebra_3",
        skill_keys: crate::curriculum::LINPROG_SKILLS,
        title: [
            "New in MathClass: Linear programming",
            "Novedad en MathClass: Programación lineal",
            "Berria MathClassen: Programazio lineala",
            "Novetat a MathClass: Programació lineal",
            "Novidade en MathClass: Programación lineal",
        ],
        body: [
            "Inequalities with two unknowns, the feasible region and the greatest profit or the lowest cost: three new skills at the end of World 17. A player asked for them: thank you!",
            "Inecuaciones con dos incógnitas, la región factible y el mayor beneficio o el menor coste: tres habilidades nuevas al final del Mundo 17. Las pidió un jugador: ¡gracias!",
            "Bi ezezaguneko inekuazioak, eskualde bideragarria eta irabazirik handiena edo kosturik txikiena: hiru trebetasun berri 17. munduaren amaieran. Jokalari batek eskatu zituen: eskerrik asko!",
            "Inequacions amb dues incògnites, la regió factible i el benefici més gran o el cost més baix: tres habilitats noves al final del Món 17. Les va demanar un jugador: gràcies!",
            "Inecuacións con dúas incógnitas, a rexión factible e o maior beneficio ou o menor custo: tres habilidades novas ao final do Mundo 17. Pediunas un xogador: grazas!",
        ],
    },
];

/// How long a released update keeps its worlds/skills `is_new`.
pub const NEW_DAYS: i64 = 30;
/// Request limits (docs/API.md).
pub const MAX_IDS: usize = 100;
pub const MAX_ID_LEN: usize = 64;

/// Records the release time of every update the first time a server runs with it.
pub const RELEASE_SQL: &str =
    "INSERT INTO content_update_releases (id) VALUES ($1) ON CONFLICT (id) DO NOTHING";

/// Released updates the caller registered before, not marked seen, oldest first.
pub const UNSEEN_SQL: &str = "SELECT r.id FROM content_update_releases r
     JOIN users u ON u.id = $1
     WHERE r.released_at > u.created_at
       AND NOT EXISTS (SELECT 1 FROM content_update_seen s
                       WHERE s.user_id = $1 AND s.update_id = r.id)
     ORDER BY r.released_at, r.id";

/// Marks notices seen; `$2` is already filtered to known ids.
pub const SEEN_SQL: &str = "INSERT INTO content_update_seen (user_id, update_id)
     SELECT $1, x FROM UNNEST($2::text[]) AS x
     WHERE x IN (SELECT id FROM content_update_releases)
     ON CONFLICT (user_id, update_id) DO NOTHING";

/// Marks worlds/skills opened; `$2`/`$3` (kinds/keys) are already filtered to update keys.
pub const OPENED_SQL: &str = "INSERT INTO content_opened (user_id, kind, key)
     SELECT $1, t.kind, t.key FROM UNNEST($2::text[], $3::text[]) AS t(kind, key)
     ON CONFLICT (user_id, kind, key) DO NOTHING";

/// Updates still "new" for the caller: released after registration, less than 30 days ago.
pub const ACTIVE_SQL: &str = "SELECT r.id FROM content_update_releases r
     JOIN users u ON u.id = $1
     WHERE r.released_at > u.created_at
       AND r.released_at > now() - make_interval(days => $2::int)";

/// The caller's opened worlds/skills.
pub const OPENED_LIST_SQL: &str = "SELECT kind, key FROM content_opened WHERE user_id = $1";

/// Known updates among `ids`, newest first (later in `UPDATES` = newer), so the notice always shows
/// the latest news; deterministic even when several updates were released at the same moment.
pub fn newest_first(ids: &[String]) -> Vec<&'static UpdateDef> {
    UPDATES
        .iter()
        .rev()
        .filter(|u| ids.iter().any(|i| i == u.id))
        .collect()
}

pub fn find(id: &str) -> Option<&'static UpdateDef> {
    UPDATES.iter().find(|u| u.id == id)
}

fn l(t: &[&str; 5]) -> L10n {
    L10n::new(t[0], t[1], t[2], t[3], t[4])
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct UpdateOut {
    id: &'static str,
    date: &'static str,
    kind: &'static str,
    world_key: &'static str,
    skill_keys: &'static [&'static str],
    /// The world of each skill (since cycle 26), same order as `skill_keys`.
    skill_worlds: Vec<&'static str>,
    title: L10n,
    body: L10n,
}

/// The key of the world a skill belongs to.
pub fn world_of(skill_key: &str) -> Option<&'static str> {
    WORLDS
        .iter()
        .find(|w| w.skills.iter().any(|s| s.key == skill_key))
        .map(|w| w.key)
}

impl UpdateDef {
    pub fn to_out(&self) -> UpdateOut {
        UpdateOut {
            id: self.id,
            date: self.date,
            kind: self.kind,
            world_key: self.world_key,
            skill_keys: self.skill_keys,
            skill_worlds: self
                .skill_keys
                .iter()
                .map(|k| world_of(k).unwrap_or(""))
                .collect(),
            title: l(&self.title),
            body: l(&self.body),
        }
    }
}

/// 400 unless `ids` has at most 100 entries of at most 64 characters.
pub fn validate_ids(ids: &[String]) -> Result<(), String> {
    if ids.len() > MAX_IDS {
        return Err(format!("at most {MAX_IDS} ids"));
    }
    if ids.iter().any(|i| i.chars().count() > MAX_ID_LEN) {
        return Err(format!("ids are at most {MAX_ID_LEN} characters"));
    }
    Ok(())
}

/// The known ids of a request, deduplicated, in request order.
pub fn known_ids(ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in ids {
        if find(i).is_some() && !out.contains(i) {
            out.push(i.clone());
        }
    }
    out
}

/// `(kind, key)` rows to store for an `opened` report: only worlds/skills that belong to an
/// update (a `skills` update does not make its world new), deduplicated.
pub fn opened_rows(world_keys: &[String], skill_keys: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut push = |kind: &str, key: &str| {
        let row = (kind.to_string(), key.to_string());
        if !out.contains(&row) {
            out.push(row);
        }
    };
    for w in world_keys {
        if UPDATES
            .iter()
            .any(|u| u.kind == "world" && u.world_key == w)
        {
            push("world", w);
        }
    }
    for s in skill_keys {
        if UPDATES.iter().any(|u| u.skill_keys.contains(&s.as_str())) {
            push("skill", s);
        }
    }
    out
}

/// Worlds and skills that are `is_new` for a caller, given the active update ids and the
/// caller's opened `(kind, key)` rows.
pub fn new_keys(
    active: &[String],
    opened: &[(String, String)],
) -> (HashSet<&'static str>, HashSet<&'static str>) {
    let has = |kind: &str, key: &str| opened.iter().any(|(k, v)| k == kind && v == key);
    let (mut worlds, mut skills) = (HashSet::new(), HashSet::new());
    for u in UPDATES.iter().filter(|u| active.iter().any(|a| a == u.id)) {
        for s in u.skill_keys {
            if !has("skill", s) {
                skills.insert(*s);
            }
        }
        if u.kind == "world" {
            let world_skills = WORLDS
                .iter()
                .find(|w| w.key == u.world_key)
                .map(|w| w.skills.iter().map(|s| s.key).collect::<Vec<_>>())
                .unwrap_or_default();
            let any_opened = world_skills.iter().any(|s| has("skill", s));
            if !has("world", u.world_key) && !any_opened {
                worlds.insert(u.world_key);
            }
        }
    }
    (worlds, skills)
}

/// Startup: record the release time of new entries (idempotent).
pub async fn seed(pool: &PgPool) -> anyhow::Result<()> {
    for u in UPDATES {
        sqlx::query(RELEASE_SQL).bind(u.id).execute(pool).await?;
    }
    Ok(())
}

/// The caller opened a skill (lesson or session): stored only for update skills.
pub async fn mark_skill_opened(pool: &PgPool, user_id: i64, skill_key: &str) -> sqlx::Result<()> {
    let rows = opened_rows(&[], &[skill_key.to_string()]);
    if rows.is_empty() {
        return Ok(());
    }
    store_opened(pool, user_id, &rows).await.map(|_| ())
}

pub async fn store_opened(
    pool: &PgPool,
    user_id: i64,
    rows: &[(String, String)],
) -> sqlx::Result<u64> {
    if rows.is_empty() {
        return Ok(0);
    }
    let kinds: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    let keys: Vec<&str> = rows.iter().map(|r| r.1.as_str()).collect();
    Ok(sqlx::query(OPENED_SQL)
        .bind(user_id)
        .bind(&kinds)
        .bind(&keys)
        .execute(pool)
        .await?
        .rows_affected())
}

/// `(new worlds, new skills)` for the curriculum.
pub async fn load_new(
    pool: &PgPool,
    user_id: i64,
) -> sqlx::Result<(HashSet<&'static str>, HashSet<&'static str>)> {
    let active: Vec<String> = sqlx::query_scalar(ACTIVE_SQL)
        .bind(user_id)
        .bind(NEW_DAYS as i32)
        .fetch_all(pool)
        .await?;
    if active.is_empty() {
        return Ok(Default::default());
    }
    let opened: Vec<(String, String)> = sqlx::query_as(OPENED_LIST_SQL)
        .bind(user_id)
        .fetch_all(pool)
        .await?;
    Ok(new_keys(&active, &opened))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATION: &str = include_str!("../migrations/0014_content_updates.sql");

    #[test]
    fn unseen_updates_come_newest_first() {
        let ids: Vec<String> = UPDATES
            .iter()
            .map(|u| u.id.to_string())
            .chain(["nope".into()])
            .collect();
        let got: Vec<&str> = newest_first(&ids).iter().map(|u| u.id).collect();
        let mut want: Vec<&str> = UPDATES.iter().map(|u| u.id).collect();
        want.reverse();
        assert_eq!(got, want);
        assert_eq!(
            got,
            [
                "2026-12-linear-programming",
                "2026-12-world-18",
                "2026-12-world-17",
                "2026-12-word-problems",
                "2026-12-triangle-angles",
                "2026-12-world-16",
                "2026-12-world-15",
                "2026-12-world-14",
                "2026-12-world-13",
                "2026-12-extra-skills",
                "2026-12-world-12"
            ]
        );
    }

    #[test]
    fn updates_are_well_formed() {
        let mut ids = HashSet::new();
        for u in UPDATES {
            assert!(ids.insert(u.id), "duplicate {}", u.id);
            assert!(u.id.len() <= MAX_ID_LEN);
            assert!(chrono::NaiveDate::parse_from_str(u.date, "%Y-%m-%d").is_ok());
            let w = WORLDS
                .iter()
                .find(|w| w.key == u.world_key)
                .unwrap_or_else(|| panic!("{}", u.world_key));
            let keys: Vec<&str> = w.skills.iter().map(|s| s.key).collect();
            match u.kind {
                // (Skills added to the world later have their own entry.)
                "world" => {
                    let n = u.skill_keys.len();
                    assert_eq!(keys[..n], *u.skill_keys, "{}", u.id);
                    let later = |k: &&str| {
                        UPDATES
                            .iter()
                            .any(|o| o.kind == "skills" && o.skill_keys.contains(k))
                    };
                    assert!(keys[n..].iter().all(later), "{}", u.id);
                }
                "skills" => {
                    // Every skill exists; `world_key` is the world of the first one; the skills
                    // are listed in curriculum order.
                    assert_eq!(world_of(u.skill_keys[0]), Some(u.world_key), "{}", u.id);
                    let order: Vec<&str> = WORLDS
                        .iter()
                        .flat_map(|w| w.skills.iter().map(|s| s.key))
                        .filter(|k| u.skill_keys.contains(k))
                        .collect();
                    assert_eq!(order, u.skill_keys, "{}", u.id);
                }
                k => panic!("kind {k}"),
            }
            let out = serde_json::to_value(u.to_out()).unwrap();
            let sw = out["skill_worlds"].as_array().unwrap();
            assert_eq!(sw.len(), u.skill_keys.len());
            for (k, w) in u.skill_keys.iter().zip(sw) {
                assert_eq!(world_of(k), w.as_str(), "{k}");
            }
            for t in [&u.title, &u.body] {
                assert!(
                    t.iter().all(|s| !s.is_empty() && !s.contains('\'')),
                    "{t:?}"
                );
                assert!(t[3] != t[1] && t[4] != t[1] && t[3] != t[4], "{t:?}");
            }
        }
        let w12 = find("2026-12-world-12").unwrap();
        assert_eq!(w12.world_key, "statistics");
        assert!(w12.title[0].contains("World 12"));
        let v = serde_json::to_value(w12.to_out()).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 8);
        assert_eq!(v["skill_worlds"][0], "statistics");
        assert_eq!(v["kind"], "world");
        assert_eq!(v["skill_keys"][2], "read_charts");
        assert!(v["title"]["eu"].is_string() && v["body"]["gl"].is_string());
    }

    /// Cycle 30: the World 16 entry (newest until cycle 37), a `world` entry for all five skills.
    #[test]
    fn world_16_update_entry() {
        let u = find("2026-12-world-16").unwrap();
        assert_eq!(UPDATES[UPDATES.len() - 6].id, u.id);
        assert_eq!(u.kind, "world");
        assert_eq!(u.world_key, "logic_matrices");
        assert!(u.title[0].contains("World 16"));
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        assert!(!u.title[3].contains('\''));
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(
            v["skill_worlds"],
            serde_json::json!(vec!["logic_matrices"; 5])
        );
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["logic_matrices"]));
        assert_eq!(s.len(), 5);
        let opened = opened_rows(
            &["logic_matrices".to_string()],
            &["matrix_operations".to_string()],
        );
        assert_eq!(opened.len(), 2);
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 4 && !s.contains("matrix_operations"));
        let keys: Vec<&str> = crate::curriculum::WORLDS[15]
            .skills
            .iter()
            .map(|s| s.key)
            .collect();
        assert_eq!(u.skill_keys, keys.as_slice());
    }

    /// Cycle 29: the World 15 entry (newest until cycle 30), a `world` entry for all five skills.
    #[test]
    fn world_15_update_entry() {
        let u = find("2026-12-world-15").unwrap();
        assert_eq!(UPDATES[UPDATES.len() - 7].id, u.id);
        assert_eq!(u.kind, "world");
        assert_eq!(u.world_key, "adv_calculus");
        assert!(u.title[0].contains("World 15"));
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        assert!(!u.title[3].contains('\''));
        for t in u.title.iter().chain(u.body.iter()) {
            assert!(!t.trim().is_empty());
        }
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(
            v["skill_worlds"],
            serde_json::json!(vec!["adv_calculus"; 5])
        );
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["adv_calculus"]));
        assert_eq!(s.len(), 5);
        let opened = opened_rows(&["adv_calculus".to_string()], &["chain_rule".to_string()]);
        assert_eq!(opened.len(), 2);
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 4 && !s.contains("chain_rule"));
        // Every skill of the entry belongs to world 15, in curriculum order.
        let keys: Vec<&str> = crate::curriculum::WORLDS[14]
            .skills
            .iter()
            .map(|s| s.key)
            .collect();
        assert_eq!(u.skill_keys, keys.as_slice());
    }

    /// Cycle 28: the World 14 entry (newest until cycle 29), a `world` entry for all five skills.
    #[test]
    fn world_14_update_entry() {
        let u = find("2026-12-world-14").unwrap();
        assert_eq!(UPDATES[UPDATES.len() - 8].id, u.id);
        assert_eq!(u.kind, "world");
        assert_eq!(u.world_key, "exp_log");
        assert!(u.title[0].contains("World 14"));
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        assert!(!u.title[3].contains('\''));
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(v["skill_worlds"], serde_json::json!(vec!["exp_log"; 5]));
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["exp_log"]));
        assert_eq!(s.len(), 5);
        let opened = opened_rows(&["exp_log".to_string()], &["log_basics".to_string()]);
        assert_eq!(opened.len(), 2);
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 4 && !s.contains("log_basics"));
        // Every skill of the entry belongs to world 14, in curriculum order.
        let keys: Vec<&str> = crate::curriculum::WORLDS[13]
            .skills
            .iter()
            .map(|s| s.key)
            .collect();
        assert_eq!(u.skill_keys, keys.as_slice());
    }

    /// Cycle 27: the World 13 entry (newest until cycle 28), a `world` entry for all five skills.
    #[test]
    fn world_13_update_entry() {
        let u = find("2026-12-world-13").unwrap();
        assert_eq!(UPDATES[UPDATES.len() - 9].id, u.id);
        assert_eq!(u.kind, "world");
        assert_eq!(u.world_key, "coordinates");
        assert!(u.title[0].contains("World 13"));
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(v["skill_worlds"], serde_json::json!(vec!["coordinates"; 5]));
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["coordinates"]));
        assert_eq!(s.len(), 5);
        let opened = opened_rows(&["coordinates".to_string()], &["vectors_basic".to_string()]);
        assert_eq!(opened.len(), 2);
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 4 && !s.contains("vectors_basic"));
    }

    /// Cycle 26: one `skills` entry names the five extra skills and their worlds in 5 languages.
    #[test]
    fn extra_skills_update_entry() {
        let u = find("2026-12-extra-skills").unwrap();
        assert_eq!(u.kind, "skills");
        assert_eq!(u.skill_keys, crate::curriculum::EXTRA_SKILLS);
        assert_eq!(u.world_key, "addition_subtraction");
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(
            v["skill_worlds"],
            serde_json::json!([
                "addition_subtraction",
                "multiplication_division",
                "percent_ratio",
                "algebra_1",
                "geometry"
            ])
        );
        // The body names every skill (by its curriculum title) and its world number.
        for (lang, body) in u.body.iter().enumerate() {
            for (k, n) in u.skill_keys.iter().zip([2, 3, 5, 7, 8]) {
                let title = WORLDS
                    .iter()
                    .flat_map(|w| w.skills.iter())
                    .find(|s| s.key == *k)
                    .unwrap()
                    .title[lang];
                assert!(body.contains(title), "[{lang}] {title} not in {body}");
                assert!(body.contains(&n.to_string()), "[{lang}] world {n}");
            }
        }
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        // A skills update makes only its skills new, never their worlds.
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert!(w.is_empty());
        assert_eq!(s.len(), 5);
        assert!(s.contains("time_clock") && s.contains("transformations"));
        let opened = opened_rows(
            &["geometry".to_string()],
            &["sequences".to_string(), "pythagoras".to_string()],
        );
        assert_eq!(
            opened,
            vec![("skill".to_string(), "sequences".to_string())],
            "worlds of a skills update are not stored"
        );
        let (_, s) = new_keys(&active, &opened);
        assert_eq!(s.len(), 4);
        assert!(!s.contains("sequences"));
        // Both updates active (an old player): 6 + 5 new skills, world 12 new.
        let both = vec!["2026-12-world-12".to_string(), u.id.to_string()];
        let (w, s) = new_keys(&both, &[]);
        assert_eq!(w, HashSet::from(["statistics"]));
        assert_eq!(s.len(), 11);
    }

    /// Cycle 37: this entry announces the inserted World 8 skill (5 languages); it makes
    /// only that skill new, never World 8 itself, and opening it clears it.
    #[test]
    fn triangle_angles_update_entry() {
        let u = find("2026-12-triangle-angles").unwrap();
        assert_eq!(u.kind, "skills");
        assert_eq!(u.world_key, "geometry");
        assert_eq!(u.skill_keys, crate::curriculum::INSERTED_SKILLS);
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(v["skill_worlds"], serde_json::json!(["geometry"]));
        assert_eq!(v["skill_keys"], serde_json::json!(["triangle_angle_sum"]));
        // Title and body name the skill by its curriculum title; the body names World 8.
        let skill = WORLDS[7]
            .skills
            .iter()
            .find(|s| s.key == "triangle_angle_sum")
            .unwrap();
        for lang in 0..5 {
            assert!(u.title[lang].contains(skill.title[lang]), "[{lang}]");
            assert!(
                u.body[lang].contains('8') && u.body[lang].contains("180°"),
                "[{lang}]"
            );
            // ... and the skill it follows (`angles`).
            assert!(
                u.body[lang].contains(WORLDS[7].skills[3].title[lang]),
                "[{lang}]"
            );
        }
        assert!(u.body[3].contains('’') && !u.body[3].contains('\''));
        assert!(!u.title[3].contains('\''));
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert!(w.is_empty(), "a skills update never makes its world new");
        assert_eq!(s, HashSet::from(["triangle_angle_sum"]));
        let opened = opened_rows(
            &["geometry".to_string()],
            &["triangle_angle_sum".to_string(), "angles".to_string()],
        );
        assert_eq!(
            opened,
            vec![("skill".to_string(), "triangle_angle_sum".to_string())]
        );
        let (_, s) = new_keys(&active, &opened);
        assert!(s.is_empty());
    }

    /// Cycle 49: the newest entry, three skills at the end of world 17. It marks only them new, never
    /// their world.
    #[test]
    fn linear_programming_update_entry() {
        let u = UPDATES.last().unwrap();
        assert_eq!(
            (u.id, u.kind, u.world_key),
            ("2026-12-linear-programming", "skills", "algebra_3")
        );
        assert_eq!(u.skill_keys, crate::curriculum::LINPROG_SKILLS);
        let title = WORLDS[16].skills.last().unwrap().title;
        for (lang, name) in title.iter().enumerate() {
            assert!(u.title[lang].contains(name) && u.body[lang].contains("17"));
        }
        assert!(!u.body[3].contains('\'') && !u.title[3].contains('\''));
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(v["skill_worlds"], serde_json::json!(vec!["algebra_3"; 3]));
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert!(w.is_empty());
        assert_eq!(s, HashSet::from_iter(u.skill_keys.iter().copied()));
        let opened = opened_rows(&[], &["feasible_region".to_string()]);
        let (_, s) = new_keys(&active, &opened);
        assert!(s.len() == 2 && !s.contains("feasible_region"));
    }

    /// Cycle 48: a whole new world (the newest entry until cycle 49).
    #[test]
    fn world_18_update_entry() {
        let u = &UPDATES[UPDATES.len() - 2];
        assert_eq!(
            (u.id, u.kind, u.world_key),
            ("2026-12-world-18", "world", "function_study")
        );
        assert_eq!(u.skill_keys, crate::diagnosis::functions::KEYS);
        let title = WORLDS[17].title;
        for (lang, name) in title.iter().enumerate() {
            assert!(u.title[lang].contains("18") && u.title[lang].contains(name));
            assert!(u.body[lang].contains("17"));
        }
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["function_study"]));
        assert_eq!(s.len(), 7);
        let opened = opened_rows(&["function_study".to_string()], &["asymptotes".to_string()]);
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 6 && !s.contains("asymptotes"));
    }

    /// Cycle 46: a whole new world (the newest entry until cycle 48).
    #[test]
    fn world_17_update_entry() {
        let u = &UPDATES[UPDATES.len() - 3];
        assert_eq!(
            (u.id, u.kind, u.world_key),
            ("2026-12-world-17", "world", "algebra_3")
        );
        assert_eq!(u.skill_keys, crate::diagnosis::algebra3::KEYS);
        let title = WORLDS[16].title;
        for (lang, name) in title.iter().enumerate() {
            assert!(u.title[lang].contains("17") && u.title[lang].contains(name));
            assert!(u.body[lang].contains("Ruffini") && u.body[lang].contains("16"));
        }
        let active = vec![u.id.to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert_eq!(w, HashSet::from(["algebra_3"]));
        assert_eq!(s.len(), 7);
        let opened = opened_rows(
            &["algebra_3".to_string()],
            &["ruffini_division".to_string()],
        );
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty() && s.len() == 6 && !s.contains("ruffini_division"));
    }

    /// Cycle 45: this entry (newest until cycle 46) announces the six word problems skills in five languages, with
    /// the numbers of their worlds, and marks only those skills new.
    #[test]
    fn word_problems_update_entry() {
        let u = find("2026-12-word-problems").unwrap();
        assert_eq!(UPDATES[UPDATES.len() - 4].id, u.id);
        assert_eq!(u.kind, "skills");
        assert_eq!(u.skill_keys, crate::curriculum::STORY_SKILLS);
        let v = serde_json::to_value(u.to_out()).unwrap();
        assert_eq!(
            v["skill_worlds"],
            serde_json::json!([
                "addition_subtraction",
                "multiplication_division",
                "fractions_decimals",
                "percent_ratio",
                "algebra_1",
                "geometry"
            ])
        );
        assert_eq!(v["world_key"], v["skill_worlds"][0]);
        for (lang, body) in u.body.iter().enumerate() {
            for n in ["2", "3", "4", "5", "7", "8"] {
                assert!(body.contains(n), "[{lang}] world {n}");
            }
        }
        assert!(!u.body[3].contains('\'') && !u.title[3].contains('\''));
        let (w, s) = new_keys(&[u.id.to_string()], &[]);
        assert!(w.is_empty(), "their worlds are not new");
        assert_eq!(
            s,
            HashSet::from_iter(crate::curriculum::STORY_SKILLS.iter().copied())
        );
    }

    #[test]
    fn request_validation() {
        assert!(validate_ids(&[]).is_ok());
        assert!(validate_ids(&vec!["x".to_string(); 100]).is_ok());
        assert!(validate_ids(&vec!["x".to_string(); 101]).is_err());
        assert!(validate_ids(&["é".repeat(64)]).is_ok());
        assert!(validate_ids(&["a".repeat(65)]).is_err());
        let ids: Vec<String> = ["nope", "2026-12-world-12", "2026-12-world-12"]
            .map(String::from)
            .to_vec();
        assert_eq!(known_ids(&ids), vec!["2026-12-world-12".to_string()]);
    }

    #[test]
    fn opened_rows_keep_only_update_keys() {
        let w = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rows = opened_rows(
            &w(&["statistics", "numbers", "statistics"]),
            &w(&["read_charts", "count_to_20", "nope", "read_charts"]),
        );
        assert_eq!(
            rows,
            vec![
                ("world".to_string(), "statistics".to_string()),
                ("skill".to_string(), "read_charts".to_string()),
            ]
        );
        assert!(opened_rows(&[], &[]).is_empty());
    }

    #[test]
    fn is_new_rules() {
        let active = vec!["2026-12-world-12".to_string()];
        let (w, s) = new_keys(&active, &[]);
        assert!(w.contains("statistics"));
        assert_eq!(s.len(), 6);
        // Opening one skill clears that skill and the world, not the other skills.
        let opened = vec![("skill".to_string(), "pie_charts".to_string())];
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty());
        assert_eq!(s.len(), 5);
        assert!(!s.contains("pie_charts") && s.contains("read_charts"));
        // Opening the world clears only the world.
        let opened = vec![("world".to_string(), "statistics".to_string())];
        let (w, s) = new_keys(&active, &opened);
        assert!(w.is_empty());
        assert_eq!(s.len(), 6);
        // Not active (registered later, 30 days passed, unknown): nothing is new.
        let (w, s) = new_keys(&[], &[]);
        assert!(w.is_empty() && s.is_empty());
        let (w, s) = new_keys(&["old".to_string()], &[]);
        assert!(w.is_empty() && s.is_empty());
    }

    #[test]
    fn sql_is_per_user_and_matches_the_migration() {
        for sql in [
            UNSEEN_SQL,
            SEEN_SQL,
            OPENED_SQL,
            ACTIVE_SQL,
            OPENED_LIST_SQL,
        ] {
            assert!(sql.contains("$1"), "{sql}");
        }
        assert!(UNSEEN_SQL.contains("r.released_at > u.created_at"));
        assert!(UNSEEN_SQL.contains("ORDER BY r.released_at"));
        assert!(ACTIVE_SQL.contains("r.released_at > u.created_at"));
        assert!(ACTIVE_SQL.contains("days => $2"));
        assert!(SEEN_SQL.contains("ON CONFLICT (user_id, update_id) DO NOTHING"));
        assert!(OPENED_SQL.contains("ON CONFLICT (user_id, kind, key) DO NOTHING"));
        assert!(RELEASE_SQL.contains("ON CONFLICT (id) DO NOTHING"));
        for t in [
            "CREATE TABLE IF NOT EXISTS content_update_releases",
            "CREATE TABLE IF NOT EXISTS content_update_seen",
            "CREATE TABLE IF NOT EXISTS content_opened",
            "PRIMARY KEY (user_id, update_id)",
            "PRIMARY KEY (user_id, kind, key)",
            "released_at TIMESTAMPTZ NOT NULL DEFAULT now()",
        ] {
            assert!(MIGRATION.contains(t), "{t}");
        }
        // Additive only: no data is dropped or rewritten.
        let up = MIGRATION.to_uppercase();
        for bad in [
            "DROP ",
            "DELETE FROM",
            "TRUNCATE",
            "UPDATE ",
            "ALTER COLUMN",
            "RENAME",
        ] {
            assert!(!up.contains(bad), "{bad}");
        }
    }
}
