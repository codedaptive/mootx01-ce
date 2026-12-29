//! commands/stop_refused.rs — the error `UpgradeAgentsHold::around` returns
//! when the daemon would not stop.

use std::fmt;

/// The daemon would not stop; `labels` lists the refused labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopRefused {
    /// The labels of the services that would not stop.
    pub labels: Vec<String>,
}

impl fmt::Display for StopRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the background services would not stop ({}), so no binary was placed; they were restarted",
            self.labels.join(", ")
        )
    }
}

impl std::error::Error for StopRefused {}
