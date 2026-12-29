use serde_json::Value;

use super::result_text_contains::result_text_contains;

/// moot_link_memories: unresolved IDs.
pub(super) fn hint_for_link_memories(result: &Value) -> Option<String> {
    if result_text_contains(result, "unresolved") || result_text_contains(result, "not found") {
        return Some(
            "One or more memory IDs could not be resolved. \
             Use moot_memory_search to verify the IDs before linking."
            .to_owned(),
        );
    }
    None
}
