//! [`run_http_loop`]: the config-taking HTTP transport entry tests drive.

use std::sync::Arc;

use super::serve_loop::{http_gates_from_env, serve_http};
use crate::server::ServerConfig;
use observer_sink::StatsStore;

/// Run the resident loopback HTTP MCP transport on an already-bound listener
/// until `connection_limit` is reached, with the gates read from the
/// environment (`http_gates_from_env`), building its dispatcher from `config`
/// (`spawn_http_server`). Returns `Err` when `serve_http` does.
///
/// Production does not call this: `runtime::run_mounted_with` builds its
/// dispatcher through its hand-off, which builds it through the same
/// `dispatcher_from_config`, and serves it with `run_http_dispatcher`. This is
/// the config-taking entry tests drive.
///
/// The caller is responsible for binding the listener before passing it here.
/// In production, `runtime/run_mounted_with.rs` calls [`bind_loopback`](super::bind_loopback) and passes the result
/// to `run_http_dispatcher`; in tests, the test binds its own listener on
/// port 0 and moves it in.
/// Owning the bind at the call site eliminates the window between acquiring
/// a free port and the server thread calling accept on it.
///
/// `connection_limit` is forwarded unchanged to `serve_http`: `None` serves
/// forever; `Some(n)` returns after accepting at least `n` connections.
///
/// The split between this function and `serve_http` exists so a test can
/// drive this entry point
/// (`run_http_loop_delegates_to_serve_http_with_both_advisories`) while a
/// sibling test drives `serve_http` directly
/// (`both_advisories_surface_via_http_construction_path`). Inserting a neuter
/// (`config.update_advisory = None`) inside this body turns the first test
/// RED and leaves the second GREEN, confirming the two tests cover different
/// routing paths.
pub fn run_http_loop(
    listener: std::net::TcpListener,
    max_body_bytes: usize,
    config: ServerConfig,
    stats_store: Option<Arc<StatsStore>>,
    connection_limit: Option<usize>,
) -> std::io::Result<()> {
    serve_http(listener, max_body_bytes, config, stats_store, connection_limit, http_gates_from_env())
}
