//! `decode_tags_json`: JSON TEXT back to a tag map.

use std::collections::BTreeMap;

/// Decode a JSON TEXT string back to BTreeMap<String, String>.
/// Returns an empty map on parse failure.
pub(crate) fn decode_tags_json(json: &str) -> BTreeMap<String, String> {
    serde_json::from_str(json).unwrap_or_default()
}
