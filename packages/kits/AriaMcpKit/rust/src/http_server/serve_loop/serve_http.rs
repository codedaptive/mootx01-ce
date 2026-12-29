//! [`serve_http`]: the accept loop run on the calling thread.

use std::sync::Arc;

use super::{spawn_http_server, HttpGates};
use crate::server::ServerConfig;
use observer_sink::StatsStore;

/// Run the loopback HTTP MCP transport on the calling thread: starts the
/// accept loop with [`spawn_http_server`] and waits for it to end by itself,
/// which happens only when `connection_limit` is reached.
///
/// Returns `Err` when the listener has no local address (checked before
/// anything starts), when the accept thread cannot be spawned, or when it
/// panics.
///
/// `connection_limit`: when `None`, serve forever (production). When
/// `Some(n)`, return after accepting at least `n` connections; `Some(0)`
/// accepts one because the accepted counter increments before the limit check.
/// The minimum meaningful value is `Some(1)`. The bounded variant is how tests
/// drive the REAL `ServerConfig → Dispatcher` construction without leaking a
/// thread — the test spawns `serve_http(..., Some(1))`, sends one request,
/// reads the response, then joins the server thread.
///
/// `stats_store`: optional stats store for topology snapshot reads.
///
/// `gates`: the two concurrency gates. Production code passes
/// [`http_gates_from_env()`](super::http_gates_from_env); tests construct
/// [`HttpGates`] directly to pin exact per-test capacities without racing on
/// process-global environment variables (cargo runs integration tests on a
/// shared thread pool).
pub fn serve_http(
    listener: std::net::TcpListener,
    max_body_bytes: usize,
    config: ServerConfig,
    stats_store: Option<Arc<StatsStore>>,
    connection_limit: Option<usize>,
    gates: HttpGates,
) -> std::io::Result<()> {
    spawn_http_server(listener, max_body_bytes, config, stats_store, connection_limit, gates)?.join()
}
