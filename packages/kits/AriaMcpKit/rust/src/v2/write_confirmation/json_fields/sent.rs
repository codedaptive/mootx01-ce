use serde_json::Value;

/// Whether the caller sent `key` (an absent key was omitted).
pub(in crate::v2::write_confirmation) fn sent(arguments: &Value, key: &str) -> bool {
    arguments.get(key).is_some()
}
