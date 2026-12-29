// TransactionEndedTests.swift
//
// The autocommit check (PERSISTENCEKIT_SPEC B-2c). After a full disk or an I/O
// error SQLite can roll the whole open transaction back by itself while the
// block is still running. The backend then fails the block with
// `transactionEnded`: no write after the error and no COMMIT reaches the
// database, even when the block catches the error and carries on.
//
// The test-only fault seam (`SQLiteBackend.injectDiskFull(atWrite:)`) fails a
// chosen write as SQLite does on a full disk: it rolls the transaction back and
// returns SQLITE_FULL.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

/// The errors the block caught, recorded across the @Sendable block.
private actor SeenErrors {
    private(set) var failing: (any Error)?
    private(set) var later: (any Error)?
    func set(failing error: any Error) { failing = error }
    func set(later error: any Error) { later = error }
}

@Suite("TransactionEndedTests", .timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct TransactionEndedTests {

    private static let schema = SchemaDeclaration(
        kitID: "TransactionEnded",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    private func makeStorage() async throws -> SQLiteStorage {
        let dir = try PersistenceScratchDirectory.directory("tx-ended")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("t.sqlite"), busyTimeout: 5)))
        try await storage.open(schema: Self.schema)
        return storage
    }

    private func insert(_ rows: any RowStore, _ id: UUID) async throws {
        _ = try await rows.insert(table: "items", values: ["id": .uuid(id), "val": .text("v")])
    }

    private func count(_ storage: SQLiteStorage) async throws -> Int {
        try await storage.rowStore.count(table: "items", where: nil)
    }

    private func isEnded(_ error: any Error) -> Bool {
        if case StorageError.transactionEnded = error { return true }
        return false
    }

    /// A disk-full error mid-block ends the transaction. The block catches it
    /// and writes again: that write is refused, and the block fails. Nothing
    /// the block wrote, before or after the error, is in the database.
    @Test func diskFullMidBlockFailsTheBlockAndCommitsNothingAfterIt() async throws {
        let storage = try await makeStorage()
        let first = UUID(), failing = UUID(), later = UUID()
        let seen = SeenErrors()
        do {
            try await storage.transaction { txn in
                try await insert(txn.rowStore, first)
                await storage.backend.injectDiskFull(atWrite: 1)
                do { try await insert(txn.rowStore, failing) } catch { await seen.set(failing: error) }
                // A block that carries on after the error: without the check,
                // this insert would run outside any transaction and commit alone.
                do { try await insert(txn.rowStore, later) } catch { await seen.set(later: error) }
            }
            Issue.record("the block must fail once its transaction has ended")
        } catch {
            #expect(isEnded(error), "the block fails with transactionEnded, got \(error)")
        }
        #expect(await seen.failing.map(isEnded) == true, "the failed write reports transactionEnded")
        #expect(await seen.later.map(isEnded) == true, "a write after the error is refused")
        #expect(try await count(storage) == 0, "nothing before or after the error is committed")
        // The storage is usable afterwards: a plain write commits.
        try await insert(storage.rowStore, UUID())
        #expect(try await count(storage) == 1)
    }

    /// A block that swallows the error and returns normally still fails at
    /// the COMMIT check; its earlier write is not committed.
    @Test func swallowedDiskFullFailsAtCommit() async throws {
        let storage = try await makeStorage()
        let first = UUID()
        await #expect {
            try await storage.transaction { txn in
                try await insert(txn.rowStore, first)
                await storage.backend.injectDiskFull(atWrite: 1)
                _ = try? await insert(txn.rowStore, UUID())
            }
        } throws: { error in
            isEnded(error)
        }
        #expect(try await count(storage) == 0)
    }

    /// The pre-read of an upsert fails as a full disk does and the upsert
    /// propagates that error. SQLite has rolled the transaction back, so the
    /// write gate maps the failure to transactionEnded and nothing commits.
    @Test func upsertPreReadFailureRefusesTheWriteAfterTransactionEnds() async throws {
        let storage = try await makeStorage()
        let upserted = UUID()
        await #expect {
            try await storage.transaction { txn in
                try await insert(txn.rowStore, UUID())
                await storage.backend.injectDiskFullAtNextPreRead()
                _ = try await txn.rowStore.upsert(table: "items",
                    values: ["id": .uuid(upserted), "val": .text("u")], conflictColumns: ["id"])
            }
        } throws: { error in
            isEnded(error)
        }
        #expect(try await count(storage) == 0, "neither the earlier insert nor the upsert is committed")
    }

    /// An update's changed-columns pre-read fails as a full disk does. The
    /// write gate maps the thrown failure to transactionEnded when SQLite has
    /// rolled the transaction back, and no UPDATE commits on its own.
    @Test func updatePreReadFailureRefusesTheUpdateAfterTransactionEnds() async throws {
        let storage = try await makeStorage()
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("a")])
        // An update subscriber keeps the update on the path that pre-reads.
        let updates = storage.observer.observe(table: "items", events: [.update])
        await #expect {
            try await storage.transaction { txn in
                await storage.backend.injectDiskFullAtNextPreRead()
                _ = try await txn.rowStore.update(table: "items", values: ["val": .text("b")],
                    where: .eq(Column(table: "items", name: "id"), .uuid(id)))
            }
        } throws: { error in
            isEnded(error)
        }
        let rows = try await storage.rowStore.query(table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id)), orderBy: [], limit: 1, offset: nil)
        #expect(rows.first?["val"] == .text("a"), "the update must not commit on its own")
        withExtendedLifetime(updates) {}
    }

    /// A full disk at the owner's nested dataset batch (a SAVEPOINT level of
    /// the block): the batch fails, and the block cannot commit its earlier
    /// write whether or not it catches the batch's error. A guard
    /// for the nested path.
    @Test func diskFullAtANestedBatchFailsTheBlock() async throws {
        let storage = try await makeStorage()
        let datasets = storage.datasetStore
        let datasetID = UUID()
        try await datasets.createDataset(id: datasetID,
            schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
        await #expect {
            try await storage.transaction { txn in
                try await insert(txn.rowStore, UUID())
                await storage.backend.injectDiskFull(atWrite: 1)
                _ = try? await datasets.appendRows(id: datasetID, rows: [["name": .text("a")]])
            }
        } throws: { error in
            isEnded(error)
        }
        #expect(try await count(storage) == 0)
        #expect(try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [], limit: nil,
                                             offset: nil, columns: nil).isEmpty)
    }

    /// Outside a transaction the seam fails one autocommit write with the
    /// full-disk error; nothing is marked ended and the next write commits.
    @Test func diskFullOutsideABlockFailsOnlyThatWrite() async throws {
        let storage = try await makeStorage()
        await storage.backend.injectDiskFull(atWrite: 1)
        await #expect {
            try await insert(storage.rowStore, UUID())
        } throws: { error in
            if case StorageError.backendError(let underlying) = error { return underlying.contains("SQLITE_FULL") }
            return false
        }
        try await insert(storage.rowStore, UUID())
        #expect(try await count(storage) == 1)
    }
}
