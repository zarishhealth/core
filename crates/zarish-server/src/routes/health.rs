//! Liveness and readiness probes.

use axum::{extract::State, http::StatusCode};

use crate::state::AppState;

/// Liveness probe: the process is up.
pub const LIVEZ: &str = "/livez";

/// Readiness probe: the process can serve traffic, including its store.
pub const READYZ: &str = "/readyz";

/// Returns success when the process can accept liveness probes.
pub async fn livez() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// Returns success only after the application state is initialized.
pub async fn readyz(State(state): State<AppState>) -> StatusCode {
    if state.is_ready() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}
