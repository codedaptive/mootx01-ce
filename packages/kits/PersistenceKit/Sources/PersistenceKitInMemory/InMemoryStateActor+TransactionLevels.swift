// InMemoryStateActor+TransactionLevels.swift
//
// Transaction levels on the state actor: begin, commit, deliver, roll back.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    /// Take a rolled-back level `id` off the stack, orphaning the levels
    /// above it (their writes went with this level's restore).
    private func endRolledBackLevel(_ id: UUID) {
        guard let index = openLevels.firstIndex(of: id) else { return }
        orphanedLevels.formUnion(openLevels[(index + 1)...])
        openLevels.removeSubrange(index...)
    }

    /// Begin one transaction level: start buffering for the outermost level,
    /// and record where this level starts. Refuses a nested level whose task
    /// is not inside the innermost open level (a sibling child task of the
    /// owner while another nested level is open).
    func beginLevel(id: UUID, outermost: Bool) throws -> InMemoryTransactionLevel {
        if outermost {
            openLevels = [id]
            beginNotificationBuffering()
        } else {
            guard let innermost = openLevels.last, TransactionOwnership.owned.contains(innermost) else {
                throw StorageError.transactionConflict(
                    detail: "a nested in-memory transaction was opened beside another open nested transaction")
            }
            openLevels.append(id)
        }
        return InMemoryTransactionLevel(id: id, snapshot: state, outermost: outermost,
            rowEventMark: pendingRowNotifications.count, blobEventMark: pendingBlobNotifications.count)
    }

    /// Commit one level, in one synchronous step.
    ///
    /// - Orphaned level: refused. Its writes before orphaning went with its
    ///   enclosing level; writes after it may have committed with the outer.
    /// - A level opened inside this one is still open: this level rolls back
    ///   (orphaning it; for the outermost level this also closes the
    ///   transaction) and the commit is refused.
    /// - Nested level: leaves the stack; its events stay buffered for the
    ///   outer levels.
    /// - Outermost level: the stack closes (so no nested level can open while
    ///   observers are notified) and the buffered events are returned for
    ///   delivery after this step.
    func commitLevel(_ level: InMemoryTransactionLevel) throws -> CommittedNotifications {
        if orphanedLevels.remove(level.id) != nil {
            throw StorageError.transactionConflict(detail: """
                the transaction enclosing this nested in-memory transaction ended before it: \
                its writes made before then went with that transaction, and writes made after \
                it may have committed with the outer transaction
                """)
        }
        guard openLevels.last == level.id else {
            rollbackLevel(level)
            throw StorageError.transactionConflict(
                detail: "an in-memory transaction cannot commit while a nested transaction opened inside it is still open; it was rolled back")
        }
        openLevels.removeLast()
        guard level.outermost else { return CommittedNotifications() }
        let committed = CommittedNotifications(rows: pendingRowNotifications, blobs: pendingBlobNotifications)
        isBufferingNotifications = false
        pendingRowNotifications.removeAll()
        pendingBlobNotifications.removeAll()
        return committed
    }

    /// Deliver an outermost commit's notifications to observers, in order.
    func deliver(_ committed: CommittedNotifications) async {
        guard let registry = observerRegistry else { return }
        for change in committed.rows { await registry.notify(change) }
        for change in committed.blobs { await registry.notifyBlob(change) }
    }

    /// Roll one level back: restore its snapshot and discard the events it
    /// buffered. A nested level leaves the outer levels' events buffered. The
    /// outermost level also stops buffering and CLOSES the transaction
    /// (owner cleared, levels above orphaned, next waiter admitted); callers
    /// must not close it again.
    func rollbackLevel(_ level: InMemoryTransactionLevel) {
        // An orphaned level's writes are already gone; restoring its snapshot
        // now would bring back writes its enclosing level rolled back.
        if orphanedLevels.remove(level.id) != nil { return }
        if level.outermost {
            rollback(to: level.snapshot)
            // Close in the same step (this also orphans any levels still open
            // above): no write from the owner's task family can land between
            // the restore and the close, where it would persist unbuffered
            // while the transaction still looked open.
            closeTransaction()
            return
        }
        endRolledBackLevel(level.id)
        state = level.snapshot
        rollbackStats += 1
        // In range by the stack invariant (see `openLevels`): this level is
        // live, so nothing below its mark has truncated the buffer.
        pendingRowNotifications.removeSubrange(level.rowEventMark...)
        pendingBlobNotifications.removeSubrange(level.blobEventMark...)
    }

    /// Begin buffering notifications for the duration of a transaction.
    /// Called by `beginLevel` for the outermost level, before its body runs.
    private func beginNotificationBuffering() {
        isBufferingNotifications = true
        pendingRowNotifications.removeAll()
        pendingBlobNotifications.removeAll()
    }

    /// Restore the pre-transaction snapshot and record the rollback.
    ///
    /// Called by `rollbackLevel` for the outermost level, when its body threw
    /// or its commit was refused: the body mutated the live state in place, so
    /// a rollback must revert the
    /// whole state to its pre-transaction snapshot. Restoring the whole snapshot
    /// (rather than only the body's mutations) is
    /// safe only because no other task writes while the transaction is open.
    ///
    /// Also discards all buffered notifications from the rolled-back
    /// transaction: observers must never see phantom changes for writes that
    /// were rolled back.
    private func rollback(to snapshot: InMemoryState) {
        state = snapshot
        rollbackStats += 1
        // Discard buffered notifications — the writes they describe were rolled back.
        isBufferingNotifications = false
        pendingRowNotifications.removeAll()
        pendingBlobNotifications.removeAll()
    }
}
