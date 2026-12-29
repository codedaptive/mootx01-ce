// autonomic_governor/parse_pool_reduce_cadence_ms.rs
//
// The `parse_pool_reduce_cadence_ms` function, with its private helper `DEFAULT_POOL_REDUCE_CADENCE_MS`.

/// Default minimum spacing between pool-reduce passes, in milliseconds. 0 =
/// NEAR-REALTIME: considered every tick. The reducer seeds, reconciles and loads
/// the artifact before scanning; the governor swaps only when !is_noop(). When
/// the novel-token pool crosses the submission threshold a file lands in the
/// pool directory and the next tick folds it in; the reduce latency floor is the
/// base tick (`MOOTX01_BRAIN_TICK_MS`). A positive
/// `MOOTX01_POOL_REDUCE_CADENCE_SECONDS` sets a minimum spacing between passes
/// (used for test determinism and load throttling).
const DEFAULT_POOL_REDUCE_CADENCE_MS: u64 = 0;

/// Parse `MOOTX01_POOL_REDUCE_CADENCE_SECONDS` from the environment.
/// Falls back to `DEFAULT_POOL_REDUCE_CADENCE_MS` (0 = near-realtime) on absence
/// or failure.
pub(super) fn parse_pool_reduce_cadence_ms() -> u64 {
    let raw = std::env::var("MOOTX01_POOL_REDUCE_CADENCE_SECONDS").unwrap_or_default();
    if raw.is_empty() {
        return DEFAULT_POOL_REDUCE_CADENCE_MS;
    }
    match raw.parse::<u64>() {
        Ok(secs) => secs * 1000,
        _ => {
            eprintln!(
                "AutonomicGovernor: MOOTX01_POOL_REDUCE_CADENCE_SECONDS={raw:?} invalid; using default"
            );
            DEFAULT_POOL_REDUCE_CADENCE_MS
        }
    }
}
