// `EstateCoordinator::fact_checkpoints`: mounts the fact-extraction checkpoint
// store for an estate.

use persistence_kit::storage::BackendConfiguration;
use queuekit::QueueCheckpointStore;

use super::failure;
use crate::{
    coordinator::{EstateCoordinator, GeniusLocusKitError},
    handle::EstateHandle,
};

impl EstateCoordinator {
    /// Mount the checkpoint store; frozen handles use transient checkpoints only.
    /// A stale handle (closed or never opened) fails with `EstateNotOpen` and
    /// mounts nothing.
    pub(crate) fn fact_checkpoints(
        &self,
        handle: &EstateHandle,
    ) -> Result<QueueCheckpointStore, GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.ensure_dreaming_queue(handle);
        let map = self.dreaming_queues.borrow();
        let (queue, _) = map
            .get(handle)
            .ok_or_else(|| failure("extraction queue not mounted"))?;
        let checkpoints = QueueCheckpointStore::new(queue).map_err(failure)?;
        if self.is_frozen_handle(handle) {
            return Ok(checkpoints);
        }
        if let Some(storage) = self.storages.get(handle) {
            if !matches!(
                storage.configuration().backend,
                BackendConfiguration::InMemory
            ) && !checkpoints.is_persistent()
            {
                return Err(failure(
                    "fact extraction requires a durable queue for a persistent estate",
                ));
            }
        }
        Ok(checkpoints)
    }
}
