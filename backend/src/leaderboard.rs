//! Leaderboards: ISO weeks in Europe/Madrid (DST-aware, no tz database needed), competition
//! ranking, privacy and admin exclusion. Pure logic here; the HTTP handler loads candidates.

use crate::{avatar::Avatar, game};
use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Utc};
use serde::Serialize;

/// Maximum number of listed entries.
pub const TOP_N: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Week,
    All,
}

impl Period {
    /// `period` query parameter: `week` (default when omitted) or `all`, exactly.
    pub fn parse(s: Option<&str>) -> Result<Self, &'static str> {
        match s {
            None | Some("week") => Ok(Self::Week),
            Some("all") => Ok(Self::All),
            Some(_) => Err("period must be week or all"),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Week => "week",
            Self::All => "all",
        }
    }
}

/// Who is on the board: everybody (`global`) or the caller and their friends (`friends`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Global,
    Friends,
}

impl Scope {
    /// `scope` query parameter: `global` (default when omitted) or `friends`, exactly.
    pub fn parse(s: Option<&str>) -> Result<Self, &'static str> {
        match s {
            None | Some("global") => Ok(Self::Global),
            Some("friends") => Ok(Self::Friends),
            Some(_) => Err("scope must be global or friends"),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Friends => "friends",
        }
    }
}

/// Last Sunday of `month` at 01:00 UTC (EU summer-time switch instant).
fn eu_switch(year: i32, month: u32) -> DateTime<Utc> {
    let first_next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .expect("valid date");
    let last = first_next.pred_opt().expect("valid date");
    let sunday = last - Duration::days(last.weekday().num_days_from_sunday() as i64);
    Utc.from_utc_datetime(&sunday.and_hms_opt(1, 0, 0).expect("valid time"))
}

/// Europe/Madrid UTC offset at instant `t`: CEST (+2) from the last Sunday of March 01:00 UTC
/// to the last Sunday of October 01:00 UTC, CET (+1) otherwise.
pub fn madrid_offset(t: DateTime<Utc>) -> FixedOffset {
    let y = t.year();
    let summer = t >= eu_switch(y, 3) && t < eu_switch(y, 10);
    FixedOffset::east_opt(if summer { 2 * 3600 } else { 3600 }).expect("valid offset")
}

/// Madrid local midnight of `day` as a UTC instant. Clock changes happen on Sundays at
/// 02:00/03:00 local, never near midnight, so the offset two hours earlier is the right one.
pub fn madrid_midnight(day: NaiveDate) -> DateTime<Utc> {
    let naive = day.and_hms_opt(0, 0, 0).expect("valid time");
    let guess = Utc.from_utc_datetime(&naive) - Duration::hours(2);
    let off = madrid_offset(guess).local_minus_utc() as i64;
    Utc.from_utc_datetime(&naive) - Duration::seconds(off)
}

/// The Europe/Madrid calendar day containing `now` (daily challenge, cycle 14).
pub fn madrid_day(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&madrid_offset(now)).date_naive()
}

/// The ISO week containing `now`: [Monday 00:00, next Monday 00:00) Europe/Madrid, as UTC.
pub fn week_bounds(now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>) {
    let local_day = madrid_day(now);
    let monday = local_day - Duration::days(local_day.weekday().num_days_from_monday() as i64);
    (
        madrid_midnight(monday),
        madrid_midnight(monday + Duration::days(7)),
    )
}

/// RFC 3339 in Madrid local time, e.g. `2026-11-30T00:00:00+01:00`.
pub fn madrid_rfc3339(t: DateTime<Utc>) -> String {
    t.with_timezone(&madrid_offset(t))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// A user with XP in the period (as loaded from the DB).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Candidate {
    pub user_id: i64,
    pub username: String,
    pub total_xp: i64,
    pub period_xp: i64,
    /// Kept for tests/inspection: admins follow the same rule as everyone since cycle 31.
    #[allow(dead_code)]
    pub is_admin: bool,
    pub show_on_leaderboard: bool,
    /// Stored avatar (cycle 40), loaded in the same query (NULL = id-derived default).
    pub avatar: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub rank: i64,
    pub username: String,
    pub level: i64,
    pub xp: i64,
    /// Since cycle 40.
    pub avatar: Avatar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Me {
    pub rank: i64,
    pub xp: i64,
}

/// Global board: top `limit` entries (competition ranking, ties ordered by username) and the
/// caller's own rank computed as if listed. Admins, hidden users and users with 0 XP are never
/// listed; the caller still gets `me` when hidden, but not when admin or at 0 XP.
#[cfg(test)]
pub fn build(cands: &[Candidate], me_id: i64, limit: usize) -> (Vec<Entry>, Option<Me>) {
    build_scoped(cands, me_id, limit, Scope::Global)
}

/// Like [`build`]; with `Scope::Friends` the candidates are the caller's circle (themselves +
/// friends) and everybody in it is listed: hidden users, admins and 0 XP included, and `me` is
/// always present when the caller is among the candidates.
pub fn build_scoped(
    cands: &[Candidate],
    me_id: i64,
    limit: usize,
    scope: Scope,
) -> (Vec<Entry>, Option<Me>) {
    let listable = |c: &Candidate| match scope {
        Scope::Global => c.show_on_leaderboard && c.period_xp > 0,
        Scope::Friends => true,
    };
    let mut listed: Vec<&Candidate> = cands.iter().filter(|c| listable(c)).collect();
    listed.sort_by(|a, b| {
        b.period_xp
            .cmp(&a.period_xp)
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
            .then_with(|| a.username.cmp(&b.username))
    });
    let mut entries = Vec::with_capacity(limit.min(listed.len()));
    let mut rank = 0i64;
    for (i, c) in listed.iter().enumerate().take(limit) {
        if i == 0 || listed[i - 1].period_xp != c.period_xp {
            rank = i as i64 + 1;
        }
        entries.push(Entry {
            rank,
            username: c.username.clone(),
            level: game::level_for_xp(c.total_xp),
            xp: c.period_xp,
            avatar: Avatar::resolve(c.user_id, c.avatar.as_ref()),
        });
    }
    let me = cands
        .iter()
        .find(|c| c.user_id == me_id && (scope == Scope::Friends || c.period_xp > 0))
        .map(|m| Me {
            rank: 1 + listed
                .iter()
                .filter(|c| c.user_id != me_id && c.period_xp > m.period_xp)
                .count() as i64,
            xp: m.period_xp,
        });
    (entries, me)
}

/// Candidates for the week: XP events in [$1, $2). Admins are candidates like anyone (cycle 31);
/// hidden users are only loaded when they are the caller ($3).
pub const WEEK_SQL: &str = "SELECT u.id AS user_id, u.username, u.xp AS total_xp,
            SUM(e.amount)::BIGINT AS period_xp, u.is_admin, u.show_on_leaderboard, u.avatar
     FROM xp_events e JOIN users u ON u.id = e.user_id
     WHERE e.created_at >= $1 AND e.created_at < $2
       AND (u.show_on_leaderboard OR u.id = $3)
     GROUP BY u.id
     HAVING SUM(e.amount) > 0";

/// Candidates for all time: total XP.
pub const ALL_SQL: &str = "SELECT id AS user_id, username, xp AS total_xp, xp AS period_xp,
            is_admin, show_on_leaderboard, avatar
     FROM users
     WHERE xp > 0 AND (show_on_leaderboard OR id = $1)";

/// The caller ($1) and their friends, as a CTE body (`circle(id)`).
const CIRCLE_CTE: &str = "WITH circle AS (
         SELECT $1::BIGINT AS id
         UNION
         SELECT CASE WHEN f.user_a = $1 THEN f.user_b ELSE f.user_a END
         FROM friendships f WHERE f.user_a = $1 OR f.user_b = $1)";

/// Friends scope, week: everybody in the circle with their XP in [$2, $3) (0 when none).
pub fn friends_week_sql() -> String {
    format!(
        "{CIRCLE_CTE}
     SELECT u.id AS user_id, u.username, u.xp AS total_xp,
            COALESCE((SELECT SUM(e.amount) FROM xp_events e
                      WHERE e.user_id = u.id AND e.created_at >= $2 AND e.created_at < $3),
                     0)::BIGINT AS period_xp,
            u.is_admin, u.show_on_leaderboard, u.avatar
     FROM circle c JOIN users u ON u.id = c.id"
    )
}

/// Friends scope, all time: everybody in the circle with their total XP.
pub fn friends_all_sql() -> String {
    format!(
        "{CIRCLE_CTE}
     SELECT u.id AS user_id, u.username, u.xp AS total_xp, u.xp AS period_xp,
            u.is_admin, u.show_on_leaderboard, u.avatar
     FROM circle c JOIN users u ON u.id = c.id"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn cand(id: i64, name: &str, xp: i64) -> Candidate {
        Candidate {
            user_id: id,
            username: name.into(),
            total_xp: xp,
            period_xp: xp,
            is_admin: false,
            show_on_leaderboard: true,
            avatar: None,
        }
    }

    #[test]
    fn periods() {
        assert_eq!(Period::parse(None), Ok(Period::Week));
        assert_eq!(Period::parse(Some("week")), Ok(Period::Week));
        assert_eq!(Period::parse(Some("all")), Ok(Period::All));
        for bad in ["", "Week", "month", " all", "all "] {
            assert!(Period::parse(Some(bad)).is_err(), "{bad:?}");
        }
        assert_eq!(Period::All.as_str(), "all");
    }

    #[test]
    fn eu_switch_dates() {
        assert_eq!(eu_switch(2026, 3), utc("2026-03-29T01:00:00Z"));
        assert_eq!(eu_switch(2026, 10), utc("2026-10-25T01:00:00Z"));
        assert_eq!(eu_switch(2027, 3), utc("2027-03-28T01:00:00Z"));
        assert_eq!(eu_switch(2027, 10), utc("2027-10-31T01:00:00Z"));
        assert_eq!(eu_switch(2026, 12), utc("2026-12-27T01:00:00Z"));
    }

    #[test]
    fn madrid_offsets_around_dst() {
        let off = |s| madrid_offset(utc(s)).local_minus_utc() / 3600;
        assert_eq!(off("2026-01-15T12:00:00Z"), 1);
        assert_eq!(off("2026-07-15T12:00:00Z"), 2);
        assert_eq!(off("2026-03-29T00:59:59Z"), 1);
        assert_eq!(off("2026-03-29T01:00:00Z"), 2);
        assert_eq!(off("2026-10-25T00:59:59Z"), 2);
        assert_eq!(off("2026-10-25T01:00:00Z"), 1);
    }

    #[test]
    fn winter_week() {
        // Sunday 6 Dec 2026, 12:00 UTC → week Mon 30 Nov – Mon 7 Dec (CET).
        let (s, e) = week_bounds(utc("2026-12-06T12:00:00Z"));
        assert_eq!(s, utc("2026-11-29T23:00:00Z"));
        assert_eq!(e, utc("2026-12-06T23:00:00Z"));
        assert_eq!(madrid_rfc3339(s), "2026-11-30T00:00:00+01:00");
        assert_eq!(madrid_rfc3339(e), "2026-12-07T00:00:00+01:00");
        // Sunday 23:30 UTC is already Monday 00:30 in Madrid: new week.
        let (s2, _) = week_bounds(utc("2026-12-06T23:30:00Z"));
        assert_eq!(s2, utc("2026-12-06T23:00:00Z"));
        // Exactly at the boundary belongs to the new week; one second before to the old one.
        assert_eq!(week_bounds(utc("2026-12-06T23:00:00Z")).0, e);
        assert_eq!(week_bounds(utc("2026-12-06T22:59:59Z")).0, s);
        // Monday 00:30 UTC (01:30 local) is in the week starting that Monday.
        assert_eq!(week_bounds(utc("2026-11-30T00:30:00Z")).0, s);
    }

    #[test]
    fn summer_week() {
        // Sunday 21:59:59 UTC in July = 23:59:59 CEST: still the old week.
        let (s, e) = week_bounds(utc("2026-07-12T21:59:59Z"));
        assert_eq!(madrid_rfc3339(s), "2026-07-06T00:00:00+02:00");
        assert_eq!(s, utc("2026-07-05T22:00:00Z"));
        assert_eq!(e, utc("2026-07-12T22:00:00Z"));
        assert_eq!(week_bounds(utc("2026-07-12T22:00:00Z")).0, e);
    }

    #[test]
    fn dst_start_week_is_167_hours() {
        // Week containing Sunday 29 Mar 2026 (clocks go forward).
        let (s, e) = week_bounds(utc("2026-03-29T12:00:00Z"));
        assert_eq!(madrid_rfc3339(s), "2026-03-23T00:00:00+01:00");
        assert_eq!(madrid_rfc3339(e), "2026-03-30T00:00:00+02:00");
        assert_eq!(e - s, Duration::hours(167));
        // The next week starts at the new offset.
        let (s2, _) = week_bounds(utc("2026-03-29T22:30:00Z"));
        assert_eq!(s2, e);
    }

    #[test]
    fn dst_end_week_is_169_hours() {
        // Week containing Sunday 25 Oct 2026 (clocks go back).
        let (s, e) = week_bounds(utc("2026-10-25T03:00:00Z"));
        assert_eq!(madrid_rfc3339(s), "2026-10-19T00:00:00+02:00");
        assert_eq!(madrid_rfc3339(e), "2026-10-26T00:00:00+01:00");
        assert_eq!(e - s, Duration::hours(169));
        assert_eq!(week_bounds(utc("2026-10-25T22:59:59Z")).0, s);
        assert_eq!(week_bounds(utc("2026-10-25T23:00:00Z")).0, e);
    }

    #[test]
    fn iso_week_across_new_year() {
        // Fri 1 Jan 2027 belongs to the week starting Mon 28 Dec 2026.
        let (s, e) = week_bounds(utc("2027-01-01T10:00:00Z"));
        assert_eq!(madrid_rfc3339(s), "2026-12-28T00:00:00+01:00");
        assert_eq!(madrid_rfc3339(e), "2027-01-04T00:00:00+01:00");
    }

    #[test]
    fn ties_share_rank_and_are_ordered_by_username() {
        let cands = vec![
            cand(1, "zoe", 100),
            cand(2, "Bea", 300),
            cand(3, "ana", 300),
            cand(4, "carl", 100),
            cand(5, "dan", 50),
        ];
        let (e, me) = build(&cands, 4, TOP_N);
        let got: Vec<(i64, &str, i64)> = e
            .iter()
            .map(|x| (x.rank, x.username.as_str(), x.xp))
            .collect();
        assert_eq!(
            got,
            [
                (1, "ana", 300),
                (1, "Bea", 300),
                (3, "carl", 100),
                (3, "zoe", 100),
                (5, "dan", 50)
            ]
        );
        assert_eq!(me, Some(Me { rank: 3, xp: 100 }));
        // Level comes from total XP.
        assert_eq!(e[0].level, game::level_for_xp(300));
    }

    #[test]
    fn level_uses_total_xp_not_period_xp() {
        let mut c = cand(1, "ana", 20);
        c.total_xp = 900;
        let (e, _) = build(&[c], 1, TOP_N);
        assert_eq!((e[0].xp, e[0].level), (20, 4));
    }

    #[test]
    fn zero_xp_users_are_excluded() {
        let cands = vec![cand(1, "ana", 10), cand(2, "bob", 0)];
        let (e, me) = build(&cands, 2, TOP_N);
        assert_eq!(e.len(), 1);
        assert_eq!(me, None);
        assert_eq!(build(&[], 1, TOP_N), (vec![], None));
    }

    #[test]
    fn hidden_users_excluded_but_see_their_own_rank() {
        let mut hidden = cand(2, "bob", 200);
        hidden.show_on_leaderboard = false;
        let cands = vec![cand(1, "ana", 300), hidden, cand(3, "cid", 100)];
        // Others don't see bob, and their ranks ignore him.
        let (e, me) = build(&cands, 3, TOP_N);
        assert_eq!(
            e.iter().map(|x| x.username.as_str()).collect::<Vec<_>>(),
            ["ana", "cid"]
        );
        assert_eq!(e[1].rank, 2);
        assert_eq!(me, Some(Me { rank: 2, xp: 100 }));
        // Bob isn't listed in his own list either, but gets his rank as if listed.
        let (e, me) = build(&cands, 2, TOP_N);
        assert!(e.iter().all(|x| x.username != "bob"));
        assert_eq!(me, Some(Me { rank: 2, xp: 200 }));
        // Tied with a listed user: same rank as them.
        let mut tied = cand(4, "dee", 300);
        tied.show_on_leaderboard = false;
        let (_, me) = build(&[cand(1, "ana", 300), tied], 4, TOP_N);
        assert_eq!(me, Some(Me { rank: 1, xp: 300 }));
    }

    /// Cycle 31 (owner): admins follow the same `show_on_leaderboard` rule as everyone.
    #[test]
    fn admins_follow_the_same_visibility_rule() {
        let mut admin = cand(9, "admin", 5000);
        admin.is_admin = true;
        let cands = vec![admin.clone(), cand(1, "ana", 10)];
        let (e, me) = build(&cands, 9, TOP_N);
        assert_eq!(e.len(), 2);
        assert_eq!((e[0].rank, e[0].username.as_str()), (1, "admin"));
        assert_eq!(me, Some(Me { rank: 1, xp: 5000 }));
        let (_, me) = build(&cands, 1, TOP_N);
        assert_eq!(me, Some(Me { rank: 2, xp: 10 }));
        // Hidden admin: not listed, still gets `me` like any hidden user.
        let mut hidden = admin;
        hidden.show_on_leaderboard = false;
        let cands = vec![hidden, cand(1, "ana", 10)];
        let (e, me) = build(&cands, 9, TOP_N);
        assert_eq!(e.len(), 1);
        assert_eq!(me, Some(Me { rank: 1, xp: 5000 }));
        for sql in [WEEK_SQL, ALL_SQL] {
            assert!(
                !sql.contains("NOT u.is_admin") && !sql.contains("NOT is_admin"),
                "{sql}"
            );
            assert!(sql.contains("show_on_leaderboard"), "{sql}");
        }
    }

    #[test]
    fn top_limit_and_rank_outside_it() {
        let cands: Vec<Candidate> = (0..60)
            .map(|i| cand(i, &format!("u{i:02}"), 1000 - i * 10))
            .collect();
        let (e, me) = build(&cands, 55, TOP_N);
        assert_eq!(e.len(), TOP_N);
        assert_eq!(e.last().unwrap().rank, 50);
        assert_eq!(me, Some(Me { rank: 56, xp: 450 }));
        // Ties across the cut: the cut is by username, ranks stay shared.
        let tied: Vec<Candidate> = (0..3).map(|i| cand(i, &format!("t{i}"), 5)).collect();
        let (e, me) = build(&tied, 2, 2);
        assert_eq!(e.iter().map(|x| x.rank).collect::<Vec<_>>(), [1, 1]);
        assert_eq!(me, Some(Me { rank: 1, xp: 5 }));
    }

    #[test]
    fn scopes() {
        assert_eq!(Scope::parse(None), Ok(Scope::Global));
        assert_eq!(Scope::parse(Some("global")), Ok(Scope::Global));
        assert_eq!(Scope::parse(Some("friends")), Ok(Scope::Friends));
        for bad in ["", "Friends", "friend", " friends", "all"] {
            assert!(Scope::parse(Some(bad)).is_err(), "{bad:?}");
        }
        assert_eq!(Scope::Friends.as_str(), "friends");
        assert_eq!(Scope::Global.as_str(), "global");
    }

    #[test]
    fn friends_scope_includes_self() {
        // Me (id 1) and two friends.
        let cands = vec![cand(1, "me", 120), cand(2, "bob", 300), cand(3, "cid", 50)];
        let (e, me) = build_scoped(&cands, 1, TOP_N, Scope::Friends);
        let got: Vec<(i64, &str)> = e.iter().map(|x| (x.rank, x.username.as_str())).collect();
        assert_eq!(got, [(1, "bob"), (2, "me"), (3, "cid")]);
        assert_eq!(me, Some(Me { rank: 2, xp: 120 }));
        // No friends: just me.
        let (e, me) = build_scoped(&[cand(1, "me", 0)], 1, TOP_N, Scope::Friends);
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].rank, e[0].xp), (1, 0));
        assert_eq!(me, Some(Me { rank: 1, xp: 0 }));
    }

    #[test]
    fn privacy_flag_does_not_hide_from_friends() {
        let mut hidden_friend = cand(2, "bob", 300);
        hidden_friend.show_on_leaderboard = false;
        let mut hidden_me = cand(1, "me", 100);
        hidden_me.show_on_leaderboard = false;
        let cands = vec![hidden_me, hidden_friend, cand(3, "cid", 200)];
        // My view: both hidden users are listed.
        let (e, me) = build_scoped(&cands, 1, TOP_N, Scope::Friends);
        assert_eq!(
            e.iter().map(|x| x.username.as_str()).collect::<Vec<_>>(),
            ["bob", "cid", "me"]
        );
        assert_eq!(me, Some(Me { rank: 3, xp: 100 }));
        // A friend's view (cid): I am visible to my friends.
        let (e, _) = build_scoped(&cands, 3, TOP_N, Scope::Friends);
        assert!(e.iter().any(|x| x.username == "me"));
        // The global board still hides us.
        let (e, _) = build(&cands, 3, TOP_N);
        assert_eq!(
            e.iter().map(|x| x.username.as_str()).collect::<Vec<_>>(),
            ["cid"]
        );
    }

    #[test]
    fn friends_scope_lists_admins_and_zero_xp() {
        let mut admin = cand(9, "admin", 5000);
        admin.is_admin = true;
        let cands = vec![admin.clone(), cand(1, "ana", 10), cand(2, "zed", 0)];
        let (e, me) = build_scoped(&cands, 1, TOP_N, Scope::Friends);
        let got: Vec<(i64, &str, i64)> = e
            .iter()
            .map(|x| (x.rank, x.username.as_str(), x.xp))
            .collect();
        assert_eq!(got, [(1, "admin", 5000), (2, "ana", 10), (3, "zed", 0)]);
        assert_eq!(me, Some(Me { rank: 2, xp: 10 }));
        // An admin caller gets `me` in both scopes (cycle 31).
        let (_, me) = build_scoped(&cands, 9, TOP_N, Scope::Friends);
        assert_eq!(me, Some(Me { rank: 1, xp: 5000 }));
        assert_eq!(build(&cands, 9, TOP_N).1, Some(Me { rank: 1, xp: 5000 }));
        // And a 0-XP caller too.
        let (_, me) = build_scoped(&cands, 2, TOP_N, Scope::Friends);
        assert_eq!(me, Some(Me { rank: 3, xp: 0 }));
    }

    #[test]
    fn friends_scope_ties_and_limit() {
        let cands: Vec<Candidate> = (0..60)
            .map(|i| cand(i, &format!("u{i:02}"), if i < 2 { 100 } else { 10 }))
            .collect();
        let (e, me) = build_scoped(&cands, 59, TOP_N, Scope::Friends);
        assert_eq!(e.len(), TOP_N);
        assert_eq!((e[0].rank, e[1].rank, e[2].rank), (1, 1, 3));
        assert_eq!(me, Some(Me { rank: 3, xp: 10 }));
    }

    #[test]
    fn friends_sql_is_the_circle_without_privacy_or_admin_filters() {
        for sql in [friends_week_sql(), friends_all_sql()] {
            assert!(sql.contains("SELECT $1::BIGINT AS id"), "{sql}");
            assert!(sql.contains("f.user_a = $1 OR f.user_b = $1"), "{sql}");
            assert!(!sql.contains("show_on_leaderboard OR"), "{sql}");
            assert!(!sql.contains("NOT u.is_admin"), "{sql}");
        }
        assert!(friends_week_sql().contains("e.created_at >= $2 AND e.created_at < $3"));
    }

    #[test]
    fn json_shapes() {
        let (e, me) = build(&[cand(1, "ana", 120)], 1, TOP_N);
        assert_eq!(
            serde_json::to_value(&e[0]).unwrap(),
            serde_json::json!({"rank": 1, "username": "ana", "level": 2, "xp": 120,
                               "avatar": Avatar::default_for(1).to_json()})
        );
        assert_eq!(
            serde_json::to_value(me).unwrap(),
            serde_json::json!({"rank": 1, "xp": 120})
        );
    }
}
