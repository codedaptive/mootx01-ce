// brain/span_encode_duty/span_encode_context.rs — the bit-27 read and mark
// seam over the estate.

/// Bit-27 read/mark seam over the estate (production: `EstateSpanContext`).
/// Tests inject a fake; production wraps `Estate::pending_span_encode_batch`
/// and `Estate::set_span_indexed_at`.
pub trait SpanEncodeContext: Send + Sync {
    /// Return up to `limit` drawer IDs + content tuples with bit 27 clear.
    fn pending_span_encode_batch(&self, limit: usize) -> Result<Vec<(String, String)>, String>;
    /// Set or clear bit 27 (`span_indexed`) for one drawer.
    fn set_span_indexed(&self, drawer_id: &str, indexed: bool) -> Result<(), String>;
    /// The drawer's content as stored NOW, or `None` when the drawer is
    /// missing or tombstoned. Read immediately before the span write so an
    /// erase or content write that landed after the pending snapshot is
    /// honoured (the liveness recheck).
    fn live_span_encode_content(&self, drawer_id: &str) -> Result<Option<String>, String>;
}
