//! `column_three_text.rs`
//!
//! Column 3 text for S1/S2 candidate rows, before the subject rule.
//! Tested through the renderers: span_text_row_tests.

use crate::result_composer::{normalize_value, truncate_first_sentence, CandidateRowData};

/// Column 3 before the subject rule: the normalized span text when it is
/// non-empty, else `best_span`'s first sentence; `None` when neither exists.
pub(crate) fn column_three_text(row: &CandidateRowData) -> Option<String> {
    row.span_text
        .as_deref()
        .map(normalize_value)
        .filter(|span| !span.is_empty())
        .or_else(|| row.best_span.as_deref().map(truncate_first_sentence))
}
