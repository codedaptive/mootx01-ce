// ingest_one_import_and_reply.rs: `Corpus::ingest_one_import_and_reply`, the import batch-failure
// fallback for one job.

use super::*;

impl Corpus {
    /// Ingest one drained IMPORT job (chunk + BM25 only) and reply terminal.
    /// Used by the import batch-failure fallback. AT-LEAST-ONCE with the same
    /// bounded retry budget, except that a permanent
    /// refusal is replied `Blocked` and recorded on its first attempt.
    pub(super) fn ingest_one_import_and_reply(&self, queue: &IngestQueue, job: &Job) {
        let ij = match IngestJob::from_job(job) {
            Ok(ij) => ij,
            Err(_) => {
                let _ = queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
                return;
            }
        };
        if ij.text.is_empty() {
            let _ = queue.reply(&job.id, ObservationStatus::Done, vec![]);
            return;
        }
        for _attempt in 0..INGEST_MAX_ATTEMPTS {
            let item = (ij.text.clone(), ij.source_id.clone(), ij.captured_at_millis());
            match self.ingest_batch_import(std::slice::from_ref(&item)) {
                Ok(()) => {
                    let _ = queue.reply(&job.id, ObservationStatus::Done, vec![]);
                    return;
                }
                Err(error) if error.is_permanent_refusal() => {
                    self.refuse_and_block(queue, job, &ij.source_id, error);
                    return;
                }
                Err(_) => {}
            }
        }
        let _ = queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
    }
}
