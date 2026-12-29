//! [`spawn_http_server`]: the accept loop on its own thread, over a dispatcher
//! built from a `ServerConfig`.

use std::net::TcpListener;
use std::sync::Arc;

use super::{spawn_http_dispatcher, HttpGates, HttpServerHandle};
use crate::http_server::monitoring_control_for;
use crate::server::ServerConfig;
use observer_sink::StatsStore;

/// Start the loopback HTTP MCP transport's accept loop on its own thread and
/// return a handle that can stop it.
///
/// The dispatcher is built from `config` through `dispatcher_from_config`,
/// with a monitoring control over `stats_store` (`monitoring_control_for`),
/// and served by `spawn_http_dispatcher`, which does everything below.
///
/// Before anything starts, the listener's local address is read (an `Err`
/// there is returned at once) and the banner
/// `aria-mcp: HTTP listening on 127.0.0.1:<port> (...)` is printed to stderr.
/// Then the listener is set non-blocking and handed to the accept thread,
/// which owns it from then on and is its only closer: it drops the listener
/// when its loop ends.
///
/// SSE isolation: SSE streams (`GET /api/events`) use a SEPARATE
/// SSE gate (default `MAX_SSE_CONNECTIONS` concurrent, maxQueued=0). The
/// normal gate slot is released as soon as SSE intent is detected; the SSE gate
/// slot is then acquired and held for the full stream lifetime. Normal POST /
/// JSON-RPC traffic is never blocked by idle SSE clients.
///
/// Two fallbacks keep the stop path working. If the listener cannot be made
/// non-blocking, one stderr line says so and the loop accepts nothing: it
/// only waits for the stop. If the wake pair cannot be made, the loop polls
/// with a 100 ms timeout and sees the stop flag within one timeout.
///
/// `connection_limit`, `stats_store` and `gates` are as in
/// [`serve_http`](super::serve_http).
pub fn spawn_http_server(
    listener: TcpListener,
    max_body_bytes: usize,
    config: ServerConfig,
    stats_store: Option<Arc<StatsStore>>,
    connection_limit: Option<usize>,
    gates: HttpGates,
) -> std::io::Result<HttpServerHandle> {
    // Advisory fields are wired through `dispatcher_from_config`, the shared
    // construction function every server loop and the runtime's hand-off call.
    // Deleting either advisory builder call there simultaneously breaks this
    // loop AND the stdio loop.
    let dispatcher = Arc::new(crate::server::dispatcher_from_config(
        config,
        monitoring_control_for(stats_store.as_ref()),
    ));
    spawn_http_dispatcher(listener, max_body_bytes, dispatcher, stats_store, connection_limit, gates)
}
