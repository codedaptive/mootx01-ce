// AutoPushOnWriteTests.swift
//
// Integration tests (AutoPushOnWriteTests suite) for OutboxDrainDebouncer:
//   - local write → outbox append → debouncer arms → push fires automatically (B-11)
//
// Timing strategy:
//   The integration tests give the engine's drain debouncer a ManualSleeper as
//   its sleep (CloudKitStateActor._drainSleep), so the test, not the production
//   2 s coalescing window, decides when the drain fires. The push that follows
//   is the engine's own automatic push; no test calls push().

import Testing
import Foundation
import PersistenceKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - AutoPushOnWriteTests

/// Integration test: local write → automatic push to CloudZoneFake (B-11 end-to-end).
///
/// Builds a TwoEstateFixture (two engines sharing a CloudZoneFake) and writes a row
/// to estate A. The debouncer arms automatically in recordOutbound() after the outbox
/// append. When its coalescing-window sleep ends the trigger calls push(), and the
/// CKRecord lands in CloudZoneFake — all without a manual push() call.
///
/// Each engine whose drain a test depends on sleeps on a ManualSleeper, so the test
/// ends the coalescing window by releasing that sleep instead of waiting out 2 s.
@Suite("AutoPushOnWrite — debouncer integration")
struct AutoPushOnWriteTests {

    @Test("injected drain sleep receives the coalescing window and release pushes the write")
    func injectedDrainSleepPushesObservedWrite() async throws {
        let storageA = try await TwoEstateFixture.makeStorage()
        let storageB = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let fixture = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud)
        let sleeper = ManualSleeper()
        await fixture.engineA.stateActor.setTestDrainSleep { try await sleeper.sleep($0) }
        try await fixture.setUp()

        try await fixture.writeA(row: [
            "id": .uuid(UUID()),
            "title": .text("injected drain"),
            "value": .int(42)
        ])

        let sleeping = await waitUntil { await sleeper.pendingDurations.count == 1 }
        #expect(sleeping)
        #expect(await sleeper.requested == [OutboxDrainDebouncer.Constants.coalescingWindow])
        #expect(await cloud.dataRecordCount(in: TwoEstateFixture.zoneID) == 0)

        await sleeper.releaseAll()
        let appeared = await waitUntil {
            await cloud.dataRecordCount(in: TwoEstateFixture.zoneID) > 0
        }
        #expect(appeared)
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
    }

    @Test("local write lands in CloudZoneFake automatically without manual push()")
    func autodrainOnWrite() async throws {
        // Build fixture components separately so we hold a direct reference to
        // CloudZoneFake for polling — avoids crossing the TwoEstateFixture actor
        // boundary inside the poll-deadline loop.
        let storageA = try await TwoEstateFixture.makeStorage()
        let storageB = try await TwoEstateFixture.makeStorage()
        let cloud    = CloudZoneFake()
        let fixture  = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud)
        let sleeper  = ManualSleeper()
        await fixture.engineA.stateActor.setTestDrainSleep { try await sleeper.sleep($0) }
        try await fixture.setUp()

        let rowID = UUID()

        // writeA: inserts the row and polls until the outbox entry appears.
        // recordOutbound() arms the drain right after that append.
        try await fixture.writeA(row: [
            "id":    .uuid(rowID),
            "title": .text("auto-drain integration"),
            "value": .int(42)
        ])

        // Verify the outbox captured the write (writeA already polls for this,
        // but explicit check makes the failure message clear if something drifts).
        let outboxCount = try await fixture.outboxCountA()
        #expect(outboxCount > 0, "outbox must have an entry after writeA")

        // The armed drain sleeps on the sleeper; releasing it ends the coalescing
        // window. The debouncer then fires push() without any manual push() call:
        // this is the B-11 drain leg under test.
        _ = await waitUntil { await sleeper.pendingDurations.count == 1 }
        await sleeper.releaseAll()
        let zoneID = TwoEstateFixture.zoneID
        let appeared = await waitUntil {
            await cloud.dataRecordCount(in: zoneID) > 0
        }

        #expect(appeared,
                "auto-drain: record must land in CloudZoneFake once the window ends (B-11 drain leg)")
    }

    /// enable() arms the drain when it finds outbox leftovers (B-11), so a
    /// restarted device pushes what the dead process left behind without a manual
    /// push(). The first engine is disabled before its debouncer can fire, so the
    /// cloud is empty and the outbox holds the write; only the fresh engine's
    /// enable() can then deliver it.
    @Test("enable() arms the drain on outbox leftovers; the record lands without push()")
    func enableArmsDrainOnLeftovers() async throws {
        let storageA = try await TwoEstateFixture.makeStorage()
        let storageB = try await TwoEstateFixture.makeStorage()
        let cloud    = CloudZoneFake()
        let fixture  = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud)
        // The first engine's drain sleeps until cancelled, so it cannot push
        // before disable(), however slowly the test runs.
        let firstSleeper = ManualSleeper()
        await fixture.engineA.stateActor.setTestDrainSleep { try await firstSleeper.sleep($0) }
        try await fixture.setUp()

        try await fixture.writeA(row: [
            "id":    .uuid(UUID()),
            "title": .text("leftover drain"),
            "value": .int(7)
        ])
        // disable() cancels the first engine's debouncer, so nothing has been pushed.
        try await fixture.engineA.disable()
        let zoneID = TwoEstateFixture.zoneID
        #expect(await cloud.dataRecordCount(in: zoneID) == 0, "nothing pushed before the restart")
        #expect(try await fixture.outboxCountA() > 0, "the write is still queued in the durable outbox")

        // A bare restart, not fixture.restartEngine, which detaches the drain.
        let fresh = CloudKitSyncEngine(containerIdentifier: nil)
        let freshSleeper = ManualSleeper()
        await fresh.stateActor.setTestDrainSleep { try await freshSleeper.sleep($0) }
        await fresh.stateActor.setTestDatabase(cloud)
        try await fresh.enable(manifest: fixture.manifestA, storage: storageA)

        #expect(await fresh.stateActor.drainDebouncer != nil, "enable() builds the debouncer")
        // enable() armed the drain on the leftovers; releasing its sleep ends the window.
        _ = await waitUntil { await freshSleeper.pendingDurations.count == 1 }
        await freshSleeper.releaseAll()
        let appeared = await waitUntil {
            await cloud.dataRecordCount(in: zoneID) > 0
        }
        #expect(appeared, "enable() must arm the drain on leftovers so the record lands without push()")
        try await fresh.disable()
    }

    /// The harness's restartEngine hands back an engine with no background drain, so
    /// explicit-transport scenarios see only the pushes and pulls they issue.
    ///
    /// The proof is ordered by events, not by outwaiting the 2 s window. The first
    /// engine's armed drain sleeps on a ManualSleeper and is cancelled by the
    /// restart's disable(). The fresh engine's enable() arms a drain on the
    /// leftovers, and restartEngine awaits that debouncer's cancel(), after which it
    /// cannot trigger (OutboxDrainDebouncer.cancel, see
    /// teardownRaceNoTriggerAfterCancel); with no debouncer left, nothing re-arms. So
    /// when restartEngine returns no drain remains that could push.
    @Test("restartEngine returns an engine with no drain, and leftovers stay queued")
    func restartEngineCarriesNoDrain() async throws {
        let storageA = try await TwoEstateFixture.makeStorage()
        let storageB = try await TwoEstateFixture.makeStorage()
        let cloud    = CloudZoneFake()
        let fixture  = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud)
        let sleeper  = ManualSleeper()
        await fixture.engineA.stateActor.setTestDrainSleep { try await sleeper.sleep($0) }
        try await fixture.setUp()

        try await fixture.writeA(row: [
            "id":    .uuid(UUID()),
            "title": .text("no drain after restart"),
            "value": .int(8)
        ])
        // The first engine's drain is armed and parked on the sleeper.
        #expect(await waitUntil { await sleeper.pendingDurations.count == 1 })
        let fresh = try await fixture.restartEngine(fixture.engineA, storage: storageA)

        #expect(await sleeper.pendingDurations.isEmpty, "the restart cancelled the first engine's drain")
        #expect(await fresh.stateActor.drainDebouncer == nil)
        let zoneID = TwoEstateFixture.zoneID
        #expect(await cloud.dataRecordCount(in: zoneID) == 0, "no background push after restartEngine")
        #expect(try await fixture.outboxCountA() > 0)
        try await fresh.disable()
    }
}
