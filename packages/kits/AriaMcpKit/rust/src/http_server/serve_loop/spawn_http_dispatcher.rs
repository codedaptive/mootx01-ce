//! `spawn_http_dispatcher`: the accept loop over a dispatcher already built.
//! A child of `serve_loop` so it builds the `HttpServerHandle` whose fields
//! only `serve_loop` and its children see.

use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use super::{HttpGates, HttpServerHandle};
use crate::http_server::accept_connections::accept_connections;
use crate::http_server::accept_wait;
use crate::http_server::connection_context::ConnectionContext;
use crate::dispatcher::Dispatcher;
use observer_sink::StatsStore;

/// Start the loopback HTTP MCP transport's accept loop on its own thread,
/// serving `dispatcher`, and return a handle that can stop it.
/// `spawn_http_server` documents the loop, the banner, the stop path and
/// every other parameter; it builds its dispatcher from a `ServerConfig` and
/// calls this. `runtime::run_mounted_with` reaches it through
/// `run_http_dispatcher` with the dispatcher its hand-off built.
pub(crate) fn spawn_http_dispatcher(
    listener: TcpListener,
    max_body_bytes: usize,
    dispatcher: Arc<Dispatcher>,
    stats_store: Option<Arc<StatsStore>>,
    connection_limit: Option<usize>,
    gates: HttpGates,
) -> std::io::Result<HttpServerHandle> {
    let bound = listener.local_addr()?.port();

    // Read gate parameters back from the gate objects so the banner is truthful
    // when gates is a test-constructed HttpGates rather than one built from env.
    eprintln!("aria-mcp: HTTP listening on 127.0.0.1:{bound} (max body {max_body_bytes} bytes, max_concurrent={}, max_queued={}, max_sse={})",
        gates.normal.max_concurrent, gates.normal.max_queued, gates.sse.max_concurrent);

    let stop_flag = Arc::new(AtomicBool::new(false));
    let (waiter, wake) = accept_wait::new(listener, Arc::clone(&stop_flag));
    let context = ConnectionContext {
        gate: gates.normal,
        sse_gate: gates.sse,
        dispatcher,
        // One dispatch at a time on this lane: every non-SSE request, GETs
        // included, takes this gate for its `route` call, so a slow dispatch
        // (a provider probe, which the host bounds with curl --max-time and
        // caches for 24h) holds every other request on this lane behind it.
        // Only SSE streams (`GET /api/events`) never take it. Holders of the
        // same `Arc<Dispatcher>` outside this transport do not take it.
        dispatch_gate: Arc::new(Mutex::new(())),
        stats_store,
        max_body_bytes,
    };
    let thread = std::thread::Builder::new()
        .spawn(move || accept_connections(waiter, context, connection_limit))?;
    Ok(HttpServerHandle { port: bound, stop_flag, wake, thread })
}
