// Corpus+Erasure.swift
//
// Hard-delete erasure: `expunge` and `reconcileErasureDerivedState`.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    // MARK: - Hard-delete erasure

    /// Erase a standalone source at the caller's instant. In one transaction,
    /// validate composition-owned initialization state, raise the chunk clock to
    /// the greatest held source stamp, mint an immutable source/stamp fact, scrub
    /// exactly the covered rows, recompute their root, and drop and fence those
    /// exact keys through every initialized engine's public outbox and fence APIs.
    /// Initialized-disabled engines participate; never-initialized engines do not.
    /// Unresolved intent or missing same-instance initialization refuses closed.
    /// Any drop, fence, scrub or fact-write failure rolls back the entire transaction.
    ///
    /// The outbound boundary is this transaction's commit relative to the engine's
    /// last pre-transport fence read. A read before commit permits a pre-erasure send;
    /// the receiver scrubs it when the fact arrives. A read seeing the committed
    /// fence sends no covered key, including delayed notifications and scrub echoes.
    /// A deliberate re-add has a new frontier-qualified key and remains syncable.
    ///
    /// After commit, remove the local source from recall with `removed_at = now`.
    /// A mint whose logical carry needs physical time past Int64.max throws
    /// `counterExhausted` without writes; physical max with logical 65534 remains
    /// usable. Facts are permanent, and no step reads the wall clock.
    ///
    /// - Parameters:
    ///   - sourceID: The source identifier supplied to ingest.
    ///   - now: The caller's erasure instant, also used for local removal metadata.
    public func expunge(sourceID: String, now: Date) async throws {
        let erasureStore = erasureStore
        let bundleStore = bundleStore
        let clock = estateClock
        let nowMillis = EpochMillis.from(now)
        let storage = storage
        try await storage.transaction(isolation: .serializable) { txn in
            let kinds = try await CorpusSyncEngineStateStore.initializedKinds(in: txn.rowStore, storage: storage)
            if let held = try await CorpusErasureStore.heldStamp(sourceID: sourceID, rows: txn.rowStore) {
                clock.raise(atLeast: held)
            }
            // Step 1: the held-chunk floor, then the mint. A rollback of the
            // block leaves the clock raised; a higher clock only stamps later.
            if let floor = try await BundleStore.greatestStamp(sourceID: sourceID, rows: txn.rowStore) {
                clock.raise(atLeast: floor)
            }
            let minted = try clock.chunkStamps(count: 1, now: nowMillis)[0]
            let stored = try await erasureStore.recordErasure(
                sourceID: sourceID, stamp: minted, into: txn.rowStore)
            _ = try await bundleStore.scrubText(sourceID: sourceID, coveredBy: stored, in: txn.rowStore)
            let keys = try await BundleStore.coveredChunkIDs(sourceID: sourceID, coveredBy: stored, rows: txn.rowStore)
            try await CorpusSyncEngineStateStore.fence(keys, kinds: kinds, in: txn)
        }
        try await reconcileErasureDerivedState()
        try await removedSourceStore.markRemoved(sourceID, now: now)
    }

    /// At open, after expunge or composition pull, and during reindex, evict
    /// every erasure-covered chunk from the live source map. Write only the
    /// BM25 and held-model vector deletes still owed, including superseded
    /// generations. Canonical admission protects readers if cleanup fails.
    public func reconcileErasureDerivedState() async throws {
        let owed = try await owedErasureCleanup(rows: storage.rowStore)
        for id in owed.covered { chunkSourceMap.removeValue(forKey: id) }
        for itemID in owed.bm25 { try await invertedIndex.remove(itemID: itemID) }
        for (itemID, modelID) in owed.vectors {
            try await vectorStore.deleteAllVectors(itemID: itemID, modelID: modelID)
        }
    }
}
