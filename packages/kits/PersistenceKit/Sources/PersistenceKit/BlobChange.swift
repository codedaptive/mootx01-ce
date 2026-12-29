// BlobChange.swift
//
// A blob-store change notification delivered by StorageObserver.observeBlobs.

import Foundation

/// A change notification emitted by the blob store.
///
/// The replication primitive's incremental session subscribes to
/// `observeBlobs()` to track which blob keys became dirty between
/// sync runs. The key field is the BlobKey (arbitrary string)
/// that changed; the bytes field carries the payload on `put`
/// events so the incremental session can propagate the value
/// without a second round-trip to the source, but is nil on `delete`.
public struct BlobChange: Sendable {
    public let key: BlobKey
    public let event: BlobEvent
    /// The blob content for `put` events; nil for `delete` events.
    ///
    /// Carrying the payload in the change notification avoids a second
    /// `get` round-trip in the incremental replication path: the session
    /// accumulates (key, bytes) for `put` events and `key` for `delete`
    /// events. The bytes are the value at the moment of the write; a
    /// subsequent overwrite of the same key before the next sync run
    /// will produce a newer `put` event that supersedes this one in the
    /// dirty accumulator (last-write-wins on the same key).
    public let bytes: Data?

    public init(key: BlobKey, event: BlobEvent, bytes: Data? = nil) {
        self.key = key
        self.event = event
        self.bytes = bytes
    }
}
