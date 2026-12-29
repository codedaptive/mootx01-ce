// NoOpObserver.swift
//
// A public StorageObserver for callers and tests that need immediately finished,
// empty streams. No persisted backend uses it; InMemoryStorage also has its own
// live observer.

import Foundation

public final class NoOpObserver: StorageObserver, Sendable {
    public init() {}

    public func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        AsyncStream<TableChange> { continuation in
            continuation.finish()
        }
    }

    public func observeBlobs() -> AsyncStream<BlobChange> {
        AsyncStream<BlobChange> { continuation in
            continuation.finish()
        }
    }
}
