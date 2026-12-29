use queuekit::{QueueError, HLC, MAX_CLAIM_IDENTIFIER_UTF8_BYTES, MAX_STREAM_ID_UTF8_BYTES};

pub(crate) const CLOCK_HLC: HLC = HLC { physical_time: 1, logical_count: 0, node_id: 1 };

pub(crate) const WIDEST_HLC: HLC = HLC { physical_time: i64::MIN, logical_count: i32::MIN, node_id: -1 };

pub(crate) fn fresh_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// A stream longer than the lease bound: over the combined bound with any job
/// id.
pub(crate) fn over_limit_stream() -> String {
    "s".repeat(MAX_STREAM_ID_UTF8_BYTES + 1)
}

/// A job id that puts the stream `"encode"` (6 bytes) one byte over the
/// combined bound.
pub(crate) fn over_limit_job_id() -> String {
    "j".repeat(MAX_CLAIM_IDENTIFIER_UTF8_BYTES - 6 + 1)
}

pub(crate) fn assert_invalid<T: std::fmt::Debug>(result: Result<T, QueueError>, what: &str) {
    match result {
        Err(QueueError::InvalidIdentifier(_)) => {}
        other => panic!("{what}: expected InvalidIdentifier, got {other:?}"),
    }
}

/// The stream GeniusLocusKit writes lane centroid checkpoints on.
pub(crate) const CENTROID_STREAM: &str = "p05-container-centroids";

/// Two lane centroid checkpoint ids: `"lane:"` plus a 64-character sha256
/// hex, 69 bytes each.
pub(crate) fn centroid_ids() -> (String, String) {
    (format!("lane:{}", "0123456789abcdef".repeat(4)), format!("lane:{}", "fedcba9876543210".repeat(4)))
}
