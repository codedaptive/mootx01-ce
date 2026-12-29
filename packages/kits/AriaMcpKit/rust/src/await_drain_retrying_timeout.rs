// await_drain_retrying_timeout.rs

use std::time::Duration;

use corpus_kit::{CorpusKitError, CorpusKitResult};

/// Waits on an encode-drain barrier, retrying each wait that ends in a drain
/// timeout.
///
/// A drain timeout is not an outage: CORPUSKIT_SPEC § 6 (`drainTimeout`, :1250)
/// says the drain may still be busy, so the caller retries the wait or keeps
/// waiting and never marks the store unavailable. A concurrent reindex can hold
/// the drain without progress for longer than one window.
///
/// `attempt` is called with `window`. The wait ends when:
/// - an attempt returns `Ok`: a drained queue, or a closed estate, whose
///   barrier returns `Ok` once its queue is dropped (CorpusKit
///   `await_ingest_drain_within`): the function returns `Ok`;
/// - an attempt returns any error other than `CorpusKitError::DrainTimeout`:
///   that error is returned at once;
/// - `budget` is set and `elapsed()` has reached it after a drain timeout:
///   that last drain timeout is returned unchanged, with its depths. The check
///   runs between attempts, so the wait can pass `budget` by the last attempt,
///   which outlasts `window` while the drain progresses.
///
/// A `None` budget retries for as long as the drain times out.
/// `on_timeout` sees each drain timeout that is about to be retried.
pub(crate) fn await_drain_retrying_timeout(
    window: Duration,
    budget: Option<Duration>,
    mut elapsed: impl FnMut() -> Duration,
    mut attempt: impl FnMut(Duration) -> CorpusKitResult<()>,
    mut on_timeout: impl FnMut(&CorpusKitError),
) -> CorpusKitResult<()> {
    loop {
        match attempt(window) {
            Err(error @ CorpusKitError::DrainTimeout { .. }) => {
                if budget.is_some_and(|budget| elapsed() >= budget) {
                    return Err(error);
                }
                on_timeout(&error);
            }
            result => return result,
        }
    }
}
