//! `open_alpha_reader`: build REM-ALPHA's estate reader when its queue gate
//! passed.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use neuron_kit::rem_cycle_table::RemCycleKind;
use neuron_kit::EstateDreamingReader;

use super::open_dream_reader::open_dream_reader;
use super::DreamRunError;

/// Build the ALPHA reader over the locked coordinator for the recall window
/// `since`..`now`, only if the queue is ready (`queue_ready`, the pending count
/// checked before the dispatch loop), which spares a recall-trace scan on an
/// empty queue. Returns `Ok(None)` when the queue is not ready, or when the
/// build fails other than by a closed estate (`open_dream_reader` prints the
/// warning line); the caller then skips ALPHA only.
///
/// The reader is built inside the dispatch loop, after the policy read, so a
/// closed estate meets the policy restore first, as in Swift.
///
/// # Errors
///
/// `EstateNotOpen` with the step "dreaming cycle" when the estate is not open;
/// the dream run ends there.
pub(super) fn open_alpha_reader<'a>(
    queue_ready: bool,
    coord: &'a EstateCoordinator,
    handle: &EstateHandle,
    since: &str,
    now: &str,
    now_epoch_secs: f64,
) -> Result<Option<EstateDreamingReader<'a>>, DreamRunError> {
    if !queue_ready {
        return Ok(None);
    }
    open_dream_reader(RemCycleKind::Alpha, coord, handle, since, now, now_epoch_secs)
}
