// GeniusLocusKit+quiesce.swift
//
// `quiesce`: stop accepting new work while keeping the estate open.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import IntellectusLib
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Quiesce an estate — stop accepting new work while keeping the estate open.
    ///
    /// Transitions the estate's mount state from `.mounted` to `.quiesced`. After
    /// this call, verb dispatch methods on the estate will raise
    /// `GeniusLocusKitError.estateQuiesced`. In-flight work that is already being
    /// processed continues; no new work is accepted.
    ///
    /// Quiescing does not close the storage or remove the registry entry. The
    /// caller must call `close(_:)` to remove the estate from the registry.
    ///
    /// Idempotent: quiescing an already-quiesced estate is a no-op.
    ///
    /// - Parameter handle: The estate to quiesce. Must be in the registry.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func quiesce(_ handle: EstateHandle) async throws {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        guard mountStates[handle] != .quiesced else {
            // Already quiesced — idempotent no-op.
            return
        }
        mountStates[handle] = .quiesced
        // The standing-signal scheduler ticks only when `tick(now:)` is called
        // by the owner of the scheduler. By marking the estate as quiesced, the
        // admin plane stops issuing new ticks — no explicit scheduler shutdown
        // is needed here. Signals that are mid-execution complete normally; no
        // new ticks are dispatched once the caller honours the quiesced state.
        GLKLog.kit.info("quiesced estate \(handle.estateUUID, privacy: .public)")

        // Telemetry: emit mount-state transition to quiesced.
        Intellectus.report(.metric(
            name: GLKMetricName.mountStateTransition,
            value: 1.0,
            tags: ["estate_id": handle.estateUUID.uuidString, "state": "quiesced"],
            ts: Date().timeIntervalSince1970
        ))
    }
}
