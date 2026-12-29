use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The projection contract for a typed operation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct V2ResultProjection {
    /// The data shape is operation-specific rather than a forced memory row.
    pub output_schema: Value,
    /// True when the result can produce compact text alongside structured data.
    pub compact_text: bool,
}
