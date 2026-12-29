// Insert reports telemetry to IntellectusLib at the operation boundary, after the
// batch completes, so the storage behaviour is unchanged. The insert path reads
// Date() for startTime and endTime, the latency timing only; the disabled-monitoring
// path does not short-circuit these clock reads. What is stored never depends on
// them: created_at is the caller's instant.

import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Insert a batch of chunks. Idempotent on primary key:
    /// re-inserting a chunk with the same id is a no-op.
    ///
    /// Returns the subset of `chunks` that were ACTUALLY inserted (new ids), in
    /// input order — duplicate-key no-ops are excluded. Callers that maintain
    /// derived per-chunk state which must NOT double-count on re-ingest (the
    /// maintained provider counts) fold only over the returned set; callers that
    /// don't care discard it (`@discardableResult`).
    ///
    /// The idempotent path is a plain insert that tolerates a
    /// duplicate-key rejection rather than an upsert. A plain insert
    /// hits the primary-key constraint and surfaces
    /// StorageError.duplicateKey, which is caught here and treated as
    /// the documented no-op. The first write of a given id wins; a
    /// later insert of the same id is dropped, which is correct because
    /// chunks are immutable and content-addressed.
    ///
    /// Note: the chunks table is NOT append-only (appendOnly: false),
    /// enabling `scrubText(sourceID:coveredBy:)` to clear covered text on expunge
    /// (hard-delete destruction contract). The
    /// idempotent insert path is unaffected — duplicate-key rejection
    /// happens at the primary-key constraint level, not via triggers.
    ///
    /// Telemetry: emits `corpuskit.ingest.latency_ms` (wall time for the
    /// full batch insert) and `corpuskit.ingest.chunk_count` (number of
    /// chunks in the batch, including idempotent no-ops) when monitoring is
    /// enabled. Both are emitted at the operation boundary — after the last
    /// insert attempt completes — so they cannot affect the stored values or
    /// any thrown error. Off-path: single Atomic<Bool> load per call.
    ///
    /// `now`: the write's instant. Every row's `created_at` takes it; the store
    /// reads no wall clock for it.
    ///
    /// `rowStore`: where the rows are written and the corpus Merkle roots are
    /// read and rolled up. Pass a transaction block's `txn.rowStore` when the
    /// insert is part of a caller's block, so every row is in that transaction
    /// on every backend; the hashing decorator then wraps that row store
    /// (PERSISTENCEKIT_SPEC B-2a). nil = the storage's own row store.
    @discardableResult
    public func insert(_ chunks: [Chunk], now: Date, into rowStore: (any RowStore)? = nil) async throws -> [Chunk] {
        guard !chunks.isEmpty else { return [] }
        let hashing = rowStore.map {
            HashingRowStore(backing: $0, config: hashConfig, dirtyChainSink: dirtyChainSink)
        } ?? hashingRowStore
        var inserted: [Chunk] = []
        inserted.reserveCapacity(chunks.count)

        // Capture start time before the I/O; endTime is read after the insert
        // loop. Both feed the latency metric only: `created_at` is `now`.
        let startTime = Date().timeIntervalSince1970

        for chunk in chunks {
            let metadataJSON: Data
            do {
                metadataJSON = try JSONEncoder().encode(chunk.metadata)
            } catch {
                throw CorpusKitError.encodingFailure("metadata: \(error)")
            }
            let values: [String: TypedValue] = [
                "id": .uuid(chunk.id),
                "source_id": .text(chunk.sourceID),
                "start_offset": .int(Int64(chunk.startOffset)),
                "length": .int(Int64(chunk.length)),
                "text": .text(chunk.text),
                "hlc": .hlc(chunk.hlc),
                "physical_time": .int(chunk.hlc.physicalTime),
                "logical_count": .int(Int64(chunk.hlc.logicalCount)),
                "node_id": .int(Int64(chunk.hlc.nodeID)),
                "metadata": .json(metadataJSON),
                "created_at": .timestamp(now)
            ]
            // Pre-populate parent chain cache so the synchronous
            // HashParentChainProvider callback can map this chunk
            // to its corpus-level parent in the Merkle tree.
            let corpusUUID = Self.corpusUUID(for: chunk.sourceID)
            parentChainCache.set(
                chunk.id,
                parent: corpusUUID,
                grandparent: Self.corpusRootUUID
            )
            do {
                _ = try await hashing.insert(
                    table: "chunks",
                    values: values
                )
                inserted.append(chunk)
            } catch StorageError.duplicateKey {
                // Idempotent no-op: the chunk is already stored. Chunks
                // are immutable, so there is nothing to reconcile. NOT added to
                // `inserted` — derived per-chunk state must not double-count it.
                continue
            }
        }
        parentChainCache.clear()

        // Recompute per-corpus Merkle roots for all affected sources.
        let affectedSources = Set(chunks.map(\.sourceID))
        for sourceID in affectedSources {
            try await rollupCorpusMerkleRoot(sourceID: sourceID, in: rowStore)
        }

        // Emit ingest telemetry at the operation boundary, after all inserts
        // complete (including idempotent no-ops). The autoclosures are
        // evaluated only when monitoring is enabled.
        //
        // corpuskit.ingest.latency_ms: wall time for the full batch insert.
        // corpuskit.ingest.chunk_count: chunks in the batch (incl. no-ops).
        let endTime = Date().timeIntervalSince1970
        let chunkCount = chunks.count
        Intellectus.report(.metric(
            name: "corpuskit.ingest.latency_ms",
            value: (endTime - startTime) * 1000.0,
            tags: ["kit": "CorpusKit"],
            ts: endTime
        ))
        Intellectus.report(.metric(
            name: "corpuskit.ingest.chunk_count",
            value: Double(chunkCount),
            tags: ["kit": "CorpusKit"],
            ts: endTime
        ))
        return inserted
    }
}
