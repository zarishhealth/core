//! Request identifiers.

use axum::{
    body::Body,
    http::{HeaderValue, Request},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

/// Header carrying the request identifier.
pub const HEADER: &str = "x-request-id";

/// Adds a fresh UUIDv7 request identifier to every response.
pub async fn set(request: Request<Body>, next: Next) -> Response {
    let request_id = Uuid::now_v7().to_string();
    let mut response = next.run(request).await;
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        response.headers_mut().insert(HEADER, value);
    }
    response
}
