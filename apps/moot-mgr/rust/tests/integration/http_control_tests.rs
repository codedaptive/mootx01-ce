// http_control_tests.rs — end-to-end tests for the loopback HTTP read-API, the
// token+Origin-gated HTTP control surface, the UDS control channel, static asset
// serving, and the admin-plane gate, against a real bound listener. SCRATCH
// stores / temp dirs only.

// This suite binds a Unix-domain-socket control channel via `started_host()`,
// so the whole file is Unix-only. The HTTP read-API it also exercises is
// cross-platform, but the shared harness is UDS-coupled; the Windows control
// channel is a named pipe; the named-pipe transport is not exercised by this file.
//
// The tests are split by behaviour under `http_control_tests/`; `support.rs` holds the
// shared harness.

mod admin_plane;
mod conn_cap;
mod contract_coverage;
mod http_control_gate;
mod lifecycle_confirm_name;
mod read_endpoints;
mod static_serving;
mod support;
mod uds_control;
mod uds_request_line;
