// Job: one queued job (QUEUEKIT_INTERFACE § 2).

use serde_json::Map;

use super::{CodableValue, JobId, StreamId, HLC};

#[derive(Debug, Clone)]
pub struct Job {
    pub id: JobId,
    pub stream_id: StreamId,
    pub submitted_at: HLC,
    /// Lower = higher priority (QUEUEKIT_INTERFACE § 2 `Job`); carried on the
    /// job, not used for claim order, which is HLC order (B-2, I-4). 64-bit.
    pub priority: i64,
    pub payload: Vec<u8>,
    pub extensions: Map<String, CodableValue>,
}
