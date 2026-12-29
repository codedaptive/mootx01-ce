//! `render_s1_row`: one six-column S1 row.

use super::normalized_best_span::normalized_best_span;
use super::normalized_subject::normalized_subject;
use super::ssc_text::ssc_text;
use super::{CandidateRowData, SEP};

/// Render one S1 row (six fixed columns). The score is mandatory;
/// pass the actual score value — callers must not omit it.
///
/// Column order: uuid · subject · bestSpan · sscFacts · eventTime · score%.4f
pub fn render_s1_row(row: &CandidateRowData) -> String {
    let subject_text = normalized_subject(row);
    let span_text = normalized_best_span(row, &subject_text);
    let ssc = ssc_text(row);
    let score_text = format!("{:.4}", row.score.unwrap_or(0.0));
    [row.id.as_str(), &subject_text, &span_text, &ssc,
     &row.event_time, &score_text].join(SEP)
}
