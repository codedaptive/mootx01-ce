// Integration: real engine and in-memory storage, with a held CloudKit service.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit

@Suite struct CloudKitEnableDisableSerialTests {
    @Test func enableDuringDisable() async throws {
        let gate = OutboundGate()
        let fixture = try await LifecycleFixture.make(authorizer: gate)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        // The re-enable finds the first capture as an outbox leftover and arms its debouncer;
        // a held drain sleep keeps that push out of the one-slot OutboundGate. disable cancels it.
        await engine.stateActor.holdDrainSleep()
        try await engine.enable(manifest: fixture.manifest, storage: fixture.storage)
        await engine.stateActor.detachDrainDebouncer()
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
            let id = try await fixture.insert()
            // The second arrival: the first was the capture before the disable.
            try #require(await yieldUntil { await gate.arrivalCount >= 2 })
            let stop = Task { try await engine.disable() }
            await gate.release()
            try await stop.value
            #expect(try await OutboxStore.readBatch(from: fixture.storage).filter { $0.rowKey == id.uuidString }.count == 1)
        }
        await fixture.storage.close()
    }

    @Test(arguments: [false, true])
    func callDuringEnable(secondIsEnable: Bool) async throws {
        let captureGate = OutboundGate()
        let fixture = try await LifecycleFixture.make(authorizer: captureGate)
        let cloud = HeldCloudDatabase()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        let first = Task { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage) }
        await cloud.waitUntilReached()
        let done = LifecycleDoneFlag()
        let second = Task { () -> SyncError? in
            do {
                if secondIsEnable { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage) }
                else { try await engine.disable() }
                await done.finish()
                return nil
            } catch let error as SyncError { await done.finish(); return error }
            catch { await done.finish(); return .transportFailure(detail: String(describing: error)) }
        }
        try #require(await waitUntilDoneOrQueued(done, engine.lifecycleGate))
        await cloud.release()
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
                await engine.stateActor.detachDrainDebouncer()
                let id = try await fixture.insert()
                try #require(await yieldUntil { await captureGate.arrivalCount >= 1 })
                let stop = Task { try await engine.disable() }
                await captureGate.release()
                try await stop.value
                #expect(try await OutboxStore.readBatch(from: fixture.storage).filter { $0.rowKey == id.uuidString }.count == 1)
            }
        } else {
            #expect(error == nil)
            let disabled: Bool
            if case .disabled = await engine.state { disabled = true } else { disabled = false }
            #expect(disabled)
            let retrySucceeded: Bool
            do { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage); retrySucceeded = true }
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
