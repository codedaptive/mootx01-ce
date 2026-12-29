// NoSyncEngine.swift
//
// Single-device passthrough. enable() throws alreadyEnabled on
// repeat calls; push()/pull() throw notEnabled before enable; all
// produce empty receipts when enabled. subscribe() returns a stream
// that closes when the caller cancels.
//
// Used when sync is structurally not wanted (development,
// tests, deployments without iCloud or federation).

import Foundation
import SubstrateTypes
import ConvergenceKit
import PersistenceKit
// Do not reimplement substrate math: SubstrateTypes, SubstrateKernel and
// SubstrateML carry the conformance-gated primitives
// (docs/engineering/HARNESS_REFERENCE.md).

public final class NoSyncEngine: SyncEngine, Sendable {
    let stateActor: StateActor

    public init() {
        self.stateActor = StateActor()
    }

    public func enable(manifest: SyncManifest, storage: any Storage) async throws {
        try await stateActor.enable(manifest: manifest)
    }

    public func disable() async throws {
        await stateActor.disable()
    }

    public func push() async throws -> SyncReceipt {
        guard await stateActor.isEnabled else { throw SyncError.notEnabled }
        return SyncReceipt.empty
    }

    public func pull() async throws -> SyncReceipt {
        guard await stateActor.isEnabled else { throw SyncError.notEnabled }
        return SyncReceipt.empty
    }

    public func subscribe() -> AsyncStream<SyncEvent> {
        AsyncStream { continuation in
            // Never emits. Caller cancels by cancelling its task.
        }
    }

    public var state: SyncState {
        get async { await stateActor.currentState }
    }
}
