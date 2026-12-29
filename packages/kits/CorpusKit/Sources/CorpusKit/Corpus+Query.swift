// Corpus+Query.swift
//
// Query surfaces for GeniusLocusKit's RecallDirector: BM25 top-k by source,
// `embed`, `modelID` and `embedFloat`.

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
    /// BM25-only top-k recall at the source granularity, using a bounded min-heap.
    ///
    /// Returns the top-`limit` sources by BM25 keyword score for the query text.
    /// Unlike `recall(_:limit:now:)`, this method skips embedding and vector kNN —
    /// it is the pure BM25 lane used by GeniusLocusKit's RecallDirector to drive
    /// the BM25 frontier independently from the vector lane.
    ///
    /// The returned `sourceID` values are the identifiers passed to `ingest`. In
    /// the GLK context these are LocusKit drawer IDs; the RecallDirector uses them
    /// to join BM25 hits back to hydrated `Drawer` rows.
    ///
    /// Sources with multiple matching chunks use the highest-scoring chunk's score
    /// for that source (max aggregation). Results are sorted descending by score.
    ///
    /// - Parameters:
    ///   - query: Natural language query text.
    ///   - limit: Maximum number of source-level results.
    /// - Returns: Up to `limit` (sourceID, score) pairs, descending by score.
    public func bm25TopKBySource(query: String, limit: Int) async throws -> [(sourceID: String, score: Float)] {
        guard limit > 0, !query.isEmpty else { return [] }
        // Tokenise using the same vocabulary as the indexed chunks. The
        // CorpusDefaultTokenizer is stateless; a fresh instance is semantically
        // equivalent to the tokenizer used at ingest — same FNV-1a fold and
        // vocab parameters, matching InvertedIndexStore's stored term frequencies.
        let tokens = CorpusDefaultTokenizer().keywordTokens(query)
        guard !tokens.isEmpty else { return [] }

        // Admit canonical IDs before lexical ranking, and read the full admissible
        // population before source aggregation. Multiple chunks of one source must
        // not spend another source's result slot.
        let allowed = try await bundleStore.allowedRankingIDs()
        let sparseHits = try await invertedIndex.topK(queryTerms: tokens, k: allowed.count, isAllowed: { id in
            UUID(uuidString: id).map { allowed.contains($0) } ?? false
        })

        // Map SparseHit (itemID: String, impact: Float) to (id: UUID, score: Float).
        // Hits whose itemID is not a valid UUID string are dropped — should not
        // occur since InvertedIndexStore only receives chunk.id.uuidString at
        // ingest time, but dropping is correct defensive behaviour.
        let chunkHits: [(id: UUID, score: Float)] = sparseHits.compactMap { hit in
            guard let uuid = UUID(uuidString: hit.itemID) else { return nil }
            return (id: uuid, score: hit.impact)
        }

        // Aggregate by sourceID — take the max chunk score per source.
        var sourceScores: [String: Float] = [:]
        for hit in chunkHits {
            guard let sourceID = chunkSourceMap[hit.id] else { continue }
            sourceScores[sourceID] = max(sourceScores[sourceID, default: 0], hit.score)
        }

        // Sort descending by score, sourceID ascending on tie (deterministic).
        var ranked = sourceScores.map { (sourceID: $0.key, score: $0.value) }
        ranked.sort { a, b in
            if a.score != b.score { return a.score > b.score }
            return a.sourceID < b.sourceID
        }
        return Array(ranked.prefix(limit))
    }

    /// Embed the given text using the corpus's configured embedding model.
    ///
    /// Exposes the embedding surface for GeniusLocusKit's RecallDirector vector
    /// lane, which needs to embed the query text to produce a probe `Engram` for
    /// Hamming nearest-neighbour search against VectorStore.
    ///
    /// Returns `Engram.zero` for empty input (same as the internal ingest path).
    ///
    /// - Parameter text: Text to embed. Should be the query string.
    /// - Returns: A 256-bit `Engram` encoding the text's semantic fingerprint.
    public func embed(_ text: String) async throws -> Engram {
        // Single-signal entry point: embeds on the DEFAULT signal.
        try await defaultProvider.embed(text)
    }

    /// The embedding model identifier of this corpus's DEFAULT signal.
    ///
    /// Exposed for GeniusLocusKit's RecallDirector vector lane so it can pass
    /// the correct `modelID` to `VectorStore.findNearest`. Must match the
    /// `modelID` used during `ingest` for the default signal — vectors stored
    /// under a different model ID are not comparable per spec I-4. For an
    /// N-provider corpus this is the first held provider's modelID; the other
    /// signals' modelIDs are reachable through `floatNearestPerSignal`.
    public var modelID: String { defaultProvider.modelID }

    /// Embed the query text into the pooled dense float vector — the
    /// probe for the dense float recall lane.
    ///
    /// Delegates to the configured provider's `embedFloat`. The default
    /// `.deterministic` provider DOES implement `embedFloat` (FNV-1a + FloatSimHash),
    /// so the dense lane is live from the first capture under the default. Providers that
    /// choose not to produce a dense float vector throw
    /// `SynapseKitError.embeddingFailed`; the caller treats a throw as "this
    /// corpus has no float lane" and skips the dense lane rather than failing
    /// the whole recall. Empty input returns `[]` (no dense direction for the
    /// empty string), matching the storage-side contract in `ingest`.
    ///
    /// - Parameter text: the query text to embed.
    /// - Returns: the pooled float vector, or `[]` for empty input.
    /// - Throws: `SynapseKitError.embeddingFailed` when the provider opts out.
    public func embedFloat(_ text: String) async throws -> [Float] {
        // Single-signal entry point: embeds on the DEFAULT signal.
        try await defaultProvider.embedFloat(text)
    }
}
