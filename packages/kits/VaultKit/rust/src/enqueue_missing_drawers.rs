use std::collections::HashSet;
use std::sync::Mutex;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use crate::enqueue_missing_drawers_between::enqueue_missing_drawers_between;
use crate::error::VaultKitError;

pub(crate) fn enqueue_missing_drawers(
    coordinator: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    among: Option<&HashSet<String>>,
    now: i64,
) -> Result<usize, VaultKitError> {
    enqueue_missing_drawers_between(coordinator, handle, among, now, &mut || {})
}
