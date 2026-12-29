// EMISSION_INTERVAL_S: the queue.* metric emission throttle.

// Minimum seconds between queue.* metric emissions per QueueKit instance (one
// throttle shared by every stream the instance drains).
//
// Drain ticks can arrive many times per second; without rate-limiting, each
// tick would emit a metric batch into metric_samples. 30 s keeps the dashboard
// responsive without producing millions of rows per day.
//
// The latency window accumulates on every tick regardless.
pub(super) const EMISSION_INTERVAL_S: f64 = 30.0;
