use super::*;

impl CorpusContentEngine {
    pub fn drain_content_queue_once(&self) -> CorpusKitResult<usize> {
        let (queue, terminal_completions) = {
            let guard = self.queue_state().lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("content queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => (Arc::clone(&s.queue), Arc::clone(&s.terminal_completions)),
                None => return Ok(0),
            }
        };
        match self.drain_content_pass(&queue, &terminal_completions, None) {
            Ok(pass) => Ok(pass.claimed - pass.deferred_busy),
            Err(e) if e.is_store_busy() => Ok(0),
            Err(e) => Err(e),
        }
    }
}
