// brain/scheduler/api/signal_report.rs — a snapshot of one signal's status.

use super::{ConcurrencyPolicy, DiagnosticReport, SignalID, SignalRouteOutcome, SignalState};

/// Snapshot of one signal's status.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalReport {
    pub signal_id: SignalID,
    pub name: String,
    pub trigger_tag: String,
    pub state: SignalState,
    pub last_run_at_nanos: Option<i64>,
    pub last_emitted_at_nanos: Option<i64>,
    pub emission_count: u64,
    pub recent_diagnostics: Vec<DiagnosticReport>,
    pub recent_outcomes: Vec<SignalRouteOutcome>,
    pub concurrency_policy: ConcurrencyPolicy,
}
