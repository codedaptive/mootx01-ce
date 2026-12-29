use serde_json::Value;

use super::result_text_contains::result_text_contains;

/// moot_migration_confirm: disqualified branch result.
pub(super) fn hint_for_migration_confirm(result: &Value) -> Option<String> {
    // A disqualified branch result has a non-empty "disqualified" array in
    // the structuredContent data.
    let has_disqualified = result
        .get("structuredContent")
        .and_then(|sc| sc.get("data"))
        .and_then(|d| d.get("disqualified"))
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    // Also catch text-level indicators.
    let text_disqualified = result_text_contains(result, "disqualified");
    if has_disqualified || text_disqualified {
        return Some(
            "One or more migration branches were disqualified. \
             Review the estate state with moot_estate_status before retrying \
             the migration confirmation."
            .to_owned(),
        );
    }
    None
}
