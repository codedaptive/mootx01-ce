//! The daemon control seam.

/// Daemon control seam. The production implementation belongs to the caller
/// (the CLI owns systemd / launchd / Task Scheduler); tests inject recorders
/// and fault throwers so every failure path is drivable without a daemon.
pub struct DaemonControl {
    pub is_running: Box<dyn Fn() -> bool + Send + Sync>,
    pub stop: Box<dyn Fn() -> bool + Send + Sync>,
    pub start: Box<dyn Fn() -> bool + Send + Sync>,
}

impl DaemonControl {
    pub fn new(
        is_running: Box<dyn Fn() -> bool + Send + Sync>,
        stop: Box<dyn Fn() -> bool + Send + Sync>,
        start: Box<dyn Fn() -> bool + Send + Sync>,
    ) -> Self {
        DaemonControl { is_running, stop, start }
    }

    /// A no-daemon environment (also the test default).
    pub fn none() -> Self {
        DaemonControl::new(
            Box::new(|| false),
            Box::new(|| true),
            Box::new(|| true),
        )
    }
}
