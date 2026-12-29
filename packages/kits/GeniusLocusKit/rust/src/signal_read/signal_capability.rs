// signal_read/signal_capability.rs — SignalCapability, one signal an estate can serve.

use super::SignalKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalCapability {
    pub kind: SignalKind, pub model: String,
    #[serde(rename = "resolvedModelID")] pub resolved_model_id: String,
    pub supported_scopes: Vec<String>, pub result_kind: String, pub availability: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub reason: Option<String>,
}
