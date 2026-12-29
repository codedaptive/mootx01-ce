// HasNoTablesTests.swift
//
// `Storage.hasNoTables()` on InMemory, and the protocol default that a conformer
// without the fact inherits.
//
// InMemory answers true only while it holds no ledger, no ordinary or dataset table,
// and no virtual blob or audit table. The blob and audit tables are sticky existence
// states, not entries of the table map: the first successful blob put (zero bytes
// included) or non-empty audit append materializes its table, the table outlives its
// last value, and a rolled-back transaction restores the state from before it. The
// ledger stays independent of both.
//
// InMemory has no raw DDL and no catalog read that can fail, so the SQLite and
// PostgreSQL vectors (generated tables, temp and attached catalogs, views, catalog
// failure) have no form here. A table with no ledger is a dataset table: it is created
// without `open`, so no ledger is written beside it.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

private func makeInMemoryStorage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

/// A schema for kit `tx` with no table and no migration.
private func emptySchema() -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: 1, tables: [], indices: [], migrations: [])
}

/// The `StorageError` that `body` throws. nil when `body` returns, or when it throws
/// some other error, which is recorded as an issue.
private func storageErrorOf(_ body: () async throws -> Void) async -> StorageError? {
    do {
        try await body()
        return nil
    } catch let error as StorageError {
        return error
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return nil
    }
}

/// Thrown by a block the test rolls back on purpose.
private struct RolledBack: Error {}

/// A non-empty audit event. Each call gives a new event ID, so two calls are two events.
private func auditEvent() -> AuditEvent {
    AuditEvent(eventID: UUID(), estateUuid: UUID(), rowId: UUID(),
               hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1), verb: "capture",
               beforeBitmaps: nil, afterBitmaps: (1, 2, 4),
               beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 0), actor: "test")
}

struct HasNoTablesInMemoryTests {

    /// A never-opened store holds no ledger, table, blob or audit event, so it has no
    /// tables. The call goes through the `Storage` existential, as a consumer's does.
    @Test func freshStorageHasNoTables() async throws {
        let storage: any Storage = makeInMemoryStorage()
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent,
                "a never-opened store has no ledger")
        #expect(try await storage.hasNoTables())
    }

    /// An open whose schema declares no table still writes the ledger, and the ledger
    /// is held state, so the store has tables.
    @Test func ledgerOnlyStorageHasTables() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: emptySchema())
        #expect(try await storage.schemaLedgerVersion(for: "tx") != .absent,
                "the open must have written the ledger for the check to mean anything")
        #expect(try await storage.hasNoTables() == false)
    }

    /// A dataset table with no row counts, and adding rows changes nothing. The table has
    /// no ledger beside it, so the answer comes from the table alone.
    @Test func ordinaryTablePresenceIsIndependentOfRows() async throws {
        let storage = makeInMemoryStorage()
        let id = UUID()
        try await storage.datasetStore.createDataset(
            id: id, schema: DatasetSchema(columns: [.text("v")]), indexes: [])
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent,
                "no ledger may be present for this to isolate the table")
        #expect(try await storage.hasNoTables() == false, "a table with no rows counts")
        try await storage.datasetStore.appendRows(id: id, rows: [["v": .text("a")]])
        #expect(try await storage.hasNoTables() == false, "rows make no difference")
    }

    /// A dataset table counts while it exists and stops counting when it is dropped.
    @Test func datasetPresenceTracksCreateAndDrop() async throws {
        let storage = makeInMemoryStorage()
        let id = UUID()
        #expect(try await storage.hasNoTables())
        try await storage.datasetStore.createDataset(
            id: id, schema: DatasetSchema(columns: [.text("v")]), indexes: [])
        #expect(try await storage.hasNoTables() == false)
        try await storage.datasetStore.dropDataset(id: id)
        #expect(try await storage.hasNoTables())
    }

    /// A dataset whose column name is invalid is refused before any state changes, so no
    /// table is held afterwards.
    @Test func rejectedDatasetCreationDoesNotMaterialize() async throws {
        let storage = makeInMemoryStorage()
        let error = await storageErrorOf {
            try await storage.datasetStore.createDataset(
                id: UUID(), schema: DatasetSchema(columns: [.text("bad name")]), indexes: [])
        }
        #expect(error == StorageError.invalidIdentifier(name: "bad name"))
        #expect(try await storage.hasNoTables())
    }

    /// Reads of an absent blob and a delete of an absent blob hold nothing, so the blob
    /// table is not materialized.
    @Test func blobReadsAndAbsentDeleteDoNotMaterialize() async throws {
        let storage = makeInMemoryStorage()
        #expect(try await storage.blobStore.get(key: "missing") == nil)
        #expect(try await storage.blobStore.exists(key: "missing") == false)
        #expect(try await storage.blobStore.size(key: "missing") == nil)
        #expect(try await storage.blobStore.listKeys().isEmpty)
        try await storage.blobStore.delete(key: "missing")
        #expect(try await storage.hasNoTables())
    }

    /// A zero-byte blob put materializes the blob table, and that put alone writes no
    /// ledger. A put inside a block that rolls back leaves no table behind.
    @Test func zeroByteBlobPutMaterializesUntilRollback() async throws {
        let committed = makeInMemoryStorage()
        try await committed.blobStore.put(key: "empty", bytes: Data())
        #expect(try await committed.blobStore.exists(key: "empty"))
        #expect(try await committed.hasNoTables() == false)
        #expect(try await committed.schemaLedgerVersion(for: "tx") == .absent,
                "a blob put writes no ledger")

        let rolledBack = makeInMemoryStorage()
        await #expect(throws: RolledBack.self) {
            try await rolledBack.transaction { txn in
                try await txn.blobStore.put(key: "empty", bytes: Data())
                throw RolledBack()
            }
        }
        #expect(try await rolledBack.blobStore.exists(key: "empty") == false)
        #expect(try await rolledBack.hasNoTables(), "the rolled-back put leaves no blob table")
    }

    /// Once a blob has materialized the table, removing its last value leaves the table
    /// in place.
    @Test func deletingLastBlobRetainsTablePresence() async throws {
        let storage = makeInMemoryStorage()
        try await storage.blobStore.put(key: "k", bytes: Data([1, 2]))
        #expect(try await storage.hasNoTables() == false)
        try await storage.blobStore.delete(key: "k")
        #expect(try await storage.blobStore.exists(key: "k") == false)
        #expect(try await storage.hasNoTables() == false, "the blob table outlives its last value")
    }

    /// An empty audit batch and the audit reads hold nothing.
    @Test func emptyAuditBatchAndReadsDoNotMaterialize() async throws {
        let storage = makeInMemoryStorage()
        try await storage.auditLog.appendBatch([])
        #expect(try await storage.auditLog.count() == 0)
        #expect(try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10).isEmpty)
        #expect(try await storage.auditLog.eventsForRow(UUID()).isEmpty)
        #expect(try await storage.hasNoTables())
    }

    /// One non-empty audit append materializes the audit table.
    @Test func singleAuditAppendMaterializes() async throws {
        let storage = makeInMemoryStorage()
        try await storage.auditLog.append(auditEvent())
        #expect(try await storage.auditLog.count() == 1, "the append must have landed")
        #expect(try await storage.hasNoTables() == false)
    }

    /// A non-empty batch materializes the audit table. A block that appends a batch and
    /// then rolls back leaves no audit table behind.
    @Test func nonemptyAuditBatchMaterializesUntilRollback() async throws {
        let committed = makeInMemoryStorage()
        try await committed.auditLog.appendBatch([auditEvent(), auditEvent()])
        #expect(try await committed.auditLog.count() == 2)
        #expect(try await committed.hasNoTables() == false)

        let rolledBack = makeInMemoryStorage()
        await #expect(throws: RolledBack.self) {
            try await rolledBack.transaction { txn in
                try await txn.auditLog.appendBatch([auditEvent()])
                throw RolledBack()
            }
        }
        #expect(try await rolledBack.auditLog.count() == 0)
        #expect(try await rolledBack.hasNoTables(), "the rolled-back batch leaves no audit table")
    }

    /// A table materialized by a commit survives a later block that rolls back. The
    /// rolled-back write is gone, so the rollback did run.
    @Test func committedVirtualTablePresenceSurvivesLaterRollback() async throws {
        let blobs = makeInMemoryStorage()
        try await blobs.blobStore.put(key: "kept", bytes: Data([1]))
        await #expect(throws: RolledBack.self) {
            try await blobs.transaction { txn in
                try await txn.blobStore.put(key: "dropped", bytes: Data([2]))
                throw RolledBack()
            }
        }
        #expect(try await blobs.blobStore.exists(key: "dropped") == false, "the rollback must have run")
        #expect(try await blobs.hasNoTables() == false, "the committed blob table survives the rollback")

        let audit = makeInMemoryStorage()
        try await audit.auditLog.append(auditEvent())
        await #expect(throws: RolledBack.self) {
            try await audit.transaction { txn in
                try await txn.auditLog.append(auditEvent())
                throw RolledBack()
            }
        }
        #expect(try await audit.auditLog.count() == 1, "the rollback must have run")
        #expect(try await audit.hasNoTables() == false, "the committed audit table survives the rollback")
    }

    /// A row write the engine refuses materializes nothing, alone or inside a block that
    /// also writes a blob and an audit event. When the block fails, its whole write set
    /// rolls back.
    @Test func rejectedMutationDoesNotMaterialize() async throws {
        let storage = makeInMemoryStorage()
        let error = await storageErrorOf {
            _ = try await storage.rowStore.insert(table: "missing", values: [:])
        }
        #expect(error == StorageError.invalidQuery(detail: "insert: table missing not found"))
        #expect(try await storage.hasNoTables())

        let block = makeInMemoryStorage()
        let blockError = await storageErrorOf {
            try await block.transaction { txn in
                try await txn.blobStore.put(key: "k", bytes: Data([1]))
                try await txn.auditLog.append(auditEvent())
                _ = try await txn.rowStore.insert(table: "missing", values: [:])
            }
        }
        #expect(blockError == StorageError.invalidQuery(detail: "insert: table missing not found"))
        #expect(try await block.blobStore.exists(key: "k") == false)
        #expect(try await block.hasNoTables(), "the failed block's blob and audit writes roll back")
    }

    /// The fact writes nothing. A second call gives the same answer, and no ledger, blob
    /// or audit entry appears.
    @Test func factDoesNotWrite() async throws {
        let storage = makeInMemoryStorage()
        #expect(try await storage.hasNoTables())
        #expect(try await storage.hasNoTables(), "a second call must not materialize anything")
        #expect(try await storage.schemaLedgerVersion(for: "tx") == .absent)
        #expect(try await storage.blobStore.listKeys().isEmpty)
        #expect(try await storage.auditLog.count() == 0)
    }

    /// A conformer that does not implement the fact gets the protocol default, which
    /// fails loudly as featureGated("hasNoTables").
    @Test func defaultIsFeatureGated() async throws {
        let storage: any Storage = DefaultsOnlyStorage(wrapping: makeInMemoryStorage())
        let error = await storageErrorOf { _ = try await storage.hasNoTables() }
        #expect(error == StorageError.featureGated(feature: "hasNoTables"))
    }
}
