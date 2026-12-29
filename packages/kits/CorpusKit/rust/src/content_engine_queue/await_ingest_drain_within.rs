// await_ingest_drain_within.rs: `CorpusContentEngine::await_ingest_drain_within`, the drain
// barrier with a caller-chosen no-progress window.

use super::*;

impl CorpusContentEngine {
    /// Block until the encode stream fully drains and its terminal writes commit,
    /// then publish the resident vector index. `window` bounds a wait without
    /// observable drain progress, not total batch duration. Two things re-arm it:
    /// a committed outstanding count below every earlier trusted reading of the
    /// current attempt, and, once it has expired, completed jobs or phases of a batch
    /// that completed one, counted since the attempt began and only after the most
    /// recent busy-failed pass. A terminal reply alone never re-arms it. Work/phase
    /// ticks are process-local. Returns `DrainTimeout` with the stream's outstanding
    /// depths when neither queue depth nor drain work progresses, and returns
    /// immediately when no queue is mounted.
    pub fn await_ingest_drain_within(&self, window: Duration) -> CorpusKitResult<()> {
        let (queue, terminal_completions) = {
            let guard = self.queue_state().lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("content queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => (Arc::clone(&s.queue), Arc::clone(&s.terminal_completions)),
                None => return Ok(()),
            }
        };
        loop {
            let mark = self.drain_progress.load(Ordering::Acquire);
            match terminal_completions.await_committed(&queue, window) {
                Ok(()) => return self.publish_vector_index(),
                Err(QueueError::DrainTimeout { .. })
                    if self.has_drain_progress_since(mark) =>
                {
                    continue;
                }
                Err(error) => return Err(drain_await_error(error, "content drain await")),
            }
        }
    }
}
