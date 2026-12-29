use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateLivenessFailure {
    pub bound: Duration,
    pub stalled_for: Duration,
    pub max_concurrent: usize,
    pub max_queued: usize,
}
