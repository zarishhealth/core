//! `zarish-server` is the ZarishHealth HTTP API.
//!
//! It is published as a library as well as a binary so the desktop application can
//! embed the very same server and let a field laptop serve the API offline.
//! Routing, handlers and the listener land with the server tasks.

pub mod config;
pub mod middleware;
pub mod routes;
pub mod state;
