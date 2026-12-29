use super::{CycleClock, FactExtractionCycleError};

/// The longest scheduled retry the settle loop sleeps for. A malformed
/// response retries at 30 s; a longer backoff means provider trouble, so the
/// drain settles instead of hanging.
const MAX_RETRY_WAIT_SECS: f64 = 120.0;

/// After a pass that made no progress, waits out the earliest scheduled
/// retry: something retrying makes the pass a wait, not settlement. `true`
/// when the loop should run another pass; `false` when nothing is retrying
/// or the wait exceeds `MAX_RETRY_WAIT_SECS`. A blocked provider is not
/// retrying, so it is not waited for. The guard is dropped before any sleep.
pub(super) fn wait_for_retry(
    coord: std::sync::MutexGuard<'_, genius_locus_kit::EstateCoordinator>,
    handle: &genius_locus_kit::EstateHandle,
    pass_now_ms: i64,
    clock: &CycleClock,
) -> Result<bool, FactExtractionCycleError> {
    let status = coord.fact_extraction_work_status(handle, pass_now_ms).map_err(FactExtractionCycleError::from_glk)?;
    if coord.foreground_gate().is_busy() {
        return Ok(false);
    }
    drop(coord);
    let Some(at) = status.next_retry_at.filter(|_| status.retrying > 0) else { return Ok(false) };
    // The wait is measured from a fresh read of `clock` (the wall clock in
    // production): `next_retry_at` is epoch seconds, and the time the batch
    // took counts toward the retry.
    let wait = at - (clock.now_ms)() as f64 / 1000.0;
    if wait > MAX_RETRY_WAIT_SECS { return Ok(false); }
    if wait > 0.0 {
        // One second past the retry instant, so the source is due on the next pass.
        (clock.sleep)(std::time::Duration::from_secs_f64(wait + 1.0));
    }
    Ok(true)
}
