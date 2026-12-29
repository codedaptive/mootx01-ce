//! Loopback HTTP MCP transport.
//!
//! A client POSTs one JSON-RPC frame and receives one JSON-RPC frame as the
//! `application/json` response body. The JSON-RPC surface is identical to the
//! stdio loop (`server.rs`); only the framing differs (HTTP body vs
//! newline-delimited stdin/stdout).
//!
//! # Accept loop and stop
//!
//! `spawn_http_dispatcher` runs the one accept loop on its own thread and
//! returns an `HttpServerHandle`; `spawn_http_server` builds a dispatcher from
//! a `ServerConfig` and calls it, `serve_http` and `run_http_loop` start it
//! that way and wait for it, and `run_http_dispatcher` (the runtime's entry)
//! starts it on a dispatcher already built and waits for it. The accept thread owns the listener, sets it
//! non-blocking, and waits in `poll(2)` on it and on a wake socket pair.
//! `HttpServerHandle::stop` sets a stop flag, writes one byte to the pair and
//! joins the thread; the thread drops (closes) the listener when its loop ends.
//! Each accepted connection is put back in blocking mode before its worker
//! reads it. This matches the Swift port's `HTTPServer.serveAcceptLoop`.
//!
//! # Concurrency model
//!
//! The accept loop spawns one thread per accepted connection, bounded by a
//! `ConcurrencyGate` (default maxConcurrent=64, maxQueued=256). The accept
//! loop uses a TWO-PHASE gate protocol so it never parks inside the gate:
//!
//!   1. `try_enqueue()` — non-blocking depth check on the accept thread.
//!      Returns false immediately on overflow; the connection is shed inline
//!      with HTTP 503 + `Retry-After: 1`. The accept loop never stalls.
//!   2. `wait_for_slot()` — blocking Condvar wait inside the spawned worker
//!      thread. Enforces `max_concurrent` against the count of *actively
//!      serving* connections, not against queue depth; the accept loop is
//!      already back waiting for the next connection by the time this blocks.
//!
//! The per-connection threads share the `Dispatcher` as an `Arc` (the same
//! one `runtime::run_mounted_with` hands its host) and take turns through one
//! `Mutex<()>` dispatch gate, so this lane dispatches one request at a time.
//! The request bytes are read BEFORE taking the gate — a slow client writing
//! its request cannot hold the Mutex and serialize unrelated concurrent
//! requests. The gate scope covers only the actual dispatch call (`route`),
//! not the socket read.
//!
//! `serve_once` (used by tests) runs synchronously on the caller thread —
//! one connection, no thread spawn. Tests never touch the gate.
//!
//! # Security
//!
//! Binds loopback only (`127.0.0.1`), never `0.0.0.0`. No authentication on the
//! Community-Edition transport; the Enterprise OAuth layer
//! composes above the transport in v2.
//!
//! SECURITY — fixed-port loopback impersonation: the installer wires MCP
//! clients to a fixed `http://127.0.0.1:4242`, and this transport does not
//! authenticate endpoint ownership, so a same-user local process that binds the
//! port before the daemon could impersonate it. This is accepted for CE by
//! design, with these mitigations: (1) the daemon owns the port continuously via
//! launchd `RunAtLoad` + `KeepAlive`, closing the pre-start race in normal use;
//! (2) the listener sets `SO_REUSEADDR`, not `SO_REUSEPORT`, so the port cannot
//! be taken while the daemon is listening; (3) the residual attacker (same-user
//! code-exec killing the daemon and winning a rebind race) already reads the
//! estate files directly (CE is single-user local-first), so impersonation
//! grants almost nothing more. Closing it needs the CLIENT to verify the
//! SERVER's identity, which third-party MCP clients do not support (a
//! client→server token does NOT help: the client hands the secret to whoever
//! holds the port). This transport serves loopback only and carries no
//! endpoint authentication. Do NOT revert HTTP clients to stdio: that undoes
//! the shared-resident-daemon mandate (Spec §6.2).
//!
//! # Layout
//!
//! This file holds only the module documentation, the `mod` lines and the
//! re-exports that keep every `http_server::` path; each item lives in its own
//! file under `http_server/`. It runs past 150 lines because the module has
//! one file per item and its documentation carries the transport's security
//! notes, which belong at the module's head.

mod accept_blocking;
mod accept_connections;
mod accept_wait;
mod aria_host_routes;
mod aria_host_routes_serving_host_routes;
mod bind_loopback;
mod connection_context;
mod content_length;
#[cfg(test)]
mod content_length_tests;
mod control_grants;
mod control_lock;
mod control_unlock;
mod defer_on_drop;
mod drain_unread_body;
mod gate_liveness_reporter;
mod get_graph_snapshot;
mod head_lines;
#[cfg(test)]
mod head_lines_tests;
mod header_fields;
mod header_fields_from_pairs;
#[cfg(test)]
mod header_fields_tests;
mod install_gate_liveness_reporter;
mod installed_gate_liveness_reporter;
#[cfg(test)]
mod is_loopback_host_tests;
mod monitoring_control_for;
mod ms_to_iso8601_utc;
#[cfg(test)]
mod ms_to_iso8601_utc_tests;
mod on_drop;
mod on_drop_drop;
mod read_before;
mod read_request;
mod record_response_counters;
mod route;
mod run_http_dispatcher;
mod run_http_loop;
mod serve_connection;
mod serve_loop;
mod serve_once;
mod serve_sse_connection;
mod set_listener_nonblocking;
mod sleeping_heartbeat_timer;
mod sleeping_heartbeat_timer_heartbeat_timer;
mod topology_snapshot_key;
#[cfg(test)]
mod topology_snapshot_key_tests;
mod transport_counters;
mod write_http_response;
mod write_serving_response;
#[cfg(test)]
mod write_serving_response_tests;
mod write_sse_sink;
mod write_sse_sink_sse_sink;
#[cfg(test)]
mod write_sse_sink_tests;

pub use bind_loopback::bind_loopback;
pub use install_gate_liveness_reporter::install_gate_liveness_reporter;
pub(crate) use monitoring_control_for::monitoring_control_for;
pub(crate) use run_http_dispatcher::run_http_dispatcher;
pub use run_http_loop::run_http_loop;
pub use serve_once::serve_once;
pub use transport_counters::{
    GLOBAL_4XX_COUNTER, GLOBAL_5XX_COUNTER, GLOBAL_INFLIGHT_COUNTER, GLOBAL_INFLIGHT_HWM, GLOBAL_LATENCY_FAST,
    GLOBAL_LATENCY_MID, GLOBAL_LATENCY_NS_TOTAL, GLOBAL_LATENCY_SLOW, GLOBAL_RPC_COUNTER, GLOBAL_SHED_COUNTER,
};

/// Test support for `rust/tests`, not product surface: the accept-loop seams
/// the transport tests drive directly. Compiled only under `cfg(test)` or the
/// dev-only `test-seams` feature, which only this crate's own dev-dependency
/// enables. The production entry is `run_http_dispatcher`.
#[cfg(any(test, feature = "test-seams"))]
pub mod test_seams {
    pub use super::route::route;
    pub use super::serve_loop::{http_gates_from_env, serve_http, spawn_http_server, HttpGates, HttpServerHandle};
}
