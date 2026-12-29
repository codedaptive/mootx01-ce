// CacheInvalidatorSubscribeFirstTests.swift
//
// K-258 (PERSISTENCEKIT_SPEC B-11) for CacheInvalidator: the StorageObserver
// subscriptions must exist when CacheInvalidator.init returns. The init calls
// observe(table:events:) for every listed table synchronously, before it starts
// the detached consumer task, so a change written after init returns is never missed.
//
// This file holds the deterministic contract: a spy observer counts the observe
// calls, and the count is read with no suspension between init and the read.
// The behaviour on SQLite (a delete written right after init evicts the cached
// row) is in the integration group:
// Tests/Integration/PersistenceKitIntegrationTests/CacheInvalidatorSubscribeFirstTests.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory

/// A `StorageObserver` that counts the `observe(table:events:)` calls made on it.
/// Every stream it returns stays open: nothing is yielded and nothing finishes
/// it. The continuations are kept so that no stream ends by being dropped.
private final class SpyStorageObserver: StorageObserver, @unchecked Sendable {
    private let lock = NSLock()
    private var observeCalls = 0
    private var rowContinuations: [AsyncStream<TableChange>.Continuation] = []
    private var blobContinuations: [AsyncStream<BlobChange>.Continuation] = []

    /// The number of `observe(table:events:)` calls made so far.
    var count: Int {
        lock.lock()
        defer { lock.unlock() }
        return observeCalls
    }

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let (stream, continuation) = AsyncStream<TableChange>.makeStream()
        lock.lock()
        observeCalls += 1
        rowContinuations.append(continuation)
        lock.unlock()
        return stream
    }

    func observeBlobs() -> AsyncStream<BlobChange> {
        let (stream, continuation) = AsyncStream<BlobChange>.makeStream()
        lock.lock()
        blobContinuations.append(continuation)
        lock.unlock()
        return stream
    }
}

@Suite("CacheInvalidatorSubscribeFirstTests")
struct CacheInvalidatorSubscribeFirstTests {

    /// Rounds. Each round makes a fresh invalidator and checks it on
    /// its own, so a race that only some rounds lose still shows up.
    private static let subscribeRounds = 300

    /// R-14. Every table is subscribed by the time `init` returns.
    @Test("R-14: CacheInvalidator subscribes to every table before init returns")
    func cacheInvalidatorSubscribesToEveryTableBeforeInitReturns() async throws {
        let tables = ["alpha", "beta", "gamma"]
        let backing = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        let cache = CachingRowStore(
            backing: backing.rowStore,
            config: EstateCacheConfig(enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2)
        )
        for round in 1...Self.subscribeRounds {
            let spy = SpyStorageObserver()
            let invalidator = CacheInvalidator(cache: cache, observer: spy, tables: tables)
            // Read at once: no await and no yield between init returning and this read.
            let subscribed = spy.count
            invalidator.cancel()
            #expect(
                subscribed == tables.count,
                "round \(round) of \(Self.subscribeRounds): \(subscribed) of \(tables.count) tables were subscribed when CacheInvalidator.init returned"
            )
            if subscribed != tables.count { return }
        }
    }
}
