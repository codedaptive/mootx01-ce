// Corpus+ReembedChunks.swift
//
// Re-embed every chunk under one slot's provider (`reembedChunks`).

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
    /// Re-embed every chunk (binary v0 + float v1) under the GIVEN SLOT's
    /// provider, replacing any stale vectors so no duplicate rows accumulate.
    ///
    /// For each chunk the prior vectors (all vector_index rows under that
    /// item_id for the slot provider's modelID) are deleted, then the binary
    /// engram and — when the provider supports it — the float vector are
    /// re-added. This is the same store-side shape as `ingest`'s fan-out, but
    /// delete-first so a retrain under a changed basis overwrites rather than
    /// duplicates. Other slots' rows (keyed by a different modelID) are
    /// untouched.
    func reembedChunks(slotIndex: Int, _ chunks: [Chunk], now: Date) async throws {
        let provider = slots[slotIndex].provider
        // Snapshot the provider as Sendable values so the compute tasks touch no
        // actor-isolated state (mirrors ingestBatch Phase 2). `embedPair` is a
        // pure provider call, so concurrent calls are safe and order-independent.
        let prov = provider
        let modelID = provider.modelID
        let modelVersion = provider.modelVersion
        let filedAt = now

        // Fixed batch size (not count/cap)
        // on purpose: a realistic import produces MORE batches than cores, so a
        // slow batch cannot stall the join the way exact per-core slices can
        // (better load balancing). ~3000 amortizes per-batch overhead while still
        // fanning across every core.
        let reembedBatchSize = 3000
        var batches: [[Chunk]] = []
        var start = 0
        while start < chunks.count {
            let end = min(start + reembedBatchSize, chunks.count)
            batches.append(Array(chunks[start..<end]))
            start = end
        }

        // Phase 1 (PARALLEL, bounded to embedConcurrencyCap): embed each contiguous
        // batch. boundedConcurrentMap preserves input order, so flattening the
        // per-batch payloads reproduces chunk order EXACTLY — the stored rows are
        // byte-identical to the serial path (determinism / cross-port conformance
        // preserved); only the wall-clock changes.
        //
        // Progress counter: on a large corpus this phase runs many minutes; a
        // line every ~5k chunks keeps the daemon log distinguishable from a
        // hang. Lock-guarded (batches complete concurrently); logging order may
        // interleave but counts are exact.
        let progressStride = 5_000
        let totalChunks = chunks.count
        let embedded = Mutex(0)
        let perBatch: [[VectorPayloadInput]] =
            try await boundedConcurrentMap(batches, cap: embedConcurrencyCap) { batch in
                defer {
                    let done = embedded.withLock { count -> Int in
                        count += batch.count
                        return count
                    }
                    if done / progressStride > (done - batch.count) / progressStride {
                        corpusLog.info(
                            "reindex: reembed \(done, privacy: .public)/\(totalChunks, privacy: .public) (\(modelID, privacy: .public))")
                    }
                }
                var rows: [VectorPayloadInput] = []
                rows.reserveCapacity(batch.count * 2)
                for chunk in batch {
                    // Single inference pass: embedPair returns the engram and the
                    // float vector from ONE computation.
                    let (engram, floats) = try await prov.embedPair(chunk.text)
                    rows.append(VectorPayloadInput(
                        itemID: chunk.id.uuidString,
                        vectorIndex: 0,
                        payload: VectorPayload(engram: engram),
                        modelID: modelID,
                        modelVersion: modelVersion,
                        filedAt: filedAt
                    ))
                    // Float lane: added only when non-empty.
                    if !floats.isEmpty {
                        rows.append(VectorPayloadInput(
                            itemID: chunk.id.uuidString,
                            vectorIndex: 1,
                            payload: VectorPayload(floats: floats),
                            modelID: modelID,
                            modelVersion: modelVersion,
                            filedAt: filedAt
                        ))
                    }
                }
                return rows
            }

        // Phase 2 (SERIAL — single-writer): clear the model's ENTIRE vector set in
        // ONE bulk pass — one DB delete + one O(n) resident-array sweep — then add
        // the freshly-embedded batch, all under a single transaction. Clearing the whole model once
        // is one O(n) pass, and the transaction commits with one fsync rather than one per row. A
        // full clear and re-add leaves each chunk with exactly the new vectors (no stale rows from a
        // prior basis in either lane).
        let batch = perBatch.flatMap { $0 }
        try await vectorStore.replaceModelVectors(modelID: modelID, batch)
    }
}
