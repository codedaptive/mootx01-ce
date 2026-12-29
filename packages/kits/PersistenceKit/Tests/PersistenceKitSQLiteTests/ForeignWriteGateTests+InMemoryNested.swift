// ForeignWriteGateTests+InMemoryNested.swift
// ForeignWriteGateTests: InMemory dataset batches and nested levels, and nested owner transactions.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension ForeignWriteGateTests {

    // MARK: - InMemory dataset batches are transactions too

    /// `DatasetStore.appendRows` on InMemory snapshots the whole state and
    /// restores it if a row fails, so it is a transaction and takes the same
    /// ownership. A batch from another task during an open transaction waits
    /// for it to close before it takes its snapshot. A batch whose snapshot
    /// were taken inside A's window (A's row present) would, on its duplicate
    /// row, restore that mid-A snapshot after A rolled back, bringing A's
    /// rolled-back row back.
    @Test("InMemory: a failing dataset batch from another task never restores a mid-transaction snapshot")
    func inMemoryDatasetBatchWaits() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let datasets = try storage.datasetStore
        let datasetID = UUID()
        try await datasets.createDataset(id: datasetID,
            schema: DatasetSchema(columns: [.text("name")], primaryKeyColumn: "name"), indexes: [])
        let aID = UUID()
        let opened = Signal(), release = Signal(), batchDone = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        // The second row repeats the primary key, so the batch fails after
        // its first insert and restores its snapshot.
        let b = Task {
            defer { Task { await batchDone.fire() } }
            try await datasets.appendRows(id: datasetID, rows: [["name": .text("b1")], ["name": .text("b1")]])
        }
        await awaitWaitingWrites(storage, .inMemory, 1)
        let finishedInsideA = await batchDone.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        await #expect(throws: StorageError.self) { try await b.value }
        #expect(!finishedInsideA, "the dataset batch ran while A's transaction was open")
        #expect(try await val(storage, aID) == nil, "A's rolled-back row came back with the batch's restore")
        let rows = try await datasets.queryRows(id: datasetID, predicate: nil, orderBy: [],
                                                limit: nil, offset: nil, columns: nil)
        #expect(rows.isEmpty, "the failed batch must leave no rows")
    }

    // MARK: - InMemory nested transactions keep the outer notification buffer

    /// A nested owner transaction must neither drop nor flush the outer
    /// transaction's buffered notifications: observers learn of the outer
    /// writes only if the outer transaction commits.
    @Test("InMemory: an outer rollback after a nested commit notifies nothing")
    func inMemoryNestedCommitKeepsOuterBuffer() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let ids = (0..<4).map { _ in UUID() }
        await #expect(throws: InjectedFailure.self) {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(ids[0]), "val": .text("outer-1")])
                try await storage.transaction(isolation: .serializable) { nested in
                    _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(ids[1]), "val": .text("nested")])
                }
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(ids[2]), "val": .text("outer-2")])
                throw InjectedFailure()
            }
        }
        // A committed marker write: the first notification after the
        // rollback must be the marker itself.
        _ = try await storage.rowStore.insert(table: "items", values: row(ids[3], "marker"))
        var iterator = stream.makeAsyncIterator()
        let first = await iterator.next()
        #expect(first?.values?["val"] == .text("marker"),
                "observers saw a rolled-back write: \(String(describing: first?.values?["val"]))")
    }

    // MARK: - InMemory nested levels nest strictly

    /// Two child tasks of the owner inherit ownership. When one holds a
    /// nested level and the other opens a second one beside it, the second is
    /// refused: two concurrent levels would erase each other's writes on
    /// rollback (and their notification marks would cross). An admitted second
    /// sibling would have its row erased by the first sibling's rollback.
    @Test("InMemory: a nested transaction opened beside another open nested one is refused")
    func inMemorySiblingNestedLevelRefused() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let firstOpen = Signal(), secondDone = Signal()
        let ids = (0..<4).map { _ in UUID() }
        let outcome = try await storage.transaction(isolation: .serializable) { _ -> String in
            async let first: Void = storage.transaction(isolation: .serializable) { nested in
                for i in 0..<3 {
                    _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "val": .text("first-\(i)")])
                }
                await firstOpen.fire()
                await secondDone.wait()
                throw InjectedFailure()
            }
            await firstOpen.wait()
            var refused = false
            do {
                try await storage.transaction(isolation: .serializable) { nested in
                    _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(ids[0]), "val": .text("second")])
                }
            } catch StorageError.transactionConflict {
                refused = true
            }
            await secondDone.fire()
            do { try await first } catch is InjectedFailure {}
            return refused ? "refused" : "admitted"
        }
        #expect(outcome == "refused")
        #expect(try await val(storage, ids[0]) == nil)
    }

    /// An unstructured `Task {}` inherits ownership and can hold a nested
    /// level that outlives the level that admitted it. When that enclosing
    /// level rolls back first, the escaped level is orphaned: its own later
    /// rollback must not restore its snapshot (which still holds the
    /// enclosing level's rolled-back row) and must not touch the buffers (its
    /// mark lies beyond the buffer the parent's rollback truncated).
    @Test("InMemory: an escaped nested level that ends after its rolled-back parent touches nothing")
    func inMemoryEscapedLevelAfterParentRollback() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let escapedOpen = Signal(), parentDone = Signal()
        let parentRow = UUID(), escapedRow = UUID()
        let escaped = TaskBox()
        try await storage.transaction(isolation: .serializable) { _ in
            await #expect(throws: InjectedFailure.self) {
                try await storage.transaction(isolation: .serializable) { nested in
                    _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(parentRow), "val": .text("parent")])
                    await escaped.set(Task {
                        try await storage.transaction(isolation: .serializable) { inner in
                            _ = try await inner.rowStore.insert(table: "items", values: ["id": .uuid(escapedRow), "val": .text("escaped")])
                            await escapedOpen.fire()
                            await parentDone.wait()
                            throw InjectedFailure()
                        }
                    })
                    await escapedOpen.wait()
                    throw InjectedFailure()
                }
            }
            await parentDone.fire()
            await #expect(throws: InjectedFailure.self) { try await escaped.value() }
        }
        #expect(try await val(storage, parentRow) == nil, "the parent's rolled-back row came back")
        #expect(try await val(storage, escapedRow) == nil)
    }

    /// A level cannot commit while a level opened inside it (here by an
    /// escaped `Task {}`) is still open: the escaped level's later rollback
    /// would erase writes this level reported committed. The commit is
    /// refused and the level rolls back, orphaning the escaped level, whose
    /// later commit is refused too. The outer body's own later write and a
    /// fresh nested level are unaffected (no stale level is left).
    @Test("InMemory: a nested level cannot commit while an escaped level inside it is open")
    func inMemoryParentCommitRefusedWhileEscapedLevelOpen() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let escapedOpen = Signal(), parentDone = Signal()
        let parentRow = UUID(), escapedRow = UUID(), outerRow = UUID(), laterRow = UUID()
        let escaped = TaskBox()
        try await storage.transaction(isolation: .serializable) { outer in
            await #expect(throws: StorageError.self) {
                try await storage.transaction(isolation: .serializable) { nested in
                    await escaped.set(Task {
                        try await storage.transaction(isolation: .serializable) { inner in
                            _ = try await inner.rowStore.insert(table: "items", values: ["id": .uuid(escapedRow), "val": .text("escaped")])
                            await escapedOpen.fire()
                            await parentDone.wait()
                        }
                    })
                    await escapedOpen.wait()
                    _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(parentRow), "val": .text("parent")])
                }
            }
            _ = try await outer.rowStore.insert(table: "items", values: ["id": .uuid(outerRow), "val": .text("outer")])
            await parentDone.fire()
            await #expect(throws: StorageError.self) { try await escaped.value() }
            try await storage.transaction(isolation: .serializable) { later in
                _ = try await later.rowStore.insert(table: "items", values: ["id": .uuid(laterRow), "val": .text("later")])
            }
        }
        #expect(try await val(storage, parentRow) == nil, "a refused commit must roll its level back")
        #expect(try await val(storage, escapedRow) == nil)
        #expect(try await val(storage, outerRow) == "outer")
        #expect(try await val(storage, laterRow) == "later")
    }

    /// The outermost commit settles its levels before it awaits observers.
    /// An escaped level still open when the outermost body returns makes the
    /// commit refused (rolled back, `transactionConflict`), and observers see
    /// nothing. (The refusal is decided before the commit's first await, so
    /// no escaped level is ever live while observers are notified.)
    @Test("InMemory: the outermost commit is refused while an escaped nested level is open")
    func inMemoryOutermostCommitRefusedWhileEscapedLevelOpen() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let escapedOpen = Signal(), outerDone = Signal()
        let escaped = TaskBox()
        await #expect(throws: StorageError.self) {
            try await storage.transaction(isolation: .serializable) { txn in
                await escaped.set(Task {
                    try await storage.transaction(isolation: .serializable) { inner in
                        _ = try await inner.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "val": .text("E")])
                        await escapedOpen.fire()
                        await outerDone.wait()
                        throw InjectedFailure()
                    }
                })
                await escapedOpen.wait()
                for i in 0..<100 {
                    _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "val": .text("o\(i)")])
                }
            }
        }
        await outerDone.fire()
        await #expect(throws: InjectedFailure.self) { try await escaped.value() }
        let rows = try await storage.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.isEmpty, "a refused outermost commit must leave nothing")
        _ = try await storage.rowStore.insert(table: "items", values: row(UUID(), "marker"))
        var iterator = stream.makeAsyncIterator()
        #expect(await iterator.next()?.values?["val"] == .text("marker"), "observers saw a rolled-back write")
    }

    // MARK: - Nested owner transactions keep today's semantics

    /// InMemory: a transaction opened by the owner inside its own body runs
    /// nested inside it.
    @Test("InMemory: a nested owner transaction still runs inside the outer one")
    func inMemoryNestedOwnerTransactionRuns() async throws {
        let (storage, _) = try await makeStorage(.inMemory)
        let outer = UUID(), inner = UUID()
        try await storage.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(outer), "val": .text("outer")])
            try await storage.transaction(isolation: .serializable) { nested in
                _ = try await nested.rowStore.insert(table: "items", values: ["id": .uuid(inner), "val": .text("inner")])
            }
        }
        #expect(try await val(storage, outer) == "outer")
        #expect(try await val(storage, inner) == "inner")
    }

    /// SQLite: a nested owner transaction waits for its own outer transaction
    /// and fails with `transactionConflict` after the 60 s bound, as before
    /// the gate. This case takes 60 s by design.
    @Test("SQLite: a nested owner transaction still fails with transactionConflict")
    func sqliteNestedOwnerTransactionConflicts() async throws {
        let (storage, _) = try await makeStorage(.sqlite)
        let conflicted = Signal()
        try await storage.transaction(isolation: .serializable) { _ in
            do {
                try await storage.transaction(isolation: .serializable) { _ in }
            } catch StorageError.transactionConflict {
                await conflicted.fire()
            }
        }
        #expect(await conflicted.isFired, "a nested owner transaction must fail with transactionConflict")
    }
}
