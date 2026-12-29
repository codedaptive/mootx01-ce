// BlobEvent.swift
//
// The kind of blob-store change a StorageObserver reports.

import Foundation

/// The kind of change that occurred on the blob store.
///
/// - `put`: a blob was written (created or overwritten).
/// - `delete`: a blob was deleted.
public enum BlobEvent: Sendable, Hashable {
    case put
    case delete
}
