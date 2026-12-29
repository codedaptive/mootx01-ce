// Integration: real Federation engine, observer and in-memory durable outbox.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit

@Suite struct FederationEnableDisableSerialTests {
    @Test func enableDuringDisable() async throws {
        let gate = OutboundGate()
        let fixture = try await LifecycleFixture.make(authorizer: gate)
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: fixture.manifest, storage: fixture.storage)
        _ = try await fixture.insert()
        await gate.waitUntilReached()
        let disable = Task { try await engine.disable() }
        try #require(await yieldUntil { await !engine.stateActor.isEnabled })
        let done = LifecycleDoneFlag()
        let enable = Task {
            do { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage); await done.finish(); return true }
            catch { await done.finish(); return false }
        }
        try #require(await waitUntilDoneOrQueued(done, engine.lifecycleGate))
        await gate.release()
        try await disable.value
        #expect(await enable.value)
        let state = await engine.state
        let enabled: Bool
        if case .disabled = state { enabled = false } else { enabled = true }
        #expect(enabled)
        if enabled {
            #expect((try? await engine.push()) != nil)
            let id = try await fixture.insert()
            // The second arrival: the first was the capture before the disable.
            try #require(await yieldUntil { await gate.arrivalCount >= 2 })
            let stop = Task { try await engine.disable() }
            await gate.release()
            try await stop.value
            #expect(try await FedOutboxStore.readBatch(from: fixture.storage, table: FederationSyncEngine.outboxTable)
                .filter { $0.rowKey == id.uuidString }.count == 1)
        }
        await fixture.storage.close()
    }

    @Test(arguments: [false, true])
    func callDuringEnable(secondIsEnable: Bool) async throws {
        let captureGate = OutboundGate()
        let fixture = try await LifecycleFixture.make(authorizer: captureGate)
        let storage = HeldFederationStorage(fixture.storage)
        let engine = FederationSyncEngine()
        let first = Task { try await engine.enable(manifest: fixture.manifest, storage: storage) }
        await storage.gate.wait()
        let done = LifecycleDoneFlag()
        let second = Task { () -> SyncError? in
            do {
                if secondIsEnable { try await engine.enable(manifest: fixture.manifest, storage: storage) }
                else { try await engine.disable() }
                await done.finish()
                return nil
            } catch let error as SyncError { await done.finish(); return error }
            catch { await done.finish(); return .transportFailure(detail: String(describing: error)) }
        }
        try #require(await waitUntilDoneOrQueued(done, engine.lifecycleGate))
        await storage.gate.release()
        try await first.value
        let error = await second.value
        if secondIsEnable {
            #expect(error == .alreadyEnabled)
            let enabled: Bool
            if case .disabled = await engine.state { enabled = false } else { enabled = true }
            #expect(enabled)
            if enabled && error == .alreadyEnabled {
                // One synced table: one observer task, not one per enable.
                #expect(await engine.stateActor.observerTasks.count == 1)
                let id = try await fixture.insert()
                try #require(await yieldUntil { await captureGate.arrivalCount >= 1 })
                let stop = Task { try await engine.disable() }
                await captureGate.release()
                try await stop.value
                #expect(try await FedOutboxStore.readBatch(from: fixture.storage, table: FederationSyncEngine.outboxTable)
                    .filter { $0.rowKey == id.uuidString }.count == 1)
            }
        } else {
            #expect(error == nil)
            let disabled: Bool
            if case .disabled = await engine.state { disabled = true } else { disabled = false }
            #expect(disabled)
            let retrySucceeded: Bool
            do { try await engine.enable(manifest: fixture.manifest, storage: storage); retrySucceeded = true }
            catch { retrySucceeded = false }
            #expect(retrySucceeded)
            let enabled: Bool
            if case .disabled = await engine.state { enabled = false } else { enabled = true }
            #expect(enabled)
        }
        try await engine.disable()
        await fixture.storage.close()
    }
}
