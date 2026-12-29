// SQLiteProjectionTests.swift
//
// A projected read decodes only the columns it names (PERSISTENCEKIT_SPEC I-3b,
// the SQLite side of S-170). An undecodable value in an unselected column does
// not reach the reader: the strict read returns the row, and the lenient scan
// neither skips nor counts it. The same cell, selected, fails the strict read and
// is skipped and counted by the lenient scan. An empty projection list is a full
// read, as `nil` is (S-171).
//
// The poison is planted the way CorruptReadBackTests.swift plants it: the store is
// closed, a raw SQL UPDATE writes text the uuid reader refuses, and the file is
// reopened, so the reader meets the value from disk. The raw helper bypasses the
// kit's codec and is used only for that.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

/// Execute a raw SQL statement against a SQLite file, bypassing the kit. Used
/// only to plant an undecodable stored value for the negative cases.
private func plantRawSQL(_ dbURL: URL, _ sql: String) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(dbURL.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "plantRawSQL open failed: \(rc)")
    }
    var errMsg: UnsafeMutablePointer<CChar>?
    let rc2 = sqlite3_exec(db, sql, nil, nil, &errMsg)
    if rc2 != SQLITE_OK {
        let msg = errMsg.map { String(cString: $0) } ?? "exec failed"
        sqlite3_free(errMsg)
        throw StorageError.backendError(underlying: msg)
    }
}

@Suite("SQLite projected reads decode only the selected columns", .persistenceScratchDirectory)
struct SQLiteProjectionTests {

    private static let schema = SchemaDeclaration(
        kitID: "SQLiteProjectionTests",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("row_id"), .uuid("ref_id"), .text("label")],
                primaryKey: ["row_id"]
            )
        ]
    )

    private static let byID = [OrderClause(column: Column(table: "items", name: "row_id"))]

    private static let allColumns: Set<String> = ["row_id", "ref_id", "label"]

    private func openStorage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
    }

    /// Writes three `items` rows labelled a, b and c, closes the store, plants
    /// `NOT-A-UUID` in the middle row's `ref_id`, and reopens the file. Returns the
    /// reopened store, the poisoned row's id and the ids of the two readable rows.
    private func storeWithOneUnreadableRef() async throws
        -> (storage: SQLiteStorage, poisoned: UUID, readable: Set<UUID>)
    {
        let dbURL = PersistenceScratchDirectory.url("projection-unselected.sqlite")
        let first = try openStorage(dbURL)
        try await first.open(schema: Self.schema)
        var ids: [UUID] = []
        for label in ["a", "b", "c"] {
            let id = UUID()
            ids.append(id)
            _ = try await first.rowStore.insert(table: "items", values: [
                "row_id": .uuid(id),
                "ref_id": .uuid(UUID()),
                "label": .text(label),
            ])
        }
        await first.close()
        try plantRawSQL(dbURL, "UPDATE \"items\" SET \"ref_id\" = 'NOT-A-UUID' WHERE \"row_id\" = '\(ids[1].uuidString)'")
        let reopened = try openStorage(dbURL)
        try await reopened.open(schema: Self.schema)
        return (reopened, ids[1], [ids[0], ids[2]])
    }

    private func rowIDs(_ rows: [StorageRow]) -> Set<UUID> {
        Set(rows.compactMap { row -> UUID? in
            if case .uuid(let id)? = row["row_id"] { return id }
            return nil
        })
    }

    private func labels(_ rows: [StorageRow]) -> Set<String> {
        Set(rows.compactMap { row -> String? in
            if case .text(let label)? = row["label"] { return label }
            return nil
        })
    }

    // MARK: - Unselected corrupt cell

    @Test func projectionStrictReadNeverDecodesAnUnselectedCell() async throws {
        let (storage, _, _) = try await storeWithOneUnreadableRef()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["row_id", "label"])
        #expect(rows.count == 3, "the unreadable ref_id is not selected, so every row comes back")
        #expect(labels(rows) == ["a", "b", "c"])
        for row in rows {
            #expect(Set(row.values.keys) == ["row_id", "label"], "only the selected columns are decoded")
        }
        await storage.close()
    }

    @Test func projectionLenientScanNeverCountsAnUnselectedCell() async throws {
        let (storage, _, _) = try await storeWithOneUnreadableRef()
        let result = try await storage.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["row_id", "label"])
        #expect(result.skipped == 0, "no row is skipped for a cell the projection does not read")
        #expect(result.rows.count == 3)
        #expect(labels(result.rows) == ["a", "b", "c"])
        for row in result.rows {
            #expect(Set(row.values.keys) == ["row_id", "label"], "only the selected columns are decoded")
        }
        await storage.close()
    }

    // MARK: - Selected corrupt cell

    @Test func projectionStrictReadOfTheSelectedCorruptCellRaises() async throws {
        let (storage, _, _) = try await storeWithOneUnreadableRef()
        await #expect(throws: StorageError.corruptStoredValue(
            table: "items", column: "ref_id", storedText: "NOT-A-UUID"
        )) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["row_id", "ref_id"])
        }
        await storage.close()
    }

    @Test func projectionLenientScanSkipsTheSelectedCorruptCell() async throws {
        let (storage, _, readable) = try await storeWithOneUnreadableRef()
        let result = try await storage.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["row_id", "ref_id"])
        #expect(rowIDs(result.rows) == readable, "the two readable rows come back")
        #expect(result.skipped == 1, "the row whose selected ref_id is unreadable is counted")
        await storage.close()
    }

    // MARK: - Empty projection list is a full read

    @Test func emptyProjectionListIsAFullReadOnACleanTable() async throws {
        let storage = try openStorage(PersistenceScratchDirectory.url("projection-empty-clean.sqlite"))
        try await storage.open(schema: Self.schema)
        for label in ["a", "b"] {
            _ = try await storage.rowStore.insert(table: "items", values: [
                "row_id": .uuid(UUID()),
                "ref_id": .uuid(UUID()),
                "label": .text(label),
            ])
        }
        let strict = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil, columns: [])
        #expect(strict.count == 2)
        for row in strict {
            #expect(Set(row.values.keys) == Self.allColumns, "the empty list reads every declared column")
        }
        await storage.close()
    }

    /// `[]` and `nil` are the same full read, so a poisoned row raises for both.
    @Test func emptyProjectionListRaisesOnAPoisonedRowAsNilDoes() async throws {
        let (storage, _, _) = try await storeWithOneUnreadableRef()
        await #expect(throws: StorageError.corruptStoredValue(
            table: "items", column: "ref_id", storedText: "NOT-A-UUID"
        )) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil, columns: nil)
        }
        await #expect(throws: StorageError.corruptStoredValue(
            table: "items", column: "ref_id", storedText: "NOT-A-UUID"
        )) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil, columns: [])
        }
        await storage.close()
    }
}
