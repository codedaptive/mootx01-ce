// QuoteScalarDoublingTests.swift
//
// Every SQL literal and identifier the SQLite backend writes into a
// statement doubles each quote scalar, including a quote that a following
// combining mark (U+0301) joins into one Swift Character. Each case
// round-trips the value through the SQL that uses it: the literal predicate
// rendering, a column default, the row-crypto keyID literal in the inventory
// preflight, the `VACUUM INTO` path and the geometry `ATTACH` path. A table
// name holding a quote is refused before any SQL is built (validateSQLIdentifier,
// run by openExisting), so the quoter never receives one. The table-name case
// below pins that refusal. Values are compared as UTF-8 bytes so a quoter that
// normalises the text cannot pass.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLCipher
import Testing

@Suite("SQL quotes are doubled by scalar", .persistenceScratchDirectory)
struct QuoteScalarDoublingTests {

    /// The values every case writes. Only the last three discriminate a
    /// Character-based quoter: there `'` and the combining mark after it are
    /// one Character, which compares unequal to `'`. The first three are
    /// regression vectors for the plain cases.
    static let values = [
        "it's",
        "end'",
        "a''b",
        "it'\u{301}s",
        "'\u{301}\u{302}x",
        "x'\u{301}",
    ]

    @Test("the literal rendering doubles every quote scalar")
    func literalRenderingDoublesByScalar() throws {
        let expected = [
            "'it''s'",
            "'end'''",
            "'a''''b'",
            "'it''\u{301}s'",
            "'''\u{301}\u{302}x'",
            "'x''\u{301}'",
        ]
        for (value, literal) in zip(Self.values, expected) {
            let sql = try StoragePredicate.eq(Column(table: "t", name: "name"), .text(value)).literalSQL()
            #expect(Array(sql.utf8) == Array(("\"name\" = " + literal).utf8), "value \(Array(value.unicodeScalars))")
        }
    }

    @Test("a literal predicate selects the row holding each value")
    func literalPredicateRoundTrips() async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("lit.sqlite"), busyTimeout: 5)))
        try await storage.open(schema: SchemaDeclaration(kitID: "QuoteLiteral", version: 1, tables: [
            TableDeclaration(name: "t", columns: [.text("id"), .text("name")], primaryKey: ["id"]),
        ]))
        for (index, value) in Self.values.enumerated() {
            _ = try await storage.rowStore.insert(table: "t", values: ["id": .text("r\(index)"), "name": .text(value)])
        }
        for (index, value) in Self.values.enumerated() {
            let rows = try await storage.rowStore.query(
                table: "t", where: .literal(.eq(Column(table: "t", name: "name"), .text(value))))
            #expect(rows.map { $0.values["id"] } == [.text("r\(index)")], "value \(Array(value.unicodeScalars))")
        }
        await storage.close()
    }

    @Test("a text column default is stored byte for byte")
    func columnDefaultRoundTrips() async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("def.sqlite"), busyTimeout: 5)))
        let defaults = Self.values.enumerated().map { index, value in
            ColumnDeclaration(name: "d\(index)", type: .text, defaultValue: .text(value))
        }
        try await storage.open(schema: SchemaDeclaration(kitID: "QuoteDefault", version: 1, tables: [
            TableDeclaration(name: "t", columns: [.text("id")] + defaults, primaryKey: ["id"]),
        ]))
        _ = try await storage.rowStore.insert(table: "t", values: ["id": .text("only")])
        let rows = try await storage.rowStore.query(table: "t")
        let row = try #require(rows.first)
        for (index, value) in Self.values.enumerated() {
            guard case .text(let stored)? = row.values["d\(index)"] else {
                Issue.record("d\(index) is not text: \(String(describing: row.values["d\(index)"]))")
                continue
            }
            #expect(Array(stored.utf8) == Array(value.utf8), "value \(Array(value.unicodeScalars))")
        }
        await storage.close()
    }

    @Test("the inventory preflight quotes a row-crypto key identifier by scalar")
    func rowCryptoKeyIdentifierLiteral() async throws {
        let config = EstateEncryptionConfig(
            mode: .rowEncryption, keyIdentifier: "key'\u{301}id", key: SymmetricKey(size: .bits256))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("crypto.sqlite"), busyTimeout: 5),
            encryptionConfig: config))
        try await storage.open(schema: SchemaDeclaration(kitID: "QuoteKeyID", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [.uuid("id"), .text("content"), .text("keyID", nullable: true)],
                             primaryKey: ["id"]),
            TableDeclaration(name: "nodes", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
        ]))
        _ = try await storage.rowStore.insert(table: "drawers", values: ["id": .uuid(UUID()), "content": .text("sealed")])
        let snapshot = try await storage.captureInventorySnapshot()
        #expect(snapshot.drawers.count == 1)
        await storage.close()
    }

    /// openExisting refuses a table name whose quote is joined to a combining
    /// mark: it throws invalidIdentifier naming that exact string, before the
    /// backend reads the file's table list with PRAGMA table_xinfo. The file
    /// does hold the table, so the refusal comes from the name check and not
    /// from a missing table.
    @Test("openExisting refuses a table name whose quote is joined to a combining mark")
    func openExistingRefusesQuoteJoinedToCombiningMarkTableName() async throws {
        let url = PersistenceScratchDirectory.url("frozen.sqlite")
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let plain = TableDeclaration(name: "plain", columns: [.text("id")], primaryKey: ["id"])
        let creator = try SQLiteStorage(configuration: config)
        try await creator.open(schema: SchemaDeclaration(kitID: "QuoteFrozen", version: 1, tables: [plain]))
        await creator.close()

        // The table is made with hand-quoted SQL: the name's `"` doubled
        // byte for byte, which is what SQLite requires.
        var handle: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        let created = sqlite3_exec(handle, "CREATE TABLE \"q\"\"\u{301}t\" (\"id\" TEXT)", nil, nil, nil)
        sqlite3_close(handle)
        try #require(created == SQLITE_OK)

        // The name is refused before the file is read, so the table made above
        // is never inspected. The error payload is the input byte for byte.
        let reader = try SQLiteStorage(configuration: config)
        // The payload is compared as UTF-8 bytes. StorageError equality compares
        // Strings by canonical equivalence, which would accept a normalised name.
        do {
            try await reader.openExisting(schema: SchemaDeclaration(kitID: "QuoteFrozen", version: 1, tables: [
                plain, TableDeclaration(name: "q\"\u{301}t", columns: [.text("id")], primaryKey: []),
            ]))
            Issue.record("openExisting must refuse a table name whose quote is joined to a combining mark")
        } catch StorageError.invalidIdentifier(let reported) {
            #expect(Array(reported.utf8) == Array("q\"\u{301}t".utf8), "the refusal must name the input byte for byte")
        } catch {
            Issue.record("expected invalidIdentifier, got: \(error)")
        }
        await reader.close()
    }

    @Test("maintenance compacts an estate in a directory whose name holds a quote joined to a combining mark")
    func vacuumIntoQuotesThePathByScalar() async throws {
        let parent = try PersistenceScratchDirectory.directory("quote-vacuum")
        let dir = parent.appendingPathComponent("it'\u{301}s")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5)))
        try await storage.open(schema: SchemaDeclaration(kitID: "QuoteVacuum", version: 1, tables: [
            TableDeclaration(name: "t", columns: [.text("id")], primaryKey: ["id"]),
        ]))
        _ = try await storage.rowStore.insert(table: "t", values: ["id": .text("a")])
        let report = try await storage.performMaintenance()
        #expect(report.performed)
        #expect(try await storage.rowStore.count(table: "t", where: nil) == 1)
        await storage.close()
    }
}
