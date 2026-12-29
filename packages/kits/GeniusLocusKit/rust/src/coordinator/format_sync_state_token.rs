//! `format_sync_state_token`: Convert a ConvergenceKit `SyncState` + backend name to the canonical
//! sync token.

use super::*;

/// Convert a ConvergenceKit `SyncState` + backend name to the canonical sync token.
///
/// This is the single formatting function for the `sync:` field in
/// `moot_estate_status`. Any vocabulary change here MUST be reflected in
/// `ARIA_MCP_INTERFACE.md`.
///
/// Vocabulary (fixed contract):
///   "local-only"                              — no engine registered
///   "<backend> (idle)"                        — engine disabled
///   "<backend> (enabled, zone: <z>)"          — engine enabled (non-federation)
///   "federation (in-process, zone: <z>)"      — federation enabled (v1.0 in-process)
///   "<backend> (syncing, direction: <d>)"     — engine mid-sync
///   "<backend> (error: <e>)"                  — engine error state
pub fn format_sync_state_token(state: &SyncState, backend_name: &str) -> String {
    match state {
        SyncState::Disabled => format!("{backend_name} (idle)"),
        SyncState::Enabled { zone, .. } => {
            if backend_name == "federation" {
                // Federation wire transport is in-process today, so report "in-process"
                // rather than "connected" to avoid promising a network transport.
                format!("federation (in-process, zone: {zone})")
            } else {
                format!("{backend_name} (enabled, zone: {zone})")
            }
        }
        SyncState::Syncing { direction } => {
            // Display (not Debug): the direction renders as the canonical camelCase
            // token ("bidirectional", "pushOnly", "pullOnly"); Debug would give
            // PascalCase names outside the vocabulary.
            format!("{backend_name} (syncing, direction: {direction})")
        }
        SyncState::Errored { error, .. } => {
            // Display (not Debug) so the error string is human-readable.
            format!("{backend_name} (error: {error})")
        }
    }
}
