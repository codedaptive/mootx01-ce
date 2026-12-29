use serde_json::Value;

use super::result_text_contains::result_text_contains;

/// moot_file_memory: content over 4,000 characters or duplicate result.
pub(super) fn hint_for_file_memory(content: &str, result: &Value) -> Option<String> {
    // Trigger: content over 4,000 characters (checked on the decoded request).
    if content.chars().count() > 4_000 {
        return Some(
            "Content over 4,000 characters is harder to recall precisely. \
             Consider splitting into smaller, focused memories so each one \
             surfaces on the right query."
            .to_owned(),
        );
    }
    // Trigger: duplicate result (checked on the operation result).
    if result_text_contains(result, "duplicate") || result_text_contains(result, "already filed") {
        return Some(
            "This content may duplicate an existing memory. \
             Use moot_memory_search to find and review existing entries \
             before filing again."
            .to_owned(),
        );
    }
    None
}
