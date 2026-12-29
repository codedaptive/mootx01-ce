use super::*;

impl FederationSyncEngine {
    /// Signal every observer worker to stop and join all except the current thread. Idempotent.
    pub(super) fn stop_observers(&mut self) {
        self.state.observer_stop.store(true, Ordering::Release);
        let current_thread = std::thread::current().id();
        for handle in self.state.observer_workers.drain(..) {
            // A consumer callback can release the engine from an observer worker.
            if handle.thread().id() == current_thread {
                continue;
            }
            // The bounded receive wait lets idle workers observe cancellation.
            let _ = handle.join();
        }
    }
}
