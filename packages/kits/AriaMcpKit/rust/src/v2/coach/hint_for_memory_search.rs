use serde_json::Value;

use crate::v2::core_memory::V2SearchTarget;

use super::result_has_empty_results::result_has_empty_results;

/// moot_memory_search: no query, query over 200 characters, or zero results.
pub(super) fn hint_for_memory_search(target: &V2SearchTarget, result: &Value) -> Option<String> {
    // Trigger: query over 200 characters (checked on the decoded request).
    // The decoder requires either query or near, so "no query" is a decode error
    // and cannot reach this path. The long-query trigger is the active
    // check for moot_memory_search on v2.
    if let V2SearchTarget::Query(q) = target {
        if q.chars().count() > 200 {
            return Some(
                "Queries over 200 characters reduce recall precision. \
                 Try a shorter, focused term — the estate ranks by relevance, \
                 so fewer, sharper words usually beat a long description."
                .to_owned(),
            );
        }
    }
    // Trigger: zero results (checked on the operation result).
    if result_has_empty_results(result) {
        return Some(
            "No memories matched. File content with moot_file_memory first, \
             then search with a focused term."
            .to_owned(),
        );
    }
    None
}
