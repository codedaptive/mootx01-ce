// InMemoryStorage+StorageIntrospection.swift
//
// StorageIntrospection on InMemoryStorage: a point-in-time health snapshot.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStorage: StorageIntrospection {
    /// Capture a point-in-time snapshot of InMemory backend health.
    ///
    /// logicalSizeBytes is an approximation: 256 bytes per row (rough dict-of-TypedValue
    /// overhead) plus the exact byte count of stored blobs. It is suitable as a relative
    /// health signal, not an allocator measurement.
    public func stats(now: Date) async -> StorageStats {
        let snap = await stateActor.introspectionSnapshot()
        return StorageStats(
            logicalSizeBytes: snap.approxBytes,
            transactionRollbackCount: snap.rollbackCount,
            rowCount: snap.rowCount,
            blobCount: snap.blobCount,
            capturedAt: now
        )
    }
}
