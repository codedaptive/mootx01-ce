//! `CommunityTransferCoordinator::run_export_job`: the body of an export job.
//!
//! No test file of its own: tests/integration/community_transfer/export_execute.rs,
//! tests/integration/community_transfer/export_directory.rs,
//! tests/integration/community_transfer/destination_exists.rs and the Swift
//! twins check each path through it.

use std::path::Path;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::export_entry_exists::export_entry_exists;
use super::is_real_export_directory::is_real_export_directory;
use super::resolve_scope::resolve_scope;
use super::transfer_constants::{DESTINATION_EXISTS, PERMISSION_REVOKED, POLICY_REFUSED};
use super::transfer_counts::TransferCounts;
use super::validate_file_name::validate_file_name;

impl CommunityTransferCoordinator {
    /// Runs the export of `scope_token` to `dir`/`file_name` (Swift
    /// `runExportJob`): running with no total, then the estate export,
    /// stamped `now_ms`, the execute's instant.
    pub(super) fn run_export_job(&self, job_id: &str, dir: &Path, file_name: &str, scope_token: &str, now_ms: i64) {
        if !self.start_job(job_id, None) {
            return;
        }
        self.finish_job(job_id, self.exported(job_id, dir, file_name, scope_token, now_ms));
    }

    /// In Swift's order: an unresolvable scope is policy-refused and a refused
    /// file name its reason, both checked again here; a directory that is no
    /// longer a real directory (gone, a file, or a symlink) is
    /// permission-revoked, checked before the export can create or follow
    /// it; an entry found at the target when the job runs, or an entry of any
    /// kind (a symlink included) the write meets, is destination-exists; any
    /// other export error is unexpected-failure. The
    /// counts are {exported, 0, 0, secret + private, 0} and the receipt
    /// `export-<jobID>-<exported>`.
    fn exported(
        &self,
        job_id: &str,
        dir: &Path,
        file_name: &str,
        scope_token: &str,
        now_ms: i64,
    ) -> Result<(TransferCounts, String), String> {
        let scope = resolve_scope(scope_token).ok_or_else(|| POLICY_REFUSED.to_owned())?;
        if let Some(reason) = validate_file_name(file_name, dir) {
            return Err(reason);
        }
        if !is_real_export_directory(dir) {
            return Err(PERMISSION_REVOKED.to_owned());
        }
        let target = dir.join(file_name);
        if export_entry_exists(&target) {
            return Err(DESTINATION_EXISTS.to_owned());
        }
        let (exported, secret, private) = self
            .estate
            .export(&target, scope, now_ms)
            .map_err(|failure| failure.reason().to_owned())?;
        let counts = TransferCounts { transferred: exported, excluded: secret + private, ..TransferCounts::default() };
        Ok((counts, format!("export-{job_id}-{exported}")))
    }
}
