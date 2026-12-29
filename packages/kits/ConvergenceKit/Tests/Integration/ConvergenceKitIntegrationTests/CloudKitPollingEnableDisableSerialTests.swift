// Integration: real engine and in-memory storage, with a held CloudKit service.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit

@Suite struct CloudKitPollingEnableDisableSerialTests {
    @Test func pollingDisableDuringEnable() async throws {
        let fixture = try await LifecycleFixture.make()
        let cloud = HeldCloudDatabase()
        let sleeper = LifecycleSleeper()
        let engine = CloudKitSyncEngine(containerIdentifier: nil, enablePolling: true, schedulerSleep: sleeper.sleep)
        await engine.stateActor.setTestDatabase(cloud)
        let first = Task { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage) }
        await cloud.waitUntilReached()
        let done = LifecycleDoneFlag()
        let second = Task { try await engine.disable(); await done.finish() }
        try #require(await waitUntilDoneOrQueued(done, engine.lifecycleGate))
        await cloud.release()
        try await first.value
        try await second.value
        // disable awaits the poll loop, and the loop awaits its sleep, which counts its cancel
        // before it returns; so no loop runs once every entered sleep is counted cancelled.
        // Whether the first loop entered its sleep at all does not matter for that.
        let counts = sleeper.snapshot
        #expect(counts.entered == counts.cancelled)
        #expect(await engine.pollSchedulerForTesting() == nil)
        let retry: Bool
        do { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage); retry = true }
        catch { retry = false }
        #expect(retry)
        if retry {
            #expect(await engine.pollSchedulerForTesting() != nil)
        }
        try await engine.disable()
        await fixture.storage.close()
    }

    @Test func pollingEnableDuringEnable() async throws {
        let fixture = try await LifecycleFixture.make()
        let cloud = HeldCloudDatabase()
        let sleeper = LifecycleSleeper()
        let engine = CloudKitSyncEngine(containerIdentifier: nil, enablePolling: true, schedulerSleep: sleeper.sleep)
        await engine.stateActor.setTestDatabase(cloud)
        let first = Task { try await engine.enable(manifest: fixture.manifest, storage: fixture.storage) }
        await cloud.waitUntilReached()
        let done = LifecycleDoneFlag()
        let second = Task { () -> SyncError? in
            do {
                try await engine.enable(manifest: fixture.manifest, storage: fixture.storage)
                await done.finish()
                return nil
            } catch let error as SyncError {
                await done.finish()
                return error
            } catch {
                await done.finish()
                return .transportFailure(detail: String(describing: error))
            }
        }
        try #require(await waitUntilDoneOrQueued(done, engine.lifecycleGate))
        await cloud.release()
        try await first.value
        #expect(await second.value == .alreadyEnabled)
        try #require(await yieldUntil { sleeper.snapshot.entered >= 1 })
        // A second loop started beside the first gets these yields to reach its sleep.
        for _ in 0..<1_000 { await Task.yield() }
        #expect(sleeper.snapshot.entered - sleeper.snapshot.cancelled == 1)
        #expect(await engine.pollSchedulerForTesting() != nil)
        try await engine.disable()
        #expect(await engine.pollSchedulerForTesting() == nil)
        // disable awaited the boxed loop; a loop outside the box would still be sleeping.
        let counts = sleeper.snapshot
        #expect(counts.entered == counts.cancelled)
        await fixture.storage.close()
    }

    @Test func pollingEnableDuringDisable() async throws {
        let gate = OutboundGate()
        let fixture = try await LifecycleFixture.make(authorizer: gate)
        let sleeper = LifecycleSleeper()
        let engine = CloudKitSyncEngine(containerIdentifier: nil, enablePolling: true, schedulerSleep: sleeper.sleep)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        await engine.stateActor.holdDrainSleep()
        try await engine.enable(manifest: fixture.manifest, storage: fixture.storage)
        // The first loop is in its sleep before the disable, so the disable's stop is counted as one cancel.
        try #require(await yieldUntil { sleeper.snapshot.entered >= 1 })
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
        let enabled: Bool
        if case .disabled = await engine.state { enabled = false } else { enabled = true }
        #expect(enabled)
        let running = await engine.pollSchedulerForTesting() != nil
        #expect(running)
        if running {
            // Both counted: the first loop's sleep cancelled by the disable, the second loop's sleep entered.
            #expect(await yieldUntil { sleeper.snapshot.cancelled >= 1 && sleeper.snapshot.entered >= 2 })
            #expect(sleeper.snapshot.entered - sleeper.snapshot.cancelled == 1)
        }
        try await engine.disable()
        let stopped = await engine.pollSchedulerForTesting() == nil
        #expect(stopped)
        if stopped {
            // disable awaited the loop, and the loop its sleep, so every entered sleep is counted cancelled.
            let counts = sleeper.snapshot
            #expect(counts.entered == counts.cancelled)
        }
        await fixture.storage.close()
    }

    @Test func pollingDisableAwaitsLoop() async throws {
        let fixture = try await LifecycleFixture.make()
        let sleeper = LifecycleSleeper()
        let engine = CloudKitSyncEngine(containerIdentifier: nil, enablePolling: true, schedulerSleep: sleeper.sleep)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        try await engine.enable(manifest: fixture.manifest, storage: fixture.storage)
        try #require(await yieldUntil { sleeper.snapshot.entered >= 1 })
        sleeper.armCancelHold()
        let disable = Task { try await engine.disable() }
        // The loop is held in its cancelled sleep, so a disable that awaits the loop has not torn down the state actor.
        #expect(await yieldUntil({ await !engine.stateActor.isEnabled }, limit: 10_000) == false)
        sleeper.releaseCancelHold()
        try await disable.value
        #expect(await !engine.stateActor.isEnabled)
        let counts = sleeper.snapshot
        #expect(counts.entered == counts.cancelled)
        await fixture.storage.close()
    }
}
