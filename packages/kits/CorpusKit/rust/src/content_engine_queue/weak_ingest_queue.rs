// weak_ingest_queue.rs: `CorpusContentEngine::weak_ingest_queue`, the test
// seam that lets an integration test observe the queue's release.

use super::*;

impl CorpusContentEngine {
    /// A test seam that lets an integration test observe the queue's release.
    #[cfg(feature = "test-seams")]
    pub fn weak_ingest_queue(&self) -> Option<Weak<dyn std::any::Any + Send + Sync>> {
        let guard = self.queue_state().lock().ok()?;
        let queue: Weak<ContentQueue> = Arc::downgrade(&guard.as_ref()?.queue);
        Some(queue)
    }
}
