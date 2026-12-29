use super::*;

/// The ceiling's row store: sync-tagged inserts and upserts pass [`admit`],
/// `delete_sync` is guarded, every other call forwards to the seam's rows.
/// Caller-initiated writes are gated at the verb layer at capture time, not
/// here.
pub(super) struct CeilingRows {
    pub(super) base: Arc<dyn RowStore>,
    pub(super) ceiling: Arc<AtomicI64>,
}
