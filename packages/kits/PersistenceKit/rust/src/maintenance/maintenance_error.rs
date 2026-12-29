//! MaintenanceError: the maintenance failure modes and their display text.

use super::MaintenancePhase;

/// Maintenance failure modes.
#[derive(Debug, Clone, PartialEq)]
pub enum MaintenanceError {
    /// A transaction is open on the maintenance connection. VACUUM cannot
    /// run inside a transaction; retry when the estate is quiescent.
    NotQuiescent { reason: String },
    /// VACUUM rewrites the live pages into a temporary copy, so the volume
    /// needs at least the live-content size free. Preflight refuses rather
    /// than failing mid-rewrite.
    InsufficientDiskCapacity {
        required_bytes: i64,
        available_bytes: i64,
    },
    /// `should_cancel` returned true at a phase boundary. Each phase is
    /// atomic, so a cancelled operation leaves the database exactly as the
    /// last completed phase left it.
    Cancelled { at_phase: MaintenancePhase },
    /// The underlying backend operation failed.
    BackendFailure { reason: String },
}

impl std::fmt::Display for MaintenanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MaintenanceError::NotQuiescent { reason } => {
                write!(f, "storage not quiescent: {reason}")
            }
            MaintenanceError::InsufficientDiskCapacity {
                required_bytes,
                available_bytes,
            } => write!(
                f,
                "insufficient disk capacity: required {required_bytes} bytes, available {available_bytes}"
            ),
            MaintenanceError::Cancelled { at_phase } => {
                write!(f, "maintenance cancelled at phase {at_phase:?}")
            }
            MaintenanceError::BackendFailure { reason } => {
                write!(f, "maintenance backend failure: {reason}")
            }
        }
    }
}

impl std::error::Error for MaintenanceError {}
