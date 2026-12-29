use queuekit::{Job, JobId, StreamId, HLC};
use serde_json::Map;

pub fn watch_job(tag: &str, stream: &str) -> Job {
    Job {
        id: JobId(uuid::Uuid::new_v4().to_string().replace('-', "")),
        stream_id: StreamId(stream.to_string()),
        submitted_at: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: tag.as_bytes().to_vec(),
        extensions: Map::new(),
    }
}
