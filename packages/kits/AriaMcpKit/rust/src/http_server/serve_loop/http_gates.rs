//! [`HttpGates`]: the transport's two concurrency gates.

use std::sync::Arc;

use serving_lib::ConcurrencyGate;

/// The two concurrency gates the loopback HTTP transport runs on.
///
/// `normal` bounds POST and JSON-RPC traffic. `sse` bounds long-lived
/// `GET /api/events` streams so idle SSE clients cannot starve normal
/// requests. Production builds both from the environment through
/// [`http_gates_from_env`](super::http_gates_from_env); a test constructs them
/// directly to pin exact capacities, because the environment is process-global
/// and cargo runs the test binary on many threads at once.
pub struct HttpGates {
    pub normal: Arc<ConcurrencyGate>,
    pub sse: Arc<ConcurrencyGate>,
}
