// The integration-group test program for the crate (run with GROUP=integration): tests that
// open a real SQLite store, bind a real socket (TCP or Unix-domain), start a resident host,
// spawn the built binary, or write real files. Every file in this directory is a module of
// this program instead of its own executable, so a change relinks one program, not one per
// file. Run one file's tests with a name filter:
// `CARGO_TEST_ARGS="--test integration <module>::"`. A new test file is added here as
// `mod <file>;`; autotests is off in the manifest, so a file that is not listed does not run.
// Tests that compare a measurement with a target are in the validation program,
// tests/validation/main.rs (GROUP=validation).
//
// `common` (the install-key seed, the closed loopback base, the control socket path and the
// daemon stub) and `serial`
// (the lock for process-wide state) stay in tests/common and tests/serial, because
// src/estate_admin/tests.rs and src/manager/tests.rs include tests/common/daemon_stub.rs
// through `#[path]`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../serial/mod.rs"]
mod serial;

mod daemon_client_inline_tests;
mod estate_admin_new_database_tests;
mod estate_admin_provision_now_tests;
mod estate_admin_tests;
mod estates_route_union_tests;
#[cfg(unix)]
mod topology_estates_route_tests;
#[cfg(unix)]
mod topology_level_route_tests;
#[cfg(unix)]
mod topology_default_view_route_tests;
#[cfg(unix)]
mod event_stream_tests;
#[cfg(unix)]
mod fatal_line_binary_tests;
mod fatal_line_tests;
#[cfg(unix)]
mod http_bearer_scheme_tests;
#[cfg(unix)]
mod http_control_tests;
#[cfg(unix)]
mod http_gate_content_length_tests;
#[cfg(unix)]
mod http_gate_head_refusal_tests;
#[cfg(unix)]
mod http_gate_header_name_tests;
#[cfg(unix)]
mod http_gate_header_ows_tests;
#[cfg(unix)]
mod http_gate_tests;
#[cfg(unix)]
mod http_request_line_tests;
mod install_key_tests;
mod manager_inline_tests;
mod manager_lane_client_fresh_ping_delay_tests;
mod manager_lane_client_status_drop_tests;
mod manager_lane_client_status_guard_tests;
mod manager_lane_client_token_ping_delay_tests;
mod manager_lane_client_token_port_race_tests;
mod manager_lane_client_token_race_tests;
mod manager_lane_client_token_tests_support;
mod manager_lane_keep_alive_tests;
mod manager_lane_keep_alive_inflight_tests;
mod manager_lane_keep_alive_inflight_record_tests;
mod manager_lane_keep_alive_rearm_tests;
mod manager_lane_keep_alive_stop_tests;
mod manager_lane_keep_alive_user_check_tests;
mod manager_lane_keep_alive_user_verb_tests;
mod manager_lane_port_file_tests;
mod manager_lane_transport_tests;
mod manager_tests;
mod new_estate_posture_shipping_tests;
mod new_estate_posture_tests;
mod port_hunt_tests;
#[cfg(windows)]
mod windows_control_tests;
