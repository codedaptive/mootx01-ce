// brain/span_encode_duty/estate_span_context.rs — the production read and mark
// seam: the estate itself.
//
// The estate as the duty reads and marks it. `EstateCoordinator::run_span_encode_batch`
// composes it with `VectorStoreSpanWriter` once per signal fire.

use locus_kit::estate::Estate;

use super::SpanEncodeContext;

pub struct EstateSpanContext<'a> {
    pub estate: &'a Estate,
    /// The instant (epoch milliseconds) every bit-27 mark in the batch is
    /// stamped with.
    pub now_millis: i64,
}

impl SpanEncodeContext for EstateSpanContext<'_> {
    /// The next `limit` work items straight from LocusKit's
    /// `span_index_debt_batch`: active, non-empty, bit 27 clear, ordered
    /// by id, filtered in storage, so each batch reads only pending drawers
    /// rather than walking every active drawer and testing bit 27 here.
    fn pending_span_encode_batch(&self, limit: usize) -> Result<Vec<(String, String)>, String> {
        let drawers = self.estate.span_index_debt_batch(limit, None).map_err(|e| e.to_string())?;
        Ok(drawers.into_iter().map(|d| (d.id, d.content)).collect())
    }

    fn set_span_indexed(&self, drawer_id: &str, indexed: bool) -> Result<(), String> {
        // Bit 27 is set here and cleared by the content write and by
        // `EncoderModelStore::activate` (sheet §5); the duty never clears it.
        if !indexed {
            return Ok(());
        }
        self.estate.set_span_indexed_at(drawer_id, self.now_millis).map(|_| ()).map_err(|e| e.to_string())
    }

    fn live_span_encode_content(&self, drawer_id: &str) -> Result<Option<String>, String> {
        // `drawer_by_id` returns tombstoned rows unfiltered; the tombstone
        // stamp is the erase signal, the (zeroed) content is not consulted.
        let drawer = self.estate.drawer_by_id(drawer_id).map_err(|e| e.to_string())?;
        Ok(drawer
            .filter(|d| d.tombstoned_at.is_none())
            .map(|d| d.content))
    }
}
