//! `selected_recipe`: the standalone Arctic selected-Tiny recipe.
use fact_extraction_kit_providers::arctic_selector::SPAN_RULE_VERSION;

/// The standalone Arctic selected-Tiny recipe (the extractor spec's
/// `schema_version`, part of the fact workflow recipe): the Tiny recipe
/// version, the span rule the selector splits with, and the template library
/// digest. A change to any of them re-extracts; the span rule is
/// `arctic_selector::SPAN_RULE_VERSION`.
pub(super) fn selected_recipe(digest: &str) -> String {
    format!("arctic-selected-tiny-v2:{SPAN_RULE_VERSION}:{digest}")
}
