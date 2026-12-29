//! `MonitoringControl`: the trait the dispatcher reads and sets the monitoring flag through.

/// Read/set the daemon's monitoring flag without importing observer_sink directly.
///
/// Methods are infallible from the caller's perspective: implementations
/// report an error (a log line) and surface it as `None` on read; on write the
/// error is logged and not returned.
pub trait MonitoringControl: Send + Sync {
    /// Return the current monitoring-enabled flag.
    /// Returns `None` when the store cannot be read; the implementation reports
    /// the read's error. `None` ≠ `false` — callers must not substitute one for
    /// the other.
    fn read(&self) -> Option<bool>;

    /// Persist `enabled` as the new monitoring flag.
    /// Best-effort: the implementation logs an error and does not return it.
    /// The store also writes `monitoring_source=user` so downstream
    /// readers can distinguish operator-driven changes from defaults.
    fn set(&self, enabled: bool);
}
