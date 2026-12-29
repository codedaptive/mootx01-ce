use queuekit::{Job, JobId, StreamId, HLC};
use serde_json::Map;

pub fn make_job(seq: u64, stream: &str) -> Job {
    Job {
        id: JobId(format!("job-{:04}-{}", seq, stream)),
        stream_id: StreamId(stream.to_string()),
        submitted_at: HLC {
            physical_time: 1_700_000_000_000 + seq as i64,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: format!("payload-{}", seq).into_bytes(),
        extensions: Map::new(),
    }
}
