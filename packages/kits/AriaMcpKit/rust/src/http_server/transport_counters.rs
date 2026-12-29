//! The transport's metric counters, one family in one file: ten process-global
//! atomics of a single purpose (the `server.<key>` metrics), read together by
//! the metrics export and bumped together by the connection paths, so they are
//! kept side by side rather than one static per file.
//!
//! All counters are process-global atomics. `run_http_dispatcher` and
//! `run_http_loop` read env vars (`http_gates_from_env`) to configure the gates
//! once; counters accumulate for the process lifetime.
//!
//! Metric keys (exported as `server.<key>` by `runtime::run_mounted_with`) and their statics:
//!   rpc_count          GLOBAL_RPC_COUNTER
//!   connections        GLOBAL_INFLIGHT_COUNTER
//!   connections_hwm    GLOBAL_INFLIGHT_HWM
//!   4xx_count          GLOBAL_4XX_COUNTER
//!   5xx_count          GLOBAL_5XX_COUNTER
//!   shed_count         GLOBAL_SHED_COUNTER
//!   latency_ns_total   GLOBAL_LATENCY_NS_TOTAL
//!   latency_fast_count GLOBAL_LATENCY_FAST  (<1 ms)
//!   latency_mid_count  GLOBAL_LATENCY_MID   (1 ms to under 50 ms)
//!   latency_slow_count GLOBAL_LATENCY_SLOW  (50 ms or more)

use std::sync::atomic::{AtomicI64, AtomicUsize};

/// Cumulative RPC calls since process start (status != 202).
pub static GLOBAL_RPC_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// Current in-flight connections.
pub static GLOBAL_INFLIGHT_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// All-time peak simultaneous in-flight connections.
pub static GLOBAL_INFLIGHT_HWM: AtomicUsize = AtomicUsize::new(0);
/// Cumulative 4xx responses.
pub static GLOBAL_4XX_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// Cumulative 5xx responses (transport errors; JSON-RPC errors are HTTP 200).
pub static GLOBAL_5XX_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// Cumulative requests shed to 503 because the gate queue was full.
pub static GLOBAL_SHED_COUNTER: AtomicUsize = AtomicUsize::new(0);
/// Cumulative service time in nanoseconds.
pub static GLOBAL_LATENCY_NS_TOTAL: AtomicI64 = AtomicI64::new(0);
/// Requests completing in <1 ms.
pub static GLOBAL_LATENCY_FAST: AtomicUsize = AtomicUsize::new(0);
/// Requests completing in 1 ms to under 50 ms.
pub static GLOBAL_LATENCY_MID: AtomicUsize = AtomicUsize::new(0);
/// Requests completing in 50 ms or more.
pub static GLOBAL_LATENCY_SLOW: AtomicUsize = AtomicUsize::new(0);
