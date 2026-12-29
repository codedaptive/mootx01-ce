// http_read_api.rs — the loopback HTTP read-API for moot-mgr.
//
// The loopback HTTP read-API: serves the read-plane endpoints from the
// ObserverSink stats store, the static dashboard assets, plus a token-gated
// control surface. Every request first passes the request gate
// (`request_gate`). Also exposes `apply_control` — the shared verb
// dispatcher both gated surfaces (this HTTP control path and the local IPC
// ControlChannel) route through, so both behave identically.
//
// ============================ SECURITY BOUNDARY =============================
// This is an MCP-adjacent endpoint. Read this block before changing any binding
// or auth check.
//
//  * LOOPBACK ONLY. The listening socket binds to 127.0.0.1 explicitly
//    (`TcpListener::bind("127.0.0.1:port")`). We NEVER bind 0.0.0.0. Off-host
//    peers cannot reach the port at all.
//
//  * READ ENDPOINTS ARE UNAUTHENTICATED BUT READ-ONLY. GET /api/server,
//    /api/estates, /api/events (JSON, or the SSE tail), /api/config, /api/graph, /api/topology/estates
//    return metadata only (counts, enums, ISO-8601 timestamps). GET /api/lane returns the cached
//    manager-lane status, metadata only: a state, a code from the 25-code list,
//    a retry delay and a timestamp; it never calls the lane. No memory/rung
//    content ever crosses this surface. A loopback-only, read-only GET can
//    neither leak content nor mutate state. Reads pass the request gate below
//    like every other request.
//
//  * EVERY REQUEST PASSES THE REQUEST GATE, for every method and every route,
//    before routing (`request_gate`), checked in this order:
//      - Host: a present, non-empty Host must be a loopback host (127.0.0.1,
//        localhost or [::1], with an optional port). Anything else is 421. This
//        is the DNS-rebinding guard.
//      - Origin: a present, non-empty Origin must be a loopback origin. Anything
//        else is 403. This blocks CSRF and cross-origin reads from other local
//        web pages. No response ever carries Access-Control-Allow-Origin.
//      - Body: a body shorter than its declared Content-Length, or a declared
//        length above 64 KiB, is 413 and is never routed.
//    An absent or empty Host or Origin is allowed (curl, native fetch).
//
//  * CONTROL OVER HTTP ALSO NEEDS A BEARER TOKEN. POST /api/control/* (monitoring
//    on/off, set retention, topology default view, estate provision/lifecycle, lane/setup|connect|status)
//    additionally requires Authorization: Bearer <token>, compared in constant
//    time against the host-injected token. A missing or short token is rejected 401.
//    Control is NEVER exposed over plain unauthenticated HTTP. The preferred
//    privileged path is the Unix domain socket (control_channel.rs); this HTTP
//    control surface exists for the browser dashboard's injected token.
// ===========================================================================
//
// Implementation: a hand-rolled std::net loopback listener + minimal HTTP parser,
// mirroring the ARIA_MCP Rust server's transport. Each accepted connection is
// served on a dedicated thread. Parity is enforced at the wire, not the transport.
// One item per file: under `http_read_api/` (`server.rs`: `HttpReadApi`) or `#[path]`-mounted below.

use crate::admin_payloads::merge_admin_sections;

// `start_lane_keep_alive`, `lane_connection_response` and the keep-alive's construction.
#[path = "http_read_api_lane_keep_alive.rs"]
mod lane_keep_alive;

// `is_origin_allowed`, `is_loopback_host` and the port-suffix rule they share.
#[path = "http_read_api_origin_check.rs"]
mod origin_check;
#[path = "http_read_api_host_check.rs"]
mod host_check;
#[path = "http_read_api_origin_suffix.rs"]
mod origin_suffix;
// `trim_ows`: the SP/HTAB-only header-value trim `read_request` and both checks apply.
#[path = "http_read_api_trim_ows.rs"]
mod trim_ows;
// `is_token`: the RFC 9110 header-name check behind `read_request`'s no-response path.
#[path = "http_read_api_header_name_check.rs"]
mod header_name_check;
#[cfg(test)]
#[path = "http_read_api_header_name_check_tests.rs"]
mod header_name_check_tests;
// `parse_content_length`: the Content-Length value check behind `read_request`'s no-response path.
#[path = "http_read_api_content_length.rs"]
mod content_length;
#[cfg(test)]
#[path = "http_read_api_content_length_tests.rs"]
mod content_length_tests;
// `has_malformed_head_line`: the head-line refusals `read_request` answers with no response.
#[path = "http_read_api_head_line_check.rs"]
mod head_line_check;
#[cfg(test)]
#[path = "http_read_api_head_line_check_tests.rs"]
mod head_line_check_tests;
#[cfg(test)]
#[path = "http_read_api_origin_check_tests.rs"]
mod origin_check_tests;
#[cfg(test)]
#[path = "http_read_api_host_check_tests.rs"]
mod host_check_tests;
// `wants_event_stream`: the rule that turns GET /api/events into the SSE live tail.
#[path = "http_read_api_wants_event_stream.rs"]
mod wants_event_stream;
#[cfg(test)]
#[path = "http_read_api_wants_event_stream_tests.rs"]
mod wants_event_stream_tests;
// `HttpReadApi::topology_estates_response`: the GET /api/topology/estates reply.
#[path = "http_read_api_topology_estates.rs"]
mod topology_estates;
// `HttpReadApi::topology_level_response`: the GET /api/graph?level=wings|wing|room reply.
#[path = "http_topology_level.rs"]
mod topology_level;
pub use host_check::is_loopback_host;
pub use origin_check::is_origin_allowed;
use content_length::parse_content_length;
use head_line_check::has_malformed_head_line;
use header_name_check::is_token;
use trim_ows::trim_ows;
use wants_event_stream::wants_event_stream;

mod control_response;
mod control_response_constructors;
#[cfg(test)]
mod control_seam;
mod defer_on_drop;
mod drain_unread;
mod err_string;
mod http_request;
mod http_request_body_truncated;
mod loopback_conn_gate;
mod loopback_conn_gate_admission;
mod not_found;
mod query_value;
mod read_request;
mod request_gate;
mod send_shed_response;
mod server;
mod server_admin_control;
mod server_auth;
mod server_control;
mod server_lifecycle;
mod server_new;
mod server_responses;
mod server_route;
mod server_serve;
#[cfg(test)]
mod server_test_seam;
#[cfg(test)]
mod tests;
mod unix_now_secs;
mod write_response;
pub use control_response::ControlResponse;
pub use loopback_conn_gate::LoopbackConnGate;
pub use query_value::query_value;
pub use server::HttpReadApi;
#[cfg(test)]
pub(crate) use control_seam::ControlSeam;
use err_string::err_string;
