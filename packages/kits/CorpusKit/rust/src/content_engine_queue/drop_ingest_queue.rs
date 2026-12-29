use super::*;

impl CorpusContentEngine {
    pub fn drop_ingest_queue(&self) {
        let (taken, duty) = {
            let mut guard = match self.queue_state().lock() {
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
                join_unless_current(worker);
            }
        }
    }
}
