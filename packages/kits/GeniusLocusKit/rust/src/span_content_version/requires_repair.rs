//! Whether a serving-generation span set is repair debt.

use corpus_kit::encoder::spanner;
use synapsekit::vector_store::SpanVectorRow;

use super::span_content_version::span_content_version;

/// Whether a serving-generation span set must be rebuilt before strict
/// recall may treat it as fresh. This covers indexed drawers whose rows are
/// absent, malformed, or stamped with a non-canonical content version.
pub fn requires_repair(
    content: &str,
    expected_dimension: usize,
    max_spans: usize,
    rows: &[SpanVectorRow],
    has_malformed_rows: bool,
) -> bool {
    if has_malformed_rows || rows.is_empty() || rows.len() > max_spans {
        return true;
    }
    let expected = span_content_version(content);
    let word_count = spanner::words(content).len();
    rows.iter().enumerate().any(|(offset, row)| {
        row.index != offset as u32
            || row.int8.len() != expected_dimension
            || !row.scale.is_finite()
            || row.scale <= 0.0
            || row.start_word >= row.end_word
            || row.end_word > word_count
            || row.content_version != expected
    })
}
