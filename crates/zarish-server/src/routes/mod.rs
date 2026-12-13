//! Route modules.
//!
//! The public surface is `/fhir` for FHIR R5, `/api/v1` for JSON, `/mcp` for the
//! stateless MCP host, and the server-owned metadata under `/.well-known`.

use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::{middleware::request_id, state::AppState};

pub mod api_v1;
pub mod fhir;
pub mod health;
pub mod mcp;
pub mod well_known;

/// Builds the HTTP application with the routes implemented by this server slice.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route(health::LIVEZ, get(health::livez))
        .route(health::READYZ, get(health::readyz))
        .route("/api/v1/patients", post(api_v1::register).get(api_v1::search))
        .route("/api/v1/patients/{patient_id}", get(api_v1::read))
        .with_state(state)
        .layer(middleware::from_fn(request_id::set))
}
