// list_jobs: the decodable jobs in one maildir directory, in name order.

use std::fs;
use std::path::Path;

use super::frontier_entries;
use crate::error::QueueError;
use crate::job::{Job, StreamId};

pub(super) fn list_jobs(dir: &Path, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
    let mut jobs: Vec<Job> = vec![];
    let mut entries = frontier_entries(dir, "list_jobs")?;
    entries.sort();
    for entry in entries {
        if entry.ends_with(".signal") { continue; }
        let bytes = match fs::read(dir.join(&entry)) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if let Ok(j) = crate::job::decode_job(&bytes) {
            if let Some(s) = stream_id {
                if &j.stream_id != s { continue; }
            }
            jobs.push(j);
        }
    }
    Ok(jobs)
}
