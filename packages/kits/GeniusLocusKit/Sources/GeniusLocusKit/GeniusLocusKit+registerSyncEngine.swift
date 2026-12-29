// GeniusLocusKit+registerSyncEngine.swift
//
// Per-estate sync engine registration and sync-state query surface.
//
// GeniusLocusKit stores at most one SyncEngine per open estate. Callers
// that want sync (CloudKit, Federation, or None) inject the concrete engine
// after `open(_:owner:)` via `registerSyncEngine(_:backendName:for:)`. ARIA
// surfaces query the state through `syncStateToken(for:)` so they can report
// the backend identity and its current state.
//
// GLK imports only the base `ConvergenceKit` protocol module (not the backend-
// specific targets ConvergenceKitNone / CloudKit / Federation). The concrete
// engine type is erased behind `any SyncEngine`; the caller supplies the human-
// readable backend name ("none", "cloudkit", "federation") at registration time.
//
// Vocabulary contract (one token per backend and state combination):
//
//   sync: local-only                          — no engine registered
//   sync: none (idle)                         — NoSyncEngine, disabled
//   sync: none (enabled, zone: <zone>)        — NoSyncEngine, enabled
//   sync: cloudkit (idle)                     — CloudKit, disabled
//   sync: cloudkit (enabled, zone: <zone>)    — CloudKit, enabled
//   sync: cloudkit (syncing, direction: <d>)  — CloudKit, mid-sync
//   sync: cloudkit (error: <e>)               — CloudKit, error
//   sync: federation (idle)                   — Federation, disabled
//   sync: federation (in-process, zone: <z>)  — Federation enabled (v1.0 in-process)
//   sync: federation (syncing, direction: <d>)— Federation mid-sync
//   sync: federation (error: <e>)             — Federation error
//
// The token "connected" is NEVER valid.

import ConvergenceKit
import Foundation
import OSLog

public extension GeniusLocusKit {

    // MARK: - registerSyncEngine

    /// Register a sync engine for the given estate handle.
    ///
    /// Replaces any previously registered engine + label for the handle. Call
    /// after `open(_:owner:)` to wire a ConvergenceKit backend. The engine's
    /// `state` property is read lazily on each `syncStateToken(for:)` call —
    /// GLK does not drive the engine's enable/disable/push/pull lifecycle.
    ///
    /// Callers that want local-only behaviour need NOT call this method.
    /// When no engine is registered, `syncStateToken(for:)` returns `"local-only"`.
    ///
    /// - Parameters:
    ///   - engine: Concrete sync engine conforming to `SyncEngine`.
    ///   - backendName: Human-readable label: `"none"`, `"cloudkit"`, or
    ///     `"federation"`. Callers supply this because GLK imports only the base
    ///     `ConvergenceKit` protocol module and cannot recover the concrete type name.
    ///   - handle: Open estate handle.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func registerSyncEngine(
        _ engine: some SyncEngine,
        backendName: String,
        for handle: EstateHandle
    ) throws {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        syncEngines[handle] = SyncEngineEntry(engine: engine, backendName: backendName)
    }
}
