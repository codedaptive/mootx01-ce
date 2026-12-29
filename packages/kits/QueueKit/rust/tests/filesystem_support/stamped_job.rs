use queuekit::{Job, JobId, StreamId, HLC};
use serde_json::Map;

#[allow(dead_code)]
pub fn stamped_job(stream: &str, id: &str, at: HLC) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: StreamId(stream.to_string()),
        submitted_at: at,
        priority: 50,
        payload: b"p".to_vec(),
        extensions: Map::new(),
    }
}
