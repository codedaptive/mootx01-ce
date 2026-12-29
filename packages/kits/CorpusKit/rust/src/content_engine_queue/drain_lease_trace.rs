use super::*;

#[derive(Default)]
pub(crate) struct DrainLeaseTrace {
    pub(super) snapshot: Mutex<ContentDrainLeaseObservation>,
    #[cfg(test)]
    pub(super) changed: std::sync::Condvar,
    #[cfg(feature = "test-seams")]
    pub(super) observer: Mutex<Option<Arc<dyn Fn(ContentDrainLeaseObservation) + Send + Sync>>>,
}

impl DrainLeaseTrace {
    pub(super) fn publish(&self, update: impl FnOnce(&mut ContentDrainLeaseObservation)) {
        let mut snapshot = self.snapshot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        update(&mut snapshot);
        #[cfg(test)]
        self.changed.notify_all();
        #[cfg(feature = "test-seams")]
        {
            let observer = self.observer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            let observation = *snapshot;
            drop(snapshot);
            if let Some(observer) = observer {
                observer(observation);
            }
        }
    }
}
