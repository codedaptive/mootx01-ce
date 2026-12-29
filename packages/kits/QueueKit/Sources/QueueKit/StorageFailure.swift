// StorageFailure.swift
//
// The mapping of a PersistenceKit StorageError to a QueueError.

import PersistenceKit

/// Maps a PersistenceKit failure to a QueueError (QUEUEKIT_SPEC § 6). Every
/// storage call of `PersistenceKitBackend` and `QueueCheckpointStore` runs
/// through one of these, except the bare insert of `PersistenceKitBackend.write`,
/// which keeps its own catch and wraps any error the insert throws, a
/// StorageError included, as `QueueError.writeFailed(underlying:)`. In these
/// helpers only `StorageError` is mapped; any other error, a QueueError QueueKit
/// raised itself included, passes through as thrown. Nothing is swallowed: the
/// mapped error is always thrown.
enum StorageFailure {
    /// Run the storage calls of a durable write (`write`, `writeBatch`). A
    /// `StorageError` becomes `QueueError.writeFailed(underlying:)` carrying it.
    static func asWriteFailed<T>(_ body: () async throws -> T) async throws -> T {
        do {
            return try await body()
        } catch let storageError as StorageError {
            throw QueueError.writeFailed(underlying: storageError)
        }
    }

    /// Run the storage calls of any other operation. A `StorageError` becomes
    /// `QueueError.backendUnavailable(detail:)`, the detail being the
    /// StorageError's description, kept whole because callers search it
    /// (CorpusKit's busy-store check looks for "database is locked").
    static func asBackendUnavailable<T>(_ body: () async throws -> T) async throws -> T {
        do {
            return try await body()
        } catch let storageError as StorageError {
            throw QueueError.backendUnavailable(detail: "\(storageError)")
        }
    }
}
