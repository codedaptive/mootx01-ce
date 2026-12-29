//! [`http_gates_from_env`]: the shipped gate configuration, with the SSE cap
//! default only it reads.

use std::sync::Arc;
use std::time::Instant;

use super::HttpGates;
use crate::http_server::installed_gate_liveness_reporter::installed_gate_liveness_reporter;
use serving_lib::{ConcurrencyGate, GateLivenessMonitor};

/// Maximum concurrent SSE connections.
///
/// SSE streams hold a connection open for their entire lifetime (minutes to
/// hours). Allowing them to consume slots from the normal request gate (default
/// 64) would starve POST/JSON-RPC traffic, so SSE connections are counted
/// against a SEPARATE smaller gate. This constant is the default cap;
/// overrideable via `MOOTX01_HTTP_MAX_SSE`.
const MAX_SSE_CONNECTIONS: usize = 16;

/// Read the shipped gate configuration from the environment.
///
/// Environment variables and their defaults:
///   `MOOTX01_HTTP_MAX_CONCURRENT` — default 64, clamped 1..=1024
///   `MOOTX01_HTTP_MAX_QUEUED`     — default 256, clamped 0..=4096
///   `MOOTX01_HTTP_MAX_SSE`        — default `MAX_SSE_CONNECTIONS`, clamped 1..=256
///
/// SSE gate maxQueued=0: shed immediately when the SSE cap is hit (SSE clients
/// reconnect via EventSource retry, so queuing adds no value).
///
/// When a reporter is installed (`install_gate_liveness_reporter`), the normal
/// gate gets a `GateLivenessMonitor` with `GateLivenessMonitor::DEFAULT_BOUND`,
/// the real clock and that reporter; the SSE gate never gets one.
pub fn http_gates_from_env() -> HttpGates {
    let max_concurrent = std::env::var("MOOTX01_HTTP_MAX_CONCURRENT")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(64)
        .clamp(1, 1024);
    let max_queued = std::env::var("MOOTX01_HTTP_MAX_QUEUED")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(256)
        .clamp(0, 4096);
    // SSE gate: separate pool so SSE clients never starve normal requests.
    let max_sse = std::env::var("MOOTX01_HTTP_MAX_SSE")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(MAX_SSE_CONNECTIONS)
        .clamp(1, 256);
    let normal = ConcurrencyGate::new(max_concurrent, max_queued);
    if let Some(reporter) = installed_gate_liveness_reporter() {
        normal.install_liveness_monitor(GateLivenessMonitor::new(
            GateLivenessMonitor::DEFAULT_BOUND,
            Arc::new(Instant::now),
            Arc::new(reporter),
        ));
    }
    HttpGates {
        normal,
        sse: ConcurrencyGate::new(max_sse, 0),
    }
}
