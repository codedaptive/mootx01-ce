// dreaming_cycle/in_memory_theta_basis_retrain_hook_impl.rs
//
// Inherent impl of `InMemoryThetaBasisRetrainHook`.

use super::InMemoryThetaBasisRetrainHook;

impl InMemoryThetaBasisRetrainHook {
    /// Construct a hook with the given initial error flag.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a hook that always returns an error.
    pub fn failing() -> Self {
        Self { error_on_retrain: true, ..Default::default() }
    }

    /// Construct a hook that runs but does not complete.
    pub fn degraded() -> Self {
        Self { degraded_on_retrain: true, ..Default::default() }
    }
}
