//! The MCP host.
//!
//! The profile is stateless: no session id and no initialize handshake, and every
//! request carries `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name`.

/// Base path of the MCP host.
pub const BASE_PATH: &str = "/mcp";

/// Request header carrying the protocol version.
pub const PROTOCOL_VERSION_HEADER: &str = "MCP-Protocol-Version";

/// Request header carrying the method.
pub const METHOD_HEADER: &str = "Mcp-Method";

/// Request header carrying the tool or resource name.
pub const NAME_HEADER: &str = "Mcp-Name";
