use serde::Serialize;
use serde_json::Value;

/// Shared compact projection used by the six direct recipe adapters. Each
/// result is built from typed drawer/match values, never from a rendered response.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2RecipeRecallData {
    pub results: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "capabilities")]
    pub metadata: Option<Value>,
}
