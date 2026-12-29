use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use super::vault_job_entry::VaultJobEntry;
use super::{VaultJobClock, VaultJobLedger, VaultJobRecord, VaultJobSnapshot};

/// Maximum completed jobs retained in the ledger before the oldest is evicted.
/// 100 entries: generous for typical usage, bounded for server longevity.
const MAX_JOBS: usize = 100;

impl VaultJobLedger {
    /// Create an empty ledger on a monotonic clock whose epoch is this call.
    pub fn new() -> Self {
        // A real clock, not the dispatch bench seam (`bench_clock_now`):
        // elapsed time is a real-time measurement, and the bench seam can be
        // pinned for replay, where each read advances 1000 ms, so elapsed time
        // would count clock reads, not real time.
        let epoch = Instant::now();
        Self::with_clock(Arc::new(move || epoch.elapsed().as_millis() as u64))
    }

    /// Create an empty ledger that reads `clock` for job start and poll times.
    pub fn with_clock(clock: VaultJobClock) -> Self {
        VaultJobLedger {
            jobs: Mutex::new(VecDeque::new()),
            clock,
        }
    }

    /// Read the ledger's clock once: the start time to pass to
    /// `record_started` for a job that begins now.
    pub fn start(&self) -> u64 {
        (self.clock)()
    }

    /// Record a completed job that started at `started_millis` on the ledger's
    /// clock. Evicts the oldest entry when the ledger is full.
    pub fn record_started(&self, record: VaultJobRecord, started_millis: u64) {
        let mut jobs = self.jobs.lock().unwrap_or_else(|e| e.into_inner());
        if jobs.len() >= MAX_JOBS {
            jobs.pop_front();
        }
        jobs.push_back(VaultJobEntry { record, started_millis });
    }

    /// Record a completed job whose start is the moment of recording.
    pub fn record(&self, record: VaultJobRecord) {
        self.record_started(record, self.start());
    }

    /// Look up a job by ID. Returns `None` when no such ID is registered.
    pub fn get(&self, job_id: &str) -> Option<VaultJobRecord> {
        self.entry(job_id).map(|(record, _)| record)
    }

    fn entry(&self, job_id: &str) -> Option<(VaultJobRecord, u64)> {
        let jobs = self.jobs.lock().unwrap_or_else(|e| e.into_inner());
        jobs.iter()
            .find(|e| e.record.job_id == job_id)
            .map(|e| (e.record.clone(), e.started_millis))
    }

    /// Read a completed job as direct typed data, with the time from its start
    /// to now.  The v2 adapter reads jobs through this exact lookup rather
    /// than parsing rendered job text.
    pub fn snapshot(&self, job_id: uuid::Uuid) -> Option<VaultJobSnapshot> {
        let (record, started_millis) = self.entry(&job_id.to_string())?;
        Some(VaultJobSnapshot {
            job_id,
            kind: record.kind,
            vault_path: record.vault_path,
            result: record.result,
            elapsed_millis: (self.clock)().saturating_sub(started_millis),
        })
    }
}
