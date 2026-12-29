// QueueLatencyWindow: rolling drain-latency samples for percentile telemetry.

/// Rolling latency window for drain percentile telemetry.
pub struct QueueLatencyWindow {
    pub(super) samples: Vec<f64>,
    pub(super) capacity: usize,
}
