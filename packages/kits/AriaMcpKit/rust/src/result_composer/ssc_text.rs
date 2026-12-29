//! `ssc_text`: the sscFacts column of an S1 or S2 row.

use super::{normalize_value, CandidateRowData};

pub(super) fn ssc_text(row: &CandidateRowData) -> String {
    // Normalize for the same reason as subject and bestSpan: an sscFacts value
    // containing a newline or the separator (U+00B7) would split the row or
    // add ghost columns. normalize_value maps both to safe substitutes.
    normalize_value(row.ssc_facts.as_deref().unwrap_or("-"))
}
