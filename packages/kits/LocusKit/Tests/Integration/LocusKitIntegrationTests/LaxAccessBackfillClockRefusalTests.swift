import LocusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct LaxAccessBackfillClockRefusalTests {
    @Test(arguments: ["exhausted", "oneLeft"])
    func laxBackfillRollsBackOnClockRefusal(_ scenario: String) async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: now)
        let count = scenario == "exhausted" ? 1 : 2
        let floor = KGFact.accessFloorRecordedMask | ((Int64(16) << 6) << KGFact.accessFloorShift)
        for index in 0..<count {
            let id = UUID().uuidString
            try await estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: "o\(index)",
                sourceDrawerID: "", adjectiveBitmap: (16 << 6) | (2 << 18), filedAt: now))
            _ = try await storage.rowStore.update(table: "kg_facts", values: ["operationalBitmap": .bitmap(floor)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        }
        let factsBefore = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
        try #require(factsBefore.count == count)
        for fact in factsBefore {
            let operational = storedBitmapValue(fact["operationalBitmap"])
            try #require(fact["sourceDrawerID"] == .text(""))
            try #require(storedBitmapValue(fact["adjectiveBitmap"]) & 63 == Int64(RowState.active.rawValue))
            try #require(operational == floor)
            try #require(operational & KGFact.accessFloorRecordedMask != 0)
            try #require(operational & KGFact.accessFloorPerFieldMask == 0)
        }
        let auditBefore = try await storage.auditLog.count()
        let seed = HLCGenerator(nodeID: 1, lastPhysical: .max,
            lastLogical: scenario == "exhausted" ? .max : .max - 1)
        _ = try await DrawerStore(storage: storage, hlc: seed, now: now)

        await #expect(throws: StorageError.constraintViolation(detail: InboundSyncStorage.clockExhaustedRefusal)) {
            _ = try await LaxFactRegrade.backfill(storage: storage, now: now)
        }

        let factsAfter = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
        #expect(factsAfter.map(\.values) == factsBefore.map(\.values))
        #expect(try await storage.auditLog.count() == auditBefore)
    }

    @Test(arguments: ["exhausted", "oneLeft"])
    func accessBackfillRollsBackOnClockRefusal(_ scenario: String) async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"), now: now)
        let drawer = try await estate.capture(CaptureFrame(
            content: "undeclared sensitivity", channel: .typed, room: "tiers",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6"), now: now)
        _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(8 << 6)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
        if scenario == "oneLeft" {
            let id = UUID().uuidString
            try await estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: "o",
                sourceDrawerID: "", adjectiveBitmap: 0, filedAt: now))
            _ = try await storage.rowStore.update(table: "kg_facts", values: ["adjectiveBitmap": .bitmap(8 << 6)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        }
        let drawersBefore = try await storage.rowStore.query(
            table: "drawers", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
        let factsBefore = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        try #require(drawersBefore.count == 1)
        for row in drawersBefore + factsBefore {
            let prior = storedBitmapValue(row["adjectiveBitmap"])
            try #require(prior == 8 << 6)
            try #require(AccessFieldRepair.declared(prior) == 16 << 6)
        }
        try #require(factsBefore.count == (scenario == "oneLeft" ? 1 : 0))
        let auditBefore = try await storage.auditLog.count()
        let seed = HLCGenerator(nodeID: 1, lastPhysical: .max,
            lastLogical: scenario == "exhausted" ? .max : .max - 1)
        _ = try await DrawerStore(storage: storage, hlc: seed, now: now)

        await #expect(throws: StorageError.constraintViolation(detail: InboundSyncStorage.clockExhaustedRefusal)) {
            _ = try await repairLocusKitAccessFields(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        }

        let drawersAfter = try await storage.rowStore.query(
            table: "drawers", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
        let factsAfter = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        #expect(drawersAfter.map(\.values) == drawersBefore.map(\.values))
        #expect(factsAfter.map(\.values) == factsBefore.map(\.values))
        #expect(try await storage.auditLog.count() == auditBefore)
    }
}
