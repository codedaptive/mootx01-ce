//! `wait_for_encode_idle`: wait for the Corpus encode queue to go idle or stall.
use super::wait_for_idle_depth::wait_for_idle_depth;

/// Wait until the Corpus encode queue has nothing pending or claimed, or until
/// the outstanding count has not fallen for `stall_window`. Returns true when
/// the queue went idle, false when the wait ended on a stall or a failed depth
/// probe. Observes the depth only (non-claiming): the lease-holding drain
/// worker owns the drain.
pub(super) fn wait_for_encode_idle(
    corpus: &corpus_kit::CorpusContentEngine,
    stall_window: std::time::Duration,
) -> bool {
    wait_for_idle_depth(|| corpus.ingest_queue_depth().map_err(|_| ()), stall_window)
}
