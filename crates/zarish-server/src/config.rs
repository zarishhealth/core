//! Runtime configuration.

/// Runtime configuration for one server process.
///
/// Values come from the environment and, when present, from the site profile.
#[derive(Debug, Clone)]
pub struct Config {
    /// Socket address the HTTP listener binds to.
    pub bind: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1:8080".to_owned(),
        }
    }
}
