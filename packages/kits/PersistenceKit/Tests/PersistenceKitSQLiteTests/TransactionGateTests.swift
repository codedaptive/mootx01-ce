// TransactionGateTests.swift
//
// The SQLite transaction gate: callers queue first-in first-out behind the
// open transaction with no time limit, a block that re-enters its own backend
// fails at once, a cancelled waiter leaves the queue, and the timing seam
// reports wait and hold per transaction.
//
// Ordering is decided by latches that a test opens and by the gate's queue
// depth (`gateWaiterCount`), never by how long a sleep happened to last. A
// queue that never forms fails the test through `awaitWaiters`; it does not
// hang it. One sleep remains, in `observerReportsWaitAndHold`, and it only
// lengthens a wait that the assertions bound from below.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite transaction gate", .timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct TransactionGateTests {

    private func makeStorage() async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("gate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: SchemaDeclaration(kitID: "GateTest", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("tag")], primaryKey: ["id"])]))
        return storage
    }

    private func insert(_ storage: SQLiteStorage, _ tag: String) async throws {
        try await storage.transaction { txn in
            _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "tag": .text(tag)])
        }
    }

    /// Run a transaction that inserts one row, signals `entered`, and then
    /// holds the gate until `release` opens.
    private func hold(_ storage: SQLiteStorage, _ tag: String, release: Latch, entered: Latch) async throws {
        do {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "tag": .text(tag)])
                await entered.open()
                await release.wait()
            }
        } catch {
            await entered.open()
            throw error
        }
    }

    /// Wait until `n` callers are parked on the gate. The deadline is a safety
    /// net: a queue that never forms records an Issue and returns, so a defect
    /// fails the test rather than hanging it.
    private func awaitWaiters(_ storage: SQLiteStorage, _ n: Int) async {
        let deadline = ContinuousClock.now + .seconds(10)
        while await storage.gateWaiterCount() != n {
            if ContinuousClock.now > deadline {
                Issue.record("gate queue did not reach \(n) waiter(s) within 10 s")
                return
            }
            await Task.yield()
        }
    }

    /// A block that re-enters `transaction` on its own storage fails at once
    /// with `transactionConflict`, not after a wait, and the outer transaction
    /// is rolled back.
    @Test func realNestedTransactionFailsLoudlyAtOnce() async throws {
        let storage = try await makeStorage()
        let started = ContinuousClock.now
        await #expect(throws: StorageError.self) {
            try await storage.transaction { _ in try await self.insert(storage, "inner") }
        }
        // Queue depth after rollback cannot distinguish refusal from a timed-out
        // parked opener. This watchdog catches waiting out a 60 s conflict timeout.
        #expect(ContinuousClock.now - started < .seconds(30), "nesting must be recognised without waiting out a 60 s conflict timeout")
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)
        // The gate is free afterwards.
        try await insert(storage, "after")
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 1)
    }

    /// The nested error names the conflict so the caller can tell it from contention.
    @Test func nestedErrorIsATransactionConflict() async throws {
        let storage = try await makeStorage()
        do {
            try await storage.transaction { _ in try await self.insert(storage, "inner") }
            Issue.record("nested transaction must throw")
        } catch let StorageError.transactionConflict(detail) {
            #expect(detail.contains("nested"))
        }
    }

    /// A task spawned inside a block that finishes after the block closed is
    /// an ordinary caller, not a nested one. The task is released only after
    /// `transaction` has returned, so it reaches the gate with the block that
    /// spawned it already closed.
    @Test func taskOutlivingItsTransactionIsNotNested() async throws {
        let storage = try await makeStorage()
        let late = LateTask()
        let released = Latch()
        try await storage.transaction { _ in
            await late.set(Task {
                await released.wait()
                try await self.insert(storage, "late")
            })
        }
        await released.open()
        try await #require(await late.task).value
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 1)
    }

    /// Waiters run in arrival order, and a waiter behind a long holder is not refused.
    /// Each waiter is started only once the queue holds the ones before it, so
    /// arrival order is queue order by construction.
    @Test func waitersRunInArrivalOrderBehindALongHolder() async throws {
        let storage = try await makeStorage()
        let order = Order()
        let release = Latch()
        let entered = Latch()
        let holder = Task { try await self.hold(storage, "holder", release: release, entered: entered) }
        await entered.wait()
        var waiters: [Task<Void, Error>] = []
        for index in 0..<5 {
            waiters.append(Task {
                try await storage.transaction { txn in
                    await order.append(index)
                    _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(UUID()), "tag": .text("w\(index)")])
                }
            })
            await awaitWaiters(storage, index + 1)
        }
        await release.open()
        try await holder.value
        for waiter in waiters { try await waiter.value }
        #expect(await order.values == [0, 1, 2, 3, 4])
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 6)
    }

    /// A waiter cancelled while queued leaves the queue while the holder still
    /// holds the gate, and the waiter behind it is not blocked by it.
    ///
    /// The CancellationError check runs after the latch opens, not before it.
    /// If cancellation failed to remove the waiter, `cancelled.value` would not
    /// return until the holder released, so checking it earlier would hang the
    /// test on exactly the defect it is meant to catch. The queue-depth check
    /// above it is the proof that the waiter left while the holder held.
    @Test func cancelledWaiterLeavesTheQueue() async throws {
        let storage = try await makeStorage()
        let release = Latch()
        let entered = Latch()
        let holder = Task { try await self.hold(storage, "holder", release: release, entered: entered) }
        await entered.wait()
        let cancelled = Task { try await self.insert(storage, "cancelled") }
        await awaitWaiters(storage, 1)
        let survivor = Task { try await self.insert(storage, "survivor") }
        await awaitWaiters(storage, 2)
        cancelled.cancel()
        await awaitWaiters(storage, 1)
        await release.open()
        await #expect(throws: CancellationError.self) { try await cancelled.value }
        try await holder.value
        try await survivor.value
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 2)
    }

    /// The timing seam reports, once per finished transaction, how long it
    /// waited for the gate and how long it held it.
    @Test func observerReportsWaitAndHold() async throws {
        let storage = try await makeStorage()
        let (reportStream, sink) = AsyncStream<(waited: Duration, held: Duration)>.makeStream(bufferingPolicy: .unbounded)
        await storage.setTransactionObserver { waited, held in sink.yield((waited: waited, held: held)) }
        let release = Latch()
        let entered = Latch()
        let first = Task { try await self.hold(storage, "a", release: release, entered: entered) }
        await entered.wait()
        let tInside = ContinuousClock.now
        let second = Task { try await self.insert(storage, "b") }
        await awaitWaiters(storage, 1)
        let tQueued = ContinuousClock.now
        // This sleep is kept on purpose and cannot make the assertions fail.
        // It only widens the wait the holder imposes on `second`, and both
        // assertions are lower bounds, so a longer gap can only satisfy them.
        // A sleep guarantees at least its duration, which is all they need.
        try await Task.sleep(for: .milliseconds(50))
        let tRelease = ContinuousClock.now
        await release.open()
        try await first.value
        try await second.value
        sink.finish()
        var reports: [(waited: Duration, held: Duration)] = []
        for await report in reportStream { reports.append(report) }
        try #require(reports.count == 2, "one report per finished transaction")
        // Both bounds hold on every run, with no timing margin. The holder's
        // observer fires after its block returns, and the block returns only
        // after `release` opens, so its hold ends after `tRelease`. The block
        // started after `heldFrom` was taken, so `heldFrom` is before
        // `tInside`. Hence held >= tRelease - tInside. The second transaction
        // is handed the gate only after the holder's observer fires, so its
        // `heldFrom` is after `tRelease`. It entered before `tQueued`, since
        // `awaitWaiters` saw it parked. Hence waited >= tRelease - tQueued.
        #expect(reports[0].held >= tRelease - tInside)
        #expect(reports[1].waited >= tRelease - tQueued)
    }
}

/// A one-shot gate. `wait()` parks until `open()` runs; a `wait()` that starts
/// after `open()` returns at once. Each wait fails after 30 s, leaving the 10 s
/// queue deadline time to report a missing waiter before a holder is released.
private actor Latch {
    private var isOpen = false
    private var parked: [UUID: (continuation: CheckedContinuation<Void, Never>, deadline: Task<Void, Never>)] = [:]
    func wait() async {
        if isOpen { return }
        let id = UUID()
        await withCheckedContinuation { continuation in
            let deadline = Task {
                do { try await Task.sleep(for: .seconds(30)) }
                catch { return }
                expire(id)
            }
            parked[id] = (continuation, deadline)
        }
    }
    func open() {
        isOpen = true
        let waiting = parked
        parked.removeAll()
        for waiter in waiting.values {
            waiter.deadline.cancel()
            waiter.continuation.resume()
        }
    }
    private func expire(_ id: UUID) {
        // Removal is actor-isolated with open(), so only one path can resume a waiter.
        guard let waiter = parked.removeValue(forKey: id) else { return }
        Issue.record("Latch.wait() timed out after 30 s without open()")
        waiter.continuation.resume()
    }
}
private actor LateTask {
    var task: Task<Void, Error>?
    func set(_ task: Task<Void, Error>) { self.task = task }
}
private actor Order {
    var values: [Int] = []
    func append(_ value: Int) { values.append(value) }
}
