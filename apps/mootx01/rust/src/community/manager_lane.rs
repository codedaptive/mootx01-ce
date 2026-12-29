//! The manager lane: the authenticated loopback HTTP lane moot-mgr uses.
//! Rust twin of apps/mootx01/Sources/MootCommunityDaemon/ManagerLane/.
//!
//! The gate: the setup window that stores a SCRAM-SHA-256 verifier, the
//! two-step exchange that proves the manager password without sending it,
//! the session tokens, the failed-attempt throttle and the owner-only
//! verifier file. `ManagerLaneGate` holds its state behind one lock, takes an
//! injected clock and random source (`os_random_bytes` reads the OS's), and
//! never holds the lock across a verifier store call. HMAC-SHA256 and
//! SHA-256 come from the `hmac` and `sha2` 0.11 crates; PBKDF2 is written
//! over them.
//!
//! The HTTP side: `ManagerLaneListener` binds 127.0.0.1, publishes its port
//! in `manager-lane.port`, reads each request (`read_lane_request`) and
//! answers through `ManagerLaneRouter`, which checks Origin, Host, size and
//! the session token, admits only `ManagerLaneScope`'s calls and forwards
//! them to a `ManagerLaneBackend`. `DispatchManagerLaneBackend` is that
//! backend over a `ManagerLaneDispatch`; `AriaLaneDispatch` (built with
//! `amk-community-hook`) is the dispatch over AriaMcpKit's `Dispatcher`.
//! Nothing logs a request, a token or a body.
//!
//! The opener (Rust only): `SetupControlRouter` answers the setup-control
//! port. `POST /manager/setup-window/challenge` writes a fresh
//! `SetupChallenge` to an owner-only file; `POST /manager/setup-window/open`
//! presenting that value opens the gate's setup window and returns its code.
//! `mootx01 manager-lane setup` is the client.
//!
//! One item per file; a type's verbs are `impl` files beside it.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod accept_loop;
#[cfg(feature = "amk-community-hook")]
mod aria_lane_dispatch;
mod authenticate;
mod base64_bytes;
mod bearer_token;
mod busy_response;
mod client_proof;
mod connection_phase_lock;
mod constant_time_equal;
mod content_length;
mod deadline_remaining;
mod dispatch_manager_lane_backend;
mod exact_integer;
mod exact_json_fields;
mod file_verifier_store;
mod finish_exchange;
mod front_refusal;
mod gate_state;
mod hand_off_connection;
mod hmac_sha256;
mod in_memory_verifier_store;
mod invalid_params_response;
mod issue_token;
mod keyed_hmac_sha256;
mod lane_http_request;
mod lane_json_value;
mod lane_http_response;
mod live_token;
mod make_verifier;
mod manager_lane_admission;
mod manager_lane_backend;
mod manager_lane_dispatch;
mod manager_lane_file_error;
mod manager_lane_gate;
mod manager_lane_listener;
mod manager_lane_refusal;
mod manager_lane_router;
mod manager_lane_scope;
#[cfg(test)]
mod manager_lane_test_support;
mod manager_lane_throttle;
mod manager_lane_verifier;
mod manager_lane_verifier_store;
mod normalize_password;
mod open_exchange;
mod open_setup_window;
mod os_random_bytes;
mod pbkdf2_sha256;
mod port_file_text;
mod production_iterations;
mod read_lane_request;
mod refusal_response;
mod route_open;
mod route_rpc;
mod scram_key_set;
mod scram_keys;
mod serve_connection;
mod server_final;
mod server_first;
mod server_signature;
mod set_verifier;
mod setup_challenge;
mod setup_code_alphabet;
mod setup_code_length;
mod setup_control_port_file_name;
mod setup_control_listener;
mod setup_control_router;
mod setup_max_wrong_codes;
mod setup_window;
mod setup_window_seconds;
mod sha256;
mod start_exchange;
mod trim_optional_whitespace;
mod trim_space_separators;
mod verify_proof;
pub(crate) mod write_owner_only_atomically;

#[cfg(feature = "amk-community-hook")]
pub use aria_lane_dispatch::AriaLaneDispatch;
pub use dispatch_manager_lane_backend::DispatchManagerLaneBackend;
pub use file_verifier_store::FileVerifierStore;
pub use in_memory_verifier_store::InMemoryVerifierStore;
pub use lane_http_request::LaneHttpRequest;
pub use lane_http_response::LaneHttpResponse;
pub use make_verifier::make_verifier;
pub use manager_lane_backend::ManagerLaneBackend;
pub use manager_lane_dispatch::ManagerLaneDispatch;
pub use manager_lane_file_error::ManagerLaneFileError;
pub use manager_lane_gate::ManagerLaneGate;
pub use manager_lane_listener::ManagerLaneListener;
pub use manager_lane_refusal::ManagerLaneRefusal;
pub use manager_lane_router::ManagerLaneRouter;
pub use manager_lane_scope::ManagerLaneScope;
pub use manager_lane_verifier::ManagerLaneVerifier;
pub use manager_lane_verifier_store::ManagerLaneVerifierStore;
pub use os_random_bytes::os_random_bytes;
pub use production_iterations::PRODUCTION_ITERATIONS;
pub use server_final::ServerFinal;
pub use server_first::ServerFirst;
pub use setup_challenge::SetupChallenge;
pub use setup_control_listener::setup_control_listener;
pub use setup_control_port_file_name::SETUP_CONTROL_PORT_FILE_NAME;
pub use setup_control_router::SetupControlRouter;
