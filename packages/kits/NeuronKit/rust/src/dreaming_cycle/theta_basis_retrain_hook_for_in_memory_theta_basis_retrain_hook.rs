// dreaming_cycle/theta_basis_retrain_hook_for_in_memory_theta_basis_retrain_hook.rs
//
// `ThetaBasisRetrainHook` for `InMemoryThetaBasisRetrainHook`.

use super::{DreamingError, ThetaBasisRetrainHook, InMemoryThetaBasisRetrainHook};

impl ThetaBasisRetrainHook for InMemoryThetaBasisRetrainHook {
    fn retrain(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError> {
        if self.error_on_retrain {
            return Err(DreamingError::OperationFailed("injected retrain failure".into()));
        }
        if self.degraded_on_retrain { return Ok(false); }
        self.retrain_calls.push(now_epoch_secs);
        Ok(true)
    }
}
