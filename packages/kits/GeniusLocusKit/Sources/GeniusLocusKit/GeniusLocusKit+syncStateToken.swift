// GeniusLocusKit+syncStateToken.swift
//
// The sync-state query; the vocabulary is in syncStateDescription.swift.

import ConvergenceKit
import Foundation
import OSLog

public extension GeniusLocusKit {

    // MARK: - syncStateToken

    /// Return the canonical sync-status token for `moot_estate_status`.
    ///
    /// Reads the registered engine's `state` property (async, actor-isolated in
    /// the backend) and formats it with `syncStateDescription`. Returns
    /// `"local-only"` when no engine is registered.
    ///
    /// Vocabulary table:
    /// ```
    /// local-only                              — no engine registered
    /// none (idle)                             — NoSyncEngine disabled
    /// none (enabled, zone: <zone>)            — NoSyncEngine enabled
    /// cloudkit (idle)                         — CloudKit disabled
    /// cloudkit (enabled, zone: <zone>)        — CloudKit enabled
    /// cloudkit (syncing, direction: <d>)      — CloudKit syncing
    /// cloudkit (error: <e>)                   — CloudKit error
    /// federation (idle)                       — Federation disabled
    /// federation (in-process, zone: <zone>)   — Federation enabled (in-process v1.0)
    /// federation (syncing, direction: <d>)    — Federation syncing
    /// federation (error: <e>)                 — Federation error
    /// ```
    ///
    /// The token `"connected"` is never returned.
    ///
    /// - Parameter handle: Open estate handle.
    /// - Returns: Canonical sync-status token string.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func syncStateToken(for handle: EstateHandle) async throws -> String {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        guard let entry = syncEngines[handle] else {
            // No engine registered — estate is local-only (no sync configured).
            return "local-only"
        }
        let state = await entry.engine.state
        return syncStateDescription(state: state, backendName: entry.backendName)
    }
}
