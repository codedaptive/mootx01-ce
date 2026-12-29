// syncStateDescription.swift
//
// The sync-state token formatter for moot_estate_status.

import ConvergenceKit
import Foundation
import OSLog

// MARK: - State formatting

/// Convert a ConvergenceKit `SyncState` + backend name to the canonical sync token.
///
/// This is the single formatting function for the `sync:` field in
/// `moot_estate_status`. Any change to the vocabulary here MUST be reflected
/// in `ARIA_MCP_INTERFACE.md`.
///
/// - Parameters:
///   - state: The `SyncState` read from the registered engine.
///   - backendName: "none", "cloudkit", or "federation".
/// - Returns: A single-line token, e.g. `"cloudkit (enabled, zone: moot.default)"`.
func syncStateDescription(state: SyncState, backendName: String) -> String {
    switch state {
    case .disabled:
        return "\(backendName) (idle)"
    case .enabled(let zone, _, _):
        if backendName == "federation" {
            // Federation wire transport is in-process at v1.0 per architecture ruling.
            // Report "in-process" rather than "connected" to avoid over-promising
            // a network transport that does not yet exist in production.
            return "federation (in-process, zone: \(zone))"
        }
        return "\(backendName) (enabled, zone: \(zone))"
    case .syncing(let direction):
        return "\(backendName) (syncing, direction: \(direction))"
    case .error(let err, _):
        return "\(backendName) (error: \(err))"
    }
}
