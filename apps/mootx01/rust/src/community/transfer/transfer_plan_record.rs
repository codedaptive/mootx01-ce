//! `TransferPlanRecord`: what a plan leaves for its execute.
//!
//! No test file of its own: a plain record with no behaviour; the import and
//! export plan and execute tests check what each field carries.

use std::path::PathBuf;

/// One plan, held in memory only: a restarted coordinator has none, so its
/// executes answer plan-stale (Swift `TransferPlanRecord`). An import plan
/// sets the source fields, an export plan the destination fields.
#[derive(Debug, Clone, Default)]
pub(super) struct TransferPlanRecord {
    pub(super) execution_permitted: bool,
    pub(super) estimated_transfer_count: usize,
    pub(super) source_path: Option<PathBuf>,
    /// The bookmark's file URL text, which the job sidecar records.
    pub(super) source_url: Option<String>,
    pub(super) dest_dir: Option<PathBuf>,
    pub(super) dest_url: Option<String>,
    pub(super) dest_file_name: Option<String>,
    pub(super) scope_token: Option<String>,
}
