use super::*;

impl Corpus {
    pub fn drop_ingest_queue(&self) {
        let (taken, duty) = {
            let mut guard = match self.ingest_queue.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            let duty = self.rebuild_duty.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
            (guard.take(), duty)
        };
        if let Some(duty) = duty {
            duty.stop();
        }
        if let Some(mut state) = taken {
            state.stop.store(true, Ordering::SeqCst);
            if let Some(worker) = state.worker.take() {
                crate::content_engine_queue::join_unless_current(worker);
            }
            if let Some(worker) = state.worker_import.take() {
                crate::content_engine_queue::join_unless_current(worker);
            }
        }
    }
}
