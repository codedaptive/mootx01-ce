import Foundation
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import Testing

extension KGFactIdentityBackfillTests {
    private static let lower = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
    private static let upper = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"

    @Test(arguments: ["InMemory", "SQLite"])
    func source_identity_join_matches_other_spelling(_ backend: String) async throws {
        try await checkJoin(backend, drawers: [Self.upper: 16 << 6], facts: [Self.lower: 16 << 6])
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func source_identity_join_prefers_exact_physical_copy(_ backend: String) async throws {
        let copies: [String: Int64] = [Self.lower: 16 << 6, Self.upper: 32 << 6]
        try await checkJoin(backend, drawers: copies, facts: copies)
    }

    private func checkJoin(_ backend: String, drawers: [String: Int64], facts: [String: Int64]) async throws {
        let storage: any Storage = if backend == "InMemory" {
            InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        } else {
            TestStorage.sqlite(TestStorage.tempURL())
        }
        try await storage.open(schema: SchemaUpgradeTests.schema10)
        for (id, bitmap) in drawers {
            _ = try await storage.rowStore.insert(table: "drawers", values: [
                "id": .text(id), "adjectiveBitmap": .bitmap(bitmap), "provenance": .bitmap(0),
                "operationalBitmap": .bitmap(0), "content": .text("note"), "parent_node_id": .text("room"),
                "addedBy": .text("test"), "embeddingModelID": .text("test-model"), "filedAt": .timestamp(TestInstant.now),
                "lineageID": .text(""), "udcCode": .text("")
            ])
        }
        for source in facts.keys {
            _ = try await storage.rowStore.insert(table: "kg_facts", values: [
                "id": .text(UUID().uuidString), "subject": .text("s"), "predicate": .text("p"), "object": .text("o"),
                "sourceDrawerID": .text(source), "adjectiveBitmap": .bitmap(0), "provenanceBitmap": .bitmap(0),
                "operationalBitmap": .bitmap(0), "filedAt": .timestamp(TestInstant.now)
            ])
        }
        let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: Self.nullResolver), through: 19)
        #expect(report.hopsApplied == [19])
        #expect(report.identityBackfill?.localDrawerIDs == facts.count)
        #expect(report.identityBackfill?.inheritanceApplied == facts.count)
        let rows = try await storage.rowStore.query(table: "kg_facts")
        for (source, expected) in facts {
            let row = try #require(rows.first { $0["sourceDrawerID"] == .text(source) })
            #expect(row["adjectiveBitmap"] == .bitmap(expected) || row["adjectiveBitmap"] == .int(expected))
        }
        await storage.close()
    }
}
