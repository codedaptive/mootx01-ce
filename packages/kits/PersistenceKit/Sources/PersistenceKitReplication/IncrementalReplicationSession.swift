// IncrementalReplicationSession.swift
//
// Observer-driven incremental replication dirty-set (§6).
//
// DESIGN CHOICE — watermark + re-scan (not a durable dirty table):
//
//   Two approaches exist for tracking which rows need replication:
//   A) Durable dirty table: write (table, pk) to a separate SQLite table on
//      each observer event; drain it on sync; delete drained rows.
//   B) In-memory accumulation + watermark: accumulate (table, pkValues) in
//      an actor-isolated set while the session is alive; re-scan those rows
//      from the source on sync; persist only the HLC watermark in the cursor.
//
//   We chose (B) for three reasons:
//   1. The cursor already carries an HLC watermark; callers that flush/hydrate
//      already manage the cursor lifetime. Extending the cursor to own the
//      dirty-set responsibility is a natural fit and requires no new schema.
//   2. A durable dirty table would bind this module to a specific storage
//      backend schema, violating the module's backend-agnostic design.
//   3. Re-scan on row read is cheap: incremental sync touches only the N
//      dirty rows from the dirty-set, not all rows; re-reading them from the
//      source on each sync run is O(dirty count) regardless.
//
//   TWO GRANULARITIES OF DIRT — why (B) alone is not enough:
//
//   Approach (B) can only name a row when the observer event carries that
//   row's primary-key values. Deletes and undecodable update payloads may
//   carry no values. An update that may rewrite a primary key also requires
//   reconciliation: its post-update values cannot name the old row.
//   Nothing else in the change identifies the row —
//   `TableChange.hlc` is nil at every emission site, no schema-wide
//   modified-at column exists, and `rowKey` is a UUID derived from only the
//   FIRST primary-key column (hashed for non-UUID TEXT keys), so it is not
//   invertible and does not identify a row under a composite key.
//
//   So the session tracks dirt at two granularities:
//     ROW dirt   — the change carried its primary-key values. Re-scan exactly
//                  that row; absent in the source means "delete at the
//                  destination", present means "upsert".
//     TABLE dirt — the change did not. The row cannot be named, but the TABLE
//                  can, so the whole table is re-scanned and reconciled: every
//                  source row is upserted, and every destination row whose
//                  primary key is absent from the source is deleted. The
//                  deletion half is what carries an expunge, a tombstone, or
//                  an erasure across; without it a value-less delete would
//                  vanish. It is the row-level form of the rule the
//                  full-snapshot path already applies to blobs
//                  (StorageReplicator §3d): a replica that
//                  holds keys the source does not is divergence.
//
//   A change the session cannot resolve at EITHER granularity — a table that
//   declares no primary key, so there is no column set to reconcile on — does
//   not vanish either. It marks the cycle INCOMPLETE (see the watermark
//   contract below). An observed change always produces propagation or a
//   surfaced refusal; it is never silently dropped.
//
//   MIRROR ASSUMPTION: table-granularity dirt reconciles the destination
//   against the source, so this module's declared model — destination mirrors
//   source — is load-bearing. A destination fanned in from several sources
//   would lose the other sources' rows. That model is already assumed by the
//   restart semantics below and by the blob reconciliation in the snapshot
//   path.
//
//   RESTART SEMANTICS: if the process restarts, the in-memory dirty-set is
//   lost. The caller handles this by falling back to a full snapshot when the
//   session cannot be resumed (e.g. on first open, or when the dirty-set is
//   not available after a crash). This is correct: a full snapshot is always
//   a valid substitute for an accumulated incremental run.
//
// WATERMARK CONTRACT:
//   The audit watermark advances only for a cycle that resolved every change
//   it observed. A cycle carrying an unresolvable change copies no audit
//   events and returns the incoming watermark unchanged, so the next cycle
//   re-reads the same audit range. Advancing the watermark past work that was
//   not done is what would make a missed row permanent: the destination would
//   record that it had replicated a deletion it never received, and only a
//   forced full snapshot could repair it.
//
// FAIL-LOUD CONTRACT:
//   A StorageError.corruptStoredValue encountered during a dirty-row read
//   aborts the entire sync run immediately. The error is surfaced to the
//   caller; no partially-committed destination state is left — the destination
//   transaction rolls back. Skipping corrupt rows and continuing would silently
//   poison the destination with a missing subset of the dirty set, which is
//   worse than a failed sync (the caller can retry; a corrupt destination
//   cannot detect itself). See §15 (fail-loud read-back).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - IncrementalReplicationSession

/// An active incremental replication session for one source storage.
///
/// Lifecycle:
///   1. Create a session with `start(source:schema:)`.
///   2. Keep the session alive while the process is running.
///   3. Call `sync(from:to:fromCursor:)` to push dirty rows and blobs to a destination.
///   4. Discard the session (it cancels its observer tasks) when done.
///
/// The session subscribes to all schema-declared tables on the source's
/// StorageObserver via `observe(table:events:)`, and to the blob store via
/// `observeBlobs()`. Row changes are accumulated in `DirtySet`; blob changes
/// are accumulated in `BlobDirtySet`.
///
/// Thread safety: the session itself is not an actor — it is a final class
/// whose subscriber tasks and dirty sets are actor-isolated internally.
/// Swift 6 Sendable conformance is explicit; all mutable state is owned
/// by the DirtySet / BlobDirtySet actors and the Task array (immutable after init).
public final class IncrementalReplicationSession: Sendable {

    // Internal visibility so test code can inspect dirty-set state via
    // @testable import PersistenceKitReplication without exposing the full
    // mutable surface to arbitrary callers.
    let dirtySet: DirtySet
    let blobDirtySet: BlobDirtySet
    let schema: SchemaDeclaration
    let consumption: Consumption
    // Observer tasks — cancelled on deinit.
    private let tasks: [Task<Void, Never>]

    // Init called from the static factory.
    init(
        dirtySet: DirtySet,
        blobDirtySet: BlobDirtySet,
        schema: SchemaDeclaration,
        consumption: Consumption,
        tasks: [Task<Void, Never>]
    ) {
        self.dirtySet = dirtySet
        self.blobDirtySet = blobDirtySet
        self.schema = schema
        self.consumption = consumption
        self.tasks = tasks
    }

    deinit {
        for task in tasks { task.cancel() }
    }
}
