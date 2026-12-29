// dreaming_cycle/theta_basis_retrain_hook.rs
//
// The `ThetaBasisRetrainHook` trait.

use super::DreamingError;

// ─── THETA-gate basis-retrain hook ───────────────────────────────────────────

/// Daily THETA retrain seam. Time is supplied by the caller.
/// `Ok(true)` is completed, `Ok(false)` is degraded, and `Err` is an error.
/// The cycle continues after either non-success outcome.
pub trait ThetaBasisRetrainHook {
    /// Retrain at the injected cycle timestamp without reading the system clock.
    fn retrain(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError>;
}
