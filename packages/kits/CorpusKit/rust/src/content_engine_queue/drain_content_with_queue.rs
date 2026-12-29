// drain_content_with_queue.rs: `CorpusContentEngine::drain_content_with_queue`, a
// drain pass over a given queue (test builds only).

use super::*;

impl CorpusContentEngine {
    // Tests also drain unmounted queues directly. Mounted fixtures must share
    // the same accounting as the public waiter; unmounted ones have no waiter.
    #[cfg(test)]
    pub(super) fn drain_content_with_queue(&self, queue: &ContentQueue) -> CorpusKitResult<ContentDrainPass> {
        let terminal_completions = self
            .queue_state()
            .lock()
            .map_err(|_| {
                CorpusKitError::StoreUnavailable("content queue lock poisoned".into())
            })?
            .as_ref()
            .filter(|state| std::ptr::eq(queue, state.queue.as_ref()))
            .map(|state| Arc::clone(&state.terminal_completions))
            .unwrap_or_default();
        self.drain_content_pass(queue, &terminal_completions, None)
    }
}
