import Foundation
import PersistenceKit

/// Summary of one inbound pull batch delivered to the post-apply integrity hook.
///
/// The hook receives this value after every pull in which at least one record
/// was applied (inserted, updated, or deleted). The `storage` handle is the
/// same `PersistenceKit.Storage` the pull used; writes made through it carry
/// `origin == .local` — they are NOT sync-tagged — and therefore flow into the
/// outbox and will be pushed to peers on the next cycle (invariant:
/// hook-writes-must-ship).
///
/// ## Atomicity caveat
///
/// The hook runs after all batch records have been applied, outside any
/// containing transaction. A process crash between record application and hook
/// completion leaves the estate partly repaired. Hooks must therefore be
/// idempotent, so that a later pull can run them again safely.
///
/// ## Not Codable
///
/// `AppliedBatch` holds an `any Storage` existential and is not serialisable.
/// It is constructed by the engine at pull time and passed directly to the hook
/// closure; it is never persisted or transmitted.
public struct AppliedBatch: @unchecked Sendable {
    // @unchecked Sendable: Storage: Sendable, so any concrete conformer is safe
    // to cross concurrency boundaries. The @unchecked annotation silences the
    // compiler warning from the existential wrapper without weakening the safety
    // guarantee — the underlying storage is Sendable by protocol constraint.

    /// PersistenceKit storage against which the pull applied.
    ///
    /// Use this handle to perform structural-invariant repair writes.
    /// Writes made through `storage` use the caller-visible (non-sync-tagged)
    /// write paths, so they carry `origin == .local`. The storage observer
    /// fires normally, and ConvergenceKit's outbound observer enqueues the
    /// change for the next push cycle — satisfying the hook-writes-must-ship
    /// invariant.
    public let storage: any Storage

    /// Row keys that were upserted (inserted or updated) during this batch,
    /// keyed by table name. Rows skipped by the LWW gate (stale HLC) do not
    /// appear here — only rows that were actually written to PersistenceKit.
    public let appliedByTable: [String: [UUID]]

    /// Row keys whose tombstones were applied (hard-deleted) during this batch,
    /// keyed by table name.
    public let deletedByTable: [String: [UUID]]

    /// Designated initialiser. Called by the pull-cycle paths in each backend.
    /// Consumers receive an already-populated value from the engine.
    public init(
        storage: any Storage,
        appliedByTable: [String: [UUID]],
        deletedByTable: [String: [UUID]]
    ) {
        self.storage = storage
        self.appliedByTable = appliedByTable
        self.deletedByTable = deletedByTable
    }
}
