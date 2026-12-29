// PostgreSQLObserverRegistry.swift
//
// Subscriber state for PostgreSQL row and blob observation.

import Foundation
import PersistenceKit

/// All mutable subscriber state is protected by `lock`. Registration is
/// synchronous; delivery snapshots under the lock and yields outside it.
final class PostgreSQLObserverRegistry: @unchecked Sendable {
    private struct Subscription {
        let table: String
        let events: Set<StorageEvent>
        let continuation: AsyncStream<TableChange>.Continuation
    }

    private let lock = NSLock()
    private var subscriptions: [UUID: Subscription] = [:]
    private var allTableSubscriptions: [UUID: AsyncStream<TableChange>.Continuation] = [:]
    private var blobSubscriptions: [UUID: AsyncStream<BlobChange>.Continuation] = [:]
    private var closed = false

    func register(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
        continuation.onTermination = { [weak self] _ in
            guard let self else { return }
            self.lock.withLock { _ = self.subscriptions.removeValue(forKey: id) }
        }
        let finished = lock.withLock {
            guard !closed else { return true }
            subscriptions[id] = Subscription(table: table, events: events, continuation: continuation)
            return false
        }
        if finished { continuation.finish() }
        return stream
    }

    /// All tables, including dataset tables and tables introduced after init.
    func registerAllTables() -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
        continuation.onTermination = { [weak self] _ in
            guard let self else { return }
            self.lock.withLock { _ = self.allTableSubscriptions.removeValue(forKey: id) }
        }
        let finished = lock.withLock {
            guard !closed else { return true }
            allTableSubscriptions[id] = continuation
            return false
        }
        if finished { continuation.finish() }
        return stream
    }

    func registerBlobs() -> AsyncStream<BlobChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<BlobChange>.makeStream(bufferingPolicy: .unbounded)
        continuation.onTermination = { [weak self] _ in
            guard let self else { return }
            self.lock.withLock { _ = self.blobSubscriptions.removeValue(forKey: id) }
        }
        let finished = lock.withLock {
            guard !closed else { return true }
            blobSubscriptions[id] = continuation
            return false
        }
        if finished { continuation.finish() }
        return stream
    }

    func deliver(_ change: PostgreSQLPendingChange) {
        switch change {
        case .row(let change):
            let targets = lock.withLock {
                subscriptions.values
                    .filter { $0.table == change.table && $0.events.contains(change.event) }
                    .map(\.continuation) + Array(allTableSubscriptions.values)
            }
            for continuation in targets { continuation.yield(change) }
        case .blob(let change):
            let targets = lock.withLock { Array(blobSubscriptions.values) }
            for continuation in targets { continuation.yield(change) }
        }
    }

    /// Finish outside the lock: termination callbacks remove their subscription.
    func finish() {
        let (rows, blobs) = lock.withLock {
            closed = true
            let rows = subscriptions.values.map(\.continuation) + Array(allTableSubscriptions.values)
            let blobs = Array(blobSubscriptions.values)
            subscriptions.removeAll()
            allTableSubscriptions.removeAll()
            blobSubscriptions.removeAll()
            return (rows, blobs)
        }
        for continuation in rows { continuation.finish() }
        for continuation in blobs { continuation.finish() }
    }

    deinit { finish() }
}
