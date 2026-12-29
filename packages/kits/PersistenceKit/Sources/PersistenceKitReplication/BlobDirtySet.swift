// BlobDirtySet.swift
//
// Dirty blob-key accumulator for incremental replication (§6).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - BlobDirtySet

/// Actor that accumulates dirty blob keys from a StorageObserver blob subscription.
///
/// Each entry is either a pending `put` (key + bytes) or a pending `delete` (key only).
/// Last-write-wins: if a key is put then deleted before the next sync run, the
/// delete supersedes the put. If deleted then put, the put supersedes the delete.
/// This is correct because the incremental session re-reads the live state at sync
/// time for row operations; for blobs we carry the payload in the change event to
/// avoid a second round-trip.
public actor BlobDirtySet {
    /// Pending operations keyed by blob key. The value is (put, bytes) or (delete, nil).
    private var entries: [BlobKey: (event: BlobEvent, bytes: Data?)] = [:]

    /// Record a blob change. Last-write-wins for the same key.
    func accumulate(_ change: BlobChange) {
        entries[change.key] = (change.event, change.bytes)
    }

    /// Drain all accumulated blob operations and return them sorted by key for
    /// deterministic ordering. The set is cleared atomically.
    func drain() -> [(key: BlobKey, event: BlobEvent, bytes: Data?)] {
        let drained = entries.sorted(by: { $0.key < $1.key })
            .map { (key: $0.key, event: $0.value.event, bytes: $0.value.bytes) }
        entries.removeAll()
        return drained
    }

    /// Restore previously-drained blob operations after a failed sync run.
    ///
    /// Union semantics: if a key was already accumulated during the failed run
    /// it is not overwritten by the restored entry — the newer event subsumes the
    /// older one.
    func restore(_ ops: [(key: BlobKey, event: BlobEvent, bytes: Data?)]) {
        for op in ops {
            // Only restore if the key is not already present (newer event takes precedence).
            if entries[op.key] == nil {
                entries[op.key] = (op.event, op.bytes)
            }
        }
    }

    /// Current count — for logging and tests.
    func count() -> Int { entries.count }
}
