// QueueKit facade per QUEUEKIT_SPEC § 1 (signatures in QUEUEKIT_INTERFACE § 3).
// Four permanent method names (send, drain, watch, reply) that delegate
// to a mounted backend. drain() emits queue.* telemetry via IntellectusLib.
//
// Metric namespace: queue.*
//   queue.depth              — pending job count at snapshot time
//   queue.depth_unavailable  — 1.0 when pending_count errors (gap sentinel)
//   queue.drain_count        — jobs claimed in the last drain call
//   queue.idle_nonempty      — 1.0 when depth>0 but drain returned 0
//   queue.latency_p50_ms     — median drain latency (ms) over recent window
//   queue.latency_p95_ms     — 95th-pct drain latency (ms) over recent window
//   queue.head_of_line_age_s — age of oldest drained job (seconds); 0.0
//                              sentinel when depth>0 but the drain returned no jobs

mod queue_latency_window;
mod queue_latency_window_impl;
mod default_for_queue_latency_window;
mod emission_interval_s;
mod queue_kit;
mod queue_kit_impl;
mod release;

pub use queue_kit::QueueKit;
pub use queue_latency_window::QueueLatencyWindow;
use emission_interval_s::EMISSION_INTERVAL_S;

#[cfg(test)]
mod tests;
