//! `zarish-server` is the ZarishHealth HTTP API.

pub mod config;
pub mod middleware;
pub mod routes;
pub mod state;

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{config::Config, routes::app, state::AppState};

    #[tokio::test]
    async fn livez_returns_no_content_and_a_uuidv7_request_id() {
        let response = app(AppState::new(Config::default()))
            .oneshot(Request::get("/livez").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NO_CONTENT);
        let request_id = response.headers().get("x-request-id").unwrap();
        let parsed = Uuid::parse_str(request_id.to_str().unwrap()).unwrap();
        assert_eq!(parsed.get_version_num(), 7);
    }

    #[tokio::test]
    async fn readyz_rejects_traffic_before_dependencies_are_ready() {
        let response = app(AppState::new(Config::default()))
            .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn readyz_accepts_traffic_after_state_is_ready() {
        let response = app(AppState::new(Config::default()).mark_ready())
            .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), axum::http::StatusCode::NO_CONTENT);
    }
}
