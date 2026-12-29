// PushRetryAfterFloorTests.swift
//
// Engine-level tests for the server retry-after floor. When a push's outcome
// carries a floor, the next push waits that long on the injected push sleep before its
// first CloudKit call (the step-0 pull included). The floor applies to one push only.
//
// Every test runs on a two-estate fixture. Estate A's outbound drain is detached, and
// its push sleep is a ManualSleeper that the test releases by hand, so no assertion
// depends on the clock. Tests wait on the sleeper's requested durations or on the
// fake's call counter with waitUntil, which returns as soon as the condition holds;
// its hang guard bounds how long the test waits for the condition.

import Testing
import Foundation
import CloudKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKitTestSupport
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - Helpers

/// Estate A, wired for floor tests: outbound drain detached, push sleep replaced.
private struct FloorFixture {
    let fixture: TwoEstateFixture
    let sleeper: ManualSleeper
}

/// Build a fresh fixture. The drain is detached before any write, so no background push
/// lands mid-scenario, and the push sleep is routed to a sleeper the test controls.
private func makeFloorFixture() async throws -> FloorFixture {
    let fixture = try await TwoEstateFixture.make()
    await fixture.engineA.stateActor.detachDrainDebouncer()
    let sleeper = ManualSleeper()
    await fixture.engineA.stateActor.setTestPushSleep { try await sleeper.sleep($0) }
    return FloorFixture(fixture: fixture, sleeper: sleeper)
}

/// Write one item row on estate A under a fresh primary key.
private func writeItem(_ floor: FloorFixture) async throws {
    let id = UUID()
    try await floor.fixture.writeA(row: [
        "id": .uuid(id),
        "title": .text("floor-\(id.uuidString)"),
        "value": .int(1),
    ])
}

/// Write one row on estate A, then push it with `fault` injected on the data write. The
/// push returns normally and the row stays queued. A rate-limit fault also leaves a floor.
private func firstPushFails(_ floor: FloorFixture, with fault: FaultScript) async throws {
    try await writeItem(floor)
    let injector = FaultInjector()
    await injector.enqueue(fault, for: .modifyRecords)
    await floor.fixture.cloud.setFaults(injector)
    _ = try await floor.fixture.engineA.push()
}

/// Start a push on estate A and observe it while it is held by the floor. Waits on the
/// sleeper for the floor request, reads the call counts while the push is held, then
/// releases every sleep and waits for the push to finish.
private func pushHeldByFloor(_ floor: FloorFixture) async throws -> (
    requested: [Duration],
    requestSeen: Bool,
    callsBefore: Int,
    callsWhileHeld: Int
) {
    let engine = await floor.fixture.engineA
    let sleeper = floor.sleeper
    let cloud = await floor.fixture.cloud
    let callsBefore = await cloud.callCount
    let push = Task { try await engine.push() }
    let requestSeen = await waitUntil {
        await sleeper.requested.count == 1
    }
    let requested = await sleeper.requested
    let callsWhileHeld = await cloud.callCount
    await sleeper.releaseAll()
    _ = try await push.value
    return (requested, requestSeen, callsBefore, callsWhileHeld)
}

/// Push on estate A with no floor armed. Waits until the push reaches CloudKit, then
/// reports every floor sleep requested so far. A push that wrongly waits is released by
/// the helper, so the test still finishes and reports the failure.
private func pushWithoutFloor(_ floor: FloorFixture) async throws -> (
    requested: [Duration],
    reachedCloud: Bool
) {
    let engine = await floor.fixture.engineA
    let sleeper = floor.sleeper
    let cloud = await floor.fixture.cloud
    let callsBefore = await cloud.callCount
    let push = Task { try await engine.push() }
    let reachedCloud = await waitUntil {
        await cloud.callCount > callsBefore
    }
    let requested = await sleeper.requested
    await sleeper.releaseAll()
    _ = try await push.value
    return (requested, reachedCloud)
}

// MARK: - Suite

@Suite("PushRetryAfterFloor — a server retry-after floor delays the next push")
struct PushRetryAfterFloorTests {

    @Test("a 30 s rate-limit hint makes the next push wait 30 s before its first CloudKit call")
    func nextPushWaitsThirtySeconds() async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: 30))

        let held = try await pushHeldByFloor(floor)
        let dataWrites = await floor.fixture.cloud.dataModifyCallCount
        let outboxLeft = try await OutboxStore.readBatch(from: floor.fixture.storageA).count

        #expect(held.requestSeen, "the second push must request a floor wait")
        #expect(held.requested == [.seconds(30)])
        #expect(held.callsWhileHeld == held.callsBefore,
                "no CloudKit call may precede the floor wait, step-0 pull included")
        // One data write from the failed first push, one from the waited push.
        #expect(dataWrites == 2)
        #expect(outboxLeft == 0, "the waited push must confirm the row")
    }

    // The clamp is PollTierPolicy.idleIntervalMs (300 000 ms). 1e300 s and +infinity have no
    // usable millisecond value, so both must resolve to that cap rather than to the raw hint.
    @Test("a hint above the idle-tier interval makes the floor wait the 300 s cap",
          arguments: [1e300, Double.infinity])
    func oversizedHintWaitsIdleCap(hint: Double) async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: hint))

        let held = try await pushHeldByFloor(floor)

        #expect(held.requestSeen, "the second push must request a floor wait")
        #expect(held.requested == [.seconds(300)])
    }

    @Test("a NaN, zero or negative hint requests no floor wait", arguments: [Double.nan, 0, -5])
    func unusableHintRequestsNoWait(hint: Double) async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: hint))

        let pushed = try await pushWithoutFloor(floor)

        #expect(pushed.reachedCloud, "the push must reach CloudKit")
        #expect(pushed.requested.isEmpty, "an unusable hint must not request a floor wait")
    }

    @Test("a per-record failure with no hint requests no floor wait")
    func failureWithoutHintRequestsNoWait() async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchFailure(count: 1))

        let pushed = try await pushWithoutFloor(floor)

        #expect(pushed.reachedCloud, "the push must reach CloudKit")
        #expect(pushed.requested.isEmpty, "a hint-less failure must not request a floor wait")
    }

    @Test("the floor applies once: a push after the waited one requests no further wait")
    func floorAppliesOnce() async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: 30))
        let waited = try await pushHeldByFloor(floor)
        #expect(waited.requested == [.seconds(30)])

        // A new row gives the third push real data to send, so it must reach CloudKit.
        try await writeItem(floor)
        let third = try await pushWithoutFloor(floor)
        let dataWrites = await floor.fixture.cloud.dataModifyCallCount

        #expect(third.reachedCloud, "the third push must reach CloudKit")
        #expect(third.requested == [.seconds(30)],
                "the third push must add no floor wait to the one already requested")
        #expect(dataWrites == 3, "the third push must write its row")
    }

    /// Re-enabling cannot revive a push that bound its session before the floor wait.
    @Test("disable then re-enable during the floor wait rejects the waiting push without a data write")
    func disableAndReenableDuringFloorWait() async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: 30))
        let engine = await floor.fixture.engineA
        let manifest = await floor.fixture.manifestA
        let storage = await floor.fixture.storageA
        let sleeper = floor.sleeper
        let cloud = await floor.fixture.cloud

        let push = Task { try await engine.push() }
        let requestSeen = await waitUntil {
            await sleeper.requested.count == 1
        }
        try await engine.disable()
        // The fake database and injected push sleep survive disable. Enable creates
        // and arms a fresh drain for the queued row, so detach it before releasing.
        try await engine.enable(manifest: manifest, storage: storage)
        await engine.stateActor.detachDrainDebouncer()
        let dataWritesBeforeRelease = await cloud.dataModifyCallCount
        await sleeper.releaseAll()

        await #expect(throws: SyncError.notEnabled) {
            try await push.value
        }
        let requested = await sleeper.requested
        let dataWrites = await cloud.dataModifyCallCount
        #expect(requestSeen, "the push must be waiting on the floor before disable")
        #expect(requested == [.seconds(30)])
        #expect(dataWritesBeforeRelease == 1, "only the failed first push may write before release")
        #expect(dataWrites == dataWritesBeforeRelease, "the ended session's push must not write")
    }

    @Test("disable during the floor wait makes the waiting push throw notEnabled and write nothing")
    func disableDuringFloorWait() async throws {
        let floor = try await makeFloorFixture()
        try await firstPushFails(floor, with: .partialBatchRateLimit(count: 1, retryAfter: 30))
        let engine = await floor.fixture.engineA
        let sleeper = floor.sleeper
        let cloud = await floor.fixture.cloud

        let push = Task { try await engine.push() }
        let requestSeen = await waitUntil {
            await sleeper.requested.count == 1
        }
        try await engine.disable()
        await sleeper.releaseAll()

        await #expect(throws: SyncError.notEnabled) {
            try await push.value
        }
        let dataWrites = await cloud.dataModifyCallCount
        #expect(requestSeen, "the push must be waiting on the floor before disable")
        // Only the first push's write: the waiting push re-checks isEnabled before any write.
        #expect(dataWrites == 1)
    }
}
