@testable import ConvergenceKitCloudKitTestSupport
// ZoneSubscriptionTests.swift
//
// Tests for zone subscription registration (register/deregister via CloudZoneFake).
// The remote-wake accelerator (handleRemoteNotification) is tested in
// RemoteWakeParserTests.swift (payload parser) and RemoteWakeIntegrationTests.swift
// (accept/reject and event emission).
//
// All tests inject a CloudZoneFake so no live CloudKit container is needed.
// Engine setup mirrors TwoEstateFixture.setUp() but uses a single estate for
// the subscription tests.
//
// Cleanup: async actor-isolated engine.disable() cannot live in a defer block
// (defer blocks are synchronous in Swift 6). Cleanup is called explicitly at
// the end of each test. See AdaptivePollSchedulerTests.swift for the same pattern.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
@testable import ConvergenceKitCloudKit

// MARK: - Suite 1: Zone subscription register / deregister

@Suite("ZoneSubscription — register and deregister")
struct ZoneSubscriptionRegisterTests {

    // MARK: - Helpers

    /// Provision a single-estate engine backed by a CloudZoneFake.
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

    @Test("register is idempotent: two calls → one subscription in the fake")
    func registerIdempotent() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        try await engine.registerZoneSubscription()
        try await engine.registerZoneSubscription()  // second call — same ID

        let count = await cloud.subscriptionCount
        #expect(count == 1,
                "two saves of the same subscription ID must produce exactly one entry")

        // Explicit cleanup: disable() is async and cannot live in defer.
        try await engine.disable()
    }

    @Test("deregister removes the subscription from the fake")
    func deregisterRemovesSubscription() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        try await engine.registerZoneSubscription()
        let countBefore = await cloud.subscriptionCount
        #expect(countBefore == 1, "subscription should be present after register")

        try await engine.deregisterZoneSubscription()
        let countAfter = await cloud.subscriptionCount
        #expect(countAfter == 0, "subscription should be absent after deregister")

        try await engine.disable()
    }

    @Test("subscription uses the zone-derived ID")
    func subscriptionUsesZoneDerivedID() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        try await engine.registerZoneSubscription()

        let expectedID = CloudKitStateActor.zoneSubscriptionID(
            for: TwoEstateFixture.manifest.zoneIdentifier
        )
        let sub = await cloud.subscription(withID: expectedID)
        #expect(sub != nil,
                "subscription must be stored under the zone-derived ID '\(expectedID)'")

        try await engine.disable()
    }

    @Test("subscription sets shouldSendContentAvailable and clears badge")
    func subscriptionNotificationInfo() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        try await engine.registerZoneSubscription()

        let id = CloudKitStateActor.zoneSubscriptionID(
            for: TwoEstateFixture.manifest.zoneIdentifier
        )
        let sub = await cloud.subscription(withID: id)
        let info = sub?.notificationInfo
        #expect(info?.shouldSendContentAvailable == true,
                "silent-push: shouldSendContentAvailable must be true")
        #expect(info?.shouldBadge == false,
                "zone subscription must not produce badge updates")

        try await engine.disable()
    }

    @Test("deregisterZoneSubscription is safe when no subscription exists")
    func deregisterWhenAbsentIsSafe() async throws {
        let cloud = CloudZoneFake()
        let (engine, _) = try await Self.makeEnabledEngine(cloud: cloud)

        // Call deregister without a prior register — must not throw.
        try await engine.deregisterZoneSubscription()
        #expect(await cloud.subscriptionCount == 0)

        try await engine.disable()
    }
}
