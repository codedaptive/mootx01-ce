use std::fs;

use super::{retire_refused_file, FilesystemBackend};
use crate::error::QueueError;
use crate::job::{hlc_key, Job, SessionId, StreamId};

impl FilesystemBackend {
    pub(super) fn claim_stream_from_new(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        let mut entries: Vec<String> = fs::read_dir(self.new_dir())
            .map_err(|e| QueueError::BackendUnavailable(
                format!("list new/ for stream drain: {}", e)))?
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        entries.sort();

        let mut results: Vec<(Job, SessionId)> = vec![];
        for entry in entries {
            if results.len() >= limit {
                break;
            }
            let new_path = self.new_dir().join(&entry);
            let bytes = match fs::read(&new_path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => continue,
                Ok(b) => b,
            };
            match crate::job::decode_job(&bytes) {
                Ok(j) => {
                    if &j.stream_id != stream {
                        continue;
                    }
                    if self.claim_entry(&entry)? {
                        results.push(
                            (j, SessionId(uuid::Uuid::new_v4().to_string().to_lowercase())));
                    }
                }
                Err(_) => {
                    retire_refused_file(&new_path, &self.done_dir().join(&entry), &entry);
                }
            }
        }
        results.sort_by_key(|(job, _)| hlc_key(&job.submitted_at));
        Ok(results)
    }
}
