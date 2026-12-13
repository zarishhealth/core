//! State shared by every route handler.

use crate::{
    config::Config,
    routes::api_v1::{PatientStore, SharedPatientStore},
};

/// The value handed to the router.
#[derive(Debug, Clone)]
pub struct AppState {
    /// The configuration this process started with.
    pub config: Config,
    /// The patient persistence port for the current runtime.
    pub store: SharedPatientStore,
    ready: bool,
}

impl AppState {
    /// Builds state that is not ready until its dependencies have initialized.
    #[must_use]
    pub fn new(config: Config) -> Self {
        Self {
            config,
            store: std::sync::Arc::new(tokio::sync::RwLock::new(PatientStore::default())),
            ready: false,
        }
    }

    /// Returns whether the server can safely receive application traffic.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// Marks the state ready after migrations and required dependencies succeed.
    #[must_use]
    pub fn mark_ready(mut self) -> Self {
        self.ready = true;
        self
    }
}
