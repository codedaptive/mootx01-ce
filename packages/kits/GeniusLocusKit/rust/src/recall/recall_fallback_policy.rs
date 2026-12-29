// RecallFallbackPolicy: what the director does when a lane is unavailable.

/// What the director does when a lane is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecallFallbackPolicy {
    /// Return an error immediately if the requested lane is unavailable.
    FailClosed,
    /// Return a degraded result from an available lane instead of failing.
    AllowDegraded,
}
