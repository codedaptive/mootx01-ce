// solver_bandit/arm.rs
//
// The `Arm` struct.

use serde::{Deserialize, Serialize};

use super::DreamingTriggerMode;

/// One bandit arm, associated with a `DreamingTriggerMode`.
///
/// `alpha` and `beta` are the Beta distribution parameters: alpha counts
/// successes + 1, beta counts failures + 1. Both start at 1 (uniform prior).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    /// The trigger mode this arm represents.
    pub mode: DreamingTriggerMode,
    /// Beta parameter: successes + 1. Starts at 1 (uniform prior).
    pub alpha: f64,
    /// Beta parameter: failures + 1. Starts at 1 (uniform prior).
    pub beta: f64,
}
