//! Runtime configuration.

use std::{env, fmt, net::SocketAddr, str::FromStr};

/// Name of the environment variable controlling the listener address.
pub const BIND_ENV: &str = "ZARISH_BIND";

/// Runtime configuration for one server process.
#[derive(Debug, Clone)]
pub struct Config {
    /// Socket address the HTTP listener binds to.
    pub bind: SocketAddr,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: SocketAddr::from(([127, 0, 0, 1], 8080)),
        }
    }
}

impl Config {
    /// Loads configuration from the environment, using the safe local default
    /// when `ZARISH_BIND` is absent.
    pub fn from_env() -> Result<Self, ConfigError> {
        let value = env::var(BIND_ENV).unwrap_or_else(|_| Self::default().bind.to_string());
        let bind = SocketAddr::from_str(&value).map_err(|source| ConfigError::InvalidBind { value, source })?;
        Ok(Self { bind })
    }
}

/// Configuration loading failure.
#[derive(Debug)]
pub enum ConfigError {
    /// The configured bind value is not a valid socket address.
    InvalidBind {
        /// The rejected value.
        value: String,
        /// The parser error.
        source: std::net::AddrParseError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBind { value, .. } => {
                write!(formatter, "{BIND_ENV} must be a socket address, got {value:?}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::Config;
    use std::net::SocketAddr;

    #[test]
    fn default_binds_only_to_localhost() {
        assert_eq!(Config::default().bind, SocketAddr::from(([127, 0, 0, 1], 8080)));
    }
}
