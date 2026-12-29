import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct RebinAuditClockIntegrationTests {
    @Test
    func chestRebinStampsFromEstateClock() async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: now)
        var roomID: UUID?
        for content in ["First note", "Second note", "Third note"] {
            var frame = CaptureFrame(
                content: content, channel: .typed, room: "study",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
                embeddingModelID: "minilm-v6")
            frame.wing = "w"
            let drawer = try await estate.capture(frame, now: now)
            roomID = try #require(UUID(uuidString: drawer.parentNodeId))
        }
        let beforeCount = try await storage.auditLog.count()
        let before = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: beforeCount + 100)
        let beforeIDs = Set(before.map(\.eventID))

        let d1 = try await estate.drawAuditStamp(nowMillis: 4_000_000_000_000)
        try await estate.rebinRoom(wing: "w", room: "study", now: now)
        let d2 = try await estate.drawAuditStamp(nowMillis: d1.physicalTime + 1)

        let afterCount = try await storage.auditLog.count()
        let after = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: afterCount + 100)
        let appended = after.filter { !beforeIDs.contains($0.eventID) }
        try #require(appended.count == 1)
        let event = try #require(appended.first)
        #expect(event.verb == "chestRebin")
        #expect(event.rowId == roomID)
        #expect(event.hlc.nodeID == d1.nodeID)
        #expect(d1 < event.hlc)
        #expect(event.hlc < d2)
    }

    @Test
    func chestRebinRefusesOnExhaustedEstateClock() async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: now)
        var roomID: String?
        for content in ["First note", "Second note", "Third note"] {
            var frame = CaptureFrame(
                content: content, channel: .typed, room: "study",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
                embeddingModelID: "minilm-v6")
            frame.wing = "w"
            let drawer = try await estate.capture(frame, now: now)
            if let roomID { #expect(drawer.parentNodeId == roomID) }
            roomID = drawer.parentNodeId
        }
        let drawers = try await estate.allDrawers()
        try #require(drawers.count == 3)
        let parents = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0.parentNodeId) })
        #expect(try await estate.chests(in: "w", room: "study").isEmpty)
        let auditCount = try await storage.auditLog.count()
        let estateText = try await estate.manifest.estateUUID
        _ = EstateClock.install(
            estateText: estateText,
            generator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max))

        await #expect(throws: LocusKitError.hlcCounterExhausted) {
            try await estate.rebinRoom(wing: "w", room: "study", now: now)
        }

        let after = try await estate.allDrawers()
        #expect(Dictionary(uniqueKeysWithValues: after.map { ($0.id, $0.parentNodeId) }) == parents)
        #expect(try await estate.chests(in: "w", room: "study").isEmpty)
        #expect(try await storage.auditLog.count() == auditCount)
    }
}
