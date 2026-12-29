// ingest_one.rs: `Corpus::ingest_one`, ingesting one drained encode job with the bounded retry.

use super::*;

impl Corpus {
    /// Ingest one drained job and return its terminal status without replying.
    /// Shared by the failure-injection path and batch fallback. AT-LEAST-ONCE:
    /// transient failures retry in place within the bounded budget. A permanent
    /// refusal is recorded without retrying and returns `Blocked`, as do exhausted
    /// retries and undecodable jobs. Success and empty text return `Done`.
    pub(super) fn ingest_one(&self, job: &Job) -> ObservationStatus {
        let ij = match IngestJob::from_job(job) {
            Ok(ij) => ij,
            Err(_) => return ObservationStatus::Blocked,
        };
        if ij.text.is_empty() {
            return ObservationStatus::Done;
        }
        for _attempt in 0..INGEST_MAX_ATTEMPTS {
            // Test seam: a transient failure for the named sourceID.
            #[cfg(any(test, feature = "test-seams"))]
            {
                if let Ok(guard) = self.ingest_failure_hook.lock() {
                    if let Some(hook) = guard.as_ref() {
                        if hook(&ij.source_id).is_err() {
                            continue;
                        }
                    }
                }
            }
            match self.ingest(&ij.text, &ij.source_id, ij.captured_at_millis()) {
                Ok(()) => return ObservationStatus::Done,
                Err(error) if error.is_permanent_refusal() => {
                    self.record_refused_ingest(&ij.source_id, error);
                    return ObservationStatus::Blocked;
                }
                Err(_) => {}
            }
        }
        ObservationStatus::Blocked
    }
}
