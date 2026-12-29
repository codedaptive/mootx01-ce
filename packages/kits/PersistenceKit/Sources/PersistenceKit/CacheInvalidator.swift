import Foundation

/// Drives invalidation of a `CachingRowStore` from backing-store change events.
/// Caching backends own one for all tables, including tables migrated later;
/// consumers enable it through `EstateConfiguration.cacheConfig`.
/// PostgreSQL, like SQLite and InMemory, supplies a live all-tables subscription.
///
/// For a separately constructed decorator, observe an explicit table list:
///
/// ```swift
/// let invalidator = CacheInvalidator(
///     cache: cachingStore,
///     observer: storage.observer,
///     tables: ["things", "metadata"]
/// )
/// // …when done…
/// invalidator.cancel()
/// ```
public final class CacheInvalidator: Sendable {
    // The root task is the handle for the entire fan-out subscription tree.
    private let task: Task<Void, Never>
    private let consumption: Consumption

    /// Initialise and start background observation.
    ///
    /// Every table subscription is live when this initializer returns
    /// (SPEC B-14 and B-11's subscribe-first rule). A change committed after
    /// `init` returns reaches the invalidation; callers need not yield before
    /// writing.
    ///
    /// - Parameters:
    ///   - cache:    The `CachingRowStore` whose hot tier should be invalidated.
    ///   - observer: The `StorageObserver` for the same backing store.
    ///   - tables:   Tables to watch. A subscription for `.insert`, `.update`,
    ///               and `.delete` events is started for each listed table.
    public init(
        cache: CachingRowStore,
        observer: any StorageObserver,
        tables: [String]
    ) {
        // Register every table before starting background consumption so
        // writes after init returns cannot race with subscription registration.
        let streams: [AsyncStream<TableChange>] = tables.map { table in
            observer.observe(table: table, events: [.insert, .update, .delete])
        }
        let consumption = Consumption()
        self.consumption = consumption
        self.task = Self.makeTask(cache: cache, streams: streams, consumption: consumption)
    }

    /// Consume an already-registered backend stream covering all tables.
    package init(cache: CachingRowStore, changes: AsyncStream<TableChange>) {
        let consumption = Consumption()
        self.consumption = consumption
        self.task = Self.makeTask(cache: cache, streams: [changes], consumption: consumption)
    }

    package var isCancelled: Bool { task.isCancelled }

    /// Test support: counts waiters known to be parked; production behaviour is unchanged.
    package func parkedWaiterCount() async -> Int {
        await consumption.parkedWaiterCount
    }

    /// Await completion of `count` evictions, counted since this invalidator
    /// started. Package test seam: call it only for changes known to have been
    /// emitted; it is not an idle probe.
    ///
    /// - Parameters:
    ///   - count:   The number of consumed changes to wait for.
    ///   - timeout: How long to wait for them. The bound keeps a test whose
    ///              expected change is never emitted from suspending forever.
    /// - Returns: true once `count` changes have been consumed. false when the
    ///   timeout passes, the calling task is cancelled, or observation ends
    ///   first.
    package func waitForConsumedChanges(
        _ count: Int,
        timeout: Duration = .seconds(10)
    ) async -> Bool {
        await consumption.wait(for: count, timeout: timeout)
    }


    /// Cancel all table subscriptions. Safe to call multiple times.
    public func cancel() {
        task.cancel()
    }

    deinit {
        task.cancel()
    }
}
