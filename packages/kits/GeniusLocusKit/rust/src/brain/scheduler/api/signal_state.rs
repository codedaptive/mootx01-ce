// brain/scheduler/api/signal_state.rs — the operational state of a registered signal.

/// Operational state of a registered signal. `tag()` returns the stable
/// strings the conformance gate checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalState {
    Idle,
    Queued,
    Running,
    LastRan,
    Errored { reason: String },
}

impl SignalState {
    pub fn tag(&self) -> &'static str {
        match self {
            SignalState::Idle => "idle",
            SignalState::Queued => "queued",
            SignalState::Running => "running",
            SignalState::LastRan => "last_ran",
            SignalState::Errored { .. } => "errored",
        }
    }
}
