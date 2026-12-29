
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

private let tableT = TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])

private func txSchema(
    version: Int = 1,
    tables: [TableDeclaration] = [tableT],
    indices: [IndexDeclaration] = [],
    migrations: [Migration] = []
) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: version, tables: tables, indices: indices, migrations: migrations)
}

private func makePostgreSQLStorage(_ url: String) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(connectionString: url, poolSize: 2)))
}

struct TableExistsPostgreSQLTests {

    @Test(.freshPostgreSQLDatabase) func presentDeclaredTableIsTrue() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        let present = try await storage.tableExists("t")
        #expect(present)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func absentNameIsFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        let absent = try await storage.tableExists("nope")
        #expect(!absent)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func indexNameIsFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema(indices: [
            IndexDeclaration(name: "ix_t_n", table: "t", columns: ["n"]),
        ]))
        let kinds = try await PostgreSQLTestDatabase.strings(
            "SELECT relkind::text FROM pg_class WHERE relname = 'ix_t_n'", in: url)
        #expect(kinds == ["i"], "the index must exist for the check to mean anything; relkind \(kinds)")
        let index = try await storage.tableExists("ix_t_n")
        #expect(!index)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func nameIsCaseSensitiveOnPostgreSQL() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        let otherCase = try await storage.tableExists("T")
        #expect(!otherCase)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func invalidIdentifiersThrowInvalidIdentifier() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        for name in ["a.b", "", "x;--"] {
            let error = await thrownStorageError { _ = try await storage.tableExists(name) }
            #expect(error == StorageError.invalidIdentifier(name: name), "name \(name)")
        }
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func reservedPrefixIsExactOnPostgreSQL() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        let error = await thrownStorageError { _ = try await storage.tableExists("_storagekit_meta") }
        #expect(error == StorageError.invalidQuery(detail: "reserved table name: _storagekit_meta"))
        let otherCase = try await storage.tableExists("_STORAGEKIT_meta")
        #expect(!otherCase)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func closedPoolThrowsBackendUnavailableNotFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makePostgreSQLStorage(url)
        try await storage.open(schema: txSchema())
        await storage.close()
        let error = await thrownStorageError { _ = try await storage.tableExists("t") }
        switch error {
        case .backendUnavailable?:
            break
        default:
            Issue.record("tableExists after close: expected backendUnavailable, got \(String(describing: error))")
        }
    }
}
