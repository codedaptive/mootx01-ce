// purgeable_done_jobs: the done/ jobs of a stream a purge may remove (SPEC B-10).

use std::fs;
use std::path::Path;

use super::frontier_entries;
use crate::error::QueueError;
use crate::identifier::validate_identifier;
use crate::job::{Job, StreamId};

/// The `done/` job files of `stream` submitted before `submitted_before_ms`,
/// with their file names, in name order. A file that does not read or decode,
/// whose stored id is not a valid identifier (the id names the signal path),
/// or whose signal is absent is not a done job and is left out.
pub(super) fn purgeable_done_jobs(
    done: &Path,
    stream: &StreamId,
    submitted_before_ms: i64,
) -> Result<Vec<(Job, String)>, QueueError> {
    let mut names: Vec<String> = frontier_entries(done, "purge_completed")?
        .into_iter()
        .filter(|n| !n.ends_with(".signal"))
        .collect();
    names.sort();
    Ok(names
        .into_iter()
        .filter_map(|name| {
            let job = crate::job::decode_job(&fs::read(done.join(&name)).ok()?).ok()?;
            let purgeable = job.stream_id == *stream
                && validate_identifier(&job.id.0).is_ok()
                && job.submitted_at.physical_time < submitted_before_ms
                && done.join(format!("{}.signal", job.id.0)).is_file();
            purgeable.then_some((job, name))
        })
        .collect())
}
