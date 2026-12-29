use std::fs;

use super::{frontier_entries, FilesystemBackend};
use crate::error::QueueError;
use crate::job::JobId;

impl FilesystemBackend {
    pub(super) fn find_claimed_file(&self, job_id: &JobId) -> Result<Option<String>, QueueError> {
        let mut entries = frontier_entries(&self.cur_dir(), "find_claimed_file")?;
        entries.sort();
        let suffix = format!("-{}", job_id.0);
        Ok(entries.into_iter().filter(|name| name.ends_with(&suffix)).find(|name| {
            fs::read(self.cur_dir().join(name))
                .ok()
                .and_then(|bytes| crate::job::decode_job(&bytes).ok())
                .is_some_and(|job| job.id == *job_id)
        }))
    }
}
