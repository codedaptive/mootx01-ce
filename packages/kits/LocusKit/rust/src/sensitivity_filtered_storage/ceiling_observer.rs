use super::*;

/// Filters table changes and merges retractions into drawers outputs. Workers
/// borrow the seam per event, not while waiting for upstream changes. Upstream
/// disconnection (or a failed seam upgrade) finishes and deregisters the output.
/// Consumer-drop and forwarding-thread limits are stated in the module doc.
pub(super) struct CeilingObserver {
    pub(super) base: Arc<dyn StorageObserver>,
    pub(super) storage: Weak<InboundSyncStorage>,
    pub(super) ceiling: Arc<AtomicI64>,
    pub(super) retractions: Arc<Mutex<RetractionHub>>,
}
