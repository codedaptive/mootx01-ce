use serde_json::Value;

use super::result_has_empty_results::result_has_empty_results;

/// Any recall-lens request (the recall verbs and the moot_lens_* tools): zero results.
pub(super) fn hint_for_lens_zero_results(result: &Value) -> Option<String> {
    if result_has_empty_results(result) {
        return Some(
            "This lens returned zero results. \
             Try adjusting your query, or check moot_list_lenses for \
             available lens options and their required arguments."
            .to_owned(),
        );
    }
    None
}
