use std::sync::atomic::{AtomicBool, Ordering};

use model_runtime_kit::{now_millis, ClassificationRequest, RuntimeFailure};

/// `Cancelled` once `cancelled` is set, `DeadlineExceeded` once the request's
/// deadline has passed; checked before and around every window.
pub(crate) fn check(request: &ClassificationRequest, cancelled: &AtomicBool) -> Result<(), RuntimeFailure> {
    if cancelled.load(Ordering::Acquire) {
        return Err(RuntimeFailure::Cancelled);
    }
    if request.deadline_millis <= now_millis() {
        return Err(RuntimeFailure::DeadlineExceeded);
    }
    Ok(())
}
