//! MaintenanceProgress: the progress event emitted at the start of each phase.

use super::MaintenancePhase;

/// A progress event emitted at the START of each phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaintenanceProgress {
    pub phase: MaintenancePhase,
    /// Number of phases already completed (0-based progress numerator).
    pub completed_phases: usize,
    /// Total phases the operation will run (constant 4 for SQLite).
    pub total_phases: usize,
}
