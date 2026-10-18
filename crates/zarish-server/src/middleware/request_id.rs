//! Request identifiers.
//!
//! Every request gets an identifier that appears in the response and in the audit
//! trail. It is a UUIDv7 and never derived from personal data.

/// Header carrying the request identifier.
pub const HEADER: &str = "x-request-id";
