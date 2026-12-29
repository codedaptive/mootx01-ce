#[derive(Debug, Clone, PartialEq)]
pub struct JSONRPCError {
    pub code: i64,
    pub message: String,
    pub data: Option<serde_json::Value>,
}
