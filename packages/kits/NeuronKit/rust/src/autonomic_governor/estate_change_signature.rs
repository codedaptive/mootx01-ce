// autonomic_governor/estate_change_signature.rs
//
// The `estate_change_signature` function.

use std::sync::Mutex;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

pub(super) fn estate_change_signature(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
) -> Result<String, String> {
    coord
        .lock()
        .map_err(|e| format!("coordinator lock poisoned: {e}"))?
        .topology_change_signature(handle)
        .map_err(|e| format!("topology_change_signature: {e:?}"))
}
