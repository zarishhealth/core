//! Route modules.
//!
//! The public surface is `/fhir` for FHIR R5, `/api/v1` for JSON, `/mcp` for the
//! stateless MCP host, and the server-owned metadata under `/.well-known`.

pub mod api_v1;
pub mod fhir;
pub mod health;
pub mod mcp;
pub mod well_known;
