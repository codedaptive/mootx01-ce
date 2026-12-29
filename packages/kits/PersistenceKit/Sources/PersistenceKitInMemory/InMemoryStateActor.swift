// InMemoryStateActor.swift
//
// The actor holding the in-memory state: its stored state. Its operations are
// in the `InMemoryStateActor+<Topic>.swift` extensions.

import Foundation
import PersistenceKit
import SubstrateTypes

actor InMemoryStateActor {
    var state: InMemoryState
    let observerRegistry: ObserverRegistry?

    /// Test seam: the number of rows `queryRows`, `countRows`, `updateRows` and
    /// `deleteRows` have run their predicate on, plus the rows `upsertRow` has
    /// run its conflict check on, summed over every call. A nil predicate runs
    /// on no row and adds nothing. It lives outside `InMemoryState`, and a
    /// rollback restores only `state`, so the count keeps the rows a rolled-back
    /// write visited.
    var rowsEvaluated: Int = 0

    // MARK: - Notification buffering
    //
    // During a transaction, row and blob notifications are buffered here rather
    // than delivered immediately. On commit they are flushed to observers in
    // order; on rollback they are discarded with the state snapshot. This
    // ensures observers never see phantom notifications for writes that were
    // rolled back (e.g. a failing InMemoryStorage.transaction block).

    /// True while a transaction's block is executing; writes buffer notifications.
    var isBufferingNotifications: Bool = false
    /// Row change notifications accumulated during the current transaction.
    var pendingRowNotifications: [TableChange] = []
    /// Blob change notifications accumulated during the current transaction.
    var pendingBlobNotifications: [BlobChange] = []

    init(initial: InMemoryState = InMemoryState(), observerRegistry: ObserverRegistry? = nil) {
        self.state = initial
        self.observerRegistry = observerRegistry
    }

    // MARK: - Transaction owner and foreign-write gate
    //
    // One transaction owns the state at a time. Writes from the owner's task
    // (its block, child tasks, actor hops: `TransactionOwnership.owned`) run
    // at once. Everything else (another task's transaction or plain write)
    // queues FIFO while a transaction is open and is admitted after it
    // closes, in arrival order. A transaction opens only once no plain write
    // from another task is in flight, so a write's trailing awaited
    // notifications are never buffered into (or discarded with) a
    // transaction that started after the write. Admission is the first step
    // of every writer, in the same actor segment as its state mutation, so
    // nothing can open between the check and the mutation. Waiting has no
    // timeout.

    enum Waiter {
        case write(CheckedContinuation<Void, Never>)
        case open(UUID, CheckedContinuation<Void, Never>)
    }
    /// Id of the open transaction, nil when none is open.
    var transactionOwner: UUID?
    /// Writes and transactions waiting for admission, in arrival order.
    var waiters: [Waiter] = []
    /// Admitted plain writes (not the owner's) that have not finished.
    var writesInFlight = 0
    /// A waiting write was admitted and has not resumed yet. Holds back every
    /// later arrival so the admitted write mutates first.
    var admittedWritePending = false

    /// Ids of the open transaction levels, outermost first. A nested level
    /// may only open inside the innermost one, and only the innermost level
    /// may commit (see `withInMemoryTransaction`). A level that ends with
    /// levels open above it rolls back and orphans them. So a live level's
    /// event marks are always within the buffer: marks rise bottom to top,
    /// and only a level at or below a mark ever truncates the buffer.
    var openLevels: [UUID] = []
    /// Levels whose enclosing level rolled back or closed while they were
    /// still open (escaped `Task {}` levels). Their end touches nothing.
    var orphanedLevels: Set<UUID> = []

    /// Reports, once per `TransactionOwnership.stallReportInterval`, that
    /// callers are still held behind the open transaction. Cancelled when the
    /// transaction closes. Logs only: it never lets anything in.
    var stallReport: Task<Void, Never>?

    // Monotone rollback counter. Incremented by `rollbackLevel` each time a
    // transaction level rolls back (nested levels included): its body threw,
    // or its commit was refused. It is reported as the
    // transactionRollbackCount field in StorageStats for callers that want to
    // track error rates.
    var rollbackStats: Int64 = 0
}
