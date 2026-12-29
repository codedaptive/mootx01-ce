import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLFingerprintStorageConformanceIntegrationTests {
    @Test(.freshPostgreSQLDatabase, arguments: ["stored-bytes", "raw-read"])
    func fingerprintStorageConformance(_ scenario: String) async throws {
        let fixture = try FingerprintStorageFixture()
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1), cacheConfig: .disabled))
        try await storage.open(schema: SchemaDeclaration(kitID: "FingerprintStorage", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .fingerprint("fp")], primaryKey: ["id"])
        ]))
        let value: TypedValue = scenario == "stored-bytes" ? .fingerprint(fixture.fingerprint) : .blob(fixture.bytes)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("one"), "fp": value])
        let raw = try await PostgreSQLTestDatabase.strings("SELECT encode(fp, 'hex') FROM moot.items", in: url)
        #expect(raw == [fixture.hex])
        let rows = try await storage.rowStore.query(table: "items")
        #expect(rows.first?["fp"] == .fingerprint(fixture.fingerprint))
        await storage.close()
    }
}
