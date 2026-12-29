use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CognitionToolDescriptor {
    pub name: String,
    pub description: String,
    /// Full input schema (JSON Schema object with "required" array and
    /// "properties"). Present in verbose mode only; omitted in terse mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_schema: Option<Value>,
    /// Declared output schema for this operation. Present in verbose mode
    /// only; omitted in terse mode so callers are not burdened with the
    /// schema object when they only need the name list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<Value>,
}
