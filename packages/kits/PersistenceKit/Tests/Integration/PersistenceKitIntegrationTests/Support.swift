// Support.swift
//
// Setup shared by the suites of this folder. The withIndicesDropped suites
// conform to `WithIndicesDroppedFixture` and reach its schemas and raw-SQLite
// readers as `Self.<name>`; SQLiteSnapshotHLCOrderIntegrationTests reaches its
// HLC pairs and estate builder through the extension at the end.

import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLite3

/// The error a withIndicesDropped test's block throws on purpose.
enum IndicesDroppedBlockFailure: Error { case sample }

/// A flag a withIndicesDropped block sets to show that it ran.
actor IndicesDroppedFlag {
    private(set) var ran = false
    func set() { ran = true }
}

/// A one-shot signal between two tasks; `wait()` returns once `send()` has run.
actor IndicesDroppedSignal {
    private var sent = false
    private var waiter: CheckedContinuation<Void, Never>?
    func send() {
        sent = true
        waiter?.resume()
        waiter = nil
    }
    func wait() async {
        if sent { return }
        await withCheckedContinuation { waiter = $0 }
    }
}

/// The schemas, storages and raw-SQLite readers the withIndicesDropped suites share.
protocol WithIndicesDroppedFixture {}

extension WithIndicesDroppedFixture {
    typealias BlockFailure = IndicesDroppedBlockFailure
    typealias Flag = IndicesDroppedFlag
    typealias Signal = IndicesDroppedSignal

    /// `items(id, value)` with plain indices A and B and the UNIQUE index U.
    static var schema: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "WithIndicesDropped", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.text("id"), .text("value")], primaryKey: ["id"])],
            indices: [
                IndexDeclaration(name: "A", table: "items", columns: ["value"]),
                IndexDeclaration(name: "B", table: "items", columns: ["id"]),
                IndexDeclaration(name: "U", table: "items", columns: ["id"], unique: true),
            ])
    }

    static var schemaV2: SchemaDeclaration {
        SchemaDeclaration(
            kitID: schema.kitID, version: 2, tables: schema.tables, indices: schema.indices,
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [])])
    }

    static var table: TableDeclaration {
        TableDeclaration(name: "items", columns: [.text("id"), .text("value")], primaryKey: ["id"])
    }

    static var x: IndexDeclaration { IndexDeclaration(name: "X", table: "items", columns: ["value"]) }

    /// `RollbackIndices` v1: the table, no index.
    static var v1: SchemaDeclaration { SchemaDeclaration(kitID: "RollbackIndices", version: 1, tables: [table]) }

    /// `RollbackIndices` v2: index X on `value`, added by the 1-to-2 migration.
    static var v2: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "RollbackIndices", version: 2, tables: [table], indices: [x],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.addIndex(x)])])
    }

    /// As `v2`, but the declared X is on `id`.
    static var v2Other: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "RollbackIndices", version: 2, tables: [table],
            indices: [IndexDeclaration(name: "X", table: "items", columns: ["id"])],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.addIndex(x)])])
    }

    static func configuration(_ url: URL) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
    }

    static func makeStorage() throws -> (SQLiteStorage, URL) {
        let dir = try PersistenceScratchDirectory.directory("indices-dropped")
        let url = dir.appendingPathComponent("estate.sqlite")
        return (try SQLiteStorage(configuration: configuration(url)), url)
    }

    /// The `sqlite_master` SQL of index `name` in the file at `url`, read on a raw
    /// read-only connection: empty when the index is absent.
    static func indexSQL(_ name: String, at url: URL) throws -> [String] {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: "fixture open failed")
        }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = '\(name)'", -1, &stmt, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
        defer { sqlite3_finalize(stmt) }
        var rows: [String] = []
        while sqlite3_step(stmt) == SQLITE_ROW {
            rows.append(String(cString: sqlite3_column_text(stmt, 0)))
        }
        return rows
    }

    /// Runs fixture `sql` on a raw read-write connection to `url`.
    static func execute(_ sql: String, at url: URL) throws {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: "fixture open failed")
        }
        defer { sqlite3_close(db) }
        guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
        }
    }
}

extension SQLiteSnapshotHLCOrderIntegrationTests {
    /// Two stamps per pair, the first ordered before the second.
    static let pairs: [(HLC, HLC)] = [
        (HLC(physicalTime: 1_700_000_000_000, logicalCount: 1, nodeID: 2),
         HLC(physicalTime: 1_700_000_000_000, logicalCount: 2, nodeID: 1)),
        // 2^41 ms (about 2039) is the next point where present-day milliseconds wrap the packed form's 40 physical bits, so the packed values order the two stamps backwards.
        (HLC(physicalTime: 2_199_023_255_551, logicalCount: 0, nodeID: 1),
         HLC(physicalTime: 2_199_023_255_552, logicalCount: 0, nodeID: 1)),
    ]

    /// An open SQLite estate in the scratch directory holding the pair's snapshots,
    /// the second stamp ("B") created first, then the first ("A").
    func storage(with pair: (HLC, HLC)) async throws -> SQLiteStorage {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            try await storage.open(schema: SchemaDeclaration(
                kitID: "SnapshotHLCOrderSQLite", version: 1,
                tables: [SnapshotSchema.registryTable, SnapshotSchema.attestationsTable]))
            for (hlc, label) in [(pair.1, "B"), (pair.0, "A")] {
                _ = try await SnapshotRegistryOps.createSnapshot(
                    rowStore: storage.rowStore, hlc: hlc, label: label,
                    createdAt: Date(timeIntervalSince1970: 1_700_000_000), attestations: [])
            }
            return storage
        } catch {
            await storage.close()
            throw error
        }
    }
}
