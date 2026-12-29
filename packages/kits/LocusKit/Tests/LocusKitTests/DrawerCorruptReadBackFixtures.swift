// DrawerCorruptReadBackFixtures.swift
//
// Helpers shared by DrawerCorruptLineageIDReadBackTests and
// DrawerCorruptFiledAtReadBackTests, which verify that DrawerStore throws a
// corruptStoredValue error when a stored TEXT value in a required column
// cannot be parsed to its declared type: LocusKitError.corruptStoredValue
// for a UUID (DrawerCorruptLineageIDReadBackTests), StorageError.corruptStoredValue
// for an ISO 8601 timestamp (DrawerCorruptFiledAtReadBackTests).
//
// Strategy: write a valid drawer via the public DrawerStore API, let the
// store go out of scope so the WAL is checkpointed, corrupt the stored value
// directly via a raw SQLite UPDATE (bypassing the kit's codec), reopen the
// store, then assert the structured error — never a silently wrong value
// (random UUID, epoch-0 date, fabricated tombstone).
//
// INTENTIONAL CONTRACT (correct behaviour, not a corruption):
//   - Empty-string lineageID yields a fresh UUID (the "unset" sentinel).
//   - .text/.int type-tolerant decode of VALID values stays non-throwing.
// The read-back tests pin parse-failure fabrication; the two suites also pin
// these valid cases (the empty-string sentinel, valid round-trips and the
// accepted lineageID text forms).

import Foundation
import Testing
import PersistenceKitSQLite
import SQLite3
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Helpers

/// Execute a raw SQL statement against a SQLite file, bypassing the kit.
/// Used exclusively to corrupt stored values for negative-path testing.
func rawExec(_ url: URL, _ sql: String) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw LocusKitError.sqliteError("rawExec open failed rc=\(rc)")
    }
    var errMsg: UnsafeMutablePointer<CChar>?
    let rc2 = sqlite3_exec(db, sql, nil, nil, &errMsg)
    if rc2 != SQLITE_OK {
        let msg = errMsg.map { String(cString: $0) } ?? "exec failed"
        sqlite3_free(errMsg)
        throw LocusKitError.sqliteError(msg)
    }
}

func corruptReadBackT(_ epoch: TimeInterval) -> Date {
    Date(timeIntervalSince1970: epoch)
}

func sampleDrawer(id: String, lineageID: UUID? = nil) -> Drawer {
    Drawer(
        id: TestStorage.tid(id),
        content: "corrupt read-back test content",
        parentNodeId: "test-parent",
        addedBy: "test",
        filedAt: corruptReadBackT(1_700_000_000),
        embeddingModelID: "test-v1",
        lineageID: lineageID ?? UUID()
    )
}
