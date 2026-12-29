//! `normalized_subject`: the subject column of an S1 or S2 row.

use super::{normalize_value, CandidateRowData};

pub(super) fn normalized_subject(row: &CandidateRowData) -> String {
    row.subject.as_deref().map(normalize_value).unwrap_or_else(|| "-".to_string())
}
