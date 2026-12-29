// withInMemoryTransaction.swift
//
// One InMemory transaction: the unit `InMemoryStorage.transaction` and
// `InMemoryDatasetStore.appendRows` share.

import Foundation
import PersistenceKit
import SubstrateTypes

/// Run `body` as one transaction on `stateActor`'s live state: the unit both
/// `InMemoryStorage.transaction` and `InMemoryDatasetStore.appendRows` use.
///
/// The body mutates live state; on a throw the state is restored from a
/// snapshot taken when this level began. Because that restore replaces the
/// whole state, nothing from another task may write while the body runs.
/// The transaction first becomes the state actor's
/// owner (waiting, FIFO, for another task's open transaction and its in-flight
/// writes), then runs the body with its id on `TransactionOwnership.owned`.
/// Other tasks' plain writes and transactions wait until it closes and then
/// run in arrival order, so they are never rolled back with it, and bare
/// concurrent inserts are never lost.
///
/// Notifications are buffered for the outermost level and
/// flushed only when it commits. A nested level (the owner opening another
/// transaction inside its body) keeps that buffer: its commit leaves its
/// events buffered for the outermost level, and its rollback drops only the
/// events it added.
///
/// Levels nest strictly: a nested level must be opened from inside the
/// innermost open level. Child tasks inherit ownership (`async let`, task
/// groups and unstructured `Task {}` alike), so two sibling child tasks of the
/// owner could otherwise hold nested levels at the same time, and either
/// one's snapshot restore would erase the other's writes. A nested level
/// opened beside another open nested level is refused with
/// `transactionConflict`.
///
/// An unstructured `Task {}` can also hold a nested level that outlives the
/// level that admitted it. A level cannot commit while a level opened inside
/// it is still open: its snapshot would otherwise sit under writes that level
/// has not settled, and that level's later rollback would erase writes this
/// one reported committed. Such a commit is refused: the level rolls back and
/// throws `transactionConflict`. A level that rolls back with levels still
/// open above it orphans them. An orphaned level's later end touches neither
/// the state nor the notification buffer: its rollback just rethrows the
/// body's error, and its commit throws `transactionConflict`. Writes it makes
/// after being orphaned are ordinary writes of its task: inside the outer
/// transaction while that is open (they commit or roll back with it), gated
/// as foreign once it has closed.
///
/// Every check, the stack change and the restore of a commit or rollback run
/// in one synchronous actor step, before any await (the outermost commit's
/// notification flush awaits each observer), so no reentrant call can find
/// a level half-closed. An outermost rollback also closes the transaction in
/// that step.
func withInMemoryTransaction<T: Sendable>(
    _ stateActor: InMemoryStateActor,
    _ body: () async throws -> T
) async throws -> T {
    let owner = UUID()
    let outermost = await stateActor.openTransaction(owner)
    // Only a nested level can be refused here, so nothing needs closing.
    let level = try await stateActor.beginLevel(id: owner, outermost: outermost)
    let result: T
    do {
        result = try await TransactionOwnership.$owned.withValue(TransactionOwnership.owned + [owner]) {
            try await body()
        }
    } catch {
        // For the outermost level this also closes the transaction, in the
        // same actor step as the restore.
        await stateActor.rollbackLevel(level)
        throw error
    }
    // Commit, outside the rollback path: a refused commit has already rolled
    // its level back (closing the transaction if outermost), or found it
    // orphaned, and must not be rolled back or closed again.
    let committed = try await stateActor.commitLevel(level)
    if outermost {
        await stateActor.deliver(committed)
        await stateActor.closeTransaction()
    }
    return result
}
