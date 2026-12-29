//! `run_http_dispatcher`: the resident HTTP transport over a dispatcher
//! already built.

use std::net::TcpListener;
use std::sync::Arc;

use super::serve_loop::{http_gates_from_env, spawn_http_dispatcher};
use crate::dispatcher::Dispatcher;
use observer_sink::StatsStore;

/// Run the resident loopback HTTP MCP transport on an already-bound listener,
/// serving `dispatcher` and blocking the calling thread until the accept
/// thread ends, with the gates read from the
/// environment (`http_gates_from_env`) and no connection limit, so it returns
/// only on failure: `Err` when the listener has no local address, when the
/// accept thread cannot be spawned, or when it panics.
///
/// This is the entry `runtime::run_mounted_with` calls, with the dispatcher
/// its hand-off built and gave the host. `run_http_loop` is the same transport
/// built from a `ServerConfig`.
pub(crate) fn run_http_dispatcher(
    listener: TcpListener,
    max_body_bytes: usize,
    dispatcher: Arc<Dispatcher>,
    stats_store: Option<Arc<StatsStore>>,
) -> std::io::Result<()> {
    spawn_http_dispatcher(listener, max_body_bytes, dispatcher, stats_store, None, http_gates_from_env())?.join()
}
