//! `normalized_best_span`: the third (best-span) column of an S1 or S2 row.

use super::CandidateRowData;
use crate::column_three_text::column_three_text;

pub(super) fn normalized_best_span(row: &CandidateRowData, subject_normalized: &str) -> String {
    match column_three_text(row) {
        Some(normalized) if !normalized.is_empty() && normalized != subject_normalized => normalized,
        _ => "-".to_string(),
    }
}
