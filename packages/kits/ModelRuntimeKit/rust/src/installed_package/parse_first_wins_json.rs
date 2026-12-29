use serde_json::Value;
use super::FirstWinsValue;

/// Parse `bytes` as JSON with first-wins objects (`FirstWinsValue`).
pub fn parse_first_wins_json(bytes: &[u8]) -> Option<Value> {
    serde_json::from_slice::<FirstWinsValue>(bytes).ok().map(|v| v.0)
}
