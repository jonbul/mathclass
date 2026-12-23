//! Prometheus metrics (cycle 44): requests, response times, activity totals, database and process.
//!
//! Served on its own port (`METRICS_ADDR`), which is never published nor behind the public web
//! server: only the metrics network of deploy/docker-compose.yml reaches it. Totals only: no user
//! names, ids, IP addresses or anything else about one person, and routes are the patterns
//! (`/api/skills/{id}/lesson`), never the address that was asked for.

use axum::{
    extract::{MatchedPath, Request, State},
    http::{header, Method},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use sqlx::PgPool;
use std::{
    collections::BTreeMap,
    fmt::Write,
    sync::{Arc, Mutex},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

/// Upper bounds (seconds) of the response time histogram.
const BUCKETS: [f64; 10] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0];

const CLASSES: [&str; 4] = ["2xx", "3xx", "4xx", "5xx"];

/// The containers' own health check, twice a minute: not traffic.
const HEALTH: &str = "/api/health";

#[derive(Default)]
struct Times {
    /// Requests per bucket (not cumulative), the last one is "slower than all".
    buckets: [u64; BUCKETS.len() + 1],
    sum: f64,
}

#[derive(Default)]
struct Http {
    /// (method, route pattern, status) → requests.
    requests: BTreeMap<(&'static str, String, u16), u64>,
    /// Answers by class. Always written, from 0: Prometheus only sees a counter grow once it has
    /// seen it, so the first error of a route that never failed would be missed in `requests`.
    classes: [u64; CLASSES.len()],
    /// Route pattern → response times.
    times: BTreeMap<String, Times>,
}

pub struct Metrics {
    version: String,
    started: f64,
    http: Mutex<Http>,
}

/// Fixed names only: a client can send any method, and each one would be a new series forever.
fn method_label(m: &Method) -> &'static str {
    match m.as_str() {
        "GET" => "GET",
        "POST" => "POST",
        "PUT" => "PUT",
        "PATCH" => "PATCH",
        "DELETE" => "DELETE",
        "HEAD" => "HEAD",
        "OPTIONS" => "OPTIONS",
        _ => "OTHER",
    }
}

fn escape(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn head(out: &mut String, name: &str, kind: &str, help: &str) {
    let _ = writeln!(out, "# HELP {name} {help}\n# TYPE {name} {kind}");
}

impl Metrics {
    pub fn new(version: &str) -> Arc<Self> {
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        Arc::new(Self {
            version: version.to_string(),
            started,
            http: Mutex::default(),
        })
    }

    fn record(&self, method: &Method, route: &str, status: u16, seconds: f64) {
        let mut h = self.http.lock().unwrap_or_else(|e| e.into_inner());
        *h.requests
            .entry((method_label(method), route.to_string(), status))
            .or_default() += 1;
        if let Some(n) = usize::from(status / 100)
            .checked_sub(2)
            .and_then(|i| h.classes.get_mut(i))
        {
            *n += 1;
        }
        let t = h.times.entry(route.to_string()).or_default();
        let i = BUCKETS
            .iter()
            .position(|b| seconds <= *b)
            .unwrap_or(BUCKETS.len());
        t.buckets[i] += 1;
        t.sum += seconds;
    }

    fn render_http(&self, out: &mut String) {
        let h = self.http.lock().unwrap_or_else(|e| e.into_inner());
        let name = "mathclass_http_requests_total";
        head(out, name, "counter", "API requests answered.");
        for ((method, route, status), n) in &h.requests {
            let route = escape(route);
            let _ = writeln!(
                out,
                "{name}{{method=\"{method}\",route=\"{route}\",status=\"{status}\"}} {n}"
            );
        }
        let name = "mathclass_http_responses_total";
        head(out, name, "counter", "API requests answered, by result.");
        for (class, n) in CLASSES.iter().zip(h.classes) {
            let _ = writeln!(out, "{name}{{class=\"{class}\"}} {n}");
        }
        let name = "mathclass_http_request_duration_seconds";
        head(out, name, "histogram", "Time to answer an API request.");
        for (route, t) in &h.times {
            let route = escape(route);
            let mut total = 0;
            for (i, n) in t.buckets.iter().enumerate() {
                total += n;
                let le = BUCKETS.get(i).map_or("+Inf".to_string(), f64::to_string);
                let _ = writeln!(
                    out,
                    "{name}_bucket{{route=\"{route}\",le=\"{le}\"}} {total}"
                );
            }
            let _ = writeln!(out, "{name}_sum{{route=\"{route}\"}} {}", t.sum);
            let _ = writeln!(out, "{name}_count{{route=\"{route}\"}} {total}");
        }
    }

    fn render_process(&self, out: &mut String) {
        let name = "mathclass_build_info";
        head(out, name, "gauge", "The running version.");
        let _ = writeln!(out, "{name}{{version=\"{}\"}} 1", escape(&self.version));
        let name = "process_start_time_seconds";
        head(out, name, "gauge", "When the server started (Unix time).");
        let _ = writeln!(out, "{name} {}", self.started);
        if let Some(bytes) = std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| resident_bytes(&s))
        {
            let name = "process_resident_memory_bytes";
            head(out, name, "gauge", "Memory in use by the server.");
            let _ = writeln!(out, "{name} {bytes}");
        }
    }
}

/// `VmRSS:    12345 kB` of /proc/self/status.
fn resident_bytes(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?;
    Some(line.split_whitespace().next()?.parse::<u64>().ok()? * 1024)
}

/// Counts every API request. Requests that match no route share one label.
pub async fn track(State(m): State<Arc<Metrics>>, req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map_or("unmatched".to_string(), |p| p.as_str().to_string());
    if route == HEALTH {
        return next.run(req).await;
    }
    let start = Instant::now();
    let res = next.run(req).await;
    m.record(
        &method,
        &route,
        res.status().as_u16(),
        start.elapsed().as_secs_f64(),
    );
    res
}

/// Name, help and label name ("" = none) of every total read from the database.
const TOTALS: &[(&str, &str, &str)] = &[
    ("mathclass_users", "Accounts.", ""),
    (
        "mathclass_signups_24h",
        "Accounts created in the last 24 hours.",
        "",
    ),
    (
        "mathclass_players_active",
        "Players who got XP in the last day, 7 days or 30 days.",
        "period",
    ),
    (
        "mathclass_plays_24h",
        "Plays finished in the last 24 hours, by mode (a duel counts once per player).",
        "mode",
    ),
    (
        "mathclass_plays",
        "Plays finished since the beginning, by mode.",
        "mode",
    ),
    (
        "mathclass_suggestions",
        "Player suggestions, by status.",
        "status",
    ),
    ("mathclass_db_size_bytes", "Size of the database.", ""),
    ("mathclass_db_connections", "Open database connections.", ""),
];

/// Rows of (metric, label value, number). Counts only.
const TOTALS_SQL: &str = "
WITH plays AS (
  SELECT CASE WHEN offline THEN 'offline' ELSE kind END AS mode, finished_at
    FROM practice_sessions WHERE finished_at IS NOT NULL
  UNION ALL SELECT 'daily', finished_at FROM daily_challenges WHERE finished_at IS NOT NULL
  UNION ALL SELECT 'exam', finished_at FROM world_exams WHERE finished_at IS NOT NULL
  UNION ALL SELECT 'duel', finished_at FROM duel_plays WHERE finished_at IS NOT NULL
), modes(mode) AS (
  VALUES ('practice'), ('mistakes'), ('offline'), ('daily'), ('exam'), ('duel')
), periods(period, len) AS (
  VALUES ('day', interval '1 day'), ('week', interval '7 days'), ('month', interval '30 days')
), statuses(status) AS (
  VALUES ('pending'), ('accepted'), ('rejected'), ('applied')
)
SELECT 'mathclass_users', '', count(*)::float8 FROM users
UNION ALL
SELECT 'mathclass_signups_24h', '', count(*)::float8 FROM users
 WHERE created_at > now() - interval '1 day'
UNION ALL
SELECT 'mathclass_players_active', p.period,
       (SELECT count(DISTINCT user_id) FROM xp_events WHERE created_at > now() - p.len)::float8
  FROM periods p
UNION ALL
SELECT 'mathclass_plays_24h', m.mode,
       count(plays.mode) FILTER (WHERE plays.finished_at > now() - interval '1 day')::float8
  FROM modes m LEFT JOIN plays ON plays.mode = m.mode GROUP BY m.mode
UNION ALL
SELECT 'mathclass_plays', m.mode, count(plays.mode)::float8
  FROM modes m LEFT JOIN plays ON plays.mode = m.mode GROUP BY m.mode
UNION ALL
SELECT 'mathclass_suggestions', st.status, count(s.id)::float8
  FROM statuses st LEFT JOIN suggestions s ON s.status = st.status GROUP BY st.status
UNION ALL
SELECT 'mathclass_db_size_bytes', '', pg_database_size(current_database())::float8
UNION ALL
SELECT 'mathclass_db_connections', '', count(*)::float8 FROM pg_stat_activity
 WHERE datname = current_database()";

fn render_totals(out: &mut String, rows: &[(String, String, f64)]) {
    for (name, help, label) in TOTALS {
        head(out, name, "gauge", help);
        for (_, value, n) in rows.iter().filter(|r| r.0 == *name) {
            let _ = if label.is_empty() {
                writeln!(out, "{name} {n}")
            } else {
                writeln!(out, "{name}{{{label}=\"{}\"}} {n}", escape(value))
            };
        }
    }
}

async fn serve(State((m, pool)): State<(Arc<Metrics>, PgPool)>) -> impl IntoResponse {
    let mut out = String::new();
    m.render_process(&mut out);
    m.render_http(&mut out);
    let totals: Result<Vec<(String, String, f64)>, _> =
        sqlx::query_as(TOTALS_SQL).fetch_all(&pool).await;
    let name = "mathclass_db_up";
    head(&mut out, name, "gauge", "1 when the database answers.");
    let _ = writeln!(out, "{name} {}", u8::from(totals.is_ok()));
    match totals {
        Ok(rows) => render_totals(&mut out, &rows),
        Err(e) => tracing::warn!(error = %e, "metrics: totals failed"),
    }
    ([(header::CONTENT_TYPE, "text/plain; version=0.0.4")], out)
}

/// The metrics server: `GET /metrics` and nothing else.
pub fn router(m: Arc<Metrics>, pool: PgPool) -> Router {
    Router::new()
        .route("/metrics", get(serve))
        .with_state((m, pool))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::StatusCode,
        middleware::from_fn_with_state,
    };
    use tower::ServiceExt;

    #[test]
    fn histogram_is_cumulative() {
        let m = Metrics::new("v");
        for s in [0.004, 0.02, 0.02, 9.0] {
            m.record(&Method::GET, "/api/x", 200, s);
        }
        let mut out = String::new();
        m.render_http(&mut out);
        let b = |le: &str, n: u32| {
            let line = format!(
                "mathclass_http_request_duration_seconds_bucket{{route=\"/api/x\",le=\"{le}\"}} {n}\n"
            );
            assert!(out.contains(&line), "{line}{out}");
        };
        b("0.005", 1);
        b("0.01", 1);
        b("0.025", 3);
        b("5", 3);
        b("+Inf", 4);
        assert!(out.contains("_count{route=\"/api/x\"} 4\n"));
        assert!(out.contains("{method=\"GET\",route=\"/api/x\",status=\"200\"} 4\n"));
    }

    /// Every class is there before the first request, so the first error counts as growth.
    #[test]
    fn answer_classes_start_at_zero() {
        let m = Metrics::new("v");
        let mut out = String::new();
        m.render_http(&mut out);
        for c in CLASSES {
            assert!(
                out.contains(&format!("responses_total{{class=\"{c}\"}} 0\n")),
                "{out}"
            );
        }
        for status in [200, 204, 404, 503] {
            m.record(&Method::GET, "/api/x", status, 0.1);
        }
        let mut out = String::new();
        m.render_http(&mut out);
        for (c, n) in [("2xx", 2), ("3xx", 0), ("4xx", 1), ("5xx", 1)] {
            assert!(
                out.contains(&format!("responses_total{{class=\"{c}\"}} {n}\n")),
                "{out}"
            );
        }
    }

    /// Neither ids, unknown addresses nor invented methods become labels.
    #[tokio::test]
    async fn labels_are_patterns_never_what_the_client_sent() {
        let m = Metrics::new("v");
        let api = Router::new()
            .route("/users/{name}", get(|| async { "ok" }))
            .route("/health", get(|| async { "ok" }));
        let app = Router::new()
            .nest("/api", api)
            .fallback(|| async { StatusCode::NOT_FOUND })
            .layer(from_fn_with_state(m.clone(), track));
        for (method, path) in [
            ("GET", "/api/users/maria"),
            ("GET", "/wp-admin/secret"),
            ("GET", "/api/health"),
            ("HACK", "/api/users/maria"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .unwrap();
            app.clone().oneshot(req).await.unwrap();
        }
        let mut out = String::new();
        m.render_http(&mut out);
        assert!(
            out.contains("{method=\"GET\",route=\"/api/users/{name}\",status=\"200\"} 1\n"),
            "{out}"
        );
        assert!(
            out.contains("{method=\"GET\",route=\"unmatched\",status=\"404\"} 1\n"),
            "{out}"
        );
        assert!(out.contains("method=\"OTHER\""), "{out}");
        for leaked in ["maria", "wp-admin", "HACK", "health"] {
            assert!(!out.contains(leaked), "{leaked}: {out}");
        }
    }

    #[test]
    fn totals_only_use_declared_metrics() {
        for (name, _, _) in TOTALS {
            assert!(TOTALS_SQL.contains(&format!("'{name}'")), "{name}");
        }
        assert_eq!(TOTALS_SQL.matches("'mathclass_").count(), TOTALS.len());
        for personal in ["username", "email", "suggestions.text", "s.text"] {
            assert!(!TOTALS_SQL.contains(personal), "{personal}");
        }
        let mut out = String::new();
        render_totals(
            &mut out,
            &[
                ("mathclass_users".into(), "".into(), 12.0),
                ("mathclass_plays".into(), "duel".into(), 3.0),
            ],
        );
        assert!(out.contains("\nmathclass_users 12\n"));
        assert!(out.contains("\nmathclass_plays{mode=\"duel\"} 3\n"));
    }

    /// A dead database still answers, and says so.
    #[tokio::test]
    async fn database_down_is_reported() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_millis(200))
            .connect_lazy("postgres://u:p@127.0.0.1:1/none")
            .unwrap();
        let app = router(Metrics::new("abc"), pool);
        let req = Request::get("/metrics").body(Body::empty()).unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("mathclass_db_up 0\n"));
        assert!(text.contains("mathclass_build_info{version=\"abc\"} 1\n"));
        assert!(!text.contains("mathclass_users "));
        let req = Request::get("/api/health").body(Body::empty()).unwrap();
        assert_eq!(
            app.oneshot(req).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }

    #[test]
    fn reads_resident_memory() {
        assert_eq!(
            resident_bytes("VmPeak:\t 9 kB\nVmRSS:\t  2048 kB\n"),
            Some(2_097_152)
        );
        assert_eq!(resident_bytes(""), None);
    }
}
