//! The client for the daemon's manager lane (S-522, S-527; MOOT_MGR_SPEC §14, §17.1;
//! MOOTX01_CLI_INTERFACE §5.6): the Rust twin of the Swift `ManagerLaneClient` and the
//! `lane/*` control verbs.
//!
//! The read API reaches `apply_lane_control`, `ManagerLaneClient` and `ManagerLaneKeepAlive`;
//! everything else is internal to this module. Under the `test-support` feature those three
//! and the client's, transport's, port file's and keep-alive's types are re-exported as
//! `pub`, so the integration tests can drive the real TCP transport, the port file, and the
//! keep-alive over a scripted lane.

mod apply_lane_control;
mod check_policy;
mod client_final;
mod client_final_message;
mod client_first_bare;
mod decode_json_object;
mod hmac_sha256;
mod keep_alive_cancel;
mod keep_alive_sleeper;
mod lane_connection_payload;
mod lane_control_result;
mod manager_lane_check;
mod manager_lane_client;
mod manager_lane_client_check;
mod manager_lane_client_defaults;
mod manager_lane_client_exchange;
mod manager_lane_client_on_lane;
mod manager_lane_client_state;
mod manager_lane_client_status;
mod manager_lane_client_token;
mod manager_lane_client_verbs;
mod manager_lane_credential;
mod manager_lane_error;
mod manager_lane_http_request;
mod manager_lane_http_response;
mod manager_lane_keep_alive;
mod manager_lane_keep_alive_policy;
mod manager_lane_keep_alive_production;
mod manager_lane_keep_alive_run;
mod manager_lane_keep_alive_status;
mod manager_lane_keep_alive_step;
mod manager_lane_keys;
mod manager_lane_outcome;
mod manager_lane_port_file;
mod manager_lane_reply_cap;
mod manager_lane_step;
mod manager_lane_stop_latch;
mod manager_lane_transport;
mod manager_lane_transport_error;
mod manager_lane_wire;
mod manager_lane_wire_parsers;
mod manager_lane_wire_refusal;
mod parse_server_first;
mod read_capped_line;
mod read_chunked_body;
mod read_lane_reply;
mod scram_constants;
mod server_first;
mod started;
mod tcp_manager_lane_transport;
mod verify_server_final;

pub(crate) use lane_connection_payload::LaneConnectionPayload;

#[cfg(not(feature = "test-support"))]
pub(crate) use apply_lane_control::apply_lane_control;
#[cfg(not(feature = "test-support"))]
pub(crate) use manager_lane_client::ManagerLaneClient;
#[cfg(not(feature = "test-support"))]
pub(crate) use manager_lane_keep_alive::ManagerLaneKeepAlive;

#[cfg(feature = "test-support")]
pub use apply_lane_control::apply_lane_control;
#[cfg(feature = "test-support")]
pub use keep_alive_cancel::KeepAliveCancel;
#[cfg(feature = "test-support")]
pub use keep_alive_sleeper::KeepAliveSleeper;
#[cfg(feature = "test-support")]
pub use manager_lane_check::ManagerLaneCheck;
#[cfg(feature = "test-support")]
pub use manager_lane_client::ManagerLaneClient;
#[cfg(feature = "test-support")]
pub use manager_lane_error::ManagerLaneError;
#[cfg(feature = "test-support")]
pub use manager_lane_keep_alive::ManagerLaneKeepAlive;
#[cfg(feature = "test-support")]
pub use manager_lane_keep_alive_status::ManagerLaneKeepAliveStatus;
#[cfg(feature = "test-support")]
pub use manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;
#[cfg(feature = "test-support")]
pub use manager_lane_outcome::ManagerLaneOutcome;
#[cfg(feature = "test-support")]
pub use manager_lane_step::ManagerLaneStep;
#[cfg(feature = "test-support")]
pub use manager_lane_http_request::ManagerLaneHttpRequest;
#[cfg(feature = "test-support")]
pub use manager_lane_http_response::ManagerLaneHttpResponse;
#[cfg(feature = "test-support")]
pub use manager_lane_port_file::ManagerLanePortFile;
#[cfg(feature = "test-support")]
pub use manager_lane_transport::ManagerLaneTransport;
#[cfg(feature = "test-support")]
pub use manager_lane_transport_error::ManagerLaneTransportError;
#[cfg(feature = "test-support")]
pub use tcp_manager_lane_transport::TcpManagerLaneTransport;

#[cfg(test)] #[path = "scram_vectors_tests_support.rs"] mod scram_vectors_tests_support;
#[cfg(test)] #[path = "hmac_sha256_tests.rs"] mod hmac_sha256_tests;
#[cfg(test)] #[path = "manager_lane_keys_tests.rs"] mod manager_lane_keys_tests;
#[cfg(test)] #[path = "client_first_bare_tests.rs"] mod client_first_bare_tests;
#[cfg(test)] #[path = "parse_server_first_tests.rs"] mod parse_server_first_tests;
#[cfg(test)] #[path = "check_policy_tests.rs"] mod check_policy_tests;
#[cfg(test)] #[path = "client_final_tests.rs"] mod client_final_tests;
#[cfg(test)] #[path = "verify_server_final_tests.rs"] mod verify_server_final_tests;
#[cfg(test)] #[path = "manager_lane_port_file_tests.rs"] mod manager_lane_port_file_tests;
#[cfg(test)] #[path = "manager_lane_reply_cap_tests.rs"] mod manager_lane_reply_cap_tests;
#[cfg(test)] #[path = "read_lane_reply_tests.rs"] mod read_lane_reply_tests;
#[cfg(test)] #[path = "manager_lane_client_tests.rs"] mod manager_lane_client_tests;
#[cfg(test)] #[path = "manager_lane_client_defaults_tests.rs"] mod manager_lane_client_defaults_tests;
#[cfg(test)] #[path = "manager_lane_error_tests.rs"] mod manager_lane_error_tests;
#[cfg(test)] #[path = "manager_lane_wire_tests.rs"] mod manager_lane_wire_tests;
#[cfg(test)] #[path = "lane_control_result_tests.rs"] mod lane_control_result_tests;
#[cfg(test)] #[path = "manager_lane_credential_tests.rs"] mod manager_lane_credential_tests;
#[cfg(test)] #[path = "apply_lane_control_tests.rs"] mod apply_lane_control_tests;
#[cfg(test)] #[path = "lane_connection_payload_tests.rs"] mod lane_connection_payload_tests;
#[cfg(test)] #[path = "manager_lane_keep_alive_policy_tests.rs"] mod manager_lane_keep_alive_policy_tests;
#[cfg(test)] #[path = "manager_lane_keep_alive_tests_support.rs"] mod manager_lane_keep_alive_tests_support;
#[cfg(test)] #[path = "manager_lane_keep_alive_tests.rs"] mod manager_lane_keep_alive_tests;
#[cfg(test)] #[path = "manager_lane_keep_alive_lifecycle_tests.rs"] mod manager_lane_keep_alive_lifecycle_tests;
#[cfg(test)] #[path = "manager_lane_client_token_tests_support.rs"] mod manager_lane_client_token_tests_support;
#[cfg(test)] #[path = "manager_lane_client_check_tests.rs"] mod manager_lane_client_check_tests;
#[cfg(test)] #[path = "manager_lane_client_token_tests.rs"] mod manager_lane_client_token_tests;
#[cfg(test)] #[path = "manager_lane_client_token_ping_tests.rs"] mod manager_lane_client_token_ping_tests;
#[cfg(test)] #[path = "manager_lane_client_fresh_ping_tests.rs"] mod manager_lane_client_fresh_ping_tests;
#[cfg(test)] #[path = "manager_lane_check_tests.rs"] mod manager_lane_check_tests;
#[cfg(test)] #[path = "manager_lane_client_user_check_tests.rs"] mod manager_lane_client_user_check_tests;
#[cfg(test)] #[path = "manager_lane_client_token_port_tests.rs"] mod manager_lane_client_token_port_tests;
#[cfg(test)] #[path = "manager_lane_keep_alive_finish_tests.rs"] mod manager_lane_keep_alive_finish_tests;
#[cfg(test)] #[path = "manager_lane_keep_alive_step_policy_tests.rs"] mod manager_lane_keep_alive_step_policy_tests;
