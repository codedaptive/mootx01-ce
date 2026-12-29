/// A parsed moot-mgr CLI command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerCommand {
    /// Set the global monitoring switch ON (the broadcast signal).
    MonitoringOn,
    /// Set the global monitoring switch OFF.
    MonitoringOff,
    /// Print the current monitoring state ("ON"/"OFF").
    MonitoringStatus,
    /// Run one retention pass now (roll off samples older than the window).
    RetentionRun,
    /// Print the full read/status surface.
    Status,
    /// Run the resident host (loopback HTTP read-API + gated local IPC control
    /// channel + retention loop) until the process is terminated (BUG-5). The long-running surface
    /// handled by the binary's `main`, not by `run` (which covers one-shot store
    /// operations).
    Serve,
    /// Print usage text.
    Help,
}
