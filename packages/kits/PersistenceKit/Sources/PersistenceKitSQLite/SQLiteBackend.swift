// SQLiteBackend.swift
//
// The SQLite backend actor: one connection per estate and its stored state.
// Over 150 lines: Swift requires stored properties in the actor's declaration.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

// MARK: - Backend actor

package actor SQLiteBackend {
    package let connection: SQLiteConnection
    /// True while an SQL transaction is open on the connection: from BEGIN
    /// until COMMIT/ROLLBACK, for a `runTransaction` block or a one-step
    /// transaction. Row and blob notifications are buffered while it is set,
    /// the autocommit check (B-2c) runs against it, and `mergeShard` refuses
    /// while it is set (see `SQLiteBackend.mergeShard`).
    var inTransaction: Bool = false
    /// Who owns the transaction gate.
    enum GateState { case free, held }
    /// `.held` while a caller owns the transaction gate: from the moment the
    /// gate is granted (or handed to the next waiter) until that caller
    /// releases it. A `runTransaction` holds it around its BEGIN..COMMIT, the
    /// inventory snapshot around its reads. Kept apart from `inTransaction`
    /// because a handoff leaves the gate held while no SQL transaction is open
    /// yet: the writes `gatedWrite` held run in that window, as autocommit
    /// statements. Invariant: `gateWaiters` is non-empty only while this is
    /// `.held`, because a release hands the gate straight to the first waiter
    /// without ever setting it `.free` in between.
    var gate: GateState = .free
    /// Callers parked behind the open transaction, oldest first. A release
    /// resumes the head, so transactions run in arrival order and a caller
    /// is never starved by a busier one polling for a free slot.
    var gateWaiters: [(id: UInt64, continuation: CheckedContinuation<Void, Error>)] = []
    var nextGateWaiterID: UInt64 = 0
    /// Test seam: called once per finished `runTransaction` with how long the
    /// caller waited for the gate and how long it then held the transaction.
    /// Production never sets it.
    var transactionObserver: (@Sendable (_ waited: Duration, _ held: Duration) -> Void)?
    var skipSummarySink: LenientScanSkipSink?

    @TaskLocal static var currentScope: TransactionScope?
    // Snapshot-test observation seam. This advances immediately before a
    // complete database row is decoded, allowing the oversized-body test to
    // prove that its rejection came from the length preflight.
    var inventorySnapshotFullRowMaterializations: Int = 0
    /// Row and blob change notifications buffered while a transaction is
    /// open, in write order.
    ///
    /// Every row write (insert, upsert, update, delete) and blob write (put,
    /// delete) appends here instead of notifying when `inTransaction == true`.
    /// After the COMMIT succeeds they are delivered, in this order, once; on
    /// ROLLBACK they are discarded. Observers therefore never react to a write
    /// that is later rolled back, for blobs and rows, matching the InMemory backend.
    var pendingNotifications: [PendingNotification] = []
    var transactionOwner: UUID?
    var readSnapshotOwner: UUID?
    /// Set when a nested one-step level failed and its `ROLLBACK TO SAVEPOINT`
    /// also failed, so the failed level's rows may still be in the open
    /// transaction. The enclosing `runTransaction` then refuses to commit and
    /// rolls back as a whole, even if its block caught the error: committing
    /// would put those rows on disk with their notifications already dropped.
    var transactionPoisoned = false
    /// Set when the open transaction ended underneath its block (PERSISTENCEKIT_SPEC
    /// B-2c): a statement failed and the connection was found in autocommit
    /// mode while `inTransaction` was still true. From then until the block
    /// ends every write and the COMMIT fail with `transactionEnded`, so nothing
    /// the block does after the error is committed on its own. Cleared when
    /// the transaction is closed.
    var transactionEnded = false
    #if DEBUG
    /// Test-only fault seam (PERSISTENCEKIT_SPEC B-2c), compiled into DEBUG
    /// builds only (tests); release builds carry neither the state nor the
    /// check. When set to N, the N-th gated write from now does not run: the
    /// backend rolls back any open transaction and fails the write with
    /// SQLite's full-disk error, which is what SQLite itself does when a
    /// statement hits a full disk. Set through `@testable import`
    /// (`injectDiskFull(atWrite:)`).
    var diskFullAtWrite: Int?
    /// The same fault at the next pre-read of an upsert or an observed update
    /// (`injectDiskFullAtNextPreRead()`); an update nobody observes does not
    /// pre-read. Both propagate the read error, and a write after a
    /// transaction ends is refused.
    var diskFullAtPreRead = false
    #endif
    /// Writes, bulk-write closes (`exitBulkWrites`) and opted-in outermost
    /// bulk-write entries (`enterBulkWrites(options:)`) from other tasks that
    /// arrived while `transactionOwner` was set, in arrival order.
    /// `runTransaction` runs them after its COMMIT or ROLLBACK.
    var waitingWrites: [@Sendable (isolated SQLiteBackend) -> Void] = []
    /// Reports, once per `TransactionOwnership.stallReportInterval`, that
    /// writes are still held behind the open transaction. Cancelled when the
    /// transaction ends. Logs only: it never lets a write in.
    var stallReport: Task<Void, Never>?
    let observerRegistry: SQLiteObserverRegistry?
    package internal(set) var tableDeclarations: [String: RegisteredTableDeclaration] = [:]
    /// Every index a schema registered on this storage instance declared, by
    /// exact name; the first declaration of a name wins. A name a rolled-back
    /// gated registration added falls back to its ungated declaration, or is
    /// removed when it has none. `withIndicesDropped` drops and recreates only
    /// these.
    var declaredIndices: [String: IndexDeclaration] = [:]
    /// The first declaration of each index name an ungated (openExisting)
    /// registration declared, kept even when `declaredIndices` already held the
    /// name: what that name is declared as once a rollback undoes the gated
    /// registration that came first.
    var ungatedIndexDeclarations: [String: IndexDeclaration] = [:]
    /// Successful gated schema applications publish declarations, declared
    /// indices and ownership for later operations in the transaction. Keep
    /// their undo entries in write order until COMMIT; ROLLBACK restores them
    /// in reverse, including a transaction ended by SQLite (B-2c). A table
    /// declaration is restored or deleted only while its entry still matches
    /// this transaction's write, so rollback cannot overwrite a later ungated
    /// openExisting registration, even when that registration carries an
    /// identical layout. A declared index the transaction added falls back to
    /// its ungated declaration, or is removed when it has none.
    var pendingTableRegistryChanges: [TableRegistryChange] = []
    /// At-rest encryption config for this estate.
    /// `.plaintext` makes the crypto seam in insertRow/queryRows a no-op.
    let encryptionConfig: EstateEncryptionConfig
    var openPhase: SQLiteOpenPhase

    init(
        connection: SQLiteConnection,
        observerRegistry: SQLiteObserverRegistry? = nil,
        encryptionConfig: EstateEncryptionConfig = .plaintext,
        openPhase: SQLiteOpenPhase = .ordinary
    ) {
        self.connection = connection
        self.observerRegistry = observerRegistry
        self.encryptionConfig = encryptionConfig
        self.openPhase = openPhase
    }

    // MARK: - Bulk-write bracket

    /// Open bulk-write brackets (they nest). The checkpoint policy, and an
    /// opted-in synchronous level, change only on the 0 -> 1 and 1 -> 0 edges.
    var bulkWriteDepth: Int = 0
    /// The write connection's `PRAGMA synchronous` saved by an opted-in
    /// outermost bracket (SQLiteBackend+BulkWriteDurability.swift), cleared
    /// once a restore succeeds; a failed restore keeps it set, pending, until
    /// a write's admission check retries it successfully. nil otherwise.
    var bulkWriteSynchronousPrior: Int64?
    /// An opted-in outermost bracket is open: set with the saved level at its
    /// entry, cleared by its outermost close before the restore and by every
    /// failed entry. While set, writes and nested brackets run at OFF and the
    /// admission checks do not retry the restore.
    var relaxedBulkBracketOpen = false
    #if DEBUG
    /// Test-only fault seam: the next this-many synchronous restores (close,
    /// entry rollback or retry) fail before their PRAGMA runs
    /// (`failNextSynchronousRestores(_:)`).
    var synchronousRestoreFailuresInjected = 0
    #endif
    /// Open `withIndicesDropped` windows naming each index (they nest). The
    /// index is dropped on 0 -> 1 and recreated on 1 -> 0.
    var indexWindowCounts: [String: Int] = [:]
    /// Window closes whose gated write ran its closure, until the close reads
    /// it: a close whose gated write failed first lowers the count itself.
    var indexWindowClosesRun: Set<UUID> = []
    /// A window step's own failed DROP or CREATE text, by the step's token,
    /// until the step reads it: when that failure ended the transaction the
    /// gated write throws `transactionEnded`, and the step reports this text.
    var indexWindowStatementFailures: [UUID: String] = [:]
    #if DEBUG
    /// Test-only fault seam (PERSISTENCEKIT_SPEC B-2c, B-36): the next window
    /// DROP or CREATE rolls back the open transaction and fails with SQLite's
    /// own error (`injectIndexWindowStatementFailure()`).
    var indexWindowStatementFailureInjected = false
    #endif
    /// Checkpoints run by closing an outermost bulk-write bracket. Test seam:
    /// a bulk pass must perform exactly one.
    var bulkWriteCheckpointCount: Int = 0

    /// Open deferred-checkpoint brackets (they nest) and the threshold the
    /// outermost one set, in WAL pages.
    var deferredCheckpointDepth = 0
    var deferredCheckpointPages = 0

}
