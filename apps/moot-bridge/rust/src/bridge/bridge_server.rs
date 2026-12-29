use super::BridgeBackend;
use crate::stats::BridgeStats;

mod bridge_server_impl;
mod bridge_set_primary_schema;
mod bridge_status_schema;
mod classify_call;
mod classify_frame;
mod derived_subject;
mod is_failed_tool_response;
mod protocol_error_line;
mod translate_call;

/// The bridging MCP server. Owns the two backends and the mutable primary index;
/// the run loop is the single owner (one client line at a time), so no lock is
/// needed around the primary pointer.
pub struct BridgeServer {
    backends: Vec<BridgeBackend>,
    /// Index into `backends` of the current primary. Flipped by bridge_set_primary.
    primary_index: usize,
    stats: BridgeStats,
    /// Running counter for fresh secondary-request ids (disjoint id space).
    next_secondary_id: i64,
    /// Diagnostic lines raised by `handle_message` and not yet taken by the caller.
    pending_diagnostics: Vec<String>,
}
