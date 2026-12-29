use intellectus_lib::{StatSample, report};
use std::time::Instant;
use uuid::Uuid;

/// Emit drawer-capture (add) metrics at the `add_drawer` operation boundary.
///
/// Called after the source transaction commits for ordinary capture,
/// consolidation, and fold-in, before coverage. `now_secs` is the caller's
/// epoch-millisecond `now` converted with `epoch_ms_to_secs`; it supplies the
/// epoch-seconds `ts` of both metrics.
/// The `start` instant is captured before the storage round-trip so the
/// latency reflects the full path-write cost including gate validation.
///
/// Emits two metrics:
/// - `locuskit.drawer.capture_latency_ms`: wall time from operation entry.
/// - `locuskit.drawer.capture_count`: 1.0 per successful capture event.
///
/// Tags: `estate` — estate UUID string.
/// Off-path cost when monitoring is disabled: two `AtomicBool` loads.
#[inline(always)]
pub(crate) fn emit_drawer_capture(start: &Instant, now_secs: f64, estate: &Uuid) {
    let estate_tag = estate.to_string();
    // Latency metric: wall time from method entry to post-write boundary.
    // Provides per-estate drawer ingest cost for dashboard funnel.
    report!({
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        StatSample::metric(
            "locuskit.drawer.capture_latency_ms".to_string(),
            elapsed_ms,
            tags,
            now_secs,
        )
    });
    // Count metric: one unit per successful capture. Kept as a separate
    // counter, so the total captures per estate need not be aggregated from
    // the latency histogram.
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate_tag.clone());
        StatSample::metric(
            "locuskit.drawer.capture_count".to_string(),
            1.0,
            tags,
            now_secs,
        )
    });
}
