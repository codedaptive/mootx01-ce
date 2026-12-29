//! `body`: a tool result's structured content.

use serde_json::Value;

pub fn body(result: &Value) -> &Value { &result["structuredContent"] }
