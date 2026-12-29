use super::*;

impl CorpusContentEngine {
    pub fn set_drain_lease_observer(
        &self,
        observer: Option<Arc<dyn Fn(ContentDrainLeaseObservation) + Send + Sync>>,
    ) {
        let trace = &self.lease_trace;
        let mut snapshot = trace.snapshot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *snapshot = ContentDrainLeaseObservation::default();
        *trace.observer.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = observer;
    }
}
