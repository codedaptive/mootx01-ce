//! EstateHost tests.
//!
//! Tests of the EstateHost contract in ARIA_MCP_SPEC.md §11.7 Estate hosts and
//! mounts, grouped into ten cases, T1-T10, that the pieces of this module number and state
//! in the comment above each group (T2 and T8 are stated in their own programs). T-case tests start with their case id;
//! the start-failure, duty-state and host first-tick tests carry none. Several cases have more than one test, because they
//! check more than one ownership or refusal case. T8 and the in-flight
//! duty-state test wait on real threads (the duty-state test also on a named
//! pipe), so they are in the integration program (`tests/integration/estate_host_tests.rs`). T2 measures
//! stop latency against a 5 s bound, so it is in the validation program
//! (`tests/validation/estate_host_tests.rs`).
//!
//! The API under test is `aria_mcp::estate_host::{EstateHost, EstateHostConfig,
//! EstateHostOwnership, EstatePidMarker}`, `EstateRegistry::open_mount` and
//! `aria_mcp::runtime::validate_mounts` (the posture check). The duty-state tests
//! (`estate_host_tests/duty_state.rs`) check `EstateHost::status()` and `EstateDutyState`; they are not T cases.
//!
//! Every estate here is in memory and lives in one shared coordinator, so the
//! tests need no database files. The only files written are marker files,
//! which go into a `ScratchDir` the test owns.

mod support;
mod capturing_sink;
mod metric_row;
mod expected_scan;
mod first_tick_expectations;
mod lifecycle;
mod marker;
mod refusals;
mod recall_settings;
mod start_failure;
mod duty_state;
mod host_first_tick;
