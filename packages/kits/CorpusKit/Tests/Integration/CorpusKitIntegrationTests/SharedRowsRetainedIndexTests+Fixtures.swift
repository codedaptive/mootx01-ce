// Past 150 lines: the setup for SharedRowsRetainedIndexTests's tests; one file keeps the helpers its tests share.

import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
@testable import PersistenceKitSQLite
import SQLite3
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

extension SharedRowsRetainedIndexTests {
    /// The index's name as the catalogue and the planner report it.
    static let sharedRowsIndexName = "idx_corpus_index_state_shared_rows_retained"

#if CORPUSKIT_STANDALONE_PASSAGES
    static let standaloneVersions = (beforeIndex: 18, current: 21)
#else
    static let standaloneVersions = (beforeIndex: 17, current: 20)
#endif

    static let versionOneDeclaration = SchemaDeclaration(
        kitID: "CorpusKitIndexState",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_index_state",
                columns: [
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    .text("digest", nullable: false),
                    .int("index_version", nullable: false),
                    .text("applied_cursor", nullable: true),
                    .timestamp("updated_at", nullable: false),
                ],
                primaryKey: ["content_id"])
        ])

    /// The rows written into the pre-change estate. Timestamps are whole seconds so the
    /// SQLite TEXT round trip compares exactly.
    ///
    /// - `a`: no bits. Not a tombstone; the sweep must skip it.
    /// - `b`: removed (bit 0) only. A tombstone whose vector rows were all deleted; skipped.
    /// - `c`: removed with bit 16. Owed a release-sweep delete; returned.
    /// - `d`: removed with bit 16 and `indexBitHasDenseText` (bit 1). Returned; the extra bit
    ///   must not stop it matching the mask.
    static let fixtureRows: [CorpusIndexState] = [
        fixtureRow("a", bitmap: 0, offset: 0),
        fixtureRow("b", bitmap: 1, offset: 1),
        fixtureRow("c", bitmap: 65537, offset: 2),
        fixtureRow("d", bitmap: 65537 | 2, offset: 3),
    ]

    static func fixtureRow(_ id: CorpusContentID, bitmap: Int64, offset: Int) -> CorpusIndexState {
        CorpusIndexState(
            contentID: id, revision: 1, digest: "digest-\(id)", indexVersion: 2,
            appliedCursor: nil,
            updatedAt: Date(timeIntervalSince1970: 1_700_000_000 + Double(offset)),
            operationalBitmap: bitmap)
    }

    /// Opens an estate file on the SQLite backend, the way the kit's other on-disk tests do.
    func openEstate(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    func migrateEstate(_ url: URL, to schema: SchemaDeclaration) async throws {
        let storage = try openEstate(url)
        try await migrateSchema(of: storage, to: schema, admission: mintSchemaUpgradeAdmission())
        await storage.close()
    }

    func preChangeEstate(
        _ schema: SchemaDeclaration = CorpusIndexStateStore.schemaDeclaration, version: Int = 4
    ) async throws -> (url: URL, rows: [CorpusIndexState]) {
        let url = TestScratch.directory
            .appendingPathComponent("shared-rows-\(UUID().uuidString).sqlite3")
        let storage = try openEstate(url)
        try await storage.migrate(to: SchemaDeclaration(
            kitID: schema.kitID, version: version, tables: schema.tables,
            indices: schema.indices.filter { index in index.name != Self.sharedRowsIndexName }))
        let store = CorpusIndexStateStore(storage: storage)
        for row in Self.fixtureRows {
            try await store.advance(row)
        }
        await storage.close()
        return (url, Self.fixtureRows)
    }

    /// A failure while reading the estate file directly, with the SQLite message.
    struct RawProbeFailure: Error, CustomStringConvertible {
        let detail: String
        var description: String { detail }
    }

    /// Runs `body` against a read-only handle on the estate file. Read-only so a probe
    /// cannot change the estate it inspects.
    ///
    /// Raw access is needed because `sqlite_master` and `EXPLAIN QUERY PLAN` are not part
    /// of PersistenceKit's storage surface.
    func withReadOnlyHandle<T>(_ url: URL, _ body: (OpaquePointer) throws -> T) throws -> T {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        // sqlite3_close accepts nil, so the handle is closed even when the open failed.
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawProbeFailure(detail: "sqlite3_open_v2 returned \(rc)")
        }
        return try body(handle)
    }

    /// The text of result column `column`, or nil for SQL NULL.
    func columnText(_ stmt: OpaquePointer?, _ column: Int32) -> String? {
        sqlite3_column_text(stmt, column).map { String(cString: $0) }
    }

    /// One `sqlite_master` row for an index.
    struct CatalogueRow: Equatable {
        let type: String
        let name: String
        let tableName: String
        /// The `CREATE INDEX` statement as SQLite stored it.
        let sql: String?
    }

    /// The `sqlite_master` rows for the index called `name`. Zero rows means the index
    /// does not exist in the file.
    func indexCatalogueRows(_ url: URL, named name: String) throws -> [CatalogueRow] {
        try withReadOnlyHandle(url) { db in
            // The name is a fixed identifier defined in this file, so it is written inline.
            let sql = "SELECT type, name, tbl_name, sql FROM sqlite_master "
                + "WHERE type = 'index' AND name = '\(name)'"
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
                throw RawProbeFailure(detail: String(cString: sqlite3_errmsg(db)))
            }
            defer { sqlite3_finalize(stmt) }
            var rows: [CatalogueRow] = []
            while sqlite3_step(stmt) == SQLITE_ROW {
                rows.append(CatalogueRow(
                    type: columnText(stmt, 0) ?? "",
                    name: columnText(stmt, 1) ?? "",
                    tableName: columnText(stmt, 2) ?? "",
                    sql: columnText(stmt, 3)))
            }
            return rows
        }
    }

    /// `EXPLAIN QUERY PLAN` detail rows for `sql`, with `bindings` bound in order.
    ///
    /// The statement is prepared first and bound afterwards, as PersistenceKit runs its
    /// queries. The plan still reflects the bound values, which is what lets the same
    /// statement show the index for mask 65537 and not for mask 1.
    func queryPlan(_ url: URL, sql: String, bindings: [Int64]) throws -> [String] {
        try withReadOnlyHandle(url) { db in
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
                throw RawProbeFailure(detail: String(cString: sqlite3_errmsg(db)))
            }
            defer { sqlite3_finalize(stmt) }
            for (i, value) in bindings.enumerated() {
                sqlite3_bind_int64(stmt, Int32(i + 1), value)
            }
            // Column 3 of EXPLAIN QUERY PLAN output is the human-readable detail text.
            var details: [String] = []
            while sqlite3_step(stmt) == SQLITE_ROW {
                details.append(columnText(stmt, 3) ?? "")
            }
            return details
        }
    }

    /// `queryPlan` for the sweep's single-term predicate, written by hand: the mask is
    /// the first and second placeholder.
    func sharedRowsPlan(_ url: URL, bindings: [Int64]) throws -> [String] {
        try queryPlan(
            url,
            sql: "EXPLAIN QUERY PLAN SELECT \"content_id\" FROM \"corpus_index_state\" "
                + "WHERE (\"operational_bitmap\" & ?) = ?",
            bindings: bindings)
    }
}
