use super::selector_failure::selector_failure;
use crate::arctic_selector::{check_standalone_source_window, WordPieceIds};
use fact_extraction_kit::FactExtractionError;

pub(crate) fn check_selector_source_window(ids: &WordPieceIds, text: &str) -> Result<(), FactExtractionError> {
    check_standalone_source_window(ids.ids(text).map_err(selector_failure)?.len())
}

#[cfg(test)]
#[path = "check_selector_source_window_tests.rs"]
mod tests;
