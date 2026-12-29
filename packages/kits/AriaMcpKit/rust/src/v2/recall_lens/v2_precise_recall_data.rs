use serde::Serialize;
use serde_json::Value;

/// The operation-specific v2 projection for a directly called lower recipe.
/// Each row comes from the typed drawer and match values, never a rendered
/// response.  `results` deliberately uses the S1 row vocabulary documented by
/// the frozen recall output schema.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2PreciseRecallData {
    pub results: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Value>,
}
