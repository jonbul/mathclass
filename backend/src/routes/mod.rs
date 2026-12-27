//! HTTP routes under `/api`.

mod admin_users;
mod auth;
mod badges;
mod classroom;
mod claude;
mod content_updates;
mod curriculum;
mod daily;
mod duels;
mod exams;
mod friends;
mod health;
mod leaderboard;
mod lessons;
mod live;
mod me;
mod mistakes;
mod offline;
pub(crate) mod sessions;
mod suggestions;
mod worksheets;

pub use auth::validate_username;

use crate::{
    error::{json_errors, method_not_allowed_fallback, not_found_fallback},
    state::AppState,
};
use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health))
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/change-password", post(auth::change_password))
        .route("/me", patch(me::update_me).delete(me::delete_me))
        .route("/me/export", get(me::export))
        .route("/me/stats", get(me::stats))
        .route("/me/weekly-history", get(me::weekly_history))
        .route("/me/avatar-parts", get(me::avatar_parts))
        .route("/me/shield-notice/seen", post(me::shield_notice_seen))
        .route("/curriculum", get(curriculum::get_curriculum))
        .route("/content-updates/unseen", get(content_updates::unseen))
        .route("/content-updates/seen", post(content_updates::seen))
        .route("/content-updates/opened", post(content_updates::opened))
        .route("/badges", get(badges::list))
        .route("/leaderboard", get(leaderboard::get_leaderboard))
        .route("/friends", get(friends::list_friends))
        .route("/friends/{username}", delete(friends::remove_friend))
        .route(
            "/friends/requests",
            post(friends::create_request).get(friends::list_requests),
        )
        .route("/friends/requests/{id}", delete(friends::cancel_request))
        .route(
            "/friends/requests/{id}/accept",
            post(friends::accept_request),
        )
        .route(
            "/friends/requests/{id}/decline",
            post(friends::decline_request),
        )
        .route("/duels", get(duels::list).post(duels::create))
        .route("/duels/skills", get(duels::skills))
        .route("/duels/{id}", get(duels::get))
        .route("/duels/{id}/accept", post(duels::accept))
        .route("/duels/{id}/decline", post(duels::decline))
        .route("/duels/{id}/cancel", post(duels::cancel))
        .route("/duels/{id}/start", post(duels::start))
        .route("/duels/{id}/answer", post(duels::answer))
        .route("/duels/{id}/finish", post(duels::finish))
        .route("/duels/{id}/review", get(duels::review))
        .route("/duels/{id}/reaction", post(duels::react))
        .route("/duels/{id}/rematch", post(duels::rematch))
        .route("/live", post(live::create))
        .route("/live/topics", get(live::topics))
        .route("/live/mine", get(live::mine))
        .route("/live/open", get(live::open))
        .route("/live/{code}", get(live::info))
        .route("/live/{code}/guest", post(live::join_as_guest))
        .route("/live/{code}/ws", get(live::socket))
        .route("/skills/{skill_id}/sessions", post(sessions::start))
        .route("/skills/{skill_id}/lesson", get(lessons::get_lesson))
        .route("/skills/{skill_id}/lesson/seen", post(lessons::mark_seen))
        .route(
            "/skills/{skill_id}/worksheet",
            get(worksheets::get_worksheet),
        )
        .route("/sessions/{session_id}/review", get(sessions::review))
        .route("/sessions/{session_id}/answer", post(sessions::answer))
        .route("/sessions/{session_id}/finish", post(sessions::finish))
        .route("/offline/pack", post(offline::pack))
        .route("/offline/sync", post(offline::sync))
        .route("/mistakes", get(mistakes::list))
        .route("/mistakes/start", post(mistakes::start))
        .route("/daily-challenge", get(daily::status))
        .route("/daily-challenge/start", post(daily::start))
        .route("/daily-challenge/{id}/answer", post(daily::answer))
        .route("/daily-challenge/{id}/finish", post(daily::finish))
        .route("/daily-challenge/{id}/review", get(daily::review))
        .route("/worlds/{world_key}/exam", get(exams::status))
        .route("/worlds/{world_key}/exam/start", post(exams::start))
        .route("/exams/{exam_id}/answer", post(exams::answer))
        .route("/exams/{exam_id}/finish", post(exams::finish))
        .route("/exams/{exam_id}/review", get(exams::review))
        .route("/suggestions", post(suggestions::create))
        .route("/suggestions/mine", get(suggestions::mine))
        .route("/suggestions/unseen", get(suggestions::unseen))
        .route("/suggestions/seen", post(suggestions::seen))
        .route("/admin/suggestions", get(suggestions::admin_list))
        .route("/admin/suggestions/{id}", patch(suggestions::admin_review))
        .route(
            "/admin/suggestions/{id}/applied",
            post(suggestions::admin_applied),
        )
        .route("/classes", get(classroom::my_classes))
        .route("/classes/preview", post(classroom::preview))
        .route("/classes/join", post(classroom::join))
        .route("/classes/assignments", get(classroom::my_assignments))
        .route("/classes/{id}", delete(classroom::leave))
        .route(
            "/teacher/classes",
            get(classroom::list_classes).post(classroom::create_class),
        )
        .route(
            "/teacher/classes/{id}",
            get(classroom::class_view).patch(classroom::rename_class),
        )
        .route("/teacher/classes/{id}/code", post(classroom::new_code))
        .route(
            "/teacher/classes/{id}/archive",
            post(classroom::archive_class),
        )
        .route(
            "/teacher/classes/{id}/pupils/{username}",
            delete(classroom::remove_pupil),
        )
        .route(
            "/teacher/classes/{id}/worlds/{world_key}",
            get(classroom::world_overview),
        )
        .route(
            "/teacher/classes/{id}/assignments",
            get(classroom::list_assignments).post(classroom::create_assignment),
        )
        .route(
            "/teacher/classes/{id}/assignments/{assignment_id}/close",
            post(classroom::close_assignment),
        )
        .route("/admin/teachers", get(classroom::admin_teachers))
        .route(
            "/admin/teachers/{username}",
            put(classroom::admin_grant).delete(classroom::admin_revoke),
        )
        .route("/admin/users/find", post(admin_users::find))
        .route(
            "/admin/users/reset-password",
            post(admin_users::reset_password),
        )
        .route("/claude/status", get(claude::status))
        .route("/claude/control", post(claude::control))
        .fallback(not_found_fallback)
        .method_not_allowed_fallback(method_not_allowed_fallback);

    Router::new()
        .nest("/api", api)
        .fallback(not_found_fallback)
        .layer(axum::middleware::map_response(json_errors))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Request, StatusCode},
    };
    use serde_json::Value;
    use tower::ServiceExt;

    /// Router with a lazy (never connected) pool: fine for requests rejected before any query.
    fn test_router() -> Router {
        let config = Config {
            database_url: "postgres://u:p@127.0.0.1:1/none".into(),
            bind_addr: "127.0.0.1:0".into(),
            app_version: "test".into(),
            cookie_secure: false,
            admin: None,
            claude_state_dir: "/nonexistent".into(),
            rate_limits: crate::config::RateLimits::DEFAULT,
            offline_secret: b"test-offline-secret-0123456789abcdef".to_vec(),
        };
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy(&config.database_url)
            .unwrap();
        router(AppState::new(pool, config))
    }

    async fn send(req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Value) {
        let res = test_router().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| panic!("not JSON: {:?}", String::from_utf8_lossy(&bytes)));
        (status, headers, body)
    }

    #[tokio::test]
    async fn register_blocked_username_is_400_username_blocked() {
        let req = Request::post("/api/auth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"email":"a@b.co","username":"fuck_you","password":"secret123"}"#,
            ))
            .unwrap();
        let (status, _, body) = send(req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "validation_error");
        assert_eq!(body["message"], "USERNAME_BLOCKED");
    }

    #[tokio::test]
    async fn method_not_allowed_is_contract_json() {
        let req = Request::post("/api/health").body(Body::empty()).unwrap();
        let (status, headers, body) = send(req).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(body["error"], "method_not_allowed");
        assert!(body["message"].is_string());
        assert!(headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("application/json"));
        assert!(headers.contains_key(header::ALLOW));
    }

    #[tokio::test]
    async fn payload_too_large_is_contract_json() {
        let big = format!(r#"{{"email":"{}"}}"#, "a".repeat(3 * 1024 * 1024));
        let req = Request::post("/api/auth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(big))
            .unwrap();
        let (status, _, body) = send(req).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(body["error"], "payload_too_large");
    }

    #[tokio::test]
    async fn your_data_endpoints_require_auth() {
        for (method, uri) in [("DELETE", "/api/me"), ("GET", "/api/me/export")] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"password":"secret123","confirm":"ana"}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        let req = Request::post("/api/me/export").body(Body::empty()).unwrap();
        assert_eq!(send(req).await.0, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn suggestion_endpoints_require_auth() {
        for (method, uri) in [
            ("POST", "/api/suggestions"),
            ("GET", "/api/suggestions/mine"),
            ("GET", "/api/admin/suggestions?status=pending"),
            ("PATCH", "/api/admin/suggestions/1"),
            ("GET", "/api/suggestions/unseen"),
            ("POST", "/api/suggestions/seen"),
            ("POST", "/api/admin/suggestions/1/applied"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"text":"hello world!","status":"accepted"}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        // Wrong method on a suggestion route.
        let req = Request::delete("/api/suggestions/mine")
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(req).await.0, StatusCode::METHOD_NOT_ALLOWED);
        // Cycle 19: the applied/seen writes are POST only, unseen is GET only.
        for (method, uri) in [
            ("GET", "/api/admin/suggestions/1/applied"),
            ("PATCH", "/api/admin/suggestions/1/applied"),
            ("GET", "/api/suggestions/seen"),
            ("POST", "/api/suggestions/unseen"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(req).await.0,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn worksheet_requires_auth_and_is_get_only() {
        for uri in [
            "/api/skills/1/worksheet",
            "/api/skills/1/worksheet?count=20&seed=K7P2QX",
            "/api/skills/abc/worksheet?count=7",
        ] {
            let req = Request::get(uri).body(Body::empty()).unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        let req = Request::post("/api/skills/1/worksheet")
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(req).await.0, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn lesson_and_review_endpoints_require_auth() {
        for (method, uri) in [
            ("GET", "/api/skills/1/lesson"),
            ("POST", "/api/skills/1/lesson/seen"),
            (
                "GET",
                "/api/sessions/00000000-0000-0000-0000-000000000000/review",
            ),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        let req = Request::post("/api/sessions/x/review")
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(req).await.0, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn body_validation_message_is_short() {
        let req = Request::post("/api/auth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"email": 5}"#))
            .unwrap();
        let (status, _, body) = send(req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "validation_error");
        assert_eq!(
            body["message"],
            r#"Invalid request body: invalid field "email""#
        );

        let req = Request::post("/api/auth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{oops"))
            .unwrap();
        assert_eq!(send(req).await.2["message"], "Invalid request body");

        let req = Request::post("/api/auth/register")
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Body::from("{}"))
            .unwrap();
        let (status, _, body) = send(req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["message"],
            "Invalid request body: expected Content-Type: application/json"
        );
    }

    #[tokio::test]
    async fn friend_endpoints_require_auth() {
        for (method, uri) in [
            ("GET", "/api/friends"),
            ("DELETE", "/api/friends/bob"),
            ("GET", "/api/friends/requests"),
            ("POST", "/api/friends/requests"),
            ("POST", "/api/friends/requests/1/accept"),
            ("POST", "/api/friends/requests/1/decline"),
            ("DELETE", "/api/friends/requests/1"),
            ("GET", "/api/leaderboard?scope=friends"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"username":"bob"}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        // No user search/listing and no free-text endpoints.
        for (method, uri) in [("PUT", "/api/friends/requests"), ("POST", "/api/friends")] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(req).await.0,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
        let req = Request::get("/api/users?q=a").body(Body::empty()).unwrap();
        assert_eq!(send(req).await.0, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn daily_challenge_endpoints_require_auth() {
        let id = "00000000-0000-0000-0000-000000000000";
        for (method, uri) in [
            ("GET", "/api/daily-challenge".to_string()),
            ("POST", "/api/daily-challenge/start".to_string()),
            ("POST", format!("/api/daily-challenge/{id}/answer")),
            ("POST", format!("/api/daily-challenge/{id}/finish")),
            ("GET", format!("/api/daily-challenge/{id}/review")),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(&uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"question_id":"x","answer":"1"}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        // Start is POST only; there is no way to pick another day or delete a challenge.
        for (method, uri) in [
            ("GET", "/api/daily-challenge/start".to_string()),
            ("DELETE", "/api/daily-challenge".to_string()),
            ("POST", "/api/daily-challenge".to_string()),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(&uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(req).await.0,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn duel_endpoints_require_auth_and_have_no_text_routes() {
        let id = "00000000-0000-0000-0000-000000000000";
        let routes = [
            ("GET", "/api/duels".to_string()),
            ("POST", "/api/duels".to_string()),
            ("GET", "/api/duels/skills?friend=bob".to_string()),
            ("GET", format!("/api/duels/{id}")),
            ("POST", format!("/api/duels/{id}/accept")),
            ("POST", format!("/api/duels/{id}/decline")),
            ("POST", format!("/api/duels/{id}/cancel")),
            ("POST", format!("/api/duels/{id}/start")),
            ("POST", format!("/api/duels/{id}/answer")),
            ("POST", format!("/api/duels/{id}/finish")),
            ("GET", format!("/api/duels/{id}/review")),
            ("POST", format!("/api/duels/{id}/reaction")),
            ("POST", format!("/api/duels/{id}/rematch")),
        ];
        for (method, uri) in &routes {
            let req = Request::builder()
                .method(*method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"friend":"bob","skill_id":1}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        // No message/comment endpoints and no way to edit or delete a duel.
        for (method, uri) in [
            ("POST", format!("/api/duels/{id}/message")),
            ("POST", format!("/api/duels/{id}/comment")),
            ("GET", format!("/api/duels/{id}/messages")),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(&uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(send(req).await.0, StatusCode::NOT_FOUND, "{method} {uri}");
        }
        for (method, uri) in [
            ("PATCH", format!("/api/duels/{id}")),
            ("DELETE", format!("/api/duels/{id}")),
            ("PUT", format!("/api/duels/{id}/reaction")),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(&uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(req).await.0,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn live_endpoints_require_auth() {
        for (method, uri) in [
            ("GET", "/api/live/topics"),
            ("GET", "/api/live/mine"),
            ("GET", "/api/live/open"),
            ("POST", "/api/live"),
            ("GET", "/api/live/ABC234"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}"))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        let req = Request::get("/api/health").body(Body::empty()).unwrap();
        assert_eq!(send(req).await.2["live_matches"], 0);
    }

    /// Cycle 33: every classroom endpoint needs a session; no message/comment routes exist and
    /// the wrong methods are 405.
    #[tokio::test]
    async fn classroom_endpoints_require_auth_and_have_no_text_routes() {
        for (method, uri) in [
            ("GET", "/api/classes"),
            ("POST", "/api/classes/preview"),
            ("POST", "/api/classes/join"),
            ("GET", "/api/classes/assignments"),
            ("DELETE", "/api/classes/1"),
            ("GET", "/api/teacher/classes"),
            ("POST", "/api/teacher/classes"),
            ("GET", "/api/teacher/classes/1"),
            ("PATCH", "/api/teacher/classes/1"),
            ("POST", "/api/teacher/classes/1/code"),
            ("POST", "/api/teacher/classes/1/archive"),
            ("DELETE", "/api/teacher/classes/1/pupils/bob"),
            ("GET", "/api/teacher/classes/1/worlds/numbers"),
            ("GET", "/api/teacher/classes/1/assignments"),
            ("POST", "/api/teacher/classes/1/assignments"),
            ("POST", "/api/teacher/classes/1/assignments/2/close"),
            ("GET", "/api/admin/teachers"),
            ("PUT", "/api/admin/teachers/bob"),
            ("DELETE", "/api/admin/teachers/bob"),
            ("POST", "/api/admin/users/find"),
            ("POST", "/api/admin/users/reset-password"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"code":"K7QX2MPA","name":"5B"}"#))
                .unwrap();
            let (status, _, body) = send(req).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(body["error"], "unauthorized");
        }
        for (method, uri) in [
            ("POST", "/api/classes/1/message"),
            ("GET", "/api/classes/1/pupils"),
            ("POST", "/api/teacher/classes/1/message"),
            ("POST", "/api/teacher/classes/1/pupils/bob/message"),
            ("GET", "/api/users?q=a"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(send(req).await.0, StatusCode::NOT_FOUND, "{method} {uri}");
        }
        for (method, uri) in [
            ("GET", "/api/classes/join"),
            ("GET", "/api/classes/preview"),
            ("PATCH", "/api/classes/1"),
            ("DELETE", "/api/teacher/classes/1"),
            ("GET", "/api/teacher/classes/1/code"),
            ("PATCH", "/api/teacher/classes/1/assignments/2/close"),
            ("POST", "/api/admin/teachers"),
            ("GET", "/api/admin/users/find"),
            ("GET", "/api/admin/users/reset-password"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                send(req).await.0,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn unknown_route_is_contract_json() {
        let req = Request::get("/api/nope").body(Body::empty()).unwrap();
        let (status, _, body) = send(req).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
    }
}
