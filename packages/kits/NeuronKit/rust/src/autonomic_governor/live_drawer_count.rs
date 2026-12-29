// autonomic_governor/live_drawer_count.rs
//
// The `live_drawer_count` function.

use std::sync::Mutex;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// The number of live (not tombstoned) drawers in the estate `handle`
/// addresses, read through GLK `all_drawers`. The preference producer's
/// watermark. Takes and releases the coordinator lock before returning, so the
/// producer duty that follows can lock it.
///
/// # Errors
/// A poisoned coordinator lock, or the GLK read's error (a quiesced or
/// draining estate among them), as text.
pub(super) fn live_drawer_count(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
) -> Result<usize, String> {
    let guard = coord.lock().map_err(|e| format!("coordinator lock poisoned: {e}"))?;
    let drawers = guard.all_drawers(handle).map_err(|e| format!("all_drawers: {e:?}"))?;
    Ok(drawers.iter().filter(|d| d.tombstoned_at.is_none()).count())
}
