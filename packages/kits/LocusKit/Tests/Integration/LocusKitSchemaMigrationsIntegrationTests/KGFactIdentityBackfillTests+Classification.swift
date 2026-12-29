@testable import LocusKitSchemaMigrations
import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import LocusKit

extension KGFactIdentityBackfillTests {
    @Test
    func uuidTypedRowsClassifyAndUpdateByUppercaseIdentity() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaUpgradeTests.schema10)
        let hostID = try #require(UUID(uuidString: "0F8E2A44-1111-4222-8333-444444444444"))
        let temporalID = try #require(UUID(uuidString: "1F8E2A44-1111-4222-8333-444444444444"))
        let tripleID = try #require(UUID(uuidString: "2F8E2A44-1111-4222-8333-444444444444"))
        let subject = try #require(UUID(uuidString: "3F8E2A44-1111-4222-8333-444444444444"))
        for (id, subjectValue, predicate, source) in [
            (hostID, TypedValue.text("s"), "p", "mootx01"),
            (temporalID, .uuid(subject), "temporal:valid_from", ""),
            (tripleID, .text("s"), "p", "3F8E2A44-1111-4222-8333-444444444444")
        ] {
            _ = try await storage.rowStore.insert(table: "kg_facts", values: [
                "id": .uuid(id), "subject": subjectValue, "predicate": .text(predicate),
                "object": .text("o"), "sourceDrawerID": .text(source),
                "adjectiveBitmap": .bitmap(0), "provenanceBitmap": .bitmap(0),
                "operationalBitmap": .bitmap(0), "filedAt": .timestamp(TestInstant.now)
            ])
        }
        let report = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: Self.nullResolver))
        #expect(report.hostIdentities == 1)
        #expect(report.tripleIDs == 1)
        let rows = try await storage.rowStore.query(table: "kg_facts")
        let host = try #require(rows.first { $0["id"] == .uuid(hostID) })
        #expect(host["addedBy"] == .text("mootx01"))
        #expect(host["sourceDrawerID"] == .text(""))
        let triple = try #require(rows.first { $0["id"] == .uuid(tripleID) })
        #expect(triple["foreignRecordID"] == .text("3F8E2A44-1111-4222-8333-444444444444"))
        #expect(triple["sourceDrawerID"] == .text(""))
        await storage.close()
    }

    @Test("every class lands in its own column; second run changes nothing")
    func everyClassLandsInItsOwnColumnAndSecondRunIsIdempotent() async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)

        let anchorAdjective = Int64(AdjectiveSensitivity.elevated.rawValue) << 6
        let anchorID = TestStorage.tid("anchor-drawer")
        try await store.addDrawer(Drawer(
            id: anchorID, content: "anchor", parentNodeId: "test-parent",
            addedBy: "bilby", filedAt: t(1_000),
            embeddingModelID: "test-v1",
            provenance: 5, adjectiveBitmap: anchorAdjective), now: TestInstant.now)
        try await store.addDrawer(Drawer(
            id: TestStorage.tid("imported-drawer"), content: "imported",
            parentNodeId: "test-parent", addedBy: "bilby", filedAt: t(1_001),
            embeddingModelID: "test-v1",
            lineageID: Self.palaceLineage), now: TestInstant.now)

        func fact(_ id: String, subject: String = "s", predicate: String = "p",
                  object: String = "o", source: String) -> KGFact {
            KGFact(id: id, subject: subject, predicate: predicate,
                   object: object, sourceDrawerID: source,
                   filedAt: t(1_700_000_000))
        }
        try await store.addKGFact(fact("f-moot", source: "mootx01"))
        try await store.addKGFact(fact("f-aria", source: "aria-mcp-server"))
        try await store.addKGFact(fact("f-aria-old", source: "aria-mcp"))
        try await store.addKGFact(fact("f-gw", source: "Gateway"))
        try await store.addKGFact(fact("f-palace", source: "drawer_alpha_0001"))
        try await store.addKGFact(fact("f-triple", source: "t_fleet_0001"))
        try await store.addKGFact(fact(
            "f-triple-temporal", subject: "t_fleet_0001",
            predicate: "temporal:valid_from", object: "2020-01-01",
            source: "t_fleet_0001"))
        try await store.addKGFact(fact("f-local", source: anchorID))
        try await store.addKGFact(fact("f-mystery", source: "mystery-999"))

        let report = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: Self.palaceResolver))

        #expect(report.scanned == 9)
        #expect(report.hostIdentities == 4)
        #expect(report.foreignPalaceKeys == 1)
        #expect(report.tripleIDs == 2)
        #expect(report.localDrawerIDs == 1)
        #expect(report.inheritanceApplied == 1)
        #expect(report.unclassified == 1)

        for id in ["f-moot", "f-aria", "f-aria-old", "f-gw"] {
            let f = try #require(try await store.getKGFact(id: id))
            #expect(!f.addedBy.isEmpty && f.sourceDrawerID.isEmpty)
        }
        let palace = try #require(try await store.getKGFact(id: "f-palace"))
        #expect(palace.foreignSourceKey == "drawer_alpha_0001")
        #expect(palace.sourceDrawerID.isEmpty)
        let triple = try #require(try await store.getKGFact(id: "f-triple"))
        #expect(triple.foreignRecordID == "t_fleet_0001")
        #expect(triple.sourceDrawerID.isEmpty)
        let local = try #require(try await store.getKGFact(id: "f-local"))
        #expect(local.sourceDrawerID == anchorID)
        #expect(local.adjectiveBitmap == anchorAdjective)
        #expect(local.provenanceBitmap == 5)
        let mystery = try #require(try await store.getKGFact(id: "f-mystery"))
        #expect(mystery.sourceDrawerID == "mystery-999")
        #expect(mystery.addedBy.isEmpty && mystery.foreignSourceKey.isEmpty
            && mystery.foreignRecordID.isEmpty)

        let before = try await store.allKGFactsIncludingRetired()
        let second = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: Self.palaceResolver))
        #expect(second.scanned == 2)
        #expect(second.localDrawerIDs == 1)
        #expect(second.unclassified == 1)
        #expect(second.hostIdentities == 0 && second.foreignPalaceKeys == 0
            && second.tripleIDs == 0 && second.inheritanceApplied == 0)
        let after = try await store.allKGFactsIncludingRetired()
        #expect(after == before, "a second run must change nothing")
        await storage.close()
    }
}
