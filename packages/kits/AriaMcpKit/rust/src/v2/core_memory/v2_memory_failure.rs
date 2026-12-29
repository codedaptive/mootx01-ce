use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct V2MemoryFailure {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub recovery: Option<Value>,
}
