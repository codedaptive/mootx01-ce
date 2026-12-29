use queuekit::{Job, JobId, StreamId, HLC};
use serde_json::Map;

pub fn named_job(stream: &str, id: &str, physical_time: i64, payload: &[u8]) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: StreamId(stream.to_string()),
        submitted_at: HLC { physical_time, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: payload.to_vec(),
        extensions: Map::new(),
    }
}
