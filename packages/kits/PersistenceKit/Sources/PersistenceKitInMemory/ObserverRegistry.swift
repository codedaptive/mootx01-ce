// ObserverRegistry.swift

import Foundation
import PersistenceKit

/// Registry of in-memory change subscriptions.
///
/// Subscriptions live under an `NSLock` rather than actor isolation so
/// that `register` is synchronous: `observe()` records the subscription
/// inline, before it returns the stream, with no fire-and-forget `Task`
/// hop. A change notified immediately after `observe()` therefore cannot
/// race ahead of the subscription being recorded.
final class ObserverRegistry: @unchecked Sendable {
    struct Subscription {
        let id: UUID
        let table: String
        let events: Set<StorageEvent>
        let continuation: AsyncStream<TableChange>.Continuation
    }

    struct BlobSubscription {
        let id: UUID
        let continuation: AsyncStream<BlobChange>.Continuation
    }

    struct DirtyChainSubscription {
        let id: UUID
        let continuation: AsyncStream<DirtyChainEvent>.Continuation
    }

    // All subscriber lists are accessed exclusively under `lock`; that
    // discipline is what makes the `@unchecked Sendable` conformance sound.
    let lock = NSLock()
    private var subs: [UUID: Subscription] = [:]
    // The backend cache invalidator's all-tables subscriptions. Each receives
    // every TableChange, whatever its table and event. No table name in `subs`
    // acts as a wildcard.
    private var allTableSubs: [UUID: AsyncStream<TableChange>.Continuation] = [:]
    private var blobSubs: [UUID: BlobSubscription] = [:]
    var dirtyChainSubs: [UUID: DirtyChainSubscription] = [:]

    /// Record a row subscription and return its stream. Synchronous.
    func register(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
        lock.lock()
        subs[id] = Subscription(id: id, table: table, events: events, continuation: continuation)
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

    /// Record a blob subscription and return its stream. Synchronous.
    func registerBlobs() -> AsyncStream<BlobChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<BlobChange>.makeStream(bufferingPolicy: .unbounded)
        lock.lock()
        blobSubs[id] = BlobSubscription(id: id, continuation: continuation)
        lock.unlock()
        continuation.onTermination = { [weak self] _ in
            self?.removeBlobSub(id: id)
        }
        return stream
    }

    private func remove(id: UUID) {
        lock.lock()
        subs.removeValue(forKey: id)
        lock.unlock()
    }

    private func removeBlobSub(id: UUID) {
        lock.lock()
        blobSubs.removeValue(forKey: id)
        lock.unlock()
    }

    /// Snapshot the continuations of the table subscriptions whose table and
    /// events match `change`, plus every internal all-tables subscription.
    ///
    /// The lock is taken and released entirely within this synchronous
    /// method — `NSLock` is unavailable across an `await`, so the locked
    /// region must not span a suspension point.
    private func subscriptions(matching change: TableChange) -> [AsyncStream<TableChange>.Continuation] {
        lock.lock()
        defer { lock.unlock() }
        let matching = subs.values.filter { $0.table == change.table && $0.events.contains(change.event) }
        return matching.map(\.continuation) + Array(allTableSubs.values)
    }

    private func allBlobSubscriptions() -> [BlobSubscription] {
        lock.lock()
        defer { lock.unlock() }
        return Array(blobSubs.values)
    }

    /// Deliver `change` to every matching row subscription.
    ///
    /// Declared `async` to preserve the awaited call site in
    /// `InMemoryStateActor.notify`, which keeps delivery ordered with
    /// respect to the mutations that produced each change. The matching
    /// subscriptions are snapshotted under the lock and yielded to outside
    /// it, so a continuation's `onTermination` (which also takes the lock)
    /// cannot contend with an in-flight notify.
    func notify(_ change: TableChange) async {
        for continuation in subscriptions(matching: change) {
            continuation.yield(change)
        }
    }

    /// Deliver `change` to every blob subscription.
    func notifyBlob(_ change: BlobChange) async {
        for sub in allBlobSubscriptions() {
            sub.continuation.yield(change)
        }
    }
}
