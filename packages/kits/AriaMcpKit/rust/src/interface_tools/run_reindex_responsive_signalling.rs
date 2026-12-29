//! `run_reindex_responsive_signalling`: `run_reindex_responsive` with a start signal.
use super::reindex_sweep_error::ReindexSweepError;
use super::run_fact_vector_pass::run_fact_vector_pass;
use super::run_reindex_missing_drawers::run_reindex_missing_drawers;

pub(super) fn run_reindex_responsive_signalling(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    retrain_tail: bool,
    first_enqueued: Option<std::sync::mpsc::Sender<()>>,
    drain_wait_budget: Option<std::time::Duration>,
) -> Result<usize, ReindexSweepError> {
    let drawers =
        run_reindex_missing_drawers(coord_arc, handle, now, retrain_tail, first_enqueued, drain_wait_budget)?;
    let facts = run_fact_vector_pass(coord_arc, handle, now, None, &|_| {})?;
    if facts > 0 {
        eprintln!("[reindex] {facts} facts given their span vectors");
    }
    Ok(drawers)
}
