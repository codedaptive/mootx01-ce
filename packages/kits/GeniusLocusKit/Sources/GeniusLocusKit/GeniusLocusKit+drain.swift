// GeniusLocusKit+drain.swift
//
// `drain`: mark an estate draining, then quiesced.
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

    /// Drain an estate — mark it draining, then quiesced, without waiting for work.
    ///
    /// Transitions the estate's mount state to `.draining` and immediately to
    /// `.quiesced`, without inspecting the scheduler or queue or waiting for
    /// in-flight work. Best-effort flushes the vector sidecar after these
    /// transitions unless the estate was opened frozen; a frozen-open estate
    /// leaves its sidecar unwritten.
    ///
    /// The caller is responsible for stopping new work and settling queued or
    /// in-flight work before calling this method. It must also coordinate `close`
    /// so that outstanding work cannot race with estate shutdown. Awaiting this
    /// actor method does not ensure that other asynchronous work suspended at an
    /// `await` has resumed or completed.
    ///
    /// - Parameter handle: The estate to drain. Must be in the registry.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func drain(_ handle: EstateHandle) async throws {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        mountStates[handle] = .draining
        GLKLog.kit.info("draining estate \(handle.estateUUID, privacy: .public)")

        // Telemetry: emit mount-state transition to draining.
        Intellectus.report(.metric(
            name: GLKMetricName.mountStateTransition,
            value: 1.0,
            tags: ["estate_id": handle.estateUUID.uuidString, "state": "draining"],
            ts: Date().timeIntervalSince1970
        ))

        // These state transitions do not inspect the scheduler or queue and have
        // no suspension between them. The caller must stop dispatching new work
        // and settle queued or in-flight work before calling drain.
        // Actor isolation does not ensure completion of work suspended at an await.

        // Transition directly to quiesced without waiting for queue completion.
        mountStates[handle] = .quiesced
        GLKLog.kit.info("drained estate \(handle.estateUUID, privacy: .public) → quiesced")

        // Unless the estate was opened frozen, best-effort flush the dense vector
        // store's resident-array sidecar to keep it current for a cold restart
        // without a full table scan. The caller must settle in-flight encode work
        // before calling drain. Frozen-open estates must not write the sidecar;
        // the `vectors` table remains the source of truth.
        if !matrixFrozenHandles.contains(handle), let vectorStore = vectorStores[handle] {
            try? await vectorStore.flush()
        }

        // Telemetry: emit mount-state transition to quiesced after drain.
        Intellectus.report(.metric(
            name: GLKMetricName.mountStateTransition,
            value: 1.0,
            tags: ["estate_id": handle.estateUUID.uuidString, "state": "quiesced"],
            ts: Date().timeIntervalSince1970
        ))
    }
}
