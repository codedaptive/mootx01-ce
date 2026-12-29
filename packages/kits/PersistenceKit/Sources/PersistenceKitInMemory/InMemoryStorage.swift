// InMemoryStorage.swift
//
// In-memory backend. Validates the protocol surface; used for
// tests and rapid iteration. No persistence between process runs.
// Always serializable isolation (full snapshot on transaction start).
// Swift 6 strict concurrency: state held in an actor.

import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public final class InMemoryStorage: Storage, Sendable {
    public let configuration: EstateConfiguration

    public let rowStore: any RowStore
    public let blobStore: any BlobStore
    public let auditLog: any AuditLog
    public let observer: any StorageObserver

    /// Dataset store for user-defined tabular data.
    ///
    /// Stored as a `let` — satisfies the `{ get throws }` protocol requirement
    /// with a non-throwing stored property (valid in Swift: non-throwing is a
    /// sub-type of throwing). Shares `stateActor` so dataset tables and row-
    /// store tables live in the same in-memory state snapshot — rolling back a
    /// transaction reverts both.
    public let datasetStore: any DatasetStore

    let stateActor: InMemoryStateActor
    let observerRegistry: ObserverRegistry
    let cacheInvalidator: CacheInvalidator?

    public init(configuration: EstateConfiguration) {
        precondition({
            if case .inMemory = configuration.backend { return true }
            return false
        }(), "InMemoryStorage requires .inMemory backend configuration")

        self.configuration = configuration
        let registry = ObserverRegistry()
        self.observerRegistry = registry
        let actor = InMemoryStateActor(observerRegistry: registry)
        self.stateActor = actor
        let baseRowStore = InMemoryRowStore(stateActor: actor)
        // Wrap in the LRU hot-tier decorator when caching is enabled. The
        // disabled path (the default) hands out the plain row store —
        // callers receive an `any RowStore` either way.
        if configuration.cacheConfig.enabled {
            let cache = CachingRowStore(backing: baseRowStore, config: configuration.cacheConfig)
            self.rowStore = cache
            self.cacheInvalidator = CacheInvalidator(cache: cache, changes: registry.registerAllTables())
        } else {
            self.rowStore = baseRowStore
            self.cacheInvalidator = nil
        }
        self.blobStore = InMemoryBlobStore(stateActor: actor)
        self.auditLog = InMemoryAuditLog(stateActor: actor)
        self.observer = InMemoryObserver(registry: registry)
        // Dataset store — same stateActor, so dataset tables participate in
        // transaction snapshots and rollbacks alongside row-store tables.
        self.datasetStore = InMemoryDatasetStore(stateActor: actor)
    }

    public func close() async {
        cacheInvalidator?.cancel()
    }

    /// Test seam: plain writes and transaction openers parked in the single admission queue.
    func waiterCount() async -> Int {
        await stateActor.waiterCount()
    }

    /// Test seam: the number of rows a query, count, update or delete has run its
    /// predicate on, plus the rows an upsert has run its conflict check on, summed
    /// over every such call on this storage. A test reads it before and after one
    /// call to count the rows that call visited.
    func rowsEvaluated() async -> Int {
        await stateActor.rowsEvaluated
    }

    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await stateActor.captureInventorySnapshot(limits: limits)
    }
}
