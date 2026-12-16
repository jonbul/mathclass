//! Badges: server-side catalogue, pure award/progress rules and DB award + startup backfill.
//!
//! Badges are derived from a user's [`Facts`] (sessions, streaks, stars, worlds, level), so the
//! same code path awards them when a session finishes and when existing users are backfilled.
//! Inserts use `ON CONFLICT DO NOTHING`: awarding is idempotent and badges are never revoked.

use crate::{curriculum::WORLDS, game, generators::QUESTIONS_PER_SESSION, l10n::L10n};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

/// What a badge measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Finished sessions with at least one answer.
    Sessions,
    /// Most correct answers in one session (a perfect session counts as the full target).
    BestCorrect,
    /// Streak in days: best ever for awarding, current one for progress.
    Streak,
    /// Sum of the best stars of every skill.
    Stars,
    /// Skills with >= 2 stars (the unlock threshold) in world `n` (index in curriculum order).
    WorldComplete(usize),
    /// Skills with 3 stars in world `n`.
    WorldMastered(usize),
    /// Level from total XP.
    Level,
    /// World skip exams passed (worlds unlocked by exam).
    ExamsPassed,
    /// Finished duels the user played in.
    DuelsPlayed,
    /// Duels won (forfeit wins included).
    DuelWins,
    /// Daily-challenge streak in Madrid days: best ever for awarding, current for progress.
    DailyStreak,
    /// Distinct "Fix my mistakes" topics fixed (cycle 16).
    MistakesFixed,
    /// Class assignments done (cycle 33).
    AssignmentsDone,
}

#[derive(Debug)]
pub struct BadgeDef {
    pub key: String,
    pub icon: &'static str,
    pub category: &'static str,
    pub title: L10n,
    pub description: L10n,
    pub metric: Metric,
    pub target: i64,
}

/// Everything the badge rules look at for one user.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub sessions_played: i64,
    pub best_correct: i64,
    pub perfect_sessions: i64,
    pub best_streak: i64,
    pub current_streak: i64,
    pub stars_total: i64,
    pub level: i64,
    /// Per world in curriculum order (same indexes as `WORLDS`).
    /// Skills with >= 2 stars per world (`world_complete_<n>`).
    pub world_complete: Vec<i64>,
    pub world_mastered: Vec<i64>,
    /// Worlds unlocked by a passed skip exam.
    pub exams_passed: i64,
    /// Finished duels the user played in (`first_duel`).
    pub duels_played: i64,
    /// Duels won (`duel_wins_<n>`).
    pub duel_wins: i64,
    /// Longest daily-challenge streak ever (`daily_<n>`).
    pub daily_best_streak: i64,
    /// Current daily-challenge streak (progress of `daily_<n>`).
    pub daily_current_streak: i64,
    /// Distinct mistake topics fixed (`mistakes_fixed_10`).
    pub mistakes_fixed: i64,
    /// Class assignments done in the user's current classes (`homework_hero`).
    pub assignments_done: i64,
}

impl Facts {
    /// Value compared with the target to decide whether the badge is earned.
    fn earned_value(&self, m: Metric, target: i64) -> i64 {
        match m {
            Metric::Sessions => self.sessions_played,
            Metric::BestCorrect => {
                if self.perfect_sessions > 0 {
                    target
                } else {
                    self.best_correct.min(target - 1)
                }
            }
            Metric::Streak => self.best_streak.max(self.current_streak),
            Metric::Stars => self.stars_total,
            Metric::WorldComplete(i) => self.world_complete.get(i).copied().unwrap_or(0),
            Metric::WorldMastered(i) => self.world_mastered.get(i).copied().unwrap_or(0),
            Metric::Level => self.level,
            Metric::ExamsPassed => self.exams_passed,
            Metric::DuelsPlayed => self.duels_played,
            Metric::DuelWins => self.duel_wins,
            Metric::DailyStreak => self.daily_best_streak.max(self.daily_current_streak),
            Metric::MistakesFixed => self.mistakes_fixed,
            Metric::AssignmentsDone => self.assignments_done,
        }
    }

    /// Value shown as `progress.current` for a locked badge.
    fn progress_value(&self, m: Metric, target: i64) -> i64 {
        match m {
            Metric::Streak => self.current_streak,
            Metric::DailyStreak => self.daily_current_streak,
            _ => self.earned_value(m, target),
        }
    }
}

impl BadgeDef {
    pub fn is_earned(&self, f: &Facts) -> bool {
        self.target > 0 && f.earned_value(self.metric, self.target) >= self.target
    }

    /// `{current, target}` for a locked badge (`0 <= current < target`).
    pub fn progress(&self, f: &Facts) -> Progress {
        let cur = f.progress_value(self.metric, self.target);
        Progress {
            current: cur.clamp(0, (self.target - 1).max(0)),
            target: self.target,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub current: i64,
    pub target: i64,
}

/// API representation (`Badge` in docs/API.md).
#[derive(Debug, Clone, Serialize)]
pub struct BadgeOut {
    pub key: String,
    pub icon: &'static str,
    pub title: L10n,
    pub description: L10n,
    pub category: &'static str,
    pub earned_at: Option<String>,
    pub progress: Option<Progress>,
}

fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

impl BadgeOut {
    pub fn new(def: &BadgeDef, earned_at: Option<DateTime<Utc>>, facts: &Facts) -> Self {
        Self {
            key: def.key.clone(),
            icon: def.icon,
            title: def.title.clone(),
            description: def.description.clone(),
            category: def.category,
            earned_at: earned_at.map(rfc3339),
            progress: match earned_at {
                Some(_) => None,
                None => Some(def.progress(facts)),
            },
        }
    }
}

/// The whole catalogue for a user: earned badges carry their date, locked ones their progress.
pub fn badge_list(facts: &Facts, earned: &HashMap<String, DateTime<Utc>>) -> Vec<BadgeOut> {
    catalogue()
        .iter()
        .map(|d| BadgeOut::new(d, earned.get(&d.key).copied(), facts))
        .collect()
}

/// Badges the facts deserve that are not in `already` (catalogue order).
pub fn missing_badges(facts: &Facts, already: &HashSet<String>) -> Vec<&'static BadgeDef> {
    catalogue()
        .iter()
        .filter(|d| d.is_earned(facts) && !already.contains(&d.key))
        .collect()
}

/// Length of the longest run of consecutive days (`dates` sorted ascending, may repeat).
pub fn longest_run(dates: &[NaiveDate]) -> i64 {
    let (mut best, mut run) = (0i64, 0i64);
    let mut prev: Option<NaiveDate> = None;
    for &d in dates {
        run = match prev {
            Some(p) if p == d => run,
            Some(p) if p.succ_opt() == Some(d) => run + 1,
            _ => 1,
        };
        best = best.max(run);
        prev = Some(d);
    }
    best
}

// ------------------------------------------------------------------ catalogue

fn t(en: String, es: String, eu: String, ca: String, gl: String) -> L10n {
    L10n::new(en, es, eu, ca, gl)
}

fn def(
    key: impl Into<String>,
    icon: &'static str,
    category: &'static str,
    metric: Metric,
    target: i64,
    title: L10n,
    description: L10n,
) -> BadgeDef {
    BadgeDef {
        key: key.into(),
        icon,
        category,
        title,
        description,
        metric,
        target,
    }
}

fn build_catalogue() -> Vec<BadgeDef> {
    let mut v = vec![
        def(
            "first_session",
            "play",
            "sessions",
            Metric::Sessions,
            1,
            L10n::new(
                "First steps",
                "Primeros pasos",
                "Lehen urratsak",
                "Primers passos",
                "Primeiros pasos",
            ),
            L10n::new(
                "Finish your first practice session.",
                "Termina tu primera sesión de práctica.",
                "Amaitu zure lehen praktika-saioa.",
                "Acaba la teva primera sessió de pràctica.",
                "Remata a túa primeira sesión de práctica.",
            ),
        ),
        def(
            "perfect_session",
            "target",
            "sessions",
            Metric::BestCorrect,
            QUESTIONS_PER_SESSION as i64,
            L10n::new(
                "Perfect!",
                "¡Perfecto!",
                "Bikain!",
                "Perfecte!",
                "Perfecto!",
            ),
            L10n::new(
                "Get every question in a session right (10/10).",
                "Acierta todas las preguntas de una sesión (10/10).",
                "Asmatu saio bateko galdera guztiak (10/10).",
                "Encerta totes les preguntes d’una sessió (10/10).",
                "Acerta todas as preguntas dunha sesión (10/10).",
            ),
        ),
    ];
    for n in [10i64, 50, 200] {
        v.push(def(
            format!("sessions_{n}"),
            "sessions",
            "sessions",
            Metric::Sessions,
            n,
            t(
                format!("{n} sessions"),
                format!("{n} sesiones"),
                format!("{n} saio"),
                format!("{n} sessions"),
                format!("{n} sesións"),
            ),
            t(
                format!("Finish {n} practice sessions."),
                format!("Termina {n} sesiones de práctica."),
                format!("Amaitu {n} praktika-saio."),
                format!("Acaba {n} sessions de pràctica."),
                format!("Remata {n} sesións de práctica."),
            ),
        ));
    }
    for n in [3i64, 7, 30] {
        v.push(def(
            format!("streak_{n}"),
            "flame",
            "streak",
            Metric::Streak,
            n,
            t(
                format!("{n}-day streak"),
                format!("Racha de {n} días"),
                format!("{n} eguneko bolada"),
                format!("Ratxa de {n} dies"),
                format!("Racha de {n} días"),
            ),
            t(
                format!("Practise {n} days in a row."),
                format!("Practica {n} días seguidos."),
                format!("Egin praktika {n} egunez jarraian."),
                format!("Practica {n} dies seguits."),
                format!("Practica {n} días seguidos."),
            ),
        ));
    }
    for n in [10i64, 50, 100] {
        v.push(def(
            format!("stars_{n}"),
            "star",
            "stars",
            Metric::Stars,
            n,
            t(
                format!("{n} stars"),
                format!("{n} estrellas"),
                format!("{n} izar"),
                format!("{n} estrelles"),
                format!("{n} estrelas"),
            ),
            t(
                format!("Collect {n} stars in total."),
                format!("Consigue {n} estrellas en total."),
                format!("Lortu {n} izar guztira."),
                format!("Aconsegueix {n} estrelles en total."),
                format!("Consegue {n} estrelas en total."),
            ),
        ));
    }
    for (i, w) in WORLDS.iter().enumerate() {
        let n = i + 1;
        let [en, es, eu, ca, gl] = w.title;
        v.push(def(
            format!("world_complete_{n}"),
            "globe",
            "worlds",
            Metric::WorldComplete(i),
            w.skills.len() as i64,
            t(
                format!("World {n} complete"),
                format!("Mundo {n} completado"),
                format!("{n}. mundua osatuta"),
                format!("Món {n} completat"),
                format!("Mundo {n} completado"),
            ),
            t(
                format!("Get at least 2 stars on every skill of “{en}”."),
                format!("Consigue al menos 2 estrellas en todas las habilidades de «{es}»."),
                format!("Lortu gutxienez 2 izar «{eu}» munduko trebetasun guztietan."),
                format!(
                    "Aconsegueix almenys 2 estrelles en totes les habilitats {}.",
                    de_ca(ca)
                ),
                format!("Consegue polo menos 2 estrelas en todas as habilidades de «{gl}»."),
            ),
        ));
    }
    for (i, w) in WORLDS.iter().enumerate() {
        let n = i + 1;
        let [en, es, eu, ca, gl] = w.title;
        v.push(def(
            format!("mastery_world_{n}"),
            "crown",
            "mastery",
            Metric::WorldMastered(i),
            w.skills.len() as i64,
            t(
                format!("World {n} mastered"),
                format!("Mundo {n} dominado"),
                format!("{n}. mundua menderatuta"),
                format!("Món {n} dominat"),
                format!("Mundo {n} dominado"),
            ),
            t(
                format!("Get 3 stars on every skill of “{en}”."),
                format!("Consigue 3 estrellas en todas las habilidades de «{es}»."),
                format!("Lortu 3 izar «{eu}» munduko trebetasun guztietan."),
                format!(
                    "Aconsegueix 3 estrelles en totes les habilitats {}.",
                    de_ca(ca)
                ),
                format!("Consegue 3 estrelas en todas as habilidades de «{gl}»."),
            ),
        ));
    }
    for n in [5i64, 10, 20] {
        v.push(def(
            format!("level_{n}"),
            "level",
            "level",
            Metric::Level,
            n,
            t(
                format!("Level {n}"),
                format!("Nivel {n}"),
                format!("{n}. maila"),
                format!("Nivell {n}"),
                format!("Nivel {n}"),
            ),
            t(
                format!("Reach level {n}."),
                format!("Alcanza el nivel {n}."),
                format!("Iritsi {n}. mailara."),
                format!("Arriba al nivell {n}."),
                format!("Chega ao nivel {n}."),
            ),
        ));
    }
    v.push(def(
        "exam_passed",
        "shortcut",
        "exams",
        Metric::ExamsPassed,
        1,
        L10n::new(
            "Shortcut!",
            "¡Atajo!",
            "Lasterbidea!",
            "Drecera!",
            "Atallo!",
        ),
        L10n::new(
            "Pass a world exam with a perfect score (12/12).",
            "Aprueba el examen de un mundo con nota perfecta (12/12).",
            "Gainditu mundu baten azterketa nota perfektuarekin (12/12).",
            "Aprova l’examen d’un món amb una nota perfecta (12/12).",
            "Aproba o exame dun mundo cunha nota perfecta (12/12).",
        ),
    ));
    v.push(def(
        "first_duel",
        "duel",
        "duels",
        Metric::DuelsPlayed,
        1,
        L10n::new(
            "Challenger",
            "Retador",
            "Erronkalaria",
            "Desafiador",
            "Retador",
        ),
        L10n::new(
            "Play your first duel against a friend to the end.",
            "Juega tu primer duelo contra un amigo hasta el final.",
            "Jokatu zure lehen dueloa lagun baten aurka amaiera arte.",
            "Juga el teu primer duel contra un amic fins al final.",
            "Xoga o teu primeiro duelo contra un amigo ata o final.",
        ),
    ));
    for (n, en, es, eu, ca, gl) in [
        (
            5i64,
            "Duelist",
            "Duelista",
            "Duelaria",
            "Duel·lista",
            "Duelista",
        ),
        (25, "Champion", "Campeón", "Txapelduna", "Campió", "Campión"),
    ] {
        v.push(def(
            format!("duel_wins_{n}"),
            "trophy",
            "duels",
            Metric::DuelWins,
            n,
            L10n::new(en, es, eu, ca, gl),
            t(
                format!("Win {n} duels against your friends."),
                format!("Gana {n} duelos contra tus amigos."),
                format!("Irabazi {n} duelo zure lagunen aurka."),
                format!("Guanya {n} duels contra els teus amics."),
                format!("Gaña {n} duelos contra os teus amigos."),
            ),
        ));
    }
    for (n, en, es, eu, ca, gl) in [
        (
            3i64,
            "On a roll",
            "¡En racha!",
            "Bolada onean",
            "En ratxa",
            "En racha",
        ),
        (
            7,
            "Week warrior",
            "Guerrero de la semana",
            "Asteko gudaria",
            "Guerrer de la setmana",
            "Guerreiro da semana",
        ),
        (
            30,
            "Monthly master",
            "Maestro del mes",
            "Hilabeteko maisua",
            "Mestre del mes",
            "Mestre do mes",
        ),
    ] {
        v.push(def(
            format!("daily_{n}"),
            "calendar",
            "daily",
            Metric::DailyStreak,
            n,
            L10n::new(en, es, eu, ca, gl),
            t(
                format!("Complete the daily challenge {n} days in a row."),
                format!("Completa el reto diario {n} días seguidos."),
                format!("Osatu eguneko erronka {n} egunez jarraian."),
                format!("Completa el repte diari {n} dies seguits."),
                format!("Completa o reto diario {n} días seguidos."),
            ),
        ));
    }
    v.push(def(
        "mistakes_fixed_10",
        "bug",
        "mistakes",
        Metric::MistakesFixed,
        10,
        L10n::new(
            "Bug fixer",
            "Cazaerrores",
            "Akats-ehiztaria",
            "Caçaerrors",
            "Cazaerros",
        ),
        L10n::new(
            "Fix 10 different kinds of mistakes in mistakes practice.",
            "Corrige 10 tipos de errores distintos practicando tus errores.",
            "Zuzendu 10 akats mota desberdin zure akatsak landuz.",
            "Corregeix 10 tipus d’errors diferents practicant els teus errors.",
            "Corrixe 10 tipos de erros distintos practicando os teus erros.",
        ),
    ));
    v.push(def(
        "homework_hero",
        "homework",
        "classroom",
        Metric::AssignmentsDone,
        10,
        L10n::new(
            "Homework hero",
            "Héroe de los deberes",
            "Etxeko lanen heroia",
            "Heroi dels deures",
            "Heroe dos deberes",
        ),
        L10n::new(
            "Complete 10 assignments from your classes.",
            "Completa 10 tareas de tus clases.",
            "Osatu zure klaseetako 10 zeregin.",
            "Completa 10 tasques de les teves classes.",
            "Completa 10 tarefas das túas clases.",
        ),
    ));
    v
}

static CATALOGUE: LazyLock<Vec<BadgeDef>> = LazyLock::new(build_catalogue);

/// All badges in display order.
pub fn catalogue() -> &'static [BadgeDef] {
    &CATALOGUE
}

/// Catalan "de «X»", elided before a vowel or h: "d’«Àlgebra I»".
fn de_ca(name: &str) -> String {
    let first = name
        .chars()
        .next()
        .map(|c| c.to_lowercase().next().unwrap_or(c));
    if first.is_some_and(|c| "aeiouhàáèéíïòóúü".contains(c)) {
        format!("d’«{name}»")
    } else {
        format!("de «{name}»")
    }
}

#[cfg(test)]
pub fn find(key: &str) -> Option<&'static BadgeDef> {
    catalogue().iter().find(|d| d.key == key)
}

// ------------------------------------------------------------------ DB

/// Counted (≥1 answer) finished practice sessions: count, best correct count, perfect (3-star)
/// count. "Fix my mistakes" sessions don't count for the session badges (cycle 16).
const SESSION_FACTS_SQL: &str = "SELECT COUNT(*),
            COALESCE(MAX(correct_count), 0)::BIGINT,
            COUNT(*) FILTER (WHERE stars = 3)
     FROM practice_sessions s
     WHERE s.user_id = $1 AND s.finished_at IS NOT NULL AND s.kind = 'practice'
       AND EXISTS (SELECT 1 FROM session_questions q
                   WHERE q.session_id = s.id AND q.user_answer IS NOT NULL)";

/// Distinct UTC days with a counted finished session (same day rule as the streak; mistakes
/// sessions count, they are practice).
const ACTIVE_DAYS_SQL: &str = "SELECT DISTINCT (s.finished_at AT TIME ZONE 'UTC')::date
     FROM practice_sessions s
     WHERE s.user_id = $1 AND s.finished_at IS NOT NULL
       AND EXISTS (SELECT 1 FROM session_questions q
                   WHERE q.session_id = s.id AND q.user_answer IS NOT NULL)
     ORDER BY 1";

const WORLD_FACTS_SQL: &str = "SELECT w.key,
            COUNT(*) FILTER (WHERE sp.stars >= 2),
            COUNT(*) FILTER (WHERE sp.stars >= 3)
     FROM skill_progress sp
     JOIN skills s ON s.id = sp.skill_id
     JOIN worlds w ON w.id = s.world_id
     WHERE sp.user_id = $1
     GROUP BY w.key";

/// Worlds unlocked by a passed skip exam (`exam_passed`).
const EXAMS_PASSED_SQL: &str = "SELECT COUNT(*) FROM world_unlocks WHERE user_id = $1";

/// Finished duels the user played in, and duels won (forfeit wins count).
const DUEL_FACTS_SQL: &str = "SELECT
       COUNT(*) FILTER (WHERE EXISTS (SELECT 1 FROM duel_plays p
                                      WHERE p.duel_id = d.id AND p.user_id = $1
                                        AND p.finished_at IS NOT NULL)),
       COUNT(*) FILTER (WHERE (d.result = 'challenger' AND d.challenger_id = $1)
                           OR (d.result = 'challenged' AND d.challenged_id = $1))
     FROM duels d
     WHERE d.status = 'finished' AND (d.challenger_id = $1 OR d.challenged_id = $1)";

/// Idempotent insert: existing (user, badge) rows are left untouched (date kept).
const AWARD_SQL: &str = "INSERT INTO user_badges (user_id, badge_key)
     SELECT $1, k FROM UNNEST($2::TEXT[]) AS k
     ON CONFLICT (user_id, badge_key) DO NOTHING
     RETURNING badge_key, earned_at";

/// XP history backfill from finished sessions; `session_id` is unique, so re-running adds nothing.
pub const XP_BACKFILL_SQL: &str = "INSERT INTO xp_events (user_id, amount, created_at, session_id)
     SELECT user_id, xp_gained, finished_at, id FROM practice_sessions
     WHERE finished_at IS NOT NULL AND xp_gained IS NOT NULL
     ON CONFLICT (session_id) DO NOTHING";

pub async fn load_facts(conn: &mut PgConnection, user_id: i64) -> Result<Facts, sqlx::Error> {
    let (xp, streak_stored, last_active, shields): (i64, i32, Option<NaiveDate>, i32) =
        sqlx::query_as(
            "SELECT xp, streak_days, last_active_date, streak_shields FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    let (sessions_played, best_correct, perfect_sessions): (i64, i64, i64) =
        sqlx::query_as(SESSION_FACTS_SQL)
            .bind(user_id)
            .fetch_one(&mut *conn)
            .await?;
    let days: Vec<NaiveDate> = sqlx::query_scalar(ACTIVE_DAYS_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    let stars_total: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(stars), 0)::BIGINT FROM skill_progress WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    let worlds: Vec<(String, i64, i64)> = sqlx::query_as(WORLD_FACTS_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    let exams_passed: i64 = sqlx::query_scalar(EXAMS_PASSED_SQL)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    let (duels_played, duel_wins): (i64, i64) = sqlx::query_as(DUEL_FACTS_SQL)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    let daily_days: Vec<NaiveDate> = sqlx::query_scalar(crate::daily::STREAK_DAYS_SQL)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    let mistakes_fixed: i64 = sqlx::query_scalar(crate::mistakes::FIXED_TOTAL_SQL)
        .bind(user_id)
        .fetch_one(&mut *conn)
        .await?;
    let now = Utc::now();
    let daily = crate::daily::streak(&daily_days, crate::daily::day_of(now));
    let world = |key: &str| worlds.iter().find(|w| w.0 == key);
    let today = now.date_naive();
    Ok(Facts {
        sessions_played,
        best_correct,
        perfect_sessions,
        best_streak: longest_run(&days).max(streak_stored as i64),
        current_streak: game::shielded_effective_streak(last_active, streak_stored, shields, today)
            as i64,
        stars_total,
        level: game::level_for_xp(xp),
        world_complete: WORLDS
            .iter()
            .map(|w| world(w.key).map_or(0, |r| r.1))
            .collect(),
        world_mastered: WORLDS
            .iter()
            .map(|w| world(w.key).map_or(0, |r| r.2))
            .collect(),
        exams_passed,
        duels_played,
        duel_wins,
        daily_best_streak: daily.best,
        daily_current_streak: daily.current,
        mistakes_fixed,
        assignments_done: crate::classroom::assignments_done(&mut *conn, user_id).await?,
    })
}

/// Earned badges of a user: key → date.
pub async fn load_earned(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<HashMap<String, DateTime<Utc>>, sqlx::Error> {
    let rows: Vec<(String, DateTime<Utc>)> =
        sqlx::query_as("SELECT badge_key, earned_at FROM user_badges WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&mut *conn)
            .await?;
    Ok(rows.into_iter().collect())
}

/// Award every badge the user deserves and doesn't have yet. Returns the newly inserted badges
/// (catalogue order) with their date. Safe to call repeatedly and concurrently.
pub async fn award(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<(&'static BadgeDef, DateTime<Utc>)>, sqlx::Error> {
    let facts = load_facts(conn, user_id).await?;
    let already: HashSet<String> = load_earned(conn, user_id).await?.into_keys().collect();
    let keys: Vec<String> = missing_badges(&facts, &already)
        .into_iter()
        .map(|d| d.key.clone())
        .collect();
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(String, DateTime<Utc>)> = sqlx::query_as(AWARD_SQL)
        .bind(user_id)
        .bind(&keys)
        .fetch_all(&mut *conn)
        .await?;
    let inserted: HashMap<String, DateTime<Utc>> = rows.into_iter().collect();
    Ok(catalogue()
        .iter()
        .filter_map(|d| inserted.get(&d.key).map(|at| (d, *at)))
        .collect())
}

/// Startup backfill: XP history from finished sessions, then badges already deserved by every
/// existing user. Idempotent; returns (xp events added, badges awarded).
pub async fn backfill(pool: &PgPool) -> Result<(u64, usize), sqlx::Error> {
    let events = sqlx::query(XP_BACKFILL_SQL)
        .execute(pool)
        .await?
        .rows_affected();
    let users: Vec<i64> = sqlx::query_scalar("SELECT id FROM users ORDER BY id")
        .fetch_all(pool)
        .await?;
    let mut badges = 0;
    for id in users {
        let mut tx = pool.begin().await?;
        badges += award(&mut tx, id).await?.len();
        tx.commit().await?;
    }
    Ok((events, badges))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn facts() -> Facts {
        Facts {
            level: 1,
            world_complete: vec![0; WORLDS.len()],
            world_mastered: vec![0; WORLDS.len()],
            ..Facts::default()
        }
    }

    fn earned_keys(f: &Facts) -> Vec<String> {
        missing_badges(f, &HashSet::new())
            .into_iter()
            .map(|d| d.key.clone())
            .collect()
    }

    /// Cycle 16: "Bug fixer" — 10 distinct mistake topics fixed.
    #[test]
    fn bug_fixer_badge() {
        let def = find("mistakes_fixed_10").unwrap();
        assert_eq!(
            (def.icon, def.category, def.target),
            ("bug", "mistakes", 10)
        );
        assert_eq!(def.title.en, "Bug fixer");
        assert_eq!(def.title.es, "Cazaerrores");
        let mut f = facts();
        f.mistakes_fixed = 9;
        assert!(!def.is_earned(&f));
        assert_eq!(
            def.progress(&f),
            Progress {
                current: 9,
                target: 10
            }
        );
        assert!(!earned_keys(&f).contains(&"mistakes_fixed_10".to_string()));
        f.mistakes_fixed = 10;
        assert!(def.is_earned(&f));
        assert!(earned_keys(&f).contains(&"mistakes_fixed_10".to_string()));
        // Appended after the daily badges (cycle 33 appended `homework_hero` after it).
        let keys: Vec<&str> = catalogue().iter().map(|d| d.key.as_str()).collect();
        assert_eq!(keys[keys.len() - 2], "mistakes_fixed_10");
        // Counted from distinct fixed topics.
        let sql = crate::mistakes::FIXED_TOTAL_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.contains("DISTINCT skill_id, code"), "{sql}");
    }

    /// Cycle 33: "Homework hero" — 10 class assignments done; last in the catalogue.
    #[test]
    fn homework_hero_badge() {
        let def = find("homework_hero").unwrap();
        assert_eq!(
            (def.icon, def.category, def.target),
            ("homework", "classroom", 10)
        );
        assert_eq!(def.title.en, "Homework hero");
        assert_eq!(def.title.ca, "Heroi dels deures");
        assert_eq!(catalogue().last().unwrap().key, "homework_hero");
        let mut f = facts();
        f.assignments_done = 9;
        assert!(!def.is_earned(&f));
        assert_eq!(
            def.progress(&f),
            Progress {
                current: 9,
                target: 10
            }
        );
        // Other facts never earn it.
        f.mistakes_fixed = 50;
        f.sessions_played = 500;
        assert!(!earned_keys(&f).contains(&"homework_hero".to_string()));
        f.assignments_done = 10;
        assert!(earned_keys(&f).contains(&"homework_hero".to_string()));
    }

    /// Cycle 16: mistakes sessions count for the streak (active days) but not for the session
    /// badges.
    #[test]
    fn mistakes_sessions_and_session_badges() {
        let s = SESSION_FACTS_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(s.contains("s.kind = 'practice'"), "{s}");
        assert!(!ACTIVE_DAYS_SQL.contains("kind"));
    }

    #[test]
    fn catalogue_shape() {
        let c = catalogue();
        let keys: Vec<&str> = c.iter().map(|d| d.key.as_str()).collect();
        for k in [
            "first_session",
            "perfect_session",
            "sessions_10",
            "sessions_50",
            "sessions_200",
            "streak_3",
            "streak_7",
            "streak_30",
            "stars_10",
            "stars_50",
            "stars_100",
            "world_complete_1",
            "world_complete_6",
            "mastery_world_1",
            "mastery_world_6",
            "level_5",
            "level_10",
            "level_20",
        ] {
            assert!(keys.contains(&k), "{k}");
        }
        assert_eq!(c.len(), 23 + 2 * WORLDS.len());
        let unique: HashSet<&str> = keys.iter().copied().collect();
        assert_eq!(unique.len(), keys.len());
        let icons = [
            "play", "target", "sessions", "flame", "star", "globe", "crown", "level", "shortcut",
            "duel", "trophy", "calendar", "bug", "homework",
        ];
        let cats = [
            "sessions",
            "streak",
            "stars",
            "worlds",
            "mastery",
            "level",
            "exams",
            "duels",
            "daily",
            "mistakes",
            "classroom",
        ];
        for d in c {
            assert!(icons.contains(&d.icon), "{}", d.key);
            assert!(cats.contains(&d.category), "{}", d.key);
            assert!(d.target > 0, "{}", d.key);
            for t in d.title.all().into_iter().chain(d.description.all()) {
                assert!(!t.trim().is_empty(), "{}", d.key);
                assert!(!t.contains('\''), "ASCII apostrophe in {t}");
                assert!(!t.contains('{'), "unfilled placeholder in {t}");
            }
            assert_ne!(d.title.ca, d.title.es, "{}", d.key);
            assert_ne!(d.description.ca, d.description.es, "{}", d.key);
        }
        assert!(find("streak_7").is_some());
        assert!(find("nope").is_none());
    }

    #[test]
    fn daily_badges_follow_the_daily_streak_only() {
        let keys: Vec<&str> = catalogue().iter().map(|d| d.key.as_str()).collect();
        // The daily badges, then (cycle 16) the mistakes badge.
        assert_eq!(
            &keys[keys.len() - 5..keys.len() - 2],
            ["daily_3", "daily_7", "daily_30"]
        );
        for (k, n, en) in [
            ("daily_3", 3, "On a roll"),
            ("daily_7", 7, "Week warrior"),
            ("daily_30", 30, "Monthly master"),
        ] {
            let b = find(k).unwrap();
            assert_eq!((b.icon, b.category, b.target), ("calendar", "daily", n));
            assert_eq!(b.metric, Metric::DailyStreak);
            assert_eq!(b.title.en, en);
            assert!(b.description.en.contains("daily challenge"), "{k}");
        }
        // Practice, exams and duels never give daily badges ...
        let mut f = facts();
        f.sessions_played = 300;
        f.best_streak = 40;
        f.current_streak = 40;
        f.exams_passed = 3;
        f.duel_wins = 30;
        f.duels_played = 30;
        assert!(!earned_keys(&f).iter().any(|k| k.starts_with("daily_")));
        // ... and the daily streak gives nothing else.
        let mut g = facts();
        g.daily_best_streak = 30;
        assert_eq!(
            earned_keys(&g),
            ["daily_3", "daily_7", "daily_30"].map(String::from)
        );
        // Best ever awards, the current streak is the progress.
        let mut h = facts();
        h.daily_best_streak = 7;
        h.daily_current_streak = 2;
        assert_eq!(earned_keys(&h), ["daily_3", "daily_7"].map(String::from));
        let d30 = find("daily_30").unwrap();
        assert_eq!(
            d30.progress(&h),
            Progress {
                current: 2,
                target: 30
            }
        );
        // A current streak counts too (before it is the best one stored).
        let mut i = facts();
        i.daily_current_streak = 3;
        assert_eq!(earned_keys(&i), ["daily_3".to_string()]);
        assert!(!find("daily_3").unwrap().is_earned(&facts()));
        // Badge facts read the completed days of the daily challenge.
        let sql = crate::daily::STREAK_DAYS_SQL;
        assert!(sql.contains("completed"), "{sql}");
    }

    #[test]
    fn exam_badge_is_one_off_and_needs_a_passed_exam() {
        let b = find("exam_passed").unwrap();
        assert_eq!((b.icon, b.category, b.target), ("shortcut", "exams", 1));
        assert_eq!(b.metric, Metric::ExamsPassed);
        assert_eq!(b.title.en, "Shortcut!");
        assert_eq!(b.title.es, "¡Atajo!");
        assert!(b.description.en.contains("12/12"));
        let mut f = facts();
        assert!(!earned_keys(&f).contains(&"exam_passed".to_string()));
        assert_eq!(
            b.progress(&f),
            Progress {
                current: 0,
                target: 1
            }
        );
        // A perfect practice session does not count as an exam ...
        f.perfect_sessions = 1;
        f.best_correct = 10;
        assert!(!earned_keys(&f).contains(&"exam_passed".to_string()));
        // ... and a passed exam gives no session/star/world badge by itself.
        let mut g = facts();
        g.exams_passed = 1;
        assert_eq!(earned_keys(&g), vec!["exam_passed".to_string()]);
        // Passing more exams does not award it again (already earned → not missing).
        g.exams_passed = 3;
        let already = HashSet::from(["exam_passed".to_string()]);
        assert!(missing_badges(&g, &already).is_empty());
        assert!(EXAMS_PASSED_SQL.contains("FROM world_unlocks WHERE user_id = $1"));
    }

    #[test]
    fn duel_badges() {
        let first = find("first_duel").unwrap();
        assert_eq!(
            (first.icon, first.category, first.target),
            ("duel", "duels", 1)
        );
        assert_eq!(first.title.en, "Challenger");
        let d5 = find("duel_wins_5").unwrap();
        assert_eq!((d5.icon, d5.category, d5.target), ("trophy", "duels", 5));
        assert_eq!(d5.title.en, "Duelist");
        let d25 = find("duel_wins_25").unwrap();
        assert_eq!((d25.target, d25.title.en.as_str()), (25, "Champion"));
        // Catalogue order: duel badges come right before the daily badges, in this order.
        let keys: Vec<&str> = catalogue().iter().map(|d| d.key.as_str()).collect();
        assert_eq!(
            &keys[keys.len() - 8..keys.len() - 5],
            ["first_duel", "duel_wins_5", "duel_wins_25"]
        );
        // Practice and exams never give duel badges ...
        let mut f = facts();
        f.sessions_played = 300;
        f.perfect_sessions = 5;
        f.exams_passed = 3;
        assert!(!earned_keys(&f).iter().any(|k| k.contains("duel")));
        // ... and duels never give practice badges.
        let mut g = facts();
        g.duels_played = 30;
        g.duel_wins = 25;
        assert_eq!(
            earned_keys(&g),
            ["first_duel", "duel_wins_5", "duel_wins_25"].map(String::from)
        );
        let mut h = facts();
        h.duels_played = 1;
        assert_eq!(earned_keys(&h), ["first_duel".to_string()]);
        h.duel_wins = 4;
        assert_eq!(
            d5.progress(&h),
            Progress {
                current: 4,
                target: 5
            }
        );
        h.duel_wins = 5;
        assert!(d5.is_earned(&h) && !d25.is_earned(&h));
        let sql = DUEL_FACTS_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sql.contains("d.status = 'finished'"), "{sql}");
        assert!(sql.contains("p.finished_at IS NOT NULL"), "{sql}");
        assert!(sql.contains("d.result = 'challenger' AND d.challenger_id = $1"));
    }

    #[test]
    fn world_badges_name_the_world_in_each_language() {
        let b = find("world_complete_1").unwrap();
        assert_eq!(b.target, WORLDS[0].skills.len() as i64);
        assert!(b.description.en.contains("“Numbers”"));
        assert!(b.description.es.contains("«Números»"));
        assert!(b.description.eu.contains("«Zenbakiak» munduko"));
        assert!(b.description.ca.contains("«Nombres»"));
        assert_eq!(de_ca("Àlgebra I"), "d’«Àlgebra I»");
        assert_eq!(de_ca("Geometria"), "de «Geometria»");
        assert!(b.description.gl.contains("«Números»"));
        assert_eq!(b.title.eu, "1. mundua osatuta");
        let m = find("mastery_world_6").unwrap();
        assert_eq!(m.metric, Metric::WorldMastered(5));
        assert_eq!(m.target, WORLDS[5].skills.len() as i64);
        assert_eq!(
            find("perfect_session")
                .unwrap()
                .description
                .ca
                .matches('’')
                .count(),
            1
        );
    }

    #[test]
    fn nothing_earned_for_a_new_user() {
        assert!(earned_keys(&facts()).is_empty());
        let list = badge_list(&facts(), &HashMap::new());
        assert_eq!(list.len(), catalogue().len());
        for b in &list {
            assert!(b.earned_at.is_none());
            let p = b.progress.unwrap();
            assert!(p.current < p.target);
        }
    }

    #[test]
    fn session_badges() {
        let mut f = facts();
        f.sessions_played = 1;
        f.best_correct = 7;
        assert_eq!(earned_keys(&f), ["first_session"]);
        let p = find("perfect_session").unwrap().progress(&f);
        assert_eq!(
            p,
            Progress {
                current: 7,
                target: 10
            }
        );
        // Best 10 correct but not a 3-star session can't happen; still capped below target.
        f.best_correct = 10;
        assert!(!find("perfect_session").unwrap().is_earned(&f));
        assert_eq!(find("perfect_session").unwrap().progress(&f).current, 9);
        f.perfect_sessions = 1;
        assert!(find("perfect_session").unwrap().is_earned(&f));
        f.sessions_played = 50;
        let k = earned_keys(&f);
        assert!(k.contains(&"sessions_10".into()) && k.contains(&"sessions_50".into()));
        assert!(!k.contains(&"sessions_200".into()));
        assert_eq!(
            find("sessions_200").unwrap().progress(&f),
            Progress {
                current: 50,
                target: 200
            }
        );
    }

    #[test]
    fn streak_badges_use_best_for_award_and_current_for_progress() {
        let mut f = facts();
        f.best_streak = 7;
        f.current_streak = 2;
        let k = earned_keys(&f);
        assert!(k.contains(&"streak_3".into()) && k.contains(&"streak_7".into()));
        assert!(!k.contains(&"streak_30".into()));
        assert_eq!(
            find("streak_30").unwrap().progress(&f),
            Progress {
                current: 2,
                target: 30
            }
        );
        // A current streak always counts even if the best wasn't recomputed.
        let mut g = facts();
        g.current_streak = 3;
        assert!(find("streak_3").unwrap().is_earned(&g));
    }

    #[test]
    fn star_level_and_world_badges() {
        let mut f = facts();
        f.stars_total = 50;
        f.level = 10;
        let k = earned_keys(&f);
        for want in ["stars_10", "stars_50", "level_5", "level_10"] {
            assert!(k.contains(&want.to_string()), "{want}");
        }
        assert!(!k.contains(&"stars_100".into()) && !k.contains(&"level_20".into()));

        let n1 = WORLDS[0].skills.len() as i64;
        f.world_complete[0] = n1 - 1;
        assert!(!find("world_complete_1").unwrap().is_earned(&f));
        assert_eq!(
            find("world_complete_1").unwrap().progress(&f),
            Progress {
                current: n1 - 1,
                target: n1
            }
        );
        f.world_complete[0] = n1;
        f.world_mastered[0] = n1 - 1;
        assert!(find("world_complete_1").unwrap().is_earned(&f));
        assert!(!find("mastery_world_1").unwrap().is_earned(&f));
        assert!(!find("world_complete_2").unwrap().is_earned(&f));
        f.world_mastered[0] = n1;
        assert!(find("mastery_world_1").unwrap().is_earned(&f));
        // The world rule counts skills with >= 2 stars (WORLD_FACTS_SQL) and says so.
        let w = WORLD_FACTS_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(w.contains("FILTER (WHERE sp.stars >= 2)"), "{w}");
        assert!(!w.contains("sp.stars >= 1"), "{w}");
        let b = find("world_complete_2").unwrap();
        assert!(b.description.en.contains("2 stars"));
        assert!(b.description.es.contains("2 estrellas"));
        assert!(b.description.eu.contains("2 izar"));
        assert!(b.description.ca.contains("2 estrelles"));
        assert!(b.description.gl.contains("2 estrelas"));
        // Missing world data (e.g. shorter vectors) never awards anything.
        let mut short = facts();
        short.world_complete.clear();
        assert!(!find("world_complete_3").unwrap().is_earned(&short));
    }

    #[test]
    fn award_is_idempotent() {
        let mut f = facts();
        f.sessions_played = 12;
        f.stars_total = 11;
        f.level = 5;
        let first: HashSet<String> = earned_keys(&f).into_iter().collect();
        assert_eq!(
            first,
            ["first_session", "sessions_10", "stars_10", "level_5"]
                .map(String::from)
                .into()
        );
        // Second run with the awarded badges stored: nothing new.
        assert!(missing_badges(&f, &first).is_empty());
        // Progress later: only the new badge.
        f.level = 10;
        let next: Vec<_> = missing_badges(&f, &first)
            .into_iter()
            .map(|d| d.key.as_str())
            .collect();
        assert_eq!(next, ["level_10"]);
        // Badges are never revoked: stored badges the facts no longer justify stay stored
        // (missing_badges only ever adds).
        let mut stored = first.clone();
        stored.insert("streak_30".into());
        assert!(missing_badges(&facts(), &stored).is_empty());
        let sql = AWARD_SQL.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(sql.contains("ON CONFLICT (user_id, badge_key) DO NOTHING"));
        let x = XP_BACKFILL_SQL
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(x.contains("ON CONFLICT (session_id) DO NOTHING"));
        assert!(x.contains("finished_at IS NOT NULL"));
    }

    #[test]
    fn badge_out_shapes() {
        let mut f = facts();
        f.sessions_played = 3;
        let at = DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let earned = HashMap::from([("first_session".to_string(), at)]);
        let list = badge_list(&f, &earned);
        let v = serde_json::to_value(&list[0]).unwrap();
        assert_eq!(v["key"], "first_session");
        assert_eq!(v["icon"], "play");
        assert_eq!(v["category"], "sessions");
        assert_eq!(v["earned_at"], "2026-12-01T10:00:00Z");
        assert!(v["progress"].is_null());
        assert_eq!(v["title"].as_object().unwrap().len(), 5);
        let s10 =
            serde_json::to_value(list.iter().find(|b| b.key == "sessions_10").unwrap()).unwrap();
        assert!(s10["earned_at"].is_null());
        assert_eq!(
            s10["progress"],
            serde_json::json!({"current": 3, "target": 10})
        );
    }

    #[test]
    fn longest_runs() {
        assert_eq!(longest_run(&[]), 0);
        assert_eq!(longest_run(&[d("2026-12-01")]), 1);
        let days = [
            d("2026-11-28"),
            d("2026-11-29"),
            d("2026-12-01"),
            d("2026-12-01"),
            d("2026-12-02"),
            d("2026-12-03"),
        ];
        assert_eq!(longest_run(&days), 3);
        // Across a month/year boundary.
        assert_eq!(
            longest_run(&[d("2025-12-30"), d("2025-12-31"), d("2026-01-01")]),
            3
        );
    }

    #[test]
    fn session_facts_ignore_empty_sessions() {
        for sql in [SESSION_FACTS_SQL, ACTIVE_DAYS_SQL] {
            let s = sql.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(s.contains("finished_at IS NOT NULL"), "{s}");
            assert!(s.contains("q.user_answer IS NOT NULL"), "{s}");
        }
        assert!(ACTIVE_DAYS_SQL.contains("AT TIME ZONE 'UTC'"));
    }
}
