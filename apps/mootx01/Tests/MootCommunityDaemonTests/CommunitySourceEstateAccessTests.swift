// CommunitySourceEstateAccessTests.swift
//
// CommunitySourceEstateAccess acceptance tests: readIdentity on a plaintext fixture
// returns a real UUID and version, and rowCount(table:) counts a table whose name contains
// a double quote. The open, verify and census tests are in the
// CommunitySourceEstateAccessTests+<Behaviour>.swift files beside this one.
//
// Tests the production SourceEstateAccess conformer against real plaintext
// estates created by TwentyRowEstateFixture. The fixture generates a
// twenty-drawer estate with kg_facts; every test gets a clean temp directory.

import Testing
import Foundation
import PersistenceKitSQLite
import SQLite3
@testable import MootCommunityDaemon
import MootDaemonProvider
import LocusKitEstateFixture

// MARK: - readIdentity on a plaintext estate

@Test("A1a-S1: readIdentity() returns a real UUID and a non-zero schema version")
func readIdentityReturnsRealUUID() async throws {
    let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
    defer { TwentyRowEstateFixture.cleanup(manifest) }

    let access = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
    try await access.openExclusive()
    defer { try? await access.close() }

    let identity = try await access.readIdentity()

    // The estate UUID must be a real UUID (not all-zeros).
    let zeroUUID = UUID(uuidString: "00000000-0000-0000-0000-000000000000")!
    #expect(identity.estateIdentifier != zeroUUID, "estate UUID must be non-zero")

    // Schema version must be non-zero (LocusKit applies migrations on open).
    #expect(identity.schemaVersion > 0, "schema version must be > 0 after LocusKit migrations")

    // Anchor counts must match the fixture's twenty-row shape.
    // The fixture captures 20 drawers and 6 kg_facts (see TwentyRowEstateFixture.Manifest).
    #expect(
        identity.anchorCounts["drawers"] == UInt64(manifest.drawerCount),
        "drawer count must match fixture manifest"
    )
    #expect(
        identity.anchorCounts["kg_facts"] == UInt64(manifest.factCount),
        "kg_facts count must match fixture manifest"
    )
}

// MARK: - rowCount quotes table names as identifiers

@Test("A1a-S7: rowCount(table:) counts a table whose name contains a double quote")
func rowCountCountsTableWithEmbeddedQuote() async throws {
    let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
    defer { TwentyRowEstateFixture.cleanup(manifest) }

    // The table is created before openExclusive. That access holds the WAL lock
    // with PRAGMA locking_mode=EXCLUSIVE, so a second connection cannot write
    // while it is open.
    try createTableWithQuotedName(at: manifest.estateURL, rowCount: 3)

    let access = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
    try await access.openExclusive()
    defer { try? await access.close() }

    // The table name is we"ird. Its SQL identifier is "we""ird", so the count
    // must double the embedded quote; an unescaped quote ends the identifier early.
    #expect(try await access.rowCount(table: "we\"ird") == 3)
}

/// Create the table `we"ird` with `rowCount` integer rows over a plain SQLite
/// connection, closed before the function returns.
///
/// SQLite3 supplies the C declarations; the test binary statically links the
/// vendored SQLCipher. Opens go through PersistenceKitSQLite's SQLiteOpen
/// entry point; the estate is plaintext, so no key is needed.
/// PersistenceKit's `SchemaDeclaration` cannot express this name, because its
/// identifier validator rejects `"`, so the DDL is written out here.
private func createTableWithQuotedName(at url: URL, rowCount: Int) throws {
    var db: OpaquePointer?
    let openRc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
    guard openRc == SQLITE_OK, let db else {
        throw RowCountSeedError.open(openRc)
    }
    defer { sqlite3_close(db) }

    // Literal identifier "we""ird" (the table name we"ird). Written out rather
    // than produced by SQLQuoting so the setup does not depend on the quoting
    // convention under test.
    var sql = "CREATE TABLE \"we\"\"ird\" (v INTEGER);"
    for value in 0..<rowCount {
        sql += "INSERT INTO \"we\"\"ird\" (v) VALUES (\(value));"
    }
    var errMsg: UnsafeMutablePointer<CChar>?
    let execRc = sqlite3_exec(db, sql, nil, nil, &errMsg)
    if execRc != SQLITE_OK {
        let message = errMsg.map { String(cString: $0) } ?? "no message"
        sqlite3_free(errMsg)
        throw RowCountSeedError.exec(execRc, message)
    }
}

private enum RowCountSeedError: Error {
    case open(Int32)
    case exec(Int32, String)
}
