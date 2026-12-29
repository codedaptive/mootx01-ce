use super::BackendConfig;
use serde::Deserialize;

/// Top-level bridge config: two named backends and which starts as primary.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BridgeConfig {
    #[serde(rename = "backendA")]
    pub backend_a: BackendConfig,
    #[serde(rename = "backendB")]
    pub backend_b: BackendConfig,
    /// The `name` of the backend that starts as primary. Must equal one of the
    /// backend names, else `ConfigError::UnknownPrimary`.
    pub primary: String,
}
