use std::sync::Mutex;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstateCoordinator, EstateHandle, GeniusLocusKitError};

use crate::dispatch::wall_now;

/// The body of an enqueue-only signal closure (§ DUTY_LIFECYCLE): queue `kind`
/// for its duty worker and answer 0 settled. An estate that is no longer open
/// (`EstateNotOpen`) also answers `Ok(0)`, so the scheduler sees no failure
/// for a closed estate, as Swift's `enqueueSignalDuty` answers 0. Any other
/// error, a poisoned coordinator lock included, is returned as text.
pub fn enqueue_signal_duty(coord: &Mutex<EstateCoordinator>, handle: &EstateHandle, kind: DutyKind) -> Result<i64, String> {
    let coordinator = coord.lock().map_err(|e| format!("coordinator lock poisoned: {e}"))?;
    // The resident cycles read the wall clock on purpose: each fire is a
    // real-time event of a long-lived daemon, not a replayable computation,
    // so there is no `now` to inject.
    match coordinator.enqueue_duty(handle, kind, wall_now()) {
        Ok(_) | Err(GeniusLocusKitError::EstateNotOpen { .. }) => Ok(0),
        Err(e) => Err(format!("{e:?}")),
    }
}
