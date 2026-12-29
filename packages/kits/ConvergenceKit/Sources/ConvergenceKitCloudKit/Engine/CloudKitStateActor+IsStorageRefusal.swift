// CloudKitStateActor+IsStorageRefusal.swift
//
// `isStorageRefusal`: whether an error is a storage refusal, which skew replay
// drops from the queue instead of keeping it for the next enable.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {
    /// Whether `error` is a storage refusal (`StorageError.constraintViolation`),
    /// a deterministic answer a retry would only repeat, as opposed to a
    /// transient failure. Out of `applyInbound` that case can only come from
    /// the write that applies the record: `applyInbound` rethrows every read it
    /// makes before that write as `SyncError.transportFailure`
    /// (`InboundApplyRead`). Skew replay drops a held record whose applying
    /// write the storage refuses, tombstone or upsert, and keeps every other
    /// failure, a failed read included, queued. Required older-than outbox purge
    /// errors carry `CloudKitInboundPurgeFailure`, so even a purge's constraint
    /// refusal keeps the held record queued.
    static func isStorageRefusal(_ error: any Error) -> Bool {
        if case StorageError.constraintViolation? = error as? StorageError { return true }
        return false
    }
}
