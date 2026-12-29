use super::*;

impl StorageObserver for CeilingObserver {
    fn observe(&self, table: &str, events: BTreeSet<StorageEvent>) -> StorageResult<Receiver<TableChange>> {
        let upstream = self.base.observe(table, events)?;
        let (output, receiver) = channel();
        let subscription = (table == "drawers").then(|| {
            self.retractions.lock().unwrap_or_else(|poison| poison.into_inner()).register(output.clone())
        });
        let storage = self.storage.clone();
        let ceiling = self.ceiling.clone();
        let retractions = self.retractions.clone();
        let worker = std::thread::Builder::new().name(format!("LocusKit-ceiling-{table}")).spawn(move || {
            for change in upstream {
                let Some(storage) = storage.upgrade() else { break };
                if let Some(change) = filter_change(change, &*storage.row_store(), &ceiling) {
                    if output.send(change).is_err() {
                        break;
                    }
                }
            }
            // Drop the hub's sender as well as the worker's so upstream closure
            // disconnects this output even while other subscriptions stay live.
            if let Some(id) = subscription {
                retractions.lock().unwrap_or_else(|poison| poison.into_inner()).outputs.remove(&id);
            }
        });
        if let Err(error) = worker {
            if let Some(id) = subscription {
                self.retractions.lock().unwrap_or_else(|poison| poison.into_inner()).outputs.remove(&id);
            }
            return Err(StorageError::BackendUnavailable { reason: format!("ceiling observer worker: {error}") });
        }
        Ok(receiver)
    }

    fn observe_blobs(&self) -> Receiver<BlobChange> { self.base.observe_blobs() }
    fn observe_dirty_chain(&self) -> Receiver<DirtyChainEvent> { self.base.observe_dirty_chain() }
}
