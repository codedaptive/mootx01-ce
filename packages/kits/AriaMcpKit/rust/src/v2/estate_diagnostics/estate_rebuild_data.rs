use serde::Serialize;

use super::EstateRebuildState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateRebuildData {
    pub state: EstateRebuildState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matrix: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_maintenance: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<serde_json::Value>,
}
