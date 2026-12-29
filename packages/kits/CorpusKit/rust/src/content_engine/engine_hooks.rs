// engine_hooks.rs: `CorpusContentEngine` the standalone `ingest`, the queue plumbing accessors, the on-encoded and ingest-failure hooks, the encode speed, the training-path decision seam and `embed_concurrency_cap`.

use super::*;

impl CorpusContentEngine {
    /// STANDALONE convenience: put canonical text and index it in one call.
    /// Attached mode rejects content mutation through CorpusKit.
    pub fn ingest(&self, text: &str, content_id: &str, now_millis: i64) -> CorpusKitResult<()> {
        if !self.configuration.allows_content_mutation() {
            return Err(CorpusKitError::AttachedModeViolation(
                "content mutation through CorpusKit is standalone-only — attached \
                 content changes flow through the canonical store's own verbs"
                    .into(),
            ));
        }
        Self::validate(content_id)?;
        if text.is_empty() {
            return Ok(());
        }
        // The standalone source IS a CorpusDocumentStore; route the put
        // through a fresh handle over the same storage (same tables).
        let store = CorpusDocumentStore::new(Arc::clone(&self.storage));
        crate::content::CorpusContentStore::put(&store, text, content_id, now_millis)?;
        self.index_content(content_id, now_millis)?;
        Ok(())
    }

    // ── Queue plumbing accessors (content_engine_queue.rs) ───────────────

    pub(crate) fn queue_state(
        &self,
    ) -> &Mutex<Option<crate::content_engine_queue::ContentQueueState>> {
        &self.queue_state
    }

    pub(crate) fn storage_ref(&self) -> &Arc<dyn Storage> {
        &self.storage
    }

    /// Install (or replace) the `on_encoded` coordination callback. It receives
    /// the encoded content IDs, the drain unit's session id and the unit's
    /// encode-end instant in epoch milliseconds, read from the drain clock.
    pub fn set_on_encoded<F>(&self, callback: F)
    where
        F: Fn(&[String], &str, i64) + Send + Sync + 'static,
    {
        if let Ok(mut guard) = self.on_encoded.lock() {
            *guard = Some(Box::new(callback));
        }
    }

    pub(crate) fn fire_on_encoded(&self, ids: &[String], unit_session_id: &str) {
        if let Ok(guard) = self.on_encoded.lock() {
            if let Some(cb) = guard.as_ref() {
                cb(ids, unit_session_id, epoch_millis((self.drain_clock)()));
            }
        }
    }

    /// Arm (or clear) the drain failure-injection hook (test seam).
    pub fn arm_ingest_failure_hook(&self, hook: Option<ContentIngestFailureHook>) {
        if let Ok(mut guard) = self.ingest_failure_hook.lock() {
            *guard = hook;
        }
    }

    pub(crate) fn fire_ingest_failure_hook(&self, id: &str) -> Result<(), CorpusKitError> {
        if let Ok(guard) = self.ingest_failure_hook.lock() {
            if let Some(hook) = guard.as_ref() {
                return hook(id);
            }
        }
        Ok(())
    }

    /// The declared encode speed.
    pub fn set_encode_speed(&self, speed: EncodeSpeed) {
        if let Ok(mut guard) = self.encode_speed.lock() {
            *guard = speed;
        }
    }

    /// Returns a snapshot of the training-path decisions recorded by the most
    /// recent `train_trainable_slots` call. Tests use this to assert the branch
    /// taken (counts path vs. corpus path with reason) without re-reading corpus
    /// text. Clones and returns so callers do not hold the mutex.
    pub fn training_path_decisions(&self) -> BTreeMap<String, TrainingPathDecision> {
        self.training_path_decisions
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub(super) fn embed_concurrency_cap(&self) -> usize {
        let cores = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1);
        let speed = self
            .encode_speed
            .lock()
            .map(|guard| *guard)
            .unwrap_or(EncodeSpeed::Foreground);
        match speed {
            EncodeSpeed::Foreground => cores.max(1),
            EncodeSpeed::Background => (cores / 4).max(1),
        }
    }
}
