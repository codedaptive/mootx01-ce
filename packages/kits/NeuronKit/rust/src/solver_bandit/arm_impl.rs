// solver_bandit/arm_impl.rs
//
// Inherent impl of `Arm`.

use super::{DreamingTriggerMode, Arm};

impl Arm {
    /// Create an arm with an explicit prior. Defaults to the uniform prior (1, 1).
    pub fn new(mode: DreamingTriggerMode) -> Self {
        Self {
            mode,
            alpha: 1.0,
            beta: 1.0,
        }
    }
}
