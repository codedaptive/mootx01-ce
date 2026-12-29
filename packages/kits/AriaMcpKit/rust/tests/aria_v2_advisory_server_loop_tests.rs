//! Server-loop gates for `version_skew` and `update_available` advisories.
//!
//! Tests here drive `run_stdio_loop` and `serve_http` end-to-end with a
//! `ServerConfig` that carries the advisory fields, proving that the wiring
//! inside `dispatcher_from_config` (`.with_version_skew(config.version_skew)`
//! and `.with_update_advisory(config.update_advisory)`) actually reaches the
//! rendered output for BOTH transports. Deleting either builder call from
//! `dispatcher_from_config` will turn the corresponding positive assertions RED
//! for both stdio AND http simultaneously — that is the discrimination property
//! this module establishes.
//!
//! The dispatcher-level gates in `aria_v2_advisory_dispatch_tests.rs` cover
//! the Dispatcher → surface leg. These tests cover the ServerConfig →
//! Dispatcher seam that sits above it.
//!
//! The HTTP test (`both_advisories_surface_via_http_construction_path`) drives
//! the real `serve_http` construction path with a real `ServerConfig`, not a
//! pre-built dispatcher.
//!
//! The tests live in `aria_v2_advisory_server_loop_tests/`: one file per advisory
//! and transport, with the advisory literals and the stdio loop driver in
//! `support.rs`. This module is loaded by `#[path]`, so each piece names its file.

#[path = "aria_v2_advisory_server_loop_tests/support.rs"]
mod support;

#[path = "aria_v2_advisory_server_loop_tests/default_config.rs"]
mod default_config;
#[path = "aria_v2_advisory_server_loop_tests/http_construction.rs"]
mod http_construction;
#[path = "aria_v2_advisory_server_loop_tests/update_available.rs"]
mod update_available;
#[path = "aria_v2_advisory_server_loop_tests/version_skew.rs"]
mod version_skew;
