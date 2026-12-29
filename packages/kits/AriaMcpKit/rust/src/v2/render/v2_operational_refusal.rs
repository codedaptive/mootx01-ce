use serde_json::Value;

/// Expected operational failure after a tool has been selected.
#[derive(Debug, Clone, PartialEq)]
pub struct V2OperationalRefusal {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub recovery: Option<Value>,
}
