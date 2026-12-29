use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Typed help information owned by one operation descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct V2HelpMetadata {
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intents: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<Value>,
}
