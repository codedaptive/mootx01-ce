// RemoteWakeIntegrationTests.swift
//
// Tests for handleRemoteNotification: accept/reject and event emission.
// Split from ZoneSubscriptionTests.swift. All tests inject a CloudZoneFake so no
// live CloudKit container is needed; payloads come from RemoteWakeParserTests.payload.
//
// Waits:
//   Positive waits end as soon as the event or state arrives; their 30 s bound
//   bounds how long the test waits for it. The wrong-zone check is a negative
//   check over a fixed 100 ms.
//
// Cleanup: async actor-isolated engine.disable() cannot live in a defer block
// (defer blocks are synchronous in Swift 6). Cleanup is called explicitly at
// the end of each test. See AdaptivePollSchedulerTests.swift for the same pattern.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
@testable import ConvergenceKitCloudKit

// MARK: - Suite 3: handleRemoteNotification integration

@Suite("RemoteWake — handleRemoteNotification integration")
struct RemoteWakeIntegrationTests {

    // MARK: - Helpers

    static func makeEnabledEngine(cloud: CloudZoneFake) async throws
        -> (CloudKitSyncEngine, any Storage)
    {
        let storage = try await TwoEstateFixture.makeStorage()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: TwoEstateFixture.manifest, storage: storage)
        return (engine, storage)
    }

    // MARK: - Tests

    @Test("notification for correct zone returns true")
    func correctZoneReturnsTrue() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        let userInfo = RemoteWakeParserTests.payload(
            zoneName: TwoEstateFixture.manifest.zoneIdentifier
        )
        let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
        #expect(consumed == true, "notification targeting the engine's zone must be consumed")

        try await engine.disable()
    }

    @Test("notification for wrong zone returns false")
    func wrongZoneReturnsFalse() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        let userInfo = RemoteWakeParserTests.payload(zoneName: "SomeOtherZone")
        let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
        #expect(consumed == false, "notification for a different zone must NOT be consumed")

        try await engine.disable()
    }

    @Test("unparseable payload returns false without action")
    func unparseablePayloadReturnsFalse() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        let consumed = await engine.handleRemoteNotification(userInfo: [:])
        #expect(consumed == false, "empty / unrecognised payload must return false")

        try await engine.disable()
    }

    @Test("correct zone emits remoteWakeReceived on subscribe() stream")
    func correctZoneEmitsRemoteWakeReceived() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        // subscribeAttached() guarantees the subscriber is attached before the notification fires.
        // A plain subscribe() attaches through an unstructured Task, so under parallel load an emit
        // can race the attachment and be missed.
        let stream = await engine.subscribeAttached()

        // Collect events in a background task, HARD-BOUNDED: the stream read
        // races a timeout child so a missed event fails fast instead of
        // hanging (a for-await deadline check only runs when an event arrives).
        let eventTask = Task<SyncEvent?, Never> {
            await withTaskGroup(of: SyncEvent?.self) { group in
                group.addTask {
                    for await event in stream {
                        if case .remoteWakeReceived = event { return event }
                    }
                    return nil
                }
                group.addTask {
                    try? await Task.sleep(for: .seconds(30))
                    return nil
                }
                let first = await group.next() ?? nil
                group.cancelAll()
                return first
            }
        }

        let userInfo = RemoteWakeParserTests.payload(
            zoneName: TwoEstateFixture.manifest.zoneIdentifier
        )
        let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
        #expect(consumed == true)

        let event = await eventTask.value
        #expect(event != nil,
                "remoteWakeReceived must arrive on the subscribe() stream within 30 s")

        try await engine.disable()
    }

    @Test("wrong zone does not emit remoteWakeReceived")
    func wrongZoneDoesNotEmitEvent() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        let stream = engine.subscribe()

        // Fire a wrong-zone notification and wait a short window for any event.
        let userInfo = RemoteWakeParserTests.payload(zoneName: "UnrelatedZone")
        let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
        #expect(consumed == false)

        // Collect any events for 100 ms.
        let deadline = ContinuousClock.now.advanced(by: .milliseconds(100))
        var gotWakeEvent = false
        let collector = Task<Bool, Never> {
            for await event in stream {
                if case .remoteWakeReceived = event { return true }
                if ContinuousClock.now > deadline { break }
            }
            return false
        }
        try await Task.sleep(until: deadline, clock: .continuous)
        collector.cancel()
        gotWakeEvent = await collector.value
        #expect(!gotWakeEvent,
                "wrong-zone notification must NOT emit remoteWakeReceived")

        try await engine.disable()
    }

    @Test("nudge fires a pull — lastPullAt updates after handleRemoteNotification")
    func nudgeFiresPull() async throws {
        // enablePolling: false → nudge() fires a direct one-shot pull().
        // The pull updates stateActor.lastPullAt, which is observable.
        let cloud = CloudZoneFake()
        let storage = try await TwoEstateFixture.makeStorage()
        let engine = CloudKitSyncEngine(containerIdentifier: nil, enablePolling: false)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: TwoEstateFixture.manifest, storage: storage)

        // Capture lastPullAt before the notification.
        let beforePull = await engine.stateActor.lastPullAt

        let userInfo = RemoteWakeParserTests.payload(
            zoneName: TwoEstateFixture.manifest.zoneIdentifier
        )
        let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
        #expect(consumed == true)

        // Wait for lastPullAt to update (nudge fires pull asynchronously).
        _ = await waitUntil { await engine.stateActor.lastPullAt != beforePull }
        let afterPull = await engine.stateActor.lastPullAt
        #expect(afterPull != beforePull,
                "handleRemoteNotification must trigger a pull cycle (lastPullAt must update)")

        try await engine.disable()
    }
}
