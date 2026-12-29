// brain/duty_queue/estate_coordinator_duty_checkpoint_targets.rs — the two
// files a duty's writes commit to and their WAL bound.

use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// The estate file's storage and the queue file's checkpoint store, the two files a duty's
    /// writes commit to, and the WAL bound they are deferred to (`DUTY_CHECKPOINT_WAL_PAGES`
    /// unless a test set it lower): what `with_deferred_duty_checkpoints` brackets.
    pub(crate) fn duty_checkpoint_targets(&self, handle: &EstateHandle)
        -> (Option<std::sync::Arc<dyn persistence_kit::Storage>>, Option<queuekit::QueueCheckpointStore>, i64) {
        (self.storages.get(handle).cloned(), self.fact_checkpoints(handle).ok(), self.duty_checkpoint_wal_pages.get())
    }
}
