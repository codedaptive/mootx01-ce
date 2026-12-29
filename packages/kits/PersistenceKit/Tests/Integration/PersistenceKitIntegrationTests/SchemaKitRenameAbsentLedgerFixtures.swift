import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

enum AbsentLedgerBackend: String, CaseIterable, Sendable {
    case sqlite, postgresql

    struct Store {
        let storage: any Storage
        let readRaw: @Sendable (String) async throws -> [String]
    }

    var tablesSQL: String {
        switch self {
        case .sqlite:
            catalogSQL
        case .postgresql:
            """
            SELECT n.nspname || '.' || c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE c.relkind IN ('r', 'p') AND n.nspname NOT IN ('pg_catalog', 'information_schema')
            AND n.nspname !~ '^pg_' ORDER BY 1
            """
        }
    }

    var itemIDsSQL: String {
        switch self {
        case .sqlite: "SELECT id FROM items"
        case .postgresql: "SELECT id::text FROM moot.items"
        }
    }

    func makeStoreWithOneUserTable() async throws -> Store {
        switch self {
        case .sqlite:
            let url = PersistenceScratchDirectory.url("absent-ledger.sqlite")
            try executeRawFixtureSQL("CREATE TABLE items (id INTEGER PRIMARY KEY); INSERT INTO items VALUES (1)", at: url)
            return Store(storage: try makePlaintextSQLiteStorage(url)) { try rawStrings($0, at: url) }
        case .postgresql:
            let url = try #require(PostgreSQLTestDatabase.url)
            for sql in ["CREATE SCHEMA IF NOT EXISTS moot", "CREATE TABLE moot.items (id integer)",
                        "INSERT INTO moot.items VALUES (1)"] {
                _ = try await PostgreSQLTestDatabase.strings(sql, in: url)
            }
            let storage = PostgreSQLStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
            return Store(storage: storage) { try await PostgreSQLTestDatabase.strings($0, in: url) }
        }
    }
}
