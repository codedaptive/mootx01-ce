import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct AuditSingleClockIntegrationTests {
    @Test(arguments: ["seam", "acceptedBackfill", "erase", "arrival"])
    func regradeEventsShareEstateClock(path: String) async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: now)
        let source = try await estate.capture(CaptureFrame(
            content: "A canonical source", channel: .typed, room: "regrade",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6"), now: now)
        try await estate.mutate(rowID: source.id, kind: .correctTrust(.canonical), now: now)
        let held = try #require(try await storage.rowStore.query(
            table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(source.id)),
            orderBy: [], limit: 1, offset: nil).first)
        let sourceBits = storedBitmapValue(held["adjectiveBitmap"])
        let accepted = (sourceBits & ~63) | Int64(RowState.accepted.rawValue)
        try await estate.store.addKGFact(KGFact(
            id: UUID().uuidString, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: source.id, adjectiveBitmap: accepted, filedAt: now))

        let tightened = (sourceBits & ~(63 << 6)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
        let fact = try #require(try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil).first)
        let arrivalID = UUID().uuidString
        var record = path == "arrival" ? fact.values : held.values
        for key in record.keys where key.hasPrefix("g_") { record[key] = nil }
        if path == "arrival" {
            record["id"] = .text(arrivalID)
        } else if path == "erase" {
            record["tombstonedAt"] = .timestamp(now)
        } else {
            record["adjectiveBitmap"] = .bitmap(tightened)
        }
        if path == "acceptedBackfill" || path == "arrival" {
            _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(tightened)],
                where: .eq(Column(table: "drawers", name: "id"), .text(source.id)))
        }
        let beforeCount = try await storage.auditLog.count()
        let before = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: beforeCount + 100)
        let beforeIDs = Set(before.map(\.eventID))
        let ledgerBefore = try await storage.rowStore.query(
            table: "erasure_ledger", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        #expect(ledgerBefore.isEmpty)
        let d1 = try await estate.drawAuditStamp(nowMillis: 4_000_000_000_000)
        if path == "acceptedBackfill" {
            _ = try await AcceptedFactRegrade.backfill(storage: storage, now: now)
        } else {
            _ = try await InboundSyncStorage(wrapping: storage, now: { now }).rowStore.upsertSync(
                table: path == "arrival" ? "kg_facts" : "drawers", values: record, conflictColumns: ["id"])
        }
        let d2 = try await estate.drawAuditStamp(nowMillis: d1.physicalTime + 1)
        if path == "erase" {
            let ledger = try await storage.rowStore.query(
                table: "erasure_ledger", where: .isTrue, orderBy: [], limit: nil, offset: nil)
            try #require(ledger.count == 1)
            let entry = try #require(ledger.first)
            #expect(entry["drawer_id"] == .text(source.id))
            guard case .hlc(let stamp)? = entry["erased_hlc"] else {
                Issue.record("Ledger entry has no HLC")
                return
            }
            // SQLite stores the ledger HLC in the lossy packed 8-byte form.
            let lower = HLC(packed: d1.packed), upper = HLC(packed: d2.packed)
            #expect(stamp.nodeID == lower.nodeID)
            #expect(lower < stamp)
            #expect(stamp < upper)
            return
        }
        if path == "arrival" {
            let arrived = try #require(try await storage.rowStore.query(
                table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text(arrivalID)),
                orderBy: [], limit: 1, offset: nil).first)
            #expect(storedBitmapValue(arrived["adjectiveBitmap"]) & 63 == Int64(RowState.contested.rawValue))
        }
        let afterCount = try await storage.auditLog.count()
        let after = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: afterCount + 100)
        let appended = after.filter { !beforeIDs.contains($0.eventID) }
        #expect(afterCount > beforeCount)
        try #require(!appended.isEmpty)
        for event in appended {
            #expect(event.hlc.nodeID == d1.nodeID)
            #expect(d1 < event.hlc)
            #expect(event.hlc < d2)
        }
    }
}
