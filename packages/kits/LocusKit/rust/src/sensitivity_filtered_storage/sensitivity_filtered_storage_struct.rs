use super::*;

/// `Storage` wrapper that applies a shared sensitivity ceiling to sync writes
/// and outbound changes, with retraction fan-out to live drawers subscriptions.
pub struct SensitivityFilteredStorage {
    /// The seam every admitted row meets.
    pub(super) base: Arc<InboundSyncStorage>,
    /// Raw tier shared by handles taken before or after a ceiling change.
    pub(super) ceiling: Arc<AtomicI64>,
    pub(super) retractions: Arc<Mutex<RetractionHub>>,
}
