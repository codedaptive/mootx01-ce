//! `bench_clock_now`: the request-path clock, pinnable for benchmark replay.

use crate::dispatch::{bench_clock_parse_iso8601_ms, wall_now};

/// Bench-clock `now` in epoch milliseconds.
///
/// ## Behaviour
///
/// - **Pinned mode** (`MOOT_BENCH_EPOCH_NOW` is set to an ISO8601 instant at
///   server start): returns `base_ms + call_index * 1000`. The call index is
///   a process-global atomic counter that increments once per invocation, so
///   successive calls return strictly increasing values (`filed_at` uniqueness,
///   HLC advance) without wrapping in any realistic session. The base is
///   parsed once via `OnceLock`; all subsequent calls read the cached value
///   and the counter atomically.
///
/// - **Wall-clock mode** (env var absent or unparseable): delegates to
///   `wall_now()`.
///
/// ## Contract
///
/// `MOOT_BENCH_EPOCH_NOW` is an internal benchmark seam, NOT an MCP surface
/// (no tool arg, no schema mention, never named in any payload).
/// Scope: request path only. Background daemon clocks (dreaming, governor)
/// must remain wall-clock for correctness.
///
/// Request-path clock reads in `interface_tools.rs` go through this function,
/// so a single pinned instant gates the temporal decisions of a tool call.
pub fn bench_clock_now() -> i64 {
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::sync::OnceLock;

    // Base timestamp in epoch-ms, or None for wall-clock mode.
    // Parsed once from MOOT_BENCH_EPOCH_NOW; all subsequent calls skip the env read.
    static BASE_MS: OnceLock<Option<i64>> = OnceLock::new();

    // Per-call counter: starts at 0, increments by 1 each bench_clock_now() call.
    // One second (1000 ms) is added per index so `filed_at` values remain unique
    // and HLC can advance monotonically. AtomicI64 so concurrent HTTP connections
    // get distinct, strictly increasing instants without a mutex.
    static CALL_IDX: AtomicI64 = AtomicI64::new(0);

    let base_ms = BASE_MS.get_or_init(|| {
        let raw = std::env::var("MOOT_BENCH_EPOCH_NOW").unwrap_or_default();
        if raw.is_empty() { return None; }
        bench_clock_parse_iso8601_ms(&raw)
    });

    match base_ms {
        Some(base) => {
            let idx = CALL_IDX.fetch_add(1, Ordering::SeqCst);
            // 1000 ms per call index; saturating arithmetic caps at i64::MAX rather
            // than wrapping (astronomically large sessions are not a real risk).
            base.saturating_add(idx.saturating_mul(1000))
        }
        None => wall_now(),
    }
}
