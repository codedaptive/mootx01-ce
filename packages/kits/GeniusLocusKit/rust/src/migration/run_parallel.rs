// run_parallel.rs: opens a dual-estate parallel capture run.

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::{ParallelCaptureMode, ParallelRunHandle};

/// Open a dual-estate parallel capture run. Validates both handles
/// are open, then returns a `ParallelRunHandle` that routes new
/// captures according to `mode`.
pub fn run_parallel(
    coord: &EstateCoordinator,
    source: EstateHandle,
    target: EstateHandle,
    mode: ParallelCaptureMode,
) -> Result<ParallelRunHandle, VerbDispatchError> {
    // Validate both estates are open before issuing the handle.
    coord.estate_for(&source).map_err(|_| VerbDispatchError::EstateNotOpen {
        estate_uuid: source.estate_uuid,
    })?;
    coord.estate_for(&target).map_err(|_| VerbDispatchError::EstateNotOpen {
        estate_uuid: target.estate_uuid,
    })?;
    Ok(ParallelRunHandle::new(source, target, mode))
}
