//! Classroom mode (cycle 33): teachers, classes, join codes, pupils' progress for their teacher,
//! assignments. Pure rules (validation, limits, join decision, ownership, assignment status,
//! weak skills, the teacher's view of a pupil) live here and are unit-tested in
//! `classroom/tests.rs`; the HTTP handlers in `routes/classroom.rs` load the state and apply them.
//!
//! **No free text between users**: the class name is the only user-written text and it is
//! validated like a username (charset, length, blocked words). A teacher only ever sees the
//! fields of [`PupilOut`] of the class's *current* members.

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    game,
    l10n::L10n,
    models::User,
    progress::{Curriculum, SkillProgress, UserProgress},
    state::AppState,
};
use axum::{extract::FromRequestParts, http::request::Parts};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use rand::Rng;
use serde::Serialize;
use sqlx::{types::Json, PgConnection};
use std::collections::{HashMap, HashSet};

// ------------------------------------------------------------------ limits

/// Active (not archived) classes per teacher.
pub const MAX_TEACHER_CLASSES: i64 = 10;
/// Classes a user can be a member of.
pub const MAX_JOINED_CLASSES: i64 = 3;
/// Pupils per class.
pub const MAX_CLASS_PUPILS: i64 = 50;
/// Open assignments per class.
pub const MAX_OPEN_ASSIGNMENTS: i64 = 20;
/// Closed assignments listed for the teacher.
#[cfg_attr(not(test), allow(dead_code))]
pub const MAX_CLOSED_LISTED: i64 = 50;
/// Days an archived class is kept before it is purged.
pub const PURGE_DAYS: i64 = 30;
/// A due date may be at most this many days ahead.
pub const MAX_DUE_DAYS: i64 = 365;

/// Class code attempts (preview + join) per user and window: the brute-force guard.
pub const JOIN_ATTEMPTS: usize = 10;
pub const JOIN_WINDOW_SECS: u64 = 600;
/// Class writes / assignment writes per teacher per hour.
pub const CLASS_WRITES: usize = 30;
pub const ASSIGNMENT_WRITES: usize = 60;
pub const WRITES_WINDOW_SECS: u64 = 3600;

/// Weak skills: last N days of answers, at least this many answers, below this accuracy, top N.
pub const WEAK_DAYS: i64 = 30;
pub const WEAK_MIN_ANSWERS: i64 = 10;
pub const WEAK_MAX_ACCURACY: f64 = 0.8;
pub const WEAK_MAX: usize = 3;

pub const TOO_MANY_JOINS: &str = "too many class code attempts, try again later";
pub const TOO_MANY_CLASS_WRITES: &str = "too many class changes, try again later";
pub const TOO_MANY_ASSIGNMENT_WRITES: &str = "too many assignment changes, try again later";

/// A count limit of the classroom (409 `limit_reached`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    TeacherClasses,
    JoinedClasses,
    ClassPupils,
    OpenAssignments,
}

impl Limit {
    pub fn name(self) -> &'static str {
        match self {
            Limit::TeacherClasses => "teacher_classes",
            Limit::JoinedClasses => "joined_classes",
            Limit::ClassPupils => "class_pupils",
            Limit::OpenAssignments => "open_assignments",
        }
    }
    pub fn max(self) -> i64 {
        match self {
            Limit::TeacherClasses => MAX_TEACHER_CLASSES,
            Limit::JoinedClasses => MAX_JOINED_CLASSES,
            Limit::ClassPupils => MAX_CLASS_PUPILS,
            Limit::OpenAssignments => MAX_OPEN_ASSIGNMENTS,
        }
    }
    /// `Ok` while `current` is below the limit (one more fits).
    pub fn check(self, current: i64) -> AppResult<()> {
        if current >= self.max() {
            Err(AppError::LimitReached {
                limit: self.name(),
                max: self.max(),
            })
        } else {
            Ok(())
        }
    }
}

// ------------------------------------------------------------------ roles

/// Teacher-only gate (403 `forbidden` for everybody else, the admin included unless granted).
pub fn require_teacher(user: User) -> AppResult<User> {
    if user.is_teacher {
        Ok(user)
    } else {
        Err(AppError::forbidden("teachers only"))
    }
}

/// Authenticated teacher (password change not pending).
pub struct TeacherUser(pub User);

impl FromRequestParts<AppState> for TeacherUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let CurrentUser(user) = CurrentUser::from_request_parts(parts, state).await?;
        require_teacher(user).map(TeacherUser)
    }
}

/// Class / assignment id from the path: a positive integer, anything else is simply not found.
pub fn parse_id(raw: &str, what: &str) -> AppResult<i64> {
    raw.parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| AppError::not_found(format!("{what} not found")))
}

pub fn class_not_found() -> AppError {
    AppError::not_found("class not found")
}

/// Ownership: a class row is only visible to its teacher. Anything else (unknown, another
/// teacher's) is the same 404, so other teachers' classes are never revealed.
pub fn check_owner(class_teacher_id: Option<i64>, caller: i64) -> AppResult<()> {
    match class_teacher_id {
        Some(t) if t == caller => Ok(()),
        _ => Err(class_not_found()),
    }
}

/// Writes need an active class (409 `class_archived`).
pub fn check_active(archived_at: Option<DateTime<Utc>>) -> AppResult<()> {
    if archived_at.is_some() {
        Err(AppError::ClassArchived)
    } else {
        Ok(())
    }
}

// ------------------------------------------------------------------ class name

pub const NAME_MAX_CHARS: usize = 40;
const NAME_PUNCTUATION: &str = "-_.'’()ºª#";
pub const NAME_RULES: &str =
    "class name must be 1-40 characters: letters, digits, single spaces and - _ . ' ( ) º ª #";
pub const NAME_BLOCKED: &str = "please choose another class name";

/// Offensive words in en/es/eu/ca/gl, written in the *folded* form of [`fold_for_check`]
/// (lowercase, no accents; `ñ` is kept because es "coño" is vulgar but "cono" is a cone).
/// Matched as whole words.
const BLOCKED_WORDS: &[&str] = &[
    // en
    "fuck",
    "fucks",
    "fucked",
    "fucking",
    "fucker",
    "shit",
    "shitty",
    "bitch",
    "bitches",
    "cunt",
    "dick",
    "dickhead",
    "asshole",
    "ass",
    "arse",
    "arsehole",
    "bastard",
    "whore",
    "slut",
    "nigger",
    "nigga",
    "faggot",
    "fag",
    "retard",
    "retarded",
    "cock",
    "wanker",
    "twat",
    "piss",
    "pussy",
    "penis",
    "vagina",
    "tits",
    "porn",
    "sex",
    "rape",
    "nazi",
    "hitler",
    // es
    "puta",
    "putas",
    "puto",
    "putos",
    "putada",
    "mierda",
    "mierdas",
    "joder",
    "jodete",
    "cabron",
    "cabrona",
    "cabrones",
    "polla",
    "pollas",
    "zorra",
    "maricon",
    "marica",
    "follar",
    "follando",
    "capullo",
    "imbecil",
    "subnormal",
    "mongolo",
    "pendejo",
    "verga",
    "chingada",
    "chingar",
    "gilipollas",
    "gilipolla",
    "coño",
    "culo",
    "culos",
    "cojones",
    "cojon",
    "carajo",
    "idiota",
    "mamon",
    "mamada",
    "pajero",
    "lameculos",
    "tonto",
    "tontos",
    "tonta",
    "tontas",
    "estupido",
    "estupida",
    "puñeta",
    "puñetas",
    "pene",
    "tetas",
    "cago",
    "caca",
    "cacas",
    "kaka",
    "kakas",
    "ostia",
    "ostias",
    "hostia",
    "hostias",
    // eu
    "putakume",
    "kabroi",
    "kabroia",
    "zakil",
    "zakila",
    "ergel",
    "txotxolo",
    "sasikume",
    "madarikatu",
    "madarikatua",
    "ipurdi",
    "pixa",
    "pixar",
    // ca
    "merda",
    "collons",
    "cony",
    "gilipolles",
    "mamo",
    "puteta",
    "estupid",
    "cabrons",
    "fotre",
    "fotut",
    "fotuda",
    "cagada",
    "cul",
    // gl
    "carallo",
    "cona",
    "foder",
    "fodido",
];

/// Substrings that are offensive anywhere in the name with the separators removed (glued words
/// like "fuckyou" or "f u c k"). Only long, distinctive strings: short ones would hit normal
/// words ("puta" is in "computadora").
const BLOCKED_PARTS: &[&str] = &[
    "fuck",
    "cunt",
    "nigger",
    "nigga",
    "faggot",
    "bullshit",
    "gilipoll",
    "putakume",
    "hijoputa",
    "hijueputa",
    "hijodeputa",
    "fillodeputa",
    "fillodaputa",
    "filldeputa",
    "soplapollas",
    "hostia",
];

/// Innocent words that contain a blocked part; removed before the glued check.
const ALLOWED_WORDS: &[&str] = &["scunthorpe"];

fn name_char_ok(c: char) -> bool {
    c.is_alphanumeric() || c == ' ' || NAME_PUNCTUATION.contains(c)
}

/// Normal form used by the blocked-word check: lowercase, NFD with the combining marks
/// removed (`ñ` is kept as is), and the look-alikes `0→o 1→i 3→e 4→a 5→s @→a $→s` folded.
pub fn fold_for_check(name: &str) -> String {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    let mut out = String::with_capacity(name.len());
    for c in name.to_lowercase().nfd() {
        if c == '\u{303}' && out.ends_with('n') {
            out.pop();
            out.push('ñ');
        } else if !is_combining_mark(c) {
            out.push(match c {
                '0' => 'o',
                '1' => 'i',
                '3' => 'e',
                '4' => 'a',
                '5' | '$' => 's',
                '@' => 'a',
                c => c,
            });
        }
    }
    out
}

/// Whether `name` contains a blocked word: after [`fold_for_check`], either a whole word
/// (words are split at anything that is not a letter/digit; runs of single letters such as
/// "k a k a" or "f-u-c-k" count as one word) or a blocked part of the name with all separators
/// removed.
pub fn has_blocked_word(name: &str) -> bool {
    let folded = fold_for_check(name);
    let mut glued: String = folded.chars().filter(|c| c.is_alphanumeric()).collect();
    for w in ALLOWED_WORDS {
        glued = glued.replace(w, "");
    }
    if BLOCKED_PARTS.iter().any(|p| glued.contains(p)) {
        return true;
    }
    let mut words: Vec<String> = Vec::new();
    let mut prev_single = false;
    for w in folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let single = w.chars().count() == 1;
        match words.last_mut() {
            Some(last) if single && prev_single => last.push_str(w),
            _ => words.push(w.to_string()),
        }
        prev_single = single;
    }
    words.iter().any(|w| BLOCKED_WORDS.contains(&w.as_str()))
}

/// `name` of create/rename: trimmed, 1–40 chars, letters/digits/single spaces/a few marks, no
/// blocked word. Returns the trimmed name.
pub fn validate_class_name(raw: &str) -> AppResult<String> {
    let name = raw.trim();
    let len = name.chars().count();
    if !(1..=NAME_MAX_CHARS).contains(&len)
        || !name.chars().all(name_char_ok)
        || name.contains("  ")
    {
        return Err(AppError::validation(NAME_RULES));
    }
    if has_blocked_word(name) {
        return Err(AppError::validation(NAME_BLOCKED));
    }
    Ok(name.to_string())
}

// ------------------------------------------------------------------ join codes

pub const CODE_LEN: usize = 8;
/// No I, L, O, 0, 1 (easy to mix up when copied from a board).
pub const CODE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";
pub const CODE_RULES: &str = "the class code has 8 letters and digits";

pub fn new_code<R: Rng + ?Sized>(rng: &mut R) -> String {
    let alphabet: Vec<char> = CODE_ALPHABET.chars().collect();
    (0..CODE_LEN)
        .map(|_| alphabet[rng.gen_range(0..alphabet.len())])
        .collect()
}

/// User input → stored form: spaces and `-` removed, uppercased; must then be 8 alphabet chars.
pub fn normalize_code(raw: &str) -> AppResult<String> {
    let code: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(|c| c.to_uppercase())
        .collect();
    if code.chars().count() == CODE_LEN && code.chars().all(|c| CODE_ALPHABET.contains(c)) {
        Ok(code)
    } else {
        Err(AppError::validation(CODE_RULES))
    }
}

// ------------------------------------------------------------------ joining

/// What is already there when a user tries to join (loaded with the caller's row and the class
/// row locked).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JoinState {
    pub teacher_id: i64,
    pub already_member: bool,
    /// Classes the caller is in now.
    pub joined_count: i64,
    /// Pupils of the class now.
    pub pupils: i64,
}

/// Join rules, in contract order: own class → already a member → 3 classes → 50 pupils.
pub fn check_join(caller: i64, s: &JoinState) -> AppResult<()> {
    if s.teacher_id == caller {
        return Err(AppError::OwnClass);
    }
    if s.already_member {
        return Err(AppError::AlreadyMember);
    }
    Limit::JoinedClasses.check(s.joined_count)?;
    Limit::ClassPupils.check(s.pupils)?;
    Ok(())
}

/// Join body: `accept_privacy` must be exactly `true`.
pub fn check_privacy_accepted(accept: Option<bool>) -> AppResult<()> {
    if accept == Some(true) {
        Ok(())
    } else {
        Err(AppError::validation(
            "accept_privacy must be true: confirm what your teacher will see",
        ))
    }
}

/// What the teacher sees of a pupil (keys; the privacy text says the same in words).
pub const SHARED: &[&str] = &[
    "username",
    "level",
    "stars_total",
    "last_active_date",
    "current_world",
    "sessions_this_week",
    "weak_skills",
    "skill_stars",
    "skill_accuracy",
    "assignment_status",
    // Cycle 40: the avatar (a cosmetic choice) is shown in the roster.
    "avatar",
];

/// Fixed text shown before joining (5 languages).
pub fn privacy_text() -> L10n {
    L10n::new(
        "Your teacher will see your username, your avatar, your level, your total stars, the date you last \
         played, your current world, your sessions this week, your weakest skills (right answers \
         over the last 30 days), your stars and right answers per skill and whether you have done \
         the class assignments. Your teacher will not see your email, your friends, your duels, \
         your suggestions or anything else. You can leave the class at any time; from then on \
         your teacher no longer sees you.",
        "Tu profesor o profesora verá tu nombre de usuario, tu avatar, tu nivel, tus estrellas totales, la \
         fecha en que jugaste por última vez, tu mundo actual, tus sesiones de esta semana, tus \
         habilidades más flojas (aciertos de los últimos 30 días), tus estrellas y aciertos en \
         cada habilidad y si has hecho las tareas de la clase. No verá tu correo, tus amigos, tus \
         duelos, tus sugerencias ni nada más. Puedes salir de la clase cuando quieras; desde ese \
         momento dejará de verte.",
        "Zure irakasleak hau ikusiko du: zure erabiltzaile-izena, avatarra, maila, izar guztiak, azkenekoz \
         jolastu zenuen data, uneko mundua, aste honetako saioak, zure trebetasun ahulenak \
         (azken 30 egunetako asmatzeak), trebetasun bakoitzeko izarrak eta asmatzeak, eta \
         klaseko zereginak egin dituzun ala ez. Ez du ikusiko zure posta elektronikoa, lagunak, \
         dueloak, iradokizunak edo beste ezer. Klasetik nahi duzunean irten zaitezke; orduan \
         zure irakasleak ez zaitu gehiago ikusiko.",
        "El teu professor o professora veurà el teu nom d’usuari, el teu avatar, el teu nivell, les teves \
         estrelles totals, la data en què vas jugar per última vegada, el teu món actual, les \
         teves sessions d’aquesta setmana, les teves habilitats més fluixes (encerts dels \
         darrers 30 dies), les teves estrelles i encerts a cada habilitat i si has fet les \
         tasques de la classe. No veurà el teu correu, els teus amics, els teus duels, els teus \
         suggeriments ni res més. Pots sortir de la classe quan vulguis; a partir d’aquell \
         moment deixarà de veure’t.",
        "O teu profesor ou profesora verá o teu nome de usuario, o teu avatar, o teu nivel, as túas estrelas \
         totais, a data en que xogaches por última vez, o teu mundo actual, as túas sesións \
         desta semana, as túas habilidades máis febles (acertos dos últimos 30 días), as túas \
         estrelas e acertos en cada habilidade e se fixeches as tarefas da clase. Non verá o teu \
         correo, os teus amigos, os teus duelos, as túas suxestións nin nada máis. Podes saír da \
         clase cando queiras; desde ese momento deixará de verte.",
    )
}

// ------------------------------------------------------------------ assignments

/// What an assignment asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// Practise this skill to >= 2 stars.
    Skill(i32),
    /// Pass this world's skip exam.
    Exam(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    NotStarted,
    InProgress,
    Done,
}

/// One practice session (kind `practice` only) of a pupil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeAttempt {
    pub skill_id: i32,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub stars: Option<i16>,
}

/// One world exam attempt of a pupil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamAttempt {
    pub world_id: i32,
    pub started_at: DateTime<Utc>,
}

/// Everything the status rule looks at for one pupil.
#[derive(Debug, Clone, Default)]
pub struct PupilFacts {
    pub practice: Vec<PracticeAttempt>,
    pub exams: Vec<ExamAttempt>,
    /// Worlds whose skip exam the pupil passed (ever).
    pub passed_worlds: HashSet<i32>,
    /// Worlds with >= 2 stars on every main skill (the exam is then not needed).
    pub completed_worlds: HashSet<i32>,
}

/// Assignment status of one pupil (docs/API.md "Classroom" → Assignment status).
/// * skill: done = a practice session of the skill **finished after `created_at`** with >= 2
///   stars; in progress = a practice session of it started (or finished) after `created_at`;
/// * exam: done = the world's exam passed (it can only be passed once) or the world completed
///   (the exam can't be taken then); in progress = an exam of that world started after
///   `created_at`.
pub fn status(target: Target, created_at: DateTime<Utc>, f: &PupilFacts) -> Status {
    match target {
        Target::Skill(skill) => {
            let mut started = false;
            for a in f.practice.iter().filter(|a| a.skill_id == skill) {
                let finished_after = a.finished_at.is_some_and(|t| t >= created_at);
                if finished_after && a.stars.unwrap_or(0) >= game::UNLOCK_STARS {
                    return Status::Done;
                }
                if a.started_at >= created_at || finished_after {
                    started = true;
                }
            }
            if started {
                Status::InProgress
            } else {
                Status::NotStarted
            }
        }
        Target::Exam(world) => {
            if f.passed_worlds.contains(&world) || f.completed_worlds.contains(&world) {
                Status::Done
            } else if f
                .exams
                .iter()
                .any(|e| e.world_id == world && e.started_at >= created_at)
            {
                Status::InProgress
            } else {
                Status::NotStarted
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct StatusCounts {
    pub not_started: i64,
    pub in_progress: i64,
    pub done: i64,
}

impl StatusCounts {
    pub fn of(statuses: impl IntoIterator<Item = Status>) -> Self {
        let mut c = Self::default();
        for s in statuses {
            match s {
                Status::NotStarted => c.not_started += 1,
                Status::InProgress => c.in_progress += 1,
                Status::Done => c.done += 1,
            }
        }
        c
    }
}

/// Body of `POST …/assignments` after validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetKey {
    Skill(String),
    Exam(String),
}

/// Exactly one of `skill_key` / `exam_world_key` (non-empty).
pub fn target_key(
    skill_key: Option<String>,
    exam_world_key: Option<String>,
) -> AppResult<TargetKey> {
    match (skill_key, exam_world_key) {
        (Some(s), None) if !s.is_empty() => Ok(TargetKey::Skill(s)),
        (None, Some(w)) if !w.is_empty() => Ok(TargetKey::Exam(w)),
        _ => Err(AppError::validation(
            "send exactly one of skill_key or exam_world_key",
        )),
    }
}

/// `due_date`: `YYYY-MM-DD`, from `today` (Europe/Madrid) to 365 days ahead; `None` = no date.
pub fn parse_due_date(raw: Option<&str>, today: NaiveDate) -> AppResult<Option<NaiveDate>> {
    let Some(raw) = raw else { return Ok(None) };
    let bad = || {
        AppError::validation("due_date must be a date (YYYY-MM-DD) from today up to a year ahead")
    };
    if raw.len() != 10 {
        return Err(bad());
    }
    let d = NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| bad())?;
    if d < today || d > today + Duration::days(MAX_DUE_DAYS) {
        return Err(bad());
    }
    Ok(Some(d))
}

/// Teacher list order: open (newest first), then closed (most recently closed first).
pub fn sort_teacher_assignments(list: &mut [AssignmentRow]) {
    list.sort_by(|a, b| match (a.closed_at, b.closed_at) {
        (None, None) => (b.created_at, b.id).cmp(&(a.created_at, a.id)),
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => (y, b.id).cmp(&(x, a.id)),
    });
}

/// Pupil strip order: due date (earliest first, none last), then created, then id.
pub fn sort_pupil_assignments(list: &mut [PupilAssignmentOut]) {
    list.sort_by(|a, b| {
        (a.due_date.is_none(), a.due_date, a.created_at, a.id).cmp(&(
            b.due_date.is_none(),
            b.due_date,
            b.created_at,
            b.id,
        ))
    });
}

// ------------------------------------------------------------------ pupil view (teacher)

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeakSkill {
    pub skill_id: i32,
    pub skill_key: String,
    pub accuracy: f64,
    pub answers: i64,
}

/// Answers of one pupil on one skill in the weak-skills window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillAnswers {
    pub skill_id: i32,
    pub answers: i64,
    pub correct: i64,
}

pub fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Up to 3 skills with >= 10 answers and accuracy < 0.8, lowest accuracy first (then more
/// answers, then curriculum order). `order` = skill id → (curriculum position, key).
pub fn weak_skills(rows: &[SkillAnswers], order: &HashMap<i32, (usize, String)>) -> Vec<WeakSkill> {
    let mut v: Vec<(f64, i64, usize, WeakSkill)> = rows
        .iter()
        .filter(|r| r.answers >= WEAK_MIN_ANSWERS)
        .filter_map(|r| {
            let (pos, key) = order.get(&r.skill_id)?;
            let acc = r.correct as f64 / r.answers as f64;
            (acc < WEAK_MAX_ACCURACY).then(|| {
                (
                    acc,
                    r.answers,
                    *pos,
                    WeakSkill {
                        skill_id: r.skill_id,
                        skill_key: key.clone(),
                        accuracy: round2(acc),
                        answers: r.answers,
                    },
                )
            })
        })
        .collect();
    v.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.1.cmp(&a.1))
            .then(a.2.cmp(&b.2))
    });
    v.into_iter().take(WEAK_MAX).map(|t| t.3).collect()
}

/// Key of the last world (curriculum order) with at least one unlocked skill.
pub fn current_world(cur: &Curriculum, unlocked: &HashSet<i32>) -> Option<String> {
    cur.worlds
        .iter()
        .rev()
        .find(|w| {
            cur.skills
                .iter()
                .any(|s| s.world_id == w.id && unlocked.contains(&s.id))
        })
        .map(|w| w.key.clone())
}

/// Everything loaded about one member for the class view.
#[derive(Debug, Clone)]
pub struct MemberRow {
    pub user_id: i64,
    pub username: String,
    pub xp: i64,
    pub last_active_date: Option<NaiveDate>,
    pub joined_at: DateTime<Utc>,
    /// Stored avatar (cycle 40), same query.
    pub avatar: Option<serde_json::Value>,
}

/// The teacher's view of one pupil: **exactly** these fields (docs/API.md `Pupil`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PupilOut {
    pub username: String,
    pub joined_at: String,
    pub level: i64,
    pub stars_total: i64,
    pub last_active_date: Option<String>,
    pub current_world: Option<String>,
    pub sessions_this_week: i64,
    pub weak_skills: Vec<WeakSkill>,
    /// Since cycle 40.
    pub avatar: crate::avatar::Avatar,
}

pub fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub fn pupil_out(
    m: &MemberRow,
    progress: &UserProgress,
    cur: &Curriculum,
    sessions_this_week: i64,
    weak: Vec<WeakSkill>,
) -> PupilOut {
    PupilOut {
        username: m.username.clone(),
        joined_at: rfc3339(m.joined_at),
        level: game::level_for_xp(m.xp),
        stars_total: progress.skills.values().map(|p| p.stars as i64).sum(),
        last_active_date: m.last_active_date.map(|d| d.format("%Y-%m-%d").to_string()),
        current_world: current_world(cur, &cur.unlocked(progress)),
        sessions_this_week,
        weak_skills: weak,
        avatar: crate::avatar::Avatar::resolve(m.user_id, m.avatar.as_ref()),
    }
}

/// Class list order: username case-insensitive, then exact.
pub fn sort_members(list: &mut [MemberRow]) {
    list.sort_by(|a, b| {
        a.username
            .to_lowercase()
            .cmp(&b.username.to_lowercase())
            .then_with(|| a.username.cmp(&b.username))
    });
}

/// Per-skill overview of one skill: pupils with exactly 0/1/2/3 stars.
pub fn star_histogram<'a>(
    skill_id: i32,
    pupils: impl IntoIterator<Item = &'a UserProgress>,
) -> [i64; 4] {
    let mut h = [0i64; 4];
    for p in pupils {
        let s = p.get(&skill_id).map(|p| p.stars).unwrap_or(0).clamp(0, 3) as usize;
        h[s] += 1;
    }
    h
}

// ------------------------------------------------------------------ shapes

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ClassRow {
    pub id: i64,
    pub teacher_id: i64,
    pub name: String,
    pub join_code: String,
    pub created_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub pupils: i64,
    pub open_assignments: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeacherClassOut {
    pub id: i64,
    pub name: String,
    pub join_code: Option<String>,
    pub created_at: String,
    pub archived_at: Option<String>,
    pub purge_at: Option<String>,
    pub pupils: i64,
    pub open_assignments: i64,
}

impl ClassRow {
    pub fn to_out(&self) -> TeacherClassOut {
        TeacherClassOut {
            id: self.id,
            name: self.name.clone(),
            join_code: self.archived_at.is_none().then(|| self.join_code.clone()),
            created_at: rfc3339(self.created_at),
            archived_at: self.archived_at.map(rfc3339),
            purge_at: self
                .archived_at
                .map(|t| rfc3339(t + Duration::days(PURGE_DAYS))),
            pupils: self.pupils,
            open_assignments: self.open_assignments,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct JoinedClassOut {
    pub id: i64,
    pub name: String,
    pub teacher: String,
    #[serde(serialize_with = "ser_rfc3339")]
    pub joined_at: DateTime<Utc>,
}

fn ser_rfc3339<S: serde::Serializer>(t: &DateTime<Utc>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&rfc3339(*t))
}

/// An assignment as loaded by [`TEACHER_ASSIGNMENTS_SQL`] / [`PUPIL_ASSIGNMENTS_SQL`].
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AssignmentRow {
    pub id: i64,
    pub class_id: i64,
    pub class_name: String,
    pub skill_id: Option<i32>,
    pub skill_key: Option<String>,
    /// The world of the skill, or the exam's world.
    pub world_id: i32,
    pub world_key: String,
    pub title: Json<L10n>,
    pub due_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

impl AssignmentRow {
    pub fn target(&self) -> Target {
        match self.skill_id {
            Some(s) => Target::Skill(s),
            None => Target::Exam(self.world_id),
        }
    }
    pub fn kind(&self) -> &'static str {
        match self.target() {
            Target::Skill(_) => "skill",
            Target::Exam(_) => "exam",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PupilStatus {
    pub username: String,
    pub status: Status,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeacherAssignmentOut {
    pub id: i64,
    pub kind: &'static str,
    pub skill_id: Option<i32>,
    pub skill_key: Option<String>,
    pub world_key: String,
    pub title: L10n,
    pub due_date: Option<String>,
    pub created_at: String,
    pub closed_at: Option<String>,
    pub counts: StatusCounts,
    pub pupils: Vec<PupilStatus>,
}

fn ymd(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

impl AssignmentRow {
    pub fn teacher_out(&self, pupils: Vec<PupilStatus>) -> TeacherAssignmentOut {
        TeacherAssignmentOut {
            id: self.id,
            kind: self.kind(),
            skill_id: self.skill_id,
            skill_key: self.skill_key.clone(),
            world_key: self.world_key.clone(),
            title: self.title.0.clone(),
            due_date: self.due_date.map(ymd),
            created_at: rfc3339(self.created_at),
            closed_at: self.closed_at.map(rfc3339),
            counts: StatusCounts::of(pupils.iter().map(|p| p.status)),
            pupils,
        }
    }

    pub fn pupil_out(&self, status: Status) -> PupilAssignmentOut {
        PupilAssignmentOut {
            id: self.id,
            class_id: self.class_id,
            class_name: self.class_name.clone(),
            kind: self.kind(),
            skill_id: self.skill_id,
            skill_key: self.skill_key.clone(),
            world_key: self.world_key.clone(),
            title: self.title.0.clone(),
            due_date: self.due_date,
            created_at: self.created_at,
            status,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PupilAssignmentOut {
    pub id: i64,
    pub class_id: i64,
    pub class_name: String,
    pub kind: &'static str,
    pub skill_id: Option<i32>,
    pub skill_key: Option<String>,
    pub world_key: String,
    pub title: L10n,
    #[serde(serialize_with = "ser_opt_ymd")]
    pub due_date: Option<NaiveDate>,
    #[serde(serialize_with = "ser_rfc3339")]
    pub created_at: DateTime<Utc>,
    pub status: Status,
}

fn ser_opt_ymd<S: serde::Serializer>(d: &Option<NaiveDate>, s: S) -> Result<S::Ok, S::Error> {
    match d {
        Some(d) => s.serialize_str(&ymd(*d)),
        None => s.serialize_none(),
    }
}

// ------------------------------------------------------------------ SQL

/// Columns of a [`ClassRow`] (table alias `c`).
macro_rules! class_cols {
    () => {
        "c.id, c.teacher_id, c.name, c.join_code, c.created_at, c.archived_at,
         (SELECT COUNT(*) FROM class_members m WHERE m.class_id = c.id) AS pupils,
         (SELECT COUNT(*) FROM class_assignments a
          WHERE a.class_id = c.id AND a.closed_at IS NULL) AS open_assignments"
    };
}

/// One class of the caller (`$1` = class id, `$2` = teacher id): ownership in the query itself.
pub const OWNED_CLASS_SQL: &str = concat!(
    "SELECT ",
    class_cols!(),
    " FROM classes c WHERE c.id = $1 AND c.teacher_id = $2"
);
/// Lock one class of the caller before a write (`$1` class, `$2` teacher).
pub const LOCK_OWNED_CLASS_SQL: &str =
    "SELECT archived_at FROM classes WHERE id = $1 AND teacher_id = $2 FOR UPDATE";
/// The caller's classes: active first (newest), then archived (newest archived).
pub const TEACHER_CLASSES_SQL: &str = concat!(
    "SELECT ",
    class_cols!(),
    " FROM classes c WHERE c.teacher_id = $1
     ORDER BY (c.archived_at IS NOT NULL), c.archived_at DESC, c.created_at DESC, c.id DESC"
);
pub const ACTIVE_CLASS_COUNT_SQL: &str =
    "SELECT COUNT(*) FROM classes WHERE teacher_id = $1 AND archived_at IS NULL";
/// Insert with a fresh code; a code collision returns no row (retry with another code).
pub const INSERT_CLASS_SQL: &str = "INSERT INTO classes (teacher_id, name, join_code)
     VALUES ($1, $2, $3) ON CONFLICT (join_code) DO NOTHING RETURNING id";
pub const RENAME_CLASS_SQL: &str =
    "UPDATE classes SET name = $3 WHERE id = $1 AND teacher_id = $2 AND archived_at IS NULL";
/// New code; `$4` = the code must not be used by any class (checked in the same statement, the
/// unique index catches a race).
pub const NEW_CODE_SQL: &str = "UPDATE classes SET join_code = $3
     WHERE id = $1 AND teacher_id = $2 AND archived_at IS NULL
       AND NOT EXISTS (SELECT 1 FROM classes o WHERE o.join_code = $3)";
/// Archive one class (`$1` class, `$2` teacher): members leave, open assignments close.
pub const ARCHIVE_CLASS_SQL: &[&str] = &[
    "DELETE FROM class_members WHERE class_id IN
     (SELECT id FROM classes WHERE id = $1 AND teacher_id = $2)",
    "UPDATE class_assignments SET closed_at = now() WHERE closed_at IS NULL AND class_id IN
     (SELECT id FROM classes WHERE id = $1 AND teacher_id = $2)",
    "UPDATE classes SET archived_at = now()
     WHERE id = $1 AND teacher_id = $2 AND archived_at IS NULL",
];
/// Remove a pupil (`$1` class, `$2` username, case-insensitive).
pub const REMOVE_PUPIL_SQL: &str = "DELETE FROM class_members m USING users u
     WHERE m.class_id = $1 AND m.user_id = u.id AND lower(u.username) = lower($2)";

/// Members of class `$1` with the only user columns the class view uses.
pub const MEMBERS_SQL: &str = "SELECT u.id, u.username, u.xp, u.last_active_date, m.joined_at,
            u.avatar
     FROM class_members m JOIN users u ON u.id = m.user_id
     WHERE m.class_id = $1";
/// Members' progress (like `progress::PROGRESS_SQL`, for every member of class `$1`).
pub const MEMBERS_PROGRESS_SQL: &str = "SELECT sp.user_id, sp.skill_id, sp.stars
     FROM skill_progress sp JOIN class_members m ON m.user_id = sp.user_id
     WHERE m.class_id = $1
     UNION ALL
     SELECT DISTINCT s.user_id, s.skill_id, 0::SMALLINT
     FROM practice_sessions s JOIN class_members m ON m.user_id = s.user_id
     WHERE m.class_id = $1 AND s.finished_at IS NOT NULL AND s.kind = 'practice'
       AND NOT EXISTS (SELECT 1 FROM skill_progress sp
                       WHERE sp.user_id = s.user_id AND sp.skill_id = s.skill_id)";
/// Members' passed world exams.
pub const MEMBERS_UNLOCKS_SQL: &str = "SELECT wu.user_id, wu.world_id
     FROM world_unlocks wu JOIN class_members m ON m.user_id = wu.user_id
     WHERE m.class_id = $1";
/// Members' finished practice sessions in [$2, $3) (the leaderboard week).
pub const MEMBERS_WEEK_SESSIONS_SQL: &str = "SELECT s.user_id, COUNT(*)
     FROM practice_sessions s JOIN class_members m ON m.user_id = s.user_id
     WHERE m.class_id = $1 AND s.finished_at >= $2 AND s.finished_at < $3
     GROUP BY s.user_id";
/// Members' answered practice questions per skill since `$2` (a mistakes question counts for its
/// own skill).
pub const MEMBERS_ANSWERS_SQL: &str =
    "SELECT s.user_id, COALESCE(q.skill_id, s.skill_id) AS skill_id,
            COUNT(*) AS answers, COUNT(*) FILTER (WHERE q.correct) AS correct
     FROM session_questions q
     JOIN practice_sessions s ON s.id = q.session_id
     JOIN class_members m ON m.user_id = s.user_id
     WHERE m.class_id = $1 AND q.user_answer IS NOT NULL AND q.answered_at >= $2
     GROUP BY s.user_id, COALESCE(q.skill_id, s.skill_id)";
/// Members' practice sessions of skills `$2` started or finished since `$3`.
pub const MEMBERS_PRACTICE_SQL: &str =
    "SELECT s.user_id, s.skill_id, s.created_at, s.finished_at, s.stars
     FROM practice_sessions s JOIN class_members m ON m.user_id = s.user_id
     WHERE m.class_id = $1 AND s.kind = 'practice' AND s.skill_id = ANY($2)
       AND (s.created_at >= $3 OR s.finished_at >= $3)";
/// Members' exam attempts of worlds `$2` started since `$3`.
pub const MEMBERS_EXAMS_SQL: &str = "SELECT e.user_id, e.world_id, e.created_at
     FROM world_exams e JOIN class_members m ON m.user_id = e.user_id
     WHERE m.class_id = $1 AND e.world_id = ANY($2) AND e.created_at >= $3";

/// Assignment columns (`a` assignment, `c` class, `sk` skill, `w` world).
macro_rules! assignment_cols {
    () => {
        "SELECT a.id, a.class_id, c.name AS class_name, a.skill_id, sk.key AS skill_key,
                w.id AS world_id, w.key AS world_key, COALESCE(sk.title, w.title) AS title,
                a.due_date, a.created_at, a.closed_at
         FROM class_assignments a
         JOIN classes c ON c.id = a.class_id
         LEFT JOIN skills sk ON sk.id = a.skill_id
         JOIN worlds w ON w.id = COALESCE(sk.world_id, a.world_id) "
    };
}

/// Assignments of class `$1`: every open one and the last 50 closed ones (sorted by
/// [`sort_teacher_assignments`]).
pub const TEACHER_ASSIGNMENTS_SQL: &str = concat!(
    assignment_cols!(),
    "WHERE a.class_id = $1 AND (a.closed_at IS NULL OR a.id IN
       (SELECT id FROM class_assignments WHERE class_id = $1 AND closed_at IS NOT NULL
        ORDER BY closed_at DESC, id DESC LIMIT 50))"
);
/// One assignment `$2` of class `$1`.
pub const ONE_ASSIGNMENT_SQL: &str =
    concat!(assignment_cols!(), "WHERE a.class_id = $1 AND a.id = $2");
/// Assignments of every class the pupil `$1` is in (`$2` = open only).
pub const PUPIL_ASSIGNMENTS_SQL: &str = concat!(
    assignment_cols!(),
    "JOIN class_members m ON m.class_id = a.class_id AND m.user_id = $1
     WHERE c.archived_at IS NULL AND (NOT $2 OR a.closed_at IS NULL)"
);
pub const OPEN_ASSIGNMENT_STATE_SQL: &str = "SELECT COUNT(*),
            COUNT(*) FILTER (WHERE skill_id IS NOT DISTINCT FROM $2 AND world_id IS NOT DISTINCT FROM $3)
     FROM class_assignments WHERE class_id = $1 AND closed_at IS NULL";
pub const INSERT_ASSIGNMENT_SQL: &str =
    "INSERT INTO class_assignments (class_id, skill_id, world_id, due_date)
     VALUES ($1, $2, $3, $4) RETURNING id";
pub const CLOSE_ASSIGNMENT_SQL: &str =
    "UPDATE class_assignments SET closed_at = now() WHERE class_id = $1 AND id = $2 AND closed_at IS NULL";

/// The pupil's own practice sessions of skills `$2` since `$3`, exams of worlds `$4` since `$3`.
pub const MY_PRACTICE_SQL: &str = "SELECT skill_id, created_at, finished_at, stars
     FROM practice_sessions
     WHERE user_id = $1 AND kind = 'practice' AND skill_id = ANY($2)
       AND (created_at >= $3 OR finished_at >= $3)";
pub const MY_EXAMS_SQL: &str = "SELECT world_id, created_at FROM world_exams
     WHERE user_id = $1 AND world_id = ANY($2) AND created_at >= $3";

/// Join lookup: an active class by code, locked (`$1` = normalized code).
pub const FIND_CLASS_BY_CODE_SQL: &str = "SELECT c.id, c.teacher_id, c.name, t.username
     FROM classes c JOIN users t ON t.id = c.teacher_id
     WHERE c.join_code = $1 AND c.archived_at IS NULL
     FOR UPDATE OF c";
/// `$1` class, `$2` caller: already member, caller's classes, class pupils.
pub const JOIN_STATE_SQL: &str = "SELECT
       EXISTS (SELECT 1 FROM class_members WHERE class_id = $1 AND user_id = $2),
       (SELECT COUNT(*) FROM class_members m JOIN classes c ON c.id = m.class_id
        WHERE m.user_id = $2 AND c.archived_at IS NULL),
       (SELECT COUNT(*) FROM class_members WHERE class_id = $1)";
pub const INSERT_MEMBER_SQL: &str =
    "INSERT INTO class_members (class_id, user_id) VALUES ($1, $2) RETURNING joined_at";
/// The pupil's classes (`$1` = user).
pub const MY_CLASSES_SQL: &str = "SELECT c.id, c.name, t.username AS teacher, m.joined_at
     FROM class_members m JOIN classes c ON c.id = m.class_id JOIN users t ON t.id = c.teacher_id
     WHERE m.user_id = $1 AND c.archived_at IS NULL
     ORDER BY m.joined_at, c.id";
/// Leave (`$1` class, `$2` caller).
pub const LEAVE_SQL: &str = "DELETE FROM class_members WHERE class_id = $1 AND user_id = $2";

/// Admin: grant (`$1` username), idempotent.
pub const GRANT_TEACHER_SQL: &str = "UPDATE users
     SET is_teacher = TRUE, teacher_since = COALESCE(teacher_since, now())
     WHERE lower(username) = lower($1)
     RETURNING id, username, teacher_since";
/// Admin: revoke (`$1` username); only a teacher matches.
pub const REVOKE_TEACHER_SQL: &str = "UPDATE users SET is_teacher = FALSE, teacher_since = NULL
     WHERE lower(username) = lower($1) AND is_teacher RETURNING id";
/// After a revoke: archive every active class of teacher `$1`.
pub const ARCHIVE_ALL_SQL: &[&str] = &[
    "DELETE FROM class_members WHERE class_id IN
     (SELECT id FROM classes WHERE teacher_id = $1 AND archived_at IS NULL)",
    "UPDATE class_assignments SET closed_at = now() WHERE closed_at IS NULL AND class_id IN
     (SELECT id FROM classes WHERE teacher_id = $1 AND archived_at IS NULL)",
    "UPDATE classes SET archived_at = now() WHERE teacher_id = $1 AND archived_at IS NULL",
];
pub const TEACHERS_SQL: &str = "SELECT u.username, u.teacher_since,
            (SELECT COUNT(*) FROM classes c WHERE c.teacher_id = u.id AND c.archived_at IS NULL)
     FROM users u WHERE u.is_teacher
     ORDER BY lower(u.username), u.username";
pub const TEACHER_CLASS_COUNT_SQL: &str =
    "SELECT COUNT(*) FROM classes WHERE teacher_id = $1 AND archived_at IS NULL";

/// Hourly purge of classes archived more than 30 days ago (children first).
pub const PURGE_SQL: &[&str] = &[
    "DELETE FROM class_assignments WHERE class_id IN
     (SELECT id FROM classes WHERE archived_at < now() - interval '30 days')",
    "DELETE FROM class_members WHERE class_id IN
     (SELECT id FROM classes WHERE archived_at < now() - interval '30 days')",
    "DELETE FROM classes WHERE archived_at < now() - interval '30 days'",
];

pub async fn purge_archived(pool: &sqlx::PgPool) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let mut n = 0;
    for sql in PURGE_SQL {
        n = sqlx::query(sql).execute(&mut *tx).await?.rows_affected();
    }
    tx.commit().await?;
    Ok(n)
}

// ------------------------------------------------------------------ pupil-side loading

/// Worlds completed by stars (every main skill >= 2 stars), the exam's "not needed" rule.
pub fn completed_worlds(cur: &Curriculum, skills: HashMap<i32, SkillProgress>) -> HashSet<i32> {
    cur.completed_worlds(&UserProgress {
        skills,
        exam_worlds: HashSet::new(),
    })
}

/// The pupil's facts for `assignments` (only what their targets need).
pub async fn load_my_facts(
    conn: &mut PgConnection,
    user_id: i64,
    assignments: &[AssignmentRow],
) -> Result<PupilFacts, sqlx::Error> {
    let Some(since) = assignments.iter().map(|a| a.created_at).min() else {
        return Ok(PupilFacts::default());
    };
    let skills: Vec<i32> = assignments.iter().filter_map(|a| a.skill_id).collect();
    let worlds: Vec<i32> = assignments
        .iter()
        .filter(|a| a.skill_id.is_none())
        .map(|a| a.world_id)
        .collect();
    let mut f = PupilFacts::default();
    if !skills.is_empty() {
        type Row = (i32, DateTime<Utc>, Option<DateTime<Utc>>, Option<i16>);
        let rows: Vec<Row> = sqlx::query_as(MY_PRACTICE_SQL)
            .bind(user_id)
            .bind(&skills)
            .bind(since)
            .fetch_all(&mut *conn)
            .await?;
        f.practice = rows
            .into_iter()
            .map(
                |(skill_id, started_at, finished_at, stars)| PracticeAttempt {
                    skill_id,
                    started_at,
                    finished_at,
                    stars,
                },
            )
            .collect();
    }
    if !worlds.is_empty() {
        let rows: Vec<(i32, DateTime<Utc>)> = sqlx::query_as(MY_EXAMS_SQL)
            .bind(user_id)
            .bind(&worlds)
            .bind(since)
            .fetch_all(&mut *conn)
            .await?;
        f.exams = rows
            .into_iter()
            .map(|(world_id, started_at)| ExamAttempt {
                world_id,
                started_at,
            })
            .collect();
        f.passed_worlds = sqlx::query_scalar::<_, i32>(crate::progress::WORLD_UNLOCKS_SQL)
            .bind(user_id)
            .fetch_all(&mut *conn)
            .await?
            .into_iter()
            .collect();
        let cur = crate::progress::load_curriculum_conn(&mut *conn).await?;
        let skills = crate::progress::load_skill_progress(&mut *conn, user_id).await?;
        f.completed_worlds = completed_worlds(&cur, skills);
    }
    Ok(f)
}

/// The pupil's assignments (`open_only` = the strip) with their status.
pub async fn my_assignments(
    conn: &mut PgConnection,
    user_id: i64,
    open_only: bool,
) -> Result<Vec<(AssignmentRow, Status)>, sqlx::Error> {
    let rows: Vec<AssignmentRow> = sqlx::query_as(PUPIL_ASSIGNMENTS_SQL)
        .bind(user_id)
        .bind(open_only)
        .fetch_all(&mut *conn)
        .await?;
    let facts = load_my_facts(conn, user_id, &rows).await?;
    Ok(rows
        .into_iter()
        .map(|a| {
            let s = status(a.target(), a.created_at, &facts);
            (a, s)
        })
        .collect())
}

/// Assignments done over the pupil's current classes, open and closed (`homework_hero`).
pub async fn assignments_done(conn: &mut PgConnection, user_id: i64) -> Result<i64, sqlx::Error> {
    let v = my_assignments(conn, user_id, false).await?;
    Ok(v.iter().filter(|(_, s)| *s == Status::Done).count() as i64)
}

#[cfg(test)]
mod tests;
