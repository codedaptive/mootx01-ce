// Content source that can block one record read, so a test holds an engine pass mid-read.
use super::*;

pub(crate) struct PublicationRaceState {
    pub(crate) records: BTreeMap<String, CorpusContentRecord>,
    pub(crate) blocked_id: Option<String>,
    pub(crate) block_entered: bool,
    pub(crate) released: bool,
}

pub(crate) struct PublicationRaceSource {
    pub(crate) state: Mutex<PublicationRaceState>,
    pub(crate) condition: Condvar,
}

impl PublicationRaceSource {
    pub(crate) fn new(records: Vec<CorpusContentRecord>) -> Self {
        Self {
            state: Mutex::new(PublicationRaceState {
                records: records
                    .into_iter()
                    .map(|record| (record.id.clone(), record))
                    .collect(),
                blocked_id: None,
                block_entered: false,
                released: false,
            }),
            condition: Condvar::new(),
        }
    }

    pub(crate) fn add(&self, record: CorpusContentRecord) {
        self.state
            .lock()
            .unwrap()
            .records
            .insert(record.id.clone(), record);
    }

    pub(crate) fn block_next_record(&self, id: &str) {
        let mut state = self.state.lock().unwrap();
        state.blocked_id = Some(id.to_string());
        state.block_entered = false;
        state.released = false;
    }

    /// Wait until the blocked record's `record()` call has entered the blocking
    /// section. Returns `true` if the block was entered before the deadline, or
    /// `false` if the 10-second timeout expired. Callers must assert the return
    /// value with a descriptive message so a hang surfaces as a test failure
    /// rather than an indefinite suite stall.
    pub(crate) fn wait_until_blocked(&self) -> bool {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        let mut state = self.state.lock().unwrap();
        while !state.block_entered {
            let now = std::time::Instant::now();
            if now >= deadline {
                return false;
            }
            let remaining = deadline - now;
            let (guard, timed_out) = self.condition.wait_timeout(state, remaining).unwrap();
            state = guard;
            if timed_out.timed_out() {
                return false;
            }
        }
        true
    }

    pub(crate) fn release_blocked_record(&self) {
        self.state.lock().unwrap().released = true;
        self.condition.notify_all();
    }
}

impl CorpusContentSource for PublicationRaceSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        let mut state = self.state.lock().unwrap();
        if state.blocked_id.as_deref() == Some(id) {
            state.blocked_id = None;
            state.block_entered = true;
            self.condition.notify_all();
            while !state.released {
                state = self.condition.wait(state).unwrap();
            }
        }
        Ok(state.records.get(id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        Ok(corpus_kit::CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(self.state.lock().unwrap().records.keys().cloned().collect())
    }
}
