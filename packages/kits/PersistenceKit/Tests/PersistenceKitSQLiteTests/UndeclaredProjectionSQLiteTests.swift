// UndeclaredProjectionSQLiteTests.swift
//
// A projected read that names a column the table declaration does not declare is
// refused whole, with `StorageError.undeclaredColumn(table:column:)`, before row
// store SQL or the dataset row SELECT (PERSISTENCEKIT_SPEC I-3b, S-190). Dataset
// schema discovery can issue SQL first. These cases cover strict and lenient row
// reads, pooled and in a transaction, through CachingRowStore and HashingRowStore,
// and dataset `queryRows`. Each refusal has a declared-only successful twin.
//
// The undeclared name is `ghost`. On the row store it is a physical column of the
// table, planted with raw SQL after the declaration is created, because the hazard
// is a read of a column the declaration does not declare. On the dataset it is a
// name the table does not have: a dataset's declared columns are its catalog
// columns, so a physical extra column would count as declared there.
//
// The dataset route's order is covered on a dataset whose schema discovery fails:
// identifiers are checked before discovery, and a discovery failure is discovery's
// own `backendError`. The store's own `keyID` addition on an encrypting estate is
// never refused, on a table whose declaration does not name `keyID`
// (UndeclaredProjectionKeyIDTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

@Suite("UndeclaredProjection SQLite", .persistenceScratchDirectory)
struct UndeclaredProjectionSQLiteTests {

    // MARK: - Row store, pooled, strict

    @Test func sqliteStrictProjectionRefusesAnUndeclaredColumn() async throws {
        let storage = try await storeWithGhostColumn()
        await #expect(throws: Self.ghost) {
            _ = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }

    @Test func sqliteStrictProjectionOfDeclaredColumnsIsUnchanged() async throws {
        let storage = try await storeWithGhostColumn()
        let rows = try await storage.rowStore.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    // MARK: - Row store, pooled, lenient

    @Test func sqliteLenientProjectionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        let storage = try await storeWithGhostColumn()
        await #expect(throws: Self.ghost) {
            _ = try await storage.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }

    @Test func sqliteLenientProjectionOfDeclaredColumnsSkipsNothing() async throws {
        let storage = try await storeWithGhostColumn()
        let result = try await storage.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    // MARK: - Row store, inside a transaction block

    @Test func sqliteStrictProjectionInATransactionRefusesAnUndeclaredColumn() async throws {
        let storage = try await storeWithGhostColumn()
        await #expect(throws: Self.ghost) {
            _ = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
        await storage.close()
    }

    @Test func sqliteStrictProjectionOfDeclaredColumnsInATransactionIsUnchanged() async throws {
        let storage = try await storeWithGhostColumn()
        let rows = try await storage.transaction(isolation: .readCommitted) { txn in
            try await txn.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
        }
        #expect(rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    @Test func sqliteLenientProjectionInATransactionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        let storage = try await storeWithGhostColumn()
        await #expect(throws: Self.ghost) {
            _ = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
        await storage.close()
    }

    @Test func sqliteLenientProjectionOfDeclaredColumnsInATransactionSkipsNothing() async throws {
        let storage = try await storeWithGhostColumn()
        let result = try await storage.transaction(isolation: .readCommitted) { txn in
            try await txn.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
        }
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    // MARK: - Through CachingRowStore

    @Test func sqliteProjectionThroughCachingRowStoreRefusesAnUndeclaredColumn() async throws {
        let storage = try await storeWithGhostColumn()
        let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
        await #expect(throws: Self.ghost) {
            _ = try await cached.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await #expect(throws: Self.ghost) {
            _ = try await cached.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }

    @Test func sqliteProjectionOfDeclaredColumnsThroughCachingRowStoreIsUnchanged() async throws {
        let storage = try await storeWithGhostColumn()
        let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
        let rows = try await cached.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
        let result = try await cached.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    // MARK: - Through HashingRowStore

    @Test func sqliteProjectionThroughHashingRowStoreRefusesAnUndeclaredColumn() async throws {
        let storage = try await storeWithGhostColumn()
        let hashed = hashing(storage.rowStore)
        await #expect(throws: Self.ghost) {
            _ = try await hashed.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await #expect(throws: Self.ghost) {
            _ = try await hashed.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await storage.close()
    }

    @Test func sqliteProjectionOfDeclaredColumnsThroughHashingRowStoreIsUnchanged() async throws {
        let storage = try await storeWithGhostColumn()
        let hashed = hashing(storage.rowStore)
        let rows = try await hashed.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
        let result = try await hashed.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
        await storage.close()
    }

    // MARK: - Dataset queryRows

    @Test func sqliteDatasetProjectionRefusesAnUndeclaredColumn() async throws {
        let (ds, id) = try await datasetWithRows()
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
            _ = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func sqliteDatasetProjectionOfDeclaredColumnsIsUnchanged() async throws {
        let (ds, id) = try await datasetWithRows()
        let rows = try await ds.queryRows(
            id: id, predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "id"))],
            limit: nil, offset: nil,
            columns: ["label"])
        #expect(rows.map(\.values) == [["label": .text("alpha")], ["label": .text("beta")]])
    }

    /// Identifier syntax is checked before the dataset lookup (S-190, contract C2):
    /// a malformed column name on a dataset that was never created fails as
    /// `invalidIdentifier`, not as a missing-dataset error. Twin of the Rust test
    /// `sqlite_dataset_malformed_column_is_refused_before_the_dataset_lookup`.
    @Test func sqliteDatasetMalformedColumnIsRefusedBeforeTheDatasetLookup() async throws {
        let storage = try openStorage(PersistenceScratchDirectory.url("undeclared-projection-dataset-missing.sqlite"))
        let ds = try storage.datasetStore
        await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            _ = try await ds.queryRows(
                id: UUID(), predicate: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["bad-name"])
        }
    }

    // MARK: - Dataset order: identifiers, then schema discovery

    /// Identifiers are checked before schema discovery: through a store opened after
    /// the swap, a well-formed column fails in discovery and a malformed one is
    /// `invalidIdentifier`. Twin of the Rust test
    /// `sqlite_dataset_identifiers_are_checked_before_schema_discovery`.
    @Test func sqliteDatasetIdentifiersAreCheckedBeforeSchemaDiscovery() async throws {
        let broken = try await datasetWithBrokenDiscovery()
        let storage = try openStorage(broken.url)
        try await storage.open(schema: Self.schema)
        let ds = try storage.datasetStore
        let wellFormed = await thrownStorageError {
            _ = try await ds.queryRows(
                id: broken.id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: ["label"])
        }
        let wellFormedText = undeclaredProjectionBackendErrorText(wellFormed)
        #expect(wellFormedText?.hasPrefix("PRAGMA table_info") == true
                    && wellFormedText?.contains("no such table") == true,
                "a well-formed column must reach schema discovery and fail there: \(String(describing: wellFormed))")
        await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            _ = try await ds.queryRows(
                id: broken.id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: ["bad-name"])
        }
        await storage.close()
        await broken.original.close()
    }

    /// A schema-discovery failure on a dataset projected read, through the store that
    /// created the dataset, is discovery's own `backendError`. Twin of the Rust test
    /// `sqlite_dataset_schema_discovery_failure_is_a_backend_error`.
    @Test func sqliteDatasetSchemaDiscoveryFailureIsABackendError() async throws {
        let broken = try await datasetWithBrokenDiscovery()
        let ds = try broken.original.datasetStore
        let read = await thrownStorageError {
            _ = try await ds.queryRows(
                id: broken.id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: ["label"])
        }
        let readText = undeclaredProjectionBackendErrorText(read)
        #expect(readText?.hasPrefix("PRAGMA table_info") == true && readText?.contains("no such table") == true,
                "schema discovery's failure must be returned from discovery: \(String(describing: read))")
        await broken.original.close()
    }
}
