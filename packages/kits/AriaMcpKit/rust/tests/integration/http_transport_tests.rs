//! HTTP MCP transport tests over a real loopback TCP socket: integration tests,
//! because binding, connecting or exchanging bytes over a socket is integration.
//!
//! Hardening tests cover:
//!   - GLOBAL_RPC_COUNTER: increments on each dispatched call
//!
//! The tests live in `http_transport_tests/`; `support.rs` holds the in-memory
//! dispatcher, the POST and GET round-trips and the response byte search.

mod support;
mod jsonrpc_round_trip;
mod method_origin_guard;
mod lattice_graph_routes;
mod admin_estates_backend;
mod admin_estates_duty_state;
mod hardening;
mod sse_stream;
mod host_guard;
