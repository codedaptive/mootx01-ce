//! `EstateCoordinator::arm_transient_encode_ingest_failures`: Arm a transient encode-ingest failure
//! injector on the estate's `CorpusContentEngine` (test seam).

use super::*;

impl EstateCoordinator {
    /// Arm a transient encode-ingest failure injector on the estate's
    /// `CorpusContentEngine` (test seam). Each source's FIRST ingest attempt fails once; the retry
    /// then succeeds — a transient fault that clears, exercising the at-least-
    /// once bounded-retry path in CorpusKit. This forwards to
    /// `CorpusContentEngine::arm_ingest_failure_hook`. Returns a shared counter
    /// of the failures injected so far, or `None` (nothing armed) when no Corpus
    /// is registered for the handle.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn arm_transient_encode_ingest_failures(
        &self, handle: &EstateHandle,
    ) -> Option<std::sync::Arc<std::sync::atomic::AtomicUsize>> {
        use std::collections::HashSet;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};
        let corpus = self.corpus_for(handle)?;
        let injected = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&injected);
        let failed: Mutex<HashSet<String>> = Mutex::new(HashSet::new());
        corpus.arm_ingest_failure_hook(Some(Box::new(move |source_id: &str| {
            let mut set = failed.lock().expect("transient-failure set lock");
            // insert() returns true the FIRST time this source is seen.
            if set.insert(source_id.to_string()) {
                counter.fetch_add(1, Ordering::SeqCst);
                // Simulate a transient fault on the first attempt: not a
                // busy store, so it spends one of the job's attempts.
                Err(corpus_kit::CorpusKitError::StoreUnavailable(
                    "injected transient index failure".to_string(),
                ))
            } else {
                Ok(())
            }
        })));
        Some(injected)
    }
}
