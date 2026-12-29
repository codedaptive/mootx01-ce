// dreaming_cycle/recall_trace_retention_days.rs
//
// The `RECALL_TRACE_RETENTION_DAYS` constant.

/// Recall-trace retention window in calendar days. Rows older than this are
/// pruned after each reward sweep: a month of reward signal is sufficient for
/// Bradley-Terry convergence; older rows are stale and never re-enter a reward
/// window.
pub const RECALL_TRACE_RETENTION_DAYS: f64 = 30.0;
