import PersistenceKitSQLiteTestSupport
// HasNoTablesTests.swift
//
// `Storage.hasNoTables()` on SQLite. The fact is true only when `main.sqlite_master`
// holds no row of type 'table'. The ledger, PersistenceKit's internal tables and
// SQLite's own generated tables all count; views and indexes do not.
//
// Most cases write a file on a raw connection and then open it with SQLiteStorage
// without calling `open`, so the table is present with no PersistenceKit ledger beside
// it. The fact must answer from the catalog alone. Temp and attached catalogs have no
// form here: a temp table lives on the storage's own connection, which the public API
// does not reach before `open`, and an attached shard exists only inside a bulk write.
// An index always belongs to a table, which counts on its own, so no index case isolates.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct HasNoTablesSQLiteTests {

    /// A file no one has written is new: the store holds no table and the fact is true.
    /// The call goes through the `Storage` existential, as a consumer's does, and writes
    /// no catalog row.
    @Test func freshStorageHasNoTables() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage: any Storage = try makePlaintextSQLiteStorage(url)
        #expect(try await storage.hasNoTables())
        #expect(try rawStrings(catalogSQL, at: url).isEmpty, "the fact writes no catalog row")
        await storage.close()
    }

    /// An open whose schema declares no table still writes the ledger tables, which are
    /// tables of `main`, so the store has tables.
    @Test func ledgerOnlyStorageHasTables() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: hasNoTablesTxSchema())
        #expect(try await storage.schemaLedgerVersion(for: "tx") != .absent,
                "the open must have written the ledger for the check to mean anything")
        #expect(try await storage.hasNoTables() == false)
        await storage.close()
    }

    /// A table with no row counts, and no PersistenceKit ledger is present beside it.
    @Test func ordinaryTablePresenceIsIndependentOfRows() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try hasNoTablesRawExec("CREATE TABLE raw_empty (id INTEGER PRIMARY KEY)", at: url)
        #expect(try rawStrings("SELECT count(*) FROM raw_empty", at: url) == ["0"])
        let storage = try makePlaintextSQLiteStorage(url)
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent,
                "no ledger may be present for this to isolate the table")
        #expect(try await storage.hasNoTables() == false, "a table with no rows counts")
        await storage.close()
    }

    /// A foreign database holds a populated table and no ledger. It is not empty, so the
    /// fact is false, and nothing is written to it.
    @Test func foreignTableWithoutLedgerHasTables() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try hasNoTablesRawExec("CREATE TABLE legacy (id INTEGER PRIMARY KEY, v TEXT); INSERT INTO legacy (v) VALUES ('x');",
                    at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent)
        #expect(try await storage.hasNoTables() == false)
        await storage.close()
    }

    /// A dataset table counts while it exists and stops counting when it is dropped. The
    /// store is never opened, so the dataset table is the only table there is.
    @Test func datasetPresenceTracksCreateAndDrop() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let id = UUID()
        #expect(try await storage.hasNoTables())
        try await storage.datasetStore.createDataset(
            id: id, schema: DatasetSchema(columns: [.text("v")]), indexes: [])
        #expect(try await storage.hasNoTables() == false)
        try await storage.datasetStore.dropDataset(id: id)
        #expect(try await storage.hasNoTables())
        await storage.close()
    }

    /// A dataset whose column name is invalid is refused before any DDL, so the file
    /// holds no table afterwards.
    @Test func rejectedDatasetCreationDoesNotMaterialize() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let error = await thrownStorageError {
            try await storage.datasetStore.createDataset(
                id: UUID(), schema: DatasetSchema(columns: [.text("bad name")]), indexes: [])
        }
        #expect(error == StorageError.invalidIdentifier(name: "bad name"))
        #expect(try await storage.hasNoTables())
        await storage.close()
    }

    /// SQLite keeps `sqlite_sequence` after the last AUTOINCREMENT table is dropped, and
    /// that generated table is a `type='table'` row of `main`, so the file has tables.
    @Test func sqliteGeneratedTableCounts() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try hasNoTablesRawExec("CREATE TABLE gen (id INTEGER PRIMARY KEY AUTOINCREMENT, v TEXT); DROP TABLE gen;", at: url)
        #expect(try rawStrings(catalogSQL, at: url) == ["table:sqlite_sequence"],
                "the generated table must be all that is left for the check to mean anything")
        let storage = try makePlaintextSQLiteStorage(url)
        #expect(try await storage.hasNoTables() == false, "a SQLite-generated table counts")
        await storage.close()
    }

    /// A view is a catalog row but not a table. A file that holds only a view is empty.
    @Test func sqliteViewsDoNotCount() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try hasNoTablesRawExec("CREATE VIEW v AS SELECT 1 AS x", at: url)
        #expect(try rawStrings(catalogSQL, at: url) == ["view:v"],
                "the view must exist for the check to mean anything")
        let storage = try makePlaintextSQLiteStorage(url)
        #expect(try await storage.hasNoTables(), "a view is not a table")
        await storage.close()
    }

    /// The fact writes no catalog row. A foreign file keeps exactly the rows it had, and a
    /// fresh file stays without rows.
    @Test func factDoesNotWrite() async throws {
        let foreign = PersistenceScratchDirectory.url("foreign.sqlite")
        try hasNoTablesRawExec("CREATE TABLE legacy (id INTEGER PRIMARY KEY)", at: foreign)
        let before = try rawStrings(catalogSQL, at: foreign)
        let storage = try makePlaintextSQLiteStorage(foreign)
        #expect(try await storage.hasNoTables() == false)
        #expect(try rawStrings(catalogSQL, at: foreign) == before, "the fact writes no catalog row")
        await storage.close()

        let fresh = PersistenceScratchDirectory.url("fresh.sqlite")
        let empty = try makePlaintextSQLiteStorage(fresh)
        #expect(try await empty.hasNoTables())
        #expect(try rawStrings(catalogSQL, at: fresh).isEmpty, "the fact writes no catalog row")
        await empty.close()
    }

    /// A catalog read on a closed connection throws backendError. It is never reported as
    /// an empty store.
    @Test func catalogFailurePropagates() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: hasNoTablesTxSchema(tables: [tableT]))
        await storage.close()
        let error = await thrownStorageError { _ = try await storage.hasNoTables() }
        switch error {
        case .backendError?:
            break
        default:
            Issue.record("hasNoTables after close: expected backendError, got \(String(describing: error))")
        }
    }

    /// An open whose schema names an invalid table is refused before any SQL runs, so it
    /// writes no table and no ledger, and the fact stays true.
    @Test func rejectedOpenDoesNotMaterialize() async throws {
        let storage: any Storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let error = await thrownStorageError {
            try await storage.open(schema: hasNoTablesTxSchema(tables: [
                TableDeclaration(name: "a.b", columns: [.text("id")], primaryKey: ["id"]),
            ]))
        }
        #expect(error == StorageError.invalidIdentifier(name: "a.b"))
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent, "a refused open writes no ledger")
        #expect(try await storage.hasNoTables(), "a refused open writes no table")
        await storage.close()
    }
}

/// Both forwarding wrappers answer with the inner store's answer, including while a
/// query fault is armed on the table (the fault is query-side only), and they pass the
/// inner store's errors through unchanged.
@Suite(.persistenceScratchDirectory)
struct HasNoTablesWrapperTests {

    @Test func wrappersForwardFactsAndErrors() async throws {
        let populated = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await populated.open(schema: hasNoTablesTxSchema(tables: [tableT]))
        let cell = FaultCell(table: "t")
        cell.arm(.backendUnavailable(reason: "INJECTED_FAULT"))
        let faulting: any Storage = FaultingStorage(wrapping: populated, cell: cell)
        let blockOnly: any Storage = BlockHandleOnlyStorage(wrapping: populated)
        #expect(try await faulting.hasNoTables() == false, "an armed query fault must not reach the fact")
        #expect(try await blockOnly.hasNoTables() == false)

        let fresh = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        let freshFaulting: any Storage = FaultingStorage(wrapping: fresh, cell: FaultCell(table: "t"))
        let freshBlockOnly: any Storage = BlockHandleOnlyStorage(wrapping: fresh)
        #expect(try await freshFaulting.hasNoTables())
        #expect(try await freshBlockOnly.hasNoTables())

        await populated.close()
        let faultingError = await thrownStorageError { _ = try await faulting.hasNoTables() }
        switch faultingError {
        case .backendError?:
            break
        default:
            Issue.record("FaultingStorage over a closed store: expected backendError, got \(String(describing: faultingError))")
        }
        let blockError = await thrownStorageError { _ = try await blockOnly.hasNoTables() }
        switch blockError {
        case .backendError?:
            break
        default:
            Issue.record("BlockHandleOnlyStorage over a closed store: expected backendError, got \(String(describing: blockError))")
        }
        await fresh.close()
    }
}
