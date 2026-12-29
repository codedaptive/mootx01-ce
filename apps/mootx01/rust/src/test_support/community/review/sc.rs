//! `sc`: a tool result's structured content.

use serde_json::Value;

pub fn sc(v: Value) -> Value { v["structuredContent"].clone() }
