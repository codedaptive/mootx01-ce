// `EstateCoordinator::fact_extraction_source_status`: one source's state from
// the duty's checkpoint.

use queuekit::QueueCheckpointStore;

use super::{failure, stream, work_id, FactExtractionSourceStatus, Progress};
use crate::{
    coordinator::{EstateCoordinator, GeniusLocusKitError},
    handle::EstateHandle,
};

impl EstateCoordinator {
    /// `source_id`'s fact-extraction state from the duty's checkpoint, or
    /// `None` when the duty has not visited it (or the estate has no queue).
    pub fn fact_extraction_source_status(&self, handle: &EstateHandle, source_id: &str)
        -> Result<Option<FactExtractionSourceStatus>, GeniusLocusKitError> {
        self.estate_for_verb(handle).map_err(failure)?;
        let checkpoints = self.dreaming_queues.borrow().get(handle)
            .map(|(queue, _)| QueueCheckpointStore::new(queue)).transpose().map_err(failure)?;
        let Some(checkpoints) = checkpoints else { return Ok(None) };
        let Some(payload) = checkpoints.read(&work_id(source_id), &stream()).map_err(failure)? else { return Ok(None) };
        let state: Progress = serde_json::from_slice(&payload).map_err(failure)?;
        Ok(Some(FactExtractionSourceStatus { outcome: state.outcome, reason: state.reason, recipe_id: state.recipe_id }))
    }
}
