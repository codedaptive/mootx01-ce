// Integration group: each test opens a real estate, to check that grant, sensitivity and
// physical-removal audit entries take their stamps from the estate's one generator
// (SUBSTRATETYPES_SPEC I-28). The grant and removal cases are in
// SensitivityAuditStampIntegrationTests+GrantAndRemoval.swift; the storage maker is in the Support file.
import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@_spi(EstateMaintenance) @testable import GeniusLocusKit

@Suite("Estate audit stamps")
struct SensitivityAuditStampIntegrationTests {
    let now = Date(timeIntervalSince1970: 1_800_000_000)
    let laterMillis: Int64 = 1_800_000_000_005

    @Test
    func repeatedSensitivityReadsSurviveHydration() async throws {
        let source = storage()
        let durable = storage()
        let owner = OwnerCredentials(ownerIdentifier: "audit-stamp-read")
        _ = try await LocusKit.Estate.create(storage: source, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: source, owner: owner, now: now)
        let drawerID = UUID()
        for _ in 0..<2 {
            try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: drawerID.uuidString, now: now)
        }
        let live = try await kit.auditLog(for: handle).orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }
        #expect(live.count == 2)
        #expect(Set(live.map(\.hlc)).count == 2)
        _ = try await kit.flush(from: source, into: durable)
        try await kit.close(handle)
        let reopened = try await kit.open(inMemory: storage(), owner: owner, hydrateFrom: durable, now: now)
        let hydrated = try await kit.auditLog(for: reopened).orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }
        #expect(hydrated.count == 2)
        #expect(Set(hydrated.map(\.hlc)).count == 2)
        #expect(hydrated.allSatisfy { $0.rowID == drawerID })
        try await kit.close(reopened)
    }

    @Test
    func storeWriteAndSensitivityReadShareEstateClock() async throws {
        let source = storage()
        let owner = OwnerCredentials(ownerIdentifier: "audit-stamp-store")
        _ = try await LocusKit.Estate.create(storage: source, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: source, owner: owner, now: now)
        let estate = try #require(await kit.registry[handle])
        let drawer = try await estate.capture(CaptureFrame(
            content: "store write", channel: .typed, room: "audit-room",
            latticeAnchor: .udc("004"), addedBy: "audit-stamp-store",
            embeddingModelID: "test-model-v1"), now: now)
        try await kit.recordSensitivityReadUnderGrant(handle, tier: .secret, drawerID: drawer.id, now: now)
        let rowID = try #require(UUID(uuidString: drawer.id))
        let entries = try await kit.auditLog(for: handle).orderedEntries
        let write = try #require(entries.first { $0.rowID == rowID && $0.verb == .capture })
        let read = try #require(entries.first { $0.rowID == rowID && $0.verb == .sensitivityReadUnderGrant })
        #expect(read.hlc > write.hlc)
        #expect(read.hlc != write.hlc)
        #expect(read.hlc.nodeID == write.hlc.nodeID)
        try await kit.close(handle)
    }

}
