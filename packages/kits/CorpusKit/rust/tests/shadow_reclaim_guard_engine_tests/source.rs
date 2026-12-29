// The canonical content source these tests index; it can fail its next read or listing on request.
use super::*;

// ── Canonical content ──────────────────────────────────────────────────────

/// In-memory canonical content. The test owns the source across reopens, so the
/// corpus is the same before and after the restart. Each fault flag makes the next
/// call of one source method fail, once, so a test can fail a pass at a chosen point.
pub(crate) struct Source {
    pub(crate) records: Mutex<BTreeMap<String, CorpusContentRecord>>,
    /// The next `record()` call fails and clears this flag.
    pub(crate) fail_on_next_record: AtomicBool,
    /// The next `active_content_ids()` call fails and clears this flag.
    pub(crate) fail_on_next_listing: AtomicBool,
}

impl Source {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            records: Mutex::new(BTreeMap::new()),
            fail_on_next_record: AtomicBool::new(false),
            fail_on_next_listing: AtomicBool::new(false),
        })
    }

    /// Arms the next `record()` call to fail.
    pub(crate) fn arm_record_fault(&self) {
        self.fail_on_next_record.store(true, Ordering::SeqCst);
    }

    /// Arms the next `active_content_ids()` call to fail.
    pub(crate) fn arm_listing_fault(&self) {
        self.fail_on_next_listing.store(true, Ordering::SeqCst);
    }

    pub(crate) fn put(&self, id: &str, text: &str) {
        self.records.lock().unwrap().insert(
            id.to_string(),
            CorpusContentRecord {
                id: id.to_string(),
                revision: 1,
                digest: content_digest(text),
                text: text.to_string(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
        );
    }
}

impl CorpusContentSource for Source {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        if self.fail_on_next_record.swap(false, Ordering::SeqCst) {
            return Err(CorpusKitError::StoreUnavailable(
                "forced record() failure inside the reindex span".into(),
            ));
        }
        Ok(self.records.lock().unwrap().get(id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        // Reindex reads the corpus through active_content_ids + record(), not the feed.
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        if self.fail_on_next_listing.swap(false, Ordering::SeqCst) {
            return Err(CorpusKitError::StoreUnavailable(
                "forced active_content_ids() failure before the reindex span".into(),
            ));
        }
        // BTreeMap keys are already in deterministic order.
        Ok(self.records.lock().unwrap().keys().cloned().collect())
    }
}
