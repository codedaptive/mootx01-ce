import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct SeamBackfillClockRefusalTests {
    @Test(arguments: ["seam", "acceptedBackfill", "erase", "arrival", "earlierStore"])
    func exhaustedClockRefusesSeamAndBackfillWithoutWriting(path: String) async throws {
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
        try #require((sourceBits >> 18) & 63 == Int64(Trust.canonical.rawValue))
        try #require((sourceBits >> 6) & 63 == Int64(AdjectiveSensitivity.normal.rawValue))
        let accepted = (sourceBits & ~63) | Int64(RowState.accepted.rawValue)
        try await estate.store.addKGFact(KGFact(
            id: UUID().uuidString, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: source.id, adjectiveBitmap: accepted, filedAt: now))
        let facts = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let fact = try #require(facts.first)
        try #require(facts.count == 1)
        try #require(storedBitmapValue(fact["adjectiveBitmap"]) & 63 == Int64(RowState.accepted.rawValue))

        let tightened = (sourceBits & ~(63 << 6)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
        var record = path == "arrival" ? fact.values : held.values
        for key in record.keys where key.hasPrefix("g_") { record[key] = nil }
        if path == "arrival" {
            record["id"] = .text(UUID().uuidString)
        } else if path == "erase" {
            record["tombstonedAt"] = .timestamp(now)
        } else {
            record["adjectiveBitmap"] = .bitmap(tightened)
        }
        let sent = record
        if path == "acceptedBackfill" || path == "arrival" {
            _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(tightened)],
                where: .eq(Column(table: "drawers", name: "id"), .text(source.id)))
        }
        let drawersBefore = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let factsBefore = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let ledgerBefore = try await storage.rowStore.query(
            table: "erasure_ledger", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let auditBefore = try await storage.auditLog.count()
        let exhausted = HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max)
        _ = try await DrawerStore(storage: storage, hlc: exhausted, now: now)

        if path == "earlierStore" {
            await #expect(throws: LocusKitError.hlcCounterExhausted) {
                _ = try await estate.store.drawAuditStamp(nowMillis: 1_790_000_000_000)
            }
        } else {
            await #expect(throws: StorageError.constraintViolation(detail: InboundSyncStorage.clockExhaustedRefusal)) {
                if path == "acceptedBackfill" {
                    _ = try await AcceptedFactRegrade.backfill(storage: storage, now: now)
                } else {
                    _ = try await InboundSyncStorage(wrapping: storage, now: { now }).rowStore.upsertSync(
                        table: path == "arrival" ? "kg_facts" : "drawers", values: sent, conflictColumns: ["id"])
                }
            }
        }

        let drawersAfter = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let factsAfter = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let ledgerAfter = try await storage.rowStore.query(
            table: "erasure_ledger", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        #expect(drawersAfter.map(\.values) == drawersBefore.map(\.values))
        #expect(factsAfter.map(\.values) == factsBefore.map(\.values))
        #expect(ledgerAfter.map(\.values) == ledgerBefore.map(\.values))
        #expect(try await storage.auditLog.count() == auditBefore)
    }
}
