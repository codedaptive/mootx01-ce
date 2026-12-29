// ForeignWriteGateTests.swift
//
// STORAGE-TX-WRITE-GATE: a write from another task never joins an open
// `Storage.transaction`. While task A's transaction is open, task B's row,
// audit and blob writes through the shared storage wait for A to commit or
// roll back and then run on their own, in arrival order. A's own task (and
// its child tasks and actor hops) still writes inside A's transaction through
// any handle, the shared `storage.rowStore` included.
//
// Every case runs on both backends that share one state across tasks: SQLite
// (one connection) and InMemory (one state actor whose rollback restores a
// whole-state snapshot). Postgres runs each transaction on its own pooled
// connection, so a foreign write there is already a separate transaction.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

// A broken gate hangs rather than fails; the time limit turns a hang
// into a failure. The slowest case (the 60 s nested pin) fits well inside it.
@Suite("ForeignWriteGateTests", .timeLimit(.minutes(3)), .persistenceScratchDirectory)
struct ForeignWriteGateTests {

    // MARK: - A rolls back: B's writes survive, A's do not

    /// B's writes reach the shared state while A's transaction is open. They
    /// must not run inside it (and vanish with A's rollback): they wait for
    /// the rollback and then commit on their own.
    @Test("a foreign row, audit and blob write during a rolled-back transaction survives",
          arguments: GateBackend.allCases)
    func foreignWritesSurviveRollback(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let aID = UUID(), bID = UUID(), syncID = UUID()
        let opened = Signal(), release = Signal(), foreignDone = Signal()
        let event = auditEvent()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let b = Task {
            // The sync-apply writer (federation inbound) is a write too. It
            // goes first, so it reaches the gate while A is open.
            _ = try await storage.rowStore.insertSync(table: "items", values: row(syncID, "sync"))
            _ = try await storage.rowStore.insert(table: "items", values: row(bID, "b"))
            try await storage.auditLog.append(event)
            try await storage.blobStore.put(key: "foreign-blob", bytes: Data([0xB]))
            await foreignDone.fire()
        }
        // A queued write cannot finish until the holder is released.
        await awaitWaitingWrites(storage, backend, 1)
        let finishedInsideA = await foreignDone.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await b.value
        #expect(!finishedInsideA, "foreign writes completed while A's transaction was open: they joined it")
        #expect(try await val(storage, aID) == nil, "A rolled back: its row must be absent")
        #expect(try await val(storage, bID) == "b", "B's row must survive A's rollback")
        #expect(try await val(storage, syncID) == "sync", "B's insertSync must survive A's rollback")
        #expect(try await storage.auditLog.eventsForRow(event.rowId).count == 1, "B's audit event must survive")
        #expect(try await storage.blobStore.exists(key: "foreign-blob"), "B's blob must survive")
    }

    // MARK: - A commits: B's writes commit separately, after A

    @Test("a foreign write during a committing transaction runs after the commit",
          arguments: GateBackend.allCases)
    func foreignWriteRunsAfterCommit(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let aID = UUID(), bID = UUID()
        let opened = Signal(), release = Signal(), foreignDone = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: false)
        await opened.wait()
        let b = Task {
            // Same key A wrote: B's upsert must land after A's commit.
            _ = try await storage.rowStore.upsert(table: "items", values: row(aID, "b-after-a"),
                                                  conflictColumns: ["id"])
            _ = try await storage.rowStore.insert(table: "items", values: row(bID, "b"))
            await foreignDone.fire()
        }
        await awaitWaitingWrites(storage, backend, 1)
        let finishedInsideA = await foreignDone.isFired
        await release.fire()
        try await a.value
        try await b.value
        #expect(!finishedInsideA, "foreign writes completed while A's transaction was open: they joined it")
        #expect(try await val(storage, aID) == "b-after-a", "B's upsert must run after A's commit")
        #expect(try await val(storage, bID) == "b")
    }

    // MARK: - Waiting writes run in arrival order

    @Test("foreign writes that waited run in arrival order", arguments: GateBackend.allCases)
    func waitingWritesRunInArrivalOrder(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let aID = UUID(), key = UUID()
        let opened = Signal(), release = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let first = Task {
            _ = try await storage.rowStore.upsert(table: "items", values: row(key, "first"), conflictColumns: ["id"])
        }
        // Start each writer only after every earlier writer is parked.
        await awaitWaitingWrites(storage, backend, 1)
        let second = Task {
            _ = try await storage.rowStore.upsert(table: "items", values: row(key, "second"), conflictColumns: ["id"])
        }
        await awaitWaitingWrites(storage, backend, 2)
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await first.value
        try await second.value
        #expect(try await val(storage, key) == "second", "the later arrival must run last")
    }

    // MARK: - The owner still writes inside its own transaction

    /// The owner's task reaches the storage through the shared handle, a child
    /// task and an actor hop. All three join the transaction (they roll back
    /// with it) and none waits on the gate, which would deadlock.
    @Test("the owner's writes through any handle join its transaction without waiting",
          arguments: GateBackend.allCases)
    func ownerWritesJoinWithoutDeadlock(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let ids = (0..<4).map { _ in UUID() }
        let hop = HopWriter()
        await #expect(throws: InjectedFailure.self) {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(ids[0]), "val": .text("txn")])
                _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(ids[1]), "val": .text("shared")])
                async let child = storage.rowStore.insert(table: "items", values: ["id": .uuid(ids[2]), "val": .text("child")])
                _ = try await child
                try await hop.insert(storage, id: ids[3], val: "hop")
                throw InjectedFailure()
            }
        }
        for id in ids {
            #expect(try await val(storage, id) == nil, "an owner write must roll back with its transaction")
        }
        // The same paths commit with the transaction when it succeeds.
        try await storage.transaction(isolation: .serializable) { _ in
            try await hop.insert(storage, id: ids[0], val: "hop-commit")
        }
        #expect(try await val(storage, ids[0]) == "hop-commit")
    }

    // MARK: - A foreign transaction waits for the open one

    @Test("a foreign transaction does not start its body until the open one ends",
          arguments: GateBackend.allCases)
    func foreignTransactionWaits(_ backend: GateBackend) async throws {
        let (storage, _) = try await makeStorage(backend)
        let aID = UUID(), bID = UUID()
        let opened = Signal(), release = Signal(), bStarted = Signal()
        let a = heldTransaction(storage, aID: aID, opened: opened, release: release, fail: true)
        await opened.wait()
        let b = Task {
            try await storage.transaction(isolation: .serializable) { txn in
                await bStarted.fire()
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(bID), "val": .text("b")])
            }
        }
        await awaitWaitingWrites(storage, backend, 1, transaction: true)
        let startedInsideA = await bStarted.isFired
        await release.fire()
        await #expect(throws: InjectedFailure.self) { try await a.value }
        try await b.value
        #expect(!startedInsideA, "B's transaction body ran while A's transaction was open")
        #expect(try await val(storage, aID) == nil)
        #expect(try await val(storage, bID) == "b")
    }
}
