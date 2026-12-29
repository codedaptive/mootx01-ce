use std::collections::HashSet;
use std::sync::Mutex;

use genius_locus_kit::coordinator::{EstateCoordinator, VerbDispatchError};
use genius_locus_kit::handle::EstateHandle;

use crate::error::{verb_dispatch_failure, VaultKitError};
use crate::lock_coordinator::lock_coordinator;

pub(crate) fn enqueue_missing_drawers_between(
    coordinator: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    among: Option<&HashSet<String>>,
    now: i64,
    between: &mut dyn FnMut(),
) -> Result<usize, VaultKitError> {
    let planned = lock_coordinator(coordinator).plan_missing_drawers(handle, among, now).map_err(verb_error)?;
    let Some(mut plan) = planned else {
        return Ok(0);
    };
    between();
    loop {
        let queued = lock_coordinator(coordinator).enqueue_missing_pass(&mut plan).map_err(verb_error)?;
        if queued.is_none() {
            break;
        }
        between();
    }
    lock_coordinator(coordinator).finish_missing_drawers(plan).map_err(verb_error)
}

fn verb_error(error: VerbDispatchError) -> VaultKitError {
    match verb_dispatch_failure(error) {
        VaultKitError::VerbError(text) => {
            VaultKitError::VerbError(format!("enqueue_missing_drawers failed: {text}"))
        }
        typed => typed,
    }
}
