use super::reindex_sweep_error::ReindexSweepError;
use super::run_reindex_responsive_signalling::run_reindex_responsive_signalling;

/// Enqueue encode jobs for every active drawer that is not yet BM25/vector-
/// indexed in the estate. Returns the count enqueued. Idempotent.
/// `retrain_tail`: whether a large delta ends in the full basis retrain.
/// `moot_reindex` (a caller asking) passes true; the import tails pass false.
///
/// After the drawer pass, every kg-fact still owed its two span vectors is
/// encoded and retired facts still holding vectors are cleared
/// (`run_fact_vector_pass`). The fact pass needs the span encoder and the
/// vector store, not the Corpus, so it runs on every exit of the drawer
/// pass, including "no Corpus" and "nothing to index".
/// `drain_wait_budget`: how long a small delta keeps retrying its drain
/// barrier (see `run_reindex_missing_drawers`).
/// Returns the number of drawers enqueued by the drawer pass.
pub(super) fn run_reindex_responsive(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    retrain_tail: bool,
    drain_wait_budget: Option<std::time::Duration>,
) -> Result<usize, ReindexSweepError> {
    run_reindex_responsive_signalling(coord_arc, handle, now, retrain_tail, None, drain_wait_budget)
}
