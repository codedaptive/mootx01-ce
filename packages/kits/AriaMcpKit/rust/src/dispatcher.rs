//! The method router — dispatches JSON-RPC requests to handlers.
//!
//! Routes JSON-RPC requests on two lanes. Both handle `initialize`, `ping`,
//! `tools/list`, `tools/call`, `resources/list` and `prompts/list`; every other
//! method name returns a `methodNotFound` error.
//!
//! - The open lane (`Dispatcher::handle`: stdio, the HTTP loopback route) lists
//!   the public v2 tools, and its `tools/call` decodes and dispatches through the
//!   v2 surface (`crate::surface::SelectedSurface`), which covers every ARIA v2
//!   tool. It never lists or dispatches a community tool.
//! - The authenticated lane (`Dispatcher::handle_authenticated`) lists the
//!   first-party provider's 28 tools (`crate::first_party_provider`), then the
//!   host's community tools (`crate::community_handler::CommunityToolHandler`),
//!   and dispatches only those, with the lane's recall policy. Its `initialize`
//!   also carries the provider's discovery record. No public v2 tool is
//!   reachable on it.
//!
//! On either lane an unknown tool name is rejected with METHOD_NOT_FOUND.
//!
//! # Session ledger
//!
//! The `Dispatcher` owns a `SurfacedRecallLedger` that tracks which drawer ids
//! have been returned to the AI client by `moot_memory_search` in this session.
//! When a dereference verb (`moot_withdraw_memory`, `moot_update_memory`,
//! `moot_confirm_memory`, `moot_move_memory`) targets an id that is present in
//! the ledger, the tool runner calls `coordinator.mark_recall_used` to flip the
//! trace-row reward bit to 1.0, except when the target was never resolved (the
//! row is absent or above the ceiling, or a non-user `accept` was refused first).
//!
//! Interior mutability: the ledger uses `Mutex` internally so `Dispatcher` stays
//! `&self` on `handle` (required by the single-threaded stdio loop).
//!
//! # Vault job ledger
//!
//! The `Dispatcher` also owns a `VaultJobLedger` that records completed vault
//! export/import jobs. `moot_vault_export` and `moot_vault_import` record a
//! completed `VaultJobRecord` in the ledger (Rust backend is synchronous).
//! `moot_vault_job` looks up the record by job ID. The ledger is bounded to
//! 100 entries to prevent unbounded memory growth in long-running servers.
//!
//! # Layout
//!
//! One item per file under `dispatcher/`: the struct in `dispatcher_struct.rs`,
//! its impl blocks in `dispatcher_*.rs` and the per-method files, each test
//! module beside the code it tests. This file declares them and re-exports the
//! public items at their `crate::dispatcher::` paths.

mod admin_estates_snapshot;
mod authenticated_lane_host;
mod authenticated_lane_host_mcp_tool_host;
mod authenticated_tools_call;
mod dispatcher_accessors;
mod dispatcher_builders;
mod dispatcher_construction;
mod dispatcher_open_lane;
mod dispatcher_struct;
mod dispatcher_tools_call;
mod foreground_gate;
mod foreground_ticket_due;
mod handle_authenticated;
mod holding_foreground_gate;
mod hosted_estates_listing;
mod lattice_snapshot;
mod memory_tool_schema;
mod open_lane_host;
mod open_lane_host_mcp_tool_host;
mod route_authenticated;
mod rpc_response;
mod schema_version_gate;
mod stop_signal;
mod update_advisory_provider;
mod with_community_handler;
mod with_stop_signal;

#[cfg(test)]
mod authenticated_tools_call_tests;
#[cfg(test)]
mod catalog_sync_tests;
#[cfg(test)]
mod dispatcher_test_support;
#[cfg(test)]
mod foreground_gate_tests;
#[cfg(test)]
mod foreground_ticket_due_tests;
#[cfg(test)]
mod frozen_command_tests;
#[cfg(test)]
mod handle_authenticated_tests;
#[cfg(test)]
mod holding_foreground_gate_tests;
#[cfg(test)]
mod open_lane_host_mcp_tool_host_tests;
#[cfg(test)]
mod partial_cue_frame_tests;
#[cfg(test)]
mod route_authenticated_tests;
#[cfg(test)]
mod rpc_response_tests;
#[cfg(test)]
mod stop_signal_tests;
#[cfg(test)]
mod with_community_handler_tests;

pub use dispatcher_struct::Dispatcher;
pub use update_advisory_provider::UpdateAdvisoryProvider;
use memory_tool_schema::memory_tool_schema;
