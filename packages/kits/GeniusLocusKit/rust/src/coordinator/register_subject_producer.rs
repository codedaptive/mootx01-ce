//! `EstateCoordinator::register_subject_producer`: Register (or replace) the subject producer for
//! `handle`.

use super::*;

impl EstateCoordinator {
    /// Register (or replace) the subject producer for `handle`.
    /// The subject_backfill drain lane renders from the next
    /// `drain_statuses_at` call on; `subject_backfill_sweep` becomes
    /// runnable. DARK-LANE default: nothing calls this in production
    /// Rust until a model exists; tests inject stubs.
    pub fn register_subject_producer(
        &mut self,
        handle: &EstateHandle,
        producer: Arc<dyn SubjectProducer>,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.subject_producers.insert(*handle, producer);
        Ok(())
    }
}
