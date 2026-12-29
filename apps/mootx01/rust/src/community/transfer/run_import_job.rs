//! `CommunityTransferCoordinator::run_import_job`: the body of an import job.
//!
//! No test file of its own: tests/integration/community_transfer/import_execute.rs
//! and the Swift twins check each path through it.

use std::path::Path;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_counts::TransferCounts;

impl CommunityTransferCoordinator {
    /// Runs the import of the seed file at `source` (Swift `runImportJob`):
    /// running with `total` = the plan's estimate, then the estate import.
    /// Its counts are {written, already present, 0, 0, 0} and its receipt
    /// `import-<jobID>-<written>`; an import error is
    /// failed{unexpected-failure}. The import is stamped `now_ms`, the
    /// execute's instant.
    pub(super) fn run_import_job(&self, job_id: &str, source: &Path, estimated: usize, now_ms: i64) {
        if !self.start_job(job_id, Some(estimated)) {
            return;
        }
        let ended = self
            .estate
            .import_seed(source, now_ms)
            .map(|(written, present)| {
                let counts = TransferCounts { transferred: written, skipped: present, ..TransferCounts::default() };
                (counts, format!("import-{job_id}-{written}"))
            })
            .map_err(|_| UNEXPECTED_FAILURE.to_owned());
        self.finish_job(job_id, ended);
    }
}
