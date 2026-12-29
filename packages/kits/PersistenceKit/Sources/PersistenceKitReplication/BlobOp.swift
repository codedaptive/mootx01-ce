// BlobOp.swift
//
// Internal blob operation type for the incremental sync transaction.

import Foundation
import PersistenceKit

/// A blob operation to apply during the incremental sync transaction.
enum BlobOp: Sendable {
    /// Write `bytes` under `key` in the destination blob store.
    case put(key: BlobKey, bytes: Data)
    /// Delete `key` from the destination blob store.
    case delete(key: BlobKey)
}
