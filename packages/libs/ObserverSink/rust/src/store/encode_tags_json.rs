//! `encode_tags_json`: a tag map to its JSON TEXT (OBSERVERSINK_SPEC §4.1).

use std::collections::BTreeMap;

/// Encode a BTreeMap<String, String> tag map to JSON TEXT.
///
/// The bytes are the contract in OBSERVERSINK_SPEC §4.1. Keys come out in
/// BTreeMap order, which for `String` is UTF-8 byte order. serde_json does not
/// escape `/`. The Swift port's encoder writes the same bytes.
pub(crate) fn encode_tags_json(tags: &BTreeMap<String, String>) -> String {
    if tags.is_empty() {
        return "{}".to_string();
    }
    serde_json::to_string(tags).unwrap_or_else(|_| "{}".to_string())
}
