use std::collections::HashSet;
use std::sync::Mutex;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use crate::error::VaultKitError;

pub fn enqueue_missing_drawers(
    coordinator: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    among: Option<&HashSet<String>>,
    now: i64,
) -> Result<usize, VaultKitError> {
    crate::enqueue_missing_drawers::enqueue_missing_drawers(coordinator, handle, among, now)
}
