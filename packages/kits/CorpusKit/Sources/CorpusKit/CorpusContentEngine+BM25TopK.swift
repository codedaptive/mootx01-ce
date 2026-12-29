// CorpusContentEngine+BM25TopK.swift
// BM25-only top-k reads.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// BM25-only top-k at content granularity — the RecallDirector's
    /// keyword frontier. Returns content IDs DIRECTLY (no translation).
    public func bm25TopK(query: String, limit: Int) async throws -> [(id: CorpusContentID, score: Float)] {
        try await bm25TopK(query: query, limit: limit, within: nil)
    }

    /// BM25 top-k restricted to `within` when given: the index ranks only the
    /// items of those content IDs (scope-first), so a scope's own best items
    /// are returned rather than whatever survives an estate-wide cut. `nil`
    /// is the unscoped read above. Tombstoned content is never returned: it is
    /// dropped after aggregation. The initial limit × 4 saturates at Int.max;
    /// the read widens (k doubled) while fewer than `limit` live ids remain
    /// and the read came back full. An overflowing doubling throws storeUnavailable.
    public func bm25TopK(
        query: String, limit: Int, within: Set<CorpusContentID>?
    ) async throws -> [(id: CorpusContentID, score: Float)] {
        #if DEBUG
        _testBM25QueryInvocations += 1
        #endif
        guard limit > 0, !query.isEmpty else { return [] }
        let tokens = CorpusDefaultTokenizer().keywordTokens(query)
        guard !tokens.isEmpty else { return [] }
        var k = CandidateWindow.initial(limit: limit, floor: 0)
        while true {
            let hits: [SparseHit]
            if let within {
                hits = try await invertedIndex.topK(queryTerms: tokens, k: k) {
                    within.contains(IndexUnitIdentity.contentID(fromItemKey: $0))
                }
            } else {
                hits = try await invertedIndex.topK(queryTerms: tokens, k: k)
            }
            var best: [CorpusContentID: Float] = [:]
            for hit in hits {
                let id = IndexUnitIdentity.contentID(fromItemKey: hit.itemID)
                best[id] = max(best[id] ?? 0, hit.impact)
            }
            let removed = try await removedAmong(Set(best.keys))
            for id in removed { best[id] = nil }
            if best.count >= limit || hits.count < k {
                return best.sorted {
                    $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key
                }.prefix(limit).map { (id: $0.key, score: $0.value) }
            }
            guard let next = CandidateWindow.doubled(k) else {
                throw CorpusKitError.storeUnavailable(CandidateWindow.overflowMessage)
            }
            k = next
        }
    }
}
