// filename_for_job: a job's file name (SPEC I-4, C-7).

use super::{sortable_hlc, Job};

pub fn filename_for_job(job: &Job) -> String {
    format!(
        "{}-{}-{}",
        sortable_hlc(&job.submitted_at),
        job.stream_id.0,
        job.id.0
    )
}
