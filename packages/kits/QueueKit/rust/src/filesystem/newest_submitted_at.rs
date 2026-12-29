// newest_submitted_at: the greatest submit HLC among one stream's jobs in new/, claim/ and cur/.

use std::fs;
use std::path::Path;

use crate::error::QueueError;
use crate::job::{hlc_key, StreamId, HLC};

use super::{frontier_entries, FilesystemBackend};

pub(super) fn newest_submitted_at(
    backend: &FilesystemBackend,
    stream: &StreamId,
) -> Result<Option<HLC>, QueueError> {
    let mut stamps = Vec::new();
    for dir in [backend.new_dir(), backend.claim_dir(), backend.cur_dir()] {
        stamps.extend(stream_stamps(&dir, stream)?);
    }
    Ok(stamps.into_iter().max_by_key(hlc_key))
}

fn stream_stamps(dir: &Path, stream: &StreamId) -> Result<Vec<HLC>, QueueError> {
    let mut stamps = Vec::new();
    for name in frontier_entries(dir, "newest_submitted_at")? {
        let path = dir.join(name);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(QueueError::BackendUnavailable(
                format!("newest_submitted_at read {}: {e}", path.display()))),
        };
        let Ok(job) = crate::job::decode_job(&bytes) else { continue };
        if &job.stream_id == stream {
            stamps.push(job.submitted_at);
        }
    }
    Ok(stamps)
}
