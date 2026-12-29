//! `wire_or_close`: runs post-admission wiring, closing the estate on failure.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::close_after_failed_open;

/// Runs `wiring` after the coordinator admitted `handle`; on an error closes the
/// estate again and returns the error.
pub(super) fn wire_or_close<T>(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    wiring: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    wiring().map_err(|message| {
        close_after_failed_open(coord, handle);
        message
    })
}
