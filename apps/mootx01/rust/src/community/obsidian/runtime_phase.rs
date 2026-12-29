//! `RuntimePhase`: the sync service's in-memory phase.
//!
//! No test file of its own: plain data with no behaviour; the coordinator's
//! tests check each phase through `status`, `retry` and `check_health`.

use std::path::PathBuf;

/// Swift's `RuntimePhase`. Not persisted: every coordinator starts `Stopped`,
/// and the state sidecar says whether it should be running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimePhase {
    /// Disabled, or not started yet.
    Stopped,
    /// The startup resync is under way.
    Starting,
    /// Started on `vault`, the folder the health check watches.
    Running { vault: PathBuf },
    /// Stopped by a lost vault or a failed start.
    Interrupted { reason: String, retryable: bool },
}
