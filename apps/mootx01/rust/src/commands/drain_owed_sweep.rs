//! commands/drain_owed_sweep.rs — the step of `mootx01 drain` that queues the
//! drawers no encode job covers, and the lines it prints. The Swift port's
//! `DrainOwedSweep` prints the same lines in the same order: both ports print
//! the closed-estate line when the owed lookup or the queue fails because the
//! estate is no longer open, and a warning for any other failure of either.
//! `ENCODE_WAIT_CAP` lives here because it is this sweep's drain-wait budget.

use std::fmt::Display;
use std::time::Duration;

use aria_mcp::interface_tools::ReindexSweepError;
use genius_locus_kit::GeniusLocusKitError;

use super::closed_estate_line::closed_estate_line;

/// The one-hour cap on each of the drain's encode waits (the sweep's drain
/// wait and the encode-queue poll), so a wedged encode drain can never hang
/// the sweep or the queue poll forever.
pub(crate) const ENCODE_WAIT_CAP: Duration = Duration::from_secs(3600);

const STEP: &str = "queueing unindexed drawers";

/// `owed` is GLK's count of drawers with neither index state nor an encode
/// job. When the count is non-zero, the announcement is logged, then the sweep
/// hands the budget to the operation itself: `queue` is called with `coord`,
/// `handle`, `now` and `Some(ENCODE_WAIT_CAP)`. A failed lookup never queues.
/// A failure of the lookup or of the queue logs the closed-estate line when
/// the estate is not open (`EstateNotOpen` from either), else a warning
/// carrying the error's text, and the drain carries on.
/// Returns `true` only when the estate is closed, so the drain skips the rest.
pub(crate) fn drain_owed_sweep<C: ?Sized, H: ?Sized>(
    owed: Result<usize, GeniusLocusKitError>,
    coord: &C,
    handle: &H,
    now: i64,
    queue: impl FnOnce(&C, &H, i64, Option<Duration>) -> Result<usize, ReindexSweepError>,
    log: &mut dyn FnMut(String),
) -> bool {
    let owed = match owed {
        Ok(0) => return false,
        Ok(owed) => owed,
        Err(e) => return log_failure(closed_estate_line("drain", STEP, &e), &e, log),
    };
    log(format!("mootx01 drain: {owed} drawer(s) have no index and no encode job — queueing them"));
    match queue(coord, handle, now, Some(ENCODE_WAIT_CAP)) {
        Ok(n) => {
            log(format!("mootx01 drain: queued {n} drawer(s) for encode"));
            false
        }
        Err(e) => {
            // The queue's not-open error carries the same estate as GLK's, so
            // it prints the one closed-estate line both failure points share.
            let closed = match &e {
                ReindexSweepError::EstateNotOpen { estate_uuid } => closed_estate_line(
                    "drain",
                    STEP,
                    &GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid },
                ),
                ReindexSweepError::Failed(_) => None,
            };
            log_failure(closed, &e, log)
        }
    }
}

/// Logs `closed` when the estate is closed (and returns `true`), else the
/// warning for `error` (and returns `false`): the one line choice for both the
/// lookup and the queue.
fn log_failure(closed: Option<String>, error: &dyn Display, log: &mut dyn FnMut(String)) -> bool {
    match closed {
        Some(line) => {
            log(line);
            true
        }
        None => {
            log(format!("mootx01 drain warning: {STEP} failed: {error} — continuing"));
            false
        }
    }
}

#[cfg(test)]
#[path = "drain_owed_sweep_tests.rs"]
mod tests;
