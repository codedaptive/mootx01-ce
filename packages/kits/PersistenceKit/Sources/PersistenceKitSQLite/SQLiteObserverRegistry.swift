// SQLiteObserverRegistry.swift
//
// The registry SQLiteBackend delivers row and blob changes to.

import Foundation
import PersistenceKit

/// Registry SQLiteBackend delivers row and blob changes to.
///
/// Subscriber lists are protected by `lock`, so registration is synchronous
/// and the subscription is live before `observe` or `observeBlobs` returns.
/// Delivery snapshots subscribers under the lock and yields outside it.
final class SQLiteObserverRegistry: @unchecked Sendable {
    struct Subscription {
        let id: UUID
        let table: String
        let events: Set<StorageEvent>
        let continuation: AsyncStream<TableChange>.Continuation
    }

    // All subscriber lists are accessed only under `lock`, which makes the
    // @unchecked Sendable conformance sound.
    private let lock = NSLock()

    // Row-change subscribers keyed by subscription ID.
    private var subs: [UUID: Subscription] = [:]

    // The backend cache invalidator's all-tables subscriptions. Each receives
    // every TableChange, whatever its table and event. No table name in `subs`
    // acts as a wildcard.
    private var allTableSubs: [UUID: AsyncStream<TableChange>.Continuation] = [:]

    // Blob-change subscribers keyed by subscription ID.
    // Each subscriber receives every BlobChange (there is no per-key filter
    // at the registry level; callers that want key-level filtering do so
    // after receiving the event, which no current caller requires).
    private var blobSubs: [UUID: AsyncStream<BlobChange>.Continuation] = [:]

    func register(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
        let sub = Subscription(id: id, table: table, events: events, continuation: continuation)
        lock.lock()
        subs[id] = sub
        lock.unlock()
        continuation.onTermination = { [weak self] _ in
            self?.remove(id: id)
        }
        return stream
    }

    /// Register before returning, independently of the current schema's tables.
    func registerAllTables() -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
        lock.lock()
        allTableSubs[id] = continuation
        lock.unlock()
        continuation.onTermination = { [weak self] _ in
            self?.removeAllTables(id: id)
        }
        return stream
    }

    private func removeAllTables(id: UUID) {
        lock.lock()
        allTableSubs.removeValue(forKey: id)
        lock.unlock()
    }

    private func remove(id: UUID) {
        lock.lock()
        subs.removeValue(forKey: id)
        lock.unlock()
    }

    /// Snapshot the continuations of the table subscriptions whose table and
    /// events match `change`, plus every internal all-tables subscription.
    private func subscriptions(matching change: TableChange) -> [AsyncStream<TableChange>.Continuation] {
        lock.lock()
        defer { lock.unlock() }
        let matching = subs.values.filter { $0.table == change.table && $0.events.contains(change.event) }
        return matching.map(\.continuation) + Array(allTableSubs.values)
    }

    func notify(_ change: TableChange) {
        for continuation in subscriptions(matching: change) {
            continuation.yield(change)
        }
    }

    /// Snapshot the continuations that would receive an update of `table`:
    /// its subscriptions with the `update` event, plus every all-tables
    /// subscription. Empty means nobody observes the table's updates.
    func updateReceivers(table: String) -> [AsyncStream<TableChange>.Continuation] {
        lock.lock()
        defer { lock.unlock() }
        let matching = subs.values.filter { $0.table == table && $0.events.contains(.update) }
        return matching.map(\.continuation) + Array(allTableSubs.values)
    }

    // MARK: - Blob observation

    /// Register a new blob subscriber. Returns an AsyncStream that receives every
    /// subsequent BlobChange (put/delete) on the blob store. The stream terminates
    /// when the continuation is cancelled.
    func registerBlobs() -> AsyncStream<BlobChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<BlobChange>.makeStream(bufferingPolicy: .unbounded)
        lock.lock()
        blobSubs[id] = continuation
        lock.unlock()
        continuation.onTermination = { [weak self] _ in
            self?.removeBlobs(id: id)
        }
        return stream
    }

    private func removeBlobs(id: UUID) {
        lock.lock()
        blobSubs.removeValue(forKey: id)
        lock.unlock()
    }

    private func allBlobSubscriptions() -> [AsyncStream<BlobChange>.Continuation] {
        lock.lock()
        defer { lock.unlock() }
        return Array(blobSubs.values)
    }

    /// Emit a blob change to all active blob subscribers.
    func notifyBlob(_ change: BlobChange) {
        for continuation in allBlobSubscriptions() {
            continuation.yield(change)
        }
    }
}
