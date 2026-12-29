use queuekit::{Job, JobId, StreamId, HLC};
use serde_json::Map;

pub fn indexed_job(i: u64, stream: &str) -> Job {
    Job {
        id: JobId(format!("job-{:04}-{}", i, stream)),
        stream_id: StreamId(stream.to_string()),
        submitted_at: HLC {
            physical_time: 1_700_000_000_000 + i as i64,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: b"payload".to_vec(),
        extensions: Map::new(),
    }
}
