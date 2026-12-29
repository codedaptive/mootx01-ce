use serde_json::Value;

/// Returns true when the result's structuredContent data contains an empty
/// "results" array. Used for moot_memory_search and any-lens triggers.
pub(super) fn result_has_empty_results(result: &Value) -> bool {
    result
        .get("structuredContent")
        .and_then(|sc| sc.get("data"))
        .and_then(|d| d.get("results"))
        .and_then(|r| r.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}
