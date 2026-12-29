import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@_spi(EstateMaintenance) @testable import GeniusLocusKit

// SensitivityAuditStampIntegrationTests: grant issue and revoke, and physical removal, stamped from the
// estate clock and surviving hydration.

extension SensitivityAuditStampIntegrationTests {

    @Test
    func grantLifecycleUsesEstateClockAndSurvivesHydration() async throws {
        let source = storage()
        let durable = storage()
        let owner = OwnerCredentials(ownerIdentifier: "audit-stamp-grant")
        _ = try await LocusKit.Estate.create(storage: source, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: source, owner: owner, federate: true, now: now)
        let estate = try #require(await kit.registry[handle])
        let prior = try await estate.drawAuditStamp(nowMillis: laterMillis)
        let result = try await kit.issueGrant(handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate, custodyMode: .mediated, lifetime: .permanent), now: now)
        try await kit.revokeGrant(handle, grantID: result.grant.id, now: now)
        let live = try await kit.auditLog(for: handle).orderedEntries
        let issued = try #require(live.first { $0.verb == .grantIssued && $0.rowID == result.grant.id })
        let revoked = try #require(live.first { $0.verb == .grantRevoked && $0.rowID == result.grant.id })
        #expect(issued.hlc > prior)
        #expect(revoked.hlc > issued.hlc)
        #expect(issued.hlc.nodeID == prior.nodeID)
        #expect(revoked.hlc.nodeID == prior.nodeID)
        _ = try await kit.flush(from: source, into: durable)
        try await kit.close(handle)
        let reopened = try await kit.open(inMemory: storage(), owner: owner, hydrateFrom: durable, now: now)
        let hydrated = try await kit.auditLog(for: reopened).orderedEntries
        let restoredIssued = try #require(hydrated.first { $0.verb == .grantIssued && $0.rowID == result.grant.id })
        let restoredRevoked = try #require(hydrated.first { $0.verb == .grantRevoked && $0.rowID == result.grant.id })
        #expect(restoredIssued.hlc > prior)
        #expect(restoredRevoked.hlc > restoredIssued.hlc)
        #expect(restoredIssued.hlc.nodeID == prior.nodeID)
        #expect(restoredRevoked.hlc.nodeID == prior.nodeID)
        try await kit.close(reopened)
    }

    @Test
    func physicalRemovalUsesEstateClockForEachDrawer() async throws {
        let source = storage()
        let durable = storage()
        let owner = OwnerCredentials(ownerIdentifier: "audit-stamp-removal")
        _ = try await LocusKit.Estate.create(storage: source, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: source, owner: owner, now: now.addingTimeInterval(-10))
        let estate = try #require(await kit.registry[handle])
        var drawerIDs: [String] = []
        for content in ["first removal target", "second removal target"] {
            let drawer = try await estate.capture(CaptureFrame(
                content: content, channel: .typed, room: "maintenance-room",
                latticeAnchor: .udc("004"), addedBy: "audit-stamp-removal",
                embeddingModelID: "test-model-v1"), now: now.addingTimeInterval(-10))
            drawerIDs.append(drawer.id)
        }
        let prior = try await estate.drawAuditStamp(nowMillis: laterMillis)
        let summary = try await kit.recordPhysicalRemovalEvents(for: handle, drawerIDs: drawerIDs, now: now)
        #expect(summary.appended == 2)
        let entries = try await source.auditLog.iterate(after: nil, rowID: nil, limit: 10_000)
            .filter { $0.verb == "expunge" }
        #expect(entries.count == 2)
        #expect(Set(entries.map(\.hlc)).count == 2)
        for entry in entries {
            #expect(entry.hlc > prior)
            #expect(entry.hlc.nodeID == prior.nodeID)
            #expect(entry.hlc.nodeID != 0x4553_5453)
        }
        let rowIDs = try drawerIDs.map { try #require(UUID(uuidString: $0)) }
        let live = try await kit.auditLog(for: handle)
        _ = try await kit.flush(from: source, into: durable)
        try await kit.close(handle)
        let reopened = try await kit.open(inMemory: storage(), owner: owner, hydrateFrom: durable, now: now)
        let hydrated = try await kit.auditLog(for: reopened)
        for log in [live, hydrated] {
            var stamps: Set<HLC> = []
            for rowID in rowIDs {
                let rowEntries = log.orderedEntries.filter { $0.verb == .expunge && $0.rowID == rowID }
                #expect(!rowEntries.isEmpty)
                let rowStamps = Set(rowEntries.map(\.hlc))
                #expect(rowStamps.count == 1)
                for stamp in rowStamps {
                    #expect(stamp > prior)
                    #expect(stamp.nodeID == prior.nodeID)
                }
                stamps.formUnion(rowStamps)
            }
            #expect(stamps.count == 2)
        }
        try await kit.close(reopened)
    }
}
