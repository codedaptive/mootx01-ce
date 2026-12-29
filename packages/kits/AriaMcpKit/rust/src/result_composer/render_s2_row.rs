//! `render_s2_row`: one five-column S2 row.

use super::normalized_best_span::normalized_best_span;
use super::normalized_subject::normalized_subject;
use super::ssc_text::ssc_text;
use super::{CandidateRowData, SEP};

/// Render one S2 row (five fixed columns, no score).
///
/// Column order: uuid · subject · bestSpan · sscFacts · eventTime
pub fn render_s2_row(row: &CandidateRowData) -> String {
    let subject_text = normalized_subject(row);
    let span_text = normalized_best_span(row, &subject_text);
    let ssc = ssc_text(row);
    [row.id.as_str(), &subject_text, &span_text, &ssc,
     &row.event_time].join(SEP)
}
