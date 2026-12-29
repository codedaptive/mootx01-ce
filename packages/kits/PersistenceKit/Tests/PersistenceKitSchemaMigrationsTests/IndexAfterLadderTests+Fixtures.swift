import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLite3
import Testing
import PersistenceKitTestSupport

extension IndexAfterLadderTests {
    static let kitID = "pk_index_after_ladder_swift"
    static let table = "pk_ial_state_swift"
    static let indexName = "idx_pk_ial_swift_shared_rows_retained"
    static let probeTable = "pk_ial_probe_swift"

    static let v1 = SchemaDeclaration(kitID: kitID, version: 1, tables: [
        TableDeclaration(name: table, columns: [.text("content_id"), .text("payload")],
                         primaryKey: ["content_id"]),
    ])

    static let indexDeclaration = IndexDeclaration(
        name: indexName, table: table, columns: ["content_id"],
        predicate: .bitmaskAll(Column(table: table, name: "operational_bitmap"), mask: 65537))

    static let probeSQL = """
        CREATE TABLE "\(probeTable)" AS SELECT count(*) AS n FROM sqlite_master \
        WHERE type='index' AND name='\(indexName)'
        """

    static func v2(indices: [IndexDeclaration] = [], probing: Bool = false) -> SchemaDeclaration {
        var operations: [SchemaOperation] = [
            .addColumn(table: table, column: .bitmap("operational_bitmap")),
        ]
        if probing {
            operations.append(.custom(sqlite: probeSQL, postgresql: nil))
        }
        return SchemaDeclaration(kitID: kitID, version: 2, tables: [
            TableDeclaration(name: table,
                             columns: [.text("content_id"), .text("payload"), .bitmap("operational_bitmap")],
                             primaryKey: ["content_id"]),
        ], indices: indices, migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: operations),
        ])
    }

    static func storage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    static func estateFile() throws -> URL {
        try PersistenceScratchDirectory.directory("index-after-ladder").appendingPathComponent("estate.sqlite")
    }

    static func strings(_ sql: String, in url: URL) throws -> [String] {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else {
            return ["<open failed>"]
        }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
            return ["<prepare failed: \(String(cString: sqlite3_errmsg(db)))>"]
        }
        defer { sqlite3_finalize(stmt) }
        var out: [String] = []
        while sqlite3_step(stmt) == SQLITE_ROW {
            out.append(String(cString: sqlite3_column_text(stmt, 0)))
        }
        return out
    }

    static func indexSQL(in url: URL) throws -> [String] {
        try strings("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = '\(indexName)'", in: url)
    }

    static func columnNamed(_ column: String, in url: URL) throws -> [String] {
        try strings("SELECT name FROM pragma_table_info('\(table)') WHERE name = '\(column)'", in: url)
    }
}
