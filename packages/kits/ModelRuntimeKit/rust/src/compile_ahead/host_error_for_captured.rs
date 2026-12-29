use crate::{ModelHostError, RuntimeFailure};
use super::{waiting_on_compile_ahead, Captured};

pub fn host_error_for_captured(model: &str, captured: Captured, lost: RuntimeFailure,
                               failed: impl FnOnce(RuntimeFailure) -> ModelHostError) -> ModelHostError {
    match (captured.waiting, captured.no_rung, lost) {
        (Some(waiting), _, _) => waiting_on_compile_ahead(model, &waiting.reason),
        (None, Some(reasons), RuntimeFailure::UnavailableBackend) => ModelHostError::Failed(reasons),
        (None, _, lost) => failed(lost),
    }
}
