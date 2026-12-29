import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import PersistenceKitSQLite

extension UpgradeCorpusSchemaTests {
    static let storeRowsNow = Date(timeIntervalSince1970: 1_700_000_000)

    func expectLegacyRefusals(_ storage: any Storage, version: Int) async {
        await #expect(throws: CorpusKitError.migrationRequired(stored: version, required: 5)) {
            _ = try await Corpus(storage: storage, models: [.deterministic])
        }
        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "CorpusKit", storedVersion: version, declaredVersion: 5)) {
            try await storage.migrate(to: BundleStore.schemaDeclaration)
        }
    }

    func expectLegacyColumnsAbsent(_ storage: any Storage) async {
        for column in ["physical_time", "logical_count", "node_id"] {
            await #expect(throws: (any Error).self) {
                try await storage.rowStore.query(
                    table: "chunks", where: nil, orderBy: [], limit: nil, offset: nil, columns: [column])
            }
        }
    }

    struct BundleStoreSnapshot: Equatable {
        let version: Int
        let schema: [[String]]
        let rows: [String: [[String: TypedValue]]]
    }

    struct SchemaProbeError: Error {
        let message: String
    }

    func bundleSchemaSnapshot(_ storage: SQLiteStorage) throws -> [[String]] {
        try bundleSQL(storage, """
            SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master
            WHERE type IN ('table', 'index')
              AND tbl_name IN ('chunks', 'corpus_metadata', 'removed_sources')
            ORDER BY type, name
            """)
    }

    func bundleSQL(_ storage: SQLiteStorage, _ sql: String, flags: Int32 = SQLITE_OPEN_READONLY) throws -> [[String]] {
        guard case let .sqlite(url, _) = storage.configuration.backend else {
            throw SchemaProbeError(message: "Expected SQLite storage")
        }
        var db: OpaquePointer?
        let result = try SQLiteOpen.sqliteOpenV2(url.path, &db, flags, nil)
        defer { sqlite3_close(db) }
        guard result == SQLITE_OK, let db else {
            throw SchemaProbeError(message: "Cannot open schema probe: \(result)")
        }
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
            throw SchemaProbeError(message: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(statement) }
        var rows: [[String]] = []
        var status = sqlite3_step(statement)
        while status == SQLITE_ROW {
            rows.append((0..<sqlite3_column_count(statement)).map { column in
                sqlite3_column_text(statement, column).map { String(cString: $0) } ?? ""
            })
            status = sqlite3_step(statement)
        }
        guard status == SQLITE_DONE else {
            throw SchemaProbeError(message: String(cString: sqlite3_errmsg(db)))
        }
        return rows
    }

    func bundleStoreSnapshot(_ storage: SQLiteStorage) async throws -> BundleStoreSnapshot {
        var rows: [String: [[String: TypedValue]]] = [:]
        for table in ["chunks", "corpus_metadata", "removed_sources"] {
            guard try await storage.tableExists(table) else { continue }
            let key = table == "chunks" ? "id" : "source_id"
            rows[table] = try await storage.rowStore.query(
                table: table, where: nil,
                orderBy: [OrderClause(column: Column(table: table, name: key), direction: .ascending)],
                limit: nil, offset: nil).map(\.values)
        }
        return try await BundleStoreSnapshot(
            version: storage.currentSchemaVersion(for: "CorpusKit"),
            schema: bundleSchemaSnapshot(storage), rows: rows)
    }
}
