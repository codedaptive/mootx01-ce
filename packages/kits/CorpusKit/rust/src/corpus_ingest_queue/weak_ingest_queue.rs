// weak_ingest_queue.rs: `Corpus::weak_ingest_queue`, the test seam that lets an integration test
// observe the queue's release.

use super::*;

impl Corpus {
    /// A test seam that lets an integration test observe the queue's release.
    #[cfg(feature = "test-seams")]
    pub fn weak_ingest_queue(&self) -> Option<Weak<dyn std::any::Any + Send + Sync>> {
        let guard = self.ingest_queue.lock().ok()?;
        let queue: Weak<IngestQueue> = Arc::downgrade(&guard.as_ref()?.queue);
        Some(queue)
    }
}
