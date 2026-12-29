// drain_telemetry_now.rs: `drain_telemetry_now`, the wall-clock instant for drain telemetry.

/// Wall-clock epoch seconds for the QueueKit drain telemetry (head-of-line age).
/// This is queue telemetry, outside the deterministic ingest engine. The engine-determinism
/// rule governs `ingest_batch`, not the drain loop.
pub(super) fn drain_telemetry_now() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
