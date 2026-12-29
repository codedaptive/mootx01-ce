// Corpus+ingestBatch.swift
//
// The drain worker pool's batch ingest (`ingestBatch`).
// One function of 163 lines; it stays whole under the small-files conversion's no-logic-change rule.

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
    /// Batch ingest for the drain worker pool: ingest many documents with the
    /// embedding COMPUTE parallelized across documents (the CPU-bound cost) while
    /// the chunk/BM25/bundle/vector WRITES stay serial (single-writer + actor
    /// isolation). Output is identical to calling `ingest` once per item — same
    /// chunks, same vectors, same content-addressed idempotency. This is the
    /// cross-drawer parallelism the per-estate encode drain drives. Concurrency is
    /// bounded per corpus; no process-wide cap spans estates.
    ///
    /// First-ingest training cannot run concurrently (it mutates a slot's basis),
    /// so when a trainable slot still lacks a persisted basis the batch trains it
    /// ONCE on the full just-chunked corpus (the batch first-basis bootstrap) before the parallel embed —
    /// not item-by-item, which would train on a single document and yield a
    /// degenerate basis. Every subsequent batch (basis frozen) skips the bootstrap
    /// and takes the parallel fold-in path directly.
    public func ingestBatch(_ items: [(text: String, sourceID: String, now: Date)]) async throws {
        guard !items.isEmpty else { return }

        // Phase 1 (serial): split + estate-clock stamps + bundle + BM25 + source
        // map. Each item's split finishes before its stamps are taken under the
        // clock lock; each window's bundle,
        // BM25 and removed-source writes run in one transaction block; the
        // source map and counts are folded on the actor after the block commits.
        // Cheap relative to the embeds.
        var perItemChunks: [[Chunk]] = []
        perItemChunks.reserveCapacity(items.count)
        // Storage writes commit per item-chunk, not per item: per-item autocommits
        // made a bulk drain I/O-bound on sqlite3_step → commit + WAL checkpoint,
        // idling the cores regardless of embed parallelism. Chunked, NOT one
        // transaction over the whole batch, because the corpus shares the estate's
        // primary SQLite connection (single-writer at the file level); a transaction
        // held across thousands of rows would starve concurrent LocusKit captures /
        // the governor. The per-chunk commit still amortises the fsync/checkpoint
        // ~chunk-fold. `writeChunkWindow` passes the block's `txn.rowStore` to the
        // bundle, removed-source and BM25 writes, so one transaction per window
        // covers all three, and the counts fold follows its commit.
        var offset = 0
        while offset < items.count {
            let end = min(offset + Self.commitChunkItems, items.count)
            let window = try await chunkWindow(items[offset..<end])
            let canonical = try await writeChunkWindow(window)
            perItemChunks.append(contentsOf: canonical.indexed)
            recordCommittedWindow(canonical.indexed, inserted: canonical.inserted)
            offset = end
        }

        guard perItemChunks.contains(where: { !$0.isEmpty }) else {
            for item in items { refusedIngest[item.sourceID] = nil }
            return
        }

        // Batch-aware first-basis bootstrap. When a trainable slot
        // (RI/LSA) still has no persisted basis, train it ONCE on the
        // FULL corpus now in the bundle store: every chunk just inserted, not the first item alone.
        // Training on the whole batch gives these distributional models the representative corpus
        // they need. Training on one item's chunks can yield a degenerate basis (a rank-1 LSA SVD
        // that folds to zero). Training is serial (it mutates the slot's basis) and runs BEFORE the
        // parallel embed below, which folds every chunk onto the trained basis. A later full-corpus
        // reindex retrains on the complete corpus once a bulk import has drained.
        var needsBootstrap = false
        for slot in slots where slot.freshBasisBlob != nil {
            if try await basisStore.trainedChunkCount(
                modelID: slot.provider.modelID,
                modelVersion: slot.provider.modelVersion) == nil {
                needsBootstrap = true
                break
            }
        }
        if needsBootstrap {
            // Active chunks only — exclude removed sources from the first-basis train.
            let allChunks = try await activeChunks()
            if !allChunks.isEmpty {
                for index in slots.indices where slots[index].freshBasisBlob != nil {
                    let alreadyTrained = try await basisStore.trainedChunkCount(
                        modelID: slots[index].provider.modelID,
                        modelVersion: slots[index].provider.modelVersion) != nil
                    if !alreadyTrained {
                        // Trains on the full chunk set and installs the trained
                        // provider into the slot, so the embed phase folds in.
                        try await trainAndPersistBasis(
                            slotIndex: index, chunks: allChunks, now: items[0].now)
                    }
                }
            }
        }

        // Snapshot the providers (Sendable values) so the compute tasks touch no
        // actor-isolated state.
        let providers: [(provider: any EmbeddingProvider, modelID: String, modelVersion: String)] =
            slots.map { ($0.provider, $0.provider.modelID, $0.provider.modelVersion) }

        // Phase 2 (parallel, OFF the Corpus actor): fan the embeds over
        // `embedConcurrencyCap` tasks, each taking ONE CONTIGUOUS SLICE of
        // ~count/cap items and embedding them serially. One task per item would be scheduled in
        // cap-sized barriered batches, and for cheap per-item embeds that scheduling churn keeps
        // cores idle. Slicing pays the scheduling cost `cap` times in total and keeps each task busy.
        // `embedPair` is a pure provider call (Sendable). Deterministic: each
        // item's rows are built in (provider, chunk, lane) order and scattered
        // back by ORIGINAL item index, so the stored rows are identical to the
        // per-item serial path regardless of task completion order.
        let embedInputs: [(idx: Int, chunks: [Chunk])] =
            perItemChunks.enumerated().compactMap { $0.element.isEmpty ? nil : ($0.offset, $0.element) }
        let provs = providers
        let itemNows = items.map(\.now)
        let cap = embedConcurrencyCap
        // Slice the non-empty items into at most `cap` contiguous groups.
        let sliceLen = max(1, (embedInputs.count + cap - 1) / cap)
        var slices: [[(idx: Int, chunks: [Chunk])]] = []
        var sliceStart = 0
        while sliceStart < embedInputs.count {
            let sliceEnd = min(sliceStart + sliceLen, embedInputs.count)
            slices.append(Array(embedInputs[sliceStart..<sliceEnd]))
            sliceStart = sliceEnd
        }
        // One task per slice (cap slices, cap concurrency → all run together).
        let computedSlices: [[(Int, [VectorPayloadInput])]] =
            try await boundedConcurrentMap(slices, cap: cap) { slice in
                var out: [(Int, [VectorPayloadInput])] = []
                out.reserveCapacity(slice.count)
                for input in slice {
                    var rows: [VectorPayloadInput] = []
                    rows.reserveCapacity(input.chunks.count * provs.count * 2)
                    let nowLocal = itemNows[input.idx]
                    for p in provs {
                        for chunk in input.chunks {
                            let (engram, floats) = try await p.provider.embedPair(chunk.text)
                            rows.append(VectorPayloadInput(
                                itemID: chunk.id.uuidString, vectorIndex: 0,
                                payload: VectorPayload(engram: engram),
                                modelID: p.modelID, modelVersion: p.modelVersion, filedAt: nowLocal))
                            if !floats.isEmpty {
                                rows.append(VectorPayloadInput(
                                    itemID: chunk.id.uuidString, vectorIndex: 1,
                                    payload: VectorPayload(floats: floats),
                                    modelID: p.modelID, modelVersion: p.modelVersion, filedAt: nowLocal))
                            }
                        }
                    }
                    out.append((input.idx, rows))
                }
                return out
            }
        // Scatter the computed rows back to per-item order; skipped (empty) items
        // remain []. Determinism preserved: rows are keyed by original item index.
        var acc = [[VectorPayloadInput]](repeating: [], count: perItemChunks.count)
        for slice in computedSlices {
            for (idx, rows) in slice { acc[idx] = rows }
        }
        let perItemRows = acc

        // Phase 3 (serial, actor-isolated): ONE batched write for the whole drain
        // batch (every item's rows flattened, preserving item-then-chunk order).
        // A single addPayloads call collapses the per-item resident-index rebuilds
        // into one; under the drain's deferred-index window even that one rebuild
        // is deferred to burst end (publishResidentIndex), so a bulk import pays
        // O(N) total index work instead of O(N²).
        let allRows = perItemRows.flatMap { $0 }
        // Commit vector upserts PER ROW-CHUNK (same shared-connection bound as
        // Phase 1). addPayloads under the drain's deferred-index window appends to
        // the resident array across calls; the index rebuild is published once at
        // burst end, so chunking the durable writes is safe.
        var rowOffset = 0
        while rowOffset < allRows.count {
            let rowEnd = min(rowOffset + Self.commitChunkRows, allRows.count)
            let window = Array(allRows[rowOffset..<rowEnd])
            let vectorStore = vectorStore
            // A block, so another task's write waits for it instead of joining
            // it; the rows go through the block's own handle (PERSISTENCEKIT_SPEC B-2a).
            try await storage.transaction { txn in try await vectorStore.addPayloads(window, into: txn.rowStore) }
            rowOffset = rowEnd
        }

        // Batch boundary: persist the maintained counts + growth anchors once for
        // the whole drained batch (a single counts-blob write; autocommits).
        // `items[0].now` matches the first-basis bootstrap's training instant above.
        try await persistMaintainedCounts(now: items[0].now)
        for item in items { refusedIngest[item.sourceID] = nil }
    }
}
