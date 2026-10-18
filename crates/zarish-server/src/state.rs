//! State shared by every route handler.

use crate::config::Config;

/// The value handed to the router.
#[derive(Debug, Clone)]
pub struct AppState {
    /// The configuration this process started with.
    pub config: Config,
}

impl AppState {
    /// Builds the state for a process.
    #[must_use]
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}
