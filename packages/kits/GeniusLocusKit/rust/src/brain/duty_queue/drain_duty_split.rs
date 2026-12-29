use std::sync::{Mutex, PoisonError};

use super::{DutyClaim, DutyDrainReport, DutyKind};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::{EstateHandle, ForegroundGate};

/// Drains one batch of `kind` duty jobs: claims under the coordinator lock, runs the work with the
/// lock released while giving way to `gate`, then commits under the lock.
/// `after` reads the report under the lock that settled or committed it, and is not called on an
/// error. Recovers a poisoned coordinator lock at both claim and commit. Dropping the run's output
/// would leave the model work uncommitted and claimed jobs without replies until the next mount
/// reclaims them. The return type keeps `Option`, but this function never returns `None`.
pub fn drain_duty_split<T>(
    coord: &Mutex<EstateCoordinator>,
    gate: &ForegroundGate,
    handle: &EstateHandle,
    kind: DutyKind,
    now_millis: i64,
    after: impl FnOnce(&EstateCoordinator, &DutyDrainReport) -> T,
) -> Option<Result<(DutyDrainReport, T), GeniusLocusKitError>> {
    let work = {
        let mut guard = coord.lock().unwrap_or_else(PoisonError::into_inner);
        match guard.claim_duty(handle, kind, now_millis) {
            Ok(DutyClaim::Settled(report)) => {
                let value = after(&guard, &report);
                return Some(Ok((report, value)));
            }
            Ok(DutyClaim::Work(work)) => work,
            Err(error) => return Some(Err(error)),
        }
    };
    let output = work.run(gate);
    let mut guard = coord.lock().unwrap_or_else(PoisonError::into_inner);
    Some(guard.commit_duty(handle, output, now_millis).map(|report| {
        let value = after(&guard, &report);
        (report, value)
    }))
}
