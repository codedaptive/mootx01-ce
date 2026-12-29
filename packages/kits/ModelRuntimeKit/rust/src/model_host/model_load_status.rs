use serde::{Deserialize, Serialize};
use super::{ModelComputeUnit, ModelLoadState};

/// One model's load state: `unit` is where it runs (absent while waiting or
/// off), `reason` why it is lower, waiting or off.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelLoadStatus {
    /// The model: its model id, or a package id for a backend.
    pub model: String,
    /// Where it stands.
    pub state: ModelLoadState,
    /// Where it runs; absent while waiting or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<ModelComputeUnit>,
    /// Why it is lower, waiting or off; absent when running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}
