// enqueue_change.rs: `CorpusContentEngine::enqueue_change`, enqueueing one content change
// reference through `enqueue_change_batch` (enqueue_change_batch.rs).

use super::*;

impl CorpusContentEngine {
    /// Enqueue one content change reference. Mounts on demand.
    ///
    /// `write_instant_millis` is the instant of this enqueue write. It feeds only
    /// the queue stamp (`submitted_at`). It is not the record's filed date: the
    /// drain files every vector at the record's own `filed_at_millis`, resolved by
    /// ID at work time, and the job payload carries no date.
    pub fn enqueue_change(
        self: &Arc<Self>,
        job: &ContentIndexJob,
        write_instant_millis: i64,
    ) -> CorpusKitResult<()> {
        self.enqueue_change_batch(&[(job.clone(), write_instant_millis)])
    }
}
