// brain/span_encode_duty/span_encode_batch_result.rs — the outcome of one
// span-encode batch.

use super::SpanEncodeFailureKind;

/// Outcome of one `encode_batch_with` invocation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanEncodeBatchResult {
    /// Drawers whose span rows were written and bit 27 set.
    pub encoded: usize,
    /// Drawers skipped: empty content, or the drawer was erased or rewritten
    /// between the pending read and the span write (the liveness recheck).
    pub skipped: usize,
    /// Drawers whose encoding failed (bit 27 stays clear for retry).
    pub failed: usize,
    pub encoded_source_ids: Vec<String>,
    pub first_failure: Option<SpanEncodeFailureKind>,
    pub gave_way: bool,
}
