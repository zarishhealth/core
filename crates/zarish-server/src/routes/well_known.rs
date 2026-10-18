//! Server-owned metadata under `/.well-known`.
//!
//! The static site publishes only `/.well-known/security.txt`; the OAuth, API
//! catalog, SMART and MCP documents are served from here.

/// Path of the OAuth authorization server metadata.
pub const OAUTH_AUTHORIZATION_SERVER: &str = "/.well-known/oauth-authorization-server";

/// Path of the API catalog.
pub const API_CATALOG: &str = "/.well-known/api-catalog";

/// Path of the SMART configuration.
pub const SMART_CONFIGURATION: &str = "/.well-known/smart-configuration";

/// Path of the MCP server card.
pub const MCP_SERVER_CARD: &str = "/.well-known/mcp/server-card.json";
