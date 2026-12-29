import PersistenceKitSQLiteTestSupport
// SchemaLedgerVersionTests.swift
//
// `Storage.schemaLedgerVersion(for:)` on SQLite, and `currentSchemaVersion(for:)`
// read through the same path (S-195 / S-213). The ledger is `_storagekit_migrations`.
// The rules each case pins:
//   - `.absent` exactly when `main.sqlite_master` holds no base table of that name;
//     `currentSchemaVersion(for:)` then reads 0;
//   - a ledger with no row for the kit is `.version(0)`, never `.absent`;
//   - every other failure throws backendError: a ledger without a `version` column,
//     a stored version that is not an INTEGER, a closed connection;
//   - a stored INTEGER reads back exactly, the full 64-bit value, so an `open` at a
//     version above the signed 32-bit range reads back and reopens;
//   - the read writes nothing: the database file and `-wal` content do not change,
//     and a raw read-only catalog look finds no ledger;
//   - `open` over a non-integer ledger row throws and leaves the row as stored.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct SchemaLedgerVersionSQLiteTests {

    /// G1. A new file with a constructed store and no open has no ledger. Both reads
    /// agree on that (absent, and 0) and a second read is still absent. The reads
    /// write nothing: the database file's bytes and the `-wal` content are the
    /// same before and after, and a raw read-only look at the catalog, outside the
    /// code under test, finds no `_storagekit_migrations` table.
    @Test func newFileWithoutOpenIsAbsentAndUntouched() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let first = await bothReads(storage, "k")
        #expect(first.ledger == .success(.absent))
        #expect(first.current == .success(0))
        let second = await schemaLedgerOutcome { try await storage.schemaLedgerVersion(for: "k") }
        #expect(second == .success(.absent))
        let mainAfter = try mainFileBytes(url)
        let walAfter = try walFileBytes(url)
        #expect(mainAfter == mainBefore, "the reads must not write the database file")
        #expect(walAfter == walBefore, "the reads must not write WAL content")
        #expect(try rawHasLedger(at: url) == false, "the reads must create no _storagekit_migrations table")
        await storage.close()
    }

    /// G4. After kit `a` opens at version 1, `a` reads version 1 and `b`, which has
    /// no row, reads version 0, not absent.
    @Test func openedKitReadsItsVersionAndOtherKitReadsZero() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: SchemaDeclaration(kitID: "a", version: 1, tables: [tableT]))
        let a = await bothReads(storage, "a")
        #expect(a.ledger == .success(.version(1)))
        #expect(a.current == .success(1))
        let b = await bothReads(storage, "b")
        #expect(b.ledger == .success(.version(0)))
        #expect(b.current == .success(0))
        await storage.close()
    }

    /// G5. A version-0 schema writes no ledger row, but open created the ledger, so
    /// the answer is version 0, not absent.
    @Test func openAtVersionZeroIsVersionZeroNotAbsent() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 0, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(0)))
        #expect(reads.current == .success(0))
        await storage.close()
    }

    /// G6. migrate on a fresh store that was never opened creates the ledger and
    /// stamps the kit.
    @Test func migrateWithoutOpenReadsVersionOne() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.migrate(to: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(1)))
        #expect(reads.current == .success(1))
        await storage.close()
    }

    /// G7. An open refused for an invalid table name runs before any ledger DDL, so
    /// the ledger stays absent.
    @Test func refusedOpenLeavesLedgerAbsent() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let bad = TableDeclaration(name: "a.b", columns: [.text("id")], primaryKey: ["id"])
        let refusal = await schemaLedgerOutcome { try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [bad])) }
        if case .failure(let error) = refusal {
            #expect(error == .invalidIdentifier(name: "a.b"))
        } else {
            Issue.record("open with table a.b must be refused")
        }
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.absent))
        #expect(reads.current == .success(0))
        await storage.close()
    }

    /// G8. A ledger table without a `version` column is damaged, not absent and not
    /// version 0: both reads throw backendError.
    @Test func ledgerWithoutVersionColumnThrowsBackendError() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try executeRawFixtureSQL("CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY)", at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let reads = await bothReads(storage, "k")
        #expect(isBackendError(reads.ledger), "schemaLedgerVersion: got \(reads.ledger)")
        #expect(isBackendError(reads.current), "currentSchemaVersion(for:): got \(reads.current)")
        await storage.close()
    }

    /// G9. SQLite keeps TEXT in an INTEGER column. A ledger version stored as 'abc'
    /// is a read error with the rule-3 text on both reads, never coerced to 0.
    @Test func nonIntegerLedgerVersionThrowsBackendError() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        await setup.close()
        try executeRawFixtureSQL("UPDATE _storagekit_migrations SET version = 'abc' WHERE kit_id = 'k'", at: url)

        let storage = try makePlaintextSQLiteStorage(url)
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .failure(.backendError(underlying: nonIntegerTextForK)))
        #expect(reads.current == .failure(.backendError(underlying: nonIntegerTextForK)))
        await storage.close()
    }

    /// G10. After close the reads fail with backendError, never absent or 0.
    @Test func closedConnectionThrowsBackendError() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        await storage.close()
        let reads = await bothReads(storage, "k")
        #expect(isBackendError(reads.ledger), "schemaLedgerVersion: got \(reads.ledger)")
        #expect(isBackendError(reads.current), "currentSchemaVersion(for:): got \(reads.current)")
    }

    /// G11. open over a ledger row whose version is TEXT 'abc' throws rather than
    /// reading the row as 0 and replaying the ladder, and the row stays as stored.
    @Test func openOverNonIntegerLedgerRowThrowsAndLeavesItUnchanged() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        await setup.close()
        try executeRawFixtureSQL("UPDATE _storagekit_migrations SET version = 'abc' WHERE kit_id = 'k'", at: url)

        let storage = try makePlaintextSQLiteStorage(url)
        let opened = await schemaLedgerOutcome { try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT])) }
        await storage.close()
        guard case .failure(.backendError(let underlying)) = opened else {
            Issue.record("open over a non-integer ledger row: expected backendError, got \(opened)")
            let row = try rawLedgerRowForK(at: url)
            #expect(row?.value == "abc" && row?.storageClass == "text", "row after open: \(String(describing: row))")
            return
        }
        #expect(underlying.contains("not an integer"), "error text: \(underlying)")
        let row = try rawLedgerRowForK(at: url)
        #expect(row?.value == "abc")
        #expect(row?.storageClass == "text")
    }

    /// A stored INTEGER at either end of the signed 32-bit range reads exactly, on
    /// both reads.
    @Test(arguments: [Int64(Int32.max), Int64(Int32.min)])
    func ledgerVersionAtI32BoundReadsExactly(stored: Int64) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try await ledgerWithIntegerVersionForK(stored, at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(Int(stored))))
        #expect(reads.current == .success(Int(stored)))
        await storage.close()
    }

    /// A successful open never stamps a version its own reader refuses. Swift
    /// declares `version` as `Int` and SQLite stores the ledger version as a
    /// 64-bit INTEGER, so an open at `Int(Int32.max) + 1` stamps that integer and
    /// both reads return it exactly; a reopen with the same schema then finds the
    /// ledger at its declared version and succeeds.
    @Test func openAboveI32ReadsBackAndReopens() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let wide = Int(Int32.max) + 1
        let schema = SchemaDeclaration(kitID: "k", version: wide, tables: [tableT])
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.open(schema: schema)
        let reads = await bothReads(storage, "k")
        #expect(reads.ledger == .success(.version(wide)))
        #expect(reads.current == .success(wide))
        await storage.close()

        let reopened = try makePlaintextSQLiteStorage(url)
        let again = await schemaLedgerOutcome { try await reopened.open(schema: schema) }
        if case .failure(let error) = again {
            Issue.record("reopen at version \(wide): got \(error)")
        }
        await reopened.close()
    }
}

/// G12. Both forwarding wrappers answer with the inner store's answer: absent before
/// the inner store opens, version 1 after. A wrapper that did not forward would
/// throw featureGated instead.
@Suite(.persistenceScratchDirectory)
struct SchemaLedgerVersionWrapperTests {

    @Test func faultingStorageForwardsSchemaLedgerVersion() async throws {
        let inner = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let wrapped = FaultingStorage(wrapping: inner, cell: FaultCell(table: "none"))
        let before = await schemaLedgerOutcome { try await wrapped.schemaLedgerVersion(for: "k") }
        #expect(before == .success(.absent))
        try await inner.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        let after = await schemaLedgerOutcome { try await wrapped.schemaLedgerVersion(for: "k") }
        #expect(after == .success(.version(1)))
        await inner.close()
    }

    @Test func blockHandleOnlyStorageForwardsSchemaLedgerVersion() async throws {
        let inner = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let wrapped = BlockHandleOnlyStorage(wrapping: inner)
        let before = await schemaLedgerOutcome { try await wrapped.schemaLedgerVersion(for: "k") }
        #expect(before == .success(.absent))
        try await inner.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [tableT]))
        let after = await schemaLedgerOutcome { try await wrapped.schemaLedgerVersion(for: "k") }
        #expect(after == .success(.version(1)))
        await inner.close()
    }
}
