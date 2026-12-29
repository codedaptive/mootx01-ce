//! `save_jobs`: writes a layout directory's job sidecar.

use std::collections::HashMap;
use std::path::Path;

use super::job_sidecar::JobSidecar;
use super::persisted_job::PersistedJob;
use super::transfer_constants::TRANSFER_JOBS_FILE;
use crate::community::estate_lifecycle::write_json_atomically;

/// Replaces `transfer-jobs.json` in `layout_dir` with `jobs`, atomically and
/// best effort, as Swift's `saveJobs` (`try?` on an atomic write).
pub fn save_jobs(layout_dir: &Path, jobs: &HashMap<String, PersistedJob>) {
    write_json_atomically(&layout_dir.join(TRANSFER_JOBS_FILE), &JobSidecar { jobs: jobs.clone() });
}
