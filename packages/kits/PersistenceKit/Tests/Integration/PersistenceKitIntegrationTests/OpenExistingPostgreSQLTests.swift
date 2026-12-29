import PersistenceKitConformance

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

private func makePostgreSQLStorage(_ url: String) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(connectionString: url, poolSize: 2)))
}

private func tableList(_ url: String) async throws -> [String] {
    let sql = "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace "
        + "WHERE c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1"
    return try await PostgreSQLTestDatabase.strings(sql, in: url)
}

struct OpenExistingPostgreSQLTests {

    @Test(.freshPostgreSQLDatabase) func openExistingAcceptsEveryColumnTypeCreatedByOpen() async throws {
        let url = try #require(PostgreSQLTestDatabase.url, "the case lacks .freshPostgreSQLDatabase")
        let types: [ColumnType] = [
            .uuid, .bitmap, .text, .timestamp, .float, .int, .bool, .blob, .json, .hlc, .fingerprint,
        ]
        let schema = SchemaDeclaration(kitID: "all_types", version: 1, tables: [
            TableDeclaration(name: "all_types", columns: types.map {
                ColumnDeclaration(name: "value_\($0.rawValue)", type: $0)
            }, primaryKey: ["value_uuid"]),
        ])
        let setup = makePostgreSQLStorage(url)
        try await setup.open(schema: schema)
        await setup.close()

        let storage = makePostgreSQLStorage(url)
        let before = try await tableList(url)
        try await storage.openExisting(schema: schema)
        #expect(try await tableList(url) == before)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func openExistingRegistersWithoutDDL() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let setup = makePostgreSQLStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = makePostgreSQLStorage(url)
        let before = try await tableList(url)
        try await storage.openExisting(schema: openExistingLegacySchema(version: 3))
        let after = try await tableList(url)
        #expect(after == before, "openExisting must not create, drop or rename a table")

        let rows = try await storage.rowStore.query(table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["body"] == .text("hello legacy"))
        let projected = try await storage.rowStore.query(
            table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["body"])
        #expect(projected.first?["body"] == .text("hello legacy"))
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func ledgerBehindDeclaredVersionIsRefused() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let setup = makePostgreSQLStorage(url)
        try await setup.seedLegacy(version: 2)
        await setup.close()

        let storage = makePostgreSQLStorage(url)
        let before = try await tableList(url)
        let error = await thrownStorageError { try await storage.openExisting(schema: openExistingLegacySchema(version: 3)) }
        #expect(error == StorageError.frozenSchemaRequiresMigration(kitID: "legacy", storedVersion: 2, declaredVersion: 3))
        let after = try await tableList(url)
        #expect(after == before, "a refused openExisting must touch nothing")
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func declaredTableMissingIsIncomplete() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let setup = makePostgreSQLStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = makePostgreSQLStorage(url)
        let missing = TableDeclaration(name: "missing", columns: [.text("id")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: openExistingLegacySchema(version: 3, tables: [missing]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: missing"))
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func declaredColumnTypeDiffersIsIncomplete() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let setup = makePostgreSQLStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = makePostgreSQLStorage(url)
        let wrongType = TableDeclaration(name: "legacy", columns: [.text("id"), .int("body")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: openExistingLegacySchema(version: 3, tables: [wrongType]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: legacy"))
        await storage.close()
    }

}
