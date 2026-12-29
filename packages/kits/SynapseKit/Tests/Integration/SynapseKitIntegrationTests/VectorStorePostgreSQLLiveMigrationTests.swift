import Foundation
import Testing
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

@Suite("VectorStore v5 → v7 migration on live PostgreSQL", .serialized)
struct VectorStorePostgreSQLLiveMigrationTests {

    @Test(.freshPostgreSQLDatabase) func liveV5EstateMigratesToTheDeclaredSchema() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let itemID = "item-\(UUID().uuidString)"
        let rowID = UUID()

        try await withStorage(url) { storage in
            try await storage.open(schema: Self.v5Declaration)
            _ = try await storage.rowStore.insert(table: "vectors", values: Self.v5Row(id: rowID, itemID: itemID))
        }

        try await withStorage(url) { storage in
            let report = try await upgradeSynapseKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission())
            #expect(report.vectorStore == .init(kitID: "SynapseKit", storedVersion: 5, reachedVersion: 7))
            try await storage.open(schema: VectorStore.schemaDeclaration)

            let rows = try await storage.rowStore.query(table: "vectors", where: nil)
            #expect(rows.count == 1)
            #expect(rows.first?["id"] == .uuid(rowID))
            #expect(rows.first?["generation"] == .int(0))

            var shadow = Self.v5Row(id: UUID(), itemID: itemID)
            shadow["generation"] = .int(1)
            _ = try await storage.rowStore.insert(table: "vectors", values: shadow)
            var duplicate = Self.v5Row(id: UUID(), itemID: itemID)
            duplicate["generation"] = .int(1)
            do {
                _ = try await storage.rowStore.insert(table: "vectors", values: duplicate)
                Issue.record("a second row at generation 1 was admitted")
            } catch StorageError.duplicateKey {
            }
        }
        #expect(try await Self.catalog(url) == Self.expectedCatalog)
    }

    @Test(.freshPostgreSQLDatabase) func liveFreshEstateEndsWithTheSameCatalog() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
            try await storage.open(schema: VectorStore.schemaDeclaration)
        }
        #expect(try await Self.catalog(url) == Self.expectedCatalog)
    }
}
