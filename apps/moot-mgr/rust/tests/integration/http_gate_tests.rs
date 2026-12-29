// http_gate_tests.rs — end-to-end vectors for the request gate that every request
// off the moot-mgr loopback listener passes BEFORE routing and BEFORE any handler:
//   1. Host present and not loopback          -> 421 misdirected_request
//   2. Origin present and not loopback        -> 403 forbidden_origin
//   3. declared Content-Length > body received -> 413 payload_too_large
// Before the gate, a non-token header name gets no response (read_request returns None).
// plus the loopback-host predicate table and the rule that no response ever carries
// Access-Control-Allow-Origin. Contract: loopback-consumers-contract.md (Request gate,
// Loopback host, Body cap parity, End-to-end vectors T1..T13). Normative source:
// docs/reference/LOOPBACKHTTP_SPEC.md §6 and §7.
//
// Every exchange is a raw TCP write, so Host, Origin and Content-Length go on the wire
// exactly as the vector states them. SCRATCH stores and temp dirs only.
//
// The SSE vectors T14a and T14b run against the Rust SSE route in event_stream_tests.rs,
// not here.

// The shared harness binds a Unix-domain-socket control channel through
// `ResidentHost::start`, so this suite is Unix-only, as in http_control_tests.rs.
//
// The vectors are split by behaviour under `http_gate_tests/`; `support.rs` holds the
// harness, re-exported here for the files that use it as `crate::http_gate_tests::X`.

mod contract_coverage;
mod contract_rules;
mod non_utf8_head;
mod support;
mod vectors;

pub(crate) use support::{
    assert_heads_get_no_response, assert_no_cors, bearer, exchange, loopback_host, raw_exchange, request, started_host,
    BODY_403, BODY_421, STATUS_200, TOKEN,
};
