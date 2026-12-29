//! `queue_unqueued_encode_owed`: queue the drawers owed an encode but on no queue.
use super::reindex_sweep_error::ReindexSweepError;
use super::run_reindex_responsive::run_reindex_responsive;

/// Queue the drawers that have neither index state nor an encode job, for the
/// `mootx01 drain` finisher: when the drain status reports unqueued owed work
/// (`EstateCoordinator::encode_unqueued_owed`), nothing but a sweep puts those
/// drawers on the queue, and a finisher that only waits would wait on a queue
/// that never receives them. The sweep skips drawers already indexed or already
/// covered by a live job, never retrains (the finisher pays the retrain duty
/// itself), and waits for the drain this process runs. `drain_wait_budget`
/// bounds a small delta's drain-barrier wait: `None` retries each 30 s
/// no-progress wait that ends in a drain timeout until the queue drains or the
/// estate closes; `Some` returns the last drain timeout once the budget is
/// spent, so an inline caller, whose client waits on it, passes one. Returns
/// the number of drawers enqueued. A not-open estate (closed, never opened or
/// mid-close), met by the drawer sweep, the rollup or the fact pass, is
/// `ReindexSweepError::EstateNotOpen`; every other failure is `Failed` with
/// its text.
pub fn queue_unqueued_encode_owed(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    drain_wait_budget: Option<std::time::Duration>,
) -> Result<usize, ReindexSweepError> {
    run_reindex_responsive(coord_arc, handle, now, false, drain_wait_budget)
}
