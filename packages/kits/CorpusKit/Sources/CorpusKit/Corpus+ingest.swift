// Corpus+ingest.swift
//
// The corpus's single-document ingest (`ingest(_:sourceID:now:)`).
// One function of 228 lines; it stays whole under the small-files conversion's no-logic-change rule.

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
    // MARK: - Public API

    /// Ingest text from a source document.
    ///
    /// The text is chunked, stored in the BundleStore (idempotent on
    /// content-addressed ids), indexed for keyword recall in BM25, and
    /// embedded + stored in VectorStore. Re-ingesting the same text for
    /// the same `sourceID` is a no-op: content-addressed chunk ids make
    /// duplicate inserts idempotent at every layer.
    ///
    /// - Parameters:
    ///   - text: Document text to ingest.
    ///   - sourceID: Stable identifier for the source document. Use a
    ///     consistent handle (path, URL string, UUID string) across calls.
    ///   - now: The caller's instant. The estate's shared chunk clock stamps
    ///     each chunk's HLC from it (the instant is floored at zero, and the
    ///     HLC never runs backwards), and vector filing uses it. Never call
    ///     `Date()` inside engines; pass `now` from the caller.
    public func ingest(_ text: String, sourceID: String, now: Date) async throws {
        let frontier = try await erasureStore.erasureStamp(sourceID: sourceID)
        if let frontier { estateClock.raise(atLeast: frontier) }
        let split = Chunker.split(text: text, sourceID: sourceID, erasureFrontier: frontier)
        _ingestAttemptObserver?(sourceID)
        let submitted = try estateClock.stampChunks(split, now: now)
        guard !submitted.isEmpty else {
            refusedIngest[sourceID] = nil
            return
        }

        let bundleStore = bundleStore
        let removedSourceStore = removedSourceStore
        let canonical = try await storage.transaction(isolation: .serializable) { txn in
            let canonical = try await bundleStore.insertForIngest(submitted, now: now, rows: txn.rowStore)
            try await removedSourceStore.clearRemoved(sourceID, into: txn.rowStore)
            return canonical
        }
        let insertedChunks = canonical.inserted
        let chunks = canonical.indexed
        guard !chunks.isEmpty else {
            refusedIngest[sourceID] = nil
            return
        }
        // Keyword, source-map and embedding work consume only actual canonical
        // inserts or canonical rows deliberately reactivated after soft removal.
        for chunk in chunks {
            try await invertedIndex.index(
                itemID: chunk.id.uuidString,
                tokens: CorpusDefaultTokenizer()
                    .keywordTokens(chunk.text)
            )
            chunkSourceMap[chunk.id] = chunk.sourceID
        }

        // Maintained-counts write path: fold only the NEWLY-inserted chunks
        // into each trainable slot's counts accumulator — folding a duplicate
        // (idempotent no-op in the bundle store) would inflate the additive
        // counts and the vocab-growth anchor on re-ingest. Independent of the
        // embed fan-out (the accumulator is separate from the serving provider);
        // persisted once at the end of this ingest (the single-doc batch boundary).
        foldChunksIntoCounts(insertedChunks)

        // Fan out the embedding work across every held provider slot in two
        // phases. Phase 1 (serial) handles any first-ingest training and collects
        // the fold-in slots. Phase 2 computes the fold-in slots' embeddings
        // CONCURRENTLY (the CPU-bound cost), then writes each slot's batch
        // serially. For N=1 this is byte-identical to the single-provider ingest.
        // Each slot embeds independently under its own modelID; the
        // VectorStore/BasisStore keys keep the N providers' rows apart.
        // `allChunks` is loaded lazily and shared across slots that need it for
        // either first-ingest train or growth retrain (the corpus snapshot is the
        // same for every provider in the same ingest call).
        //
        // Minimum chunk count the per-doc auto-train grows toward before this
        // slot's basis is considered stable. Below this count a 2× corpus growth
        // triggers a retrain, mirroring the batch first-basis bootstrap's full-corpus-first
        // strategy for the impatient encode path.
        //
        // Failure mode prevented: a single-document first ingest produces a
        // rank-1 LSA SVD (degenerate basis). Without growth retrains, every
        // subsequent per-doc ingest folds onto this 1-doc basis, collapsing all
        // query vectors to ~zero cosine.
        //
        // Growth retrains stop once trainedChunkCount reaches this threshold;
        // above it only explicit reindex(now:) retrains (the same contract applies to a
        // mature corpus). The constant matches the bootstrap's design intent and produces
        // at most log₂(50) ≈ 6 retrains before the basis is stable.
        let perDocAutoRetrainStableChunkThreshold = 50

        var cachedAllChunks: [Chunk]?
        var foldInSlotIndices: [Int] = []
        for index in slots.indices {
            // Three-state basis decision:
            //
            // (1) First-ingest: no persisted basis yet → train from scratch on
            //     the full CURRENT corpus snapshot (which includes just-inserted
            //     chunks) and re-embed. Same as the original first-ingest path.
            //
            // (2) Growth retrain: a basis exists but was trained on too few
            //     chunks (< stableThreshold) AND the live corpus has grown to
            //     ≥ 2× that count → retrain on the full corpus. This prevents
            //     a rank-1 LSA SVD trained on doc-1-only from persisting as the
            //     frozen basis for the entire early-growth phase. Retrains thin
            //     out exponentially (1→2→4→8→…) and stop at the threshold.
            //     Each retrain starts from freshBasisBlob (the empty-basis
            //     factory) so the result is from-scratch, not additive.
            //
            //     Growth retrains are capped at log₂(stableThreshold) total. Once the basis is stable,
            //     ingests do not retrain.
            //
            // (3) Fold-in: basis is stable (≥ stableThreshold) or hasn't grown
            //     2× → project new chunks onto the frozen basis without retrain.
            //     Explicit reindex(now:) retrains on demand.
            //
            // The auto-train gate is the persistedBasis check below, NOT the
            // factory blob's presence: a reopened-from-basis corpus keeps its
            // factory blob and already has a persisted
            // basis with trainedChunkCount ≥ stableThreshold (after reindex), so
            // it falls through to fold-in and does not auto-train. Training stays
            // SERIAL — it mutates the slot's basis and re-embeds the whole corpus;
            // only the fold-in compute (phase 2) is parallelised. Mirrors the batch first-basis bootstrap.
            if slots[index].freshBasisBlob != nil {
                let slotProvider = slots[index].provider
                // Only the trained count and presence matter here, so read the
                // metadata alone rather than the whole basis blob.
                let persistedBasis = try await basisStore.trainedChunkCount(
                    modelID: slotProvider.modelID,
                    modelVersion: slotProvider.modelVersion
                )

                let needsRetrain: Bool
                if persistedBasis == nil {
                    // Case (1): no basis yet — first-ingest train.
                    needsRetrain = true
                } else if let trainedChunkCount = persistedBasis,
                          trainedChunkCount < perDocAutoRetrainStableChunkThreshold {
                    // Case (2): young basis — load corpus (lazily) and check 2× growth.
                    // Active chunks only: a removed source must not resurface.
                    let allChunks: [Chunk]
                    if let cached = cachedAllChunks {
                        allChunks = cached
                    } else {
                        allChunks = try await activeChunks()
                        cachedAllChunks = allChunks
                    }
                    needsRetrain = allChunks.count >= trainedChunkCount * 2
                } else {
                    needsRetrain = false
                }

                if needsRetrain {
                    // Load corpus snapshot if not already loaded above (case 1
                    // skips the young-basis check). Cached so the second slot in
                    // a multi-slot corpus pays zero extra I/O.
                    let allChunks: [Chunk]
                    if let cached = cachedAllChunks {
                        allChunks = cached
                    } else {
                        allChunks = try await activeChunks()
                        cachedAllChunks = allChunks
                    }
                    try await trainAndPersistBasis(slotIndex: index, chunks: allChunks, now: now)
                    // Re-embed the whole corpus under the freshly-trained basis
                    // so chunks ingested before this retrain fold onto the new,
                    // non-degenerate basis. reembedChunks is delete-first, so no
                    // duplicate rows accumulate.
                    try await reembedChunks(slotIndex: index, allChunks, now: now)
                    continue
                }
            }

            // Fold-in path: basis is stable or provider is not trainable. Embed
            // only the NEW chunks; for a trainable provider `embedFloat` projects
            // them onto the frozen basis (no retrain).
            foldInSlotIndices.append(index)
        }

        // Phase 2: compute the fold-in slots CONCURRENTLY. Each provider slot is
        // independent (distinct modelID, own rows), and `embedPair` is a pure
        // function of the text that runs OFF the Corpus actor (the provider is a
        // Sendable value, not actor-isolated state), so the slots' embedding
        // compute — the dominant CPU cost — runs in parallel on the cooperative
        // pool. The WRITES stay serial: VectorStore is an actor and we await its
        // batched `addPayloads` one slot at a time (SQLite is single-writer).
        // Determinism: each slot's rows are built in chunk order (binary v0 then
        // float v1) and the writes are issued in slot order, so stored rows are
        // byte-identical to the serial path. The chunk.id.uuidString ==
        // vector.item_id join is maintained here (sealed-vector principle; arch spec §4.1).
        if !foldInSlotIndices.isEmpty {
            // Snapshot the providers (Sendable values) and the per-call inputs on
            // the actor before fanning out, so the child tasks touch no isolated
            // state.
            let foldInProviders: [(provider: any EmbeddingProvider, chunks: [Chunk], now: Date)] =
                foldInSlotIndices.map { (provider: slots[$0].provider, chunks: chunks, now: now) }
            // Embed each provider slot, throttled to embedConcurrencyCap:
            // foreground fans across all cores, background to ~a quarter. Results
            // return in slot order, so the flattened write stays deterministic.
            let perSlotRows: [[VectorPayloadInput]] =
                try await boundedConcurrentMap(foldInProviders, cap: embedConcurrencyCap) { fp in
                    var rows: [VectorPayloadInput] = []
                    rows.reserveCapacity(fp.chunks.count * 2)
                    for chunk in fp.chunks {
                        // Single inference pass: embedPair computes the provider's
                        // pooled vector ONCE and returns both the binary engram and
                        // the dense float vector.
                        let (engram, floats) = try await fp.provider.embedPair(chunk.text)
                        // Binary engram row (vectorIndex 0) — always written.
                        rows.append(VectorPayloadInput(
                            itemID: chunk.id.uuidString,
                            vectorIndex: 0,
                            payload: VectorPayload(engram: engram),
                            modelID: fp.provider.modelID,
                            modelVersion: fp.provider.modelVersion,
                            filedAt: fp.now
                        ))
                        // Float lane: vectorIndex 1 (kind=float32), present
                        // only when the provider's float lane is live and the chunk
                        // resolved (`floats` non-empty).
                        if !floats.isEmpty {
                            rows.append(VectorPayloadInput(
                                itemID: chunk.id.uuidString,
                                vectorIndex: 1,
                                payload: VectorPayload(floats: floats),
                                modelID: fp.provider.modelID,
                                modelVersion: fp.provider.modelVersion,
                                filedAt: fp.now
                            ))
                        }
                    }
                    return rows
                }
            // One batched write for the whole document (all provider slots
            // flattened). A single addPayloads call means a single resident-index
            // rebuild for the document instead of one per slot; under the drain's
            // deferred-index window the rebuild is deferred to burst end entirely.
            let allRows = perSlotRows.flatMap { $0 }
            if !allRows.isEmpty {
                try await vectorStore.addPayloads(allRows)
            }
        }

        // Batch boundary: persist the maintained counts + growth anchors once for
        // this document (not per chunk).
        try await persistMaintainedCounts(now: now)
        // Recovery is independent of whether the successful ingest was queued.
        refusedIngest[sourceID] = nil
    }
}
