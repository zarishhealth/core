//! Liveness and readiness probes.

/// Liveness probe: the process is up.
pub const LIVEZ: &str = "/livez";

/// Readiness probe: the process can serve traffic, including its store.
pub const READYZ: &str = "/readyz";
