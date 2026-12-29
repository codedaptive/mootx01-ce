//! `load_jobs`: the jobs in a layout directory's job sidecar, with each job
//! stored as running restored as waiting{job-interrupted}.

use std::collections::HashMap;
use std::path::Path;

use super::job_sidecar::JobSidecar;
use super::persisted_job::PersistedJob;
use super::transfer_constants::{JOB_INTERRUPTED, TRANSFER_JOBS_FILE};
use crate::community::estate_lifecycle::read_json;

/// The jobs of `transfer-jobs.json` in `layout_dir`, keyed by job id. A
/// missing or undecodable sidecar loads as no jobs, as Swift's `loadJobs`.
/// A job stored as running comes back waiting{job-interrupted} with no
/// progress: its job body died with the daemon that ran it. The sidecar is
/// not rewritten here; the next `save_jobs` persists the waiting record.
pub fn load_jobs(layout_dir: &Path) -> HashMap<String, PersistedJob> {
    read_json::<JobSidecar>(&layout_dir.join(TRANSFER_JOBS_FILE))
        .map(|sidecar| sidecar.jobs.into_iter().map(|(id, job)| (id, interrupted(job))).collect())
        .unwrap_or_default()
}

fn interrupted(mut job: PersistedJob) -> PersistedJob {
    if job.state_kind == "running" {
        job.state_kind = "waiting".to_owned();
        job.waiting_reason = Some(JOB_INTERRUPTED.to_owned());
        job.processed = None;
        job.total = None;
    }
    job
}
