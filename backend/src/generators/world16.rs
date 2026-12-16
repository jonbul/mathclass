//! World 16 — logic, sets & matrices (cycle 30, docs/API.md "World 16 notation"): `sets_venn`,
//! `logic_truth_tables`, `matrix_operations`, `matrix_multiplication` and
//! `determinants_systems`. Every answer is exact; Venn figures show `"?"` in the asked region
//! (never its count). The statement, set and matrix languages live in
//! [`crate::diagnosis::logicmat`].

use super::world9::num_q;
use super::{choice_q, ranked_choices, tier, tr, typed, wants_choice, Input, Question};
use crate::answer::{matrix_str, Ratio};
use crate::diagnosis::logicmat::{
    column_text, det, inverse, localize_tf, mat_mul, mat_scale, mat_text, mi, minors, parse_se,
    per_locale, rows, set_text, subscript, tf, transpose, use_letters, Lf, Mex, Mx, Op, SOp, Se,
    Sem, Set, SHADED_2, SHADED_3,
};
use crate::diagnosis::{eval, l5, n, par, rs};
use crate::figure::{venn_regions, Figure, Labels};
use crate::interactive::matrix_choices;
use crate::l10n::L10n;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::BTreeMap;

fn qi(v: i64) -> Ratio {
    eval::int(v)
}

/// A non-zero integer in ±[lo, hi].
fn nz<R: Rng + ?Sized>(rng: &mut R, lo: i64, hi: i64) -> i64 {
    super::world9::nz(rng, lo, hi)
}

/// Localized labels for world 16 choice keys (docs/API.md "Choice labels"): `T`/`F` when every
/// choice is one, and every choice when one of them is `not_defined` (sizes keep their text).
pub fn choice_labels(choices: &[String]) -> Option<Vec<L10n>> {
    if choices.is_empty() {
        return None;
    }
    if choices.iter().all(|c| c == "T" || c == "F") {
        return Some(
            choices
                .iter()
                .map(|c| {
                    if c == "T" {
                        tr(
                            "True (T)",
                            "Verdadero (V)",
                            "Egia (E)",
                            "Vertader (V)",
                            "Verdadeiro (V)",
                        )
                    } else {
                        tr(
                            "False (F)",
                            "Falso (F)",
                            "Faltsua (F)",
                            "Fals (F)",
                            "Falso (F)",
                        )
                    }
                })
                .collect(),
        );
    }
    if choices.iter().any(|c| c == "not_defined") {
        return Some(
            choices
                .iter()
                .map(|c| {
                    if c == "not_defined" {
                        tr(
                            "Not defined",
                            "No está definido",
                            "Ez dago definituta",
                            "No està definit",
                            "Non está definido",
                        )
                    } else {
                        L10n::same(c.clone())
                    }
                })
                .collect(),
        );
    }
    None
}

// ------------------------------------------------------------------ sets

fn which_set() -> L10n {
    tr(
        "Which set is it?",
        "¿Qué conjunto es?",
        "Zein multzo da?",
        "Quin conjunt és?",
        "Que conxunto é?",
    )
}

fn how_many() -> L10n {
    tr(
        "How many elements does it have?",
        "¿Cuántos elementos tiene?",
        "Zenbat elementu ditu?",
        "Quants elements té?",
        "Cantos elementos ten?",
    )
}

/// The rule of the outermost operation of a set expression.
fn set_rule(e: &Se) -> L10n {
    match e {
        Se::Bin(SOp::Union, ..) => tr(
            "∪ keeps every element that is in at least one of the sets",
            "∪ reúne todos los elementos que están en al menos uno de los conjuntos",
            "∪ ikurrak gutxienez multzo batean dauden elementu guztiak biltzen ditu",
            "∪ reuneix tots els elements que són almenys a un dels conjunts",
            "∪ reúne todos os elementos que están polo menos nun dos conxuntos",
        ),
        Se::Bin(SOp::Inter, ..) => tr(
            "∩ keeps only the elements that are in both sets",
            "∩ deja solo los elementos que están en los dos conjuntos",
            "∩ ikurrak bi multzoetan dauden elementuak bakarrik uzten ditu",
            "∩ deixa només els elements que són als dos conjunts",
            "∩ deixa só os elementos que están nos dous conxuntos",
        ),
        Se::Bin(SOp::Diff, ..) => tr(
            "X ∖ Y keeps the elements of X that are not in Y",
            "X ∖ Y deja los elementos de X que no están en Y",
            "X ∖ Y eragiketak Y-n ez dauden X-ren elementuak uzten ditu",
            "X ∖ Y deixa els elements de X que no són a Y",
            "X ∖ Y deixa os elementos de X que non están en Y",
        ),
        _ => tr(
            "′ keeps the elements of U that are not in the set",
            "′ deja los elementos de U que no están en el conjunto",
            "′ ikurrak multzoan ez dauden U-ren elementuak uzten ditu",
            "′ deixa els elements d’U que no són al conjunt",
            "′ deixa os elementos de U que non están no conxunto",
        ),
    }
}

fn random_subset<R: Rng + ?Sized>(rng: &mut R, u: i64, k: usize) -> Set {
    let mut all: Vec<i64> = (1..=u).collect();
    all.shuffle(rng);
    all.into_iter().take(k).collect()
}

/// Sets A, B inside {1, …, u}: overlapping, neither inside the other, not filling U.
fn two_sets<R: Rng + ?Sized>(rng: &mut R, u: i64) -> (Set, Set) {
    loop {
        let (ka, kb) = (rng.gen_range(3..=5), rng.gen_range(3..=5));
        let a = random_subset(rng, u, ka);
        let b = random_subset(rng, u, kb);
        let inter = a.intersection(&b).count();
        let union = a.union(&b).count() as i64;
        if inter >= 1 && inter < a.len().min(b.len()) && union < u {
            return (a, b);
        }
    }
}

fn set_ops<R: Rng + ?Sized>(rng: &mut R, t: usize, count: bool) -> Question {
    let pool: &[&str] = match t {
        0 => &["A ∪ B", "A ∩ B", "A ∖ B", "B ∖ A"],
        _ => &[
            "A ∖ B",
            "B ∖ A",
            "A′",
            "B′",
            "(A ∪ B)′",
            "(A ∩ B)′",
            "A ∩ B",
            "A ∪ B",
        ],
    };
    let text = *pool.choose(rng).unwrap_or(&"A ∪ B");
    let e = parse_se(text).unwrap_or(Se::s('A'));
    let u_max = if t == 0 { 10 } else { 12 };
    let (a, b) = two_sets(rng, u_max);
    let u: Set = (1..=u_max).collect();
    let comp = text.contains('′');
    let mut sets = BTreeMap::new();
    sets.insert('A', a.clone());
    sets.insert('B', b.clone());
    let env = |c: char| sets.get(&c).cloned();
    let val = |x: &Se| x.eval(&env, &u).unwrap_or_default();
    let right = val(&e);
    let mut lhs = String::new();
    if comp {
        lhs.push_str(&format!("U = {}, ", set_text(&u)));
    }
    lhs.push_str(&format!("A = {}, B = {}", set_text(&a), set_text(&b)));
    let mut steps = Vec::new();
    if let Se::Comp(inner) = &e {
        if matches!(**inner, Se::Bin(..)) {
            steps.push(format!("{} = {}", inner.text(), set_text(&val(inner))));
        }
    }
    steps.push(format!("{text} = {}", set_text(&right)));
    if count {
        let k = right.len() as i64;
        if let Se::Bin(SOp::Union, x, y) = &e {
            let (nx, ny) = (val(x).len(), val(y).len());
            let ni = a.intersection(&b).count();
            steps.push(format!(
                "n({text}) = n(A) + n(B) − n(A ∩ B) = {nx} + {ny} − {ni} = {k}"
            ));
        } else {
            steps.push(format!("n({text}) = {k}"));
        }
        let expl = super::join(&set_rule(&e), ": ", &L10n::same(steps.join("; ") + "."));
        let q = typed(
            Input::Integer,
            how_many(),
            format!("{lhs} → n({text}) = ?"),
            k.to_string(),
            Some(expl),
        );
        return q;
    }
    // Choices: the typical slips first, then other operations on the same sets.
    let mut cands: Vec<String> = Vec::new();
    if e.has(SOp::Union) || e.has(SOp::Inter) {
        cands.push(set_text(&val(&e.swapped())));
    }
    if let Se::Bin(SOp::Diff, x, y) = &e {
        cands.push(set_text(&val(&Se::bin(
            SOp::Diff,
            (**y).clone(),
            (**x).clone(),
        ))));
    }
    if let Se::Comp(x) = &e {
        cands.push(set_text(&val(x)));
        if let Se::Bin(op, x1, y1) = &**x {
            let same = Se::bin(*op, Se::comp((**x1).clone()), Se::comp((**y1).clone()));
            cands.push(set_text(&val(&same)));
        }
    }
    let mut others: Vec<&str> = pool.iter().copied().filter(|o| *o != text).collect();
    others.shuffle(rng);
    for o in others {
        if let Some(x) = parse_se(o) {
            if comp || !o.contains('′') {
                cands.push(set_text(&val(&x)));
            }
        }
    }
    cands.push(set_text(&a.union(&b).copied().collect()));
    cands.push("∅".into());
    let ans = set_text(&right);
    let choices = ranked_choices(rng, &ans, cands);
    let expl = super::join(&set_rule(&e), ": ", &L10n::same(steps.join("; ") + "."));
    choice_q(
        which_set(),
        format!("{lhs} → {text} = ?"),
        choices,
        ans,
        Some(expl),
    )
}

/// The set expression naming exactly one region of a Venn diagram of `names`.
fn region_expr(key: &str, names: &[String]) -> String {
    if key.is_empty() {
        return format!("({})′", names.join(" ∪ "));
    }
    let parts: Vec<String> = names
        .iter()
        .map(|s| {
            if key.contains(s.as_str()) {
                s.clone()
            } else {
                format!("{s}′")
            }
        })
        .collect();
    // Two sets: `A ∖ B` reads better than `A ∩ B′`.
    if names.len() == 2 && key.len() == 1 {
        let other = names
            .iter()
            .find(|s| s.as_str() != key)
            .cloned()
            .unwrap_or_default();
        return format!("{key} ∖ {other}");
    }
    parts.join(" ∩ ")
}

fn venn_region<R: Rng + ?Sized>(rng: &mut R, three: bool) -> Question {
    let names: Vec<String> = if three {
        vec!["A", "B", "C"]
    } else {
        vec!["A", "B"]
    }
    .into_iter()
    .map(String::from)
    .collect();
    let keys = venn_regions(&names);
    let counts: BTreeMap<String, i64> = keys
        .iter()
        .map(|k| {
            let hi = match k.len() {
                0 => 9,
                1 => 12,
                _ => 6,
            };
            (k.clone(), rng.gen_range(1..=hi))
        })
        .collect();
    let asked = keys.choose(rng).cloned().unwrap_or_default();
    // The total given: a set containing the asked region (or U for the outside).
    let given = if asked.is_empty() {
        "U".to_string()
    } else {
        let letters: Vec<char> = asked.chars().collect();
        letters.choose(rng).copied().unwrap_or('A').to_string()
    };
    let inside: Vec<&String> = keys
        .iter()
        .filter(|k| given == "U" || k.contains(given.as_str()))
        .collect();
    let total: i64 = inside.iter().map(|k| counts[*k]).sum();
    let others: Vec<i64> = inside
        .iter()
        .filter(|k| **k != &asked)
        .map(|k| counts[*k])
        .collect();
    let right = counts[&asked];
    let a_text = region_expr(&asked, &names);
    let regions: Labels = keys
        .iter()
        .map(|k| {
            let v = if *k == asked {
                "?".to_string()
            } else {
                counts[k].to_string()
            };
            (k.clone(), v)
        })
        .collect();
    let fig = Figure::Venn {
        sets: names.clone(),
        regions,
        shaded: vec![],
    };
    let o: Vec<String> = others.iter().map(|v| v.to_string()).collect();
    let calc = format!("{total} − {} = {right}", o.join(" − "));
    let expl = l5!(
        "The regions inside {given} add up to n({given}) = {total}; take away the other regions printed inside it: n({a_text}) = {calc}.",
        "Las regiones dentro de {given} suman n({given}) = {total}; quita las otras regiones escritas dentro: n({a_text}) = {calc}.",
        "{given} barruko eskualdeek n({given}) = {total} egiten dute guztira; kendu barruan idatzitako beste eskualdeak: n({a_text}) = {calc}.",
        "Les regions de dins de {given} sumen n({given}) = {total}; treu les altres regions escrites a dins: n({a_text}) = {calc}.",
        "As rexións dentro de {given} suman n({given}) = {total}; quita as outras rexións escritas dentro: n({a_text}) = {calc}.",
    );
    typed(
        Input::Integer,
        tr(
            "The diagram shows how many elements are in each region. How many are in the region marked “?”?",
            "El diagrama muestra cuántos elementos hay en cada región. ¿Cuántos hay en la región marcada con “?”?",
            "Diagramak eskualde bakoitzean zenbat elementu dauden erakusten du. Zenbat daude “?” duen eskualdean?",
            "El diagrama mostra quants elements hi ha a cada regió. Quants n’hi ha a la regió marcada amb “?”?",
            "O diagrama mostra cantos elementos hai en cada rexión. Cantos hai na rexión marcada con “?”?",
        ),
        format!("n({given}) = {total} → n({a_text}) = ?"),
        right.to_string(),
        Some(expl),
    )
    .with_figure(fig)
}

/// Contexts for counting problems: what A, B (and C) are, in each language.
fn context(k: usize, three: bool) -> L10n {
    let parts: [[&str; 5]; 3] = match k {
        0 => [
            [
                "In a class",
                "En una clase",
                "Gela batean",
                "En una classe",
                "Nunha clase",
            ],
            [
                "A = pupils who play football, B = pupils who play basketball",
                "A = alumnos que juegan al fútbol, B = alumnos que juegan al baloncesto",
                "A = futbolean jokatzen duten ikasleak, B = saskibaloian jokatzen duten ikasleak",
                "A = alumnes que juguen a futbol, B = alumnes que juguen a bàsquet",
                "A = alumnos que xogan ao fútbol, B = alumnos que xogan ao baloncesto",
            ],
            [
                "C = pupils who swim",
                "C = alumnos que nadan",
                "C = igerian egiten duten ikasleak",
                "C = alumnes que neden",
                "C = alumnos que nadan",
            ],
        ],
        1 => [
            [
                "In a survey",
                "En una encuesta",
                "Inkesta batean",
                "En una enquesta",
                "Nunha enquisa",
            ],
            [
                "A = people who like tea, B = people who like coffee",
                "A = personas a las que les gusta el té, B = personas a las que les gusta el café",
                "A = tea gustuko duten pertsonak, B = kafea gustuko duten pertsonak",
                "A = persones a qui agrada el te, B = persones a qui agrada el cafè",
                "A = persoas ás que lles gusta o té, B = persoas ás que lles gusta o café",
            ],
            [
                "C = people who like juice",
                "C = personas a las que les gusta el zumo",
                "C = zukua gustuko duten pertsonak",
                "C = persones a qui agrada el suc",
                "C = persoas ás que lles gusta o zume",
            ],
        ],
        _ => [
            [
                "In a school",
                "En un colegio",
                "Ikastetxe batean",
                "En una escola",
                "Nun colexio",
            ],
            [
                "A = pupils who study French, B = pupils who study German",
                "A = alumnos que estudian francés, B = alumnos que estudian alemán",
                "A = frantsesa ikasten duten ikasleak, B = alemana ikasten duten ikasleak",
                "A = alumnes que estudien francès, B = alumnes que estudien alemany",
                "A = alumnos que estudan francés, B = alumnos que estudan alemán",
            ],
            [
                "C = pupils who study Italian",
                "C = alumnos que estudian italiano",
                "C = italiera ikasten duten ikasleak",
                "C = alumnes que estudien italià",
                "C = alumnos que estudan italiano",
            ],
        ],
    };
    let one = |l: usize| -> String {
        if three {
            format!("{}, {}, {}.", parts[0][l], parts[1][l], parts[2][l])
        } else {
            format!("{}, {}.", parts[0][l], parts[1][l])
        }
    };
    tr(one(0), one(1), one(2), one(3), one(4))
}

fn counting<R: Rng + ?Sized>(rng: &mut R, three: bool) -> Question {
    let names: Vec<String> = if three {
        vec!["A", "B", "C"]
    } else {
        vec!["A", "B"]
    }
    .into_iter()
    .map(String::from)
    .collect();
    let keys = venn_regions(&names);
    let counts: BTreeMap<String, i64> = keys
        .iter()
        .map(|k| {
            let v = match k.len() {
                0 => rng.gen_range(2..=9),
                1 => rng.gen_range(3..=12),
                2 => rng.gen_range(2..=6),
                _ => rng.gen_range(1..=4),
            };
            (k.clone(), v)
        })
        .collect();
    let n_of = |letters: &str| -> i64 {
        keys.iter()
            .filter(|k| letters.chars().all(|c| k.contains(c)))
            .filter(|k| !k.is_empty() || letters.is_empty())
            .map(|k| counts[k])
            .sum()
    };
    let total: i64 = counts.values().sum();
    let union = total - counts[""];
    let shape = rng.gen_range(0..if three { 2 } else { 3 });
    let ctx = context(rng.gen_range(0..3), three);
    let (facts, asked, right, calc): (Vec<(String, i64)>, String, i64, String);
    if three {
        let (a, b, c) = (n_of("A"), n_of("B"), n_of("C"));
        let (ab, ac, bc, abc) = (n_of("AB"), n_of("AC"), n_of("BC"), n_of("ABC"));
        let mut f = vec![
            ("A".to_string(), a),
            ("B".into(), b),
            ("C".into(), c),
            ("A ∩ B".into(), ab),
            ("A ∩ C".into(), ac),
            ("B ∩ C".into(), bc),
            ("A ∩ B ∩ C".into(), abc),
        ];
        let base = format!("n(A ∪ B ∪ C) = {a} + {b} + {c} − {ab} − {ac} − {bc} + {abc} = {union}");
        if shape == 0 {
            facts = f;
            asked = "A ∪ B ∪ C".into();
            right = union;
            calc = base;
        } else {
            f.insert(0, ("U".into(), total));
            facts = f;
            asked = "(A ∪ B ∪ C)′".into();
            right = total - union;
            calc = format!("{base}; n((A ∪ B ∪ C)′) = {total} − {union} = {right}");
        }
    } else {
        let (a, b, ab) = (n_of("A"), n_of("B"), n_of("AB"));
        let base = format!("n(A ∪ B) = n(A) + n(B) − n(A ∩ B) = {a} + {b} − {ab} = {union}");
        match shape {
            0 => {
                facts = vec![
                    ("U".into(), total),
                    ("A".into(), a),
                    ("B".into(), b),
                    ("A ∩ B".into(), ab),
                ];
                asked = "(A ∪ B)′".into();
                right = total - union;
                calc = format!("{base}; n((A ∪ B)′) = {total} − {union} = {right}");
            }
            1 => {
                facts = vec![("A".into(), a), ("B".into(), b), ("A ∩ B".into(), ab)];
                asked = "A ∪ B".into();
                right = union;
                calc = base;
            }
            _ => {
                facts = vec![("A".into(), a), ("B".into(), b), ("A ∪ B".into(), union)];
                asked = "A ∩ B".into();
                right = ab;
                calc = format!("n(A ∩ B) = n(A) + n(B) − n(A ∪ B) = {a} + {b} − {union} = {ab}");
            }
        }
    }
    let lhs: Vec<String> = facts.iter().map(|(k, v)| format!("n({k}) = {v}")).collect();
    let prompt = super::join(
        &ctx,
        " ",
        &tr(
            "Use the counts given to find the one asked for.",
            "Usa los datos para hallar el número que se pide.",
            "Erabili datuak eskatzen den zenbakia aurkitzeko.",
            "Fes servir les dades per trobar el nombre que es demana.",
            "Usa os datos para achar o número que se pide.",
        ),
    );
    let expl = l5!(
        "Inclusion–exclusion: {calc}.",
        "Inclusión–exclusión: {calc}.",
        "Barneratze–baztertzea: {calc}.",
        "Inclusió–exclusió: {calc}.",
        "Inclusión–exclusión: {calc}.",
    );
    typed(
        Input::Integer,
        prompt,
        format!("{} → n({asked}) = ?", lhs.join(", ")),
        right.to_string(),
        Some(expl),
    )
}

fn shaded<R: Rng + ?Sized>(rng: &mut R, three: bool) -> Question {
    let names: Vec<String> = if three {
        vec!["A", "B", "C"]
    } else {
        vec!["A", "B"]
    }
    .into_iter()
    .map(String::from)
    .collect();
    let cat: &[&str] = if three { &SHADED_3 } else { &SHADED_2 };
    let text = *cat.choose(rng).unwrap_or(&"A ∩ B");
    let e = parse_se(text).unwrap_or(Se::s('A'));
    let region = e.regions(&names).unwrap_or_default();
    let mut cands: Vec<String> = Vec::new();
    if e.has(SOp::Union) || e.has(SOp::Inter) {
        cands.push(e.swapped().text());
    }
    if let Se::Bin(SOp::Diff, x, y) = &e {
        cands.push(Se::bin(SOp::Diff, (**y).clone(), (**x).clone()).text());
    }
    if let Se::Comp(x) = &e {
        cands.push(x.text());
    }
    let mut rest: Vec<&str> = cat.to_vec();
    rest.shuffle(rng);
    cands.extend(rest.iter().map(|s| s.to_string()));
    // No distractor may describe the same regions.
    cands.retain(|c| parse_se(c).and_then(|x| x.regions(&names)).as_ref() != Some(&region));
    let choices = ranked_choices(rng, text, cands);
    let shaded: Vec<String> = region.iter().cloned().collect();
    let parts: Vec<String> = shaded.iter().map(|k| region_expr(k, &names)).collect();
    let list = parts.join(", ");
    let expl = l5!(
        "The shaded regions are {list}: together they make {text}.",
        "Las regiones sombreadas son {list}: juntas forman {text}.",
        "Itzalpeko eskualdeak {list} dira: elkarrekin {text} osatzen dute.",
        "Les regions ombrejades són {list}: juntes formen {text}.",
        "As rexións sombreadas son {list}: xuntas forman {text}.",
    );
    choice_q(
        tr(
            "Which set is shaded?",
            "¿Qué conjunto está sombreado?",
            "Zein multzo dago itzalpean?",
            "Quin conjunt està ombrejat?",
            "Que conxunto está sombreado?",
        ),
        names.join(", "),
        choices,
        text.to_string(),
        Some(expl),
    )
    .with_figure(Figure::Venn {
        sets: names,
        regions: Labels::new(),
        shaded,
    })
}

pub fn sets_venn<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    if wants_choice(i) {
        return match t {
            0 => set_ops(rng, 0, false),
            1 => {
                if rng.gen_bool(0.5) {
                    shaded(rng, false)
                } else {
                    set_ops(rng, 1, false)
                }
            }
            _ => shaded(rng, true),
        };
    }
    match (t, rng.gen_range(0..2)) {
        (0, 0) => set_ops(rng, 0, true),
        (0, _) => venn_region(rng, false),
        (1, 0) => venn_region(rng, false),
        (1, _) => counting(rng, false),
        (_, 0) => venn_region(rng, true),
        _ => {
            let three = rng.gen_bool(0.7);
            counting(rng, three)
        }
    }
}

// ------------------------------------------------------------------ logic

fn var(c: char) -> Lf {
    Lf::v(c)
}

/// A random statement in `vars` with `ops` binary connectives.
fn statement<R: Rng + ?Sized>(rng: &mut R, vars: &[char], ops: usize) -> Lf {
    let ops_all = [Op::And, Op::Or, Op::Imp, Op::Iff];
    fn leaf<R: Rng + ?Sized>(rng: &mut R, vars: &[char]) -> Lf {
        let c = *vars.choose(rng).unwrap_or(&'p');
        if rng.gen_bool(0.35) {
            Lf::not(var(c))
        } else {
            var(c)
        }
    }
    let mut f = Lf::bin(
        *ops_all.choose(rng).unwrap_or(&Op::And),
        leaf(rng, vars),
        leaf(rng, vars),
    );
    for _ in 1..ops {
        let op = *ops_all.choose(rng).unwrap_or(&Op::And);
        let l = leaf(rng, vars);
        f = if rng.gen_bool(0.5) {
            Lf::bin(op, f, l)
        } else {
            Lf::bin(op, l, f)
        };
        if rng.gen_bool(0.2) {
            f = Lf::not(f);
        }
    }
    f
}

/// Uses every letter of `vars` and is not a constant.
fn good_statement(f: &Lf, vars: &[char]) -> bool {
    let col = f.column(vars, Sem::default());
    f.vars() == vars && col.iter().any(|b| *b) && col.iter().any(|b| !*b)
}

/// Post-order evaluation lines `¬q = T`, `p ∧ ¬q = T`, … (canonical letters).
fn eval_lines(f: &Lf, val: &dyn Fn(char) -> bool, out: &mut Vec<String>) {
    match f {
        Lf::V(_) => {}
        Lf::Not(x) => {
            eval_lines(x, val, out);
            out.push(format!(
                "{} = {}",
                f.text(),
                tf(f.eval(val, Sem::default()))
            ));
        }
        Lf::Bin(_, a, b) => {
            eval_lines(a, val, out);
            eval_lines(b, val, out);
            out.push(format!(
                "{} = {}",
                f.text(),
                tf(f.eval(val, Sem::default()))
            ));
        }
    }
}

fn logic_eval<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let vars: Vec<char> = if t == 2 {
        vec!['p', 'q', 'r']
    } else {
        vec!['p', 'q']
    };
    let ops = [1, 2, 2][t];
    let f = loop {
        let f = statement(rng, &vars, ops);
        if good_statement(&f, &vars) {
            break f;
        }
    };
    let vals: Vec<(char, bool)> = vars.iter().map(|c| (*c, rng.gen_bool(0.5))).collect();
    let val = |c: char| vals.iter().find(|(v, _)| *v == c).is_some_and(|(_, b)| *b);
    let right = f.eval(&val, Sem::default());
    let given: Vec<String> = vals
        .iter()
        .map(|(c, b)| format!("{c} = {}", tf(*b)))
        .collect();
    let expr = format!("{}: {}", given.join(", "), f.text());
    let mut lines = Vec::new();
    eval_lines(&f, &val, &mut lines);
    let steps = lines.join("; ");
    let expl = per_locale(|tl, fl| localize_tf(&steps, tl, fl));
    let expl = super::join(&expl, "", &L10n::same("."));
    choice_q(
        tr(
            "Is the statement true or false for these values?",
            "¿El enunciado es verdadero o falso con estos valores?",
            "Enuntziatua egia ala faltsua da balio hauekin?",
            "L’enunciat és vertader o fals amb aquests valors?",
            "O enunciado é verdadeiro ou falso con estes valores?",
        ),
        expr,
        vec!["T".into(), "F".into()],
        tf(right).into(),
        Some(expl),
    )
}

fn logic_count<R: Rng + ?Sized>(rng: &mut R, t: usize) -> Question {
    let vars: Vec<char> = if t == 2 {
        vec!['p', 'q', 'r']
    } else {
        vec!['p', 'q']
    };
    let ops = [1, 2, 2][t];
    let f = loop {
        let f = statement(rng, &vars, ops);
        if good_statement(&f, &vars) {
            break f;
        }
    };
    let col = f.column(&vars, Sem::default());
    let k = col.iter().filter(|b| **b).count() as i64;
    let combos: Vec<String> = rows(vars.len())
        .iter()
        .map(|r| {
            let v: Vec<&str> = r.iter().map(|b| tf(*b)).collect();
            format!("({})", v.join(", "))
        })
        .collect();
    let names: Vec<String> = vars.iter().map(|c| c.to_string()).collect();
    let head = format!("({}) = {}", names.join(", "), combos.join(", "));
    let column = column_text(&col);
    let ft = f.text();
    let body = per_locale(|tl, fl| {
        format!(
            "{}; {ft}: {}",
            localize_tf(&head, tl, fl),
            localize_tf(&column, tl, fl)
        )
    });
    let tail = l5!(
        " → true in {k} rows.",
        " → verdadero en {k} filas.",
        " → {k} errenkadatan egia.",
        " → vertader en {k} files.",
        " → verdadeiro en {k} filas.",
    );
    let expl = super::join(&body, "", &tail);
    let prompt = if vars.len() == 3 {
        tr(
            "Make its truth table with every combination of p, q, r (8 rows): in how many rows is it true?",
            "Haz su tabla de verdad con todas las combinaciones de p, q, r (8 filas): ¿en cuántas filas es verdadero?",
            "Egin bere egia-taula p, q, r-ren konbinazio guztiekin (8 errenkada): zenbat errenkadatan da egia?",
            "Fes-ne la taula de veritat amb totes les combinacions de p, q, r (8 files): en quantes files és vertader?",
            "Fai a súa táboa de verdade con todas as combinacións de p, q, r (8 filas): en cantas filas é verdadeiro?",
        )
    } else {
        tr(
            "Make its truth table with every combination of p and q (4 rows): in how many rows is it true?",
            "Haz su tabla de verdad con todas las combinaciones de p y q (4 filas): ¿en cuántas filas es verdadero?",
            "Egin bere egia-taula p eta q-ren konbinazio guztiekin (4 errenkada): zenbat errenkadatan da egia?",
            "Fes-ne la taula de veritat amb totes les combinacions de p i q (4 files): en quantes files és vertader?",
            "Fai a súa táboa de verdade con todas as combinacións de p e q (4 filas): en cantas filas é verdadeiro?",
        )
    };
    typed(Input::Integer, prompt, ft, k.to_string(), Some(expl))
}

fn logic_equiv<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (x, y) = *[('p', 'q'), ('q', 'r'), ('p', 'r')]
        .choose(rng)
        .unwrap_or(&('p', 'q'));
    let (a, b) = (var(x), var(y));
    let lefts = [
        Lf::not(Lf::bin(Op::And, a.clone(), b.clone())),
        Lf::not(Lf::bin(Op::Or, a.clone(), b.clone())),
        Lf::not(Lf::bin(Op::Imp, a.clone(), b.clone())),
        Lf::bin(Op::Imp, a.clone(), b.clone()),
        Lf::bin(Op::Iff, a.clone(), b.clone()),
    ];
    let f = lefts
        .choose(rng)
        .cloned()
        .unwrap_or_else(|| lefts[0].clone());
    let vars = [x, y];
    let right = equivalent_of(&f);
    let rc = right.column(&vars, Sem::default());
    let na = Lf::not(a.clone());
    let nb = Lf::not(b.clone());
    let mut cands: Vec<Lf> = Vec::new();
    match &f {
        Lf::Not(inner) => {
            if let Lf::Bin(op @ (Op::And | Op::Or), u, v) = &**inner {
                cands.push(Lf::bin(*op, Lf::not((**u).clone()), Lf::not((**v).clone())));
                cands.push(Lf::bin(*op, (**u).clone(), (**v).clone()));
            }
        }
        Lf::Bin(Op::Imp, u, v) => {
            cands.push(Lf::bin(Op::Imp, (**v).clone(), (**u).clone()));
            cands.push(Lf::bin(
                Op::Imp,
                Lf::not((**u).clone()),
                Lf::not((**v).clone()),
            ));
        }
        Lf::Bin(Op::Iff, u, v) => {
            cands.push(Lf::bin(Op::Imp, (**u).clone(), (**v).clone()));
        }
        _ => {}
    }
    let mut pool = vec![
        Lf::bin(Op::And, na.clone(), nb.clone()),
        Lf::bin(Op::Or, na.clone(), nb.clone()),
        Lf::bin(Op::And, a.clone(), nb.clone()),
        Lf::bin(Op::Or, na.clone(), b.clone()),
        Lf::bin(Op::Imp, b.clone(), a.clone()),
        Lf::bin(Op::Imp, na.clone(), nb.clone()),
        Lf::bin(Op::And, a.clone(), b.clone()),
        Lf::bin(Op::Imp, a.clone(), nb.clone()),
    ];
    pool.shuffle(rng);
    cands.extend(pool);
    let texts: Vec<String> = cands
        .into_iter()
        .filter(|c| c.column(&vars, Sem::default()) != rc)
        .map(|c| c.text())
        .collect();
    let ans = right.text();
    let choices = ranked_choices(rng, &ans, texts);
    let ft = f.text();
    let law = match &f {
        Lf::Not(inner) if matches!(**inner, Lf::Bin(Op::Imp, ..)) => {
            let Lf::Bin(_, u, v) = &**inner else { unreachable!() };
            let wrap = |x: &Lf| match x {
                Lf::Bin(..) => format!("({})", x.text()),
                _ => x.text(),
            };
            let (x, y) = (wrap(u), wrap(v));
            let g = tr(
            "p → q is false only when p is true and q is false, so its negation says exactly that",
            "p → q solo es falso cuando p es verdadero y q es falso, así que su negación dice justo eso",
            "p → q faltsua da p egia eta q faltsua direnean bakarrik; beraz, ukapenak hori bera dio",
            "p → q només és fals quan p és vertader i q és fals, així que la seva negació diu just això",
            "p → q só é falso cando p é verdadeiro e q é falso, así que a súa negación di xusto iso",
            );
            let w = |t: &str| use_letters(t, &x, &y);
            L10n::new(w(&g.en), w(&g.es), w(&g.eu), w(&g.ca), w(&g.gl))
        }
        Lf::Not(_) => tr(
            "De Morgan’s laws: the ¬ goes inside and ∧ and ∨ swap",
            "Leyes de De Morgan: el ¬ entra en el paréntesis y ∧ y ∨ se intercambian",
            "De Morganen legeak: ¬ parentesiaren barrura sartzen da eta ∧ eta ∨ trukatzen dira",
            "Lleis de De Morgan: el ¬ entra al parèntesi i ∧ i ∨ s’intercanvien",
            "Leis de De Morgan: o ¬ entra na paréntese e ∧ e ∨ intercámbianse",
        ),
        Lf::Bin(Op::Imp, ..) => tr(
            "An implication is equivalent to its contrapositive (negate both sides and swap them)",
            "Una implicación es equivalente a su contrarrecíproco (niega los dos lados e intercámbialos)",
            "Inplikazio bat bere kontrako elkarrekikoaren baliokidea da (ukatu bi aldeak eta trukatu)",
            "Una implicació és equivalent al seu contrarecíproc (nega els dos costats i intercanvia’ls)",
            "Unha implicación é equivalente ao seu contrarrecíproco (nega os dous lados e intercámbiaos)",
        ),
        _ => tr(
            "↔ means the implication holds in both directions",
            "↔ significa que la implicación se cumple en los dos sentidos",
            "↔ esan nahi du inplikazioa bi noranzkoetan betetzen dela",
            "↔ vol dir que la implicació es compleix en els dos sentits",
            "↔ significa que a implicación se cumpre nos dous sentidos",
        ),
    };
    let col = column_text(&rc);
    let tail = per_locale(|tl, fl| format!(": {ft} ≡ {ans} ({})", localize_tf(&col, tl, fl)));
    let expl = super::join(&super::join(&law, "", &tail), "", &L10n::same("."));
    choice_q(
        tr(
            "Which statement is equivalent (same truth table)?",
            "¿Qué enunciado es equivalente (misma tabla de verdad)?",
            "Zein enuntziatu da baliokidea (egia-taula bera)?",
            "Quin enunciat és equivalent (mateixa taula de veritat)?",
            "Que enunciado é equivalente (mesma táboa de verdade)?",
        ),
        format!("{ft} ≡ ?"),
        choices,
        ans,
        Some(expl),
    )
}

/// The equivalent statement written as the answer (same rules as the diagnosis).
fn equivalent_of(f: &Lf) -> Lf {
    match f {
        Lf::Not(x) => match &**x {
            Lf::Bin(Op::And, a, b) => {
                Lf::bin(Op::Or, Lf::not((**a).clone()), Lf::not((**b).clone()))
            }
            Lf::Bin(Op::Or, a, b) => {
                Lf::bin(Op::And, Lf::not((**a).clone()), Lf::not((**b).clone()))
            }
            Lf::Bin(_, a, b) => Lf::bin(Op::And, (**a).clone(), Lf::not((**b).clone())),
            other => other.clone(),
        },
        Lf::Bin(Op::Imp, a, b) => Lf::bin(Op::Imp, Lf::not((**b).clone()), Lf::not((**a).clone())),
        Lf::Bin(_, a, b) => Lf::bin(
            Op::And,
            Lf::bin(Op::Imp, (**a).clone(), (**b).clone()),
            Lf::bin(Op::Imp, (**b).clone(), (**a).clone()),
        ),
        other => other.clone(),
    }
}

pub fn logic_truth_tables<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    if wants_choice(i) {
        return if t > 0 && rng.gen_bool(0.6) {
            logic_equiv(rng)
        } else {
            logic_eval(rng, t)
        };
    }
    if rng.gen_bool(0.5) {
        logic_count(rng, t)
    } else {
        logic_eval(rng, t)
    }
}

// ------------------------------------------------------------------ matrices

fn rand_mat<R: Rng + ?Sized>(rng: &mut R, r: usize, c: usize, hi: i64) -> Mx {
    let v: Vec<Vec<i64>> = (0..r)
        .map(|_| (0..c).map(|_| nz(rng, 1, hi)).collect())
        .collect();
    mi(&v)
}

fn int_of(v: Ratio) -> i64 {
    v.num as i64
}

/// `A = [[…]], B = [[…]]`.
fn defs(a: &Mx, b: Option<&Mx>) -> String {
    match b {
        Some(b) => format!("A = {}, B = {}", mat_text(a), mat_text(b)),
        None => format!("A = {}", mat_text(a)),
    }
}

fn entry_prompt(i: usize, j: usize) -> L10n {
    l5!(
        "Work out the entry in row {i}, column {j}.",
        "Calcula la entrada de la fila {i}, columna {j}.",
        "Kalkulatu {i}. errenkadako eta {j}. zutabeko elementua.",
        "Calcula l’element de la fila {i}, columna {j}.",
        "Calcula o elemento da fila {i}, columna {j}.",
    )
}

fn matrix_prompt() -> L10n {
    tr(
        "Work out the matrix.",
        "Calcula la matriz.",
        "Kalkulatu matrizea.",
        "Calcula la matriu.",
        "Calcula a matriz.",
    )
}

/// A typed whole-matrix question.
fn matrix_q(prompt: L10n, expression: String, m: &Mx, expl: L10n) -> Question {
    let mut q = typed(Input::Matrix, prompt, expression, matrix_str(m), Some(expl));
    q.choices = Some(matrix_choices(m.len(), m[0].len()));
    q
}

/// `2 × 3 − 3 × (−1)`: the working of entry (i, j) of αA + βB.
fn lin_work(ka: i64, kb: i64, x: i64, y: i64) -> String {
    let term = |k: i64, v: i64, first: bool| -> String {
        let vs = if first { n(v) } else { par(v) };
        if k.abs() == 1 {
            vs
        } else {
            format!("{} × {}", k.abs(), par(v))
        }
    };
    let first = if ka == 1 {
        n(x)
    } else if ka == -1 {
        format!("−{}", par(x))
    } else if ka < 0 {
        format!("−{} × {}", -ka, par(x))
    } else {
        term(ka, x, true)
    };
    if kb == 0 {
        return first;
    }
    let sign = if kb < 0 { "−" } else { "+" };
    format!("{first} {sign} {}", term(kb, y, false))
}

fn mat_ops<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    let choice = wants_choice(i);
    // The operation.
    let e = match (t, rng.gen_range(0..3)) {
        (0, 0) => Mex::Lin(1, 1),
        (0, 1) => Mex::Lin(1, -1),
        (0, _) => Mex::Lin(rng.gen_range(2..=4), 0),
        (1, 0) => Mex::Trans,
        (1, 1) => Mex::Lin(
            rng.gen_range(2..=4) * if rng.gen_bool(0.3) { -1 } else { 1 },
            0,
        ),
        (1, _) => Mex::Lin(
            1,
            rng.gen_range(2..=3) * if rng.gen_bool(0.5) { -1 } else { 1 },
        ),
        (_, 0) => Mex::Trans,
        _ => Mex::Lin(
            rng.gen_range(2..=3),
            rng.gen_range(2..=3) * if rng.gen_bool(0.6) { -1 } else { 1 },
        ),
    };
    let (r, c) = if e == Mex::Trans && (t == 2 || rng.gen_bool(0.5)) {
        if rng.gen_bool(0.5) {
            (2, 3)
        } else {
            (3, 2)
        }
    } else {
        (2, 2)
    };
    let hi = if t == 0 { 6 } else { 8 };
    let a = rand_mat(rng, r, c, hi);
    let b = match e {
        Mex::Lin(_, kb) if kb != 0 => Some(rand_mat(rng, r, c, hi)),
        _ => None,
    };
    let res = e.apply(&a, b.as_ref()).unwrap_or_default();
    let et = e.text();
    let rule = match e {
        Mex::Trans => tr(
            "The rows of A become the columns of Aᵀ",
            "Las filas de A pasan a ser las columnas de Aᵀ",
            "A-ren errenkadak Aᵀ-ren zutabe bihurtzen dira",
            "Les files d’A passen a ser les columnes d’Aᵀ",
            "As filas de A pasan a ser as columnas de Aᵀ",
        ),
        Mex::Lin(_, 0) => tr(
            "A number in front of a matrix multiplies every entry",
            "Un número delante de una matriz multiplica cada entrada",
            "Matrize baten aurreko zenbaki batek elementu guztiak biderkatzen ditu",
            "Un nombre davant d’una matriu multiplica cada element",
            "Un número diante dunha matriz multiplica cada elemento",
        ),
        _ => tr(
            "Work entry by entry, in the same position in both matrices",
            "Se calcula entrada a entrada, en la misma posición de las dos matrices",
            "Elementuz elementu kalkulatzen da, bi matrizeetako posizio berean",
            "Es calcula element a element, a la mateixa posició de les dues matrius",
            "Calcúlase elemento a elemento, na mesma posición das dúas matrices",
        ),
    };
    let work = |i: usize, j: usize| -> String {
        match e {
            Mex::Trans => n(int_of(a[j][i])),
            Mex::Lin(ka, kb) => lin_work(
                ka,
                kb,
                int_of(a[i][j]),
                b.as_ref().map(|b| int_of(b[i][j])).unwrap_or(0),
            ),
            Mex::Prod { .. } => String::new(),
        }
    };
    // Entries (typed or choice) on most positions, whole matrices otherwise.
    let whole = !choice && (t == 2 || rng.gen_bool(0.4)) || (choice && t == 2 && rng.gen_bool(0.5));
    if !whole {
        let (ri, ci) = (rng.gen_range(0..res.len()), rng.gen_range(0..res[0].len()));
        let v = res[ri][ci];
        let expr = format!(
            "{} → ({et}){} = ?",
            defs(&a, b.as_ref()),
            subscript(ri + 1, ci + 1)
        );
        let line = match e {
            Mex::Trans => format!(
                "(Aᵀ){} = A{} = {}",
                subscript(ri + 1, ci + 1),
                subscript(ci + 1, ri + 1),
                rs(v)
            ),
            _ => format!(
                "({et}){} = {} = {}",
                subscript(ri + 1, ci + 1),
                work(ri, ci),
                rs(v)
            ),
        };
        let expl = super::join(&rule, ": ", &L10n::same(line + "."));
        // The slips, as values of this entry.
        let mut mistakes = Vec::new();
        if let Some(w) = res.get(ci).and_then(|row| row.get(ri)) {
            mistakes.push(*w);
        }
        match e {
            Mex::Lin(ka, kb) if kb < 0 => {
                if let Some(m) = Mex::Lin(-ka, -kb).apply(&a, b.as_ref()) {
                    mistakes.push(m[ri][ci]);
                }
            }
            Mex::Lin(ka, 0) => mistakes.push(eval::add(a[ri][ci], qi(ka)).unwrap_or(v)),
            Mex::Trans => {
                if let Some(w) = a.get(ri).and_then(|r| r.get(ci)) {
                    mistakes.push(*w);
                }
            }
            _ => {}
        }
        if let Mex::Lin(ka, kb) = e {
            if kb != 0 && ka.abs() != 1 {
                if let Some(m) = Mex::Lin(ka.signum(), kb).apply(&a, b.as_ref()) {
                    mistakes.push(m[ri][ci]);
                }
            }
            if kb != 0 && kb.abs() != 1 {
                if let Some(m) = Mex::Lin(ka, kb.signum()).apply(&a, b.as_ref()) {
                    mistakes.push(m[ri][ci]);
                }
            }
        }
        return num_q(
            rng,
            choice,
            Input::Integer,
            entry_prompt(ri + 1, ci + 1),
            expr,
            v,
            &mistakes,
            expl,
        );
    }
    let expr = format!("{} → {et} = ?", defs(&a, b.as_ref()));
    let worked: Vec<String> = (0..res.len())
        .map(|i| {
            let cells: Vec<String> = (0..res[0].len()).map(|j| work(i, j)).collect();
            format!("[{}]", cells.join(", "))
        })
        .collect();
    let line = if e == Mex::Trans {
        format!("{et} = {}", mat_text(&res))
    } else {
        format!("{et} = [{}] = {}", worked.join(", "), mat_text(&res))
    };
    let expl = super::join(&rule, ": ", &L10n::same(line + "."));
    if choice {
        let mut cands = Vec::new();
        if let Mex::Lin(ka, kb) = e {
            if kb < 0 {
                cands.extend(Mex::Lin(-ka, -kb).apply(&a, b.as_ref()));
            }
            if kb != 0 && ka.abs() != 1 {
                cands.extend(Mex::Lin(ka.signum(), kb).apply(&a, b.as_ref()));
            }
            if kb != 0 && kb.abs() != 1 {
                cands.extend(Mex::Lin(ka, kb.signum()).apply(&a, b.as_ref()));
            }
            cands.extend(Mex::Lin(ka, -kb).apply(&a, b.as_ref()));
        }
        if res.len() == res[0].len() {
            cands.push(transpose(&res));
        }
        cands.extend(extra_mats(&res));
        let ans = mat_text(&res);
        let texts: Vec<String> = cands.iter().map(mat_text).collect();
        let choices = ranked_choices(rng, &ans, texts);
        return choice_q(matrix_prompt(), expr, choices, ans, Some(expl));
    }
    matrix_q(matrix_prompt(), expr, &res, expl)
}

/// Fallback distractors: the matrix with its signs changed, its rows swapped, one more in
/// every entry.
fn extra_mats(m: &Mx) -> Vec<Mx> {
    let mut out: Vec<Mx> = Vec::new();
    out.extend(mat_scale(m, qi(-1)));
    let mut sw = m.clone();
    sw.reverse();
    out.push(sw);
    out.extend(
        m.iter()
            .map(|r| {
                r.iter()
                    .map(|v| eval::add(*v, qi(1)))
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Mx>>(),
    );
    out
}

pub fn matrix_operations<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    mat_ops(rng, i, n_q)
}

/// `1 × 2 + 2 × (−1) = 0`: row i of x times column j of y.
fn dot_work(x: &Mx, y: &Mx, i: usize, j: usize) -> String {
    let parts: Vec<String> = (0..y.len())
        .map(|k| {
            let xs = if k == 0 {
                n(int_of(x[i][k]))
            } else {
                par(int_of(x[i][k]))
            };
            format!("{xs} × {}", par(int_of(y[k][j])))
        })
        .collect();
    parts.join(" + ")
}

fn size_q<R: Rng + ?Sized>(rng: &mut R) -> Question {
    let (m, k) = (rng.gen_range(1..=4), rng.gen_range(2..=4));
    let defined = rng.gen_bool(0.6);
    let p = if defined {
        k
    } else {
        let mut p = rng.gen_range(1..=4);
        while p == k {
            p = rng.gen_range(1..=4);
        }
        p
    };
    let q = rng.gen_range(1..=4);
    let ans = if defined {
        format!("{m} × {q}")
    } else {
        "not_defined".to_string()
    };
    let mut cands = vec![
        if defined {
            "not_defined".to_string()
        } else {
            format!("{m} × {q}")
        },
        format!("{k} × {p}"),
        format!("{q} × {m}"),
        format!("{m} × {k}"),
        format!("{p} × {q}"),
    ];
    for x in 1..=4 {
        cands.push(format!("{x} × {x}"));
    }
    let mut choices = ranked_choices(rng, &ans, cands);
    if !choices.iter().any(|c| c == "not_defined") {
        // Always offer "not defined" (it then carries the labels).
        if let Some(pos) = choices.iter().position(|c| *c != ans) {
            choices[pos] = "not_defined".into();
        }
    }
    let expl = if defined {
        l5!(
            "A has {k} columns and B has {p} rows, so AB exists; its size is (rows of A) × (columns of B) = {m} × {q}.",
            "A tiene {k} columnas y B tiene {p} filas, así que AB existe; su tamaño es (filas de A) × (columnas de B) = {m} × {q}.",
            "A-k {k} zutabe ditu eta B-k {p} errenkada; beraz, AB badago, eta bere neurria (A-ren errenkadak) × (B-ren zutabeak) = {m} × {q} da.",
            "A té {k} columnes i B té {p} files, així que AB existeix; la seva mida és (files d’A) × (columnes de B) = {m} × {q}.",
            "A ten {k} columnas e B ten {p} filas, así que AB existe; o seu tamaño é (filas de A) × (columnas de B) = {m} × {q}.",
        )
    } else {
        l5!(
            "A has {k} columns but B has {p} rows: they are not equal, so AB is not defined.",
            "A tiene {k} columnas pero B tiene {p} filas: no coinciden, así que AB no está definido.",
            "A-k {k} zutabe ditu, baina B-k {p} errenkada: ez datoz bat; beraz, AB ez dago definituta.",
            "A té {k} columnes però B té {p} files: no coincideixen, així que AB no està definit.",
            "A ten {k} columnas pero B ten {p} filas: non coinciden, así que AB non está definido.",
        )
    };
    choice_q(
        tr(
            "What size is the product AB? Choose “not defined” if it cannot be worked out.",
            "¿De qué tamaño es el producto AB? Elige “no está definido” si no se puede calcular.",
            "Zer neurri du AB biderkadurak? Aukeratu “ez dago definituta” ezin bada kalkulatu.",
            "De quina mida és el producte AB? Tria “no està definit” si no es pot calcular.",
            "De que tamaño é o produto AB? Escolle “non está definido” se non se pode calcular.",
        ),
        format!("A: {m} × {k}, B: {p} × {q} → AB = ?"),
        choices,
        ans,
        Some(expl),
    )
}

pub fn matrix_multiplication<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    let choice = wants_choice(i);
    if choice && t == 0 {
        return size_q(rng);
    }
    let rect = t == 2 || (t == 1 && rng.gen_bool(0.4));
    let ab = !(t >= 1 && rng.gen_bool(0.3));
    let hi = if t == 0 { 4 } else { 5 };
    let (a, b) = if rect {
        (rand_mat(rng, 2, 3, hi), rand_mat(rng, 3, 2, hi))
    } else {
        (rand_mat(rng, 2, 2, hi), rand_mat(rng, 2, 2, hi))
    };
    let e = Mex::Prod { ab };
    let (x, y) = if ab { (&a, &b) } else { (&b, &a) };
    let res = mat_mul(x, y).unwrap_or_default();
    let et = e.text();
    let rule = tr(
        "Each entry is a row of the first matrix times a column of the second (multiply in pairs and add)",
        "Cada entrada es una fila de la primera matriz por una columna de la segunda (multiplica por parejas y suma)",
        "Elementu bakoitza lehenengo matrizearen errenkada bat bider bigarrenaren zutabe bat da (biderkatu binaka eta batu)",
        "Cada element és una fila de la primera matriu per una columna de la segona (multiplica per parelles i suma)",
        "Cada elemento é unha fila da primeira matriz por unha columna da segunda (multiplica por parellas e suma)",
    );
    let whole = (!choice && t >= 1 && rng.gen_bool(0.6)) || (choice && t == 2);
    if !whole {
        let (ri, ci) = (rng.gen_range(0..res.len()), rng.gen_range(0..res[0].len()));
        let v = res[ri][ci];
        let line = format!(
            "({et}){} = {} = {}",
            subscript(ri + 1, ci + 1),
            dot_work(x, y, ri, ci),
            rs(v)
        );
        let expl = super::join(&rule, ": ", &L10n::same(line + "."));
        let mut mistakes = Vec::new();
        if let Some(m) = mat_mul(y, x) {
            if let Some(w) = m.get(ri).and_then(|r| r.get(ci)) {
                mistakes.push(*w);
            }
        }
        if !rect {
            mistakes.push(eval::mul(x[ri][ci], y[ri][ci]).unwrap_or(v));
            if let Some(w) = mat_mul(x, &transpose(y)) {
                mistakes.push(w[ri][ci]);
            }
        }
        if let Some(w) = res.get(ci).and_then(|r| r.get(ri)) {
            mistakes.push(*w);
        }
        return num_q(
            rng,
            choice,
            Input::Integer,
            entry_prompt(ri + 1, ci + 1),
            format!(
                "{} → ({et}){} = ?",
                defs(&a, Some(&b)),
                subscript(ri + 1, ci + 1)
            ),
            v,
            &mistakes,
            expl,
        );
    }
    let rows_w: Vec<String> = (0..res.len())
        .map(|i| {
            let cells: Vec<String> = (0..res[0].len()).map(|j| dot_work(x, y, i, j)).collect();
            format!("[{}]", cells.join(", "))
        })
        .collect();
    let line = format!("{et} = [{}] = {}", rows_w.join(", "), mat_text(&res));
    let expl = super::join(&rule, ": ", &L10n::same(line + "."));
    let expr = format!("{} → {et} = ?", defs(&a, Some(&b)));
    if choice {
        let mut cands: Vec<Mx> = Vec::new();
        if let Some(m) = mat_mul(y, x) {
            if m.len() == res.len() && m[0].len() == res[0].len() {
                cands.push(m);
            }
        }
        if !rect {
            cands.extend(
                (0..2)
                    .map(|i| {
                        (0..2)
                            .map(|j| eval::mul(x[i][j], y[i][j]))
                            .collect::<Option<Vec<_>>>()
                    })
                    .collect::<Option<Vec<_>>>(),
            );
            cands.extend(mat_mul(x, &transpose(y)));
        }
        cands.push(transpose(&res));
        cands.extend(extra_mats(&res));
        let ans = mat_text(&res);
        let texts: Vec<String> = cands.iter().map(mat_text).collect();
        let choices = ranked_choices(rng, &ans, texts);
        return choice_q(matrix_prompt(), expr, choices, ans, Some(expl));
    }
    matrix_q(matrix_prompt(), expr, &res, expl)
}

// ------------------------------------------------------------------ determinants & systems

fn det2_work(m: &Mx) -> String {
    let v = |i: usize, j: usize| int_of(m[i][j]);
    format!(
        "{} × {} − {} × {}",
        n(v(0, 0)),
        par(v(1, 1)),
        par(v(0, 1)),
        par(v(1, 0))
    )
}

fn det_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, big: bool) -> Question {
    let a = if big {
        loop {
            let a = rand_mat(rng, 3, 3, 4);
            let d = det(&a).map(int_of).unwrap_or(0);
            let m = minors(&a).unwrap_or([qi(0); 3]);
            if d != 0 && m.iter().all(|x| x.num != 0) {
                break a;
            }
        }
    } else {
        loop {
            let a = rand_mat(rng, 2, 2, 7);
            if det(&a).is_some_and(|d| d.num != 0) {
                break a;
            }
        }
    };
    let d = det(&a).unwrap_or(qi(0));
    let mut mistakes = vec![eval::neg(d)];
    let expl = if big {
        let m = minors(&a).unwrap_or([qi(0); 3]);
        let sub = |c1: usize, c2: usize| -> Mx {
            vec![vec![a[1][c1], a[1][c2]], vec![a[2][c1], a[2][c2]]]
        };
        let ms = [sub(1, 2), sub(0, 2), sub(0, 1)];
        let lines: Vec<String> = ms
            .iter()
            .enumerate()
            .map(|(k, s)| format!("M{} = {} = {}", subscript(1, k + 1), det2_work(s), rs(m[k])))
            .collect();
        let v = |j: usize| int_of(a[0][j]);
        let fin = format!(
            "det(A) = {} × {} − {} × {} + {} × {} = {}",
            n(v(0)),
            par(int_of(m[0])),
            par(v(1)),
            par(int_of(m[1])),
            par(v(2)),
            par(int_of(m[2])),
            rs(d)
        );
        let all = eval::add(
            eval::add(
                eval::mul(a[0][0], m[0]).unwrap_or(d),
                eval::mul(a[0][1], m[1]).unwrap_or(d),
            )
            .unwrap_or(d),
            eval::mul(a[0][2], m[2]).unwrap_or(d),
        )
        .unwrap_or(d);
        mistakes.push(all);
        let steps = format!("{}; {fin}", lines.join("; "));
        l5!(
            "Expand along the first row with signs +, −, +: {steps}.",
            "Desarrolla por la primera fila con signos +, −, +: {steps}.",
            "Garatu lehen errenkadatik +, −, + zeinuekin: {steps}.",
            "Desenvolupa per la primera fila amb signes +, −, +: {steps}.",
            "Desenvolve pola primeira fila con signos +, −, +: {steps}.",
        )
    } else {
        mistakes.push(
            eval::add(
                eval::mul(a[0][0], a[1][1]).unwrap_or(d),
                eval::mul(a[0][1], a[1][0]).unwrap_or(d),
            )
            .unwrap_or(d),
        );
        let w = det2_work(&a);
        let ds = rs(d);
        l5!(
            "det [[a, b], [c, d]] = a × d − b × c: det(A) = {w} = {ds}.",
            "det [[a, b], [c, d]] = a × d − b × c: det(A) = {w} = {ds}.",
            "det [[a, b], [c, d]] = a × d − b × c: det(A) = {w} = {ds}.",
            "det [[a, b], [c, d]] = a × d − b × c: det(A) = {w} = {ds}.",
            "det [[a, b], [c, d]] = a × d − b × c: det(A) = {w} = {ds}.",
        )
    };
    num_q(
        rng,
        choice,
        Input::Integer,
        tr(
            "Work out the determinant.",
            "Calcula el determinante.",
            "Kalkulatu determinantea.",
            "Calcula el determinant.",
            "Calcula o determinante.",
        ),
        format!("A = {} → det(A) = ?", mat_text(&a)),
        d,
        &mistakes,
        expl,
    )
}

fn singular_q<R: Rng + ?Sized>(rng: &mut R, choice: bool) -> Question {
    let (b, c, d) = loop {
        let (b, c, d) = (nz(rng, 1, 9), nz(rng, 1, 9), nz(rng, 1, 9));
        if (b * c) % d == 0 && (b * c / d).abs() <= 20 && d.abs() != 1 {
            break (b, c, d);
        }
    };
    let k = b * c / d;
    let expl = {
        let (bs, cs, ds, ks) = (par(b), par(c), par(d), n(k));
        let bc = n(b * c);
        l5!(
            "A is not invertible when det(A) = 0: k × {ds} − {bs} × {cs} = 0, so k = {bc} ÷ {ds} = {ks}.",
            "A no es invertible cuando det(A) = 0: k × {ds} − {bs} × {cs} = 0, así que k = {bc} ÷ {ds} = {ks}.",
            "A ez da alderanzgarria det(A) = 0 denean: k × {ds} − {bs} × {cs} = 0; beraz, k = {bc} ÷ {ds} = {ks}.",
            "A no és invertible quan det(A) = 0: k × {ds} − {bs} × {cs} = 0, així que k = {bc} ÷ {ds} = {ks}.",
            "A non é invertible cando det(A) = 0: k × {ds} − {bs} × {cs} = 0, así que k = {bc} ÷ {ds} = {ks}.",
        )
    };
    num_q(
        rng,
        choice,
        Input::Integer,
        tr(
            "For which value of k is A not invertible (det(A) = 0)?",
            "¿Para qué valor de k la matriz A no es invertible (det(A) = 0)?",
            "k-ren zein baliotarako ez da A alderanzgarria (det(A) = 0)?",
            "Per a quin valor de k la matriu A no és invertible (det(A) = 0)?",
            "Para que valor de k a matriz A non é invertible (det(A) = 0)?",
        ),
        format!("A = [[k, {}], [{}, {}]] → k = ?", n(b), n(c), n(d)),
        qi(k),
        &[qi(-k)],
        expl,
    )
}

fn inverse_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, whole: bool) -> Question {
    let a = loop {
        let a = rand_mat(rng, 2, 2, 7);
        let d = det(&a).map(int_of).unwrap_or(0);
        if d != 0 && d.abs() != 1 && a[0][0] != a[1][1] {
            break a;
        }
    };
    let d = det(&a).unwrap_or(qi(1));
    let inv = inverse(&a).unwrap_or_default();
    let v = |i: usize, j: usize| int_of(a[i][j]);
    let adj = format!(
        "[[{}, {}], [{}, {}]]",
        n(v(1, 1)),
        n(-v(0, 1)),
        n(-v(1, 0)),
        n(v(0, 0))
    );
    let (w, ds, it) = (det2_work(&a), rs(d), mat_text(&inv));
    let dp = par(int_of(d));
    let expl = l5!(
        "det(A) = {w} = {ds}; swap a and d, change the signs of b and c and divide by det(A): A⁻¹ = 1/{dp} × {adj} = {it}.",
        "det(A) = {w} = {ds}; intercambia a y d, cambia el signo de b y c y divide entre det(A): A⁻¹ = 1/{dp} × {adj} = {it}.",
        "det(A) = {w} = {ds}; trukatu a eta d, aldatu b eta c-ren zeinua eta zatitu det(A)-z: A⁻¹ = 1/{dp} × {adj} = {it}.",
        "det(A) = {w} = {ds}; intercanvia a i d, canvia el signe de b i c i divideix per det(A): A⁻¹ = 1/{dp} × {adj} = {it}.",
        "det(A) = {w} = {ds}; intercambia a e d, cambia o signo de b e c e divide entre det(A): A⁻¹ = 1/{dp} × {adj} = {it}.",
    );
    let defs = format!("A = {}", mat_text(&a));
    if whole {
        return matrix_q(
            tr(
                "Work out the inverse matrix.",
                "Calcula la matriz inversa.",
                "Kalkulatu alderantzizko matrizea.",
                "Calcula la matriu inversa.",
                "Calcula a matriz inversa.",
            ),
            format!("{defs} → A⁻¹ = ?"),
            &inv,
            expl,
        );
    }
    let (ri, ci) = (rng.gen_range(0..2), rng.gen_range(0..2));
    let (r, c) = (ri + 1, ci + 1);
    let inv_d = eval::div(qi(1), d).unwrap_or(qi(1));
    let raw = [[a[1][1], eval::neg(a[0][1])], [eval::neg(a[1][0]), a[0][0]]];
    let no_swap = [[a[0][0], raw[0][1]], [raw[1][0], a[1][1]]];
    let no_sign = [[raw[0][0], a[0][1]], [a[1][0], raw[1][1]]];
    let mistakes = [
        raw[ri][ci],
        eval::mul(no_swap[ri][ci], inv_d).unwrap_or(inv_d),
        eval::mul(no_sign[ri][ci], inv_d).unwrap_or(inv_d),
        inv[ci][ri],
    ];
    num_q(
        rng,
        choice,
        Input::Fraction,
        l5!(
            "Work out the entry in row {r}, column {c} of the inverse matrix.",
            "Calcula la entrada de la fila {r}, columna {c} de la matriz inversa.",
            "Kalkulatu alderantzizko matrizearen {r}. errenkadako eta {c}. zutabeko elementua.",
            "Calcula l’element de la fila {r}, columna {c} de la matriu inversa.",
            "Calcula o elemento da fila {r}, columna {c} da matriz inversa.",
        ),
        format!("{defs} → (A⁻¹){} = ?", subscript(ri + 1, ci + 1)),
        inv[ri][ci],
        &mistakes,
        expl,
    )
}

/// `2x + y`, `−x − 3y`.
fn lhs(a: i64, b: i64) -> String {
    let x = match a {
        1 => "x".to_string(),
        -1 => "−x".to_string(),
        a => format!("{}x", n(a)),
    };
    let y = match b.abs() {
        1 => "y".to_string(),
        k => format!("{k}y"),
    };
    let sign = if b < 0 { "−" } else { "+" };
    format!("{x} {sign} {y}")
}

fn system_q<R: Rng + ?Sized>(rng: &mut R, choice: bool, t: usize) -> Question {
    let (eq, x, y) = loop {
        let (a1, b1, a2, b2) = (nz(rng, 1, 5), nz(rng, 1, 5), nz(rng, 1, 5), nz(rng, 1, 5));
        let d = a1 * b2 - b1 * a2;
        if d == 0 {
            continue;
        }
        let (c1, c2) = if t < 2 {
            let (x, y) = (nz(rng, 1, 5), nz(rng, 1, 5));
            (a1 * x + b1 * y, a2 * x + b2 * y)
        } else {
            (nz(rng, 1, 12), nz(rng, 1, 12))
        };
        if c1 == 0 || c2 == 0 {
            continue;
        }
        let dx = c1 * b2 - b1 * c2;
        let dy = a1 * c2 - c1 * a2;
        if dx == 0 || dy == 0 || dx == dy {
            continue;
        }
        let (x, y) = (eval::div(qi(dx), qi(d)), eval::div(qi(dy), qi(d)));
        if let (Some(x), Some(y)) = (x, y) {
            if x != y && (t == 2 || (x.den == 1 && y.den == 1)) {
                break ([[a1, b1, c1], [a2, b2, c2]], x, y);
            }
        }
    };
    let ask_x = rng.gen_bool(0.5);
    let [[a1, b1, c1], [a2, b2, c2]] = eq;
    let d = a1 * b2 - b1 * a2;
    let dx = c1 * b2 - b1 * c2;
    let dy = a1 * c2 - c1 * a2;
    let (v, dv, right, other) = if ask_x {
        ("x", dx, x, y)
    } else {
        ("y", dy, y, x)
    };
    let dwork = format!("{} × {} − {} × {}", n(a1), par(b2), par(b1), par(a2));
    let vwork = if ask_x {
        format!("{} × {} − {} × {}", n(c1), par(b2), par(b1), par(c2))
    } else {
        format!("{} × {} − {} × {}", n(a1), par(c2), par(c1), par(a2))
    };
    let (dn, dvn, rv) = (n(d), n(dv), rs(right));
    let dp = par(d);
    let expl = l5!(
        "Cramer’s rule: D = {dwork} = {dn}, D{v} = {vwork} = {dvn}, {v} = D{v} ÷ D = {dvn} ÷ {dp} = {rv}.",
        "Regla de Cramer: D = {dwork} = {dn}, D{v} = {vwork} = {dvn}, {v} = D{v} ÷ D = {dvn} ÷ {dp} = {rv}.",
        "Cramerren erregela: D = {dwork} = {dn}, D{v} = {vwork} = {dvn}, {v} = D{v} ÷ D = {dvn} ÷ {dp} = {rv}.",
        "Regla de Cramer: D = {dwork} = {dn}, D{v} = {vwork} = {dvn}, {v} = D{v} ÷ D = {dvn} ÷ {dp} = {rv}.",
        "Regra de Cramer: D = {dwork} = {dn}, D{v} = {vwork} = {dvn}, {v} = D{v} ÷ D = {dvn} ÷ {dp} = {rv}.",
    );
    let mistakes = [
        other,
        eval::div(qi(d), qi(dv)).unwrap_or(right),
        eval::neg(right),
    ];
    num_q(
        rng,
        choice,
        Input::Fraction,
        tr(
            "Solve the system with Cramer’s rule (or the inverse matrix).",
            "Resuelve el sistema con la regla de Cramer (o con la matriz inversa).",
            "Ebatzi sistema Cramerren erregelarekin (edo alderantzizko matrizearekin).",
            "Resol el sistema amb la regla de Cramer (o amb la matriu inversa).",
            "Resolve o sistema coa regra de Cramer (ou coa matriz inversa).",
        ),
        format!(
            "{} = {}, {} = {} → {v} = ?",
            lhs(a1, b1),
            n(c1),
            lhs(a2, b2),
            n(c2)
        ),
        right,
        &mistakes,
        expl,
    )
}

pub fn determinants_systems<R: Rng + ?Sized>(rng: &mut R, i: usize, n_q: usize) -> Question {
    let t = tier(i, n_q);
    let choice = wants_choice(i);
    match (t, rng.gen_range(0..3)) {
        (0, 2) => singular_q(rng, choice),
        (0, _) => det_q(rng, choice, false),
        (1, 0) => inverse_q(rng, choice, false),
        (1, 1) => system_q(rng, choice, 1),
        (1, _) => singular_q(rng, choice),
        (_, 0) => det_q(rng, choice, true),
        (_, 1) if !choice => inverse_q(rng, false, true),
        (_, 1) => inverse_q(rng, true, false),
        _ => system_q(rng, choice, 2),
    }
}
