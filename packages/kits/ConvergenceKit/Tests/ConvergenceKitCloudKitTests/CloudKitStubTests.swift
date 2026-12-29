// CloudKitStubTests.swift
import Testing
import Foundation
import ConvergenceKit
import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("CloudKitSyncEngine stub")
struct CloudKitStubTests {
    @Test("push does not emit synthetic start signal")
    func pushDoesNotEmitSyntheticStartSignal() async throws {
        // push() on a disabled engine must throw notEnabled, not return a receipt.

        let engine = CloudKitSyncEngine()

        guard case .disabled = await engine.state else {
            Issue.record("engine should start disabled")
            return
        }

        do {
            _ = try await engine.push()
            Issue.record("push() should throw when disabled")
        } catch SyncError.notEnabled {
            // Expected: push() throws when not enabled
        } catch {
            Issue.record("unexpected error: \(error)")
        }
    }
}
